use crate::{
    api::request,
    elog,
    types::{PermissionStatus, SharedPermissionList},
};

pub fn get_permissions(maybe_permissions: &SharedPermissionList) {
    let mut permissions_lock = match maybe_permissions.lock() {
        Ok(locked) => locked,
        Err(e) => {
            elog!(error, e.to_string());
            return;
        }
    };

    let mut ehttp_requests = Vec::new();

    {
        for permission in permissions_lock.iter_mut() {
            if permission.status == PermissionStatus::ToRetrieve {
                permission.status = PermissionStatus::InProgress;

                let path = match permission.entity {
                    Some(entity) => format!("f/{}/{entity}", permission.item),
                    None => format!("f/{}", permission.item),
                };

                ehttp_requests.push((
                    permission.unique_id,
                    request(permission.http_method.clone(), &path),
                ));
            }
        }
    }

    for request in ehttp_requests {
        send_request(request.0, &request.1, maybe_permissions.clone());
    }
}

fn send_request(
    unique_id: usize,
    request: &ehttp::Request,
    maybe_permissions: SharedPermissionList,
) {
    ehttp::fetch(
        request.clone(),
        move |mayerr_response| match mayerr_response {
            Ok(response) => match crate::api::parse_json_response::<bool>(&response) {
                Ok(granted) => {
                    let mut permissions_lock = match maybe_permissions.lock() {
                        Ok(locked) => locked,
                        Err(e) => {
                            elog!(error, e.to_string());
                            return;
                        }
                    };

                    if let Some(permission) = permissions_lock
                        .iter_mut()
                        .find(|p| p.unique_id == unique_id)
                    {
                        permission.granted = granted;
                        permission.status = PermissionStatus::Done;
                    }
                }
                Err(e) => {
                    elog!(error, e.to_string());
                }
            },
            Err(e) => {
                elog!(error, e);
            }
        },
    );
}
