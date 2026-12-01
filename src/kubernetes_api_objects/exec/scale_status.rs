use crate::kubernetes_api_objects::exec::resource::*;
use crate::kubernetes_api_objects::spec::scale_status::*;
use crate::vstd_ext::string_view::*;
use vstd::prelude::*;

verus! {

// This definition is a wrapper of ScaleStatus defined at
// https://github.com/Arnavion/k8s-openapi/blob/master/src/v1_37/api/autoscaling/v1/scale_status.rs
// It is supposed to be used in exec controller code.

implement_field_wrapper_type!(
    ScaleStatus,
    k8s_openapi::api::autoscaling::v1::ScaleStatus,
    ScaleStatusView
);

impl ScaleStatus {
    #[verifier(external_body)]
    pub fn replicas(&self) -> (replicas: i32)
        ensures replicas as int == self@.replicas,
    {
        self.inner.replicas
    }

    #[verifier(external_body)]
    pub fn selector(&self) -> (selector: Option<String>)
        ensures self@.selector == selector.deep_view(),
    {
        self.inner.selector.clone()
    }
}

}
