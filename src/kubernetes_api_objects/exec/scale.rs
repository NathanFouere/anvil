use crate::kubernetes_api_objects::exec::{
    object_meta::*, resource::*, scale_spec::*, scale_status::*,
};
use crate::kubernetes_api_objects::spec::scale::*;
use vstd::prelude::*;

verus! {

// This definition is a wrapper of Scale defined at
// https://github.com/Arnavion/k8s-openapi/blob/master/src/v1_37/api/autoscaling/v1/scale.rs
// It is supposed to be used in exec controller code.

implement_field_wrapper_type!(
    Scale,
    k8s_openapi::api::autoscaling::v1::Scale,
    ScaleView
);

impl Scale {
    #[verifier(external_body)]
    pub fn metadata(&self) -> (metadata: ObjectMeta)
        ensures metadata@ == self@.metadata,
    {
        ObjectMeta::from_kube(self.inner.metadata.clone())
    }

    #[verifier(external_body)]
    pub fn spec(&self) -> (spec: Option<ScaleSpec>)
        ensures self@.spec == spec.deep_view(),
    {
        match &self.inner.spec {
            Some(s) => Some(ScaleSpec::from_kube(s.clone())),
            None => None,
        }
    }

    #[verifier(external_body)]
    pub fn status(&self) -> (status: Option<ScaleStatus>)
        ensures self@.status == status.deep_view(),
    {
        match &self.inner.status {
            Some(s) => Some(ScaleStatus::from_kube(s.clone())),
            None => None,
        }
    }

    #[verifier(external_body)]
    pub fn set_spec(&mut self, spec: ScaleSpec)
        ensures final(self)@ == old(self)@.with_spec(spec@),
    {
        self.inner.spec = Some(spec.into_kube());
    }
}

}
