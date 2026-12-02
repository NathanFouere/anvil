use crate::kubernetes_api_objects::exec::resource::*;
use crate::kubernetes_api_objects::spec::scale_spec::*;
use vstd::prelude::*;

verus! {

// This definition is a wrapper of ScaleSpec defined at
// https://github.com/Arnavion/k8s-openapi/blob/master/src/v1_37/api/autoscaling/v1/scale_spec.rs
// It is supposed to be used in exec controller code.

implement_field_wrapper_type!(
    ScaleSpec,
    k8s_openapi::api::autoscaling::v1::ScaleSpec,
    ScaleSpecView
);

impl ScaleSpec {
    #[verifier(external_body)]
    pub fn replicas(&self) -> (replicas: Option<i32>)
        ensures
            self@.replicas is Some == replicas is Some,
            replicas is Some ==> replicas->0 as int == self@.replicas->0,
    {
        self.inner.replicas
    }

    #[verifier(external_body)]
    pub fn set_replicas(&mut self, replicas: i32)
        ensures final(self)@ == old(self)@.with_replicas(replicas as int),
    {
        self.inner.replicas = Some(replicas)
    }
}

}
