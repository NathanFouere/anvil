use crate::kubernetes_api_objects::spec::{
    object_meta::*, scale_spec::ScaleSpecView, scale_status::ScaleStatusView,
};
use vstd::prelude::*;

verus! {

// ScaleView is the ghost type of Scale.
// cf . https://github.com/Arnavion/k8s-openapi/blob/master/src/v1_37/api/autoscaling/v1/scale.rs

pub struct ScaleView {
    pub metadata: ObjectMetaView,
    pub spec: Option<ScaleSpecView>,
    pub status: Option<ScaleStatusView>,
}

impl ScaleView {
    pub open spec fn default() -> ScaleView {
        ScaleView {
            metadata: ObjectMetaView::default(),
            spec: None,
            status: None,
        }
    }

    pub open spec fn with_spec(self, spec: ScaleSpecView) -> ScaleView {
        ScaleView {
            spec: Some(spec),
            ..self
        }
    }
}

}
