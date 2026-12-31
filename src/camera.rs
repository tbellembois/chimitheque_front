//! The camera of the browser, through `getUserMedia`: its video plays in a
//! video element that is not shown, and is read frame by frame through a
//! canvas that is not shown either.

use std::{cell::RefCell, rc::Rc};

use js_sys::{Object, Reflect};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{
    CanvasRenderingContext2d, HtmlCanvasElement, HtmlVideoElement, MediaStream,
    MediaStreamConstraints, MediaStreamTrack,
};

/// The width asked to the camera: enough to read a QR code, small enough to
/// copy each frame.
const CAMERA_IDEAL_WIDTH: u32 = 640;

/// `HTMLMediaElement.HAVE_CURRENT_DATA`: the video has a frame to read.
const HAVE_CURRENT_DATA: u16 = 2;

/// Why the camera can not be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CameraError {
    /// The user, or the browser, refused the camera.
    NotAllowed,
    /// There is no camera, or it is used by another application.
    NotFound,
    /// The browser gives no camera to this page, e.g. out of HTTPS.
    Unavailable,
    /// Any other error, as given by the browser.
    Other(String),
}

/// A frame of the camera, in RGBA.
pub struct Frame {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

enum State {
    /// Waiting for the user to allow the camera.
    Starting,
    Running(MediaStream),
    Failed(CameraError),
}

/// The camera, from `start` until dropped, when it is released.
pub struct Camera {
    state: Rc<RefCell<State>>,
    /// Set when the camera is dropped before it started: the stream is then
    /// released as soon as it comes.
    dropped: Rc<RefCell<bool>>,
    video: Option<HtmlVideoElement>,
    canvas: Option<(HtmlCanvasElement, CanvasRenderingContext2d)>,
}

impl Camera {
    /// Asks the browser for the camera, preferably the one facing away from
    /// the user. The answer comes later: see `error` and `frame`.
    #[must_use]
    pub fn start() -> Self {
        let mut camera = Camera {
            state: Rc::new(RefCell::new(State::Starting)),
            dropped: Rc::new(RefCell::new(false)),
            video: None,
            canvas: None,
        };
        if let Err(error) = camera.request() {
            *camera.state.borrow_mut() = State::Failed(error);
        }
        camera
    }

    fn request(&mut self) -> Result<(), CameraError> {
        let window = web_sys::window().ok_or(CameraError::Unavailable)?;
        let document = window.document().ok_or(CameraError::Unavailable)?;

        let video: HtmlVideoElement = document
            .create_element("video")
            .map_err(|_| CameraError::Unavailable)?
            .unchecked_into();
        video.set_muted(true);
        // Without it, Safari on iOS shows the video full screen.
        let _ = video.set_attribute("playsinline", "");

        let canvas: HtmlCanvasElement = document
            .create_element("canvas")
            .map_err(|_| CameraError::Unavailable)?
            .unchecked_into();
        let context_options = Object::new();
        let _ = Reflect::set(
            &context_options,
            &"willReadFrequently".into(),
            &JsValue::TRUE,
        );
        let context: CanvasRenderingContext2d = canvas
            .get_context_with_context_options("2d", &context_options)
            .ok()
            .flatten()
            .ok_or(CameraError::Unavailable)?
            .unchecked_into();

        // `navigator.mediaDevices` is undefined out of a secure context.
        let media_devices = window.navigator().media_devices().ok();
        let media_devices = media_devices
            .filter(|media_devices| !JsValue::from(media_devices).is_undefined())
            .ok_or(CameraError::Unavailable)?;

        let video_constraints = Object::new();
        let _ = Reflect::set(
            &video_constraints,
            &"facingMode".into(),
            &"environment".into(),
        );
        let width = Object::new();
        let _ = Reflect::set(&width, &"ideal".into(), &CAMERA_IDEAL_WIDTH.into());
        let _ = Reflect::set(&video_constraints, &"width".into(), &width);
        let constraints = MediaStreamConstraints::new();
        constraints.set_video(&video_constraints);

        let promise = media_devices
            .get_user_media_with_constraints(&constraints)
            .map_err(|error| camera_error(&error))?;

        let state = Rc::clone(&self.state);
        let dropped = Rc::clone(&self.dropped);
        let started_video = video.clone();
        let on_stream = Closure::<dyn FnMut(JsValue)>::once(move |stream: JsValue| {
            let stream: MediaStream = stream.unchecked_into();
            if *dropped.borrow() {
                stop_tracks(&stream);
                return;
            }
            started_video.set_src_object(Some(&stream));
            // Muted, it may play without a user gesture.
            let _ = started_video.play();
            *state.borrow_mut() = State::Running(stream);
        });
        let state = Rc::clone(&self.state);
        let on_error = Closure::<dyn FnMut(JsValue)>::once(move |error: JsValue| {
            *state.borrow_mut() = State::Failed(camera_error(&error));
        });
        let _ = promise.then2(&on_stream, &on_error);
        // Called once by the browser, possibly after the camera is dropped:
        // given to JavaScript for good.
        on_stream.forget();
        on_error.forget();

        self.video = Some(video);
        self.canvas = Some((canvas, context));
        Ok(())
    }

    /// Why the camera can not be used, if it can not.
    #[must_use]
    pub fn error(&self) -> Option<CameraError> {
        match &*self.state.borrow() {
            State::Failed(error) => Some(error.clone()),
            State::Starting | State::Running(_) => None,
        }
    }

    /// The current frame of the camera, once it plays.
    #[must_use]
    pub fn frame(&self) -> Option<Frame> {
        if !matches!(&*self.state.borrow(), State::Running(_)) {
            return None;
        }
        let video = self.video.as_ref()?;
        let (canvas, context) = self.canvas.as_ref()?;
        if video.ready_state() < HAVE_CURRENT_DATA {
            return None;
        }
        let (width, height) = (video.video_width(), video.video_height());
        if width == 0 || height == 0 {
            return None;
        }

        if canvas.width() != width || canvas.height() != height {
            canvas.set_width(width);
            canvas.set_height(height);
        }
        context
            .draw_image_with_html_video_element(video, 0.0, 0.0)
            .ok()?;
        let image_data = context
            .get_image_data(0.0, 0.0, f64::from(width), f64::from(height))
            .ok()?;

        Some(Frame {
            width: usize::try_from(width).ok()?,
            height: usize::try_from(height).ok()?,
            rgba: image_data.data().0,
        })
    }
}

impl Drop for Camera {
    /// Releases the camera, and turns its light off.
    fn drop(&mut self) {
        *self.dropped.borrow_mut() = true;
        if let State::Running(stream) = &*self.state.borrow() {
            stop_tracks(stream);
        }
        if let Some(video) = &self.video {
            video.set_src_object(None);
        }
    }
}

/// Stops the tracks of `stream`, which releases the camera.
fn stop_tracks(stream: &MediaStream) {
    for track in stream.get_tracks() {
        track.unchecked_into::<MediaStreamTrack>().stop();
    }
}

/// The camera error of the `DOMException` `error` of `getUserMedia`.
fn camera_error(error: &JsValue) -> CameraError {
    let name = Reflect::get(error, &"name".into())
        .ok()
        .and_then(|name| name.as_string())
        .unwrap_or_default();
    match name.as_str() {
        "NotAllowedError" | "SecurityError" => CameraError::NotAllowed,
        "NotFoundError" | "NotReadableError" | "OverconstrainedError" => CameraError::NotFound,
        "TypeError" => CameraError::Unavailable,
        _ => CameraError::Other(
            Reflect::get(error, &"message".into())
                .ok()
                .and_then(|message| message.as_string())
                .unwrap_or(name),
        ),
    }
}
