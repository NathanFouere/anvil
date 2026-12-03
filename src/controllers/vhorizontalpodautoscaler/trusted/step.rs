use vstd::prelude::*;

verus! {

pub enum VHorizontalPodAutoscalerReconcileStep {
    Init,
    AfterGettingScale,
    AfterComputingDesiredReplicas(i32),
    AfterAttemptingRetry(i32),
    AfterRefreshingScale(i32),
    Done,
    Error,
}

impl std::marker::Copy for VHorizontalPodAutoscalerReconcileStep {

}

impl std::clone::Clone for VHorizontalPodAutoscalerReconcileStep {
    fn clone(&self) -> (result: Self)
        ensures
            result == self,
    {
        *self
    }
}

impl View for VHorizontalPodAutoscalerReconcileStep {
    type V = VHorizontalPodAutoscalerReconcileStepView;

    open spec fn view(&self) -> VHorizontalPodAutoscalerReconcileStepView {
        match self {
            VHorizontalPodAutoscalerReconcileStep::Init => VHorizontalPodAutoscalerReconcileStepView::Init,
            VHorizontalPodAutoscalerReconcileStep::AfterGettingScale => VHorizontalPodAutoscalerReconcileStepView::AfterGettingScale,
            VHorizontalPodAutoscalerReconcileStep::AfterComputingDesiredReplicas(
                desired_replicas,
            ) => VHorizontalPodAutoscalerReconcileStepView::AfterComputingDesiredReplicas(
                *desired_replicas as int,
            ),
            VHorizontalPodAutoscalerReconcileStep::AfterAttemptingRetry(
                desired_replicas,
            ) => VHorizontalPodAutoscalerReconcileStepView::AfterAttemptingRetry(
                *desired_replicas as int,
            ),
            VHorizontalPodAutoscalerReconcileStep::AfterRefreshingScale(
                desired_replicas,
            ) => VHorizontalPodAutoscalerReconcileStepView::AfterRefreshingScale(
                *desired_replicas as int,
            ),
            VHorizontalPodAutoscalerReconcileStep::Done => VHorizontalPodAutoscalerReconcileStepView::Done,
            VHorizontalPodAutoscalerReconcileStep::Error => VHorizontalPodAutoscalerReconcileStepView::Error,
        }
    }
}

pub enum VHorizontalPodAutoscalerReconcileStepView {
    Init,
    AfterGettingScale,
    AfterComputingDesiredReplicas(int),
    AfterAttemptingRetry(int),
    AfterRefreshingScale(int),
    Done,
    Error,
}

} // verus!
