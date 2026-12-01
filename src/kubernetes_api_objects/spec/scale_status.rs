use crate::vstd_ext::string_view::*;
use vstd::prelude::*;

verus! {

// ScaleStatusView is the ghost type of ScaleStatus.
// cf . https://github.com/Arnavion/k8s-openapi/blob/master/src/v1_37/api/autoscaling/v1/scale_status.rs

pub struct ScaleStatusView {
    pub replicas: int,
    pub selector: Option<StringView>,
}

impl ScaleStatusView {
    pub open spec fn default() -> ScaleStatusView {
        ScaleStatusView {
            replicas: 0,
            selector: None,
        }
    }
}

}
