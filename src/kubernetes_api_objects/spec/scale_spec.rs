use vstd::prelude::*;

verus! {

// ScaleSpecView is the ghost type of ScaleSpec.
// cf . https://github.com/Arnavion/k8s-openapi/blob/master/src/v1_37/api/autoscaling/v1/scale_spec.rs

pub struct ScaleSpecView {
    pub replicas: Option<int>,
}

impl ScaleSpecView {
    pub open spec fn default() -> ScaleSpecView {
        ScaleSpecView {
            replicas: None,
        }
    }

    pub open spec fn with_replicas(self, replicas: int) -> ScaleSpecView {
        ScaleSpecView {
            replicas: Some(replicas),
            ..self
        }
    }
}

}
