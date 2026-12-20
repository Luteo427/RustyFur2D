# Записи 483001–484000

[По модулям](README.md) · [Предыдущий том](symbols-0483.md) · [Следующий том](symbols-0485.md)

<a id="sym-483001"></a>

## UMetaHumanPerformance::GetAnimationData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 560 · prototype

```
TArray<struct FFrameAnimationData> UMetaHumanPerformance::GetAnimationData(int32 InStartFrameNumber=0,int32 InEndFrameNumber=-1) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482388)

Комментарий исходника

```
Caller is responsible to ensure data will fit into 32bit TArray
```

<a id="sym-483002"></a>

## UMetaHumanPerformance::GetNumberOfProcessedFrames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 563 · prototype

```
int32 UMetaHumanPerformance::GetNumberOfProcessedFrames() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482389)

<a id="sym-483003"></a>

## UMetaHumanPerformance::GetProcessingLimitFrameRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 565 · prototype

```
const TRange<FFrameNumber> & UMetaHumanPerformance::GetProcessingLimitFrameRange() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482390)

<a id="sym-483004"></a>

## UMetaHumanPerformance::GetMediaFrameRanges

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 566 · prototype

```
const TMap<TWeakObjectPtr<UObject>,TRange<FFrameNumber>> & UMetaHumanPerformance::GetMediaFrameRanges() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482391)

<a id="sym-483005"></a>

## UMetaHumanPerformance::GetMediaStartFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 567 · prototype

```
FFrameNumber UMetaHumanPerformance::GetMediaStartFrame() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482392)

<a id="sym-483006"></a>

## UMetaHumanPerformance::GetExportFrameRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 568 · prototype

```
TRange<FFrameNumber> UMetaHumanPerformance::GetExportFrameRange(EPerformanceExportRange InExportRange) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482393)

<a id="sym-483007"></a>

## UMetaHumanPerformance::GetPipelineStage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 570 · function

```
int32 UMetaHumanPerformance::GetPipelineStage() const
```

AST · строки 570–570

```
570 Возвращает PipelineStage
```

<a id="sym-483008"></a>

## UMetaHumanPerformance::GetPipelineFrameRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 571 · function

```
int32 UMetaHumanPerformance::GetPipelineFrameRange() const
```

AST · строки 571–571

```
571 Возвращает PipelineFrameRangesIndex
```

<a id="sym-483009"></a>

## UMetaHumanPerformance::GetPipelineFrameRanges

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 572 · function

```
int32 UMetaHumanPerformance::GetPipelineFrameRanges() const
```

Возвращает результат PipelineFrameRanges.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–572

```
572 Возвращает PipelineFrameRanges.Num()
```

<a id="sym-483010"></a>

## UMetaHumanPerformance::GetPipelineFrameRangesArray

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 573 · function

```
TArray<FFrameRange> UMetaHumanPerformance::GetPipelineFrameRangesArray() const
```

AST · строки 573–573

```
573 Возвращает PipelineFrameRanges
```

<a id="sym-483011"></a>

## UMetaHumanPerformance::GetTotalPipelineStage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 575 · prototype

```
int32 UMetaHumanPerformance::GetTotalPipelineStage() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482395)

<a id="sym-483012"></a>

## UMetaHumanPerformance::GetHeadMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 584 · prototype

```
USkeletalMesh * UMetaHumanPerformance::GetHeadMesh() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482396)

Комментарий исходника

```
Returns the effective Head Skeletal Mesh used for visualization.
If a VisualizationObject if set then this will be that object if its a Skel Mesh, but
if the object is a MetaHuman BP object then the head component of that is returned.
If no VisualizationObject if set the MetaHuman Identity skeletal mesh is returned;
Returns nullptr if no valid Skeletal Mesh was found
```

<a id="sym-483013"></a>

## UMetaHumanPerformance::GetVisualizationMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 593 · prototype

```
USkeletalMesh * UMetaHumanPerformance::GetVisualizationMesh() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482394)

<a id="sym-483014"></a>

## UMetaHumanPerformance::CalculateReferenceFramePose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 596 · prototype

```
FTransform UMetaHumanPerformance::CalculateReferenceFramePose()
```

[Разбор связанной реализации](symbols-0483.md#sym-482401)

Комментарий исходника

```
Calculate the head pose from the AnimationData, either using specified reference frame, or auto-selecting the best one
```

<a id="sym-483015"></a>

## UMetaHumanPerformance::HasValidAnimationPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 599 · prototype

```
bool UMetaHumanPerformance::HasValidAnimationPose() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482397)

Комментарий исходника

```
Returns if any frame has valid pose in the AnimationData
```

<a id="sym-483016"></a>

## UMetaHumanPerformance::GetFirstValidAnimationPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 602 · prototype

```
FTransform UMetaHumanPerformance::GetFirstValidAnimationPose() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482399)

Комментарий исходника

```
Returns the first valid pose in the AnimationData
```

<a id="sym-483017"></a>

## UMetaHumanPerformance::GetAnimationCurveNames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 605 · prototype

```
TSet<FString> UMetaHumanPerformance::GetAnimationCurveNames() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482402)

Комментарий исходника

```
Returns a list of animation curves used by this Performance
```

<a id="sym-483018"></a>

## UMetaHumanPerformance::GetCannotProcessTooltipText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 608 · prototype

```
FText UMetaHumanPerformance::GetCannotProcessTooltipText() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482377)

Комментарий исходника

```
Returns tooltip text with a reason why processing cant be started
```

<a id="sym-483019"></a>

## UMetaHumanPerformance::HasDepthData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 613 · prototype

```
bool UMetaHumanPerformance::HasDepthData() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482410)

<a id="sym-483020"></a>

## UMetaHumanPerformance::NeedsCalibrationForDepthGeneration

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 616 · prototype

```
bool UMetaHumanPerformance::NeedsCalibrationForDepthGeneration() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482412)

Комментарий исходника

```
Returns true if depth can be generated from stereo RGB cameras but calibration is missing
```

<a id="sym-483021"></a>

## UMetaHumanPerformance::ShouldShowDepthParameters

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 618 · prototype

```
bool UMetaHumanPerformance::ShouldShowDepthParameters() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482413)

<a id="sym-483022"></a>

## UMetaHumanPerformance::DepthCameraConsistentWithRGBCameraOrDiagnosticsNotEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 621 · prototype

```
bool UMetaHumanPerformance::DepthCameraConsistentWithRGBCameraOrDiagnosticsNotEnabled() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482414)

Комментарий исходника

```
Returns true if the depth camera location is consistent with the RGB camera location, or diagnostics are not enabled
```

<a id="sym-483023"></a>

## UMetaHumanPerformance::GetExcludedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 623 · prototype

```
EFrameRangeType UMetaHumanPerformance::GetExcludedFrame(int32 InFrameNumber) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482416)

<a id="sym-483024"></a>

## UMetaHumanPerformance::GetSkelMeshReferenceBoneLocation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 626 · prototype

```
FVector UMetaHumanPerformance::GetSkelMeshReferenceBoneLocation(USkeletalMeshComponent * InSkelMeshComponent,const FName & InBoneName)
```

[Разбор связанной реализации](symbols-0483.md#sym-482417)

Комментарий исходника

```
Returns a bone position in the reference skeleton - used to account for variations in the heights of different MetaHumans
```

<a id="sym-483025"></a>

## UMetaHumanPerformance::EstimateFocalLength

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 629 · prototype

```
bool UMetaHumanPerformance::EstimateFocalLength(FString & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0483.md#sym-482418)

Комментарий исходника

```
Estimate the focal length of the footage
```

<a id="sym-483026"></a>

## UMetaHumanPerformance::AudioDrivenHeadPoseTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 631 · prototype

```
UE_INTERNAL FTransform UMetaHumanPerformance::AudioDrivenHeadPoseTransform(const FTransform & InHeadBonePose) const
```

Реализация для этой записи пока не установлена.

<a id="sym-483027"></a>

## UMetaHumanPerformance::AudioDrivenHeadPoseTransformInverse

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 632 · prototype

```
UE_INTERNAL FTransform UMetaHumanPerformance::AudioDrivenHeadPoseTransformInverse(const FTransform & InRootBonePose) const
```

Реализация для этой записи пока не установлена.

<a id="sym-483028"></a>

## UMetaHumanPerformance::HasSolverHierarchicalDefinitionsPlusChinCompressConfig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 636 · prototype

```
bool UMetaHumanPerformance::HasSolverHierarchicalDefinitionsPlusChinCompressConfig() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482424)

Комментарий исходника

```
returns true if we have a valid SolverHierarchicalDefinitionsPlusChinCompressConfig, false otherwise (needed for back-compatibility with old configs)
```

<a id="sym-483029"></a>

## UMetaHumanPerformance::ShouldFilterControlRigAsset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 642 · prototype

```
bool UMetaHumanPerformance::ShouldFilterControlRigAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0483.md#sym-482347)

Комментарий исходника

```
Returns true if the given asset should be filtered out from the Control Rig asset picker.
```

<a id="sym-483030"></a>

## UMetaHumanPerformance::ShouldFilterVisualizationObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 645 · prototype

```
bool UMetaHumanPerformance::ShouldFilterVisualizationObject(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0483.md#sym-482348)

<a id="sym-483031"></a>

## UMetaHumanPerformance::StartPipelineStage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 690 · prototype

```
void UMetaHumanPerformance::StartPipelineStage()
```

[Разбор связанной реализации](symbols-0483.md#sym-482365)

<a id="sym-483032"></a>

## UMetaHumanPerformance::SendTelemetryForProcessFootageRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 691 · prototype

```
void UMetaHumanPerformance::SendTelemetryForProcessFootageRequest(TSharedPtr<const UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

[Разбор связанной реализации](symbols-0483.md#sym-482367)

<a id="sym-483033"></a>

## UMetaHumanPerformance::FrameComplete

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 698 · prototype

```
void UMetaHumanPerformance::FrameComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

[Разбор связанной реализации](symbols-0483.md#sym-482382)

<a id="sym-483034"></a>

## UMetaHumanPerformance::ProcessComplete

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 699 · prototype

```
void UMetaHumanPerformance::ProcessComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

[Разбор связанной реализации](symbols-0483.md#sym-482383)

<a id="sym-483035"></a>

## UMetaHumanPerformance::AddSpeechToAnimSolveToPipeline

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 701 · prototype

```
void UMetaHumanPerformance::AddSpeechToAnimSolveToPipeline(UE::MetaHuman::Pipeline::FPipeline & InPipeline,TSharedPtr<UE::MetaHuman::Pipeline::FSpeechToAnimNode> InSpeechAnimNode,FString & OutAnimationResultsPinName)
```

[Разбор связанной реализации](symbols-0483.md#sym-482372)

<a id="sym-483036"></a>

## UMetaHumanPerformance::AddTongueSolveToPipeline

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 702 · prototype

```
void UMetaHumanPerformance::AddTongueSolveToPipeline(UE::MetaHuman::Pipeline::FPipeline & InPipeline,TSharedPtr<UE::MetaHuman::Pipeline::FSpeechToAnimNode> InTongueSolveNode,TSharedPtr<UE::MetaHuman::Pipeline::FNode> InInputNode,TSharedPtr<UE::MetaHuman::Pipeline::FDropFrameNode> InDropFrameNode,TSharedPtr<UE::MetaHuman::Pipeline::FNode> & OutAnimationResultsNode,FString & OutAnimationResultsPinName)
```

[Разбор связанной реализации](symbols-0483.md#sym-482373)

<a id="sym-483037"></a>

## UMetaHumanPerformance::ResetOutput

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 705 · prototype

```
void UMetaHumanPerformance::ResetOutput(bool bInWholeSequence)
```

[Разбор связанной реализации](symbols-0483.md#sym-482384)

<a id="sym-483038"></a>

## UMetaHumanPerformance::UpdateFrameRanges

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 712 · prototype

```
void UMetaHumanPerformance::UpdateFrameRanges()
```

[Разбор связанной реализации](symbols-0483.md#sym-482358)

<a id="sym-483039"></a>

## UMetaHumanPerformance::CalculateAudioProcessingOffset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 713 · prototype

```
float UMetaHumanPerformance::CalculateAudioProcessingOffset()
```

[Разбор связанной реализации](symbols-0483.md#sym-482359)

<a id="sym-483040"></a>

## UMetaHumanPerformance::LoadDefaultTracker

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 718 · prototype

```
void UMetaHumanPerformance::LoadDefaultTracker()
```

[Разбор связанной реализации](symbols-0483.md#sym-482404)

<a id="sym-483041"></a>

## UMetaHumanPerformance::LoadDefaultSolver

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 719 · prototype

```
void UMetaHumanPerformance::LoadDefaultSolver()
```

[Разбор связанной реализации](symbols-0483.md#sym-482405)

<a id="sym-483042"></a>

## UMetaHumanPerformance::LoadDefaultControlRig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 720 · prototype

```
void UMetaHumanPerformance::LoadDefaultControlRig()
```

[Разбор связанной реализации](symbols-0483.md#sym-482406)

<a id="sym-483043"></a>

## UMetaHumanPerformance::UpdateCaptureDataConfigName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 722 · prototype

```
void UMetaHumanPerformance::UpdateCaptureDataConfigName()
```

[Разбор связанной реализации](symbols-0483.md#sym-482408)

<a id="sym-483044"></a>

## UMetaHumanPerformance::OnCaptureDataInternalsChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 723 · prototype

```
void UMetaHumanPerformance::OnCaptureDataInternalsChanged()
```

[Разбор связанной реализации](symbols-0483.md#sym-482409)

<a id="sym-483045"></a>

## UMetaHumanPerformance::SubscribeFootageObserver

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 727 · prototype

```
void UMetaHumanPerformance::SubscribeFootageObserver(UFootageCaptureData * InFootage)
```

[Разбор связанной реализации](symbols-0483.md#sym-482337)

Комментарий исходника

```
Wrappers around AddUObject / RemoveAll that keep SubscribedFootageCaptureData
in sync with the real registration.
```

<a id="sym-483046"></a>

## UMetaHumanPerformance::UnsubscribeFootageObserver

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 728 · prototype

```
void UMetaHumanPerformance::UnsubscribeFootageObserver(UFootageCaptureData * InFootage)
```

[Разбор связанной реализации](symbols-0483.md#sym-482338)

<a id="sym-483047"></a>

## UMetaHumanPerformance::CreateSequencedImageTrackInfos

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 735 · prototype

```
TArray<UE::MetaHuman::FSequencedImageTrackInfo> UMetaHumanPerformance::CreateSequencedImageTrackInfos()
```

[Разбор связанной реализации](symbols-0483.md#sym-482357)

<a id="sym-483048"></a>

## UMetaHumanPerformance::FootageCaptureDataViewLookupsAreValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 736 · prototype

```
bool UMetaHumanPerformance::FootageCaptureDataViewLookupsAreValid() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482423)

<a id="sym-483049"></a>

## UMetaHumanPerformance::EstimateFocalLengthFrameComplete

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 772 · prototype

```
void UMetaHumanPerformance::EstimateFocalLengthFrameComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

[Разбор связанной реализации](symbols-0483.md#sym-482419)

<a id="sym-483050"></a>

## UMetaHumanPerformance::EstimateFocalLengthProcessComplete

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 773 · prototype

```
void UMetaHumanPerformance::EstimateFocalLengthProcessComplete(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

[Разбор связанной реализации](symbols-0483.md#sym-482420)

<a id="sym-483051"></a>

## UMetaHumanPerformance::HasFrameRateNominatorEqualZero

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 775 · prototype

```
bool UMetaHumanPerformance::HasFrameRateNominatorEqualZero()
```

[Разбор связанной реализации](symbols-0483.md#sym-482334)

<a id="sym-483052"></a>

## UMetaHumanPerformance::HasEmptyProcessingLimits

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 779 · prototype

```
bool UMetaHumanPerformance::HasEmptyProcessingLimits() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482335)

Комментарий исходника

```
Sentinel for "no source data is loaded yet" - the active source yields no
usable frame range.
```

<a id="sym-483053"></a>

## UMetaHumanPerformance::ApplySourceDataChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 781 · prototype

```
void UMetaHumanPerformance::ApplySourceDataChange()
```

[Разбор связанной реализации](symbols-0483.md#sym-482336)

<a id="sym-483054"></a>

## UMetaHumanPerformance::SetFaceTrackingModels

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformance.h, строка 783 · prototype

```
void UMetaHumanPerformance::SetFaceTrackingModels()
```

[Разбор связанной реализации](symbols-0483.md#sym-482340)

<a id="sym-483055"></a>

## UMetaHumanPerformanceExportAnimationSettings::UMetaHumanPerformanceExportAnimationSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 55 · function

```
UMetaHumanPerformanceExportAnimationSettings::UMetaHumanPerformanceExportAnimationSettings()
```

AST · строки 55–63

```
56 Инициализирует — : bEnableHeadMovement(true) , bShowExportDialog(true) , bAutoSaveAnimSequence(true) , bFortniteCompatibility(true) , ExportRange(EPerformanceExportRange::WholeSequence) , bExportFace(true) , bRemoveRedundantCurveKeys(true)
63 Пустое тело функции.
```

<a id="sym-483056"></a>

## UMetaHumanPerformanceExportAnimationSettings::GetTargetSkeleton

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 151 · prototype

```
UE_API USkeleton * UMetaHumanPerformanceExportAnimationSettings::GetTargetSkeleton() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482641)

Комментарий исходника

```
Returns the target Skeleton derived from TargetSkeletonOrSkeletalMesh
```

<a id="sym-483057"></a>

## UMetaHumanPerformanceExportAnimationSettings::IsTargetSkeletonCompatible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 158 · prototype

```
UE_API bool UMetaHumanPerformanceExportAnimationSettings::IsTargetSkeletonCompatible(const TSet<FString> & InCurves,TArray<FString> & OutMissingCurvesInSkeleton) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482642)

Комментарий исходника

```
Checks if the Target Skeleton set in TargetSkeletonOrSkeletalMesh may have compatibility issues.
The compatibility test will check if the the skeleton has all the requested curves and will return the missing curves in OutMissingCurvesInSkeleton.
```

<a id="sym-483058"></a>

## UMetaHumanPerformanceExportAnimationSettings::IsBodyTrackerEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 161 · prototype

```
bool UMetaHumanPerformanceExportAnimationSettings::IsBodyTrackerEnabled() const
```

[Разбор связанной реализации](symbols-0483.md#sym-482643)

<a id="sym-483059"></a>

## UMetaHumanPerformanceExportAnimationSettings::ShouldFilterTargetAsset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 165 · prototype

```
bool UMetaHumanPerformanceExportAnimationSettings::ShouldFilterTargetAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0483.md#sym-482644)

Комментарий исходника

```
Asset picker filter for TargetSkeletonOrSkeletalMesh. When exporting body, only Skeletal Meshes are valid targets.
```

<a id="sym-483060"></a>

## UMetaHumanPerformanceExportLevelSequenceSettings::UMetaHumanPerformanceExportLevelSequenceSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 180 · function

```
UMetaHumanPerformanceExportLevelSequenceSettings::UMetaHumanPerformanceExportLevelSequenceSettings()
```

AST · строки 180–197

```
181 Инициализирует — : bShowExportDialog(true) , bExportVideoTrack(true) , bExportDepthTrack(false) , bExportAudioTrack(true) , bExportImagePlane(true) , bExportDepthMesh(false) , bExportCamera(true) , bApplyLensDistortion(false) , bMatchCameraAspectRatioToOriginalFootage(false) , bExportIdentity(true) , bExportControlRigTrack(true) , bEnableControlRigHeadMovement(true) , bExportTransformTrack(true) , bKeepFrameRange(true) , bEnableMetaHumanHeadMovement(true) , bRemoveRedundantKeys(true)
197 Пустое тело функции.
```

<a id="sym-483061"></a>

## UMetaHumanPerformanceExportUtils::GetExportAnimationSequenceSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 302 · prototype

```
UE_API UMetaHumanPerformanceExportAnimationSettings * UMetaHumanPerformanceExportUtils::GetExportAnimationSequenceSettings(const class UMetaHumanPerformance * InPerformance)
```

[Разбор связанной реализации](symbols-0483.md#sym-482645)

Комментарий исходника

```
Returns a UMetaHumanPerformanceExportAnimationSettings configured based on the given Performance
```

<a id="sym-483062"></a>

## UMetaHumanPerformanceExportUtils::GetExportLevelSequenceSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 306 · prototype

```
UE_API UMetaHumanPerformanceExportLevelSequenceSettings * UMetaHumanPerformanceExportUtils::GetExportLevelSequenceSettings(const class UMetaHumanPerformance * InPerformance)
```

[Разбор связанной реализации](symbols-0483.md#sym-482646)

Комментарий исходника

```
Returns a UMetaHumanPerformanceExportLevelSequenceSettings configured based on the given Performance
```

<a id="sym-483063"></a>

## UMetaHumanPerformanceExportUtils::ExportAnimationSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 310 · prototype

```
UE_API class UAnimSequence * UMetaHumanPerformanceExportUtils::ExportAnimationSequence(class UMetaHumanPerformance * InPerformance,UMetaHumanPerformanceExportAnimationSettings * InExportSettings=nullptr)
```

[Разбор связанной реализации](symbols-0483.md#sym-482647)

Комментарий исходника

```
Exports an animation sequence from a Performance using the given settings
```

<a id="sym-483064"></a>

## UMetaHumanPerformanceExportUtils::ExportLevelSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 314 · prototype

```
UE_API class ULevelSequence * UMetaHumanPerformanceExportUtils::ExportLevelSequence(class UMetaHumanPerformance * InPerformance,UMetaHumanPerformanceExportLevelSequenceSettings * InExportSettings=nullptr)
```

[Разбор связанной реализации](symbols-0483.md#sym-482653)

Комментарий исходника

```
Exports a Level Sequence from a Performance using the given settings object
```

<a id="sym-483065"></a>

## UMetaHumanPerformanceExportUtils::BakeControlRigAnimationData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 317 · prototype

```
UE_API void UMetaHumanPerformanceExportUtils::BakeControlRigAnimationData(class UMetaHumanPerformance * InPerformance,class UMovieSceneSequence * InSequence,int32 InFrameNumber,class UMovieSceneControlRigParameterSection * InControlRigSection,const FTransform & InReferenceFrameRootPose,ERichCurveInterpMode InCurveInterpolation=RCIM_Constant,class UControlRig * InRecordControlRig=nullptr,const FVector & InVisualizeMeshHeightOffset=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-0483.md#sym-482659)

Комментарий исходника

```
Bake Control Rig animation data of a particular frame from a Performance in the given Control Rig section
```

<a id="sym-483066"></a>

## UMetaHumanPerformanceExportUtils::BakeTransformAnimationData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 320 · prototype

```
UE_API void UMetaHumanPerformanceExportUtils::BakeTransformAnimationData(class UMetaHumanPerformance * InPerformance,class UMovieSceneSequence * InSequence,int32 InFrameNumber,class UMovieScene3DTransformSection * InTransformSection,ERichCurveInterpMode InCurveInterpolation=RCIM_Constant,const FTransform & InOffsetTransform=FTransform::Identity,const FVector & InVisualizeMeshHeightOffset=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-0483.md#sym-482660)

Комментарий исходника

```
Bake Transform animation data of a particular frame from a Performance in the given 3D Transform section
```

<a id="sym-483067"></a>

## UMetaHumanPerformanceExportUtils::SetHeadControlSwitchEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 323 · prototype

```
UE_API void UMetaHumanPerformanceExportUtils::SetHeadControlSwitchEnabled(class UMovieSceneControlRigParameterTrack * InControlRigTrack,bool bInEnableHeadControl)
```

[Разбор связанной реализации](symbols-0483.md#sym-482662)

Комментарий исходника

```
Enables or disables the HeadControlSwitch in the given control rig track
```

<a id="sym-483068"></a>

## UMetaHumanPerformanceExportUtils::CanExportFaceAnimation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 325 · prototype

```
UE_API bool UMetaHumanPerformanceExportUtils::CanExportFaceAnimation(const class UMetaHumanPerformance * InPerformance)
```

[Разбор связанной реализации](symbols-0483.md#sym-482670)

<a id="sym-483069"></a>

## UMetaHumanPerformanceExportUtils::CanExportBodyAnimation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 326 · prototype

```
UE_API bool UMetaHumanPerformanceExportUtils::CanExportBodyAnimation(const class UMetaHumanPerformance * InPerformance)
```

[Разбор связанной реализации](symbols-0483.md#sym-482671)

<a id="sym-483070"></a>

## UMetaHumanPerformanceExportUtils::CanExportHeadMovement

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 327 · prototype

```
UE_API bool UMetaHumanPerformanceExportUtils::CanExportHeadMovement(const class UMetaHumanPerformance * InPerformance)
```

[Разбор связанной реализации](symbols-0483.md#sym-482672)

<a id="sym-483071"></a>

## UMetaHumanPerformanceExportUtils::CanExportVideoTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 328 · prototype

```
UE_API bool UMetaHumanPerformanceExportUtils::CanExportVideoTrack(const class UMetaHumanPerformance * InPerformance)
```

[Разбор связанной реализации](symbols-0483.md#sym-482673)

<a id="sym-483072"></a>

## UMetaHumanPerformanceExportUtils::CanExportDepthTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 329 · prototype

```
UE_API bool UMetaHumanPerformanceExportUtils::CanExportDepthTrack(const class UMetaHumanPerformance * InPerformance)
```

[Разбор связанной реализации](symbols-0483.md#sym-482674)

<a id="sym-483073"></a>

## UMetaHumanPerformanceExportUtils::CanExportAudioTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 330 · prototype

```
UE_API bool UMetaHumanPerformanceExportUtils::CanExportAudioTrack(const class UMetaHumanPerformance * InPerformance)
```

[Разбор связанной реализации](symbols-0483.md#sym-482675)

<a id="sym-483074"></a>

## UMetaHumanPerformanceExportUtils::CanExportIdentity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 331 · prototype

```
UE_API bool UMetaHumanPerformanceExportUtils::CanExportIdentity(const class UMetaHumanPerformance * InPerformance)
```

[Разбор связанной реализации](symbols-0483.md#sym-482676)

<a id="sym-483075"></a>

## UMetaHumanPerformanceExportUtils::CanExportLensDistortion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 332 · prototype

```
UE_API bool UMetaHumanPerformanceExportUtils::CanExportLensDistortion(const class UMetaHumanPerformance * InPerformance)
```

[Разбор связанной реализации](symbols-0483.md#sym-482677)

<a id="sym-483076"></a>

## UMetaHumanPerformanceExportUtils::GetBoneGlobalTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 335 · prototype

```
UE_API bool UMetaHumanPerformanceExportUtils::GetBoneGlobalTransform(const class USkeleton * InSkeleton,const FName & InBoneName,FTransform & OutTransform)
```

[Разбор связанной реализации](symbols-0483.md#sym-482656)

Комментарий исходника

```
Calculates the global transform of a bone in a given reference skeleton. Returns false if the requested bone was not found in the Skeleton
```

<a id="sym-483077"></a>

## UMetaHumanPerformanceExportUtils::RecordControlRigKeys

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 340 · prototype

```
UE_API void UMetaHumanPerformanceExportUtils::RecordControlRigKeys(class UMovieSceneControlRigParameterSection * InSection,FFrameNumber InFrameNumber,class UControlRig * InControlRig,ERichCurveInterpMode InCurveInterpolation=RCIM_Constant)
```

[Разбор связанной реализации](symbols-0483.md#sym-482657)

Комментарий исходника

```
Function used to record the given ControlRig controls in the section for the given frame number
```

<a id="sym-483078"></a>

## UMetaHumanPerformanceExportUtils::RecordAnimationSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 343 · prototype

```
UE_API bool UMetaHumanPerformanceExportUtils::RecordAnimationSequence(const TArray<UObject * > & InNewAssets,class UMetaHumanPerformance * InPerformance,UMetaHumanPerformanceExportAnimationSettings * InExportSettings)
```

[Разбор связанной реализации](symbols-0483.md#sym-482663)

Комментарий исходника

```
Function used to record the animation sequence once the new Animation Sequence asset is created
```

<a id="sym-483079"></a>

## UMetaHumanPerformanceExportUtils::PromptBodyCompatibilitySkeleton

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 345 · prototype

```
UE_API void UMetaHumanPerformanceExportUtils::PromptBodyCompatibilitySkeleton(USkeleton * InBodySkeleton)
```

[Разбор связанной реализации](symbols-0483.md#sym-482668)

<a id="sym-483080"></a>

## UMetaHumanPerformanceExportUtils::BakeControlRigTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 360 · prototype

```
UE_API void UMetaHumanPerformanceExportUtils::BakeControlRigTrack(const FBakeControlRigTrackParams & InParams)
```

[Разбор связанной реализации](symbols-0483.md#sym-482651)

Комментарий исходника

```
Internal helper function to bake the Animation data from a MetaHuman Performance into a Control Rig Track
```

<a id="sym-483081"></a>

## UMetaHumanPerformanceExportUtils::ApplyNeutralPoseCalibration

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPerformance/Public/MetaHumanPerformanceExportUtils.h, строка 363 · prototype

```
UE_API bool UMetaHumanPerformanceExportUtils::ApplyNeutralPoseCalibration(const UMetaHumanPerformance * InPerformance,const int32 InFrameNumber,FFrameAnimationData & InOutAnimationFrame)
```

[Разбор связанной реализации](symbols-0483.md#sym-482678)

Комментарий исходника

```
Apply neutral pose calibration
```

<a id="sym-483082"></a>

## DoesNNEAssetExist

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/DoesNNEAssetExist.cpp, строка 9 · function

```
bool DoesNNEAssetExist(const FString & InAssetPath)
```

AST · строки 9–23

```
12 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
14 Объявляет — FARFilter AssetFilter;
15 Вызывает AssetFilter.PackagePaths.Add("/Game")
16 Записывает в AssetFilter.bRecursivePaths значение true
17 Вызывает AssetFilter.ClassPaths.Add(UNNEModelData::StaticClass()->GetClassPathName())
18 Вызывает AssetFilter.PackageNames.Add(FName(*InAssetPath))
20 Объявляет — TArray<FAssetData> AssetData;
21 Вызывает AssetRegistryModule.Get().GetAssets(AssetFilter, AssetData)
22 Возвращает AssetData.Num() > 0
```

<a id="sym-483083"></a>

## FMetaHumanPipelineModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/MetaHumanPipelineModule.cpp, строка 5 · function

```
void FMetaHumanPipelineModule::StartupModule()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-483084"></a>

## FMetaHumanPipelineModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/MetaHumanPipelineModule.cpp, строка 9 · function

```
void FMetaHumanPipelineModule::ShutdownModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-483085"></a>

## FMetaHumanPipelineModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/MetaHumanPipelineModule.h, строка 12 · prototype

```
void FMetaHumanPipelineModule::StartupModule()
```

[Разбор связанной реализации](symbols-0484.md#sym-483083)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-483086"></a>

## FMetaHumanPipelineModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/MetaHumanPipelineModule.h, строка 13 · prototype

```
void FMetaHumanPipelineModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0484.md#sym-483084)

<a id="sym-483087"></a>

## UE::MetaHuman::Pipeline::FAnimationMergeNode::FAnimationMergeNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/AnimationUtilNodes.cpp, строка 8 · function

```
UE::MetaHuman::Pipeline::FAnimationMergeNode::FAnimationMergeNode(const FString & InName)
```

AST · строки 8–13

```
8 Инициализирует — : FNode("AnimationMerge", InName)
10 Вызывает Pins.Add(FPin("Animation In 1", EPinDirection::Input, EPinType::Animation, 0))
11 Вызывает Pins.Add(FPin("Animation In 2", EPinDirection::Input, EPinType::Animation, 1))
12 Вызывает Pins.Add(FPin("Animation Out", EPinDirection::Output, EPinType::Animation))
```

<a id="sym-483088"></a>

## UE::MetaHuman::Pipeline::FAnimationMergeNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/AnimationUtilNodes.cpp, строка 15 · function

```
bool UE::MetaHuman::Pipeline::FAnimationMergeNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 15–66

```
17 Объявляет — const FFrameAnimationData& Animation0 = InPipelineData->GetData<FFrameAnimationData>(Pins[0]);
18 Объявляет — const FFrameAnimationData& Animation1 = InPipelineData->GetData<FFrameAnimationData>(Pins[1]);
20 Объявляет — FFrameAnimationData Output;
22 Если (Animation0.AnimationQuality == EFrameAnimationQuality::Undefined && Animation1.AnimationQuality == EFrameAnimationQuality::Undefined)
24   Вызывает UE_LOGF(LogMetaHumanPipeline, Warning, "Both animation inputs (%ls and %ls) are invalid", *Animation0Name, *Animation1Name)
25   Записывает в Output значение Animation0
27 Иначе
27   Если (Animation0.AnimationQuality != EFrameAnimationQuality::Undefined && Animation1.AnimationQuality == EFrameAnimationQuality::Undefined)
29     Вызывает UE_LOGF(LogMetaHumanPipeline, Warning, "Second animation input (%ls) is invalid", *Animation1Name)
30     Записывает в Output значение Animation0
32   Иначе
32     Если (Animation0.AnimationQuality == EFrameAnimationQuality::Undefined && Animation1.AnimationQuality != EFrameAnimationQuality::Undefined)
34       Вызывает UE_LOGF(LogMetaHumanPipeline, Warning, "First animation input (%ls) is invalid", *Animation0Name)
35       Записывает в Output значение Animation1
37     Иначе
39       Записывает в Output значение Animation0
41       Перебор — for (const auto& Control : Animation1.AnimationData)
43         Если (Output.AnimationData.Contains(Control.Key))
45           Записывает в Output.AnimationData[Control.Key] значение Control.Value
47         Иначе
49           Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::UnknownControlValue)
50           Вызывает InPipelineData->SetErrorNodeMessage(TEXT("Unknown control value: ") + Control.Key)
51           Возвращает false
55       Если (Output.AudioProcessingMode == EAudioProcessingMode::Undefined)
57         Записывает в Output.AudioProcessingMode значение Animation1.AudioProcessingMode
60       Записывает в Output.AnimationQuality значение FMath::Min(Animation0.AnimationQuality, Animation1.AnimationQuality)
63 Вызывает InPipelineData->SetData<FFrameAnimationData>(Pins[2], MoveTemp(Output))
65 Возвращает true
```

<a id="sym-483089"></a>

## UE::MetaHuman::Pipeline::FDropFrameNode::FDropFrameNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/ControlUtilNodes.cpp, строка 8 · function

```
UE::MetaHuman::Pipeline::FDropFrameNode::FDropFrameNode(const FString & InName)
```

AST · строки 8–10

```
8 Инициализирует — : FNode("DropFrame", InName)
9 Пустое тело функции.
```

<a id="sym-483090"></a>

## UE::MetaHuman::Pipeline::FDropFrameNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/ControlUtilNodes.cpp, строка 12 · function

```
bool UE::MetaHuman::Pipeline::FDropFrameNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 12–31

```
14 Объявляет — bool bDropFrame = false;
16 Объявляет — const int32 FrameNumber = InPipelineData->GetFrameNumber();
18 Записывает в bDropFrame значение (DropEvery > 0 && FrameNumber % DropEvery == 0)
20 Если (!bDropFrame)
22   Записывает в bDropFrame значение FFrameRange::ContainsFrame(FrameNumber, ExcludedFrames)
25 Если (bDropFrame)
27   Вызывает InPipelineData->SetDropFrame(true)
30 Возвращает true
```

<a id="sym-483091"></a>

## UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::FDepthMapDiagnosticsNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/DepthMapDiagnosticsNode.cpp, строка 15 · function

```
UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::FDepthMapDiagnosticsNode(const FString & InName)
```

AST · строки 15–22

```
15 Инициализирует — : FNode("DepthMapDiagnostics", InName)
17 Вызывает Pins.Add(FPin("UE Image In", EPinDirection::Input, EPinType::UE_Image))
18 Вызывает Pins.Add(FPin("Contours In", EPinDirection::Input, EPinType::Contours))
19 Вызывает Pins.Add(FPin("Depth In", EPinDirection::Input, EPinType::Depth))
20 Вызывает Pins.Add(FPin("Depth Calib In", EPinDirection::Input, EPinType::Calibration, 0, true /* bPassthrough */, true /* bOptional */))
21 Вызывает Pins.Add(FPin("DepthMap Diagnostics Out", EPinDirection::Output, EPinType::DepthMapDiagnostics))
```

<a id="sym-483092"></a>

## UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/DepthMapDiagnosticsNode.cpp, строка 24 · function

```
bool UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 24–55

```
26 Если (IModularFeatures::Get().IsModularFeatureAvailable(IFaceTrackerNodeImplFactory::GetModularFeatureName()))
28   Объявляет — IFaceTrackerNodeImplFactory& DepthMapDiagnosticsImplFactory = IModularFeatures::Get().GetModularFeature<IFaceTrackerNodeImplFactory>(IFaceTrackerNodeImplFactory::GetModularFeatureName());
29   Записывает в Diagnostics значение DepthMapDiagnosticsImplFactory.CreateDepthMapImplementor()
32 Если (!Diagnostics.IsValid())
34   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
35   Вызывает InPipelineData->SetErrorNodeMessage("Depth Processing plugin is not enabled")
36   Возвращает false
39 Если (Calibrations.Num() != 2 && Calibrations.Num() != 3)
41   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
42   Объявляет — FString Message = FString::Format(TEXT("Must have 2 or 3 calibrations. Found {0}"), { Calibrations.Num() });
43   Вызывает InPipelineData->SetErrorNodeMessage(Message)
44   Возвращает false
47 Если (!Diagnostics->Init(Calibrations))
49   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
50   Вызывает InPipelineData->SetErrorNodeMessage("Failed to initialize depthmap diagnostics")
51   Возвращает false
54 Возвращает true
```

<a id="sym-483093"></a>

## UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/DepthMapDiagnosticsNode.cpp, строка 57 · function

```
bool UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 57–130

```
59 Если (!Pins[3].Address.IsEmpty() && InPipelineData->HasData<FCalibrationDataType>(Pins[3].Address))
61   Если (!Calibrations.ContainsByPredicate([](const FCameraCalibration& InCalib) { return InCalib.CameraType == FCameraCalibration::Depth; }))
67     Объявляет — FCalibrationDataType CalibrationDataType = InPipelineData->GetData<FCalibrationDataType>(Pins[3].Address);
69     Если (CalibrationDataType.CameraType == FCalibrationDataType::Depth)
71       Вызывает Calibrations.Add(FDepthGenerateNode::ConvertCalibrationDataType(CalibrationDataType))
73     Иначе
75       Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
76       Вызывает InPipelineData->SetErrorNodeMessage("Provided calibration must be a depth calibration")
77       Возвращает false
80     Если (!Diagnostics->Init(Calibrations))
82       Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
83       Вызывает InPipelineData->SetErrorNodeMessage("Failed to initialize depthmap diagnostics")
84       Возвращает false
89 Объявляет — const FCameraCalibration* DepthCalibrationPtr = Calibrations.FindByPredicate([](const FCameraCalibration& InCalibration) { return InCalibration.CameraType == FCameraCalibration::Depth; });
94 Если (!DepthCalibrationPtr)
96   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToFindCalibration)
97   Вызывает InPipelineData->SetErrorNodeMessage("Failed to find the calibration for the depth camera")
98   Возвращает false
101 Объявляет — const FCameraCalibration& DepthCalibration = *DepthCalibrationPtr;
103 Объявляет — const FUEImageDataType& Image = InPipelineData->GetData<FUEImageDataType>(Pins[0]);
104 Объявляет — const FFrameTrackingContourData& Contours = InPipelineData->GetData<FFrameTrackingContourData>(Pins[1]);
105 Объявляет — const FDepthDataType& Depth = InPipelineData->GetData<FDepthDataType>(Pins[2]);
107 Объявляет — TMap<FString, const unsigned char*> ImageDataMap;
108 Объявляет — TMap<FString, const FFrameTrackingContourData*> LandmarkMap;
109 Объявляет — TMap<FString, const float*> DepthDataMap;
111 Вызывает ImageDataMap.Add(Camera, Image.Data.GetData())
112 Вызывает LandmarkMap.Add(Camera, &Contours)
112 Вызывает LandmarkMap.Add(Camera, &Contours)
114 Вызывает DepthDataMap.Add(DepthCalibration.CameraId, Depth.Data.GetData())
116 Объявляет — TMap<FString, FDepthMapDiagnosticsResult> OutputDiagnostics;
118 Если (!Diagnostics->CalcDiagnostics(ImageDataMap, LandmarkMap, DepthDataMap, OutputDiagnostics))
122   Объявляет — int32 FrameNumber = InPipelineData->GetFrameNumber();
123   Вызывает UE_LOGF(LogMetaHumanPipeline, Warning, "Failed to calculate depthmap diagnostics for frame %d", FrameNumber)
124   Вызывает OutputDiagnostics.Add(DepthCalibration.CameraId, {})
127 Вызывает InPipelineData->SetData<TMap<FString, FDepthMapDiagnosticsResult>>(Pins[4], MoveTemp(OutputDiagnostics))
129 Возвращает true
```

<a id="sym-483094"></a>

## UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::Process::__anon463b38480102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/DepthMapDiagnosticsNode.cpp, строка 62 · function

```
UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::Process::__anon463b38480102(const FCameraCalibration& InCalib)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — []
63 Возвращает InCalib.CameraType == FCameraCalibration::Depth
```

<a id="sym-483095"></a>

## UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::Process::__anon463b38480202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/DepthMapDiagnosticsNode.cpp, строка 90 · function

```
UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::Process::__anon463b38480202(const FCameraCalibration& InCalibration)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — []
91 Возвращает InCalibration.CameraType == FCameraCalibration::Depth
```

<a id="sym-483096"></a>

## UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/DepthMapDiagnosticsNode.cpp, строка 132 · function

```
bool UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 132–137

```
134 Записывает в Diagnostics значение nullptr
136 Возвращает true
```

<a id="sym-483097"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerStereoNode::FFaceTrackerStereoNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 20 · function

```
UE::MetaHuman::Pipeline::FFaceTrackerStereoNode::FFaceTrackerStereoNode(const FString & InName)
```

AST · строки 20–27

```
20 Инициализирует — : FNode("FaceTrackerStereo", InName)
22 Вызывает Pins.Add(FPin("UE Image 0 In", EPinDirection::Input, EPinType::UE_Image, 0))
23 Вызывает Pins.Add(FPin("Contours 0 In", EPinDirection::Input, EPinType::Contours, 0))
24 Вызывает Pins.Add(FPin("UE Image 1 In", EPinDirection::Input, EPinType::UE_Image, 1))
25 Вызывает Pins.Add(FPin("Contours 1 In", EPinDirection::Input, EPinType::Contours, 1))
26 Вызывает Pins.Add(FPin("Animation Out", EPinDirection::Output, EPinType::Animation))
```

<a id="sym-483098"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerStereoNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 29 · function

```
bool UE::MetaHuman::Pipeline::FFaceTrackerStereoNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST с фрагментами · строки 29–120

```
31 Если (IModularFeatures::Get().IsModularFeatureAvailable(IFaceTrackerNodeImplFactory::GetModularFeatureName()))
33   Объявляет — IFaceTrackerNodeImplFactory& FaceTrackerImplFactory = IModularFeatures::Get().GetModularFeature<IFaceTrackerNodeImplFactory>(IFaceTrackerNodeImplFactory::GetModularFeatureName());
34   Записывает в Tracker значение FaceTrackerImplFactory.CreateFaceTrackerImplementor()
37 Если (!Tracker.IsValid() || !Tracker->Init(SolverTemplateData, SolverConfigData, {}, InPipelineData->GetUseGPU()))
39   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
40   Вызывает InPipelineData->SetErrorNodeMessage("Failed to initialize the tracker")
41   Возвращает false
44 Если (Calibrations.Num() != 2)
46   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
47   Вызывает InPipelineData->SetErrorNodeMessage("Must have 2 cameras")
48   Возвращает false
51 Объявляет — bool bLoadedDNA = false;
53 Если (DNAReader.IsValid())
55   Записывает в bLoadedDNA значение Tracker->LoadDNA(DNAReader)
57 Иначе
57   Если (!DNAFile.IsEmpty())
59     Записывает в bLoadedDNA значение Tracker->LoadDNA(DNAFile)
61   Иначе
63     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // fallback if (!DNAAsset.IsExplicitlyNull())
67     Если (DNAAsset.IsValid())
69       Записывает в bLoadedDNA значение Tracker->LoadDNA(DNAAsset.Get())
72     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
75 Если (!bLoadedDNA)
77   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
78   Вызывает InPipelineData->SetErrorNodeMessage("Failed to load dna file")
79   Возвращает false
82 Если (!Tracker->SetCameras(Calibrations))
84   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
85   Вызывает InPipelineData->SetErrorNodeMessage("Failed to set cameras")
86   Возвращает false
89 Если (!Tracker->ResetTrack(0, 2000, {}))
91   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
92   Вызывает InPipelineData->SetErrorNodeMessage("Failed to reset track")
93   Возвращает false
96 Объявляет — TMap<FString, TPair<float, float>> Ranges;
97 Объявляет — TArray<TPair<FString, FString>> Pairs;
99 Вызывает Ranges.Add(Calibrations[0].CameraId, TPair<float, float>(10.0, 25.0))
100 Вызывает Ranges.Add(Calibrations[1].CameraId, TPair<float, float>(10.0, 25.0))
101 Вызывает Pairs.Add(TPair<FString, FString>(Calibrations[0].CameraId, Calibrations[1].CameraId))
103 Если (!Tracker->SetCameraRanges(Ranges))
105   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
106   Вызывает InPipelineData->SetErrorNodeMessage("Failed to set camera range")
107   Возвращает false
110 Если (!Tracker->SetStereoCameraPairs(Pairs))
112   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
113   Вызывает InPipelineData->SetErrorNodeMessage("Failed to set stereo pairs")
114   Возвращает false
119 Возвращает true
```

<a id="sym-483099"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerStereoNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 122 · function

```
bool UE::MetaHuman::Pipeline::FFaceTrackerStereoNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 122–181

```
124 Объявляет — const FUEImageDataType& Image0 = InPipelineData->GetData<FUEImageDataType>(Pins[0]);
125 Объявляет — const FFrameTrackingContourData& Contours0 = InPipelineData->GetData<FFrameTrackingContourData>(Pins[1]);
126 Объявляет — const FUEImageDataType& Image1 = InPipelineData->GetData<FUEImageDataType>(Pins[2]);
127 Объявляет — const FFrameTrackingContourData& Contours1 = InPipelineData->GetData<FFrameTrackingContourData>(Pins[3]);
129 Объявляет — TMap<FString, const unsigned char*> ImageDataMap;
130 Объявляет — TMap<FString, const FFrameTrackingContourData*> LandmarkMap;
132 Вызывает ImageDataMap.Add(Calibrations[0].CameraId, Image0.Data.GetData())
133 Вызывает ImageDataMap.Add(Calibrations[1].CameraId, Image1.Data.GetData())
135 Вызывает LandmarkMap.Add(Calibrations[0].CameraId, &Contours0)
136 Вызывает LandmarkMap.Add(Calibrations[1].CameraId, &Contours1)
138 Если (Tracker->SetInputData(ImageDataMap, LandmarkMap))
140   Объявляет — int32 FrameNumber = InPipelineData->GetFrameNumber();
142   Если (Tracker->Track(FrameNumber, {}, false, {}, bSkipPredictiveSolver, bSkipPerVertexSolve))
144     Объявляет — FTransform HeadPose;
145     Объявляет — TMap<FString, float> Controls;
146     Объявляет — TMap<FString, float> RawControls;
147     Объявляет — TArray<float> FaceMeshVertData, TeethMeshVertData, LeftEyeMeshVertData, RightEyeMeshVertData;
148     Объявляет — TArray<float> HeadPoseRaw;
150     Если (!Tracker->GetTrackingState(FrameNumber, HeadPose, HeadPoseRaw, Controls, RawControls, FaceMeshVertData, TeethMeshVertData, LeftEyeMeshVertData, RightEyeMeshVertData))
152       Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToTrack)
153       Вызывает InPipelineData->SetErrorNodeMessage("Failed to get state")
154       Возвращает false
157     Объявляет — FFrameAnimationData Animation;
158     Записывает в Animation.Pose значение HeadPose
159     Записывает в Animation.RawPoseData значение HeadPoseRaw
160     Записывает в Animation.AnimationData значение Controls
161     Записывает в Animation.RawAnimationData значение RawControls
162     Записывает в Animation.MeshData значение { FaceMeshVertData, TeethMeshVertData, LeftEyeMeshVertData, RightEyeMeshVertData }
163     Записывает в Animation.AnimationQuality значение EFrameAnimationQuality::Preview
164     Вызывает InPipelineData->SetData<FFrameAnimationData>(Pins[4], MoveTemp(Animation))
166   Иначе
168     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToTrack)
169     Вызывает InPipelineData->SetErrorNodeMessage("Failed to track")
170     Возвращает false
173 Иначе
175   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToTrack)
176   Вызывает InPipelineData->SetErrorNodeMessage("Failed to set input data")
177   Возвращает false
180 Возвращает true
```

<a id="sym-483100"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerStereoNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 183 · function

```
bool UE::MetaHuman::Pipeline::FFaceTrackerStereoNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 183–188

```
185 Вызывает Tracker.Reset()
187 Возвращает true
```

<a id="sym-483101"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::FFaceTrackerIPhoneNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 191 · function

```
UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::FFaceTrackerIPhoneNode(const FString & InName)
```

AST · строки 191–200

```
191 Инициализирует — : FNode("FaceTrackerIPhone", InName)
193 Вызывает Pins.Add(FPin("UE Image In", EPinDirection::Input, EPinType::UE_Image))
194 Вызывает Pins.Add(FPin("Contours In", EPinDirection::Input, EPinType::Contours))
195 Вызывает Pins.Add(FPin("Depth In", EPinDirection::Input, EPinType::Depth))
196 Вызывает Pins.Add(FPin("Flow In", EPinDirection::Input, EPinType::FlowOutput))
197 Вызывает Pins.Add(FPin("Depth Calib In", EPinDirection::Input, EPinType::Calibration, 0, true /* bPassthrough */, true /* bOptional */))
198 Вызывает Pins.Add(FPin("Animation Out", EPinDirection::Output, EPinType::Animation))
199 Вызывает Pins.Add(FPin("Scale Diagnostics Out", EPinDirection::Output, EPinType::Float))
```

<a id="sym-483102"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 202 · function

```
bool UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST с фрагментами · строки 202–348

```
204 Записывает в bIsFirstPass значение true
206 Если (IModularFeatures::Get().IsModularFeatureAvailable(IFaceTrackerNodeImplFactory::GetModularFeatureName()))
208   Объявляет — IFaceTrackerNodeImplFactory& FaceTrackerImplFactory = IModularFeatures::Get().GetModularFeature<IFaceTrackerNodeImplFactory>(IFaceTrackerNodeImplFactory::GetModularFeatureName());
209   Записывает в Tracker значение FaceTrackerImplFactory.CreateFaceTrackerImplementor()
212 Если (!Tracker.IsValid() || !Tracker->Init(SolverTemplateData, SolverConfigData, OptFlowConfig, InPipelineData->GetUseGPU()))
214   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
215   Вызывает InPipelineData->SetErrorNodeMessage("Failed to initialize the tracker")
216   Возвращает false
219 Объявляет — bool bLoadedDNA = false;
221 Если (DNAReader.IsValid())
223   Записывает в bLoadedDNA значение Tracker->LoadDNA(DNAReader)
225 Иначе
225   Если (!DNAFile.IsEmpty())
227     Записывает в bLoadedDNA значение Tracker->LoadDNA(DNAFile)
229   Иначе
231     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // fallback if (!DNAAsset.IsExplicitlyNull())
235     Если (DNAAsset.IsValid())
237       Записывает в bLoadedDNA значение Tracker->LoadDNA(DNAAsset.Get())
240     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
243 Если (!bLoadedDNA)
245   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
246   Вызывает InPipelineData->SetErrorNodeMessage("Failed to load dna file")
247   Возвращает false
250 Если (!DebuggingFolder.IsEmpty())
254   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
256   Если (!PlatformFile.DirectoryExists(*DebuggingFolder))
258     Вызывает PlatformFile.CreateDirectory(*DebuggingFolder)
262 Если (PCARigMemoryBuffer.IsEmpty())
264   Если (!UE::Wrappers::FMetaHumanConformer::CalculatePcaModelFromDnaRig(SolverPCAFromDNAData, DNAFile, PCARigMemoryBuffer))
266     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToCalculatePCA)
267     Вызывает InPipelineData->SetErrorNodeMessage("Failed to calculate PCA model")
268     Возвращает false
272 Объявляет — bool bSetPCARig = Tracker->SetPCARig(PCARigMemoryBuffer);
273 Если (!bSetPCARig)
275   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
276   Вызывает InPipelineData->SetErrorNodeMessage("Failed to set the PCA rig for face-tracking")
277   Возвращает false
280 Объявляет — bool bSetBrowMeshLandmarks = false;
281 Если (!BrowJSONData.IsEmpty())
283   Вызывает BrowJSONData.Add(0)
284   Объявляет — FString BrowJSONString(UTF8_TO_TCHAR(BrowJSONData.GetData()));
285   Записывает в bSetBrowMeshLandmarks значение Tracker->AddBrowMeshLandmarks(BrowJSONString)
288 Если (!bSetBrowMeshLandmarks)
290   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
291   Вызывает InPipelineData->SetErrorNodeMessage("Failed to set the brow landmarks for face-tracking")
292   Возвращает false
296 Если (PredictiveWithoutTeethSolver.IsEmpty() || (PredictiveSolvers.IsEmpty() && !bSkipPredictiveSolver))
303   Объявляет — bool bTrainedPredictiveSolver = Tracker->TrainSolverModelsSync(PredictiveSolverGlobalTeethTrainingData, PredictiveSolverTrainingData);
304   Если (!bTrainedPredictiveSolver)
306     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
307     Вызывает InPipelineData->SetErrorNodeMessage("Failed to train predictive solvers")
308     Возвращает false
311   Если (!bSkipPredictiveSolver)
313     Объявляет — bool bGotPredictiveSolvers = Tracker->GetPredictiveSolvers(PredictiveSolvers);
314     Если (!bGotPredictiveSolvers)
316       Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
317       Вызывает InPipelineData->SetErrorNodeMessage("Failed to train predictive solvers")
318       Возвращает false
322   Объявляет — bool bGotGlobalTeethSolver = Tracker->GetGlobalTeethPredictiveSolver(PredictiveWithoutTeethSolver);
323   Если (!bGotGlobalTeethSolver)
325     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
326     Вызывает InPipelineData->SetErrorNodeMessage("Failed to train global teeth predictive solver")
327     Возвращает false
331 Если (!bSkipPredictiveSolver && !Tracker->SetPredictiveSolvers(PredictiveSolvers))
333   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
334   Вызывает InPipelineData->SetErrorNodeMessage("Failed to set preview solve predictive solvers")
335   Возвращает false
338 Если (!Tracker->SetGlobalTeethPredictiveSolver(PredictiveWithoutTeethSolver))
340   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
341   Вызывает InPipelineData->SetErrorNodeMessage("Failed to set global teeth predictive solver")
342   Возвращает false
345 Записывает в FrameNumber значение 0
347 Возвращает true
```

<a id="sym-483103"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 351 · function

```
bool UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 351–522

```
353 Если (bIsFirstPass)
355   Если (!Pins[4].Address.IsEmpty() && InPipelineData->HasData<FCalibrationDataType>(Pins[4].Address))
357     Если (!Calibrations.ContainsByPredicate([](const FCameraCalibration& InCalib) { return InCalib.CameraType == FCameraCalibration::Depth; }))
362       Объявляет — FCalibrationDataType CalibrationDataType = InPipelineData->GetData<FCalibrationDataType>(Pins[4].Address);
364       Если (CalibrationDataType.CameraType == FCalibrationDataType::Depth)
366         Вызывает Calibrations.Add(FDepthGenerateNode::ConvertCalibrationDataType(CalibrationDataType))
368       Иначе
370         Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
371         Вызывает InPipelineData->SetErrorNodeMessage("Provided calibration must be a depth calibration")
372         Возвращает false
377   Если (Calibrations.Num() != 2 && Calibrations.Num() != 3)
379     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToTrack)
380     Вызывает InPipelineData->SetErrorNodeMessage("Must have 2 or 3 cameras")
381     Возвращает false
384   Если (!Tracker->SetCameras(Calibrations))
386     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToTrack)
387     Вызывает InPipelineData->SetErrorNodeMessage("Failed to set cameras")
388     Возвращает false
391   Если (!Tracker->ResetTrack(0, NumberOfFrames, OptFlowConfig))
393     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
394     Вызывает InPipelineData->SetErrorNodeMessage("Failed to reset track")
395     Возвращает false
399 Объявляет — const FUEImageDataType& Image = InPipelineData->GetData<FUEImageDataType>(Pins[0]);
400 Объявляет — const FFrameTrackingContourData& Contours = InPipelineData->GetData<FFrameTrackingContourData>(Pins[1]);
401 Объявляет — const FDepthDataType& Depth = InPipelineData->GetData<FDepthDataType>(Pins[2]);
403 Объявляет — TMap<FString, const unsigned char*> ImageDataMap;
404 Объявляет — TMap<FString, const FFrameTrackingContourData*> LandmarkMap;
405 Объявляет — TMap<FString, const float*> DepthDataMap;
407 Если (!Contours.ContainsData())
409   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::NoContourData)
410   Вызывает InPipelineData->SetErrorNodeMessage("Processed frame contains no tracked face contour data.")
411   Возвращает false
414 Вызывает ImageDataMap.Add(Camera, Image.Data.GetData())
415 Вызывает LandmarkMap.Add(Camera, &Contours)
416 Объявляет — const FCameraCalibration* DepthCalibrationPtr = Calibrations.FindByPredicate([](const FCameraCalibration& InCalibration) { return InCalibration.CameraType == FCameraCalibration::Depth; });
421 Если (!DepthCalibrationPtr)
423   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToFindCalibration)
424   Вызывает InPipelineData->SetErrorNodeMessage("Failed to find the calibration for the depth camera")
425   Возвращает false
428 Вызывает DepthDataMap.Add(DepthCalibrationPtr->CameraId, Depth.Data.GetData())
429 Объявляет — bool bEstimatedScale = false;
431 Если (Tracker->SetInputData(ImageDataMap, LandmarkMap, DepthDataMap))
434   Если (bIsFirstPass && !bSkipDiagnostics)
437     Объявляет — float Scale = 1.0f;
438     Записывает в bEstimatedScale значение Tracker->EstimateScale(FrameNumber, Scale)
439     Если (!bEstimatedScale)
442       Вызывает UE_LOGF(LogMetaHumanPipeline, Warning, "Failed to calculate head scale diagnostics")
444     Вызывает InPipelineData->SetData<float>(Pins[6], Scale)
448   Объявляет — TMap<FString, // Camera name to flow info map TPair< // Flow info - a pair for both ways in which flow can be specified TPair<const float*, const float*>, // Flow specified as an image pair - can be null TPair< // Flow specified as precomputed results, which is a pair of: TPair<const float*, const float*>, // flow data and confidence - can be null TPair<const float*, const float*> // flow image cameras - can be null >>> FlowInfo;
455   Объявляет — TPair<const float*, const float*> FlowImages = { nullptr, nullptr };
456   Объявляет — TPair<TPair<const float*, const float*>, TPair<const float*, const float*>> FlowResults;
457   Объявляет — TPair<const float*, const float*> FlowDataAndConfidence;
458   Объявляет — TPair<const float*, const float*> FlowCamera;
459   Если (OptFlowConfig.bUseOpticalFlow)
461     Объявляет — const FFlowOutputDataType& Flow = InPipelineData->GetData<FFlowOutputDataType>(Pins[3]);
462     Записывает в FlowDataAndConfidence значение { Flow.Flow.GetData(), Flow.Confidence.GetData() }
463     Записывает в FlowCamera значение { Flow.SourceCamera.GetData(), Flow.TargetCamera.GetData() }
465   Иначе
467     Записывает в FlowDataAndConfidence значение { nullptr, nullptr }
468     Записывает в FlowCamera значение { nullptr, nullptr }
470   Записывает в FlowResults значение { FlowDataAndConfidence, FlowCamera }
471   Вызывает FlowInfo.Add(Camera, { FlowImages, FlowResults })
473   Если (Tracker->Track(FrameNumber, FlowInfo, false, DebuggingFolder, bSkipPredictiveSolver, bSkipPerVertexSolve))
475     Объявляет — FTransform HeadPose;
476     Объявляет — TArray<float> HeadPoseRaw;
477     Объявляет — TMap<FString, float> Controls;
478     Объявляет — TMap<FString, float> RawControls;
479     Объявляет — TArray<float> FaceMeshVertData, TeethMeshVertData, LeftEyeMeshVertData, RightEyeMeshVertData;
481     Если (!Tracker->GetTrackingState(FrameNumber, HeadPose, HeadPoseRaw, Controls, RawControls, FaceMeshVertData, TeethMeshVertData, LeftEyeMeshVertData, RightEyeMeshVertData))
483       Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToTrack)
484       Вызывает InPipelineData->SetErrorNodeMessage("Failed to get state")
485       Возвращает false
488     Объявляет — FFrameAnimationData Animation;
489     Записывает в Animation.Pose значение HeadPose
490     Записывает в Animation.RawPoseData значение HeadPoseRaw
491     Записывает в Animation.AnimationData значение Controls
492     Записывает в Animation.RawAnimationData значение RawControls
493     Записывает в Animation.MeshData значение { FaceMeshVertData, TeethMeshVertData, LeftEyeMeshVertData, RightEyeMeshVertData }
494     Записывает в Animation.AnimationQuality значение EFrameAnimationQuality::Preview
495     Вызывает InPipelineData->SetData<FFrameAnimationData>(Pins[5], MoveTemp(Animation))
497   Иначе
499     Если (bTrackingFailureIsError)
501       Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToTrack)
502       Вызывает InPipelineData->SetErrorNodeMessage("Failed to track")
503       Возвращает false
505     Иначе
507       Объявляет — FFrameAnimationData Animation;
508       Вызывает InPipelineData->SetData<FFrameAnimationData>(Pins[5], MoveTemp(Animation))
512 Иначе
514   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToTrack)
515   Вызывает InPipelineData->SetErrorNodeMessage("Failed to set input data")
516   Возвращает false
519 Записывает в bIsFirstPass значение false
520 Операция — FrameNumber++
521 Возвращает true
```

<a id="sym-483104"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::Process::__anon40f59cb80102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 358 · function

```
UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::Process::__anon40f59cb80102(const FCameraCalibration& InCalib)
```

Лямбда AST · строки 358–360

```
357 Захват лямбды — []
359 Возвращает InCalib.CameraType == FCameraCalibration::Depth
```

<a id="sym-483105"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::Process::__anon40f59cb80202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 417 · function

```
UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::Process::__anon40f59cb80202(const FCameraCalibration& InCalibration)
```

Лямбда AST · строки 417–419

```
416 Захват лямбды — []
418 Возвращает InCalibration.CameraType == FCameraCalibration::Depth
```

<a id="sym-483106"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 524 · function

```
bool UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 524–528

```
526 Вызывает Tracker.Reset()
527 Возвращает true
```

<a id="sym-483107"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerIPhoneManagedNode::FFaceTrackerIPhoneManagedNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 530 · function

```
UE::MetaHuman::Pipeline::FFaceTrackerIPhoneManagedNode::FFaceTrackerIPhoneManagedNode(const FString & InName)
```

AST · строки 530–532

```
530 Инициализирует — : FFaceTrackerIPhoneNode(InName)
531 Пустое тело функции.
```

<a id="sym-483108"></a>

## UE::MetaHuman::Pipeline::FDepthGenerateNode::FDepthGenerateNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 536 · function

```
UE::MetaHuman::Pipeline::FDepthGenerateNode::FDepthGenerateNode(const FString & InName)
```

AST · строки 536–542

```
536 Инициализирует — : FNode("DepthGenerate", InName)
538 Вызывает Pins.Add(FPin("UE Image 0 In", EPinDirection::Input, EPinType::UE_Image, 0))
539 Вызывает Pins.Add(FPin("UE Image 1 In", EPinDirection::Input, EPinType::UE_Image, 1))
540 Вызывает Pins.Add(FPin("Depth Out", EPinDirection::Output, EPinType::Depth))
541 Вызывает Pins.Add(FPin("Depth Calib Out", EPinDirection::Output, EPinType::Calibration))
```

<a id="sym-483109"></a>

## UE::MetaHuman::Pipeline::FDepthGenerateNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 544 · function

```
bool UE::MetaHuman::Pipeline::FDepthGenerateNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 544–609

```
546 Если (IModularFeatures::Get().IsModularFeatureAvailable(IFaceTrackerNodeImplFactory::GetModularFeatureName()))
548   Объявляет — IFaceTrackerNodeImplFactory& DepthGenerationImplFactory = IModularFeatures::Get().GetModularFeature<IFaceTrackerNodeImplFactory>(IFaceTrackerNodeImplFactory::GetModularFeatureName());
549   Записывает в Reconstructer значение DepthGenerationImplFactory.CreateDepthGeneratorImplementor()
552 Если (!Reconstructer.IsValid())
554   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
555   Вызывает InPipelineData->SetErrorNodeMessage("Make sure Depth Generation plugin is enabled")
556   Возвращает false
559 Если (Calibrations.Num() != 2)
561   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
562   Вызывает InPipelineData->SetErrorNodeMessage("Must have 2 cameras")
563   Возвращает false
566 Если (!Reconstructer->Init())
568   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
569   Вызывает InPipelineData->SetErrorNodeMessage("Failed to initialize the stereo reconstructer")
570   Возвращает false
573 Если (!Reconstructer->SetCameras(Calibrations))
575   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
576   Вызывает InPipelineData->SetErrorNodeMessage("Failed to set cameras")
577   Возвращает false
580 Объявляет — TMap<FString, TPair<float, float>> Ranges;
581 Объявляет — TArray<TPair<FString, FString>> Pairs;
584 Вызывает Ranges.Add(Calibrations[0].CameraId, TPair<float, float>(DistanceRange.GetLowerBoundValue(), DistanceRange.GetUpperBoundValue()))
585 Вызывает Ranges.Add(Calibrations[1].CameraId, TPair<float, float>(DistanceRange.GetLowerBoundValue(), DistanceRange.GetUpperBoundValue()))
586 Вызывает Pairs.Add(TPair<FString, FString>(Calibrations[0].CameraId, Calibrations[1].CameraId))
588 Если (!Reconstructer->SetCameraRanges(Ranges))
590   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
591   Вызывает InPipelineData->SetErrorNodeMessage("Failed to set camera range")
592   Возвращает false
595 Если (!Reconstructer->SetStereoCameraPairs(Pairs))
597   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
598   Вызывает InPipelineData->SetErrorNodeMessage("Failed to set stereo pairs")
599   Возвращает false
602 Объявляет — FCameraCalibration DepthCalibration;
603 Записывает в DepthCalibration.CameraId значение TEXT("Depth")
604 Записывает в DepthCalibration.CameraType значение FCameraCalibration::Depth
606 Вызывает Calibrations.Add(MoveTemp(DepthCalibration))
608 Возвращает true
```

<a id="sym-483110"></a>

## UE::MetaHuman::Pipeline::FDepthGenerateNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 611 · function

```
bool UE::MetaHuman::Pipeline::FDepthGenerateNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 611–682

```
613 Объявляет — const FUEImageDataType& Image0 = InPipelineData->GetData<FUEImageDataType>(Pins[0]);
614 Объявляет — const FUEImageDataType& Image1 = InPipelineData->GetData<FUEImageDataType>(Pins[1]);
616 Объявляет — TMap<FString, const unsigned char*> ImageDataMap;
618 Вызывает ImageDataMap.Add(Calibrations[0].CameraId, Image0.Data.GetData())
619 Вызывает ImageDataMap.Add(Calibrations[1].CameraId, Image1.Data.GetData())
621 Если (Reconstructer->SetInputData(ImageDataMap))
623   Объявляет — int32 Width, Height;
624   Объявляет — const float* Data = nullptr;
625   Объявляет — const float* Intrinsics = nullptr;
626   Объявляет — const float* Extrinsics = nullptr;
627   Если (Reconstructer->GetDepthMap(0, Width, Height, Data, Intrinsics, Extrinsics))
629     Объявляет — FCameraCalibration& DepthCalibration = Calibrations[2];
630     Записывает в DepthCalibration.ImageSize.X значение Width
631     Записывает в DepthCalibration.ImageSize.Y значение Height
632     Записывает в DepthCalibration.FocalLength значение FVector2D(Intrinsics[0], Intrinsics[4])
633     Записывает в DepthCalibration.PrincipalPoint значение FVector2D(Intrinsics[6], Intrinsics[7])
635     Цикл — for (int32 I = 0; I < 4; ++I)
637       Цикл — for (int32 J = 0; J < 4; ++J)
639         Записывает в DepthCalibration.Transform.M[I][J] значение Extrinsics[I * 4 + J]
644     Записывает в DepthCalibration.P1 значение 0.0
645     Записывает в DepthCalibration.P2 значение 0.0
646     Записывает в DepthCalibration.K1 значение 0.0
647     Записывает в DepthCalibration.K2 значение 0.0
648     Записывает в DepthCalibration.K3 значение 0.0
650     Объявляет — FDepthDataType Output;
652     Записывает в Output.Width значение Width
653     Записывает в Output.Height значение Height
655     Объявляет — int32 Size = Output.Width * Output.Height;
656     Вызывает Output.Data.SetNumUninitialized(Size)
658     Объявляет — float* OutputPointer = Output.Data.GetData();
659     Цикл — for (int32 Index = 0; Index < Size; ++Index, ++OutputPointer, Data += 4)
661       Записывает в *OutputPointer значение *Data
664     Вызывает InPipelineData->SetData<FDepthDataType>(Pins[2], MoveTemp(Output))
665     Вызывает InPipelineData->SetData<FCalibrationDataType>(Pins[3], ConvertCameraCalibration(DepthCalibration))
667   Иначе
669     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToGenerateDepth)
670     Вызывает InPipelineData->SetErrorNodeMessage("Failed to generate depth")
671     Возвращает false
674 Иначе
676   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToGenerateDepth)
677   Вызывает InPipelineData->SetErrorNodeMessage("Failed to generate depth")
678   Возвращает false
681 Возвращает true
```

<a id="sym-483111"></a>

## UE::MetaHuman::Pipeline::FDepthGenerateNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 684 · function

```
bool UE::MetaHuman::Pipeline::FDepthGenerateNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 684–688

```
686 Вызывает Reconstructer.Reset()
687 Возвращает true
```

<a id="sym-483112"></a>

## UE::MetaHuman::Pipeline::ConvertCameraType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 695 · function

```
requires CIsOneOf<From,FCalibrationDataType,FCameraCalibration> && CIsOneOf<To,FCalibrationDataType,FCameraCalibration> To::EType UE::MetaHuman::Pipeline::ConvertCameraType(typename From::EType InType)
```

AST · строки 695–707

```
697 Выбор ветви — switch (InType)
699   Ветка From::EType::Video
700     Возвращает To::EType::Video
701   Ветка From::EType::Depth
702     Возвращает To::EType::Depth
703   Ветка From::EType::Unknown
704   Ветка default
705     Возвращает To::EType::Unknown
```

<a id="sym-483113"></a>

## UE::MetaHuman::Pipeline::ConvertCalibrationType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 711 · function

```
requires CIsOneOf<From,FCalibrationDataType,FCameraCalibration> && CIsOneOf<To,FCalibrationDataType,FCameraCalibration> To UE::MetaHuman::Pipeline::ConvertCalibrationType(From InType)
```

AST · строки 711–731

```
713 Объявляет — To ToType;
714 Записывает в ToType.CameraId значение InType.CameraId
715 Записывает в ToType.CameraType значение ConvertCameraType<From, To>(InType.CameraType)
716 Записывает в ToType.ImageSize значение InType.ImageSize
717 Записывает в ToType.FocalLength значение InType.FocalLength
718 Записывает в ToType.PrincipalPoint значение InType.PrincipalPoint
720 Записывает в ToType.K1 значение InType.K1
721 Записывает в ToType.K2 значение InType.K2
722 Записывает в ToType.P1 значение InType.P1
723 Записывает в ToType.P2 значение InType.P2
724 Записывает в ToType.K3 значение InType.K3
725 Записывает в ToType.K4 значение InType.K4
726 Записывает в ToType.K5 значение InType.K5
727 Записывает в ToType.K6 значение InType.K6
728 Записывает в ToType.Transform значение InType.Transform
730 Возвращает ToType
```

<a id="sym-483114"></a>

## UE::MetaHuman::Pipeline::FDepthGenerateNode::ConvertCameraCalibration

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 733 · function

```
FCalibrationDataType UE::MetaHuman::Pipeline::FDepthGenerateNode::ConvertCameraCalibration(const FCameraCalibration & InCameraCalibration)
```

AST · строки 733–736

```
735 Возвращает ConvertCalibrationType<FCameraCalibration, FCalibrationDataType>(InCameraCalibration)
```

<a id="sym-483115"></a>

## UE::MetaHuman::Pipeline::FDepthGenerateNode::ConvertCalibrationDataType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 738 · function

```
FCameraCalibration UE::MetaHuman::Pipeline::FDepthGenerateNode::ConvertCalibrationDataType(const FCalibrationDataType & InCalibrationDataType)
```

AST · строки 738–741

```
740 Возвращает ConvertCalibrationType<FCalibrationDataType, FCameraCalibration>(InCalibrationDataType)
```

<a id="sym-483116"></a>

## UE::MetaHuman::Pipeline::FFlowNode::FFlowNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 745 · function

```
UE::MetaHuman::Pipeline::FFlowNode::FFlowNode(const FString & InName)
```

AST · строки 745–749

```
745 Инициализирует — : FNode("Flow", InName)
747 Вызывает Pins.Add(FPin("UE Image In", EPinDirection::Input, EPinType::UE_Image))
748 Вызывает Pins.Add(FPin("Flow Out", EPinDirection::Output, EPinType::FlowOutput))
```

<a id="sym-483117"></a>

## UE::MetaHuman::Pipeline::FFlowNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 751 · function

```
bool UE::MetaHuman::Pipeline::FFlowNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 751–804

```
753 Объявляет — FString UseGPU = InPipelineData->GetUseGPU();
755 Если (UE::MetaHuman::Pipeline::CVarBalancedGPUSelection.GetValueOnAnyThread())
760   Объявляет — FString UEGPU;
761   Объявляет — TArray<FString> AllGPUs;
763   Вызывает FPipeline::GetPhysicalDeviceLUIDs(UEGPU, AllGPUs)
765   Объявляет — bool bFoundGPU = false;
768   Перебор — for (const FString& GPU : AllGPUs)
770     Если (GPU != UEGPU)
772       Записывает в bFoundGPU значение true
773       Записывает в UseGPU значение GPU
774       Выходит из ближайшего цикла или switch — break;
778   Если (bFoundGPU)
780     Вызывает UE_LOGF(LogMetaHumanPipeline, Display, "Flow node is using GPU '%ls'", *UseGPU)
782   Иначе
784     Вызывает UE_LOGF(LogMetaHumanPipeline, Warning, "Failed to find GPU not used by UE, falling back to default behavior (GPU='%ls')", *UseGPU)
788 Если (IModularFeatures::Get().IsModularFeatureAvailable(IFaceTrackerNodeImplFactory::GetModularFeatureName()))
790   Объявляет — IFaceTrackerNodeImplFactory& OpticalFlowImplFactory = IModularFeatures::Get().GetModularFeature<IFaceTrackerNodeImplFactory>(IFaceTrackerNodeImplFactory::GetModularFeatureName());
791   Записывает в Flow значение OpticalFlowImplFactory.CreateOpticalFlowImplementor()
794 Если (!Flow.IsValid() || !Flow->Init(SolverConfigData, UseGPU))
796   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
797   Вызывает InPipelineData->SetErrorNodeMessage("Failed to initialize")
798   Возвращает false
801 Вызывает Flow->SetCameras(Calibrations)
803 Возвращает true
```

<a id="sym-483118"></a>

## UE::MetaHuman::Pipeline::FFlowNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 806 · function

```
bool UE::MetaHuman::Pipeline::FFlowNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 806–837

```
808 Если (bEnableFlow)
810   Объявляет — FUEImageDataType UEImage = InPipelineData->GetData<FUEImageDataType>(Pins[0]);
811   Объявляет — FFlowOutputDataType Output;
813   Объявляет — TArray<float> Image;
814   Объявляет — bool bConverted = Flow->ConvertImageWrapper(UEImage.Data, UEImage.Width, UEImage.Height, /*bIssRGB*/ true, Image);
815   Если (!bConverted)
817     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToGenerateFlow)
818     Вызывает InPipelineData->SetErrorNodeMessage("Failed to convert image data for flow node")
819     Возвращает false
822   Если (!Image.IsEmpty() && !PreviousImage.IsEmpty())
824     Если (!Flow->CalculateFlow(Camera, bUseConfidence, PreviousImage, Image, Output.Flow, Output.Confidence, Output.SourceCamera, Output.TargetCamera))
826       Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToGenerateFlow)
827       Вызывает InPipelineData->SetErrorNodeMessage("Failed to generate flow")
828       Возвращает false
832   Записывает в PreviousImage значение MoveTemp(Image)
833   Вызывает InPipelineData->SetData<FFlowOutputDataType>(Pins[1], MoveTemp(Output))
836 Возвращает true
```

<a id="sym-483119"></a>

## UE::MetaHuman::Pipeline::FFlowNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerNode.cpp, строка 839 · function

```
bool UE::MetaHuman::Pipeline::FFlowNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 839–845

```
841 Вызывает Flow.Reset()
842 Вызывает PreviousImage.Reset()
844 Возвращает true
```

<a id="sym-483120"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterNode::FFaceTrackerPostProcessingFilterNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerPostProcessingFilterNode.cpp, строка 12 · function

```
UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterNode::FFaceTrackerPostProcessingFilterNode(const FString & InName)
```

AST · строки 12–15

```
12 Инициализирует — : FNode("FaceTrackerPostProcessingFilterNode", InName)
14 Вызывает Pins.Add(FPin("Animation Out", EPinDirection::Output, EPinType::Animation))
```

<a id="sym-483121"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerPostProcessingFilterNode.cpp, строка 17 · function

```
bool UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST с фрагментами · строки 17–107

```
19 Объявляет — IFaceTrackerNodeImplFactory& FilterFactory = IModularFeatures::Get().GetModularFeature<IFaceTrackerNodeImplFactory>(IFaceTrackerNodeImplFactory::GetModularFeatureName());
20 Записывает в Filter значение FilterFactory.CreateFaceTrackerPostProcessingFilterImplementor()
22 Если (!Filter->Init(TemplateData, ConfigData))
24   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
25   Вызывает InPipelineData->SetErrorNodeMessage("Failed to load initialize the post processing filter")
26   Возвращает false
29 Объявляет — bool bLoadedDNA = false;
30 Объявляет — bool bValidConfig = true;
32 Объявляет — FString SolverConfigData;
33 Выбор ветви — switch (MeshSolverDefinitionsType)
35   Ветка EMeshSolverDefinitionsType::Standard
37     Записывает в SolverConfigData значение DefinitionsData
38     Выходит из ближайшего цикла или switch — break;
41   Ветка EMeshSolverDefinitionsType::Hierarchical
43     Записывает в SolverConfigData значение HierarchicalDefinitionsData
44     Выходит из ближайшего цикла или switch — break;
47   Ветка EMeshSolverDefinitionsType::HierarchicalPlusChinCompress
49     Записывает в SolverConfigData значение HierarchicalDefinitionsPlusChinCompressData
50     Выходит из ближайшего цикла или switch — break;
53   Ветка default
55     Вызывает UE_LOGF(LogMetaHumanPipeline, Error, "Unhandled EMeshSolverDefinitionsType value")
56     Записывает в bValidConfig значение false
57     Выходит из ближайшего цикла или switch — break;
61 Если (!bValidConfig)
63   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
64   Вызывает InPipelineData->SetErrorNodeMessage("Unhandled solver config type")
65   Возвращает false
68 Если (DNAReader.IsValid())
70   Записывает в bLoadedDNA значение Filter->LoadDNA(DNAReader, SolverConfigData)
72 Иначе
72   Если (!DNAFile.IsEmpty())
74     Записывает в bLoadedDNA значение Filter->LoadDNA(DNAFile, SolverConfigData)
76   Иначе
78     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // fallback if (!DNAAsset.IsExplicitlyNull())
82     Если (DNAAsset.IsValid())
84       Записывает в bLoadedDNA значение Filter->LoadDNA(DNAAsset.Get(), SolverConfigData)
87     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
90 Если (!bLoadedDNA)
92   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
93   Вызывает InPipelineData->SetErrorNodeMessage("Failed to load dna file")
94   Возвращает false
97 Если (!Filter->OfflineFilter(0, FrameData.Num(), FrameData, DebuggingFolder))
99   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
100   Вызывает InPipelineData->SetErrorNodeMessage("Failed to run offline filter")
101   Возвращает false
104 Записывает в FrameNumber значение 0
106 Возвращает true
```

<a id="sym-483122"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerPostProcessingFilterNode.cpp, строка 109 · function

```
bool UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 109–116

```
112 Записывает в FrameData[FrameNumber].AnimationQuality значение EFrameAnimationQuality::PostFiltered
113 Вызывает InPipelineData->SetData<FFrameAnimationData>(Pins[0], MoveTemp(FrameData[FrameNumber]))
114 Операция — FrameNumber++
115 Возвращает true
```

<a id="sym-483123"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerPostProcessingFilterNode.cpp, строка 118 · function

```
bool UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 118–122

```
120 Вызывает Filter.Reset()
121 Возвращает true
```

<a id="sym-483124"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterManagedNode::FFaceTrackerPostProcessingFilterManagedNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerPostProcessingFilterNode.cpp, строка 126 · function

```
UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterManagedNode::FFaceTrackerPostProcessingFilterManagedNode(const FString & InName)
```

AST · строки 126–128

```
126 Инициализирует — : FFaceTrackerPostProcessingFilterNode(InName)
127 Пустое тело функции.
```

<a id="sym-483125"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingNode::FFaceTrackerPostProcessingNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerPostProcessingNode.cpp, строка 12 · function

```
UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingNode::FFaceTrackerPostProcessingNode(const FString & InName)
```

AST · строки 12–15

```
12 Инициализирует — : FNode("FaceTrackerPostProcessingNode", InName)
14 Вызывает Pins.Add(FPin("Animation Out", EPinDirection::Output, EPinType::Animation))
```

<a id="sym-483126"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerPostProcessingNode.cpp, строка 17 · function

```
bool UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST с фрагментами · строки 17–127

```
19 Объявляет — const FName& FeatureName = IFaceTrackerNodeImplFactory::GetModularFeatureName();
20 Если (IModularFeatures::Get().IsModularFeatureAvailable(FeatureName))
22   Объявляет — IFaceTrackerNodeImplFactory& TrackerPostProcessingFactory = IModularFeatures::Get().GetModularFeature<IFaceTrackerNodeImplFactory>(FeatureName);
23   Записывает в Tracker значение TrackerPostProcessingFactory.CreateFaceTrackerPostProcessingImplementor()
26 Если (!Tracker->Init(TemplateData, ConfigData))
28   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
29   Вызывает InPipelineData->SetErrorNodeMessage("Failed to initialize the post processing tracker")
30   Возвращает false
33 Объявляет — bool bLoadedDNA = false;
34 Объявляет — bool bValidConfig = true;
36 Объявляет — FString SolverConfigData;
37 Выбор ветви — switch (MeshSolverDefinitionsType)
39   Ветка EMeshSolverDefinitionsType::Standard
41     Записывает в SolverConfigData значение DefinitionsData
42     Выходит из ближайшего цикла или switch — break;
45   Ветка EMeshSolverDefinitionsType::Hierarchical
47     Записывает в SolverConfigData значение HierarchicalDefinitionsData
48     Выходит из ближайшего цикла или switch — break;
51   Ветка EMeshSolverDefinitionsType::HierarchicalPlusChinCompress
53     Записывает в SolverConfigData значение HierarchicalDefinitionsPlusChinCompressData
54     Выходит из ближайшего цикла или switch — break;
57   Ветка default
59     Вызывает UE_LOGF(LogMetaHumanPipeline, Error, "Unhandled EMeshSolverDefinitionsType value")
60     Записывает в bValidConfig значение false
61     Выходит из ближайшего цикла или switch — break;
65 Если (!bValidConfig)
67   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
68   Вызывает InPipelineData->SetErrorNodeMessage("Unhandled solver config type")
69   Возвращает false
73 Если (DNAReader.IsValid())
75   Записывает в bLoadedDNA значение Tracker->LoadDNA(DNAReader, SolverConfigData)
77 Иначе
77   Если (!DNAFile.IsEmpty())
79     Записывает в bLoadedDNA значение Tracker->LoadDNA(DNAFile, SolverConfigData)
81   Иначе
83     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // fallback if (!DNAAsset.IsExplicitlyNull())
87     Если (DNAAsset.IsValid())
89       Записывает в bLoadedDNA значение Tracker->LoadDNA(DNAAsset.Get(), SolverConfigData)
92     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
95 Если (!bLoadedDNA)
97   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
98   Вызывает InPipelineData->SetErrorNodeMessage("Failed to load dna file")
99   Возвращает false
102 Если (!Tracker->SetCameras(Calibrations, Camera))
104   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
105   Вызывает InPipelineData->SetErrorNodeMessage("Failed to set cameras")
106   Возвращает false
109 Если (!Tracker->SetGlobalTeethPredictiveSolver(PredictiveWithoutTeethSolver))
111   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
112   Вызывает InPipelineData->SetErrorNodeMessage("Failed to set global teeth predictive solver")
113   Возвращает false
116 Вызывает Tracker->SetDisableGlobalSolves(bDisableGlobalSolves)
117 Если (!Tracker->OfflineSolvePrepare(0, TrackingData.Num(), TrackingData, FrameData, DebuggingFolder))
119   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
120   Вызывает InPipelineData->SetErrorNodeMessage("Failed to prepare offline solver")
121   Возвращает false
124 Записывает в FrameNumber значение 0
126 Возвращает true
```

<a id="sym-483127"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerPostProcessingNode.cpp, строка 129 · function

```
bool UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 129–171

```
131 Объявляет — TArray<int32> UpdatedFrames;
132 Если (!Tracker->OfflineSolveProcessFrame(FrameNumber, 0, TrackingData.Num(), FrameData, UpdatedFrames))
134   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToTrack)
135   Вызывает InPipelineData->SetErrorNodeMessage("Failed to track")
136   Возвращает false
139 Если (UpdatedFrames.Num() > 0)
141   Вызывает AnimationWindow.Reset()
143   Перебор — for (int32 UpdatedFrame : UpdatedFrames)
145     Объявляет — FFrameAnimationData Animation = FrameData[UpdatedFrame];
146     Если (DebuggingFolder.IsEmpty())
148       Записывает в Animation.MeshData значение FMetaHumanMeshData()
150     Записывает в Animation.AnimationQuality значение EFrameAnimationQuality::Final
152     Вызывает AnimationWindow.Add(UpdatedFrame, MoveTemp(Animation))
156 Если (AnimationWindow.Contains(FrameNumber))
158   Вызывает InPipelineData->SetData<FFrameAnimationData>(Pins[0], MoveTemp(AnimationWindow[FrameNumber]))
159   Вызывает AnimationWindow.Remove(FrameNumber)
161 Иначе
163   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::BadFrame)
164   Вызывает InPipelineData->SetErrorNodeMessage("Bad frame")
165   Возвращает false
168 Операция — FrameNumber++
170 Возвращает true
```

<a id="sym-483128"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerPostProcessingNode.cpp, строка 173 · function

```
bool UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 173–181

```
175 Вызывает Tracker->SaveDebuggingData(0, TrackingData.Num(), TrackingData, FString(TEXT("post_final_solve_states.bin")), DebuggingFolder)
176 Записывает в Tracker значение nullptr
178 Вызывает AnimationWindow.Reset()
180 Возвращает true
```

<a id="sym-483129"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingManagedNode::FFaceTrackerPostProcessingManagedNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/FaceTrackerPostProcessingNode.cpp, строка 184 · function

```
UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingManagedNode::FFaceTrackerPostProcessingManagedNode(const FString & InName)
```

AST · строки 184–186

```
184 Инициализирует — : FFaceTrackerPostProcessingNode(InName)
185 Пустое тело функции.
```

<a id="sym-483130"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNode::FHyprsenseNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNode.cpp, строка 11 · function

```
UE::MetaHuman::Pipeline::FHyprsenseNode::FHyprsenseNode(const FString & InName)
```

AST · строки 11–18

```
11 Инициализирует — : FHyprsenseNodeBase("Hyprsense", InName)
13 Вызывает Pins.Add(FPin("UE Image In", EPinDirection::Input, EPinType::UE_Image))
14 Вызывает Pins.Add(FPin("Contours Out", EPinDirection::Output, EPinType::Contours))
15 Записывает в ProcessPart значение { true, true ,true, true, true, true, true, true, true, false, true }
16 Записывает в TrackerPartInputSizeX значение { 256, 256, 512, 512, 512, 256, 256, 512, 256, 0, 256 }
17 Записывает в TrackerPartInputSizeY значение { 256, 256, 512, 512, 512, 256, 256, 512, 256, 0, 256 }
```

<a id="sym-483131"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNode.cpp, строка 20 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 20–60

```
22 Если (!bIsInitialized)
24   Записывает в EErrorCode значение ErrorCode::InvalidTracker
25   Записывает в ErrorMessage значение "Not initialized."
26   Вызывает InPipelineData->SetErrorNodeCode(EErrorCode)
27   Вызывает InPipelineData->SetErrorNodeMessage(ErrorMessage)
28   Возвращает false
32 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NNEModels[1] = EyebrowTracker;
34 Записывает в NNEModels[3] значение EyeTracker
35 Записывает в NNEModels[4] значение LipsTracker
36 Записывает в NNEModels[5] значение LipzipTracker
37 Записывает в NNEModels[6] значение NasolabialNoseTracker
38 Записывает в NNEModels[7] значение ChinTracker
39 Записывает в NNEModels[8] значение TeethTracker
40 Записывает в NNEModels[10] значение TeethConfidenceTracker
41 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS NNERunSyncModels[1] = EyebrowTrackerModel;
44 Записывает в NNERunSyncModels[3] значение EyeTrackerModel
45 Записывает в NNERunSyncModels[4] значение LipsTrackerModel
46 Записывает в NNERunSyncModels[5] значение LipzipTrackerModel
47 Записывает в NNERunSyncModels[6] значение NasolabialNoseTrackerModel
48 Записывает в NNERunSyncModels[7] значение ChinTrackerModel
49 Записывает в NNERunSyncModels[8] значение TeethTrackerModel
50 Записывает в NNERunSyncModels[10] значение TeethConfidenceTrackerModel
52 Вызывает InitTransformLandmark131to159()
54 Записывает в bIsFaceDetected значение false
55 Записывает в ErrorMessage значение ""
56 Операция — LastTransform << 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f
59 Возвращает true
```

<a id="sym-483132"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNode.cpp, строка 62 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 62–139

```
64 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FHyprsenseNode::Process)
66 Если (!bIsInitialized)
68   Записывает в EErrorCode значение ErrorCode::InvalidTracker
69   Записывает в ErrorMessage значение "Not initialized."
70   Вызывает InPipelineData->SetErrorNodeCode(EErrorCode)
71   Вызывает InPipelineData->SetErrorNodeMessage(ErrorMessage)
72   Возвращает false
75 Объявляет — const FUEImageDataType& Input = InPipelineData->GetData<FUEImageDataType>(Pins[0]);
76 Объявляет — PartPoints SparseTrackerPointsInversed;
77 Объявляет — TArray<PartPoints> OutputArrayPerModelInversed;
78 Объявляет — bool bProcessedSuccessfully = ProcessLandmarks(Input, false, OutputArrayPerModelInversed, SparseTrackerPointsInversed, false);
80 Если (!bProcessedSuccessfully)
82   Вызывает InPipelineData->SetErrorNodeCode(EErrorCode)
83   Вызывает InPipelineData->SetErrorNodeMessage(ErrorMessage)
84   Возвращает false
86 Иначе
88   Объявляет — FFrameTrackingContourData Output;
91   Если (bAddSparseTrackerResultsToOutput)
93     Вызывает AddContourToOutput(SparseTrackerPointsInversed.Points, EmptyConfidences(SparseTrackerPointsInversed.Points.Num()), CurveSparseTrackerMap, LandmarkSparseTrackerMap, Output)
98   Вызывает AddContourToOutput(OutputArrayPerModelInversed[1].Points, EmptyConfidences(OutputArrayPerModelInversed[1].Points.Num()), CurveBrowMap, LandmarkBrowMap, Output)
102   Вызывает AddContourToOutput(OutputArrayPerModelInversed[3].Points, EmptyConfidences(OutputArrayPerModelInversed[3].Points.Num()), CurveEyeIrisMap, LandmarkEyeIrisMap, Output)
106   Вызывает AddContourToOutput(OutputArrayPerModelInversed[4].Points, EmptyConfidences(OutputArrayPerModelInversed[4].Points.Num()), CurveLipMap, LandmarkLipMap, Output)
110   Вызывает AddContourToOutput(OutputArrayPerModelInversed[5].Points, EmptyConfidences(OutputArrayPerModelInversed[5].Points.Num()), CurveLipzipMap, LandmarkLipzipMap, Output)
113   Объявляет — TArray<float> NasoOutArray, NoseOutArray;
114   Если (!OutputArrayPerModelInversed[6].Points.IsEmpty())
116     Вызывает NasoOutArray.SetNum(100)
117     Вызывает NoseOutArray.SetNum(98)
120     Вызывает FMemory::Memcpy(NasoOutArray.GetData(), OutputArrayPerModelInversed[6].Points.GetData(), 100 * sizeof(float))
121     Вызывает FMemory::Memcpy(NoseOutArray.GetData(), OutputArrayPerModelInversed[6].Points.GetData() + 100, 98 * sizeof(float))
125   Вызывает AddContourToOutput(NasoOutArray, EmptyConfidences(NasoOutArray.Num()), CurveNasolabMap, LandmarkNasolabMap, Output)
128   Вызывает AddContourToOutput(NoseOutArray, EmptyConfidences(NoseOutArray.Num()), CurveNoseMap, LandmarkNoseMap, Output)
131   Вызывает AddContourToOutput(OutputArrayPerModelInversed[7].Points, EmptyConfidences(OutputArrayPerModelInversed[7].Points.Num()), CurveChinMap, LandmarkChinMap, Output)
134   Вызывает AddContourToOutput(OutputArrayPerModelInversed[8].Points, OutputArrayPerModelInversed[10].Points, CurveTeethMap, LandmarkTeethMap, Output)
136   Вызывает InPipelineData->SetData<FFrameTrackingContourData>(Pins[1], MoveTemp(Output))
137   Возвращает true
```

<a id="sym-483133"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNode::SetTrackers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNode.cpp, строка 141 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseNode::SetTrackers(const TSharedPtr<UE::NNE::IModelInstanceGPU> & InFaceTracker,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InFaceDetector,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InEyebrowTracker,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InEyeTracker,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InLipsTracker,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InLipZipTracker,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InNasolabialNoseTracker,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InChinTracker,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InTeethTracker,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InTeethConfidenceTracker)
```

AST с фрагментами · строки 141–175

```
152 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FaceTracker = InFaceTracker;
154 Записывает в FaceDetector значение InFaceDetector
155 Записывает в EyebrowTracker значение InEyebrowTracker
156 Записывает в EyeTracker значение InEyeTracker
157 Записывает в LipsTracker значение InLipsTracker
158 Записывает в LipzipTracker значение InLipZipTracker
159 Записывает в NasolabialNoseTracker значение InNasolabialNoseTracker
160 Записывает в ChinTracker значение InChinTracker
161 Записывает в TeethTracker значение InTeethTracker
162 Записывает в TeethConfidenceTracker значение InTeethConfidenceTracker
164 Возвращает SetTrackers(static_cast<TSharedPtr<UE::NNE::IModelInstanceRunSync>>(FaceTracker), static_cast<TSharedPtr<UE::NNE::IModelInstanceRunSync>>(FaceDetector), static_cast<TSharedPtr<UE::NNE::IModelInstanceRunSync>>(EyebrowTracker), static_cast<TSharedPtr<UE::NNE::IModelInstanceRunSync>>(EyeTracker), static_cast<TSharedPtr<UE::NNE::IModelInstanceRunSync>>(LipsTracker), static_cast<TSharedPtr<UE::NNE::IModelInstanceRunSync>>(LipzipTracker), static_cast<TSharedPtr<UE::NNE::IModelInstanceRunSync>>(NasolabialNoseTracker), static_cast<TSharedPtr<UE::NNE::IModelInstanceRunSync>>(ChinTracker), static_cast<TSharedPtr<UE::NNE::IModelInstanceRunSync>>(TeethTracker), static_cast<TSharedPtr<UE::NNE::IModelInstanceRunSync>>(TeethConfidenceTracker))
174 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-483134"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNode::SetTrackers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNode.cpp, строка 177 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseNode::SetTrackers(const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InFaceTracker,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InFaceDetector,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InEyebrowTracker,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InEyeTracker,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InLipsTracker,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InLipZipTracker,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InNasolabialNoseTracker,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InChinTracker,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InTeethTracker,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InTeethConfidenceTracker)
```

AST · строки 177–237

```
188 Объявляет — using namespace UE::NNE;
190 Записывает в FaceTrackerModel значение InFaceTracker
191 Записывает в FaceDetectorModel значение InFaceDetector
192 Записывает в EyebrowTrackerModel значение InEyebrowTracker
193 Записывает в EyeTrackerModel значение InEyeTracker
194 Записывает в LipsTrackerModel значение InLipsTracker
195 Записывает в LipzipTrackerModel значение InLipZipTracker
196 Записывает в NasolabialNoseTrackerModel значение InNasolabialNoseTracker
197 Записывает в ChinTrackerModel значение InChinTracker
198 Записывает в TeethTrackerModel значение InTeethTracker
199 Записывает в TeethConfidenceTrackerModel значение InTeethConfidenceTracker
201 Объявляет — const TMap<TSharedPtr<IModelInstanceRunSync>, ETrackerType> TrackerTypeMap = { {FaceTrackerModel, ETrackerType::FaceTracker}, {FaceDetectorModel, ETrackerType::FaceDetector}, {EyebrowTrackerModel, ETrackerType::EyebrowTracker}, {EyeTrackerModel, ETrackerType::EyeTracker}, {LipsTrackerModel, ETrackerType::LipsTracker}, {LipzipTrackerModel, ETrackerType::LipzipTracker}, {NasolabialNoseTrackerModel, ETrackerType::NasoLabialTracker}, {ChinTrackerModel, ETrackerType::ChinTracker}, {TeethTrackerModel, ETrackerType::TeethTracker}, {TeethConfidenceTrackerModel, ETrackerType::TeethConfidenceTracker}, };
213 Объявляет — const TMap<ETrackerType, UE::NNE::FTensorShape> InputValidationMap = { { ETrackerType::FaceDetector, FTensorShape::Make({1,3, (unsigned int)DetectorInputSizeY, (unsigned int)DetectorInputSizeX})}, {ETrackerType::FaceTracker, FTensorShape::Make({1,3, (unsigned int)TrackerInputSizeY, (unsigned int)TrackerInputSizeX})}, {ETrackerType::EyebrowTracker, FTensorShape::Make({2, 3, (unsigned int)TrackerInputSizeY, (unsigned int)TrackerInputSizeX })}, {ETrackerType::EyeTracker, FTensorShape::Make({2, 3, 512, 512})}, {ETrackerType::LipsTracker, FTensorShape::Make({1, 3, 512, 512})}, {ETrackerType::LipzipTracker,FTensorShape::Make({1,3, (unsigned int)TrackerInputSizeY, (unsigned int)TrackerInputSizeX})}, {ETrackerType::NasoLabialTracker, FTensorShape::Make({1,3, (unsigned int)TrackerInputSizeY, (unsigned int)TrackerInputSizeX})}, {ETrackerType::ChinTracker, FTensorShape::Make({1, 3, 512, 512})}, {ETrackerType::TeethTracker, FTensorShape::Make({1,3, (unsigned int)TrackerInputSizeY, (unsigned int)TrackerInputSizeX})}, {ETrackerType::TeethConfidenceTracker,FTensorShape::Make({1,3, (unsigned int)TrackerInputSizeY, (unsigned int)TrackerInputSizeX})} };
225 Объявляет — const TMap<ETrackerType, TArray<UE::NNE::FTensorShape>> OutputValidationMap = { { ETrackerType::FaceDetector, { FTensorShape::Make({1, 4212, 2}), FTensorShape::Make({1, 4212, 4})} }, {ETrackerType::FaceTracker, { FTensorShape::Make({1, 131, 2}), FTensorShape::Make({1, 1})} }, {ETrackerType::EyebrowTracker, { FTensorShape::Make({2, 48, 2}), FTensorShape{} } }, {ETrackerType::EyeTracker, { FTensorShape::Make({2, 64, 2}), FTensorShape{} } }, {ETrackerType::LipsTracker, { FTensorShape::Make({1, 216, 2}), FTensorShape{} } }, {ETrackerType::LipzipTracker, { FTensorShape::Make({1, 2, 2}), FTensorShape{} } }, {ETrackerType::NasoLabialTracker, { FTensorShape::Make({1, 99, 2}), FTensorShape{} } }, {ETrackerType::ChinTracker, { FTensorShape::Make({1, 49, 2}), FTensorShape{} } }, {ETrackerType::TeethTracker, { FTensorShape::Make({1, 4, 2}), FTensorShape{} } }, {ETrackerType::TeethConfidenceTracker,{ FTensorShape::Make({1, 4}) } } };
236 Возвращает CheckTrackers(InputValidationMap, OutputValidationMap, TrackerTypeMap)
```

<a id="sym-483135"></a>

## UE::MetaHuman::Pipeline::FHyprsenseManagedNode::FHyprsenseManagedNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNode.cpp, строка 239 · function

```
UE::MetaHuman::Pipeline::FHyprsenseManagedNode::FHyprsenseManagedNode(const FString & InName,const FString & InNNEBackend)
```

AST с фрагментами · строки 239–399

```
239 Инициализирует — : FHyprsenseNode(InName)
241 Объявляет — using namespace UE::NNE;
243 Объявляет — UNNEModelData* FaceTrackerModelData = LoadObject<UNNEModelData>(GetTransientPackage(), *FString("/" UE_PLUGIN_NAME "/GenericTracker/FaceTracker.FaceTracker"));
244 Объявляет — UNNEModelData* FaceDetectorModelData = LoadObject<UNNEModelData>(GetTransientPackage(), *FString("/MetaHumanCoreTech/GenericTracker/FaceDetector.FaceDetector"));
245 Объявляет — UNNEModelData* EyebrowTrackerModelData = LoadObject<UNNEModelData>(GetTransientPackage(), *FString("/" UE_PLUGIN_NAME "/GenericTracker/LeftBrowWholeFace.LeftBrowWholeFace"));
246 Объявляет — UNNEModelData* EyeTrackerModelData = LoadObject<UNNEModelData>(GetTransientPackage(), *FString("/" UE_PLUGIN_NAME "/GenericTracker/LeftEye.LeftEye"));
247 Объявляет — UNNEModelData* LipsTrackerModelData = LoadObject<UNNEModelData>(GetTransientPackage(), *FString("/" UE_PLUGIN_NAME "/GenericTracker/Lips.Lips"));
248 Объявляет — UNNEModelData* LipZipTrackerModelData = LoadObject<UNNEModelData>(GetTransientPackage(), *FString("/" UE_PLUGIN_NAME "/GenericTracker/LipZip.LipZip"));
249 Объявляет — UNNEModelData* NasolabialNoseTrackerModelData = LoadObject<UNNEModelData>(GetTransientPackage(), *FString("/" UE_PLUGIN_NAME "/GenericTracker/NasolabialNose.NasolabialNose"));
250 Объявляет — UNNEModelData* ChinTrackerModelData = LoadObject<UNNEModelData>(GetTransientPackage(), *FString("/" UE_PLUGIN_NAME "/GenericTracker/Chin.Chin"));
251 Объявляет — UNNEModelData* TeethTrackerModelData = LoadObject<UNNEModelData>(GetTransientPackage(), *FString("/" UE_PLUGIN_NAME "/GenericTracker/Teeth.Teeth"));
252 Объявляет — UNNEModelData* TeethConfidenceModelData = LoadObject<UNNEModelData>(GetTransientPackage(), *FString("/" UE_PLUGIN_NAME "/GenericTracker/TeethConfidence.TeethConfidence"));
254 Записывает в NNEBackend значение InNNEBackend
255 Объявляет — const FString Backend = GetNNEBackend();
257 Если (Backend == "NNERuntimeORTDml")
259   Объявляет — TWeakInterfacePtr<INNERuntimeGPU> Runtime = GetRuntime<INNERuntimeGPU>(Backend);
260   Если (!Runtime.IsValid())
262     Завершает вызов без значения
265   Объявляет — TSharedPtr<IModelGPU> FaceTrackerModelGPU = Runtime->CreateModelGPU(FaceTrackerModelData);
266   Если (!FaceTrackerModelGPU)
268     Завершает вызов без значения
271   Объявляет — TSharedPtr<IModelGPU> FaceDetectorModelGPU = Runtime->CreateModelGPU(FaceDetectorModelData);
272   Если (!FaceDetectorModelGPU)
274     Завершает вызов без значения
277   Объявляет — TSharedPtr<IModelGPU> EyebrowTrackerModelGPU = Runtime->CreateModelGPU(EyebrowTrackerModelData);
278   Если (!EyebrowTrackerModelGPU)
280     Завершает вызов без значения
283   Объявляет — TSharedPtr<IModelGPU> EyeTrackerModelGPU = Runtime->CreateModelGPU(EyeTrackerModelData);
284   Если (!EyeTrackerModelGPU)
286     Завершает вызов без значения
289   Объявляет — TSharedPtr<IModelGPU> LipsTrackerModelGPU = Runtime->CreateModelGPU(LipsTrackerModelData);
290   Если (!LipsTrackerModelGPU)
292     Завершает вызов без значения
295   Объявляет — TSharedPtr<IModelGPU> LipZipTrackerModelGPU = Runtime->CreateModelGPU(LipZipTrackerModelData);
296   Если (!LipZipTrackerModelGPU)
298     Завершает вызов без значения
301   Объявляет — TSharedPtr<IModelGPU> NasolabialNoseTrackerModelGPU = Runtime->CreateModelGPU(NasolabialNoseTrackerModelData);
302   Если (!NasolabialNoseTrackerModelGPU)
304     Завершает вызов без значения
307   Объявляет — TSharedPtr<IModelGPU> ChinTrackerModelGPU = Runtime->CreateModelGPU(ChinTrackerModelData);
308   Если (!ChinTrackerModelGPU)
310     Завершает вызов без значения
313   Объявляет — TSharedPtr<IModelGPU> TeethTrackerModelGPU = Runtime->CreateModelGPU(TeethTrackerModelData);
314   Если (!TeethTrackerModelGPU)
316     Завершает вызов без значения
319   Объявляет — TSharedPtr<IModelGPU> TeethConfidenceModelGPU = Runtime->CreateModelGPU(TeethConfidenceModelData);
320   Если (!TeethConfidenceModelGPU)
322     Завершает вызов без значения
325   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS verify(SetTrackers(FaceTrackerModelGPU->CreateModelInstanceGPU(), FaceDetectorModelGPU->CreateModelInstanceGPU(), EyebrowTrackerModelGPU->CreateModelInstanceGPU(), EyeTrackerModelGPU->CreateModelInstanceGPU(), LipsTrackerModelGPU->CreateModelInstanceGPU(), LipZipTrackerModelGPU->CreateModelInstanceGPU(), NasolabialNoseTrackerModelGPU->CreateModelInstanceGPU(), ChinTrackerModelGPU->CreateModelInstanceGPU(), TeethTrackerModelGPU->CreateModelInstanceGPU(), TeethConfidenceModelGPU->CreateModelInstanceGPU()));
327   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
329 Иначе
331   Объявляет — TWeakInterfacePtr<INNERuntimeCPU> Runtime = GetRuntime<INNERuntimeCPU>(Backend);
332   Если (!Runtime.IsValid())
334     Завершает вызов без значения
337   Объявляет — TSharedPtr<IModelCPU> FaceTrackerModelCPU = Runtime->CreateModelCPU(FaceTrackerModelData);
338   Если (!FaceTrackerModelCPU)
340     Завершает вызов без значения
343   Объявляет — TSharedPtr<IModelCPU> FaceDetectorModelCPU = Runtime->CreateModelCPU(FaceDetectorModelData);
344   Если (!FaceDetectorModelCPU)
346     Завершает вызов без значения
349   Объявляет — TSharedPtr<IModelCPU> EyebrowTrackerModelCPU = Runtime->CreateModelCPU(EyebrowTrackerModelData);
350   Если (!EyebrowTrackerModelCPU)
352     Завершает вызов без значения
355   Объявляет — TSharedPtr<IModelCPU> EyeTrackerModelCPU = Runtime->CreateModelCPU(EyeTrackerModelData);
356   Если (!EyeTrackerModelCPU)
358     Завершает вызов без значения
361   Объявляет — TSharedPtr<IModelCPU> LipsTrackerModelCPU = Runtime->CreateModelCPU(LipsTrackerModelData);
362   Если (!LipsTrackerModelCPU)
364     Завершает вызов без значения
367   Объявляет — TSharedPtr<IModelCPU> LipZipTrackerModelCPU = Runtime->CreateModelCPU(LipZipTrackerModelData);
368   Если (!LipZipTrackerModelCPU)
370     Завершает вызов без значения
373   Объявляет — TSharedPtr<IModelCPU> NasolabialNoseTrackerModelCPU = Runtime->CreateModelCPU(NasolabialNoseTrackerModelData);
374   Если (!NasolabialNoseTrackerModelCPU)
376     Завершает вызов без значения
379   Объявляет — TSharedPtr<IModelCPU> ChinTrackerModelCPU = Runtime->CreateModelCPU(ChinTrackerModelData);
380   Если (!ChinTrackerModelCPU)
382     Завершает вызов без значения
385   Объявляет — TSharedPtr<IModelCPU> TeethTrackerModelCPU = Runtime->CreateModelCPU(TeethTrackerModelData);
386   Если (!TeethTrackerModelCPU)
388     Завершает вызов без значения
391   Объявляет — TSharedPtr<IModelCPU> TeethConfidenceModelCPU = Runtime->CreateModelCPU(TeethConfidenceModelData);
392   Если (!TeethConfidenceModelCPU)
394     Завершает вызов без значения
397   Вызывает verify(SetTrackers(FaceTrackerModelCPU->CreateModelInstanceCPU(), FaceDetectorModelCPU->CreateModelInstanceCPU(), EyebrowTrackerModelCPU->CreateModelInstanceCPU(), EyeTrackerModelCPU->CreateModelInstanceCPU(), LipsTrackerModelCPU->CreateModelInstanceCPU(), LipZipTrackerModelCPU->CreateModelInstanceCPU(), NasolabialNoseTrackerModelCPU->CreateModelInstanceCPU(), ChinTrackerModelCPU->CreateModelInstanceCPU(), TeethTrackerModelCPU->CreateModelInstanceCPU(), TeethConfidenceModelCPU->CreateModelInstanceCPU()))
```

<a id="sym-483136"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHyprsenseNodeBase,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-483137"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::FHyprsenseNodeBase

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 30 · function

```
UE::MetaHuman::Pipeline::FHyprsenseNodeBase::FHyprsenseNodeBase(const FString & InTypeName,const FString & InName)
```

AST · строки 30–32

```
30 Инициализирует — : FNode(InTypeName, InName)
31 Пустое тело функции.
```

<a id="sym-483138"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::AddContourToOutput

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 34 · function

```
void UE::MetaHuman::Pipeline::FHyprsenseNodeBase::AddContourToOutput(const TArray<float> & InPoints,const TArray<float> & InConfidences,const TMap<FString,Interval> & InCurveMap,const TMap<FString,int32> & InLandmarkMap,FFrameTrackingContourData & OutResult)
```

AST · строки 34–78

```
36 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FHyprsenseNodeBase::AddContourToOutput)
38 Если (!InPoints.IsEmpty())
40   Перебор — for (const TPair<FString, Interval>& Curve : InCurveMap)
42     Объявляет — int32 Size = FMath::Abs(Curve.Value.End - Curve.Value.Start) + 1 + Curve.Value.AdditionalIndices.Num();
43     Объявляет — FTrackingContour Contour;
44     Вызывает Contour.DensePoints.SetNum(Size)
45     Вызывает Contour.DensePointsConfidence.SetNum(Size)
47     Объявляет — int32 Step = Curve.Value.End > Curve.Value.Start ? 1 : -1;
49     Объявляет — int32 K{};
50     Цикл — for (int32 I = Curve.Value.Start; Step > 0 ? I <= Curve.Value.End : I >= Curve.Value.End; I += Step, ++K)
52       Записывает в Contour.DensePoints[K].X значение InPoints[2 * I]
53       Записывает в Contour.DensePoints[K].Y значение InPoints[2 * I + 1]
54       Записывает в Contour.DensePointsConfidence[K] значение InConfidences[I]
56     Цикл — for (int32 I = 0; I < Curve.Value.AdditionalIndices.Num(); ++I, ++K)
58       Объявляет — const int32 Index = Curve.Value.AdditionalIndices[I];
59       Записывает в Contour.DensePoints[K].X значение InPoints[2 * Index]
60       Записывает в Contour.DensePoints[K].Y значение InPoints[2 * Index + 1]
61       Записывает в Contour.DensePointsConfidence[K] значение InConfidences[Index]
63     Вызывает OutResult.TrackingContours.Add(Curve.Key, Contour)
66   Перебор — for (const TPair<FString, int32>& Landmark : InLandmarkMap)
68     Объявляет — FTrackingContour Contour;
69     Вызывает Contour.DensePoints.SetNum(1)
70     Вызывает Contour.DensePointsConfidence.SetNum(1)
71     Записывает в Contour.DensePoints[0].X значение InPoints[2 * Landmark.Value]
72     Записывает в Contour.DensePoints[0].Y значение InPoints[2 * Landmark.Value + 1]
73     Записывает в Contour.DensePointsConfidence[0] значение InConfidences[Landmark.Value]
75     Вызывает OutResult.TrackingContours.Add(Landmark.Key, Contour)
```

<a id="sym-483139"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::CheckTrackers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 80 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseNodeBase::CheckTrackers(const TMap<ETrackerType,UE::NNE::FTensorShape> & InputValidationMap,const TMap<ETrackerType,TArray<UE::NNE::FTensorShape>> & OutputValidationMap,const TMap<TSharedPtr<UE::NNE::IModelInstanceRunSync>,ETrackerType> & TrackerTypeMap)
```

AST · строки 80–254

```
84 Объявляет — using namespace UE::NNE;
87 Объявляет — const TMap<ETrackerType, TArray<FacePart>> InputSizeMap = { {ETrackerType::EyebrowTracker, {RightEyeBrow,LeftEyeBrow}}, {ETrackerType::EyeTracker, {RightEye,LeftEye}}, {ETrackerType::LipsTracker, {Lips}}, {ETrackerType::LipzipTracker, {Lipzip}}, {ETrackerType::NasoLabialTracker, {NasolabialNose}}, {ETrackerType::ChinTracker, {Chin}}, {ETrackerType::TeethTracker, {Teeth}}, {ETrackerType::TeethConfidenceTracker, {TeethConfidence}} };
97 Объявляет — TMap<ETrackerType, UE::NNE::FTensorShape> NewInputValidationMap;
99 Перебор — for (auto Tuple : TrackerTypeMap)
101   Объявляет — TSharedPtr<IModelInstanceRunSync>& Model = Tuple.Key;
102   Объявляет — FTensorShape ModelInputInfo = InputValidationMap[Tuple.Value];
103   Объявляет — FString TrackerName = TrackerNames[Tuple.Value];
105   Если (!Model.IsValid())
107     Записывает в EErrorCode значение ErrorCode::InvalidTracker
108     Записывает в ErrorMessage значение TrackerName + TEXT(" is invalid.")
109     Возвращает false
112   Объявляет — TConstArrayView<FTensorDesc> InputTensorDesc = Model->GetInputTensorDescs();
113   Если (InputTensorDesc.Num() == 1)
115     Объявляет — FSymbolicTensorShape TensorShape = InputTensorDesc[0].GetShape();
116     Объявляет — TConstArrayView<int32> ShapeData = TensorShape.GetData();
117     Если (ShapeData.Num() == 4)
119       Объявляет — TConstArrayView<uint32> OrigShapeData = ModelInputInfo.GetData();
120       Объявляет — bool bFlag = false;
121       Цикл — for (int32 I = 0; I < ShapeData.Num(); I++)
123         Если (ShapeData[I] != OrigShapeData[I])
125           Записывает в bFlag значение true
128       Если (bFlag)
131         Если (ShapeData[2] != ShapeData[3])
133           Записывает в EErrorCode значение ErrorCode::InvalidTracker
134           Записывает в ErrorMessage значение TrackerName + TEXT(" tracker expects a non-square input image which is not allowed.")
135           Возвращает false
137         Вызывает UE_LOGF(LogHyprsenseNodeBase, Warning, "%ls", *FString::Printf(TEXT("Using custom tracker model of input resolution %d x %d for part: %s"), ShapeData[2], ShapeData[3], *TrackerName))
140       Объявляет — FTensorShape NewTensorShape = FTensorShape::Make({ (unsigned int)ShapeData[0],(unsigned int)ShapeData[1], (unsigned int)ShapeData[2], (unsigned int)ShapeData[3] });
141       Вызывает NewTensorShape.MakeFromSymbolic(TensorShape)
142       Вызывает NewInputValidationMap.Add(Tuple.Value, NewTensorShape)
144       Если (Tuple.Value == ETrackerType::FaceDetector)
146         Записывает в DetectorInputSizeX значение ShapeData[2]
147         Записывает в DetectorInputSizeY значение ShapeData[3]
149       Иначе
149         Если (Tuple.Value == ETrackerType::FaceTracker)
151           Записывает в TrackerInputSizeX значение ShapeData[2]
152           Записывает в TrackerInputSizeY значение ShapeData[3]
154         Иначе
156           Перебор — for (int32 I : InputSizeMap[Tuple.Value])
158             Записывает в TrackerPartInputSizeX[I] значение ShapeData[2]
159             Записывает в TrackerPartInputSizeY[I] значение ShapeData[3]
163     Иначе
165       Записывает в EErrorCode значение ErrorCode::InvalidTracker
166       Записывает в ErrorMessage значение TrackerName + TEXT(" tracker expects a single input with shape data of length 4.")
167       Возвращает false
170   Иначе
172     Записывает в EErrorCode значение ErrorCode::InvalidTracker
173     Записывает в ErrorMessage значение TrackerName + TEXT(" tracker expects a single input.")
174     Возвращает false
178   Объявляет — TConstArrayView<FTensorDesc> OutputTensorDesc = Model->GetOutputTensorDescs();
179   Объявляет — const TArray<FTensorShape>* Shapes = OutputValidationMap.Find(Tuple.Value);
180   Вызывает check(Shapes != nullptr)
181   Если (OutputTensorDesc.Num() == Shapes->Num())
183     Цикл — for (int32 ShapeInd = 0; ShapeInd < Shapes->Num(); ++ShapeInd)
185       Объявляет — TConstArrayView<uint32> ShapeDataExpected = (*Shapes)[static_cast<uint32>(ShapeInd)].GetData();
186       Объявляет — FSymbolicTensorShape TensorShape = OutputTensorDesc[ShapeInd].GetShape();
187       Объявляет — TConstArrayView<int32> ShapeData = TensorShape.GetData();
189       Если (TensorShape.Rank() == 0)
191         Если (!ShapeDataExpected.IsEmpty())
193           Записывает в EErrorCode значение ErrorCode::InvalidTracker
194           Записывает в ErrorMessage значение TrackerName + TEXT(" tracker number of outputs is incorrect")
195           Возвращает false
198       Иначе
201         Если (ShapeData.Num() == ShapeDataExpected.Num())
203           Цикл — for (int32 ShapeDataInd = 0; ShapeDataInd < ShapeData.Num(); ++ShapeDataInd)
205             Если (static_cast<int32>(ShapeDataExpected[ShapeDataInd]) != ShapeData[ShapeDataInd])
207               Записывает в EErrorCode значение ErrorCode::InvalidTracker
208               Записывает в ErrorMessage значение TrackerName + TEXT(" tracker number of outputs is incorrect")
209               Возвращает false
214         Иначе
216           Записывает в EErrorCode значение ErrorCode::InvalidTracker
217           Записывает в ErrorMessage значение TrackerName + TEXT(" tracker number of outputs is incorrect")
218           Возвращает false
223   Иначе
225     Записывает в EErrorCode значение ErrorCode::InvalidTracker
226     Записывает в ErrorMessage значение TrackerName + TEXT(" tracker number of outputs is incorrect")
227     Возвращает false
233 Записывает в bIsInitialized значение false
234 Перебор — for (auto Tuple : TrackerTypeMap)
236   Объявляет — FString TrackerName = TrackerNames[Tuple.Value];
237   Объявляет — TSharedPtr<IModelInstanceRunSync>& Model = Tuple.Key;
238   Объявляет — FTensorShape ModelInfo = NewInputValidationMap[Tuple.Value];
239   Если (!Model.IsValid())
241     Записывает в EErrorCode значение ErrorCode::InvalidTracker
242     Записывает в ErrorMessage значение TrackerName + " is invalid"
243     Возвращает false
245   Если (Model->SetInputTensorShapes({ ModelInfo }) != IModelInstanceRunSync::ESetInputTensorShapesStatus::Ok)
247     Записывает в EErrorCode значение ErrorCode::InvalidTracker
248     Записывает в ErrorMessage значение TrackerName + " is invalid"
249     Возвращает false
252 Записывает в bIsInitialized значение true
253 Возвращает true
```

<a id="sym-483140"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::ProcessLandmarks

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 256 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseNodeBase::ProcessLandmarks(const FUEImageDataType & Input,bool isRealtime,TArray<FHyprsenseNodeBase::PartPoints> & OutDenseTrackerPointsPerModelInversed,FHyprsenseNodeBase::PartPoints & OutSparseTrackerPointsInversed,bool bInRunSparseTrackerOnly)
```

AST · строки 256–554

```
258 Объявляет — using namespace UE::NNE;
260 Объявляет — bool bIsFaceTracked = true;
261 Объявляет — TArray<float> DetectorInputArray;
262 Объявляет — const uint8* OrgImg = Input.Data.GetData();
264 Вызывает OutDenseTrackerPointsPerModelInversed.Empty()
267 Если (!bIsFaceDetected)
269   Объявляет — Bbox FullBox = { 0, 0, 1.f, 1.f };
270   Объявляет — Matrix23f iTransform = GetTransformFromBbox(FullBox, Input.Width, Input.Height, DetectorInputSizeX, 0.0f, false, PartType::FaceDetector);
273   Записывает в DetectorInputArray значение WarpAffineBilinear(OrgImg, Input.Width, Input.Height, iTransform, DetectorInputSizeX, DetectorInputSizeY, true)
276   Объявляет — const int32 OutSize = 4212;
277   Объявляет — TArray<float, TAlignedHeapAllocator<64>> Scores{}, Boxes{};
279   Вызывает EFFECTIVE_TRACKER(FaceDetector)
280   Если (EffectiveFaceDetector.IsValid())
282     Вызывает Scores.SetNumUninitialized(1 * OutSize * 2)
283     Вызывает Boxes.SetNumUninitialized(1 * OutSize * 4)
284     Объявляет — TArray<FTensorBindingCPU> Inputs = { {(void*)DetectorInputArray.GetData(), DetectorInputArray.Num() * sizeof(float)} };
285     Объявляет — TArray<FTensorBindingCPU> Outputs = { {(void*)Scores.GetData(), Scores.Num() * sizeof(float)}, {(void*)Boxes.GetData(), Boxes.Num() * sizeof(float)} };
286     Если (EffectiveFaceDetector->RunSync(Inputs, Outputs) != IModelInstanceRunSync::ERunSyncStatus::Ok)
288       Записывает в EErrorCode значение ErrorCode::FailedToTrack
289       Записывает в ErrorMessage значение TEXT("Failed to run Face Detector model")
290       Возвращает false
293   Иначе
295     Записывает в EErrorCode значение ErrorCode::InvalidTracker
296     Записывает в ErrorMessage значение TEXT("Face Detector model is invalid")
297     Возвращает false
300   Объявляет — const float IouThreshold = 0.45f;
301   Объявляет — const float ProbThreshold = 0.3f;
302   Объявляет — const int32 TopK = 20;
305   Объявляет — TArray<Bbox> ResultBoxes = HardNMS(Scores, Boxes, IouThreshold, ProbThreshold, OutSize, TopK);
306   Если (ResultBoxes.IsEmpty())
308     Записывает в bIsFaceTracked значение false
309     Записывает в bIsFaceDetected значение false
311   Иначе
314     Записывает в LastTransform значение GetTransformFromBbox(ResultBoxes[0], Input.Width, Input.Height, TrackerInputSizeX, 0.0f, false, PartType::SparseTracker)
315     Записывает в bIsFaceDetected значение true
319 Объявляет — TArray<float>& OutputArrayInversed = OutSparseTrackerPointsInversed.Points;
320 Объявляет — TArray<PartPoints> OutputArrayPartInversed;
321 Вызывает OutputArrayInversed.Empty()
322 Вызывает OutputArrayPartInversed.SetNum(FacePart::Num)
323 Вызывает OutDenseTrackerPointsPerModelInversed.SetNum(FacePart::Num)
326 Если (bIsFaceTracked)
329   Объявляет — TArray<float, TAlignedHeapAllocator<64>> ResizedNNInput = WarpAffineBilinear(OrgImg, Input.Width, Input.Height, LastTransform, TrackerInputSizeX, TrackerInputSizeY, false);
331   Объявляет — const int32 Landmarks = 131;
332   Объявляет — TArray<float> OutputArrayCropped{}, Score{};
334   Вызывает EFFECTIVE_TRACKER(FaceTracker)
335   Если (EffectiveFaceTracker.IsValid())
337     Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FHyprsenseNodeBase::FaceTracker_Run)
339     Вызывает OutputArrayCropped.SetNumUninitialized(1 * Landmarks * 2)
340     Вызывает Score.SetNumUninitialized(1)
342     Объявляет — TArray<FTensorBindingCPU> Inputs = { {(void*)ResizedNNInput.GetData(), ResizedNNInput.Num() * sizeof(float)} };
343     Объявляет — TArray<FTensorBindingCPU> Outputs = { {(void*)OutputArrayCropped.GetData(), OutputArrayCropped.Num() * sizeof(float)}, {(void*)Score.GetData(), Score.Num() * sizeof(float)} };
345     Если (EffectiveFaceTracker->RunSync(Inputs, Outputs) != IModelInstanceRunSync::ERunSyncStatus::Ok)
347       Записывает в EErrorCode значение ErrorCode::FailedToTrack
348       Записывает в ErrorMessage значение TEXT("Failed to run Face Tracker model")
349       Возвращает false
352   Иначе
354     Записывает в EErrorCode значение ErrorCode::InvalidTracker
355     Записывает в ErrorMessage значение TEXT("Face Tracker model is invalid")
356     Возвращает false
360   Если (OutputArrayCropped.IsEmpty() || Score[0] < FaceScoreThreshold)
362     Записывает в bIsFaceDetected значение false
364   Иначе
367     Записывает в OutputArrayCropped значение GetLandmark131to159(OutputArrayCropped)
370     Записывает в OutputArrayInversed значение GetInversedPoints(OutputArrayCropped.GetData(), OutputArrayCropped.Num(), LastTransform)
371     Объявляет — float Rotation = GetRotationToUpright(OutputArrayInversed);
374     Записывает в LastTransform значение GetTransformFromLandmarkPart(Input.Width, Input.Height, TrackerInputSizeX, OutputArrayInversed, Rotation, false, PartType::SparseTracker)
376     Если (!bInRunSparseTrackerOnly)
378       Объявляет — TArray<TArray<float>> ResizedNNInputPart;
379       Объявляет — alignas(64) TArray<Matrix23f> TransformPart;
381       Вызывает ResizedNNInputPart.SetNum(FacePart::Num)
382       Вызывает TransformPart.SetNum(FacePart::Num)
385       Цикл — for (int32 I = 0; I < FacePart::Num; ++I)
387         Если (ProcessPart[I])
389           Вызывает EFFECTIVE_NNE_MODEL(I)
390           Если (EffectiveNNEModel != nullptr)
392             Если (!EffectiveNNEModel.IsValid())
394               Записывает в EErrorCode значение ErrorCode::InvalidTracker
395               Записывает в ErrorMessage значение TrackerNames[ETrackerType(I)] + TEXT(" is invalid")
396               Возвращает false
402       Объявляет — auto ProcessParts = [&](const int32 InModelIndex, const TArray<int32>& InModels) -> bool { ParallelFor(InModels.Num(), [&](int32 InModelArrayIndex) { const int32 ModelIndex = InModels[InModelArrayIndex]; const int32 InputX = TrackerPartInputSizeX[ModelIndex]; const int32 InputY = TrackerPartInputSizeY[ModelIndex]; // get bounding box from landmarks and get transform out of the bounding box with flip(for right eye+iris, eyebrow to make it "left-looking" TransformPart[ModelIndex] = GetTransformFromLandmarkFacePart(Input.Width, Input.Height, InputX, OutputArrayInversed, static_cast<FHyprsenseNodeBase::FacePart>(ModelIndex), Rotation, ImageFlipPart[ModelIndex], isRealtime); // crop image and prepare input to inject to each partwise tracker ResizedNNInputPart[ModelIndex] = WarpAffineBilinear(OrgImg, Input.Width, Input.Height, TransformPart[ModelIndex], InputX, InputY, false); }); int32 PointCount = 0; for (int32 ModelIndex : InModels) { PointCount += ResizedNNInputPart[ModelIndex].Num(); } TArray<float> NNInput; NNInput.Reserve(PointCount); for (int32 ModelIndex : InModels) { NNInput += ResizedNNInputPart[ModelIndex]; } TArray<FTensorBindingCPU> Inputs = { {(void*)NNInput.GetData(), NNInput.Num() * sizeof(float)} }; EFFECTIVE_NNE_MODEL(InModelIndex); TConstArrayView<FTensorDesc> OutputDescs = EffectiveNNEModel->GetOutputTensorDescs(); TArray<TArray<float>> OutputArrays; TArray<FTensorBindingCPU> Outputs; OutputArrays.SetNum(OutputDescs.Num()); Outputs.SetNum(OutputDescs.Num()); for (int i = 0; i < OutputDescs.Num(); i++) { int Volume = FTensorShape::MakeFromSymbolic(OutputDescs[i].GetShape()).Volume(); OutputArrays[i].SetNumUninitialized(Volume > 0 ? Volume : 1); Outputs[i] = { (void*)OutputArrays[i].GetData(), OutputArrays[i].Num() * sizeof(float) }; } if (EffectiveNNEModel->RunSync(Inputs, Outputs) != IModelInstanceRunSync::ERunSyncStatus::Ok) { return false; } TArrayView<float> OutputArrayPart = OutputArrays[0]; // size and offset will be different depends on the part (eye+iris, eyebrow != lips, Nasolabial) int32 Size = OutputArrayPart.Num(); Size = (CombineDataPart[InModelIndex]) ? Size / 2 : Size; const int32 Offset = (CombineDataPart[InModelIndex]) ? Size : 0; // whether the output of the model is the points or scores if (isScore[InModelIndex]) { OutputArrayPartInversed[InModelIndex].Points.SetNum(Size); FMemory::Memcpy(OutputArrayPartInversed[InModelIndex].Points.GetData(), OutputArrayPart.GetData() + Offset, Size * sizeof(float)); OutDenseTrackerPointsPerModelInversed[InModelIndex].Points += OutputArrayPartInversed[InModelIndex].Points; } else { // for eye+iris or eyebrow part, output will be attached to hard-wire for refinement tracker (Right -> Left order) if (CombineDataPart[InModelIndex]) { OutputArrayPartInversed[InModelIndex - 1].Points = GetInversedPoints(OutputArrayPart.GetData(), Size, TransformPart[InModelIndex - 1]); OutDenseTrackerPointsPerModelInversed[InModelIndex].Points = OutputArrayPartInversed[InModelIndex - 1].Points; } OutputArrayPartInversed[InModelIndex].Points = GetInversedPoints(OutputArrayPart.GetData() + Offset, Size, TransformPart[InModelIndex]); OutDenseTrackerPointsPerModelInversed[InModelIndex].Points += OutputArrayPartInversed[InModelIndex].Points; } return true; };
481       Объявляет — TArray<bool> ProcessedSuccessfully;
482       Объявляет — TArray<FString> ErrorMessages;
483       Вызывает ProcessedSuccessfully.SetNum(ProcessPart.Num())
484       Вызывает ErrorMessages.SetNum(ProcessPart.Num())
486       Вызывает ParallelFor(FacePart::Num, [&](int32 InModelIdx) { if (ProcessPart[InModelIdx]) { ProcessedSuccessfully[InModelIdx] = true; EFFECTIVE_NNE_MODEL(InModelIdx); if (EffectiveNNEModel != nullptr) // discard threads so that modelIdx is only models not face parts { switch (InModelIdx) // basic omp parallel sections { case FacePart::RightEyeBrow: // we dont know which is the model, but we know theres only one for both case FacePart::LeftEyeBrow: { ProcessedSuccessfully[InModelIdx] = ProcessParts(InModelIdx, { FacePart::RightEyeBrow, FacePart::LeftEyeBrow }); break; } case FacePart::RightEye: // we dont know which is the model, but we know theres only one for both case FacePart::LeftEye: { ProcessedSuccessfully[InModelIdx] = ProcessParts(InModelIdx, { FacePart::RightEye, FacePart::LeftEye }); break; } default: // all other batchsize 1 models go here { ProcessedSuccessfully[InModelIdx] = ProcessParts(InModelIdx, { InModelIdx }); break; } } } if (!ProcessedSuccessfully[InModelIdx]) { const FString* Name = TrackerNames.Find(ETrackerType(InModelIdx)); ErrorMessages[InModelIdx] = *Name + TEXT(" failed to track"); } } })
528       Записывает в ErrorMessage значение FString{}
529       Объявляет — bool bTrackingError = false;
530       Перебор — for (int32 ModelIndex : ProcessPart)
532         Если (ProcessPart[ModelIndex] && !ProcessedSuccessfully[ModelIndex])
534           Записывает в EErrorCode значение ErrorCode::FailedToTrack
535           Записывает в bTrackingError значение true
536           Если (ErrorMessage.IsEmpty())
538             Записывает в ErrorMessage значение ErrorMessages[ModelIndex]
540           Иначе
542             Записывает в ErrorMessage значение ErrorMessage + "\n" + ErrorMessages[ModelIndex]
546       Если (bTrackingError)
548         Возвращает false
553 Возвращает true
```

<a id="sym-483141"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::ProcessLandmarks::__anon5b4b68b90102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 403 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseNodeBase::ProcessLandmarks::__anon5b4b68b90102(const int32 InModelIndex, const TArray<int32>& InModels)
```

Лямбда AST · строки 403–479

```
402 Захват лямбды — [&]
404 Вызывает ParallelFor(InModels.Num(), [&](int32 InModelArrayIndex) { const int32 ModelIndex = InModels[InModelArrayIndex]; const int32 InputX = TrackerPartInputSizeX[ModelIndex]; const int32 InputY = TrackerPartInputSizeY[ModelIndex]; // get bounding box from landmarks and get transform out of the bounding box with flip(for right eye+iris, eyebrow to make it "left-looking" TransformPart[ModelIndex] = GetTransformFromLandmarkFacePart(Input.Width, Input.Height, InputX, OutputArrayInversed, static_cast<FHyprsenseNodeBase::FacePart>(ModelIndex), Rotation, ImageFlipPart[ModelIndex], isRealtime); // crop image and prepare input to inject to each partwise tracker ResizedNNInputPart[ModelIndex] = WarpAffineBilinear(OrgImg, Input.Width, Input.Height, TransformPart[ModelIndex], InputX, InputY, false); })
417 Объявляет — int32 PointCount = 0;
418 Перебор — for (int32 ModelIndex : InModels)
420   Обновляет PointCount операцией += с ResizedNNInputPart[ModelIndex].Num()
423 Объявляет — TArray<float> NNInput;
424 Вызывает NNInput.Reserve(PointCount)
426 Перебор — for (int32 ModelIndex : InModels)
428   Обновляет NNInput операцией += с ResizedNNInputPart[ModelIndex]
431 Объявляет — TArray<FTensorBindingCPU> Inputs = { {(void*)NNInput.GetData(), NNInput.Num() * sizeof(float)} };
433 Вызывает EFFECTIVE_NNE_MODEL(InModelIndex)
434 Объявляет — TConstArrayView<FTensorDesc> OutputDescs = EffectiveNNEModel->GetOutputTensorDescs();
435 Объявляет — TArray<TArray<float>> OutputArrays;
436 Объявляет — TArray<FTensorBindingCPU> Outputs;
438 Вызывает OutputArrays.SetNum(OutputDescs.Num())
439 Вызывает Outputs.SetNum(OutputDescs.Num())
440 Цикл — for (int i = 0; i < OutputDescs.Num(); i++)
442   Объявляет — int Volume = FTensorShape::MakeFromSymbolic(OutputDescs[i].GetShape()).Volume();
443   Вызывает OutputArrays[i].SetNumUninitialized(Volume > 0 ? Volume : 1)
444   Записывает в Outputs[i] значение { (void*)OutputArrays[i].GetData(), OutputArrays[i].Num() * sizeof(float) }
446 Если (EffectiveNNEModel->RunSync(Inputs, Outputs) != IModelInstanceRunSync::ERunSyncStatus::Ok)
448   Возвращает false
451 Объявляет — TArrayView<float> OutputArrayPart = OutputArrays[0];
454 Объявляет — int32 Size = OutputArrayPart.Num();
455 Записывает в Size значение (CombineDataPart[InModelIndex]) ? Size / 2 : Size
456 Объявляет — const int32 Offset = (CombineDataPart[InModelIndex]) ? Size : 0;
459 Если (isScore[InModelIndex])
461   Вызывает OutputArrayPartInversed[InModelIndex].Points.SetNum(Size)
462   Вызывает FMemory::Memcpy(OutputArrayPartInversed[InModelIndex].Points.GetData(), OutputArrayPart.GetData() + Offset, Size * sizeof(float))
463   Обновляет OutDenseTrackerPointsPerModelInversed[InModelIndex].Points операцией += с OutputArrayPartInversed[InModelIndex].Points
465 Иначе
468   Если (CombineDataPart[InModelIndex])
470     Записывает в OutputArrayPartInversed[InModelIndex - 1].Points значение GetInversedPoints(OutputArrayPart.GetData(), Size, TransformPart[InModelIndex - 1])
471     Записывает в OutDenseTrackerPointsPerModelInversed[InModelIndex].Points значение OutputArrayPartInversed[InModelIndex - 1].Points
474   Записывает в OutputArrayPartInversed[InModelIndex].Points значение GetInversedPoints(OutputArrayPart.GetData() + Offset, Size, TransformPart[InModelIndex])
475   Обновляет OutDenseTrackerPointsPerModelInversed[InModelIndex].Points операцией += с OutputArrayPartInversed[InModelIndex].Points
478 Возвращает true
```

<a id="sym-483142"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::ProcessLandmarks::__anon5b4b68b90102::__anon5b4b68b90202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 405 · function

```
UE::MetaHuman::Pipeline::FHyprsenseNodeBase::ProcessLandmarks::__anon5b4b68b90102::__anon5b4b68b90202(int32 InModelArrayIndex)
```

Лямбда AST · строки 405–415

```
404 Захват лямбды — [&]
406 Объявляет — const int32 ModelIndex = InModels[InModelArrayIndex];
407 Объявляет — const int32 InputX = TrackerPartInputSizeX[ModelIndex];
408 Объявляет — const int32 InputY = TrackerPartInputSizeY[ModelIndex];
411 Записывает в TransformPart[ModelIndex] значение GetTransformFromLandmarkFacePart(Input.Width, Input.Height, InputX, OutputArrayInversed, static_cast<FHyprsenseNodeBase::FacePart>(ModelIndex), Rotation, ImageFlipPart[ModelIndex], isRealtime)
414 Записывает в ResizedNNInputPart[ModelIndex] значение WarpAffineBilinear(OrgImg, Input.Width, Input.Height, TransformPart[ModelIndex], InputX, InputY, false)
```

<a id="sym-483143"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::ProcessLandmarks::__anon5b4b68b90302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 487 · function

```
UE::MetaHuman::Pipeline::FHyprsenseNodeBase::ProcessLandmarks::__anon5b4b68b90302(int32 InModelIdx)
```

Лямбда AST · строки 487–525

```
486 Захват лямбды — [&]
488 Если (ProcessPart[InModelIdx])
490   Записывает в ProcessedSuccessfully[InModelIdx] значение true
492   Вызывает EFFECTIVE_NNE_MODEL(InModelIdx)
493   Если (EffectiveNNEModel != nullptr)
496     Выбор ветви — switch (InModelIdx) // basic omp parallel sections
498       Ветка FacePart::RightEyeBrow
499       Ветка FacePart::LeftEyeBrow
501         Записывает в ProcessedSuccessfully[InModelIdx] значение ProcessParts(InModelIdx, { FacePart::RightEyeBrow, FacePart::LeftEyeBrow })
502         Выходит из ближайшего цикла или switch — break;
504       Ветка FacePart::RightEye
505       Ветка FacePart::LeftEye
507         Записывает в ProcessedSuccessfully[InModelIdx] значение ProcessParts(InModelIdx, { FacePart::RightEye, FacePart::LeftEye })
508         Выходит из ближайшего цикла или switch — break;
510       Ветка default
512         Записывает в ProcessedSuccessfully[InModelIdx] значение ProcessParts(InModelIdx, { InModelIdx })
513         Выходит из ближайшего цикла или switch — break;
518   Если (!ProcessedSuccessfully[InModelIdx])
520     Объявляет — const FString* Name = TrackerNames.Find(ETrackerType(InModelIdx));
521     Записывает в ErrorMessages[InModelIdx] значение *Name + TEXT(" failed to track")
```

<a id="sym-483144"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetErrorMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 556 · function

```
FString UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetErrorMessage() const
```

AST · строки 556–559

```
558 Возвращает ErrorMessage
```

<a id="sym-483145"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetErrorCode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 561 · function

```
FHyprsenseNodeBase::ErrorCode UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetErrorCode() const
```

AST · строки 561–564

```
563 Возвращает EErrorCode
```

<a id="sym-483146"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::InitTransformLandmark131to159

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 566 · function

```
void UE::MetaHuman::Pipeline::FHyprsenseNodeBase::InitTransformLandmark131to159()
```

AST · строки 566–591

```
568 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FHyprsenseNodeBase::InitTransformLandmark131to159)
570 Вызывает Index131to159.SetNum(159)
572 Объявляет — const TArray<int32> Target = { 18, 20, 22, 24, 27, 29, 31, 33, 35, 37, 39, 41, 44, 46, 48, 50, 71, 73, 75, 77, 79, 81, 83, 85, 87, 89, 91, 93 , -1 };
573 Объявляет — int32 TargetIdx = 0;
574 Объявляет — int32 LandmarkIdx = 0;
575 Объявляет — int32 Idx = 0;
577 Цикл с условием — while (Idx < 159)
579   Если (Target[TargetIdx] == Idx)
581     Записывает в Index131to159[Idx++] значение InvalidMarker
582     Записывает в Index131to159[Idx++] значение LandmarkIdx
583     Операция — TargetIdx++
585   Иначе
587     Записывает в Index131to159[Idx++] значение LandmarkIdx
589   Операция — LandmarkIdx++
```

<a id="sym-483147"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetLandmark131to159

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 593 · function

```
TArray<float> UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetLandmark131to159(const TArray<float> & InLandmarks131)
```

AST · строки 593–621

```
595 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FHyprsenseNodeBase::GetLandmark131to159)
597 Объявляет — const TArray<int32> Source = { 17, 18, 18, 19, 19, 20, 20, 21, 22, 23, 23, 24, 24, 25, 25, 17, 26, 27, 27, 28, 28, 29, 29, 30, 31, 32, 32, 33, 33, 34, 34, 26, 54, 55, 55, 56, 56, 57, 57, 58, 58, 59, 59, 54, 60, 61, 61, 62, 62, 63, 63, 64, 64, 65, 65, 60 };
601 Объявляет — int32 SourceIdx = 0;
603 Объявляет — TArray<float> Landmarks159;
604 Вызывает Landmarks159.SetNum(159 * 2)
606 Цикл — for (int32 I = 0; I < 159; ++I)
608   Если (Index131to159[I] == InvalidMarker)
610     Записывает в Landmarks159[I * 2 + 0] значение (InLandmarks131[Source[SourceIdx * 2] * 2 + 0] + InLandmarks131[Source[SourceIdx * 2 + 1] * 2 + 0]) / 2.0f
611     Записывает в Landmarks159[I * 2 + 1] значение (InLandmarks131[Source[SourceIdx * 2] * 2 + 1] + InLandmarks131[Source[SourceIdx * 2 + 1] * 2 + 1]) / 2.0f
612     Операция — SourceIdx++
614   Иначе
616     Записывает в Landmarks159[I * 2 + 0] значение InLandmarks131[Index131to159[I] * 2 + 0]
617     Записывает в Landmarks159[I * 2 + 1] значение InLandmarks131[Index131to159[I] * 2 + 1]
620 Возвращает Landmarks159
```

<a id="sym-483148"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::SelectLandmarksToCrop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 623 · function

```
TArray<float> UE::MetaHuman::Pipeline::FHyprsenseNodeBase::SelectLandmarksToCrop(const TArray<float> & InLandmarks,const TArray<int32> & InLandmarkIndices,const TArray<int32> & LandmarkRangeIdxNormal,const TArray<int32> & InLandmarkIdxRangeExtra,const TArray<int32> & InLandmarkIdxCenter,const TArray<int32> & InLandmarkIdxCenterExtra,const TArray<int32> & InLandmarkIdxExtra)
```

AST · строки 623–683

```
625 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FHyprsenseNodeBase::SelectLandmarksToCrop)
627 Объявляет — TArray<float> LandmarkSelections;
629 Цикл — for (int32 I = 0; I < InLandmarkIndices.Num(); ++I)
631   Вызывает LandmarkSelections.Add(InLandmarks[InLandmarkIndices[I] * 2 + 0])
632   Вызывает LandmarkSelections.Add(InLandmarks[InLandmarkIndices[I] * 2 + 1])
635 Если (LandmarkRangeIdxNormal.Num() == 2)
637   Цикл — for (int32 I = LandmarkRangeIdxNormal[0]; I < LandmarkRangeIdxNormal[1]; ++I)
639     Вызывает LandmarkSelections.Add(InLandmarks[I * 2 + 0])
640     Вызывает LandmarkSelections.Add(InLandmarks[I * 2 + 1])
644 Если (InLandmarkIdxRangeExtra.Num() == 3)
646   Цикл — for (int32 I = InLandmarkIdxRangeExtra[0]; I < InLandmarkIdxRangeExtra[1]; ++I)
648     Вызывает LandmarkSelections.Add(3 * InLandmarks[I * 2 + 0] - 2 * InLandmarks[(InLandmarkIdxRangeExtra[2] - I) * 2 + 0])
649     Вызывает LandmarkSelections.Add(3 * InLandmarks[I * 2 + 1] - 2 * InLandmarks[(InLandmarkIdxRangeExtra[2] - I) * 2 + 1])
652 Иначе
652   Если (InLandmarkIdxRangeExtra.Num() == 2)
654     Вызывает LandmarkSelections.Add(3 * InLandmarks[InLandmarkIdxRangeExtra[0] * 2 + 0] - 2 * InLandmarks[InLandmarkIdxRangeExtra[1] * 2 + 0])
655     Вызывает LandmarkSelections.Add(3 * InLandmarks[InLandmarkIdxRangeExtra[0] * 2 + 1] - 2 * InLandmarks[InLandmarkIdxRangeExtra[1] * 2 + 1])
659 Если (InLandmarkIdxCenter.Num() == 4)
661   Вызывает LandmarkSelections.Add(0.5f * (InLandmarks[InLandmarkIdxCenter[0] * 2 + 0] + InLandmarks[InLandmarkIdxCenter[1] * 2 + 0]))
662   Вызывает LandmarkSelections.Add(0.5f * (InLandmarks[InLandmarkIdxCenter[0] * 2 + 1] + InLandmarks[InLandmarkIdxCenter[1] * 2 + 1]))
663   Вызывает LandmarkSelections.Add(2.0f * (InLandmarks[InLandmarkIdxCenter[2] * 2 + 0]) - InLandmarks[InLandmarkIdxCenter[3] * 2 + 0])
664   Вызывает LandmarkSelections.Add(2.0f * (InLandmarks[InLandmarkIdxCenter[2] * 2 + 1]) - InLandmarks[InLandmarkIdxCenter[3] * 2 + 1])
667 Если (InLandmarkIdxCenterExtra.Num() > 0)
669   Цикл — for (int32 I = 0; I < InLandmarkIdxCenterExtra.Num(); I += 2)
671     Вызывает LandmarkSelections.Add(2 * InLandmarks[InLandmarkIdxCenterExtra[I] * 2 + 0] - InLandmarks[InLandmarkIdxCenterExtra[I + 1] * 2 + 0])
672     Вызывает LandmarkSelections.Add(2 * InLandmarks[InLandmarkIdxCenterExtra[I] * 2 + 1] - InLandmarks[InLandmarkIdxCenterExtra[I + 1] * 2 + 1])
676 Если (InLandmarkIdxExtra.Num() == 3)
678   Вызывает LandmarkSelections.Add(2.0f * InLandmarks[InLandmarkIdxExtra[0] * 2 + 0] - 0.5f * (InLandmarks[InLandmarkIdxExtra[1] * 2 + 0] + InLandmarks[InLandmarkIdxExtra[2] * 2 + 0]))
679   Вызывает LandmarkSelections.Add(2.0f * InLandmarks[InLandmarkIdxExtra[0] * 2 + 1] - 0.5f * (InLandmarks[InLandmarkIdxExtra[1] * 2 + 1] + InLandmarks[InLandmarkIdxExtra[2] * 2 + 1]))
682 Возвращает LandmarkSelections
```

<a id="sym-483149"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetTransformFromLandmarkFacePart

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 685 · function

```
FHyprsenseNodeBase::Matrix23f UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetTransformFromLandmarkFacePart(int32 InImageWidth,int32 InImageHeight,int32 InCropBoxSize,const TArray<float> & InLandmarks,FacePart InPartName,float InRotation,bool bFlip,bool isRealtime)
```

AST · строки 685–770

```
687 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FHyprsenseNodeBase::GetTransformFromLandmarkFacePart)
689 Объявляет — TArray<int32> LandmarkIndices = {};
690 Объявляет — TArray<int32> LandmarkIdxRangeNormal = {};
691 Объявляет — TArray<int32> LandmarkIdxRangeExtra = {};
692 Объявляет — TArray<int32> LandmarkIdxCenter = {};
693 Объявляет — TArray<int32> LandmarkIdxCenterExtra = {};
694 Объявляет — TArray<int32> LandmarkIdxExtra = {};
696 Объявляет — TArray<float> LandmarkSelections = {};
698 Если (InPartName == FacePart::LipsNasoNoseTeeth)
700   Записывает в LandmarkIndices значение { 12, 53 }
701   Записывает в LandmarkIdxRangeNormal значение { 4, 13 }
702   Записывает в LandmarkIdxCenterExtra значение { 154, 94, 158, 106 }
704 Иначе
704   Если (InPartName == FacePart::LeftEyeBrow)
706     Если (isRealtime)
708       Записывает в LandmarkIndices значение { 51, 52 }
709       Записывает в LandmarkIdxRangeExtra значение { 35, 43, 85 }
710       Записывает в LandmarkIdxCenter значение { 34, 16, 34, 82 }
712     Иначе
714       Записывает в LandmarkIdxCenterExtra значение { 21, 141, 38, 150, 0, 70, 16, 82, 8, 112 }
715       Записывает в LandmarkIdxRangeExtra значение { 62, 51 }
718   Иначе
718     Если (InPartName == FacePart::RightEyeBrow)
720       Если (isRealtime)
722         Записывает в LandmarkIndices значение { 51, 52 }
723         Записывает в LandmarkIdxRangeExtra значение { 18, 26, 51 }
724         Записывает в LandmarkIdxCenter значение { 17, 0, 17, 70 }
726       Иначе
728         Записывает в LandmarkIdxCenterExtra значение { 21, 141, 38, 150, 0, 70, 16, 82, 8, 112 }
729         Записывает в LandmarkIdxRangeExtra значение { 62, 51 }
732     Иначе
732       Если (InPartName == FacePart::Chin)
734         Записывает в LandmarkIdxCenterExtra значение { 21, 141, 38, 150, 0, 70, 16, 82, 8, 112 }
735         Записывает в LandmarkIdxRangeExtra значение { 62, 51 }
737       Иначе
737         Если (InPartName == FacePart::Teeth)
739           Записывает в LandmarkIndices значение { 154, 62, 158, 8 }
741         Иначе
741           Если (InPartName == FacePart::Lips || InPartName == FacePart::Lipzip)
743             Записывает в LandmarkIndices значение { 154, 62, 158, 8 }
745             Записывает в LandmarkIdxCenterExtra значение { 154, 94, 158, 106 }
746             Записывает в LandmarkIdxExtra значение { 112, 94, 106 }
748           Иначе
748             Если (InPartName == FacePart::TeethConfidence)
750               Записывает в LandmarkIndices значение { 98, 100, 102, 110, 112, 114 }
752             Иначе
752               Если (InPartName == FacePart::NasolabialNose)
754                 Записывает в LandmarkIndices значение { 4, 8, 12, 53, 57, 67 }
756               Иначе
756                 Если (InPartName == FacePart::LeftEye)
758                   Записывает в LandmarkIndices значение { 51, 52 }
759                   Записывает в LandmarkIdxRangeNormal значение { 34, 43 }
761                 Иначе
761                   Если (InPartName == FacePart::RightEye)
763                     Записывает в LandmarkIndices значение { 51, 52 }
764                     Записывает в LandmarkIdxRangeNormal значение { 17, 26 }
767 Записывает в LandmarkSelections значение SelectLandmarksToCrop(InLandmarks, LandmarkIndices, LandmarkIdxRangeNormal, LandmarkIdxRangeExtra, LandmarkIdxCenter, LandmarkIdxCenterExtra, LandmarkIdxExtra)
769 Возвращает GetTransformFromLandmarkPart(InImageWidth, InImageHeight, InCropBoxSize, LandmarkSelections, InRotation, bFlip, PartType::PartwiseTracker)
```

<a id="sym-483150"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetRotationToUpright

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 772 · function

```
float UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetRotationToUpright(const TArray<float> & InLandmarks)
```

AST · строки 772–785

```
774 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FHyprsenseNodeBase::GetRotationToUpright)
776 Объявляет — const int32 REyesIdx = 70;
777 Объявляет — const int32 LEyesIdx = 82;
779 Объявляет — const int32 X1 = InLandmarks[REyesIdx * 2];
780 Объявляет — const int32 Y1 = InLandmarks[REyesIdx * 2 + 1];
781 Объявляет — const int32 X2 = InLandmarks[LEyesIdx * 2];
782 Объявляет — const int32 Y2 = InLandmarks[LEyesIdx * 2 + 1];
784 Возвращает UKismetMathLibrary::Atan2(Y2 - Y1, X2 - X1)
```

<a id="sym-483151"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetTransformFromLandmarkPart

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 787 · function

```
FHyprsenseNodeBase::Matrix23f UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetTransformFromLandmarkPart(int32 InImageWidth,int32 InImageHeight,int32 InCropBoxSize,const TArray<float> & InLandmarks,float InRotation,bool bFlip,PartType InPartType)
```

AST · строки 787–822

```
789 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FHyprsenseNodeBase::GetTransformFromLandmarkPart)
791 Объявляет — float MinX = InImageWidth, MinY = InImageHeight;
792 Объявляет — float MaxX = 0, MaxY = 0;
794 Объявляет — FCriticalSection Mutex;
795 Объявляет — const int32 LandmarkSize = InLandmarks.Num() / 2;
796 Вызывает ParallelFor(LandmarkSize, [&](int32 I) { Matrix33f TransformSrcToDst; Eigen::Vector3f landmarkMatrix, RotatedLandmark; landmarkMatrix << InLandmarks[I * 2 + 0], InLandmarks[I * 2 + 1], 1; TransformSrcToDst << std::cos(InRotation), std::sin(InRotation), 0, -std::sin(InRotation), std::cos(InRotation), 0, 0, 0, 1; RotatedLandmark = TransformSrcToDst * landmarkMatrix; Mutex.Lock(); { MinX = (MinX > RotatedLandmark[0]) ? RotatedLandmark[0] : MinX; MaxX = (MaxX < RotatedLandmark[0]) ? RotatedLandmark[0] : MaxX; MinY = (MinY > RotatedLandmark[1]) ? RotatedLandmark[1] : MinY; MaxY = (MaxY < RotatedLandmark[1]) ? RotatedLandmark[1] : MaxY; } Mutex.Unlock(); })
815 Объявляет — Bbox LandmarkBox;
816 Записывает в LandmarkBox.X1 значение MinX / InImageWidth
817 Записывает в LandmarkBox.X2 значение MaxX / InImageWidth
818 Записывает в LandmarkBox.Y1 значение MinY / InImageHeight
819 Записывает в LandmarkBox.Y2 значение MaxY / InImageHeight
821 Возвращает GetTransformFromBbox(LandmarkBox, InImageWidth, InImageHeight, InCropBoxSize, InRotation, bFlip, InPartType)
```

<a id="sym-483152"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetTransformFromLandmarkPart::__anon5b4b68b90402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 797 · function

```
UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetTransformFromLandmarkPart::__anon5b4b68b90402(int32 I)
```

Лямбда AST · строки 797–813

```
796 Захват лямбды — [&]
798 Объявляет — Matrix33f TransformSrcToDst;
799 Объявляет — Eigen::Vector3f landmarkMatrix, RotatedLandmark;
801 Операция — landmarkMatrix << InLandmarks[I * 2 + 0], InLandmarks[I * 2 + 1], 1
802 Операция — TransformSrcToDst << std::cos(InRotation), std::sin(InRotation), 0, -std::sin(InRotation), std::cos(InRotation), 0, 0, 0, 1
803 Записывает в RotatedLandmark значение TransformSrcToDst * landmarkMatrix
805 Вызывает Mutex.Lock()
807 Записывает в MinX значение (MinX > RotatedLandmark[0]) ? RotatedLandmark[0] : MinX
808 Записывает в MaxX значение (MaxX < RotatedLandmark[0]) ? RotatedLandmark[0] : MaxX
809 Записывает в MinY значение (MinY > RotatedLandmark[1]) ? RotatedLandmark[1] : MinY
810 Записывает в MaxY значение (MaxY < RotatedLandmark[1]) ? RotatedLandmark[1] : MaxY
812 Вызывает Mutex.Unlock()
```

<a id="sym-483153"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetInversedBbox

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 825 · function

```
FHyprsenseNodeBase::Bbox UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetInversedBbox(Bbox & InBbox,const Matrix23f & InTransform)
```

AST · строки 825–842

```
827 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FHyprsenseNodeBase::GetInversedBbox)
829 Объявляет — Eigen::Affine2f Affine(InTransform);
831 Объявляет — Eigen::Vector2f CroppedBoxPt1 = Eigen::Vector2f(InBbox.X1, InBbox.Y1);
832 Объявляет — Eigen::Vector2f TransformedBoxPt1 = Affine * CroppedBoxPt1;
833 Записывает в InBbox.X1 значение TransformedBoxPt1.x()
834 Записывает в InBbox.Y1 значение TransformedBoxPt1.y()
836 Объявляет — Eigen::Vector2f CroppedBoxPt2 = Eigen::Vector2f(InBbox.X2, InBbox.Y2);
837 Объявляет — Eigen::Vector2f TransformedBoxPt2 = Affine * CroppedBoxPt2;
838 Записывает в InBbox.X2 значение TransformedBoxPt2.x()
839 Записывает в InBbox.Y2 значение TransformedBoxPt2.y()
841 Возвращает InBbox
```

<a id="sym-483154"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetInversedPoints

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 844 · function

```
TArray<float> UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetInversedPoints(float * InLandmarks,int32 InNum,const Matrix23f & InTransform)
```

AST · строки 844–862

```
846 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FHyprsenseNodeBase::GetInversedPoints)
848 Объявляет — TArray<float> InversedLandmarks;
849 Вызывает InversedLandmarks.SetNum(InNum)
850 Объявляет — Eigen::Affine2f Affine(InTransform);
852 Объявляет — const int32 NumPoints = InNum / 2;
853 Вызывает ParallelFor(NumPoints, [&](int32 I) { Eigen::Vector2f CroppedImgPt = Eigen::Vector2f(InLandmarks[I * 2 + 0], InLandmarks[I * 2 + 1]); Eigen::Vector2f OrigImgPt = Affine * CroppedImgPt; InversedLandmarks[I * 2 + 0] = OrigImgPt.x(); InversedLandmarks[I * 2 + 1] = OrigImgPt.y(); })
861 Возвращает InversedLandmarks
```

<a id="sym-483155"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetInversedPoints::__anon5b4b68b90502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 854 · function

```
UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetInversedPoints::__anon5b4b68b90502(int32 I)
```

Лямбда AST · строки 854–859

```
853 Захват лямбды — [&]
855 Объявляет — Eigen::Vector2f CroppedImgPt = Eigen::Vector2f(InLandmarks[I * 2 + 0], InLandmarks[I * 2 + 1]);
856 Объявляет — Eigen::Vector2f OrigImgPt = Affine * CroppedImgPt;
857 Записывает в InversedLandmarks[I * 2 + 0] значение OrigImgPt.x()
858 Записывает в InversedLandmarks[I * 2 + 1] значение OrigImgPt.y()
```

<a id="sym-483156"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetNNEBackend

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseNodeBase.cpp, строка 864 · function

```
FString UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetNNEBackend(void) const
```

AST · строки 864–881

```
866 Если (NNEBackend.IsEmpty())
868   Объявляет — const IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(TEXT("mh.FaceTracker.Backend"));
869   Если (ConsoleVariable)
871     Возвращает ConsoleVariable->GetString()
874   Вызывает UE_LOGF(LogHyprsenseNodeBase, Warning, "Failed to find mh.FaceTracker.Backend console variable")
875   Возвращает ""
877 Иначе
879   Возвращает NNEBackend
```

<a id="sym-483157"></a>

## UE::MetaHuman::Pipeline::FHyprsenseSparseNode::FHyprsenseSparseNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseSparseNode.cpp, строка 11 · function

```
UE::MetaHuman::Pipeline::FHyprsenseSparseNode::FHyprsenseSparseNode(const FString & InName)
```

AST · строки 11–18

```
11 Инициализирует — : FHyprsenseNodeBase("HyprsenseSparse", InName)
13 Вызывает Pins.Add(FPin("UE Image In", EPinDirection::Input, EPinType::UE_Image))
14 Вызывает Pins.Add(FPin("Contours Out", EPinDirection::Output, EPinType::Contours))
15 Записывает в TrackerPartInputSizeX значение { 256, 256, 0, 0, 0, 0, 0, 0, 0, 0, 0 }
16 Записывает в TrackerPartInputSizeY значение { 256, 256, 0, 0, 0, 0, 0, 0, 0, 0, 0 }
17 Записывает в ProcessPart значение { true, true, false, false, false, false, false, false, false, false, false }
```

<a id="sym-483158"></a>

## UE::MetaHuman::Pipeline::FHyprsenseSparseNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseSparseNode.cpp, строка 20 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseSparseNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 20–39

```
22 Если (!bIsInitialized)
24   Записывает в EErrorCode значение ErrorCode::InvalidTracker
25   Записывает в ErrorMessage значение "Not initialized."
26   Вызывает InPipelineData->SetErrorNodeCode(EErrorCode)
27   Вызывает InPipelineData->SetErrorNodeMessage(ErrorMessage)
28   Возвращает false
31 Вызывает InitTransformLandmark131to159()
33 Записывает в bIsFaceDetected значение false
34 Записывает в ErrorMessage значение ""
35 Операция — LastTransform << 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f
38 Возвращает true
```

<a id="sym-483159"></a>

## UE::MetaHuman::Pipeline::FHyprsenseSparseNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseSparseNode.cpp, строка 41 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseSparseNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 41–77

```
43 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FHyprsenseSparseNode::Process)
45 Если (!bIsInitialized)
47   Записывает в EErrorCode значение ErrorCode::InvalidTracker
48   Записывает в ErrorMessage значение "Not initialized."
49   Вызывает InPipelineData->SetErrorNodeCode(EErrorCode)
50   Вызывает InPipelineData->SetErrorNodeMessage(ErrorMessage)
51   Возвращает false
54 Объявляет — const FUEImageDataType& Input = InPipelineData->GetData<FUEImageDataType>(Pins[0]);
55 Объявляет — PartPoints SparseTrackerPointsInversed;
56 Объявляет — TArray<PartPoints> OutputArrayPerModelInversed;
57 Объявляет — bool bProcessedSuccessfully = ProcessLandmarks(Input, false, OutputArrayPerModelInversed, SparseTrackerPointsInversed, true);
60 Если (!bProcessedSuccessfully)
62   Вызывает InPipelineData->SetErrorNodeCode(EErrorCode)
63   Вызывает InPipelineData->SetErrorNodeMessage(ErrorMessage)
64   Возвращает false
66 Иначе
68   Объявляет — FFrameTrackingContourData Output;
71   Вызывает AddContourToOutput(SparseTrackerPointsInversed.Points, EmptyConfidences(SparseTrackerPointsInversed.Points.Num()), CurveSparseTrackerMap, LandmarkSparseTrackerMap, Output)
74   Вызывает InPipelineData->SetData<FFrameTrackingContourData>(Pins[1], MoveTemp(Output))
75   Возвращает true
```

<a id="sym-483160"></a>

## UE::MetaHuman::Pipeline::FHyprsenseSparseNode::SetTrackers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseSparseNode.cpp, строка 79 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseSparseNode::SetTrackers(const TSharedPtr<UE::NNE::IModelInstanceGPU> & InFaceTracker,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InFaceDetector)
```

AST с фрагментами · строки 79–89

```
82 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FaceTracker = InFaceTracker;
84 Записывает в FaceDetector значение InFaceDetector
86 Возвращает SetTrackers(static_cast<TSharedPtr<UE::NNE::IModelInstanceRunSync>>(FaceTracker), static_cast<TSharedPtr<UE::NNE::IModelInstanceRunSync>>(FaceDetector))
88 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-483161"></a>

## UE::MetaHuman::Pipeline::FHyprsenseSparseNode::SetTrackers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseSparseNode.cpp, строка 91 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseSparseNode::SetTrackers(const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InFaceTracker,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InFaceDetector)
```

AST · строки 91–109

```
94 Объявляет — using namespace UE::NNE;
96 Записывает в FaceTrackerModel значение InFaceTracker
97 Записывает в FaceDetectorModel значение InFaceDetector
99 Объявляет — const TMap<TSharedPtr<IModelInstanceRunSync>, ETrackerType> TrackerTypeMap = { {FaceTrackerModel, ETrackerType::FaceTracker}, {FaceDetectorModel, ETrackerType::FaceDetector} };
102 Объявляет — const TMap<ETrackerType, UE::NNE::FTensorShape> InputValidationMap = { { ETrackerType::FaceDetector, FTensorShape::Make({1,3, (unsigned int)DetectorInputSizeY, (unsigned int)DetectorInputSizeX})}, {ETrackerType::FaceTracker, FTensorShape::Make({1,3, (unsigned int)TrackerInputSizeY, (unsigned int)TrackerInputSizeX})}};
105 Объявляет — const TMap<ETrackerType, TArray<UE::NNE::FTensorShape>> OutputValidationMap = { { ETrackerType::FaceDetector, { FTensorShape::Make({1, 4212, 2}), FTensorShape::Make({1, 4212, 4})} }, {ETrackerType::FaceTracker, { FTensorShape::Make({1, 131, 2}), FTensorShape::Make({1, 1})} } };
108 Возвращает CheckTrackers(InputValidationMap, OutputValidationMap, TrackerTypeMap)
```

<a id="sym-483162"></a>

## UE::MetaHuman::Pipeline::FHyprsenseSparseManagedNode::FHyprsenseSparseManagedNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseSparseNode.cpp, строка 111 · function

```
UE::MetaHuman::Pipeline::FHyprsenseSparseManagedNode::FHyprsenseSparseManagedNode(const FString & InName,const FString & InNNEBackend)
```

AST с фрагментами · строки 111–167

```
111 Инициализирует — : FHyprsenseSparseNode(InName)
113 Объявляет — using namespace UE::NNE;
115 Объявляет — UNNEModelData* FaceTrackerModelData = LoadObject<UNNEModelData>(GetTransientPackage(), *FString("/" UE_PLUGIN_NAME "/GenericTracker/FaceTracker.FaceTracker"));
116 Объявляет — UNNEModelData* FaceDetectorModelData = LoadObject<UNNEModelData>(GetTransientPackage(), *FString("/MetaHumanCoreTech/GenericTracker/FaceDetector.FaceDetector"));
118 Записывает в NNEBackend значение InNNEBackend
119 Объявляет — const FString Backend = GetNNEBackend();
121 Если (Backend == "NNERuntimeORTDml")
123   Объявляет — TWeakInterfacePtr<INNERuntimeGPU> Runtime = GetRuntime<INNERuntimeGPU>(Backend);
124   Если (!Runtime.IsValid())
126     Завершает вызов без значения
129   Объявляет — TSharedPtr<IModelGPU> FaceTrackerModelGPU = Runtime->CreateModelGPU(FaceTrackerModelData);
130   Если (!FaceTrackerModelGPU)
132     Завершает вызов без значения
135   Объявляет — TSharedPtr<IModelGPU> FaceDetectorModelGPU = Runtime->CreateModelGPU(FaceDetectorModelData);
136   Если (!FaceDetectorModelGPU)
138     Завершает вызов без значения
141   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS verify(SetTrackers(FaceTrackerModelGPU->CreateModelInstanceGPU(), FaceDetectorModelGPU->CreateModelInstanceGPU()));
143   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
145 Иначе
147   Объявляет — TWeakInterfacePtr<INNERuntimeCPU> Runtime = GetRuntime<INNERuntimeCPU>(Backend);
148   Если (!Runtime.IsValid())
150     Завершает вызов без значения
153   Объявляет — TSharedPtr<IModelCPU> FaceTrackerModelCPU = Runtime->CreateModelCPU(FaceTrackerModelData);
154   Если (!FaceTrackerModelCPU)
156     Завершает вызов без значения
159   Объявляет — TSharedPtr<IModelCPU> FaceDetectorModelCPU = Runtime->CreateModelCPU(FaceDetectorModelData);
160   Если (!FaceDetectorModelCPU)
162     Завершает вызов без значения
165   Вызывает verify(SetTrackers(FaceTrackerModelCPU->CreateModelInstanceCPU(), FaceDetectorModelCPU->CreateModelInstanceCPU()))
```

<a id="sym-483163"></a>

## UE::MetaHuman::Pipeline::FHyprsenseTestNode::FHyprsenseTestNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseTestNode.cpp, строка 13 · function

```
UE::MetaHuman::Pipeline::FHyprsenseTestNode::FHyprsenseTestNode(const FString & InName)
```

AST · строки 13–19

```
13 Инициализирует — : FNode("Hyprsense", InName)
15 Вызывает Pins.Add(FPin("UE Image In", EPinDirection::Input, EPinType::UE_Image))
16 Вызывает Pins.Add(FPin("Contours In", EPinDirection::Input, EPinType::Contours))
17 Вызывает Pins.Add(FPin("Avg Diff Out", EPinDirection::Output, EPinType::Float))
```

<a id="sym-483164"></a>

## UE::MetaHuman::Pipeline::FHyprsenseTestNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseTestNode.cpp, строка 21 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseTestNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 21–67

```
23 Объявляет — FString JsonRaw;
24 Объявляет — bool bIsOK = false;
25 Если (FFileHelper::LoadFileToString(JsonRaw, *InJsonFilePath))
27   Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(JsonRaw);
28   Объявляет — TSharedPtr<FJsonObject> JsonParsed;
30   Если (FJsonSerializer::Deserialize(JsonReader, JsonParsed))
32     Объявляет — const TSharedPtr<FJsonObject>* Frames = nullptr;
33     Если (JsonParsed->TryGetObjectField(TEXT("Frames"), Frames))
35       Записывает в bIsOK значение true
37       Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& JFrame : Frames->Get()->Values)
39         Объявляет — FFrameTrackingContourData FrameContours;
40         Объявляет — auto FrameJObject = JFrame.Value.Get()->AsObject();
43         Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& JFrameContent : FrameJObject->Values)
45           Объявляет — const FJsonObject::FStringType& CurveName = JFrameContent.Key;
46           Объявляет — auto Points = JFrameContent.Value->AsArray();
47           Объявляет — FTrackingContour Curve;
49           Цикл — for (int32 PointID = 0; PointID < Points.Num() / 2; ++PointID)
51             Объявляет — double XVal = Points[2 * PointID]->AsNumber();
52             Объявляет — double YVal = Points[2 * PointID + 1]->AsNumber();
53             Объявляет — const FVector2D CurrentPoint = FVector2D(XVal, YVal);
54             Вызывает Curve.DensePoints.Add(CurrentPoint)
57           Вызывает FrameContours.TrackingContours.Add(FString(CurveName), Curve)
60         Вызывает ContourByFrame.Add(FrameContours)
66 Возвращает bIsOK
```

<a id="sym-483165"></a>

## UE::MetaHuman::Pipeline::FHyprsenseTestNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseTestNode.cpp, строка 69 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseTestNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 69–122

```
71 Объявляет — const FUEImageDataType& Image = InPipelineData->GetData<FUEImageDataType>(Pins[0]);
72 Объявляет — const FFrameTrackingContourData& Contours = InPipelineData->GetData<FFrameTrackingContourData>(Pins[1]);
74 Объявляет — FUEImageDataType Output = Image;
75 Объявляет — auto InputContours = ContourByFrame[FrameCount];
77 Объявляет — TMap<FString, float> ContourDiffAverage;
78 Объявляет — float TotalAverage = 0.0f;
79 Объявляет — int32 TotalContourCount = 0;
81 Перебор — for (const auto& Contour : Contours.TrackingContours)
83   Объявляет — float Average = 0.0f;
84   Объявляет — auto Value = Contour.Value;
88   Если (bAllowExtraCurvesInTrackingData && !InputContours.TrackingContours.Contains(Contour.Key))
90     Переходит к следующей итерации — continue;
93   Объявляет — auto InContour = InputContours.TrackingContours[Contour.Key];
95   Если (Value.DensePoints.Num() == InContour.DensePoints.Num())
97     Объявляет — int32 NumArray = Value.DensePoints.Num();
98     Цикл — for (int32 I = 0; I < NumArray; I++)
100       Объявляет — FVector2D Point1 = Value.DensePoints[I];
101       Объявляет — FVector2D Point2 = InContour.DensePoints[I];
102       Объявляет — float Distance = UKismetMathLibrary::Distance2D(Point1, Point2);
103       Обновляет Average операцией += с Distance
105     Обновляет TotalContourCount операцией += с NumArray
106     Обновляет TotalAverage операцией += с Average
107     Обновляет Average операцией /= с NumArray
108     Записывает в MaxAverageDifference значение (MaxAverageDifference < Average) ? Average : MaxAverageDifference
109     Вызывает ContourDiffAverage.Add(Contour.Key, Average)
113 Обновляет TotalAverage операцией /= с TotalContourCount
114 Обновляет TotalAverageInAllFrames операцией += с TotalAverage
115 Вызывает TotalLandmarkDiffAverageByFrame.Add(TotalAverage)
116 Вызывает ContourDiffAverageByFrame.Add(ContourDiffAverage)
118 Вызывает InPipelineData->SetData<float>(Pins[2], MoveTemp(TotalAverage))
120 Операция — FrameCount++
121 Возвращает true
```

<a id="sym-483166"></a>

## UE::MetaHuman::Pipeline::FHyprsenseTestNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/HyprsenseTestNode.cpp, строка 124 · function

```
bool UE::MetaHuman::Pipeline::FHyprsenseTestNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 124–158

```
126 Объявляет — FString JsonString;
127 Объявляет — TSharedRef<TJsonWriter<TCHAR>> JsonObject = TJsonWriterFactory<>::Create(&JsonString);
128 Вызывает JsonObject->WriteObjectStart()
130 Объявляет — int32 FrameNum = ContourDiffAverageByFrame.Num();
131 Обновляет TotalAverageInAllFrames операцией /= с FrameNum
133 Цикл — for (int32 I = 0; I < FrameNum; I++)
135   Вызывает JsonObject->WriteObjectStart("Frame " + FString::FromInt(I))
137   Объявляет — auto ContourDiffAverages = ContourDiffAverageByFrame[I];
138   Объявляет — auto LandmarkDiffAverage = TotalLandmarkDiffAverageByFrame[I];
139   Вызывает JsonObject->WriteObjectStart("Contours")
140   Перебор — for (auto ContourDiff : ContourDiffAverages)
142     Вызывает JsonObject->WriteValue(ContourDiff.Key, ContourDiff.Value)
144   Вызывает JsonObject->WriteObjectEnd()
145   Вызывает JsonObject->WriteValue("Average", LandmarkDiffAverage)
147   Вызывает JsonObject->WriteObjectEnd()
149 Вызывает JsonObject->WriteValue("Max Average Difference", MaxAverageDifference)
151 Вызывает JsonObject->WriteValue("Total Average", TotalAverageInAllFrames)
153 Вызывает JsonObject->WriteObjectEnd()
154 Вызывает JsonObject->Close()
156 Вызывает FFileHelper::SaveStringToFile(*JsonString, *OutJsonFilePath)
157 Возвращает true
```

<a id="sym-483167"></a>

## UE::MetaHuman::Pipeline::Private::AudioProcessingModeFromOutputControls

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/SpeechToAnimNode.cpp, строка 11 · prototype

```
EAudioProcessingMode UE::MetaHuman::Pipeline::Private::AudioProcessingModeFromOutputControls(const EAudioDrivenAnimationOutputControls & InOutputControls)
```

[Разбор связанной реализации](symbols-0484.md#sym-483184)

<a id="sym-483168"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::LoadModels

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/SpeechToAnimNode.cpp, строка 17 · function

```
bool UE::MetaHuman::Pipeline::FSpeechToAnimNode::LoadModels()
```

AST · строки 17–21

```
19 Записывает в Speech2Face значение FSpeech2Face::Create()
20 Возвращает Speech2Face.Get() != nullptr
```

<a id="sym-483169"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::LoadModels

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/SpeechToAnimNode.cpp, строка 23 · function

```
bool UE::MetaHuman::Pipeline::FSpeechToAnimNode::LoadModels(const FAudioDrivenAnimationModels & InModels)
```

AST · строки 23–27

```
25 Записывает в Speech2Face значение FSpeech2Face::Create(InModels)
26 Возвращает Speech2Face.Get() != nullptr
```

<a id="sym-483170"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::SetMood

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/SpeechToAnimNode.cpp, строка 29 · function

```
void UE::MetaHuman::Pipeline::FSpeechToAnimNode::SetMood(const EAudioDrivenAnimationMood & InMood)
```

AST · строки 29–37

```
32 Вызывает check(Speech2Face)
33 Если (Speech2Face)
35   Вызывает Speech2Face->SetMood(InMood)
```

<a id="sym-483171"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::SetMoodIntensity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/SpeechToAnimNode.cpp, строка 39 · function

```
void UE::MetaHuman::Pipeline::FSpeechToAnimNode::SetMoodIntensity(const float InMoodIntensity)
```

AST · строки 39–47

```
42 Вызывает check(Speech2Face)
43 Если (Speech2Face)
45   Вызывает Speech2Face->SetMoodIntensity(InMoodIntensity)
```

<a id="sym-483172"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::SetOutputControls

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/SpeechToAnimNode.cpp, строка 49 · function

```
void UE::MetaHuman::Pipeline::FSpeechToAnimNode::SetOutputControls(const EAudioDrivenAnimationOutputControls & InOutputControls)
```

Выполняет присваивание OutputControls из InOutputControls. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в OutputControls значение InOutputControls
```

<a id="sym-483173"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::FSpeechToAnimNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/SpeechToAnimNode.cpp, строка 54 · function

```
UE::MetaHuman::Pipeline::FSpeechToAnimNode::FSpeechToAnimNode(const FString & InName)
```

AST · строки 54–56

```
54 Инициализирует — : FSpeechToAnimNode("SpeechToAnim", InName)
55 Пустое тело функции.
```

<a id="sym-483174"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::FSpeechToAnimNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/SpeechToAnimNode.cpp, строка 58 · function

```
UE::MetaHuman::Pipeline::FSpeechToAnimNode::FSpeechToAnimNode(const FString & InTypeName,const FString & InName)
```

AST · строки 58–61

```
58 Инициализирует — : FNode(InTypeName, InName)
60 Вызывает Pins.Add(FPin("Animation Out", EPinDirection::Output, EPinType::Animation))
```

<a id="sym-483175"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::~FSpeechToAnimNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/SpeechToAnimNode.cpp, строка 63 · prototype

```
UE::MetaHuman::Pipeline::FSpeechToAnimNode::~FSpeechToAnimNode()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-483176"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::CancelModelSolve

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/SpeechToAnimNode.cpp, строка 65 · function

```
void UE::MetaHuman::Pipeline::FSpeechToAnimNode::CancelModelSolve()
```

Выполняет присваивание bCancelStart из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в bCancelStart значение true
```

<a id="sym-483177"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/SpeechToAnimNode.cpp, строка 70 · function

```
bool UE::MetaHuman::Pipeline::FSpeechToAnimNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 70–162

```
72 Вызывает Animation.Reset()
73 Вызывает HeadAnimation.Reset()
74 Записывает в bCancelStart значение false
76 Вызывает PrepareFromOutputControls()
78 Если (!Speech2Face.Get())
80   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToInitialize)
81   Вызывает InPipelineData->SetErrorNodeMessage("Speech to anim models are not loaded")
82   Возвращает false
85 Если (Audio.IsValid())
88   Если (!bDownmixChannels && AudioChannelIndex >= static_cast<uint32>(Audio->NumChannels))
90     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::InvalidChannelIndex)
91     Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Channel index %d invalid for selected audio (%d channels)"), AudioChannelIndex, Audio->NumChannels))
92     Возвращает false
95   Объявляет — FSpeech2Face::FAudioParams AudioParams(Audio, OffsetSec, bDownmixChannels, AudioChannelIndex);
98   Если (!Speech2Face->GenerateFaceAnimation(AudioParams, FrameRate, bGenerateBlinks, [this] { return bCancelStart; }, Animation, HeadAnimation))
100     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToSolveSpeechToAnimation)
101     Вызывает InPipelineData->SetErrorNodeMessage("Failed to solve speech to animation")
102     Возвращает false
105   Объявляет — const int32 AudioLength = Audio->GetDuration() * FrameRate;
107   Цикл с условием — while (Animation.Num() < AudioLength)
109     Вызывает Animation.Add(TMap<FString, float>())
112   Цикл с условием — while (HeadAnimation.Num() < AudioLength)
114     Вызывает HeadAnimation.Add(TMap<FString, float>())
117   Цикл — for (int32 Frame = 0; Frame < Animation.Num(); ++Frame)
119     Объявляет — TMap<FString, float>& AnimationFrame = Animation[Frame];
120     Если (AnimationFrame.IsEmpty())
122       Переходит к следующей итерации — continue;
125     Объявляет — FString ErrorMsg;
126     Если (!PreConversionModifyUiControls(AnimationFrame, ErrorMsg))
128       Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToModifyUiControls)
129       Вызывает InPipelineData->SetErrorNodeMessage(ErrorMsg)
130       Возвращает false
134     Записывает в AnimationFrame значение GuiToRawControlsUtils::ConvertGuiToRawControls(AnimationFrame)
136     Если (!PostConversionModifyRawControls(AnimationFrame, ErrorMsg))
138       Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToModifyRawControls)
139       Вызывает InPipelineData->SetErrorNodeMessage(ErrorMsg)
140       Возвращает false
146   Перебор — for (FSpeech2Face::FAnimationFrame& HeadAnimationFrame : HeadAnimation)
148     Если (!HeadAnimationFrame.IsEmpty())
150       Вызывает ReplaceHeadGuiControlsWithRaw(HeadAnimationFrame)
154   Возвращает true
156 Иначе
158   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::InvalidAudio)
159   Вызывает InPipelineData->SetErrorNodeMessage("Invalid audio")
160   Возвращает false
```

<a id="sym-483178"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::Start::__anon7ddfe5fd0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/SpeechToAnimNode.cpp, строка 98 · function

```
UE::MetaHuman::Pipeline::FSpeechToAnimNode::Start::__anon7ddfe5fd0102
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [this]
98 Возвращает bCancelStart
```

<a id="sym-483179"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/SpeechToAnimNode.cpp, строка 164 · function

```
bool UE::MetaHuman::Pipeline::FSpeechToAnimNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 164–206

```
166 Объявляет — const int32 InternalFrameIndex = InPipelineData->GetFrameNumber() - ProcessingStartFrameOffset;
168 Объявляет — FFrameAnimationData AnimationData;
169 Записывает в AnimationData.AudioProcessingMode значение ProcessingMode
171 Если (Animation.IsValidIndex(InternalFrameIndex))
173   Записывает в AnimationData.AnimationData значение MoveTemp(Animation[InternalFrameIndex])
175 Иначе
177   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::InvalidFrame)
178   Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Invalid animation frame number for face animation: %d"), InternalFrameIndex))
179   Возвращает false
183 Если (ProcessingMode == EAudioProcessingMode::FullFace)
185   Если (HeadAnimation.IsValidIndex(InternalFrameIndex))
187     Объявляет — const FSpeech2Face::FAnimationFrame HeadAnimationFrame = MoveTemp(HeadAnimation[InternalFrameIndex]);
188     Объявляет — const bool bIsPaddingFrame = HeadAnimationFrame.IsEmpty();
190     Если (!bIsPaddingFrame)
192       Записывает в AnimationData.Pose значение GetHeadPoseTransformFromRawControls(HeadAnimationFrame)
195   Иначе
197     Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::InvalidFrame)
198     Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Invalid frame number for head animation: %d"), InternalFrameIndex))
199     Возвращает false
203 Вызывает InPipelineData->SetData<FFrameAnimationData>(Pins[0], MoveTemp(AnimationData))
205 Возвращает true
```

<a id="sym-483180"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/SpeechToAnimNode.cpp, строка 208 · function

```
bool UE::MetaHuman::Pipeline::FSpeechToAnimNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 208–214

```
210 Вызывает Animation.Reset()
211 Вызывает HeadAnimation.Reset()
213 Возвращает true
```

<a id="sym-483181"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::PreConversionModifyUiControls

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/SpeechToAnimNode.cpp, строка 216 · function

```
bool UE::MetaHuman::Pipeline::FSpeechToAnimNode::PreConversionModifyUiControls(TMap<FString,float> & InOutAnimationFrame,FString & OutErrorMsg)
```

AST · строки 216–235

```
219 Если (bClampTongueInOut)
221   Объявляет — const FString TongueInOutCtrl = FString("CTRL_C_tongue_inOut.ty");
222   Если (InOutAnimationFrame.Contains(TongueInOutCtrl))
224     Если (InOutAnimationFrame[TongueInOutCtrl] < 0)
226       Записывает в InOutAnimationFrame[TongueInOutCtrl] значение 0
229   Иначе
231     Возвращает false
234 Возвращает true
```

<a id="sym-483182"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::PostConversionModifyRawControls

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/SpeechToAnimNode.cpp, строка 237 · function

```
bool UE::MetaHuman::Pipeline::FSpeechToAnimNode::PostConversionModifyRawControls(TMap<FString,float> & InOutAnimationFrame,FString & OutErrorMsg)
```

AST · строки 237–264

```
239 Если (ActiveRawControls.IsEmpty())
241   Возвращает true
246 Объявляет — TMap<FString, float> AnimationFrame = InOutAnimationFrame;
247 Вызывает InOutAnimationFrame.Empty()
249 Перебор — for (const FString& UnmaskedControl : ActiveRawControls)
251   Объявляет — const float* UnmaskedControlValue = AnimationFrame.Find(UnmaskedControl);
252   Если (!UnmaskedControlValue)
254     Записывает в OutErrorMsg значение FString::Printf( TEXT("Could not find the '%s' control in the animation data. Please upgrade your MetaHuman Identity to the latest MetaHuman rig version."), *UnmaskedControl )
258     Возвращает false
260   Вызывает InOutAnimationFrame.Add(UnmaskedControl, *UnmaskedControlValue)
263 Возвращает true
```

<a id="sym-483183"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::PrepareFromOutputControls

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/SpeechToAnimNode.cpp, строка 266 · function

```
void UE::MetaHuman::Pipeline::FSpeechToAnimNode::PrepareFromOutputControls()
```

AST · строки 266–280

```
268 Объявляет — using namespace UE::MetaHuman::Pipeline::Private;
270 Записывает в ProcessingMode значение AudioProcessingModeFromOutputControls(OutputControls)
274 Вызывает ActiveRawControls.Empty()
276 Если (OutputControls == EAudioDrivenAnimationOutputControls::MouthOnly)
278   Записывает в ActiveRawControls значение GetMouthOnlyRawControls()
```

<a id="sym-483184"></a>

## UE::MetaHuman::Pipeline::Private::AudioProcessingModeFromOutputControls

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/SpeechToAnimNode.cpp, строка 285 · function

```
EAudioProcessingMode UE::MetaHuman::Pipeline::Private::AudioProcessingModeFromOutputControls(const EAudioDrivenAnimationOutputControls & InOutputControls)
```

AST · строки 285–302

```
287 Объявляет — EAudioProcessingMode ProcessingMode;
291 Выбор ветви — switch (InOutputControls)
293   Ветка EAudioDrivenAnimationOutputControls::MouthOnly
294     Записывает в ProcessingMode значение EAudioProcessingMode::MouthOnly
295     Выходит из ближайшего цикла или switch — break;
296   Ветка default
297     Записывает в ProcessingMode значение EAudioProcessingMode::FullFace
298     Выходит из ближайшего цикла или switch — break;
301 Возвращает ProcessingMode
```

<a id="sym-483185"></a>

## UE::MetaHuman::Pipeline::FIntSrcNode::FIntSrcNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 10 · function

```
UE::MetaHuman::Pipeline::FIntSrcNode::FIntSrcNode(const FString & InName)
```

AST · строки 10–13

```
10 Инициализирует — : FNode("IntSrc", InName)
12 Вызывает Pins.Add(FPin("Int Out", EPinDirection::Output, EPinType::Int))
```

<a id="sym-483186"></a>

## UE::MetaHuman::Pipeline::FIntSrcNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 15 · function

```
bool UE::MetaHuman::Pipeline::FIntSrcNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 15–22

```
17 Объявляет — int32 FrameNumber = InPipelineData->GetFrameNumber();
19 Вызывает InPipelineData->SetData<int32>(Pins[0], Value + FrameNumber)
21 Возвращает FrameNumber < NumberOfFrames
```

<a id="sym-483187"></a>

## UE::MetaHuman::Pipeline::FIntIncNode::FIntIncNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 24 · function

```
UE::MetaHuman::Pipeline::FIntIncNode::FIntIncNode(const FString & InName)
```

AST · строки 24–28

```
24 Инициализирует — : FNode("IntInc", InName)
26 Вызывает Pins.Add(FPin("Int In", EPinDirection::Input, EPinType::Int))
27 Вызывает Pins.Add(FPin("Int Out", EPinDirection::Output, EPinType::Int))
```

<a id="sym-483188"></a>

## UE::MetaHuman::Pipeline::FIntIncNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 30 · function

```
bool UE::MetaHuman::Pipeline::FIntIncNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 30–37

```
32 Объявляет — int32 Input = InPipelineData->GetData<int32>(Pins[0]);
34 Вызывает InPipelineData->SetData<int32>(Pins[1], Input + 1)
36 Возвращает true
```

<a id="sym-483189"></a>

## UE::MetaHuman::Pipeline::FIntDecNode::FIntDecNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 39 · function

```
UE::MetaHuman::Pipeline::FIntDecNode::FIntDecNode(const FString & InName)
```

AST · строки 39–43

```
39 Инициализирует — : FNode("IntDec", InName)
41 Вызывает Pins.Add(FPin("Int In", EPinDirection::Input, EPinType::Int))
42 Вызывает Pins.Add(FPin("Int Out", EPinDirection::Output, EPinType::Int))
```

<a id="sym-483190"></a>

## UE::MetaHuman::Pipeline::FIntDecNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 45 · function

```
bool UE::MetaHuman::Pipeline::FIntDecNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 45–52

```
47 Объявляет — int32 Input = InPipelineData->GetData<int32>(Pins[0]);
49 Вызывает InPipelineData->SetData<int32>(Pins[1], Input - 1)
51 Возвращает true
```

<a id="sym-483191"></a>

## UE::MetaHuman::Pipeline::FIntSumNode::FIntSumNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 54 · function

```
UE::MetaHuman::Pipeline::FIntSumNode::FIntSumNode(const FString & InName)
```

AST · строки 54–60

```
54 Инициализирует — : FNode("IntSum", InName)
56 Вызывает Pins.Add(FPin("Int1 In", EPinDirection::Input, EPinType::Int, 0))
57 Вызывает Pins.Add(FPin("Int2 In", EPinDirection::Input, EPinType::Int, 1))
58 Вызывает Pins.Add(FPin("Int1 Out", EPinDirection::Output, EPinType::Int, 0))
59 Вызывает Pins.Add(FPin("Int2 Out", EPinDirection::Output, EPinType::Int, 1))
```

<a id="sym-483192"></a>

## UE::MetaHuman::Pipeline::FIntSumNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 62 · function

```
bool UE::MetaHuman::Pipeline::FIntSumNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 62–71

```
64 Объявляет — int32 Input1 = InPipelineData->GetData<int32>(Pins[0]);
65 Объявляет — int32 Input2 = InPipelineData->GetData<int32>(Pins[1]);
67 Вызывает InPipelineData->SetData<int32>(Pins[2], Input1 + Input2)
68 Вызывает InPipelineData->SetData<int32>(Pins[3], Input1 - Input2)
70 Возвращает true
```

<a id="sym-483193"></a>

## UE::MetaHuman::Pipeline::FIntLogNode::FIntLogNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 73 · function

```
UE::MetaHuman::Pipeline::FIntLogNode::FIntLogNode(const FString & InName)
```

AST · строки 73–76

```
73 Инициализирует — : FNode("IntLog", InName)
75 Вызывает Pins.Add(FPin("Int In", EPinDirection::Input, EPinType::Int))
```

<a id="sym-483194"></a>

## UE::MetaHuman::Pipeline::FIntLogNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 78 · function

```
bool UE::MetaHuman::Pipeline::FIntLogNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 78–85

```
80 Объявляет — int32 Input = InPipelineData->GetData<int32>(Pins[0]);
82 Вызывает UE_LOGF(LogMetaHumanPipeline, Display, "   Results [%ls] [%i] Value [%i]", *Name, InPipelineData->GetFrameNumber(), Input)
84 Возвращает true
```

<a id="sym-483195"></a>

## UE::MetaHuman::Pipeline::FFltSrcNode::FFltSrcNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 89 · function

```
UE::MetaHuman::Pipeline::FFltSrcNode::FFltSrcNode(const FString & InName)
```

AST · строки 89–92

```
89 Инициализирует — : FNode("FltSrc", InName)
91 Вызывает Pins.Add(FPin("Flt Out", EPinDirection::Output, EPinType::Float))
```

<a id="sym-483196"></a>

## UE::MetaHuman::Pipeline::FFltSrcNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 94 · function

```
bool UE::MetaHuman::Pipeline::FFltSrcNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 94–101

```
96 Объявляет — int32 FrameNumber = InPipelineData->GetFrameNumber();
98 Вызывает InPipelineData->SetData<float>(Pins[0], Value + FrameNumber)
100 Возвращает FrameNumber < NumberOfFrames
```

<a id="sym-483197"></a>

## UE::MetaHuman::Pipeline::FFltIncNode::FFltIncNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 103 · function

```
UE::MetaHuman::Pipeline::FFltIncNode::FFltIncNode(const FString & InName)
```

AST · строки 103–107

```
103 Инициализирует — : FNode("FltInc", InName)
105 Вызывает Pins.Add(FPin("Flt In", EPinDirection::Input, EPinType::Float))
106 Вызывает Pins.Add(FPin("Flt Out", EPinDirection::Output, EPinType::Float))
```

<a id="sym-483198"></a>

## UE::MetaHuman::Pipeline::FFltIncNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 109 · function

```
bool UE::MetaHuman::Pipeline::FFltIncNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 109–116

```
111 Объявляет — float Input = InPipelineData->GetData<float>(Pins[0]);
113 Вызывает InPipelineData->SetData<float>(Pins[1], Input + 0.1f)
115 Возвращает true
```

<a id="sym-483199"></a>

## UE::MetaHuman::Pipeline::FFltDecNode::FFltDecNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 118 · function

```
UE::MetaHuman::Pipeline::FFltDecNode::FFltDecNode(const FString & InName)
```

AST · строки 118–122

```
118 Инициализирует — : FNode("FltDec", InName)
120 Вызывает Pins.Add(FPin("Flt In", EPinDirection::Input, EPinType::Float))
121 Вызывает Pins.Add(FPin("Flt Out", EPinDirection::Output, EPinType::Float))
```

<a id="sym-483200"></a>

## UE::MetaHuman::Pipeline::FFltDecNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 124 · function

```
bool UE::MetaHuman::Pipeline::FFltDecNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 124–131

```
126 Объявляет — float Input = InPipelineData->GetData<float>(Pins[0]);
128 Вызывает InPipelineData->SetData<float>(Pins[1], Input - 0.1f)
130 Возвращает true
```

<a id="sym-483201"></a>

## UE::MetaHuman::Pipeline::FFltSumNode::FFltSumNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 133 · function

```
UE::MetaHuman::Pipeline::FFltSumNode::FFltSumNode(const FString & InName)
```

AST · строки 133–139

```
133 Инициализирует — : FNode("FltSum", InName)
135 Вызывает Pins.Add(FPin("Flt1 In", EPinDirection::Input, EPinType::Float, 0))
136 Вызывает Pins.Add(FPin("Flt2 In", EPinDirection::Input, EPinType::Float, 1))
137 Вызывает Pins.Add(FPin("Flt1 Out", EPinDirection::Output, EPinType::Float, 0))
138 Вызывает Pins.Add(FPin("Flt2 Out", EPinDirection::Output, EPinType::Float, 1))
```

<a id="sym-483202"></a>

## UE::MetaHuman::Pipeline::FFltSumNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 141 · function

```
bool UE::MetaHuman::Pipeline::FFltSumNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 141–150

```
143 Объявляет — float Input1 = InPipelineData->GetData<float>(Pins[0]);
144 Объявляет — float Input2 = InPipelineData->GetData<float>(Pins[1]);
146 Вызывает InPipelineData->SetData<float>(Pins[2], Input1 + Input2)
147 Вызывает InPipelineData->SetData<float>(Pins[3], Input1 - Input2)
149 Возвращает true
```

<a id="sym-483203"></a>

## UE::MetaHuman::Pipeline::FFltLogNode::FFltLogNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 152 · function

```
UE::MetaHuman::Pipeline::FFltLogNode::FFltLogNode(const FString & InName)
```

AST · строки 152–155

```
152 Инициализирует — : FNode("FltLog", InName)
154 Вызывает Pins.Add(FPin("Flt In", EPinDirection::Input, EPinType::Float))
```

<a id="sym-483204"></a>

## UE::MetaHuman::Pipeline::FFltLogNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 157 · function

```
bool UE::MetaHuman::Pipeline::FFltLogNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 157–164

```
159 Объявляет — float Input = InPipelineData->GetData<float>(Pins[0]);
161 Вызывает UE_LOGF(LogMetaHumanPipeline, Display, "   Results [%ls] [%i] Value [%f]", *Name, InPipelineData->GetFrameNumber(), Input)
163 Возвращает true
```

<a id="sym-483205"></a>

## UE::MetaHuman::Pipeline::FMixSrcNode::FMixSrcNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 168 · function

```
UE::MetaHuman::Pipeline::FMixSrcNode::FMixSrcNode(const FString & InName)
```

AST · строки 168–172

```
168 Инициализирует — : FNode("MixSrc", InName)
170 Вызывает Pins.Add(FPin("Int Out", EPinDirection::Output, EPinType::Int))
171 Вызывает Pins.Add(FPin("Flt Out", EPinDirection::Output, EPinType::Float))
```

<a id="sym-483206"></a>

## UE::MetaHuman::Pipeline::FMixSrcNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 174 · function

```
bool UE::MetaHuman::Pipeline::FMixSrcNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 174–182

```
176 Объявляет — int32 FrameNumber = InPipelineData->GetFrameNumber();
178 Вызывает InPipelineData->SetData<int32>(Pins[0], IntValue + FrameNumber)
179 Вызывает InPipelineData->SetData<float>(Pins[1], FltValue + FrameNumber)
181 Возвращает FrameNumber < NumberOfFrames
```

<a id="sym-483207"></a>

## UE::MetaHuman::Pipeline::FMixIncNode::FMixIncNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 184 · function

```
UE::MetaHuman::Pipeline::FMixIncNode::FMixIncNode(const FString & InName)
```

AST · строки 184–190

```
184 Инициализирует — : FNode("MixInc", InName)
186 Вызывает Pins.Add(FPin("Int In", EPinDirection::Input, EPinType::Int))
187 Вызывает Pins.Add(FPin("Flt In", EPinDirection::Input, EPinType::Float))
188 Вызывает Pins.Add(FPin("Int Out", EPinDirection::Output, EPinType::Int))
189 Вызывает Pins.Add(FPin("Flt Out", EPinDirection::Output, EPinType::Float))
```

<a id="sym-483208"></a>

## UE::MetaHuman::Pipeline::FMixIncNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 192 · function

```
bool UE::MetaHuman::Pipeline::FMixIncNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 192–201

```
194 Объявляет — int32 Input1 = InPipelineData->GetData<int32>(Pins[0]);
195 Объявляет — float Input2 = InPipelineData->GetData<float>(Pins[1]);
197 Вызывает InPipelineData->SetData<int32>(Pins[2], Input1 + 1)
198 Вызывает InPipelineData->SetData<float>(Pins[3], Input2 + 0.1f)
200 Возвращает true
```

<a id="sym-483209"></a>

## UE::MetaHuman::Pipeline::FMixDecNode::FMixDecNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 203 · function

```
UE::MetaHuman::Pipeline::FMixDecNode::FMixDecNode(const FString & InName)
```

AST · строки 203–209

```
203 Инициализирует — : FNode("MixDec", InName)
205 Вызывает Pins.Add(FPin("Int In", EPinDirection::Input, EPinType::Int))
206 Вызывает Pins.Add(FPin("Flt In", EPinDirection::Input, EPinType::Float))
207 Вызывает Pins.Add(FPin("Int Out", EPinDirection::Output, EPinType::Int))
208 Вызывает Pins.Add(FPin("Flt Out", EPinDirection::Output, EPinType::Float))
```

<a id="sym-483210"></a>

## UE::MetaHuman::Pipeline::FMixDecNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 211 · function

```
bool UE::MetaHuman::Pipeline::FMixDecNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 211–220

```
213 Объявляет — int32 Input1 = InPipelineData->GetData<int32>(Pins[0]);
214 Объявляет — float Input2 = InPipelineData->GetData<float>(Pins[1]);
216 Вызывает InPipelineData->SetData<int32>(Pins[2], Input1 - 1)
217 Вызывает InPipelineData->SetData<float>(Pins[3], Input2 - 0.1f)
219 Возвращает true
```

<a id="sym-483211"></a>

## UE::MetaHuman::Pipeline::FMixSumNode::FMixSumNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 222 · function

```
UE::MetaHuman::Pipeline::FMixSumNode::FMixSumNode(const FString & InName)
```

AST · строки 222–232

```
222 Инициализирует — : FNode("MixSum", InName)
224 Вызывает Pins.Add(FPin("Int1 In", EPinDirection::Input, EPinType::Int, 0))
225 Вызывает Pins.Add(FPin("Flt1 In", EPinDirection::Input, EPinType::Float, 0))
226 Вызывает Pins.Add(FPin("Int2 In", EPinDirection::Input, EPinType::Int, 1))
227 Вызывает Pins.Add(FPin("Flt2 In", EPinDirection::Input, EPinType::Float, 1))
228 Вызывает Pins.Add(FPin("Int1 Out", EPinDirection::Output, EPinType::Int, 0))
229 Вызывает Pins.Add(FPin("Flt1 Out", EPinDirection::Output, EPinType::Float, 0))
230 Вызывает Pins.Add(FPin("Int2 Out", EPinDirection::Output, EPinType::Int, 1))
231 Вызывает Pins.Add(FPin("Flt2 Out", EPinDirection::Output, EPinType::Float, 1))
```

<a id="sym-483212"></a>

## UE::MetaHuman::Pipeline::FMixSumNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 234 · function

```
bool UE::MetaHuman::Pipeline::FMixSumNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 234–247

```
236 Объявляет — int32 Input1 = InPipelineData->GetData<int32>(Pins[0]);
237 Объявляет — float Input2 = InPipelineData->GetData<float>(Pins[1]);
238 Объявляет — int32 Input3 = InPipelineData->GetData<int32>(Pins[2]);
239 Объявляет — float Input4 = InPipelineData->GetData<float>(Pins[3]);
241 Вызывает InPipelineData->SetData<int32>(Pins[4], Input1 + Input3)
242 Вызывает InPipelineData->SetData<float>(Pins[5], Input2 + Input4)
243 Вызывает InPipelineData->SetData<int32>(Pins[6], Input1 - Input3)
244 Вызывает InPipelineData->SetData<float>(Pins[7], Input2 - Input4)
246 Возвращает true
```

<a id="sym-483213"></a>

## UE::MetaHuman::Pipeline::FMixLogNode::FMixLogNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 249 · function

```
UE::MetaHuman::Pipeline::FMixLogNode::FMixLogNode(const FString & InName)
```

AST · строки 249–253

```
249 Инициализирует — : FNode("MixLog", InName)
251 Вызывает Pins.Add(FPin("Int In", EPinDirection::Input, EPinType::Int))
252 Вызывает Pins.Add(FPin("Flt In", EPinDirection::Input, EPinType::Float))
```

<a id="sym-483214"></a>

## UE::MetaHuman::Pipeline::FMixLogNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 255 · function

```
bool UE::MetaHuman::Pipeline::FMixLogNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 255–263

```
257 Объявляет — int32 Input1 = InPipelineData->GetData<int32>(Pins[0]);
258 Объявляет — float Input2 = InPipelineData->GetData<float>(Pins[1]);
260 Вызывает UE_LOGF(LogMetaHumanPipeline, Display, "   Results [%ls] [%i] Value [%i] [%f]", *Name, InPipelineData->GetFrameNumber(), Input1, Input2)
262 Возвращает true
```

<a id="sym-483215"></a>

## UE::MetaHuman::Pipeline::FErrorNode::FErrorNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 265 · function

```
UE::MetaHuman::Pipeline::FErrorNode::FErrorNode(const FString & InName)
```

AST · строки 265–268

```
265 Инициализирует — : FIntIncNode(InName)
267 Записывает в TypeName значение "Error"
```

<a id="sym-483216"></a>

## UE::MetaHuman::Pipeline::FErrorNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 270 · function

```
bool UE::MetaHuman::Pipeline::FErrorNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 270–285

```
272 Вызывает FIntIncNode::Start(InPipelineData)
274 Если (ErrorOnStage == 0)
276   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode)
277   Вызывает InPipelineData->SetErrorNodeMessage("START ERROR")
279   Возвращает false
281 Иначе
283   Возвращает true
```

<a id="sym-483217"></a>

## UE::MetaHuman::Pipeline::FErrorNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 287 · function

```
bool UE::MetaHuman::Pipeline::FErrorNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 287–302

```
289 Вызывает FIntIncNode::Process(InPipelineData)
291 Если (ErrorOnStage == 1 && InPipelineData->GetFrameNumber() == ErrorOnFrame)
293   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode)
294   Вызывает InPipelineData->SetErrorNodeMessage("PROCESS ERROR")
296   Возвращает false
298 Иначе
300   Возвращает true
```

<a id="sym-483218"></a>

## UE::MetaHuman::Pipeline::FErrorNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 304 · function

```
bool UE::MetaHuman::Pipeline::FErrorNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 304–319

```
306 Вызывает FIntIncNode::End(InPipelineData)
308 Если (ErrorOnStage == 2)
310   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode)
311   Вызывает InPipelineData->SetErrorNodeMessage("END ERROR")
313   Возвращает false
315 Иначе
317   Возвращает true
```

<a id="sym-483219"></a>

## UE::MetaHuman::Pipeline::FIntsToFltNode::FIntsToFltNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 321 · function

```
UE::MetaHuman::Pipeline::FIntsToFltNode::FIntsToFltNode(const FString & InName)
```

AST · строки 321–326

```
321 Инициализирует — : FNode("IntsToFlt", InName)
323 Вызывает Pins.Add(FPin("Int1 In", EPinDirection::Input, EPinType::Int))
324 Вызывает Pins.Add(FPin("Int2 In", EPinDirection::Input, EPinType::Int))
325 Вызывает Pins.Add(FPin("Flt Out", EPinDirection::Output, EPinType::Float))
```

<a id="sym-483220"></a>

## UE::MetaHuman::Pipeline::FIntsToFltNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 328 · function

```
bool UE::MetaHuman::Pipeline::FIntsToFltNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 328–336

```
330 Объявляет — int32 Input1 = InPipelineData->GetData<int32>(Pins[0]);
331 Объявляет — int32 Input2 = InPipelineData->GetData<int32>(Pins[1]);
333 Вызывает InPipelineData->SetData<float>(Pins[2], Input1 + Input2)
335 Возвращает true
```

<a id="sym-483221"></a>

## UE::MetaHuman::Pipeline::FProcessCountNode::FProcessCountNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 338 · function

```
UE::MetaHuman::Pipeline::FProcessCountNode::FProcessCountNode(const FString & InName)
```

AST · строки 338–341

```
338 Инициализирует — : FIntIncNode(InName)
340 Записывает в TypeName значение "ProcessCount"
```

<a id="sym-483222"></a>

## UE::MetaHuman::Pipeline::FProcessCountNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 343 · function

```
bool UE::MetaHuman::Pipeline::FProcessCountNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 343–348

```
345 Операция — ProcessCount++
347 Возвращает FIntIncNode::Process(InPipelineData)
```

<a id="sym-483223"></a>

## UE::MetaHuman::Pipeline::FBufferNode::FBufferNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 350 · function

```
UE::MetaHuman::Pipeline::FBufferNode::FBufferNode(const FString & InName)
```

AST · строки 350–352

```
350 Инициализирует — : FNode("Buffer", InName)
351 Пустое тело функции.
```

<a id="sym-483224"></a>

## UE::MetaHuman::Pipeline::FBufferNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 354 · function

```
bool UE::MetaHuman::Pipeline::FBufferNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 354–366

```
356 Объявляет — TSharedPtr<FPipelineData> PipelineData = MakeShared<FPipelineData>();
357 Вызывает InPipelineData->MoveTo(PipelineData)
359 Вызывает BufferedData.Add(PipelineData)
361 Вызывает InPipelineData->SetDropFrame(true)
363 Записывает в LastAdd значение FPlatformTime::Seconds()
365 Возвращает true
```

<a id="sym-483225"></a>

## UE::MetaHuman::Pipeline::FBufferNode::Idle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 368 · function

```
bool UE::MetaHuman::Pipeline::FBufferNode::Idle(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 368–381

```
370 Если (!BufferedData.IsEmpty() && (BufferedData.Num() > Capacity || (FPlatformTime::Seconds() - LastAdd) > Delay))
372   Вызывает BufferedData[0]->MoveTo(InPipelineData)
373   Вызывает BufferedData.RemoveAt(0)
375 Иначе
377   Вызывает InPipelineData->SetDropFrame(true)
380 Возвращает true
```

<a id="sym-483226"></a>

## UE::MetaHuman::Pipeline::FSlowIntIncNode::FSlowIntIncNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 383 · function

```
UE::MetaHuman::Pipeline::FSlowIntIncNode::FSlowIntIncNode(const FString & InName)
```

AST · строки 383–386

```
383 Инициализирует — : FIntIncNode(InName)
385 Записывает в TypeName значение "SlowIntInc"
```

<a id="sym-483227"></a>

## UE::MetaHuman::Pipeline::FSlowIntIncNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 388 · function

```
bool UE::MetaHuman::Pipeline::FSlowIntIncNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 388–393

```
390 Вызывает FPlatformProcess::Sleep(1.0f)
392 Возвращает FIntIncNode::Process(InPipelineData)
```

<a id="sym-483228"></a>

## UE::MetaHuman::Pipeline::FAnimSrcNode::FAnimSrcNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 395 · function

```
UE::MetaHuman::Pipeline::FAnimSrcNode::FAnimSrcNode(const FString & InName)
```

AST · строки 395–398

```
395 Инициализирует — : FNode("AnimSrc", InName)
397 Вызывает Pins.Add(FPin("Animation Out", EPinDirection::Output, EPinType::Animation))
```

<a id="sym-483229"></a>

## UE::MetaHuman::Pipeline::FAnimSrcNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 400 · function

```
bool UE::MetaHuman::Pipeline::FAnimSrcNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 400–411

```
402 Объявляет — int32 FrameNumber = InPipelineData->GetFrameNumber();
404 Объявляет — FFrameAnimationData Output;
405 Записывает в Output.AnimationData значение FrameNumber < AnimationDataPerFrame.Num() ? AnimationDataPerFrame[FrameNumber] : AnimationData
406 Записывает в Output.AnimationQuality значение EFrameAnimationQuality::PostFiltered
408 Вызывает InPipelineData->SetData<FFrameAnimationData>(Pins[0], Output)
410 Возвращает FrameNumber < NumberOfFrames
```

<a id="sym-483230"></a>

## UE::MetaHuman::Pipeline::FDepthSrcNode::FDepthSrcNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 413 · function

```
UE::MetaHuman::Pipeline::FDepthSrcNode::FDepthSrcNode(const FString & InName)
```

AST · строки 413–416

```
413 Инициализирует — : FNode("DepthSrc", InName)
415 Вызывает Pins.Add(FPin("Depth Out", EPinDirection::Output, EPinType::Depth))
```

<a id="sym-483231"></a>

## UE::MetaHuman::Pipeline::FDepthSrcNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.cpp, строка 418 · function

```
bool UE::MetaHuman::Pipeline::FDepthSrcNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 418–425

```
420 Объявляет — int32 FrameNumber = InPipelineData->GetFrameNumber();
422 Вызывает InPipelineData->SetData<FDepthDataType>(Pins[0], DepthData)
424 Возвращает FrameNumber < 1
```

<a id="sym-483232"></a>

## UE::MetaHuman::Pipeline::FIntSrcNode::FIntSrcNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 15 · prototype

```
UE::MetaHuman::Pipeline::FIntSrcNode::FIntSrcNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483185)

<a id="sym-483233"></a>

## UE::MetaHuman::Pipeline::FIntSrcNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 20 · prototype

```
bool UE::MetaHuman::Pipeline::FIntSrcNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483186)

<a id="sym-483234"></a>

## UE::MetaHuman::Pipeline::FIntIncNode::FIntIncNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 27 · prototype

```
UE::MetaHuman::Pipeline::FIntIncNode::FIntIncNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483187)

<a id="sym-483235"></a>

## UE::MetaHuman::Pipeline::FIntIncNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 29 · prototype

```
bool UE::MetaHuman::Pipeline::FIntIncNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483188)

<a id="sym-483236"></a>

## UE::MetaHuman::Pipeline::FIntDecNode::FIntDecNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 36 · prototype

```
UE::MetaHuman::Pipeline::FIntDecNode::FIntDecNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483189)

<a id="sym-483237"></a>

## UE::MetaHuman::Pipeline::FIntDecNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 38 · prototype

```
bool UE::MetaHuman::Pipeline::FIntDecNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483190)

<a id="sym-483238"></a>

## UE::MetaHuman::Pipeline::FIntSumNode::FIntSumNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 45 · prototype

```
UE::MetaHuman::Pipeline::FIntSumNode::FIntSumNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483191)

<a id="sym-483239"></a>

## UE::MetaHuman::Pipeline::FIntSumNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 47 · prototype

```
bool UE::MetaHuman::Pipeline::FIntSumNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483192)

<a id="sym-483240"></a>

## UE::MetaHuman::Pipeline::FIntLogNode::FIntLogNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 54 · prototype

```
UE::MetaHuman::Pipeline::FIntLogNode::FIntLogNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483193)

<a id="sym-483241"></a>

## UE::MetaHuman::Pipeline::FIntLogNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 56 · prototype

```
bool UE::MetaHuman::Pipeline::FIntLogNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483194)

<a id="sym-483242"></a>

## UE::MetaHuman::Pipeline::FFltSrcNode::FFltSrcNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 65 · prototype

```
UE::MetaHuman::Pipeline::FFltSrcNode::FFltSrcNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483195)

<a id="sym-483243"></a>

## UE::MetaHuman::Pipeline::FFltSrcNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 70 · prototype

```
bool UE::MetaHuman::Pipeline::FFltSrcNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483196)

<a id="sym-483244"></a>

## UE::MetaHuman::Pipeline::FFltIncNode::FFltIncNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 77 · prototype

```
UE::MetaHuman::Pipeline::FFltIncNode::FFltIncNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483197)

<a id="sym-483245"></a>

## UE::MetaHuman::Pipeline::FFltIncNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 79 · prototype

```
bool UE::MetaHuman::Pipeline::FFltIncNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483198)

<a id="sym-483246"></a>

## UE::MetaHuman::Pipeline::FFltDecNode::FFltDecNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 86 · prototype

```
UE::MetaHuman::Pipeline::FFltDecNode::FFltDecNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483199)

<a id="sym-483247"></a>

## UE::MetaHuman::Pipeline::FFltDecNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 88 · prototype

```
bool UE::MetaHuman::Pipeline::FFltDecNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483200)

<a id="sym-483248"></a>

## UE::MetaHuman::Pipeline::FFltSumNode::FFltSumNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 95 · prototype

```
UE::MetaHuman::Pipeline::FFltSumNode::FFltSumNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483201)

<a id="sym-483249"></a>

## UE::MetaHuman::Pipeline::FFltSumNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 97 · prototype

```
bool UE::MetaHuman::Pipeline::FFltSumNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483202)

<a id="sym-483250"></a>

## UE::MetaHuman::Pipeline::FFltLogNode::FFltLogNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 104 · prototype

```
UE::MetaHuman::Pipeline::FFltLogNode::FFltLogNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483203)

<a id="sym-483251"></a>

## UE::MetaHuman::Pipeline::FFltLogNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 106 · prototype

```
bool UE::MetaHuman::Pipeline::FFltLogNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483204)

<a id="sym-483252"></a>

## UE::MetaHuman::Pipeline::FMixSrcNode::FMixSrcNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 115 · prototype

```
UE::MetaHuman::Pipeline::FMixSrcNode::FMixSrcNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483205)

<a id="sym-483253"></a>

## UE::MetaHuman::Pipeline::FMixSrcNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 121 · prototype

```
bool UE::MetaHuman::Pipeline::FMixSrcNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483206)

<a id="sym-483254"></a>

## UE::MetaHuman::Pipeline::FMixIncNode::FMixIncNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 128 · prototype

```
UE::MetaHuman::Pipeline::FMixIncNode::FMixIncNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483207)

<a id="sym-483255"></a>

## UE::MetaHuman::Pipeline::FMixIncNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 130 · prototype

```
bool UE::MetaHuman::Pipeline::FMixIncNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483208)

<a id="sym-483256"></a>

## UE::MetaHuman::Pipeline::FMixDecNode::FMixDecNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 137 · prototype

```
UE::MetaHuman::Pipeline::FMixDecNode::FMixDecNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483209)

<a id="sym-483257"></a>

## UE::MetaHuman::Pipeline::FMixDecNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 139 · prototype

```
bool UE::MetaHuman::Pipeline::FMixDecNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483210)

<a id="sym-483258"></a>

## UE::MetaHuman::Pipeline::FMixSumNode::FMixSumNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 146 · prototype

```
UE::MetaHuman::Pipeline::FMixSumNode::FMixSumNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483211)

<a id="sym-483259"></a>

## UE::MetaHuman::Pipeline::FMixSumNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 148 · prototype

```
bool UE::MetaHuman::Pipeline::FMixSumNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483212)

<a id="sym-483260"></a>

## UE::MetaHuman::Pipeline::FMixLogNode::FMixLogNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 155 · prototype

```
UE::MetaHuman::Pipeline::FMixLogNode::FMixLogNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483213)

<a id="sym-483261"></a>

## UE::MetaHuman::Pipeline::FMixLogNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 157 · prototype

```
bool UE::MetaHuman::Pipeline::FMixLogNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483214)

<a id="sym-483262"></a>

## UE::MetaHuman::Pipeline::FErrorNode::FErrorNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 166 · prototype

```
UE::MetaHuman::Pipeline::FErrorNode::FErrorNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483215)

<a id="sym-483263"></a>

## UE::MetaHuman::Pipeline::FErrorNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 172 · prototype

```
bool UE::MetaHuman::Pipeline::FErrorNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483216)

<a id="sym-483264"></a>

## UE::MetaHuman::Pipeline::FErrorNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 173 · prototype

```
bool UE::MetaHuman::Pipeline::FErrorNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483217)

<a id="sym-483265"></a>

## UE::MetaHuman::Pipeline::FErrorNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 174 · prototype

```
bool UE::MetaHuman::Pipeline::FErrorNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483218)

<a id="sym-483266"></a>

## UE::MetaHuman::Pipeline::FIntsToFltNode::FIntsToFltNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 183 · prototype

```
UE::MetaHuman::Pipeline::FIntsToFltNode::FIntsToFltNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483219)

<a id="sym-483267"></a>

## UE::MetaHuman::Pipeline::FIntsToFltNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 185 · prototype

```
bool UE::MetaHuman::Pipeline::FIntsToFltNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483220)

<a id="sym-483268"></a>

## UE::MetaHuman::Pipeline::FProcessCountNode::FProcessCountNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 194 · prototype

```
UE::MetaHuman::Pipeline::FProcessCountNode::FProcessCountNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483221)

<a id="sym-483269"></a>

## UE::MetaHuman::Pipeline::FProcessCountNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 196 · prototype

```
bool UE::MetaHuman::Pipeline::FProcessCountNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483222)

<a id="sym-483270"></a>

## UE::MetaHuman::Pipeline::FBufferNode::FBufferNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 207 · prototype

```
UE::MetaHuman::Pipeline::FBufferNode::FBufferNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483223)

<a id="sym-483271"></a>

## UE::MetaHuman::Pipeline::FBufferNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 209 · prototype

```
bool UE::MetaHuman::Pipeline::FBufferNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483224)

<a id="sym-483272"></a>

## UE::MetaHuman::Pipeline::FBufferNode::Idle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 210 · prototype

```
bool UE::MetaHuman::Pipeline::FBufferNode::Idle(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483225)

<a id="sym-483273"></a>

## UE::MetaHuman::Pipeline::FBufferNode::RequiresIdle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 212 · function

```
bool UE::MetaHuman::Pipeline::FBufferNode::RequiresIdle() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 212–212

```
212 Возвращает true
```

<a id="sym-483274"></a>

## UE::MetaHuman::Pipeline::FBufferNode::ProcessesExitFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 213 · function

```
bool UE::MetaHuman::Pipeline::FBufferNode::ProcessesExitFrame() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 213–213

```
213 Возвращает true
```

<a id="sym-483275"></a>

## UE::MetaHuman::Pipeline::FSlowIntIncNode::FSlowIntIncNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 228 · prototype

```
UE::MetaHuman::Pipeline::FSlowIntIncNode::FSlowIntIncNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483226)

<a id="sym-483276"></a>

## UE::MetaHuman::Pipeline::FSlowIntIncNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 230 · prototype

```
bool UE::MetaHuman::Pipeline::FSlowIntIncNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483227)

<a id="sym-483277"></a>

## UE::MetaHuman::Pipeline::FAnimSrcNode::FAnimSrcNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 239 · prototype

```
UE::MetaHuman::Pipeline::FAnimSrcNode::FAnimSrcNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483228)

<a id="sym-483278"></a>

## UE::MetaHuman::Pipeline::FAnimSrcNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 241 · prototype

```
bool UE::MetaHuman::Pipeline::FAnimSrcNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483229)

<a id="sym-483279"></a>

## UE::MetaHuman::Pipeline::FDepthSrcNode::FDepthSrcNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 254 · prototype

```
UE::MetaHuman::Pipeline::FDepthSrcNode::FDepthSrcNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483230)

<a id="sym-483280"></a>

## UE::MetaHuman::Pipeline::FDepthSrcNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TestNodes.h, строка 256 · prototype

```
bool UE::MetaHuman::Pipeline::FDepthSrcNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483231)

<a id="sym-483281"></a>

## UE::MetaHuman::Pipeline::FTongueTrackerNode::FTongueTrackerNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TongueTrackerNode.cpp, строка 34 · function

```
UE::MetaHuman::Pipeline::FTongueTrackerNode::FTongueTrackerNode(const FString & InName)
```

AST · строки 34–36

```
34 Инициализирует — : FSpeechToAnimNode("TongueTracker", InName)
35 Пустое тело функции.
```

<a id="sym-483282"></a>

## UE::MetaHuman::Pipeline::FTongueTrackerNode::~FTongueTrackerNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TongueTrackerNode.cpp, строка 38 · prototype

```
UE::MetaHuman::Pipeline::FTongueTrackerNode::~FTongueTrackerNode()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-483283"></a>

## UE::MetaHuman::Pipeline::FTongueTrackerNode::PostConversionModifyRawControls

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TongueTrackerNode.cpp, строка 40 · function

```
bool UE::MetaHuman::Pipeline::FTongueTrackerNode::PostConversionModifyRawControls(TMap<FString,float> & InOutAnimationFrame,FString & OutErrorMsg)
```

AST · строки 40–56

```
43 Объявляет — TMap<FString, float> CurAnimationFrame = InOutAnimationFrame;
44 Вызывает InOutAnimationFrame.Empty()
45 Перебор — for (const FString& TongueControlName : AffectedRawTongueControls)
47   Если (!CurAnimationFrame.Contains(TongueControlName))
49     Записывает в OutErrorMsg значение "Failed to extract tongue UI controls from tongue animation result. Please upgrade your MetaHuman Identity to the latest MetaHuman rig version."
50     Возвращает false
52   Вызывает InOutAnimationFrame.Add(TongueControlName, CurAnimationFrame[TongueControlName])
55 Возвращает true
```

<a id="sym-483284"></a>

## UE::MetaHuman::Pipeline::FTongueTrackerNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TongueTrackerNode.cpp, строка 58 · function

```
bool UE::MetaHuman::Pipeline::FTongueTrackerNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 58–79

```
60 Объявляет — int32 InternalFrameIndex = InPipelineData->GetFrameNumber() - ProcessingStartFrameOffset;
62 Если (InternalFrameIndex < Animation.Num())
64   Объявляет — FFrameAnimationData AnimationData;
65   Записывает в AnimationData.AudioProcessingMode значение EAudioProcessingMode::TongueTracking
66   Записывает в AnimationData.AnimationData значение MoveTemp(Animation[InternalFrameIndex])
67   Записывает в AnimationData.AnimationQuality значение EFrameAnimationQuality::PostFiltered
69   Вызывает InPipelineData->SetData<FFrameAnimationData>(Pins[0], MoveTemp(AnimationData))
71   Возвращает true
73 Иначе
75   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::InvalidFrame)
76   Вызывает InPipelineData->SetErrorNodeMessage("Invalid frame")
77   Возвращает false
```

<a id="sym-483285"></a>

## UE::MetaHuman::Pipeline::FJsonTitanTrackerNode::FJsonTitanTrackerNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TrackerUtilNodes.cpp, строка 13 · function

```
UE::MetaHuman::Pipeline::FJsonTitanTrackerNode::FJsonTitanTrackerNode(const FString & InName)
```

AST · строки 13–17

```
13 Инициализирует — : FNode("JsonTitanTracker", InName)
15 Вызывает Pins.Add(FPin("UE Image In", EPinDirection::Input, EPinType::UE_Image))
16 Вызывает Pins.Add(FPin("Contours Out", EPinDirection::Output, EPinType::Contours))
```

<a id="sym-483286"></a>

## UE::MetaHuman::Pipeline::FJsonTitanTrackerNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TrackerUtilNodes.cpp, строка 19 · function

```
bool UE::MetaHuman::Pipeline::FJsonTitanTrackerNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 19–131

```
21 Объявляет — bool bIsOK = false;
23 Вызывает Contours.Reset()
27 Объявляет — TArray<FString> Lines;
28 Если (FFileHelper::LoadANSITextFileToStrings(*JsonFile, nullptr, Lines))
30   Если (Lines.Num() == 1)
32     Объявляет — FString JsonRaw;
33     Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(Lines[0]);
35     Объявляет — TSharedPtr<FJsonObject> JsonParsed;
36     Если (FJsonSerializer::Deserialize(JsonReader, JsonParsed))
38       Объявляет — const TArray<TSharedPtr<FJsonValue>>* Frames = nullptr;
39       Если (JsonParsed->TryGetArrayField(TEXT("frames"), Frames))
41         Записывает в bIsOK значение true
43         Перебор — for (TSharedPtr<FJsonValue> Frame : *Frames)
45           Объявляет — const TArray<TSharedPtr<FJsonValue>>* Points = nullptr;
46           Объявляет — const TSharedPtr<FJsonObject>* Curves = nullptr;
47           Объявляет — const TSharedPtr<FJsonObject>* Landmarks = nullptr;
49           Обновляет bIsOK операцией &= с (bIsOK && Frame->AsObject()->TryGetArrayField(TEXT("points"), Points))
50           Обновляет bIsOK операцией &= с (bIsOK && Frame->AsObject()->TryGetObjectField(TEXT("curves"), Curves))
51           Обновляет bIsOK операцией &= с (bIsOK && Frame->AsObject()->TryGetObjectField(TEXT("landmarks"), Landmarks))
53           Если (bIsOK)
55             Объявляет — FFrameTrackingContourData Contour;
57             Объявляет — TArray<FVector2D> PointList;
58             Перебор — for (const TSharedPtr<FJsonValue>& Point : *Points)
60               Объявляет — const TArray<TSharedPtr<FJsonValue>>* XY = nullptr;
61               Если (Point->TryGetArray(XY) && XY->Num() == 2)
63                 Объявляет — float X = (*XY)[0]->AsNumber();
64                 Объявляет — float Y = (*XY)[1]->AsNumber();
65                 Вызывает PointList.Add(FVector2D(X, Y))
69             Обновляет bIsOK операцией &= с (PointList.Num() == Points->Num())
70             Если (!bIsOK)
72               Выходит из ближайшего цикла или switch — break;
75             Перебор — for (const auto& Curve : (*Curves)->Values)
77               Вызывает Contour.TrackingContours.Add(FString(Curve.Key))
79               Объявляет — const TArray<TSharedPtr<FJsonValue>>* Indices = nullptr;
80               Если (Curve.Value->TryGetArray(Indices))
82                 Перебор — for (const TSharedPtr<FJsonValue>& Index : *Indices)
84                   Объявляет — int32 IndexInt = Index->AsNumber();
85                   Вызывает Contour.TrackingContours[FString(Curve.Key)].DensePoints.Add(PointList[IndexInt])
90             Перебор — for (const auto& Landmark : (*Landmarks)->Values)
92               Вызывает Contour.TrackingContours.Add(FString(Landmark.Key))
94               Объявляет — const TArray<TSharedPtr<FJsonValue>>* Indices = nullptr;
95               Если (Landmark.Value->TryGetArray(Indices))
97                 Перебор — for (const TSharedPtr<FJsonValue>& Index : *Indices)
99                   Объявляет — int32 IndexInt = Index->AsNumber();
100                   Вызывает Contour.TrackingContours[FString(Landmark.Key)].DensePoints.Add(PointList[IndexInt])
105             Вызывает Contours.Add(MoveTemp(Contour))
107           Иначе
109             Выходит из ближайшего цикла или switch — break;
116 Иначе
118   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToLoadJsonFile)
119   Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Failed to load JSON file %s"), *JsonFile))
120   Возвращает false
123 Если (!bIsOK)
125   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::InvalidData)
126   Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Invalid data in JSON file %s"), *JsonFile))
127   Возвращает false
130 Возвращает bIsOK
```

<a id="sym-483287"></a>

## UE::MetaHuman::Pipeline::FJsonTitanTrackerNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TrackerUtilNodes.cpp, строка 133 · function

```
bool UE::MetaHuman::Pipeline::FJsonTitanTrackerNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 133–146

```
135 Объявляет — int32 Frame = InPipelineData->GetFrameNumber();
137 Если (Frame < Contours.Num())
139   Вызывает InPipelineData->SetData<FFrameTrackingContourData>(Pins[1], Contours[Frame])
140   Возвращает true
142 Иначе
144   Возвращает false
```

<a id="sym-483288"></a>

## UE::MetaHuman::Pipeline::FJsonTitanTrackerNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TrackerUtilNodes.cpp, строка 148 · function

```
bool UE::MetaHuman::Pipeline::FJsonTitanTrackerNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 148–153

```
150 Вызывает Contours.Reset()
152 Возвращает true
```

<a id="sym-483289"></a>

## UE::MetaHuman::Pipeline::FJsonTrackerNode::FJsonTrackerNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TrackerUtilNodes.cpp, строка 155 · function

```
UE::MetaHuman::Pipeline::FJsonTrackerNode::FJsonTrackerNode(const FString & InName)
```

AST · строки 155–159

```
155 Инициализирует — : FNode("JsonTracker", InName)
157 Вызывает Pins.Add(FPin("UE Image In", EPinDirection::Input, EPinType::UE_Image))
158 Вызывает Pins.Add(FPin("Contours Out", EPinDirection::Output, EPinType::Contours))
```

<a id="sym-483290"></a>

## UE::MetaHuman::Pipeline::FJsonTrackerNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TrackerUtilNodes.cpp, строка 161 · function

```
bool UE::MetaHuman::Pipeline::FJsonTrackerNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 161–225

```
163 Объявляет — bool bIsOK = false;
164 Вызывает Contours.Reset()
167 Объявляет — FString FileData;
169 Если (FFileHelper::LoadFileToString(FileData, *JsonFile))
171   Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(FileData);
172   Объявляет — TSharedPtr<FJsonObject> JsonParsed;
173   Если (FJsonSerializer::Deserialize(JsonReader, JsonParsed))
175     Объявляет — const TSharedPtr<FJsonObject>* Frames = nullptr;
177     Если (JsonParsed->TryGetObjectField(TEXT("Frames"), Frames))
179       Записывает в bIsOK значение true
182       Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& JFrame : Frames->Get()->Values)
184         Объявляет — FFrameTrackingContourData FrameContours;
185         Объявляет — auto FrameJObject = JFrame.Value.Get()->AsObject();
188         Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& JFrameContent : FrameJObject->Values)
190           Объявляет — const FJsonObject::FStringType& CurveName = JFrameContent.Key;
191           Объявляет — auto Points = JFrameContent.Value->AsArray();
192           Объявляет — FTrackingContour Curve;
194           Цикл — for (int32 PointID = 0; PointID < Points.Num() / 2; ++PointID)
196             Объявляет — double XVal = Points[2 * PointID]->AsNumber();
197             Объявляет — double YVal = Points[2 * PointID + 1]->AsNumber();
198             Объявляет — const FVector2D CurrentPoint = FVector2D(XVal, YVal);
199             Вызывает Curve.DensePoints.Add(CurrentPoint)
202           Вызывает FrameContours.TrackingContours.Add(*CurveName, Curve)
205         Вызывает Contours.Add(FrameContours)
210 Иначе
212   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::FailedToLoadJsonFile)
213   Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Failed to load JSON file %s"), *JsonFile))
214   Возвращает false
217 Если (!bIsOK)
219   Вызывает InPipelineData->SetErrorNodeCode(ErrorCode::InvalidData)
220   Вызывает InPipelineData->SetErrorNodeMessage(FString::Printf(TEXT("Invalid data in JSON file %s"), *JsonFile))
221   Возвращает false
224 Возвращает bIsOK
```

<a id="sym-483291"></a>

## UE::MetaHuman::Pipeline::FJsonTrackerNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TrackerUtilNodes.cpp, строка 227 · function

```
bool UE::MetaHuman::Pipeline::FJsonTrackerNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 227–240

```
229 Объявляет — int32 Frame = InPipelineData->GetFrameNumber();
231 Если (Frame < Contours.Num())
233   Вызывает InPipelineData->SetData<FFrameTrackingContourData>(Pins[1], Contours[Frame])
234   Возвращает true
236 Иначе
238   Возвращает false
```

<a id="sym-483292"></a>

## UE::MetaHuman::Pipeline::FJsonTrackerNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TrackerUtilNodes.cpp, строка 242 · function

```
bool UE::MetaHuman::Pipeline::FJsonTrackerNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 242–247

```
244 Вызывает Contours.Reset()
246 Возвращает true
```

<a id="sym-483293"></a>

## UE::MetaHuman::Pipeline::FOffsetContoursNode::FOffsetContoursNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TrackerUtilNodes.cpp, строка 249 · function

```
UE::MetaHuman::Pipeline::FOffsetContoursNode::FOffsetContoursNode(const FString & InName)
```

AST · строки 249–253

```
249 Инициализирует — : FNode("OffsetContours", InName)
251 Вызывает Pins.Add(FPin("Contours In", EPinDirection::Input, EPinType::Contours))
252 Вызывает Pins.Add(FPin("Contours Out", EPinDirection::Output, EPinType::Contours))
```

<a id="sym-483294"></a>

## UE::MetaHuman::Pipeline::FOffsetContoursNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TrackerUtilNodes.cpp, строка 255 · function

```
bool UE::MetaHuman::Pipeline::FOffsetContoursNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 255–263

```
257 Записывает в RandomOffsetMinX значение -RandomOffset.X / 2.0f
258 Записывает в RandomOffsetMaxX значение RandomOffset.X / 2.0f
259 Записывает в RandomOffsetMinY значение -RandomOffset.Y / 2.0f
260 Записывает в RandomOffsetMaxY значение RandomOffset.Y / 2.0f
262 Возвращает true
```

<a id="sym-483295"></a>

## UE::MetaHuman::Pipeline::FOffsetContoursNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TrackerUtilNodes.cpp, строка 265 · function

```
bool UE::MetaHuman::Pipeline::FOffsetContoursNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 265–284

```
267 Объявляет — const FFrameTrackingContourData& Input = InPipelineData->GetData<FFrameTrackingContourData>(Pins[0]);
269 Объявляет — FFrameTrackingContourData Output = Input;
271 Перебор — for (auto& Contour : Output.TrackingContours)
273   Перебор — for (FVector2D& Point : Contour.Value.DensePoints)
275     Обновляет Point операцией += с ConstantOffset
276     Обновляет Point.X операцией += с FMath::RandRange(RandomOffsetMinX, RandomOffsetMaxX)
277     Обновляет Point.Y операцией += с FMath::RandRange(RandomOffsetMinY, RandomOffsetMaxY)
281 Вызывает InPipelineData->SetData<FFrameTrackingContourData>(Pins[1], MoveTemp(Output))
283 Возвращает true
```

<a id="sym-483296"></a>

## UE::MetaHuman::Pipeline::FSaveContoursToJsonNode::FSaveContoursToJsonNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TrackerUtilNodes.cpp, строка 286 · function

```
UE::MetaHuman::Pipeline::FSaveContoursToJsonNode::FSaveContoursToJsonNode(const FString & InName)
```

AST · строки 286–289

```
286 Инициализирует — : FNode("SaveContoursJSon", InName)
288 Вызывает Pins.Add(FPin("Contours In", EPinDirection::Input, EPinType::Contours))
```

<a id="sym-483297"></a>

## UE::MetaHuman::Pipeline::FSaveContoursToJsonNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TrackerUtilNodes.cpp, строка 291 · function

```
bool UE::MetaHuman::Pipeline::FSaveContoursToJsonNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 291–299

```
293 Записывает в ContourDataJson значение MakeShared<FJsonObject>()
295 Объявляет — TSharedPtr<FJsonObject> Object = MakeShareable(new FJsonObject());
296 Вызывает ContourDataJson->SetObjectField(TEXT("Frames"), Object)
298 Возвращает true
```

<a id="sym-483298"></a>

## UE::MetaHuman::Pipeline::FSaveContoursToJsonNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TrackerUtilNodes.cpp, строка 301 · function

```
bool UE::MetaHuman::Pipeline::FSaveContoursToJsonNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 301–331

```
303 Объявляет — bool bFrameAdded = false;
304 Объявляет — const FFrameTrackingContourData& Contours = InPipelineData->GetData<FFrameTrackingContourData>(Pins[0]);
306 Если (Contours.ContainsData())
308   Объявляет — auto FramesObject = ContourDataJson->GetObjectField(TEXT("Frames"));
309   Объявляет — const int32 FrameNumber = InPipelineData->GetFrameNumber();
310   Объявляет — FString CurrentFrame = "Frame" + FString::FromInt(FrameNumber);
312   Объявляет — TSharedRef<FJsonObject> PerCurveJData = MakeShared<FJsonObject>();
314   Перебор — for (const TPair<FString, FTrackingContour>& PerCurveData : Contours.TrackingContours)
316     Объявляет — TArray<TSharedPtr<FJsonValue>> JPoints;
317     Перебор — for (const FVector2D& Point : PerCurveData.Value.DensePoints)
319       Вызывает JPoints.Add(MakeShared<FJsonValueNumber>(Point.X))
320       Вызывает JPoints.Add(MakeShared<FJsonValueNumber>(Point.Y))
323     Вызывает PerCurveJData->SetArrayField(PerCurveData.Key, JPoints)
326   Вызывает FramesObject->SetObjectField(CurrentFrame, PerCurveJData)
327   Записывает в bFrameAdded значение true
330 Возвращает bFrameAdded
```

<a id="sym-483299"></a>

## UE::MetaHuman::Pipeline::FSaveContoursToJsonNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Nodes/TrackerUtilNodes.cpp, строка 333 · function

```
bool UE::MetaHuman::Pipeline::FSaveContoursToJsonNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 333–346

```
335 Объявляет — bool bContoursSaved = false;
336 Объявляет — FString TrackingContoursString;
337 Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&TrackingContoursString, 0);
338 Если (FJsonSerializer::Serialize(ContourDataJson.ToSharedRef(), JsonWriter, true))
340   Записывает в bContoursSaved значение FFileHelper::SaveStringToFile(TrackingContoursString, *FullSavePath)
343 Вызывает ContourDataJson.Reset()
345 Возвращает bContoursSaved
```

<a id="sym-483300"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Pipeline/PipelineTests.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMHABenchmark,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-483301"></a>

## UE::MetaHuman::Pipeline::FPipelineTestHelper::FPipelineTestHelper

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Pipeline/PipelineTests.cpp, строка 45 · prototype

```
UE::MetaHuman::Pipeline::FPipelineTestHelper::FPipelineTestHelper()
```

[Разбор связанной реализации](symbols-0484.md#sym-483305)

<a id="sym-483302"></a>

## UE::MetaHuman::Pipeline::FPipelineTestHelper::Run

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Pipeline/PipelineTests.cpp, строка 47 · function

```
void UE::MetaHuman::Pipeline::FPipelineTestHelper::Run(EPipelineMode InPipelineMode)
```

AST · строки 47–64

```
49 Вызывает OnFrameComplete.AddRaw(this, &FPipelineTestHelper::FrameComplete)
50 Вызывает OnProcessComplete.AddRaw(this, &FPipelineTestHelper::ProcessComplete)
52 Объявляет — FPipelineRunParameters PipelineRunParameters;
53 Вызывает PipelineRunParameters.SetMode(InPipelineMode)
54 Вызывает PipelineRunParameters.SetCheckThreadLimit(false)
55 Вызывает PipelineRunParameters.SetStartFrame(StartFrame)
56 Вызывает PipelineRunParameters.SetEndFrame(EndFrame)
57 Вызывает PipelineRunParameters.SetOnFrameComplete(OnFrameComplete)
58 Вызывает PipelineRunParameters.SetOnProcessComplete(OnProcessComplete)
59 Вызывает PipelineRunParameters.SetProcessNodesInRandomOrder(bProcessNodesInRandomOrder)
61 Записывает в StartTime значение FPlatformTime::Seconds()
63 Вызывает Pipeline.Run(PipelineRunParameters)
```

<a id="sym-483303"></a>

## UE::MetaHuman::Pipeline::FPipelineTestHelper::FrameComplete

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Pipeline/PipelineTests.cpp, строка 91 · function

```
void UE::MetaHuman::Pipeline::FPipelineTestHelper::FrameComplete(TSharedPtr<FPipelineData> InPipelineData)
```

AST · строки 91–123

```
93 Объявляет — int32 FrameNumber = InPipelineData->GetFrameNumber();
95 Вызывает checkf(bDropFramesPresent || (StartFrame + FrameCompleteCount == FrameNumber), TEXT("Out of order"))
97 Операция — ++FrameCompleteCount
98 Вызывает PipelineData.Add(InPipelineData)
100 Если (!ProcessCountNodes.IsEmpty() && FrameNumber < EndFrame / 2)
102   Объявляет — bool bInOrder = true;
104   Перебор — for (TSharedPtr<FProcessCountNode> Node : ProcessCountNodes)
106     Обновляет bInOrder операцией &= с ((Node->ProcessCount - 1) == FrameNumber)
109   Если (bProcessNodesInRandomOrder)
111     Вызывает checkf(!bInOrder, TEXT("Node process in order"))
113   Иначе
115     Вызывает checkf(bInOrder, TEXT("Node process out of order"))
119 Если (FrameNumber == CancelOnFrame)
121   Вызывает Pipeline.Cancel()
```

<a id="sym-483304"></a>

## UE::MetaHuman::Pipeline::FPipelineTestHelper::ProcessComplete

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Pipeline/PipelineTests.cpp, строка 125 · function

```
void UE::MetaHuman::Pipeline::FPipelineTestHelper::ProcessComplete(TSharedPtr<FPipelineData> InPipelineData)
```

AST · строки 125–136

```
127 Операция — ++ProcessCompleteCount
129 Записывает в ExitStatus значение InPipelineData->GetExitStatus()
130 Если (ExitStatus != EPipelineExitStatus::Ok)
132   Записывает в ErrorNodeCode значение InPipelineData->GetErrorNodeCode()
135 Записывает в EndTime значение FPlatformTime::Seconds()
```

<a id="sym-483305"></a>

## UE::MetaHuman::Pipeline::FPipelineTestHelper::FPipelineTestHelper

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Pipeline/PipelineTests.cpp, строка 139 · function

```
UE::MetaHuman::Pipeline::FPipelineTestHelper::FPipelineTestHelper()
```

AST · строки 139–180

```
141 Записывает в BotCamera.CameraId значение "bot"
142 Записывает в BotCamera.CameraType значение FCameraCalibration::Video
143 Записывает в BotCamera.ImageSize значение FVector2D(480, 640)
144 Записывает в BotCamera.FocalLength значение FVector2D(1494.448551325808, 1494.448551325808)
145 Записывает в BotCamera.PrincipalPoint значение FVector2D(240, 320)
147 Записывает в BotCamera.Transform.M[0][0] значение 0.94567626642431013
148 Записывает в BotCamera.Transform.M[1][0] значение 0.31667052248821492
149 Записывает в BotCamera.Transform.M[2][0] значение -0.07359469620032788
150 Записывает в BotCamera.Transform.M[3][0] значение -3.907948145288703
151 Записывает в BotCamera.Transform.M[0][1] значение -0.3222698742519966
152 Записывает в BotCamera.Transform.M[1][1] значение 0.94293701001580899
153 Записывает в BotCamera.Transform.M[2][1] значение -0.083737227635314729
154 Записывает в BotCamera.Transform.M[3][1] значение -4.9820764679624876
155 Записывает в BotCamera.Transform.M[0][2] значение 0.042878051161169294
156 Записывает в BotCamera.Transform.M[1][2] значение 0.10290566228098054
157 Записывает в BotCamera.Transform.M[2][2] значение 0.9937665205666435
158 Записывает в BotCamera.Transform.M[3][2] значение 15.4025488551616
159 Записывает в BotCamera.Transform.M[0][3] значение 0.0
160 Записывает в BotCamera.Transform.M[1][3] значение -0.0
161 Записывает в BotCamera.Transform.M[2][3] значение -0.0
162 Записывает в BotCamera.Transform.M[3][3] значение 1.0
164 Записывает в TopCamera значение BotCamera
165 Записывает в TopCamera.CameraId значение "top"
166 Записывает в TopCamera.FocalLength значение FVector2D(1495.6382196765228, 1495.6382196765228)
168 Записывает в TopCamera.Transform.M[0][0] значение 0.94308271212090788
169 Записывает в TopCamera.Transform.M[1][0] значение 0.32360438403460923
170 Записывает в TopCamera.Transform.M[2][0] значение -0.076649858005443924
171 Записывает в TopCamera.Transform.M[3][0] значение -3.974577095623212
172 Записывает в TopCamera.Transform.M[0][1] значение -0.33118177108338021
173 Записывает в TopCamera.Transform.M[1][1] значение 0.89294359132427703
174 Записывает в TopCamera.Transform.M[2][1] значение -0.30491044130199768
175 Записывает в TopCamera.Transform.M[3][1] значение -5.2968628682006909
176 Записывает в TopCamera.Transform.M[0][2] значение -0.03022635606137684
177 Записывает в TopCamera.Transform.M[1][2] значение 0.31294080166460331
178 Записывает в TopCamera.Transform.M[2][2] значение 0.94929153691201063
179 Записывает в TopCamera.Transform.M[3][2] значение 14.300102330206053
```

<a id="sym-483306"></a>

## UE::MetaHuman::Pipeline::UEImagesAreEqual

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Pipeline/PipelineTests.cpp, строка 191 · function

```
bool UE::MetaHuman::Pipeline::UEImagesAreEqual(const FUEImageDataType & InImage1,const FUEImageDataType & InImage2)
```

AST · строки 191–194

```
193 Возвращает InImage1.Width == InImage2.Width && InImage1.Height == InImage2.Height && InImage1.Data == InImage2.Data
```

<a id="sym-483307"></a>

## UE::MetaHuman::Pipeline::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Pipeline/PipelineTests.cpp, строка 196 · prototype

```
UE::MetaHuman::Pipeline::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FPipelineTestNodesComplete,FString,Name)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-483308"></a>

## UE::MetaHuman::Pipeline::FPipelineTestNodesComplete::Update

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Pipeline/PipelineTests.cpp, строка 198 · function

```
bool UE::MetaHuman::Pipeline::FPipelineTestNodesComplete::Update()
```

AST · строки 198–201

```
200 Возвращает (TestHelper && TestHelper->ProcessCompleteCount != 0)
```

<a id="sym-483309"></a>

## UE::MetaHuman::Pipeline::FPipelineTestBasicNodes::GetTests

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Pipeline/PipelineTests.cpp, строка 207 · function

```
UE::MetaHuman::Pipeline::FPipelineTestBasicNodes::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 207–282

```
209 Объявляет — TArray<FString> Tests;
211 Вызывает Tests.Add("Int")
212 Вызывает Tests.Add("Float")
213 Вызывает Tests.Add("Mix")
214 Вызывает Tests.Add("MultiSrc")
215 Вызывает Tests.Add("MultiInput")
216 Вызывает Tests.Add("MultiOutput")
217 Вызывает Tests.Add("MultiCommonInput")
218 Вызывает Tests.Add("MultiPath")
219 Вызывает Tests.Add("NonDirectInput")
220 Вызывает Tests.Add("NodeError-0-3-6")
221 Вызывает Tests.Add("NodeError-1-3-7")
222 Вызывает Tests.Add("NodeError-2-3-8")
223 Вызывает Tests.Add("NodeError-3-3-9")
224 Вызывает Tests.Add("PipelineError-1")
225 Вызывает Tests.Add("PipelineError-2")
226 Вызывает Tests.Add("PipelineError-3")
227 Вызывает Tests.Add("PipelineError-4")
228 Вызывает Tests.Add("PipelineError-5")
229 Вызывает Tests.Add("PipelineError-6")
230 Вызывает Tests.Add("PipelineError-7")
231 Вызывает Tests.Add("PipelineError-8")
232 Вызывает Tests.Add("PipelineError-9")
233 Вызывает Tests.Add("PipelineError-10")
234 Вызывает Tests.Add("PipelineError-11")
235 Вызывает Tests.Add("Queue-5-20-1")
236 Вызывает Tests.Add("Queue-20-5-1")
237 Вызывает Tests.Add("Queue-20-20-1")
238 Вызывает Tests.Add("Queue-5-20-10")
239 Вызывает Tests.Add("Queue-20-5-10")
240 Вызывает Tests.Add("Queue-20-20-10")
241 Вызывает Tests.Add("Queue-5-20-1000")
242 Вызывает Tests.Add("Queue-20-5-1000")
243 Вызывает Tests.Add("Queue-20-20-1000")
244 Вызывает Tests.Add("StartEndFrame")
245 Вызывает Tests.Add("DropFrame")
246 Вызывает Tests.Add("Buffer")
247 Вызывает Tests.Add("NonAsync")
248 Вызывает Tests.Add("Async")
249 Вызывает Tests.Add("AnimMergeOK")
250 Вызывает Tests.Add("AnimMergeError")
251 Вызывает Tests.Add("DepthQuantize")
252 Вызывает Tests.Add("DepthResize")
253 Вызывает Tests.Add("Cancel")
255 Перебор — for (const FString& Test : Tests)
257   Перебор — for (const FString& Method : { "PushSync", "PushAsync", "PushSyncNodes", "PushAsyncNodes" })
259     Перебор — for (const FString& Stage : { "Stage1", "Stage2", "Stage3" })
261       Вызывает OutBeautifiedNames.Add(Test + " " + Method + " " + Stage)
262       Вызывает OutTestCommands.Add(Test + " " + Method + " " + Stage)
267 Вызывает Tests.Reset()
268 Вызывает Tests.Add("RandomNodeOrder")
269 Вызывает Tests.Add("LinearNodeOrder")
271 Перебор — for (const FString& Test : Tests)
273   Перебор — for (const FString& Method : { "PushSync" })
275     Перебор — for (const FString& Stage : { "Stage1", "Stage2", "Stage3" })
277       Вызывает OutBeautifiedNames.Add(Test + " " + Method + " " + Stage)
278       Вызывает OutTestCommands.Add(Test + " " + Method + " " + Stage)
```

<a id="sym-483310"></a>

## UE::MetaHuman::Pipeline::FPipelineTestAdvancedNodes::GetTests

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Pipeline/PipelineTests.cpp, строка 284 · function

```
void UE::MetaHuman::Pipeline::FPipelineTestAdvancedNodes::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 284–329

```
286 Объявляет — TArray<FString> Tests;
288 Вызывает Tests.Add("Hyprsense")
289 Вызывает Tests.Add("HyprsenseSparse")
290 Вызывает Tests.Add("HyprsenseCompareColor")
291 Вызывает Tests.Add("HyprsenseCompareHMC")
292 Вызывает Tests.Add("Depth")
293 Вызывает Tests.Add("DepthGenerate")
294 Вызывает Tests.Add("FaceTrackerMonoPass1")
295 Вызывает Tests.Add("FaceTrackerMonoPass2")
296 Вызывает Tests.Add("FaceTrackerMonoPass3")
297 Вызывает Tests.Add("Grayscale")
298 Вызывает Tests.Add("Crop")
299 Вызывает Tests.Add("Composite")
300 Вызывает Tests.Add("Rotate")
302 Вызывает Tests.Add("JsonTracker")
303 Вызывает Tests.Add("DepthMapDiagnostics")
304 Вызывает Tests.Add("RealtimeMono-None-NNERuntimeORTDml-Default")
305 Вызывает Tests.Add("RealtimeMono-None-NNERuntimeORTDml-StereoHMC")
306 Вызывает Tests.Add("RealtimeMono-Input-NNERuntimeORTDml-Default")
307 Вызывает Tests.Add("RealtimeMono-FaceDetect-NNERuntimeORTDml-Default")
308 Вызывает Tests.Add("RealtimeMono-Headpose-NNERuntimeORTDml-Default")
309 Вызывает Tests.Add("RealtimeMono-Trackers-NNERuntimeORTDml-Default")
310 Вызывает Tests.Add("RealtimeMono-Trackers-NNERuntimeORTCpu-Default")
311 Вызывает Tests.Add("RealtimeMono-Solver-NNERuntimeORTDml-Default")
312 Вызывает Tests.Add("RealtimeMonoSmoothing")
313 Вызывает Tests.Add("Audio")
314 Вызывает Tests.Add("RealtimeAudio-NNERuntimeORTDml")
315 Вызывает Tests.Add("RealtimeAudio-NNERuntimeORTCpu")
316 Вызывает Tests.Add("RealtimeAudio-NNERuntimeIREECpu")
318 Перебор — for (const FString& Test : Tests)
320   Перебор — for (const FString& Method : { "PushSync", "PushAsync", "PushSyncNodes", "PushAsyncNodes" })
322     Перебор — for (const FString& Stage : { "Stage1", "Stage2", "Stage3" })
324       Вызывает OutBeautifiedNames.Add(Test + " " + Method + " " + Stage)
325       Вызывает OutTestCommands.Add(Test + " " + Method + " " + Stage)
```

<a id="sym-483311"></a>

## UE::MetaHuman::Pipeline::FPipelineTestBenchmarks::GetTests

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Pipeline/PipelineTests.cpp, строка 331 · function

```
void UE::MetaHuman::Pipeline::FPipelineTestBenchmarks::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 331–348

```
333 Объявляет — TArray<FString> Tests;
335 Вызывает Tests.Add("RealtimeMono")
337 Перебор — for (const FString& Test : Tests)
339   Перебор — for (const FString& Method : { "PushAsyncNodes" })
341     Перебор — for (const FString& Stage : { "Stage1", "Stage2", "Stage3" })
343       Вызывает OutBeautifiedNames.Add(Test + " " + Method + " " + Stage)
344       Вызывает OutTestCommands.Add(Test + " " + Method + " " + Stage)
```

<a id="sym-483312"></a>

## UE::MetaHuman::Pipeline::FPipelineTestBasicNodes::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Pipeline/PipelineTests.cpp, строка 350 · function

```
bool UE::MetaHuman::Pipeline::FPipelineTestBasicNodes::RunTest(const FString & InTestCommand)
```

AST с фрагментами · строки 350–1256

```
352 Объявляет — bool bIsOK = true;
354 Объявляет — TArray<FString> Tokens;
355 Вызывает InTestCommand.ParseIntoArray(Tokens, TEXT(" "), true)
356 Обновляет bIsOK операцией &= с TestEqual<int32>(TEXT("Well formed Parameters"), Tokens.Num(), 3)
358 Если (bIsOK)
360   Объявляет — TArray<FString> Params;
361   Вызывает Tokens[0].ParseIntoArray(Params, TEXT("-"), true)
362   Объявляет — FString Test = Params[0];
363   Вызывает Params.RemoveAt(0)
365   Объявляет — FString Method = Tokens[1];
366   Объявляет — FString Stage = Tokens[2];
368   Если (Stage == "Stage1")
370     Обновляет bIsOK операцией &= с TestInvalid(TEXT("Test helper set"), TestHelper)
372     Если (bIsOK)
374       Записывает в TestHelper значение MakeShared<FPipelineTestHelper>()
376       Если (Test == "Int")
378         Объявляет — TSharedPtr<FIntSrcNode> Src = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src");
379         Объявляет — TSharedPtr<FIntIncNode> Inc = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc");
380         Объявляет — TSharedPtr<FIntLogNode> Log = TestHelper->Pipeline.MakeNode<FIntLogNode>("Log");
382         Записывает в Src->Value значение 10
383         Записывает в Src->NumberOfFrames значение 5
385         Вызывает TestHelper->Pipeline.MakeConnection(Src, Inc)
386         Вызывает TestHelper->Pipeline.MakeConnection(Inc, Log)
388       Иначе
388         Если (Test == "Float")
390           Объявляет — TSharedPtr<FFltSrcNode> Src = TestHelper->Pipeline.MakeNode<FFltSrcNode>("Src");
391           Объявляет — TSharedPtr<FFltIncNode> Inc = TestHelper->Pipeline.MakeNode<FFltIncNode>("Inc");
392           Объявляет — TSharedPtr<FFltLogNode> Log = TestHelper->Pipeline.MakeNode<FFltLogNode>("Log");
394           Записывает в Src->Value значение 20.4f
395           Записывает в Src->NumberOfFrames значение 7
397           Вызывает TestHelper->Pipeline.MakeConnection(Src, Inc)
398           Вызывает TestHelper->Pipeline.MakeConnection(Inc, Log)
400         Иначе
400           Если (Test == "Mix")
402             Объявляет — TSharedPtr<FMixSrcNode> Src = TestHelper->Pipeline.MakeNode<FMixSrcNode>("Src");
403             Объявляет — TSharedPtr<FMixIncNode> Inc = TestHelper->Pipeline.MakeNode<FMixIncNode>("Inc");
404             Объявляет — TSharedPtr<FMixLogNode> Log = TestHelper->Pipeline.MakeNode<FMixLogNode>("Log");
406             Записывает в Src->IntValue значение 30
407             Записывает в Src->FltValue значение 40.6f
408             Записывает в Src->NumberOfFrames значение 8
410             Вызывает TestHelper->Pipeline.MakeConnection(Src, Inc)
411             Вызывает TestHelper->Pipeline.MakeConnection(Inc, Log)
413           Иначе
413             Если (Test == "MultiSrc")
415               Объявляет — TSharedPtr<FIntSrcNode> Src1 = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src1");
416               Объявляет — TSharedPtr<FIntSrcNode> Src2 = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src2");
418               Записывает в Src1->Value значение 50
419               Записывает в Src1->NumberOfFrames значение 10
421               Записывает в Src2->Value значение 60
422               Записывает в Src2->NumberOfFrames значение 20
424             Иначе
424               Если (Test == "MultiInput")
426                 Объявляет — TSharedPtr<FIntSrcNode> Src1 = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src1");
427                 Объявляет — TSharedPtr<FIntSrcNode> Src2 = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src2");
428                 Объявляет — TSharedPtr<FIntSumNode> Sum = TestHelper->Pipeline.MakeNode<FIntSumNode>("Sum");
430                 Записывает в Src1->Value значение 5
431                 Записывает в Src1->NumberOfFrames значение 2
433                 Записывает в Src2->Value значение 3
434                 Записывает в Src2->NumberOfFrames значение 2
436                 Вызывает TestHelper->Pipeline.MakeConnection(Src1, Sum, 0, 0)
437                 Вызывает TestHelper->Pipeline.MakeConnection(Src2, Sum, 0, 1)
439               Иначе
439                 Если (Test == "MultiOutput")
441                   Объявляет — TSharedPtr<FIntSrcNode> Src1 = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src1");
442                   Объявляет — TSharedPtr<FIntSrcNode> Src2 = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src2");
443                   Объявляет — TSharedPtr<FIntSumNode> Sum = TestHelper->Pipeline.MakeNode<FIntSumNode>("Sum");
444                   Объявляет — TSharedPtr<FIntIncNode> Inc1 = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc1");
445                   Объявляет — TSharedPtr<FIntDecNode> Dec1 = TestHelper->Pipeline.MakeNode<FIntDecNode>("Dec1");
446                   Объявляет — TSharedPtr<FIntIncNode> Inc2 = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc2");
447                   Объявляет — TSharedPtr<FIntDecNode> Dec2 = TestHelper->Pipeline.MakeNode<FIntDecNode>("Dec2");
449                   Записывает в Src1->Value значение 5
450                   Записывает в Src1->NumberOfFrames значение 2
452                   Записывает в Src2->Value значение 3
453                   Записывает в Src2->NumberOfFrames значение 2
455                   Вызывает TestHelper->Pipeline.MakeConnection(Src1, Sum, 0, 0)
456                   Вызывает TestHelper->Pipeline.MakeConnection(Src2, Sum, 0, 1)
457                   Вызывает TestHelper->Pipeline.MakeConnection(Sum, Inc1, 0, 0)
458                   Вызывает TestHelper->Pipeline.MakeConnection(Sum, Dec1, 0, 0)
459                   Вызывает TestHelper->Pipeline.MakeConnection(Sum, Inc2, 1, 0)
460                   Вызывает TestHelper->Pipeline.MakeConnection(Sum, Dec2, 1, 0)
462                 Иначе
462                   Если (Test == "MultiCommonInput")
464                     Объявляет — TSharedPtr<FIntSrcNode> Src = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src");
465                     Объявляет — TSharedPtr<FIntSumNode> Sum = TestHelper->Pipeline.MakeNode<FIntSumNode>("Sum");
467                     Записывает в Src->Value значение 5
468                     Записывает в Src->NumberOfFrames значение 2
470                     Вызывает TestHelper->Pipeline.MakeConnection(Src, Sum, 0, 0)
471                     Вызывает TestHelper->Pipeline.MakeConnection(Src, Sum, 0, 1)
473                   Иначе
473                     Если (Test == "MultiPath")
475                       Объявляет — TSharedPtr<FIntSrcNode> Src = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src");
476                       Объявляет — TSharedPtr<FIntIncNode> Inc1 = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc1");
477                       Объявляет — TSharedPtr<FIntIncNode> Inc2 = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc2");
478                       Объявляет — TSharedPtr<FIntIncNode> Inc3 = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc3");
479                       Объявляет — TSharedPtr<FIntSumNode> Sum = TestHelper->Pipeline.MakeNode<FIntSumNode>("Sum");
480                       Объявляет — TSharedPtr<FIntIncNode> Inc4 = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc4");
482                       Записывает в Src->NumberOfFrames значение 33
483                       Записывает в Src->Value значение 21
485                       Вызывает TestHelper->Pipeline.MakeConnection(Src, Inc1)
486                       Вызывает TestHelper->Pipeline.MakeConnection(Inc1, Inc2)
487                       Вызывает TestHelper->Pipeline.MakeConnection(Inc1, Inc3)
488                       Вызывает TestHelper->Pipeline.MakeConnection(Inc2, Sum, 0, 0)
489                       Вызывает TestHelper->Pipeline.MakeConnection(Inc3, Sum, 0, 1)
490                       Вызывает TestHelper->Pipeline.MakeConnection(Sum, Inc4)
492                     Иначе
492                       Если (Test == "NonDirectInput")
494                         Объявляет — TSharedPtr<FMixSrcNode> Src = TestHelper->Pipeline.MakeNode<FMixSrcNode>("Src");
495                         Объявляет — TSharedPtr<FIntIncNode> Inc1 = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc1");
496                         Объявляет — TSharedPtr<FFltIncNode> Inc2 = TestHelper->Pipeline.MakeNode<FFltIncNode>("Inc2");
498                         Записывает в Src->IntValue значение 289
499                         Записывает в Src->FltValue значение -67.3f
500                         Записывает в Src->NumberOfFrames значение 23
502                         Вызывает TestHelper->Pipeline.MakeConnection(Src, Inc1)
503                         Вызывает TestHelper->Pipeline.MakeConnection(Inc1, Inc2)
505                       Иначе
505                         Если (Test == "NodeError")
507                           Объявляет — TSharedPtr<FIntSrcNode> Src = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src");
508                           Объявляет — TSharedPtr<FErrorNode> Err = TestHelper->Pipeline.MakeNode<FErrorNode>("Err");
510                           Записывает в Src->Value значение 10
511                           Записывает в Src->NumberOfFrames значение 5
513                           Записывает в Err->ErrorOnStage значение FCString::Atoi(*Params[0])
514                           Записывает в Err->ErrorOnFrame значение FCString::Atoi(*Params[1])
515                           Записывает в Err->ErrorCode значение FCString::Atoi(*Params[2])
517                           Вызывает TestHelper->Pipeline.MakeConnection(Src, Err)
519                         Иначе
519                           Если (Test == "PipelineError")
521                             Объявляет — int32 TestNumber = FCString::Atoi(*Params[0]);
523                             Если (TestNumber == 1)
525                               Вызывает TestHelper->Pipeline.MakeNode<FIntSrcNode>("")
527                             Иначе
527                               Если (TestNumber == 2)
529                                 Вызывает TestHelper->Pipeline.MakeNode<FIntSrcNode>("A.B")
531                               Иначе
531                                 Если (TestNumber == 3)
533                                   Вызывает TestHelper->Pipeline.MakeNode<FIntSrcNode>("Reserved")
535                                 Иначе
535                                   Если (TestNumber == 4)
537                                     Вызывает TestHelper->Pipeline.MakeNode<FIntSrcNode>("Same name")
538                                     Вызывает TestHelper->Pipeline.MakeNode<FIntSrcNode>("Same name")
540                                   Иначе
540                                     Если (TestNumber == 5)
542                                       Объявляет — TSharedPtr<FIntSrcNode> Src = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src");
543                                       Вызывает Src->Pins.Add(FPin("", EPinDirection::Output, EPinType::Float))
545                                     Иначе
545                                       Если (TestNumber == 6)
547                                         Объявляет — TSharedPtr<FIntSrcNode> Src = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src");
548                                         Вызывает Src->Pins.Add(FPin("A.B", EPinDirection::Output, EPinType::Float))
550                                       Иначе
550                                         Если (TestNumber == 7)
552                                           Объявляет — TSharedPtr<FIntSrcNode> Src = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src");
553                                           Вызывает Src->Pins.Add(FPin("Int Out", EPinDirection::Output, EPinType::Float))
555                                         Иначе
555                                           Если (TestNumber == 8)
557                                             Объявляет — TSharedPtr<FIntSrcNode> Src1 = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src1");
558                                             Объявляет — TSharedPtr<FIntSrcNode> Src2 = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src2");
559                                             Объявляет — TSharedPtr<FIntIncNode> Inc = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc");
561                                             Вызывает TestHelper->Pipeline.MakeConnection(Src1, Inc)
562                                             Вызывает TestHelper->Pipeline.MakeConnection(Src2, Inc)
564                                           Иначе
564                                             Если (TestNumber == 9)
566                                               Объявляет — TSharedPtr<FIntSrcNode> Src1 = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src1");
567                                               Объявляет — TSharedPtr<FIntSrcNode> Src2 = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src2");
568                                               Объявляет — TSharedPtr<FIntsToFltNode> IntsToFlt = TestHelper->Pipeline.MakeNode<FIntsToFltNode>("IntsToFlt");
569                                               Объявляет — TSharedPtr<FIntIncNode> Inc = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc");
571                                               Вызывает TestHelper->Pipeline.MakeConnection(Src1, IntsToFlt, 0, 0)
572                                               Вызывает TestHelper->Pipeline.MakeConnection(Src2, IntsToFlt, 0, 1)
573                                               Вызывает TestHelper->Pipeline.MakeConnection(IntsToFlt, Inc)
575                                             Иначе
575                                               Если (TestNumber == 10)
577                                                 Объявляет — TSharedPtr<FIntSrcNode> Src = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src");
578                                                 Объявляет — TSharedPtr<FIntSumNode> Sum = TestHelper->Pipeline.MakeNode<FIntSumNode>("Sum");
580                                                 Вызывает TestHelper->Pipeline.MakeConnection(Src, Sum)
582                                               Иначе
582                                                 Если (TestNumber == 11)
584                                                   Объявляет — TSharedPtr<FIntIncNode> Inc1 = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc1");
585                                                   Объявляет — TSharedPtr<FIntIncNode> Inc2 = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc2");
586                                                   Объявляет — TSharedPtr<FIntIncNode> Inc3 = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc3");
587                                                   Объявляет — TSharedPtr<FIntIncNode> Inc4 = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc4");
588                                                   Объявляет — TSharedPtr<FIntIncNode> Inc5 = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc5");
590                                                   Вызывает TestHelper->Pipeline.MakeConnection(Inc1, Inc2)
591                                                   Вызывает TestHelper->Pipeline.MakeConnection(Inc2, Inc3)
592                                                   Вызывает TestHelper->Pipeline.MakeConnection(Inc3, Inc4)
593                                                   Вызывает TestHelper->Pipeline.MakeConnection(Inc4, Inc5)
594                                                   Вызывает TestHelper->Pipeline.MakeConnection(Inc3, Inc1)
596                                                 Иначе
598                                                   Обновляет bIsOK операцией &= с TestTrue(TEXT("Known test number"), false)
601                           Иначе
601                             Если (Test == "Queue")
603                               Объявляет — TSharedPtr<FIntSrcNode> Src = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src");
605                               Записывает в Src->Value значение 90
606                               Записывает в Src->NumberOfFrames значение FCString::Atoi(*Params[0])
607                               Записывает в Src->QueueSize значение FCString::Atoi(*Params[2])
609                               Объявляет — TSharedPtr<FIntIncNode> Inc1 = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc1");
610                               Записывает в Inc1->QueueSize значение FCString::Atoi(*Params[2])
611                               Вызывает TestHelper->Pipeline.MakeConnection(Src, Inc1)
613                               Объявляет — TSharedPtr<FNode> UpstreamNode = Src;
614                               Цикл — for (int32 Index = 0; Index < FCString::Atoi(*Params[1]); ++Index)
616                                 Объявляет — TSharedPtr<FIntIncNode> Inc2N = TestHelper->Pipeline.MakeNode<FIntIncNode>(FString::Printf(TEXT("Inc2-%04i"), Index));
617                                 Записывает в Inc2N->QueueSize значение FCString::Atoi(*Params[2])
619                                 Вызывает TestHelper->Pipeline.MakeConnection(UpstreamNode, Inc2N)
620                                 Записывает в UpstreamNode значение Inc2N
623                             Иначе
623                               Если (Test == "StartEndFrame")
625                                 Объявляет — TSharedPtr<FIntSrcNode> Src = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src");
626                                 Объявляет — TSharedPtr<FIntIncNode> Inc = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc");
627                                 Объявляет — TSharedPtr<FIntLogNode> Log = TestHelper->Pipeline.MakeNode<FIntLogNode>("Log");
629                                 Записывает в Src->Value значение 10
630                                 Записывает в Src->NumberOfFrames значение 20
632                                 Вызывает TestHelper->Pipeline.MakeConnection(Src, Inc)
633                                 Вызывает TestHelper->Pipeline.MakeConnection(Inc, Log)
635                                 Записывает в TestHelper->StartFrame значение 3
636                                 Записывает в TestHelper->EndFrame значение 7
638                               Иначе
638                                 Если (Test == "RandomNodeOrder" || Test == "LinearNodeOrder")
640                                   Объявляет — TSharedPtr<FIntSrcNode> Src = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src");
642                                   Записывает в Src->Value значение 10
643                                   Записывает в Src->NumberOfFrames значение 50
645                                   Объявляет — TSharedPtr<FNode> UpstreamNode = Src;
646                                   Цикл — for (int32 Index = 0; Index < 100; ++Index)
648                                     Объявляет — TSharedPtr<FProcessCountNode> ProcessCountNode = TestHelper->Pipeline.MakeNode<FProcessCountNode>(FString::Printf(TEXT("ProcessCount-%04i"), Index));
650                                     Вызывает TestHelper->Pipeline.MakeConnection(UpstreamNode, ProcessCountNode)
651                                     Записывает в UpstreamNode значение ProcessCountNode
653                                     Вызывает TestHelper->ProcessCountNodes.Add(ProcessCountNode)
656                                   Записывает в TestHelper->StartFrame значение 0
657                                   Записывает в TestHelper->EndFrame значение 50
659                                   Записывает в TestHelper->bProcessNodesInRandomOrder значение (Test == "RandomNodeOrder")
661                                 Иначе
661                                   Если (Test == "DropFrame")
663                                     Объявляет — TSharedPtr<FIntSrcNode> Src = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src");
664                                     Объявляет — TSharedPtr<FDropFrameNode> Drop1 = TestHelper->Pipeline.MakeNode<FDropFrameNode>("Drop1");
665                                     Объявляет — TSharedPtr<FIntIncNode> Inc = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc");
666                                     Объявляет — TSharedPtr<FDropFrameNode> Drop2 = TestHelper->Pipeline.MakeNode<FDropFrameNode>("Drop2");
667                                     Объявляет — TSharedPtr<FIntLogNode> Log = TestHelper->Pipeline.MakeNode<FIntLogNode>("Log");
669                                     Записывает в Src->Value значение 400
670                                     Записывает в Src->NumberOfFrames значение 20
672                                     Записывает в Drop1->DropEvery значение 2
673                                     Записывает в Drop2->DropEvery значение 5
675                                     Вызывает TestHelper->Pipeline.MakeConnection(Src, Drop1)
676                                     Вызывает TestHelper->Pipeline.MakeConnection(Drop1, Inc)
677                                     Вызывает TestHelper->Pipeline.MakeConnection(Inc, Drop2)
678                                     Вызывает TestHelper->Pipeline.MakeConnection(Drop2, Log)
680                                     Записывает в TestHelper->bDropFramesPresent значение true
682                                   Иначе
682                                     Если (Test == "Buffer")
684                                       Объявляет — TSharedPtr<FIntSrcNode> Src = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src");
685                                       Объявляет — TSharedPtr<FBufferNode> Buf1 = TestHelper->Pipeline.MakeNode<FBufferNode>("Buf1");
686                                       Объявляет — TSharedPtr<FIntIncNode> Inc = TestHelper->Pipeline.MakeNode<FIntIncNode>("Inc");
687                                       Объявляет — TSharedPtr<FBufferNode> Buf2 = TestHelper->Pipeline.MakeNode<FBufferNode>("Buf2");
688                                       Объявляет — TSharedPtr<FIntLogNode> Log = TestHelper->Pipeline.MakeNode<FIntLogNode>("Log");
690                                       Записывает в Src->Value значение 10
691                                       Записывает в Src->NumberOfFrames значение 5
693                                       Вызывает TestHelper->Pipeline.MakeConnection(Src, Buf1)
694                                       Вызывает TestHelper->Pipeline.MakeConnection(Buf1, Inc)
695                                       Вызывает TestHelper->Pipeline.MakeConnection(Inc, Buf2)
696                                       Вызывает TestHelper->Pipeline.MakeConnection(Buf2, Log)
698                                     Иначе
698                                       Если (Test == "NonAsync" || Test == "Async")
700                                         Объявляет — TSharedPtr<FIntSrcNode> Src = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src");
702                                         Объявляет — TSharedPtr<FNode> Inc;
703                                         Если (Test == "NonAsync")
705                                           Записывает в Inc значение TestHelper->Pipeline.MakeNode<FSlowIntIncNode>("Inc")
707                                         Иначе
709                                           Записывает в Inc значение TestHelper->Pipeline.MakeNode<FAsyncNode<FSlowIntIncNode>>(3, "Inc")
712                                         Объявляет — TSharedPtr<FIntLogNode> Log = TestHelper->Pipeline.MakeNode<FIntLogNode>("Log");
714                                         Записывает в Src->Value значение 10
715                                         Записывает в Src->NumberOfFrames значение 5
717                                         Вызывает TestHelper->Pipeline.MakeConnection(Src, Inc)
718                                         Вызывает TestHelper->Pipeline.MakeConnection(Inc, Log)
720                                       Иначе
720                                         Если (Test == "AnimMergeOK" || Test == "AnimMergeError")
722                                           Объявляет — TSharedPtr<FAnimSrcNode> Src1 = TestHelper->Pipeline.MakeNode<FAnimSrcNode>("Src1");
723                                           Объявляет — TSharedPtr<FAnimSrcNode> Src2 = TestHelper->Pipeline.MakeNode<FAnimSrcNode>("Src2");
724                                           Объявляет — TSharedPtr<FAnimationMergeNode> Merge = TestHelper->Pipeline.MakeNode<FAnimationMergeNode>("Merge");
726                                           Вызывает Src1->AnimationData.Add("Control1", 1.0f)
727                                           Вызывает Src1->AnimationData.Add("Control2", 2.0f)
728                                           Вызывает Src1->AnimationData.Add("Control3", 3.0f)
730                                           Вызывает Src2->AnimationData.Add("Control2", 2.5f)
732                                           Если (Test == "AnimMergeError")
734                                             Вызывает Src2->AnimationData.Add("Control4", 4)
736                                             Записывает в Src1->NumberOfFrames значение 10
737                                             Записывает в Src2->NumberOfFrames значение 10
740                                           Вызывает TestHelper->Pipeline.MakeConnection(Src1, Merge, 0, 0)
741                                           Вызывает TestHelper->Pipeline.MakeConnection(Src2, Merge, 0, 1)
743                                         Иначе
743                                           Если (Test == "DepthQuantize")
745                                             Объявляет — TSharedPtr<FDepthSrcNode> Src = TestHelper->Pipeline.MakeNode<FDepthSrcNode>("Src");
746                                             Объявляет — TSharedPtr<FDepthQuantizeNode> Quantize = TestHelper->Pipeline.MakeNode<FDepthQuantizeNode>("Quantize");
748                                             Записывает в Src->DepthData.Width значение 4
749                                             Записывает в Src->DepthData.Height значение 2
750                                             Вызывает Src->DepthData.Data.Add(0.0000f)
751                                             Вызывает Src->DepthData.Data.Add(0.0100f)
752                                             Вызывает Src->DepthData.Data.Add(0.0125f)
753                                             Вызывает Src->DepthData.Data.Add(0.0150f)
754                                             Вызывает Src->DepthData.Data.Add(2.4900f)
755                                             Вызывает Src->DepthData.Data.Add(2.5000f)
756                                             Вызывает Src->DepthData.Data.Add(2.5100f)
757                                             Вызывает Src->DepthData.Data.Add(0.0000f)
759                                             Записывает в Quantize->Factor значение 80
761                                             Вызывает TestHelper->Pipeline.MakeConnection(Src, Quantize)
763                                           Иначе
763                                             Если (Test == "DepthResize")
765                                               Объявляет — TSharedPtr<FDepthSrcNode> Src = TestHelper->Pipeline.MakeNode<FDepthSrcNode>("Src");
766                                               Объявляет — TSharedPtr<FDepthResizeNode> Resize = TestHelper->Pipeline.MakeNode<FDepthResizeNode>("Resize");
768                                               Записывает в Src->DepthData.Width значение 5
769                                               Записывает в Src->DepthData.Height значение 2
771                                               Вызывает Src->DepthData.Data.Add(0.0000f)
772                                               Вызывает Src->DepthData.Data.Add(0.0100f)
773                                               Вызывает Src->DepthData.Data.Add(0.0125f)
774                                               Вызывает Src->DepthData.Data.Add(0.0150f)
775                                               Вызывает Src->DepthData.Data.Add(9.9999f)
777                                               Вызывает Src->DepthData.Data.Add(2.4900f)
778                                               Вызывает Src->DepthData.Data.Add(2.5000f)
779                                               Вызывает Src->DepthData.Data.Add(2.5100f)
780                                               Вызывает Src->DepthData.Data.Add(2.5200f)
781                                               Вызывает Src->DepthData.Data.Add(9.9999f)
783                                               Записывает в Resize->Factor значение 2
785                                               Вызывает TestHelper->Pipeline.MakeConnection(Src, Resize)
787                                             Иначе
787                                               Если (Test == "Cancel")
789                                                 Объявляет — TSharedPtr<FIntSrcNode> Src = TestHelper->Pipeline.MakeNode<FIntSrcNode>("Src");
790                                                 Объявляет — TSharedPtr<FSlowIntIncNode> Slow = TestHelper->Pipeline.MakeNode<FSlowIntIncNode>("Inc");
792                                                 Записывает в Src->Value значение 10
793                                                 Записывает в Src->NumberOfFrames значение 20
795                                                 Записывает в TestHelper->CancelOnFrame значение 5
797                                                 Вызывает TestHelper->Pipeline.MakeConnection(Src, Slow)
799                                               Иначе
801                                                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Known test"), false)
805   Иначе
805     Если (Stage == "Stage2")
807       Обновляет bIsOK операцией &= с TestValid(TEXT("Test helper set"), TestHelper)
809       Если (bIsOK)
811         Если (Test == "NodeError")
813           Объявляет — int32 ErrorOnStage = FCString::Atoi(*Params[0]);
815           Если (ErrorOnStage == 0)
817             Вызывает AddExpectedError("Start error in node \"Err\"", EAutomationExpectedMessageFlags::Contains, 1)
819           Иначе
819             Если (ErrorOnStage == 1)
821               Вызывает AddExpectedError("Process error in node \"Err\"", EAutomationExpectedMessageFlags::Contains, 1)
823             Иначе
823               Если (ErrorOnStage == 2)
825                 Вызывает AddExpectedError("End error in node \"Err\"", EAutomationExpectedMessageFlags::Contains, 1)
828         Иначе
828           Если (Test == "AnimMergeError")
830             Вызывает AddExpectedError("Process error in node \"Merge\" on frame 0", EAutomationExpectedMessageFlags::Contains, 1)
833         Если (Method == "PushSync")
835           Вызывает TestHelper->Run(EPipelineMode::PushSync)
837         Иначе
837           Если (Method == "PushAsync")
839             Вызывает TestHelper->Run(EPipelineMode::PushAsync)
841           Иначе
841             Если (Method == "PushSyncNodes")
843               Вызывает TestHelper->Run(EPipelineMode::PushSyncNodes)
845             Иначе
845               Если (Method == "PushAsyncNodes")
847                 Вызывает TestHelper->Run(EPipelineMode::PushAsyncNodes)
849               Иначе
851                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Known method"), false)
854         Если (bIsOK)
856           Вызывает ADD_LATENT_AUTOMATION_COMMAND(FPipelineTestNodesComplete(Test))
860     Иначе
860       Если (Stage == "Stage3")
862         Обновляет bIsOK операцией &= с TestValid(TEXT("Test helper set"), TestHelper)
864         Если (bIsOK)
866           Обновляет bIsOK операцией &= с TestEqual(TEXT("Process complete count"), TestHelper->ProcessCompleteCount, 1)
868           Если (Test != "NodeError" && Test != "PipelineError" && Test != "AnimMergeError" && Test != "Cancel")
870             Обновляет bIsOK операцией &= с TestEqual(TEXT("Exit status"), TestHelper->ExitStatus, EPipelineExitStatus::Ok)
871             Обновляет bIsOK операцией &= с TestEqual(TEXT("Error node code"), TestHelper->ErrorNodeCode, -1)
874           Если (Test == "Int" || Test == "Buffer")
876             Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 5)
878             Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
880               Вызывает TEST_PIPELINE_DATA(Frame, int32, "Src.Int Out", 10 + Frame)
881               Вызывает TEST_PIPELINE_DATA(Frame, int32, "Inc.Int Out", 10 + Frame + 1)
883               Обновляет bIsOK операцией &= с TestTrue(TEXT("Data is correct type"), !TestHelper->PipelineData[Frame]->HasData<float>("Inc.Int Out"))
884               Обновляет bIsOK операцией &= с TestTrue(TEXT("Invalid data present"), !TestHelper->PipelineData[Frame]->HasData<int32>("Inc.BOGUS"))
885               Обновляет bIsOK операцией &= с TestTrue(TEXT("Invalid data present"), !TestHelper->PipelineData[Frame]->HasData<int32>("BOGUS.Int Out"))
888           Иначе
888             Если (Test == "Float")
890               Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 7)
892               Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
894                 Фрагмент с неоднозначным синтаксисом — TEST_PIPELINE_DATA(Frame, float,
894                 Операция — "Src.Flt Out", 20.4f + Frame
895                 Фрагмент с неоднозначным синтаксисом — TEST_PIPELINE_DATA(Frame, float,
895                 Операция — "Inc.Flt Out", 20.4f + Frame + 0.1f
897                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Data is correct type"), !TestHelper->PipelineData[Frame]->HasData<int32>("Inc.Flt Out"))
898                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Invalid data present"), !TestHelper->PipelineData[Frame]->HasData<float>("Inc.BOGUS"))
899                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Invalid data present"), !TestHelper->PipelineData[Frame]->HasData<float>("BOGUS.Flt Out"))
902             Иначе
902               Если (Test == "Mix")
904                 Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 8)
906                 Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
908                   Вызывает TEST_PIPELINE_DATA(Frame, int32, "Src.Int Out", 30 + Frame)
909                   Фрагмент с неоднозначным синтаксисом — TEST_PIPELINE_DATA(Frame, float,
909                   Операция — "Src.Flt Out", 40.6f + Frame
910                   Вызывает TEST_PIPELINE_DATA(Frame, int32, "Inc.Int Out", 30 + Frame + 1)
911                   Фрагмент с неоднозначным синтаксисом — TEST_PIPELINE_DATA(Frame, float,
911                   Операция — "Inc.Flt Out", 40.6f + Frame + 0.1f
913                   Обновляет bIsOK операцией &= с TestTrue(TEXT("Data is correct type"), !TestHelper->PipelineData[Frame]->HasData<float>("Inc.Int Out"))
914                   Обновляет bIsOK операцией &= с TestTrue(TEXT("Invalid data present"), !TestHelper->PipelineData[Frame]->HasData<int32>("Inc.BOGUS"))
915                   Обновляет bIsOK операцией &= с TestTrue(TEXT("Invalid data present"), !TestHelper->PipelineData[Frame]->HasData<int32>("BOGUS.Int Out"))
917                   Обновляет bIsOK операцией &= с TestTrue(TEXT("Data is correct type"), !TestHelper->PipelineData[Frame]->HasData<int32>("Inc.Flt Out"))
918                   Обновляет bIsOK операцией &= с TestTrue(TEXT("Invalid data present"), !TestHelper->PipelineData[Frame]->HasData<float>("Inc.BOGUS"))
919                   Обновляет bIsOK операцией &= с TestTrue(TEXT("Invalid data present"), !TestHelper->PipelineData[Frame]->HasData<float>("BOGUS.Flt Out"))
922               Иначе
922                 Если (Test == "MultiSrc")
924                   Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 10)
926                   Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
928                     Вызывает TEST_PIPELINE_DATA(Frame, int32, "Src1.Int Out", 50 + Frame)
929                     Вызывает TEST_PIPELINE_DATA(Frame, int32, "Src2.Int Out", 60 + Frame)
932                 Иначе
932                   Если (Test == "MultiInput")
934                     Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 2)
936                     Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
938                       Вызывает TEST_PIPELINE_DATA(Frame, int32, "Src1.Int Out", 5 + Frame)
939                       Вызывает TEST_PIPELINE_DATA(Frame, int32, "Src2.Int Out", 3 + Frame)
940                       Вызывает TEST_PIPELINE_DATA(Frame, int32, "Sum.Int1 Out", (5 + Frame) + (3 + Frame))
941                       Вызывает TEST_PIPELINE_DATA(Frame, int32, "Sum.Int2 Out", (5 + Frame) - (3 + Frame))
944                   Иначе
944                     Если (Test == "MultiOutput")
946                       Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 2)
948                       Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
950                         Вызывает TEST_PIPELINE_DATA(Frame, int32, "Src1.Int Out", 5 + Frame)
951                         Вызывает TEST_PIPELINE_DATA(Frame, int32, "Src2.Int Out", 3 + Frame)
952                         Вызывает TEST_PIPELINE_DATA(Frame, int32, "Sum.Int1 Out", (5 + Frame) + (3 + Frame))
953                         Вызывает TEST_PIPELINE_DATA(Frame, int32, "Sum.Int2 Out", (5 + Frame) - (3 + Frame))
954                         Вызывает TEST_PIPELINE_DATA(Frame, int32, "Inc1.Int Out", (5 + Frame) + (3 + Frame) + 1)
955                         Вызывает TEST_PIPELINE_DATA(Frame, int32, "Dec1.Int Out", (5 + Frame) + (3 + Frame) - 1)
956                         Вызывает TEST_PIPELINE_DATA(Frame, int32, "Inc2.Int Out", (5 + Frame) - (3 + Frame) + 1)
957                         Вызывает TEST_PIPELINE_DATA(Frame, int32, "Dec2.Int Out", (5 + Frame) - (3 + Frame) - 1)
960                     Иначе
960                       Если (Test == "MultiCommonInput")
962                         Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 2)
964                         Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
966                           Вызывает TEST_PIPELINE_DATA(Frame, int32, "Src.Int Out", 5 + Frame)
967                           Вызывает TEST_PIPELINE_DATA(Frame, int32, "Sum.Int1 Out", (5 + Frame) + (5 + Frame))
968                           Вызывает TEST_PIPELINE_DATA(Frame, int32, "Sum.Int2 Out", (5 + Frame) - (5 + Frame))
971                       Иначе
971                         Если (Test == "NonDirectInput")
973                           Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 23)
975                           Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
977                             Вызывает TEST_PIPELINE_DATA(Frame, int32, "Src.Int Out", 289 + Frame)
978                             Фрагмент с неоднозначным синтаксисом — TEST_PIPELINE_DATA(Frame, float,
978                             Операция — "Src.Flt Out", -67.3f + Frame
979                             Вызывает TEST_PIPELINE_DATA(Frame, int32, "Inc1.Int Out", 289 + Frame + 1)
980                             Фрагмент с неоднозначным синтаксисом — TEST_PIPELINE_DATA(Frame, float,
980                             Операция — "Inc2.Flt Out", -67.3f + Frame + 0.1f
983                         Иначе
983                           Если (Test == "MultiPath")
985                             Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 33)
987                             Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
989                               Вызывает TEST_PIPELINE_DATA(Frame, int32, "Src.Int Out", 21 + Frame)
990                               Вызывает TEST_PIPELINE_DATA(Frame, int32, "Inc1.Int Out", 21 + Frame + 1)
991                               Вызывает TEST_PIPELINE_DATA(Frame, int32, "Inc2.Int Out", 21 + Frame + 1 + 1)
992                               Вызывает TEST_PIPELINE_DATA(Frame, int32, "Inc3.Int Out", 21 + Frame + 1 + 1)
993                               Вызывает TEST_PIPELINE_DATA(Frame, int32, "Sum.Int1 Out", (21 + Frame + 1 + 1) * 2)
994                               Вызывает TEST_PIPELINE_DATA(Frame, int32, "Inc4.Int Out", (21 + Frame + 1 + 1) * 2 + 1)
997                           Иначе
997                             Если (Test == "NodeError")
999                               Если (FCString::Atoi(*Params[0]) == 0)
1001                                 Обновляет bIsOK операцией &= с TestEqual(TEXT("Exit status"), TestHelper->ExitStatus, EPipelineExitStatus::StartError)
1002                                 Обновляет bIsOK операцией &= с TestEqual(TEXT("Error node code"), TestHelper->ErrorNodeCode, FCString::Atoi(*Params[2]))
1003                                 Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 0)
1005                               Иначе
1005                                 Если (FCString::Atoi(*Params[0]) == 2)
1007                                   Обновляет bIsOK операцией &= с TestEqual(TEXT("Exit status"), TestHelper->ExitStatus, EPipelineExitStatus::EndError)
1008                                   Обновляет bIsOK операцией &= с TestEqual(TEXT("Error node code"), TestHelper->ErrorNodeCode, FCString::Atoi(*Params[2]))
1009                                   Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 5)
1011                                 Иначе
1013                                   Если (FCString::Atoi(*Params[0]) == 1)
1015                                     Обновляет bIsOK операцией &= с TestEqual(TEXT("Exit status"), TestHelper->ExitStatus, EPipelineExitStatus::ProcessError)
1016                                     Обновляет bIsOK операцией &= с TestEqual(TEXT("Error node code"), TestHelper->ErrorNodeCode, FCString::Atoi(*Params[2]))
1017                                     Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, FCString::Atoi(*Params[1]))
1019                                   Иначе
1021                                     Обновляет bIsOK операцией &= с TestEqual(TEXT("Exit status"), TestHelper->ExitStatus, EPipelineExitStatus::Ok)
1022                                     Обновляет bIsOK операцией &= с TestEqual(TEXT("Error node code"), TestHelper->ErrorNodeCode, -1)
1023                                     Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 5)
1026                                   Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
1028                                     Вызывает TEST_PIPELINE_DATA(Frame, int32, "Src.Int Out", 10 + Frame)
1029                                     Вызывает TEST_PIPELINE_DATA(Frame, int32, "Err.Int Out", 10 + Frame + 1)
1033                             Иначе
1033                               Если (Test == "PipelineError")
1035                                 Объявляет — int32 TestNumber = FCString::Atoi(*Params[0]);
1037                                 Если (TestNumber == 1 || TestNumber == 2 || TestNumber == 3)
1039                                   Обновляет bIsOK операцией &= с TestEqual(TEXT("Exit status"), TestHelper->ExitStatus, EPipelineExitStatus::InvalidNodeName)
1041                                 Иначе
1041                                   Если (TestNumber == 4)
1043                                     Обновляет bIsOK операцией &= с TestEqual(TEXT("Exit status"), TestHelper->ExitStatus, EPipelineExitStatus::DuplicateNodeName)
1045                                   Иначе
1045                                     Если (TestNumber == 5 || TestNumber == 6)
1047                                       Обновляет bIsOK операцией &= с TestEqual(TEXT("Exit status"), TestHelper->ExitStatus, EPipelineExitStatus::InvalidPinName)
1049                                     Иначе
1049                                       Если (TestNumber == 7)
1051                                         Обновляет bIsOK операцией &= с TestEqual(TEXT("Exit status"), TestHelper->ExitStatus, EPipelineExitStatus::DuplicatePinName)
1053                                       Иначе
1053                                         Если (TestNumber == 8 || TestNumber == 9)
1055                                           Обновляет bIsOK операцией &= с TestEqual(TEXT("Exit status"), TestHelper->ExitStatus, EPipelineExitStatus::AmbiguousConnection)
1057                                         Иначе
1057                                           Если (TestNumber == 10)
1059                                             Обновляет bIsOK операцией &= с TestEqual(TEXT("Exit status"), TestHelper->ExitStatus, EPipelineExitStatus::Unconnected)
1061                                           Иначе
1061                                             Если (TestNumber == 11)
1063                                               Обновляет bIsOK операцией &= с TestEqual(TEXT("Exit status"), TestHelper->ExitStatus, EPipelineExitStatus::LoopConnection)
1065                                             Иначе
1067                                               Обновляет bIsOK операцией &= с TestTrue(TEXT("Known test number"), false)
1070                                 Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 0)
1072                               Иначе
1072                                 Если (Test == "Queue")
1074                                   Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, FCString::Atoi(*Params[0]))
1076                                   Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
1078                                     Вызывает TEST_PIPELINE_DATA(Frame, int32, "Src.Int Out", 90 + Frame)
1079                                     Вызывает TEST_PIPELINE_DATA(Frame, int32, "Inc1.Int Out", 90 + Frame + 1)
1081                                     Цикл — for (int32 Index = 0; Index < FCString::Atoi(*Params[1]); ++Index)
1083                                       Объявляет — FString Inc2N = FString::Printf(TEXT("Inc2-%04i.Int Out"), Index);
1084                                       Вызывает TEST_PIPELINE_DATA(Frame, int32, Inc2N, 90 + Frame + 1 + Index)
1088                                 Иначе
1088                                   Если (Test == "StartEndFrame")
1090                                     Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 4)
1092                                     Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
1094                                       Вызывает TEST_PIPELINE_DATA(Frame, int32, "Src.Int Out", 10 + Frame + 3)
1095                                       Вызывает TEST_PIPELINE_DATA(Frame, int32, "Inc.Int Out", 10 + Frame + 3 + 1)
1098                                   Иначе
1098                                     Если (Test == "RandomNodeOrder" || Test == "LinearNodeOrder")
1100                                       Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 50)
1102                                       Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
1104                                         Цикл — for (int32 Index = 0; Index < 100; ++Index)
1106                                           Объявляет — FString ProcessCountN = FString::Printf(TEXT("ProcessCount-%04i.Int Out"), Index);
1107                                           Вызывает TEST_PIPELINE_DATA(Frame, int32, ProcessCountN, 10 + Frame + 1 + Index)
1111                                     Иначе
1111                                       Если (Test == "DropFrame")
1113                                         Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 8)
1115                                         Объявляет — int PresentFrames = 0;
1116                                         Цикл — for (int32 AllFrames = 0; AllFrames < 20; ++AllFrames)
1118                                           Если (AllFrames % 2 == 0)
1118                                             Переходит к следующей итерации — continue;
1119                                           Если (AllFrames % 5 == 0)
1119                                             Переходит к следующей итерации — continue;
1121                                           Вызывает TEST_PIPELINE_DATA(PresentFrames, int32, "Src.Int Out", 400 + AllFrames)
1122                                           Вызывает TEST_PIPELINE_DATA(PresentFrames, int32, "Inc.Int Out", 400 + AllFrames + 1)
1124                                           Операция — PresentFrames++
1127                                         Обновляет bIsOK операцией &= с TestEqual(TEXT("Present frame completed count"), PresentFrames, TestHelper->FrameCompleteCount)
1129                                       Иначе
1129                                         Если (Test == "NonAsync" || Test == "Async")
1131                                           Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 5)
1133                                           Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
1135                                             Вызывает TEST_PIPELINE_DATA(Frame, int32, "Src.Int Out", 10 + Frame)
1136                                             Вызывает TEST_PIPELINE_DATA(Frame, int32, "Inc.Int Out", 10 + Frame + 1)
1139                                           Если (Test == "NonAsync")
1141                                             Обновляет bIsOK операцией &= с TestTrue(TEXT("Expected speed"), TestHelper->EndTime - TestHelper->StartTime > 4)
1143                                           Иначе
1145                                             Обновляет bIsOK операцией &= с TestTrue(TEXT("Expected speed"), TestHelper->EndTime - TestHelper->StartTime < 3)
1148                                         Иначе
1148                                           Если (Test == "AnimMergeOK")
1150                                             Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 1)
1152                                             Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
1154                                               Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FFrameAnimationData>("Merge.Animation Out"))
1156                                               Если (bIsOK)
1158                                                 Объявляет — FFrameAnimationData FrameAnimationData = TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("Merge.Animation Out");
1160                                                 Если (FrameAnimationData.AnimationData.Num() == 3 && FrameAnimationData.AnimationData.Contains("Control1") && FrameAnimationData.AnimationData.Contains("Control2") && FrameAnimationData.AnimationData.Contains("Control3"))
1165                                                   Обновляет bIsOK операцией &= с TestEqual(TEXT("Control1 value"), FrameAnimationData.AnimationData["Control1"], 1.0f)
1166                                                   Обновляет bIsOK операцией &= с TestEqual(TEXT("Control2 value"), FrameAnimationData.AnimationData["Control2"], 2.5f)
1167                                                   Обновляет bIsOK операцией &= с TestEqual(TEXT("Control3 value"), FrameAnimationData.AnimationData["Control3"], 3.0f)
1169                                                 Иначе
1171                                                   Обновляет bIsOK операцией &= с TestTrue(TEXT("Controls present"), false)
1176                                           Иначе
1176                                             Если (Test == "AnimMergeError")
1178                                               Обновляет bIsOK операцией &= с TestEqual(TEXT("Exit status"), TestHelper->ExitStatus, EPipelineExitStatus::ProcessError)
1179                                               Обновляет bIsOK операцией &= с TestEqual(TEXT("Error node code"), TestHelper->ErrorNodeCode, FAnimationMergeNode::UnknownControlValue)
1180                                               Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 0)
1182                                             Иначе
1182                                               Если (Test == "DepthQuantize")
1184                                                 Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 1)
1186                                                 Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
1188                                                   Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FDepthDataType>("Quantize.Depth Out"))
1190                                                   Если (bIsOK)
1192                                                     Объявляет — FDepthDataType DepthData = TestHelper->PipelineData[Frame]->GetData<FDepthDataType>("Quantize.Depth Out");
1194                                                     Обновляет bIsOK операцией &= с TestEqual(TEXT("Width"), DepthData.Width, 4)
1195                                                     Обновляет bIsOK операцией &= с TestEqual(TEXT("Height"), DepthData.Height, 2)
1196                                                     Обновляет bIsOK операцией &= с TestEqual(TEXT("Size"), DepthData.Data.Num(), DepthData.Width * DepthData.Height)
1198                                                     Если (bIsOK)
1200                                                       Обновляет bIsOK операцией &= с TestEqual(TEXT("Data0"), DepthData.Data[0], 0.0000f)
1201                                                       Обновляет bIsOK операцией &= с TestEqual(TEXT("Data1"), DepthData.Data[1], 0.0000f)
1202                                                       Обновляет bIsOK операцией &= с TestEqual(TEXT("Data2"), DepthData.Data[2], 0.0125f)
1203                                                       Обновляет bIsOK операцией &= с TestEqual(TEXT("Data3"), DepthData.Data[3], 0.0125f)
1204                                                       Обновляет bIsOK операцией &= с TestEqual(TEXT("Data4"), DepthData.Data[4], 2.4875f)
1205                                                       Обновляет bIsOK операцией &= с TestEqual(TEXT("Data5"), DepthData.Data[5], 2.5000f)
1206                                                       Обновляет bIsOK операцией &= с TestEqual(TEXT("Data6"), DepthData.Data[6], 2.5000f)
1207                                                       Обновляет bIsOK операцией &= с TestEqual(TEXT("Data7"), DepthData.Data[7], 0.0000f)
1212                                               Иначе
1212                                                 Если (Test == "DepthResize")
1214                                                   Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 1)
1216                                                   Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
1218                                                     Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FDepthDataType>("Resize.Depth Out"))
1220                                                     Если (bIsOK)
1222                                                       Объявляет — FDepthDataType DepthData = TestHelper->PipelineData[Frame]->GetData<FDepthDataType>("Resize.Depth Out");
1224                                                       Обновляет bIsOK операцией &= с TestEqual(TEXT("Width"), DepthData.Width, 2)
1225                                                       Обновляет bIsOK операцией &= с TestEqual(TEXT("Height"), DepthData.Height, 1)
1226                                                       Обновляет bIsOK операцией &= с TestEqual(TEXT("Size"), DepthData.Data.Num(), DepthData.Width * DepthData.Height)
1228                                                       Если (bIsOK)
1230                                                         Обновляет bIsOK операцией &= с TestEqual(TEXT("Data0"), DepthData.Data[0], (0.0100f + 2.4900f + 2.5000f) / 3)
1231                                                         Обновляет bIsOK операцией &= с TestEqual(TEXT("Data1"), DepthData.Data[1], (0.0125f + 0.0150f + 2.5100f + 2.5200f) / 4)
1236                                                 Иначе
1236                                                   Если (Test == "Cancel")
1238                                                     Обновляет bIsOK операцией &= с TestEqual(TEXT("Exit status"), TestHelper->ExitStatus, EPipelineExitStatus::Aborted)
1239                                                     Обновляет bIsOK операцией &= с TestTrue(TEXT("Frame completed count"), TestHelper->FrameCompleteCount < 10)
1241                                                   Иначе
1243                                                     Обновляет bIsOK операцией &= с TestTrue(TEXT("Known test"), false)
1247         Записывает в TestHelper значение nullptr
1249       Иначе
1251         Обновляет bIsOK операцией &= с TestTrue(TEXT("Known stage"), false)
1255 Возвращает bIsOK
```

<a id="sym-483313"></a>

## UE::MetaHuman::Pipeline::FPipelineTestAdvancedNodes::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Pipeline/PipelineTests.cpp, строка 1258 · function

```
bool UE::MetaHuman::Pipeline::FPipelineTestAdvancedNodes::RunTest(const FString & InTestCommand)
```

AST с фрагментами · строки 1258–2339

```
1260 Объявляет — bool bIsOK = true;
1262 Объявляет — TArray<FString> Tokens;
1263 Вызывает InTestCommand.ParseIntoArray(Tokens, TEXT(" "), true)
1264 Обновляет bIsOK операцией &= с TestEqual<int32>(TEXT("Well formed Parameters"), Tokens.Num(), 3)
1266 Если (bIsOK)
1268   Объявляет — TArray<FString> Params;
1269   Вызывает Tokens[0].ParseIntoArray(Params, TEXT("-"), true)
1270   Объявляет — FString Test = Params[0];
1271   Вызывает Params.RemoveAt(0)
1273   Объявляет — FString Method = Tokens[1];
1274   Объявляет — FString Stage = Tokens[2];
1276   Если (Stage == "Stage1")
1278     Обновляет bIsOK операцией &= с TestInvalid(TEXT("Test helper set"), TestHelper)
1280     Если (bIsOK)
1282       Записывает в TestHelper значение MakeShared<FPipelineTestHelper>()
1284       Объявляет — FString PluginDir = IPluginManager::Get().FindPlugin(TEXT(UE_PLUGIN_NAME))->GetContentDir();
1285       Объявляет — FString TestDataDir = PluginDir + "/TestData/";
1286       Объявляет — FString OutputDir = FPaths::ProjectIntermediateDir() + "/TestOutput";
1288       Если (Test == "Hyprsense")
1290         Объявляет — TSharedPtr<FUEImageLoadNode> Load = TestHelper->Pipeline.MakeNode<FUEImageLoadNode>("Load");
1291         Объявляет — TSharedPtr<FHyprsenseManagedNode> Track = TestHelper->Pipeline.MakeNode<FHyprsenseManagedNode>("Track");
1292         Объявляет — TSharedPtr<FBurnContoursNode> Burn = TestHelper->Pipeline.MakeNode<FBurnContoursNode>("Burn");
1293         Объявляет — TSharedPtr<FUEImageSaveNode> Save = TestHelper->Pipeline.MakeNode<FUEImageSaveNode>("Save");
1295         Записывает в Load->FramePathResolver значение MakeUnique<FFramePathResolver>(TestDataDir + "Color/%04d.png")
1297         Записывает в Save->FilePath значение OutputDir + "/Hyprsense/%04d.png"
1298         Записывает в Save->FrameNumberOffset значение 0
1300         Вызывает TestHelper->Pipeline.MakeConnection(Load, Track)
1301         Вызывает TestHelper->Pipeline.MakeConnection(Track, Burn)
1302         Вызывает TestHelper->Pipeline.MakeConnection(Burn, Save)
1304       Иначе
1304         Если (Test == "HyprsenseSparse")
1306           Объявляет — TSharedPtr<FUEImageLoadNode> Load = TestHelper->Pipeline.MakeNode<FUEImageLoadNode>("Load");
1307           Объявляет — TSharedPtr<FHyprsenseSparseManagedNode> Track = TestHelper->Pipeline.MakeNode<FHyprsenseSparseManagedNode>("Track");
1308           Объявляет — TSharedPtr<FBurnContoursNode> Burn = TestHelper->Pipeline.MakeNode<FBurnContoursNode>("Burn");
1309           Записывает в Burn->Size значение 2
1310           Записывает в Burn->LineWidth значение 1
1311           Объявляет — TSharedPtr<FUEImageSaveNode> Save = TestHelper->Pipeline.MakeNode<FUEImageSaveNode>("Save");
1313           Записывает в Load->FramePathResolver значение MakeUnique<FFramePathResolver>(TestDataDir + "Color/%04d.png")
1315           Записывает в Save->FilePath значение OutputDir + "/HyprsenseSparse/%04d.png"
1316           Записывает в Save->FrameNumberOffset значение 0
1318           Вызывает TestHelper->Pipeline.MakeConnection(Load, Track)
1319           Вызывает TestHelper->Pipeline.MakeConnection(Track, Burn)
1320           Вызывает TestHelper->Pipeline.MakeConnection(Burn, Save)
1322         Иначе
1322           Если (Test == "DepthMapDiagnostics")
1325             Объявляет — TSharedPtr<FUEImageLoadNode> Load = TestHelper->Pipeline.MakeNode<FUEImageLoadNode>("Load");
1326             Объявляет — TSharedPtr<FHyprsenseSparseManagedNode> Track = TestHelper->Pipeline.MakeNode<FHyprsenseSparseManagedNode>("Track");
1327             Объявляет — TSharedPtr<FDepthLoadNode> Depth = TestHelper->Pipeline.MakeNode<FDepthLoadNode>("Depth");
1329             Записывает в Load->FramePathResolver значение MakeUnique<FFramePathResolver>(TestDataDir + "HMC/Bot/%04d.png")
1330             Записывает в Depth->FramePathResolver значение MakeUnique<FFramePathResolver>(TestDataDir + "HMC/Depth/%04d.exr")
1332             Объявляет — TSharedPtr<FDepthMapDiagnosticsNode> Diagnostics = TestHelper->Pipeline.MakeNode<FDepthMapDiagnosticsNode>("Diagnostics");
1334             Вызывает TestHelper->Pipeline.MakeConnection(Load, Track)
1335             Вызывает TestHelper->Pipeline.MakeConnection(Depth, Diagnostics)
1336             Вызывает TestHelper->Pipeline.MakeConnection(Track, Diagnostics)
1338             Вызывает Diagnostics->Calibrations.SetNum(2)
1339             Записывает в Diagnostics->Calibrations[0] значение TestHelper->BotCamera
1340             Записывает в Diagnostics->Calibrations[0].CameraId значение "color"
1341             Записывает в Diagnostics->Calibrations[0].Transform значение FMatrix::Identity
1343             Записывает в Diagnostics->Calibrations[1] значение Diagnostics->Calibrations[0]
1344             Записывает в Diagnostics->Calibrations[1].CameraId значение "depth"
1345             Записывает в Diagnostics->Calibrations[1].CameraType значение FCameraCalibration::Depth
1346             Записывает в Diagnostics->Calibrations[1].ImageSize значение FVector2D(832.0, 488.0)
1347             Записывает в Diagnostics->Calibrations[1].FocalLength значение FVector2D(1495.0434570312500, 1495.0434570312500)
1348             Записывает в Diagnostics->Calibrations[1].PrincipalPoint значение FVector2D(468.8218994140625, 247.99615478515625)
1350             Записывает в Diagnostics->Camera значение "color"
1352           Иначе
1352             Если (Test == "RealtimeMono")
1354               Объявляет — TSharedPtr<FUEImageLoadNode> Load = TestHelper->Pipeline.MakeNode<FUEImageLoadNode>("Load");
1355               Объявляет — TSharedPtr<FNeutralFrameNode> NeutralFrame = TestHelper->Pipeline.MakeNode<FNeutralFrameNode>("Neutral Frame");
1356               Объявляет — TSharedPtr<FHyprsenseRealtimeNode> Realtime = TestHelper->Pipeline.MakeNode<FHyprsenseRealtimeNode>("Realtime");
1357               Вызывает check(Params.Num() == 3)
1359               Записывает в Load->FramePathResolver значение MakeUnique<FFramePathResolver>(TestDataDir + "Color/%04d.png")
1361               Если (Params[0] == "None")
1363                 Вызывает Realtime->SetDebugImage(EHyprsenseRealtimeNodeDebugImage::None)
1365               Иначе
1365                 Если (Params[0] == "Input")
1367                   Вызывает Realtime->SetDebugImage(EHyprsenseRealtimeNodeDebugImage::Input)
1369                 Иначе
1369                   Если (Params[0] == "FaceDetect")
1371                     Вызывает Realtime->SetDebugImage(EHyprsenseRealtimeNodeDebugImage::FaceDetect)
1373                   Иначе
1373                     Если (Params[0] == "Headpose")
1375                       Вызывает Realtime->SetDebugImage(EHyprsenseRealtimeNodeDebugImage::Headpose)
1377                     Иначе
1377                       Если (Params[0] == "Trackers")
1379                         Вызывает Realtime->SetDebugImage(EHyprsenseRealtimeNodeDebugImage::Trackers)
1381                       Иначе
1381                         Если (Params[0] == "Solver")
1383                           Вызывает Realtime->SetDebugImage(EHyprsenseRealtimeNodeDebugImage::Solver)
1385                         Иначе
1387                           Вызывает check(false)
1390               Объявляет — FMonocularAnimationPipelineModels MonocularAnimationPipelineModels;
1391               Записывает в MonocularAnimationPipelineModels.NNEBackend значение Params[1]
1393               Если (Params[2] == "Default")
1395                 Вызывает MonocularAnimationPipelineModels.SetModelConfiguration(EHyprsenseRealtimeNodeModelConfiguration::Default)
1397               Иначе
1397                 Если (Params[2] == "StereoHMC")
1399                   Вызывает MonocularAnimationPipelineModels.SetModelConfiguration(EHyprsenseRealtimeNodeModelConfiguration::StereoHMC)
1401                 Иначе
1403                   Вызывает check(false)
1406               Вызывает Realtime->SetModels(MonocularAnimationPipelineModels)
1407               Вызывает Realtime->LoadModels()
1409               Вызывает TestHelper->Pipeline.MakeConnection(Load, NeutralFrame)
1410               Вызывает TestHelper->Pipeline.MakeConnection(NeutralFrame, Realtime)
1412               Если (Params[0] != "None")
1414                 Объявляет — TSharedPtr<FUEImageSaveNode> Save = TestHelper->Pipeline.MakeNode<FUEImageSaveNode>("Save");
1416                 Записывает в Save->FilePath значение OutputDir + "/Realtime/" + Params[0] + "/" + Params[1] + "/%04d.png"
1417                 Записывает в Save->FrameNumberOffset значение 0
1419                 Вызывает TestHelper->Pipeline.MakeConnection(Realtime, Save)
1422             Иначе
1422               Если (Test == "RealtimeMonoSmoothing")
1424                 Объявляет — TSharedPtr<FAnimSrcNode> Src = TestHelper->Pipeline.MakeNode<FAnimSrcNode>("Src");
1426                 Объявляет — TMap<FString, float> ZeroValue;
1427                 Вызывает ZeroValue.Add("Control1", 0)
1428                 Вызывает ZeroValue.Add("Control2", 0)
1429                 Вызывает ZeroValue.Add("Control3", 0)
1430                 Вызывает ZeroValue.Add("Control4", 0)
1431                 Вызывает ZeroValue.Add("Control5", 0)
1433                 Объявляет — TMap<FString, float> OneValue;
1434                 Вызывает OneValue.Add("Control1", 1)
1435                 Вызывает OneValue.Add("Control2", 1)
1436                 Вызывает OneValue.Add("Control3", 1)
1437                 Вызывает OneValue.Add("Control4", 1)
1438                 Вызывает OneValue.Add("Control5", 1)
1440                 Записывает в Src->NumberOfFrames значение 12
1441                 Цикл — for (int32 Frame = 0; Frame < Src->NumberOfFrames; ++Frame)
1443                   Если ((Frame / 2) % 2 == 0)
1445                     Вызывает Src->AnimationDataPerFrame.Add(OneValue)
1447                   Иначе
1449                     Вызывает Src->AnimationDataPerFrame.Add(ZeroValue)
1453                 Объявляет — TSharedPtr<FHyprsenseRealtimeSmoothingNode> Smoothing = TestHelper->Pipeline.MakeNode<FHyprsenseRealtimeSmoothingNode>("Smoothing");
1454                 Вызывает Smoothing->Parameters.Add(FName("Control1"), { EMetaHumanRealtimeSmoothingParamMethod::RollingAverage, 1 })
1455                 Вызывает Smoothing->Parameters.Add(FName("Control2"), { EMetaHumanRealtimeSmoothingParamMethod::RollingAverage, 2 })
1456                 Вызывает Smoothing->Parameters.Add(FName("Control3"), { EMetaHumanRealtimeSmoothingParamMethod::RollingAverage, 3 })
1457                 Вызывает Smoothing->Parameters.Add(FName("Control4"), { EMetaHumanRealtimeSmoothingParamMethod::RollingAverage, 4 })
1459                 Вызывает TestHelper->Pipeline.MakeConnection(Src, Smoothing)
1461               Иначе
1461                 Если (Test == "Audio")
1463                   Объявляет — USoundWave* SoundWave = LoadObject<USoundWave>(nullptr, TEXT("/MetaHuman/TestData/Audio/I_Am_MetaHuman.I_Am_MetaHuman"));
1464                   Вызывает check(SoundWave)
1466                   Объявляет — TSharedPtr<FAudioLoadNode> Load = TestHelper->Pipeline.MakeNode<FAudioLoadNode>("Load");
1467                   Вызывает Load->Load(SoundWave)
1468                   Записывает в Load->FrameRate значение 30
1470                   Объявляет — TSharedPtr<FAudioConvertNode> Convert = TestHelper->Pipeline.MakeNode<FAudioConvertNode>("Convert");
1471                   Записывает в Convert->NumChannels значение 1
1472                   Записывает в Convert->SampleRate значение 22050
1474                   Объявляет — TSharedPtr<FAudioSaveNode> Save = TestHelper->Pipeline.MakeNode<FAudioSaveNode>("Save");
1475                   Записывает в Save->FilePath значение OutputDir + "/Audio/test.wav"
1477                   Вызывает TestHelper->Pipeline.MakeConnection(Load, Convert)
1478                   Вызывает TestHelper->Pipeline.MakeConnection(Convert, Save)
1480                 Иначе
1480                   Если (Test == "RealtimeAudio")
1482                     Объявляет — USoundWave* SoundWave = LoadObject<USoundWave>(nullptr, TEXT("/MetaHuman/TestData/Audio/I_Am_MetaHuman.I_Am_MetaHuman"));
1483                     Вызывает check(SoundWave)
1485                     Объявляет — TSharedPtr<FAudioLoadNode> Load = TestHelper->Pipeline.MakeNode<FAudioLoadNode>("Load");
1486                     Вызывает Load->Load(SoundWave)
1487                     Записывает в Load->FrameRate значение 30
1489                     Объявляет — TSharedPtr<FAudioConvertNode> Convert = TestHelper->Pipeline.MakeNode<FAudioConvertNode>("Convert");
1490                     Записывает в Convert->NumChannels значение 1
1491                     Записывает в Convert->SampleRate значение 16000
1493                     Объявляет — TSharedPtr<FRealtimeSpeechToAnimNode> Realtime = TestHelper->Pipeline.MakeNode<FRealtimeSpeechToAnimNode>("Realtime");
1494                     Вызывает Realtime->SetNNEBackend(Params[0])
1495                     Вызывает Realtime->LoadModels()
1497                     Вызывает TestHelper->Pipeline.MakeConnection(Load, Convert)
1498                     Вызывает TestHelper->Pipeline.MakeConnection(Convert, Realtime)
1500                   Иначе
1500                     Если (Test == "HyprsenseCompareColor")
1502                       Объявляет — TSharedPtr<FUEImageLoadNode> Load = TestHelper->Pipeline.MakeNode<FUEImageLoadNode>("Load");
1503                       Объявляет — TSharedPtr<FHyprsenseManagedNode> Track = TestHelper->Pipeline.MakeNode<FHyprsenseManagedNode>("Track");
1504                       Записывает в Track->bAddSparseTrackerResultsToOutput значение false
1505                       Объявляет — TSharedPtr<FHyprsenseTestNode> Compare = TestHelper->Pipeline.MakeNode<FHyprsenseTestNode>("Compare");
1507                       Записывает в Load->FramePathResolver значение MakeUnique<FFramePathResolver>(TestDataDir + "Color/%04d.png")
1509                       Записывает в Compare->InJsonFilePath значение TestDataDir + "Tracking/ColorCurves.json"
1510                       Записывает в Compare->OutJsonFilePath значение OutputDir + "/HyprsenseCompare/UnrealDiff_Color.json"
1512                       Вызывает TestHelper->Pipeline.MakeConnection(Load, Track)
1513                       Вызывает TestHelper->Pipeline.MakeConnection(Track, Compare)
1515                     Иначе
1515                       Если (Test == "HyprsenseCompareHMC")
1517                         Объявляет — TSharedPtr<FUEImageLoadNode> Load = TestHelper->Pipeline.MakeNode<FUEImageLoadNode>("Load");
1518                         Объявляет — TSharedPtr<FHyprsenseManagedNode> Track = TestHelper->Pipeline.MakeNode<FHyprsenseManagedNode>("Track");
1519                         Записывает в Track->bAddSparseTrackerResultsToOutput значение false
1520                         Объявляет — TSharedPtr<FHyprsenseTestNode> Compare = TestHelper->Pipeline.MakeNode<FHyprsenseTestNode>("Compare");
1522                         Записывает в Load->FramePathResolver значение MakeUnique<FFramePathResolver>(TestDataDir + "HMC/Bot/%04d.png")
1524                         Записывает в Compare->InJsonFilePath значение TestDataDir + "/Tracking/HMCBotCurves.json"
1525                         Записывает в Compare->OutJsonFilePath значение OutputDir + "/HyprsenseCompare/UnrealDiff_HMC.json"
1527                         Вызывает TestHelper->Pipeline.MakeConnection(Load, Track)
1528                         Вызывает TestHelper->Pipeline.MakeConnection(Track, Compare)
1530                       Иначе
1530                         Если (Test == "Depth")
1532                           Объявляет — TSharedPtr<FDepthLoadNode> Load = TestHelper->Pipeline.MakeNode<FDepthLoadNode>("Load");
1533                           Объявляет — TSharedPtr<FDepthToUEImageNode> Convert = TestHelper->Pipeline.MakeNode<FDepthToUEImageNode>("Convert");
1534                           Объявляет — TSharedPtr<FUEImageSaveNode> Save = TestHelper->Pipeline.MakeNode<FUEImageSaveNode>("Save");
1536                           Записывает в Load->FramePathResolver значение MakeUnique<FFramePathResolver>(TestDataDir + "HMC/Depth/%04d.exr")
1538                           Записывает в Convert->Min значение 20
1539                           Записывает в Convert->Max значение 30
1541                           Записывает в Save->FilePath значение OutputDir + "/Depth/%04d.png"
1543                           Вызывает TestHelper->Pipeline.MakeConnection(Load, Convert)
1544                           Вызывает TestHelper->Pipeline.MakeConnection(Convert, Save)
1546                         Иначе
1546                           Если (Test == "DepthGenerate")
1548                             Объявляет — TSharedPtr<FUEImageLoadNode> Load0 = TestHelper->Pipeline.MakeNode<FUEImageLoadNode>("Load0");
1549                             Объявляет — TSharedPtr<FUEImageLoadNode> Load1 = TestHelper->Pipeline.MakeNode<FUEImageLoadNode>("Load1");
1550                             Объявляет — TSharedPtr<FDepthGenerateNode> GenerateDepth = TestHelper->Pipeline.MakeNode<FDepthGenerateNode>("GenerateDepth");
1551                             Записывает в GenerateDepth->DistanceRange значение TRange<float>{ 10.0f, 25.0f }
1552                             Объявляет — TSharedPtr<FDepthSaveNode> Save = TestHelper->Pipeline.MakeNode<FDepthSaveNode>("Save");
1554                             Записывает в Load0->FramePathResolver значение MakeUnique<FFramePathResolver>(TestDataDir + "HMC/Bot/%04d.png")
1555                             Записывает в Load1->FramePathResolver значение MakeUnique<FFramePathResolver>(TestDataDir + "HMC/Top/%04d.png")
1557                             Вызывает GenerateDepth->Calibrations.SetNum(2)
1558                             Записывает в GenerateDepth->Calibrations[0] значение TestHelper->BotCamera
1559                             Записывает в GenerateDepth->Calibrations[1] значение TestHelper->TopCamera
1561                             Записывает в Save->FilePath значение OutputDir + "/DepthGenerate/%04d.exr"
1563                             Вызывает TestHelper->Pipeline.MakeConnection(Load0, GenerateDepth, 0, 0)
1564                             Вызывает TestHelper->Pipeline.MakeConnection(Load1, GenerateDepth, 0, 1)
1565                             Вызывает TestHelper->Pipeline.MakeConnection(GenerateDepth, Save)
1567                           Иначе
1567                             Если (Test == "FaceTrackerMonoPass1")
1569                               Объявляет — FString InputDir = FPaths::ProjectContentDir() + "/TestInput";
1571                               Объявляет — UMetaHumanConfig *DeviceConfig = LoadObject<UMetaHumanConfig>(GetTransientPackage(), TEXT("/" UE_PLUGIN_NAME "/Solver/iphone12.iphone12"));
1572                               Вызывает check(DeviceConfig)
1574                               Объявляет — UMetaHumanConfig* PredictiveSolverConfig = LoadObject<UMetaHumanConfig>(GetTransientPackage(), TEXT("/MetaHumanDepthProcessing/Solver/GenericPredictiveSolver.GenericPredictiveSolver"));
1575                               Вызывает check(PredictiveSolverConfig)
1577                               Объявляет — TSharedPtr<FUEImageLoadNode> Color = TestHelper->Pipeline.MakeNode<FUEImageLoadNode>("Image");
1578                               Объявляет — TSharedPtr<FUEImageToUEGrayImageNode> Gray = TestHelper->Pipeline.MakeNode<FUEImageToUEGrayImageNode>("Gray");
1579                               Объявляет — TSharedPtr<FHyprsenseManagedNode> Track = TestHelper->Pipeline.MakeNode<FHyprsenseManagedNode>("Track");
1580                               Объявляет — TSharedPtr<FFlowNode> Flow = TestHelper->Pipeline.MakeNode<FFlowNode>("Flow");
1581                               Записывает в Flow->SolverConfigData значение DeviceConfig->GetSolverConfigData()
1583                               Объявляет — TSharedPtr<FDepthLoadNode> Depth = TestHelper->Pipeline.MakeNode<FDepthLoadNode>("Depth");
1584                               Записывает в TestHelper->NLS значение TestHelper->Pipeline.MakeNode<FFaceTrackerIPhoneManagedNode>("NLS")
1585                               Записывает в TestHelper->NLS->SolverTemplateData значение DeviceConfig->GetSolverTemplateData()
1586                               Записывает в TestHelper->NLS->SolverConfigData значение Flow->SolverConfigData
1587                               Записывает в TestHelper->NLS->SolverPCAFromDNAData значение DeviceConfig->GetSolverPCAFromDNAData()
1588                               Записывает в TestHelper->NLS->PredictiveSolverGlobalTeethTrainingData значение PredictiveSolverConfig->GetPredictiveGlobalTeethTrainingData()
1589                               Записывает в TestHelper->NLS->PredictiveSolverTrainingData значение PredictiveSolverConfig->GetPredictiveTrainingData()
1591                               Вызывает TestHelper->NLS->Calibrations.SetNum(2)
1593                               Записывает в Color->FramePathResolver значение MakeUnique<FFramePathResolver>(TestDataDir + "HMC/Bot_Color/%04d.png")
1594                               Записывает в Depth->FramePathResolver значение MakeUnique<FFramePathResolver>(TestDataDir + "HMC/Depth/%04d.exr")
1595                               Записывает в TestHelper->NLS->DNAFile значение FMetaHumanCommonDataUtils::GetFaceDNAFilesystemPath()
1596                               Вызывает FFileHelper::LoadFileToArray(TestHelper->NLS->BrowJSONData, *(PluginDir / "IdentityTemplate/Face_Archetype_Brows.json"))
1598                               Записывает в TestHelper->NLS->Calibrations[0] значение TestHelper->BotCamera
1599                               Записывает в TestHelper->NLS->Calibrations[0].CameraId значение "color"
1601                               Записывает в TestHelper->NLS->Calibrations[1] значение TestHelper->NLS->Calibrations[0]
1602                               Записывает в TestHelper->NLS->Calibrations[1].CameraId значение "depth"
1603                               Записывает в TestHelper->NLS->Calibrations[1].CameraType значение FCameraCalibration::Depth
1604                               Записывает в TestHelper->NLS->Calibrations[1].ImageSize значение FVector2D(832.0, 488.0)
1605                               Записывает в TestHelper->NLS->Calibrations[1].PrincipalPoint значение FVector2D(363.17810058593750, 247.99615478515625)
1606                               Записывает в TestHelper->NLS->Calibrations[1].FocalLength значение FVector2D(1495.0434570312500, 1495.0434570312500)
1608                               Записывает в TestHelper->NLS->Camera значение TestHelper->NLS->Calibrations[0].CameraId
1610                               Записывает в TestHelper->NLS->NumberOfFrames значение 10
1611                               Записывает в TestHelper->NLS->bSkipPredictiveSolver значение true
1613                               Записывает в Flow->Calibrations значение TestHelper->NLS->Calibrations
1614                               Записывает в Flow->Camera значение TestHelper->NLS->Camera
1616                               Вызывает TestHelper->Pipeline.MakeConnection(Color, Gray)
1617                               Вызывает TestHelper->Pipeline.MakeConnection(Gray, Track)
1618                               Вызывает TestHelper->Pipeline.MakeConnection(Color, Flow)
1619                               Вызывает TestHelper->Pipeline.MakeConnection(Flow, TestHelper->NLS)
1620                               Вызывает TestHelper->Pipeline.MakeConnection(Track, TestHelper->NLS)
1621                               Вызывает TestHelper->Pipeline.MakeConnection(Depth, TestHelper->NLS)
1623                             Иначе
1623                               Если (Test == "FaceTrackerMonoPass2")
1625                                 Объявляет — UMetaHumanConfig* DeviceConfig = LoadObject<UMetaHumanConfig>(GetTransientPackage(), TEXT("/" UE_PLUGIN_NAME "/Solver/iphone12.iphone12"));
1626                                 Вызывает check(DeviceConfig)
1628                                 Объявляет — TSharedPtr<FFaceTrackerPostProcessingManagedNode> PostProcessing = TestHelper->Pipeline.MakeNode<FFaceTrackerPostProcessingManagedNode>("PostProcessing");
1630                                 Записывает в PostProcessing->TemplateData значение DeviceConfig->GetSolverTemplateData()
1631                                 Записывает в PostProcessing->ConfigData значение DeviceConfig->GetSolverConfigData()
1632                                 Записывает в PostProcessing->DefinitionsData значение DeviceConfig->GetSolverDefinitionsData()
1633                                 Записывает в PostProcessing->HierarchicalDefinitionsData значение DeviceConfig->GetSolverHierarchicalDefinitionsData()
1634                                 Записывает в PostProcessing->HierarchicalDefinitionsPlusChinCompressData значение DeviceConfig->GetSolverHierarchicalDefinitionsPlusChinCompressData()
1636                                 Записывает в PostProcessing->PredictiveWithoutTeethSolver значение PredictiveWithoutTeethSolver
1637                                 Записывает в PostProcessing->TrackingData значение TrackingData
1638                                 Записывает в PostProcessing->FrameData значение FrameData
1640                                 Записывает в PostProcessing->DNAFile значение FMetaHumanCommonDataUtils::GetFaceDNAFilesystemPath()
1641                                 Вызывает PostProcessing->Calibrations.SetNum(2)
1643                                 Записывает в PostProcessing->Calibrations[0] значение TestHelper->BotCamera
1644                                 Записывает в PostProcessing->Calibrations[0].CameraId значение "color"
1646                                 Записывает в PostProcessing->Calibrations[1] значение PostProcessing->Calibrations[0]
1647                                 Записывает в PostProcessing->Calibrations[1].CameraId значение "depth"
1648                                 Записывает в PostProcessing->Calibrations[1].CameraType значение FCameraCalibration::Depth
1649                                 Записывает в PostProcessing->Calibrations[1].ImageSize значение FVector2D(832.0, 488.0)
1650                                 Записывает в PostProcessing->Calibrations[1].PrincipalPoint значение FVector2D(363.17810058593750, 247.99615478515625)
1651                                 Записывает в PostProcessing->Calibrations[1].FocalLength значение FVector2D(1495.0434570312500, 1495.0434570312500)
1653                                 Записывает в PostProcessing->Camera значение PostProcessing->Calibrations[0].CameraId
1655                                 Записывает в TestHelper->StartFrame значение 0
1656                                 Записывает в TestHelper->EndFrame значение 10
1658                               Иначе
1658                                 Если (Test == "FaceTrackerMonoPass3")
1660                                   Объявляет — UMetaHumanConfig* DeviceConfig = LoadObject<UMetaHumanConfig>(GetTransientPackage(), TEXT("/" UE_PLUGIN_NAME "/Solver/iphone12.iphone12"));
1661                                   Вызывает check(DeviceConfig)
1663                                   Объявляет — TSharedPtr<FFaceTrackerPostProcessingFilterManagedNode> PostProcessingFilter = TestHelper->Pipeline.MakeNode<FFaceTrackerPostProcessingFilterManagedNode>("PostProcessingFilter");
1665                                   Записывает в PostProcessingFilter->TemplateData значение DeviceConfig->GetSolverTemplateData()
1666                                   Записывает в PostProcessingFilter->ConfigData значение DeviceConfig->GetSolverConfigData()
1667                                   Записывает в PostProcessingFilter->DefinitionsData значение DeviceConfig->GetSolverDefinitionsData()
1668                                   Записывает в PostProcessingFilter->HierarchicalDefinitionsData значение DeviceConfig->GetSolverHierarchicalDefinitionsData()
1669                                   Записывает в PostProcessingFilter->HierarchicalDefinitionsPlusChinCompressData значение DeviceConfig->GetSolverHierarchicalDefinitionsPlusChinCompressData()
1671                                   Записывает в PostProcessingFilter->FrameData значение FrameData
1673                                   Записывает в PostProcessingFilter->DNAFile значение FMetaHumanCommonDataUtils::GetFaceDNAFilesystemPath()
1675                                   Записывает в TestHelper->StartFrame значение 0
1676                                   Записывает в TestHelper->EndFrame значение 10
1678                                 Иначе
1678                                   Если (Test == "Grayscale")
1680                                     Объявляет — TSharedPtr<FUEImageLoadNode> Load = TestHelper->Pipeline.MakeNode<FUEImageLoadNode>("Load");
1681                                     Объявляет — TSharedPtr<FUEImageToUEGrayImageNode> Color2Gray = TestHelper->Pipeline.MakeNode<FUEImageToUEGrayImageNode>("Color2Gray");
1682                                     Объявляет — TSharedPtr<FUEGrayImageToUEImageNode> Gray2Color = TestHelper->Pipeline.MakeNode<FUEGrayImageToUEImageNode>("Gray2Color");
1683                                     Объявляет — TSharedPtr<FUEImageSaveNode> Save = TestHelper->Pipeline.MakeNode<FUEImageSaveNode>("Save");
1685                                     Записывает в Load->FramePathResolver значение MakeUnique<FFramePathResolver>(TestDataDir + "Color/%04d.png")
1687                                     Записывает в Save->FilePath значение OutputDir + "/Grayscale/%04d.png"
1689                                     Вызывает TestHelper->Pipeline.MakeConnection(Load, Color2Gray)
1690                                     Вызывает TestHelper->Pipeline.MakeConnection(Color2Gray, Gray2Color)
1691                                     Вызывает TestHelper->Pipeline.MakeConnection(Gray2Color, Save)
1693                                   Иначе
1693                                     Если (Test == "Crop")
1695                                       Объявляет — TSharedPtr<FUEImageLoadNode> Load = TestHelper->Pipeline.MakeNode<FUEImageLoadNode>("Load");
1696                                       Объявляет — TSharedPtr<FUEImageCropNode> Crop = TestHelper->Pipeline.MakeNode<FUEImageCropNode>("Crop");
1697                                       Объявляет — TSharedPtr<FUEImageSaveNode> Save = TestHelper->Pipeline.MakeNode<FUEImageSaveNode>("Save");
1699                                       Записывает в Load->FramePathResolver значение MakeUnique<FFramePathResolver>(TestDataDir + "HMC/Bot/%04d.png")
1701                                       Записывает в Crop->X значение 100
1702                                       Записывает в Crop->Y значение 200
1703                                       Записывает в Crop->Width значение 300
1704                                       Записывает в Crop->Height значение 400
1706                                       Записывает в Save->FilePath значение OutputDir + "/Crop/%04d.png"
1708                                       Вызывает TestHelper->Pipeline.MakeConnection(Load, Crop)
1709                                       Вызывает TestHelper->Pipeline.MakeConnection(Crop, Save)
1711                                     Иначе
1711                                       Если (Test == "Composite")
1713                                         Объявляет — TSharedPtr<FUEImageLoadNode> Load = TestHelper->Pipeline.MakeNode<FUEImageLoadNode>("Load");
1714                                         Объявляет — TSharedPtr<FUEImageCropNode> Crop = TestHelper->Pipeline.MakeNode<FUEImageCropNode>("Crop");
1715                                         Объявляет — TSharedPtr<FUEImageCompositeNode> Composite = TestHelper->Pipeline.MakeNode<FUEImageCompositeNode>("Composite");
1716                                         Объявляет — TSharedPtr<FUEImageSaveNode> Save = TestHelper->Pipeline.MakeNode<FUEImageSaveNode>("Save");
1718                                         Записывает в Load->FramePathResolver значение MakeUnique<FFramePathResolver>(TestDataDir + "HMC/Bot/%04d.png")
1720                                         Записывает в Crop->X значение 100
1721                                         Записывает в Crop->Y значение 200
1722                                         Записывает в Crop->Width значение 300
1723                                         Записывает в Crop->Height значение 400
1725                                         Записывает в Save->FilePath значение OutputDir + "/Composite/%04d.png"
1727                                         Вызывает TestHelper->Pipeline.MakeConnection(Load, Crop)
1728                                         Вызывает TestHelper->Pipeline.MakeConnection(Load, Composite, 0, 0)
1729                                         Вызывает TestHelper->Pipeline.MakeConnection(Crop, Composite, 0, 1)
1730                                         Вызывает TestHelper->Pipeline.MakeConnection(Composite, Save)
1732                                       Иначе
1732                                         Если (Test == "Rotate")
1734                                           Объявляет — TSharedPtr<FUEImageLoadNode> Load = TestHelper->Pipeline.MakeNode<FUEImageLoadNode>("Load");
1735                                           Объявляет — TSharedPtr<FUEImageRotateNode> Rotate0_1 = TestHelper->Pipeline.MakeNode<FUEImageRotateNode>("Rotate0_1");
1736                                           Объявляет — TSharedPtr<FUEImageRotateNode> Rotate90_1 = TestHelper->Pipeline.MakeNode<FUEImageRotateNode>("Rotate90_1");
1737                                           Объявляет — TSharedPtr<FUEImageRotateNode> Rotate90_2 = TestHelper->Pipeline.MakeNode<FUEImageRotateNode>("Rotate90_2");
1738                                           Объявляет — TSharedPtr<FUEImageRotateNode> Rotate90_3 = TestHelper->Pipeline.MakeNode<FUEImageRotateNode>("Rotate90_3");
1739                                           Объявляет — TSharedPtr<FUEImageRotateNode> Rotate90_4 = TestHelper->Pipeline.MakeNode<FUEImageRotateNode>("Rotate90_4");
1740                                           Объявляет — TSharedPtr<FUEImageRotateNode> Rotate180_1 = TestHelper->Pipeline.MakeNode<FUEImageRotateNode>("Rotate180_1");
1741                                           Объявляет — TSharedPtr<FUEImageRotateNode> Rotate180_2 = TestHelper->Pipeline.MakeNode<FUEImageRotateNode>("Rotate180_2");
1742                                           Объявляет — TSharedPtr<FUEImageRotateNode> Rotate270_1 = TestHelper->Pipeline.MakeNode<FUEImageRotateNode>("Rotate270_1");
1743                                           Объявляет — TSharedPtr<FUEImageRotateNode> Rotate270_2 = TestHelper->Pipeline.MakeNode<FUEImageRotateNode>("Rotate270_2");
1744                                           Объявляет — TSharedPtr<FUEImageRotateNode> Rotate270_3 = TestHelper->Pipeline.MakeNode<FUEImageRotateNode>("Rotate270_3");
1745                                           Объявляет — TSharedPtr<FUEImageRotateNode> Rotate270_4 = TestHelper->Pipeline.MakeNode<FUEImageRotateNode>("Rotate270_4");
1746                                           Объявляет — TSharedPtr<FUEImageSaveNode> Save0 = TestHelper->Pipeline.MakeNode<FUEImageSaveNode>("Save0");
1747                                           Объявляет — TSharedPtr<FUEImageSaveNode> Save90 = TestHelper->Pipeline.MakeNode<FUEImageSaveNode>("Save90");
1748                                           Объявляет — TSharedPtr<FUEImageSaveNode> Save180 = TestHelper->Pipeline.MakeNode<FUEImageSaveNode>("Save180");
1749                                           Объявляет — TSharedPtr<FUEImageSaveNode> Save270 = TestHelper->Pipeline.MakeNode<FUEImageSaveNode>("Save270");
1751                                           Объявляет — constexpr int32 FrameNumberOffset = 99;
1752                                           Объявляет — FFrameNumberTransformer FrameNumberTransformer(FrameNumberOffset);
1753                                           Записывает в Load->FramePathResolver значение MakeUnique<FFramePathResolver>(TestDataDir + "/Color/%04d.png", MoveTemp(FrameNumberTransformer))
1755                                           Вызывает Rotate0_1->SetAngle(0)
1757                                           Вызывает Rotate90_1->SetAngle(90)
1758                                           Вызывает Rotate90_2->SetAngle(90)
1759                                           Вызывает Rotate90_3->SetAngle(90)
1760                                           Вызывает Rotate90_4->SetAngle(90)
1762                                           Вызывает Rotate180_1->SetAngle(180)
1763                                           Вызывает Rotate180_2->SetAngle(180)
1765                                           Вызывает Rotate270_1->SetAngle(270)
1766                                           Вызывает Rotate270_2->SetAngle(270)
1767                                           Вызывает Rotate270_3->SetAngle(270)
1768                                           Вызывает Rotate270_4->SetAngle(270)
1770                                           Записывает в Save0->FilePath значение OutputDir + "/Rotate/0-%04d.png"
1771                                           Записывает в Save90->FilePath значение OutputDir + "/Rotate/90-%04d.png"
1772                                           Записывает в Save180->FilePath значение OutputDir + "/Rotate/180-%04d.png"
1773                                           Записывает в Save270->FilePath значение OutputDir + "/Rotate/270-%04d.png"
1775                                           Вызывает TestHelper->Pipeline.MakeConnection(Load, Rotate0_1)
1777                                           Вызывает TestHelper->Pipeline.MakeConnection(Load, Rotate90_1)
1778                                           Вызывает TestHelper->Pipeline.MakeConnection(Rotate90_1, Rotate90_2)
1779                                           Вызывает TestHelper->Pipeline.MakeConnection(Rotate90_2, Rotate90_3)
1780                                           Вызывает TestHelper->Pipeline.MakeConnection(Rotate90_3, Rotate90_4)
1782                                           Вызывает TestHelper->Pipeline.MakeConnection(Load, Rotate180_1)
1783                                           Вызывает TestHelper->Pipeline.MakeConnection(Rotate180_1, Rotate180_2)
1785                                           Вызывает TestHelper->Pipeline.MakeConnection(Load, Rotate270_1)
1786                                           Вызывает TestHelper->Pipeline.MakeConnection(Rotate270_1, Rotate270_2)
1787                                           Вызывает TestHelper->Pipeline.MakeConnection(Rotate270_2, Rotate270_3)
1788                                           Вызывает TestHelper->Pipeline.MakeConnection(Rotate270_3, Rotate270_4)
1790                                           Вызывает TestHelper->Pipeline.MakeConnection(Rotate0_1, Save0)
1791                                           Вызывает TestHelper->Pipeline.MakeConnection(Rotate90_1, Save90)
1792                                           Вызывает TestHelper->Pipeline.MakeConnection(Rotate180_1, Save180)
1793                                           Вызывает TestHelper->Pipeline.MakeConnection(Rotate270_1, Save270)
1795                                         Иначе
1795                                           Если (Test == "JsonTracker")
1797                                             Объявляет — TSharedPtr<FUEImageLoadNode> Load = TestHelper->Pipeline.MakeNode<FUEImageLoadNode>("Load");
1798                                             Объявляет — TSharedPtr<FJsonTrackerNode> Track = TestHelper->Pipeline.MakeNode<FJsonTrackerNode>("Track");
1799                                             Объявляет — TSharedPtr<FBurnContoursNode> Burn = TestHelper->Pipeline.MakeNode<FBurnContoursNode>("Burn");
1800                                             Объявляет — TSharedPtr<FUEImageSaveNode> Save = TestHelper->Pipeline.MakeNode<FUEImageSaveNode>("Save");
1802                                             Записывает в Load->FramePathResolver значение MakeUnique<FFramePathResolver>(TestDataDir + "Color/%04d.png")
1804                                             Записывает в Track->JsonFile значение TestDataDir + "Tracking/ColorCurves.json"
1806                                             Записывает в Save->FilePath значение OutputDir + "/Json/%04d.png"
1808                                             Вызывает TestHelper->Pipeline.MakeConnection(Load, Track)
1809                                             Вызывает TestHelper->Pipeline.MakeConnection(Track, Burn)
1810                                             Вызывает TestHelper->Pipeline.MakeConnection(Burn, Save)
1812                                           Иначе
1814                                             Обновляет bIsOK операцией &= с TestTrue(TEXT("Known test"), false)
1817       Если (bIsOK)
1819         Если (Method == "PushSync")
1821           Вызывает TestHelper->Run(EPipelineMode::PushSync)
1823         Иначе
1823           Если (Method == "PushAsync")
1825             Вызывает TestHelper->Run(EPipelineMode::PushAsync)
1827           Иначе
1827             Если (Method == "PushSyncNodes")
1829               Вызывает TestHelper->Run(EPipelineMode::PushSyncNodes)
1831             Иначе
1831               Если (Method == "PushAsyncNodes")
1833                 Вызывает TestHelper->Run(EPipelineMode::PushAsyncNodes)
1835               Иначе
1837                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Known method"), false)
1842   Иначе
1842     Если (Stage == "Stage2")
1844       Вызывает ADD_LATENT_AUTOMATION_COMMAND(FPipelineTestNodesComplete(Test))
1846     Иначе
1846       Если (Stage == "Stage3")
1848         Обновляет bIsOK операцией &= с TestValid(TEXT("Test helper set"), TestHelper)
1850         Если (bIsOK)
1852           Обновляет bIsOK операцией &= с TestEqual(TEXT("Process complete count"), TestHelper->ProcessCompleteCount, 1)
1853           Обновляет bIsOK операцией &= с TestEqual(TEXT("Exit status"), TestHelper->ExitStatus, EPipelineExitStatus::Ok)
1854           Обновляет bIsOK операцией &= с TestEqual(TEXT("Error node code"), TestHelper->ErrorNodeCode, -1)
1856           Если (Test == "Hyprsense")
1858             Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 100)
1860             Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
1862               Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FUEImageDataType>("Load.UE Image Out"))
1863               Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Load.UE Image Out").Width, 480))
1864               Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Load.UE Image Out").Height, 640))
1866               Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FFrameTrackingContourData>("Track.Contours Out"))
1868               Объявляет — int32 TotalNumContours = 0;
1870               Если (bIsOK)
1872                 Объявляет — TMap<FString, FTrackingContour> Contours = TestHelper->PipelineData[Frame]->GetData<FFrameTrackingContourData>("Track.Contours Out").TrackingContours;
1873                 Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("Expected value"), Contours.Num() == 119))
1874                 Перебор — for (const TPair<FString, FTrackingContour>& Contour : Contours)
1876                   Обновляет TotalNumContours операцией += с Contour.Value.DensePoints.Num()
1879               Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("Expected value"), TotalNumContours == 857))
1881               Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FUEImageDataType>("Burn.UE Image Out"))
1882               Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Burn.UE Image Out").Width, 480))
1883               Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Burn.UE Image Out").Height, 640))
1886           Иначе
1886             Если (Test == "HyprsenseSparse")
1888               Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 100)
1890               Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
1892                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FUEImageDataType>("Load.UE Image Out"))
1893                 Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Load.UE Image Out").Width, 480))
1894                 Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Load.UE Image Out").Height, 640))
1896                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FFrameTrackingContourData>("Track.Contours Out"))
1898                 Объявляет — int32 TotalNumContours = 0;
1900                 Если (bIsOK)
1902                   Объявляет — TMap<FString, FTrackingContour> Contours = TestHelper->PipelineData[Frame]->GetData<FFrameTrackingContourData>("Track.Contours Out").TrackingContours;
1903                   Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("Expected value"), Contours.Num() == 55))
1904                   Перебор — for (const TPair<FString, FTrackingContour>& Contour : Contours)
1906                     Обновляет TotalNumContours операцией += с Contour.Value.DensePoints.Num()
1909                 Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("Expected value"), TotalNumContours == 209))
1911                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FUEImageDataType>("Burn.UE Image Out"))
1912                 Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Burn.UE Image Out").Width, 480))
1913                 Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Burn.UE Image Out").Height, 640))
1916             Иначе
1916               Если (Test == "DepthMapDiagnostics")
1918                 Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 10)
1920                 Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
1922                   Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FFrameTrackingContourData>("Track.Contours Out"))
1923                   Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<TMap<FString, FDepthMapDiagnosticsResult>>("Diagnostics.DepthMap Diagnostics Out"))
1925                   Если (bIsOK)
1927                     Объявляет — TMap<FString, FDepthMapDiagnosticsResult> DiagnosticsResult = TestHelper->PipelineData[Frame]->GetData<TMap<FString, FDepthMapDiagnosticsResult>>("Diagnostics.DepthMap Diagnostics Out");
1928                     Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("Expected value"), DiagnosticsResult.Num() == 1))
1930                     Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("Expected value"), DiagnosticsResult["depth"].FaceWidthInPixels > 100.0f))
1931                     Объявляет — float FractionFaceGoodDepth = static_cast<float>(DiagnosticsResult["depth"].NumFaceValidDepthMapPixels) / DiagnosticsResult["depth"].NumFacePixels;
1932                     Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("Expected value"), FractionFaceGoodDepth > 0.8f))
1937               Иначе
1937                 Если (Test == "RealtimeMono")
1939                   Обновляет bIsOK операцией &= с TestValid(TEXT("Test helper set"), TestHelper)
1940                   Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 100)
1942                   Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
1944                     Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FFrameAnimationData>("Realtime.Animation Out"))
1945                     Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("Realtime.Animation Out").AnimationData.Num(), 251))
1947                     Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FUEImageDataType>("Realtime.Debug UE Image Out"))
1948                     Если (bIsOK)
1950                       Объявляет — int32 Width = TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Realtime.Debug UE Image Out").Width;
1951                       Объявляет — int32 Height = TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Realtime.Debug UE Image Out").Height;
1952                       Объявляет — int32 Num = TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Realtime.Debug UE Image Out").Data.Num();
1954                       Если (Params[0] == "None")
1956                         Обновляет bIsOK операцией &= с TestEqual(TEXT("Expected value"), Width, -1)
1957                         Обновляет bIsOK операцией &= с TestEqual(TEXT("Expected value"), Height, -1)
1958                         Обновляет bIsOK операцией &= с TestEqual(TEXT("Expected value"), Num, 0)
1960                       Иначе
1962                         Обновляет bIsOK операцией &= с TestGreaterThan(TEXT("Expected value"), Width, 0)
1963                         Обновляет bIsOK операцией &= с TestGreaterThan(TEXT("Expected value"), Height, 0)
1964                         Обновляет bIsOK операцией &= с TestEqual(TEXT("Expected value"), Num, Width * Height * 4)
1969                 Иначе
1969                   Если (Test == "RealtimeMonoSmoothing")
1971                     Обновляет bIsOK операцией &= с TestValid(TEXT("Test helper set"), TestHelper)
1972                     Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 12)
1974                     Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
1976                       Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FFrameAnimationData>("Smoothing.Animation Out"))
1978                       Если (bIsOK)
1980                         Объявляет — FFrameAnimationData AnimData = TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("Smoothing.Animation Out");
1981                         Обновляет bIsOK операцией &= с TestEqual(TEXT("Expected number of curves"), AnimData.AnimationData.Num(), 5)
1982                         Обновляет bIsOK операцией &= с TestTrue(TEXT("Expected Control1 curve"), AnimData.AnimationData.Contains("Control1"))
1983                         Обновляет bIsOK операцией &= с TestTrue(TEXT("Expected Control2 curve"), AnimData.AnimationData.Contains("Control2"))
1984                         Обновляет bIsOK операцией &= с TestTrue(TEXT("Expected Control3 curve"), AnimData.AnimationData.Contains("Control3"))
1985                         Обновляет bIsOK операцией &= с TestTrue(TEXT("Expected Control4 curve"), AnimData.AnimationData.Contains("Control4"))
1986                         Обновляет bIsOK операцией &= с TestTrue(TEXT("Expected Control5 curve"), AnimData.AnimationData.Contains("Control5"))
1988                         Если (bIsOK)
2000                           Объявляет — float V1 = AnimData.AnimationData["Control1"];
2001                           Объявляет — float V2 = AnimData.AnimationData["Control2"];
2002                           Объявляет — float V3 = AnimData.AnimationData["Control3"];
2003                           Объявляет — float V4 = AnimData.AnimationData["Control4"];
2004                           Объявляет — float V5 = AnimData.AnimationData["Control5"];
2006                           Если (Frame < 2)
2008                             Обновляет bIsOK операцией &= с TestEqual("Expected Control1 value", V1, 1.0f)
2009                             Обновляет bIsOK операцией &= с TestEqual("Expected Control2 value", V2, 1.0f)
2010                             Обновляет bIsOK операцией &= с TestEqual("Expected Control3 value", V3, 1.0f)
2011                             Обновляет bIsOK операцией &= с TestEqual("Expected Control4 value", V4, 1.0f)
2012                             Обновляет bIsOK операцией &= с TestEqual("Expected Control5 value", V5, 1.0f)
2014                           Иначе
2016                             Обновляет bIsOK операцией &= с TestEqual("Expected Control1 value", V1, ((Frame / 2) % 2) == 0 ? 1.0f : 0.0f)
2018                             Если ((Frame % 2) == 0)
2020                               Обновляет bIsOK операцией &= с TestEqual("Expected Control2 value", V2, 0.5f)
2022                             Иначе
2024                               Обновляет bIsOK операцией &= с TestEqual("Expected Control2 value", V2, V1)
2027                             Если (Frame == 3 || Frame == 4 || Frame == 7 || Frame == 8 || Frame == 11)
2029                               Обновляет bIsOK операцией &= с TestEqual("Expected Control3 value", V3, 1.0f / 3.0f)
2031                             Иначе
2033                               Обновляет bIsOK операцией &= с TestEqual("Expected Control3 value", V3, 2.0f / 3.0f)
2036                             Если (Frame == 2)
2038                               Обновляет bIsOK операцией &= с TestEqual("Expected Control4 value", V4, 2.0f / 3.0f)
2040                             Иначе
2042                               Обновляет bIsOK операцией &= с TestEqual("Expected Control4 value", V4, 0.5f)
2045                             Обновляет bIsOK операцией &= с TestEqual("Expected Control5 value", V5, V1)
2051                   Иначе
2051                     Если (Test == "Audio")
2053                       Обновляет bIsOK операцией &= с TestValid(TEXT("Test helper set"), TestHelper)
2054                       Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 197)
2056                       Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
2058                         Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FAudioDataType>("Load.Audio Out"))
2059                         Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FAudioDataType>("Load.Audio Out").NumChannels, 2))
2060                         Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FAudioDataType>("Load.Audio Out").SampleRate, 16000))
2061                         Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FAudioDataType>("Convert.Audio Out"))
2062                         Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FAudioDataType>("Convert.Audio Out").NumChannels, 1))
2063                         Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FAudioDataType>("Convert.Audio Out").SampleRate, 22050))
2065                         Если (bIsOK)
2067                           Объявляет — int32 NumSamplesLoad = TestHelper->PipelineData[Frame]->GetData<FAudioDataType>("Load.Audio Out").NumSamples;
2068                           Объявляет — int32 ExpectedNumSamplesLoad = -1;
2073                           Если (Frame == TestHelper->FrameCompleteCount - 1)
2075                             Записывает в ExpectedNumSamplesLoad значение 218
2077                           Иначе
2077                             Если (Frame % 3 == 2)
2079                               Записывает в ExpectedNumSamplesLoad значение 534
2081                             Иначе
2083                               Записывает в ExpectedNumSamplesLoad значение 533
2086                           Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), NumSamplesLoad, ExpectedNumSamplesLoad))
2088                           Объявляет — int32 NumSamplesConvert = TestHelper->PipelineData[Frame]->GetData<FAudioDataType>("Convert.Audio Out").NumSamples;
2089                           Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), NumSamplesConvert, ExpectedNumSamplesLoad * 22050/16000.0, 1))
2093                     Иначе
2093                       Если (Test == "RealtimeAudio")
2095                         Обновляет bIsOK операцией &= с TestValid(TEXT("Test helper set"), TestHelper)
2096                         Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 197)
2098                         Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
2100                           Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FFrameAnimationData>("Realtime.Animation Out"))
2101                           Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("Realtime.Animation Out").AnimationData.Num(), 251))
2104                       Иначе
2104                         Если (Test == "HyprsenseCompareColor")
2106                           Обновляет bIsOK операцией &= с TestValid(TEXT("Test helper set"), TestHelper)
2107                           Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 100)
2109                           Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
2111                             Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<float>("Compare.Avg Diff Out"))
2112                             Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<float>("Compare.Avg Diff Out"), 0.5f, 0.5f))
2115                         Иначе
2115                           Если (Test == "HyprsenseCompareHMC")
2117                             Обновляет bIsOK операцией &= с TestValid(TEXT("Test helper set"), TestHelper)
2118                             Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 10)
2120                             Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
2122                               Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<float>("Compare.Avg Diff Out"))
2123                               Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<float>("Compare.Avg Diff Out"), 0.5f, 1.0f))
2126                           Иначе
2126                             Если (Test == "Depth")
2128                               Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 10)
2130                               Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
2132                                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FDepthDataType>("Load.Depth Out"))
2133                                 Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FDepthDataType>("Load.Depth Out").Width, 832))
2134                                 Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FDepthDataType>("Load.Depth Out").Height, 488))
2135                                 Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FDepthDataType>("Load.Depth Out").Data.Num(), 832 * 488))
2137                                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FUEImageDataType>("Convert.UE Image Out"))
2138                                 Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Convert.UE Image Out").Width, 832))
2139                                 Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Convert.UE Image Out").Height, 488))
2140                                 Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Convert.UE Image Out").Data.Num(), 832 * 488 * 4))
2143                             Иначе
2143                               Если (Test == "DepthGenerate")
2145                                 Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 10)
2147                               Иначе
2147                                 Если (Test == "FaceTrackerMonoPass1")
2149                                   Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 10)
2151                                   Вызывает TrackingData.Reset()
2152                                   Вызывает FrameData.Reset()
2153                                   Вызывает PredictiveWithoutTeethSolver.Reset()
2155                                   Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
2157                                     Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FFrameTrackingContourData>("Track.Contours Out"))
2158                                     Если (bIsOK)
2160                                       Вызывает TrackingData.Add(TestHelper->PipelineData[Frame]->GetData<FFrameTrackingContourData>("Track.Contours Out"))
2163                                     Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FFrameAnimationData>("NLS.Animation Out"))
2164                                     Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("NLS.Animation Out").Pose.IsValid()))
2165                                     Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("NLS.Animation Out").RawPoseData.Num(), 16))
2166                                     Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("NLS.Animation Out").AnimationData.Num(), 251))
2167                                     Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("NLS.Animation Out").RawAnimationData.Num(), 251))
2168                                     Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("NLS.Animation Out").MeshData.FaceMeshVertData.IsEmpty()))
2169                                     Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("NLS.Animation Out").MeshData.TeethMeshVertData.IsEmpty()))
2170                                     Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("NLS.Animation Out").MeshData.LeftEyeMeshVertData.IsEmpty()))
2171                                     Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("NLS.Animation Out").MeshData.RightEyeMeshVertData.IsEmpty()))
2172                                     Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("NLS.Animation Out").AnimationQuality, EFrameAnimationQuality::Preview))
2173                                     Если (bIsOK)
2175                                       Вызывает FrameData.Add(TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("NLS.Animation Out"))
2179                                   Записывает в PredictiveWithoutTeethSolver значение TestHelper->NLS->PredictiveWithoutTeethSolver
2180                                   Записывает в TestHelper->NLS значение nullptr
2182                                 Иначе
2182                                   Если (Test == "FaceTrackerMonoPass2")
2184                                     Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 10)
2186                                     Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
2188                                       Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FFrameAnimationData>("PostProcessing.Animation Out"))
2189                                       Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("PostProcessing.Animation Out").Pose.IsValid()))
2190                                       Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("PostProcessing.Animation Out").RawPoseData.Num(), 16))
2191                                       Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("PostProcessing.Animation Out").AnimationData.Num(), 251))
2192                                       Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("PostProcessing.Animation Out").RawAnimationData.Num(), 251))
2193                                       Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("PostProcessing.Animation Out").MeshData.FaceMeshVertData.IsEmpty()))
2194                                       Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("PostProcessing.Animation Out").MeshData.TeethMeshVertData.IsEmpty()))
2195                                       Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("PostProcessing.Animation Out").MeshData.LeftEyeMeshVertData.IsEmpty()))
2196                                       Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("PostProcessing.Animation Out").MeshData.RightEyeMeshVertData.IsEmpty()))
2197                                       Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("PostProcessing.Animation Out").AnimationQuality, EFrameAnimationQuality::Final))
2200                                   Иначе
2200                                     Если (Test == "FaceTrackerMonoPass3")
2202                                       Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 10)
2204                                       Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
2206                                         Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FFrameAnimationData>("PostProcessingFilter.Animation Out"))
2208                                         Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("PostProcessingFilter.Animation Out").AnimationData.Num(), 251))
2209                                         Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("PostProcessingFilter.Animation Out").RawAnimationData.Num(), 251))
2210                                         Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("PostProcessingFilter.Animation Out").AnimationQuality, EFrameAnimationQuality::PostFiltered))
2213                                     Иначе
2213                                       Если (Test == "Grayscale")
2215                                         Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 100)
2217                                         Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
2219                                           Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FUEGrayImageDataType>("Color2Gray.UE Gray Image Out"))
2220                                           Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEGrayImageDataType>("Color2Gray.UE Gray Image Out").Width, 480))
2221                                           Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEGrayImageDataType>("Color2Gray.UE Gray Image Out").Height, 640))
2222                                           Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEGrayImageDataType>("Color2Gray.UE Gray Image Out").Data.Num(), 480 * 640))
2224                                           Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FUEImageDataType>("Gray2Color.UE Image Out"))
2225                                           Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Gray2Color.UE Image Out").Width, 480))
2226                                           Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Gray2Color.UE Image Out").Height, 640))
2227                                           Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Gray2Color.UE Image Out").Data.Num(), 480 * 640 * 4))
2230                                       Иначе
2230                                         Если (Test == "Crop")
2232                                           Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 10)
2234                                           Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
2236                                             Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FUEImageDataType>("Crop.UE Image Out"))
2237                                             Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Crop.UE Image Out").Width, 300))
2238                                             Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Crop.UE Image Out").Height, 400))
2241                                         Иначе
2241                                           Если (Test == "Composite")
2243                                             Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 10)
2245                                             Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
2247                                               Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FUEImageDataType>("Composite.UE Image Out"))
2248                                               Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Composite.UE Image Out").Width, 480 + 300))
2249                                               Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FUEImageDataType>("Composite.UE Image Out").Height, 640))
2252                                           Иначе
2252                                             Если (Test == "Rotate")
2254                                               Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 1)
2256                                               Если (bIsOK)
2258                                                 Объявляет — TSharedPtr<const FPipelineData> Data = TestHelper->PipelineData[0];
2260                                                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), Data->HasData<FUEImageDataType>("Load.UE Image Out"))
2261                                                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), Data->HasData<FUEImageDataType>("Rotate0_1.UE Image Out"))
2262                                                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), Data->HasData<FUEImageDataType>("Rotate90_1.UE Image Out"))
2263                                                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), Data->HasData<FUEImageDataType>("Rotate90_2.UE Image Out"))
2264                                                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), Data->HasData<FUEImageDataType>("Rotate90_3.UE Image Out"))
2265                                                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), Data->HasData<FUEImageDataType>("Rotate90_4.UE Image Out"))
2266                                                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), Data->HasData<FUEImageDataType>("Rotate180_1.UE Image Out"))
2267                                                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), Data->HasData<FUEImageDataType>("Rotate180_2.UE Image Out"))
2268                                                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), Data->HasData<FUEImageDataType>("Rotate270_1.UE Image Out"))
2269                                                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), Data->HasData<FUEImageDataType>("Rotate270_2.UE Image Out"))
2270                                                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), Data->HasData<FUEImageDataType>("Rotate270_3.UE Image Out"))
2271                                                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), Data->HasData<FUEImageDataType>("Rotate270_4.UE Image Out"))
2275                                                 Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("0 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Load.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate0_1.UE Image Out"))))
2276                                                 Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("0 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Load.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate90_4.UE Image Out"))))
2277                                                 Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("0 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Load.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate180_2.UE Image Out"))))
2278                                                 Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("0 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Load.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate270_4.UE Image Out"))))
2279                                                 Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("90 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate90_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate270_3.UE Image Out"))))
2280                                                 Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("180 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate180_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate90_2.UE Image Out"))))
2281                                                 Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("180 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate180_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate270_2.UE Image Out"))))
2282                                                 Обновляет bIsOK операцией &= с (bIsOK && TestTrue(TEXT("270 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate270_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate90_3.UE Image Out"))))
2285                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("0 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Load.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate90_1.UE Image Out"))))
2286                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("0 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Load.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate90_2.UE Image Out"))))
2287                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("0 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Load.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate90_3.UE Image Out"))))
2288                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("0 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Load.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate180_1.UE Image Out"))))
2289                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("0 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Load.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate270_1.UE Image Out"))))
2290                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("0 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Load.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate270_2.UE Image Out"))))
2291                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("0 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Load.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate270_3.UE Image Out"))))
2293                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("90 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate90_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate90_2.UE Image Out"))))
2294                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("90 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate90_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate90_3.UE Image Out"))))
2295                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("90 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate90_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate90_4.UE Image Out"))))
2296                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("90 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate90_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate180_1.UE Image Out"))))
2297                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("90 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate90_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate180_2.UE Image Out"))))
2298                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("90 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate90_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate270_1.UE Image Out"))))
2299                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("90 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate90_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate270_2.UE Image Out"))))
2300                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("90 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate90_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate270_4.UE Image Out"))))
2302                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("180 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate180_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate90_3.UE Image Out"))))
2303                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("180 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate180_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate90_4.UE Image Out"))))
2304                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("180 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate180_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate180_2.UE Image Out"))))
2305                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("180 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate180_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate270_1.UE Image Out"))))
2306                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("180 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate180_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate270_3.UE Image Out"))))
2307                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("180 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate180_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate270_4.UE Image Out"))))
2309                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("270 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate270_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate270_2.UE Image Out"))))
2310                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("270 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate270_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate270_3.UE Image Out"))))
2311                                                 Обновляет bIsOK операцией &= с (bIsOK && TestFalse(TEXT("270 rot"), UEImagesAreEqual(Data->GetData<FUEImageDataType>("Rotate270_1.UE Image Out"), Data->GetData<FUEImageDataType>("Rotate270_4.UE Image Out"))))
2314                                             Иначе
2314                                               Если (Test == "JsonTracker")
2316                                                 Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 100)
2318                                                 Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
2320                                                   Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FFrameTrackingContourData>("Track.Contours Out"))
2321                                                   Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameTrackingContourData>("Track.Contours Out").TrackingContours.Num(), 119))
2324                                               Иначе
2326                                                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Known test"), false)
2330         Записывает в TestHelper значение nullptr
2332       Иначе
2334         Обновляет bIsOK операцией &= с TestTrue(TEXT("Known stage"), false)
2338 Возвращает bIsOK
```

<a id="sym-483314"></a>

## UE::MetaHuman::Pipeline::FPipelineTestBenchmarks::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Private/Pipeline/PipelineTests.cpp, строка 2341 · function

```
bool UE::MetaHuman::Pipeline::FPipelineTestBenchmarks::RunTest(const FString & InTestCommand)
```

AST · строки 2341–2482

```
2343 Объявляет — bool bIsOK = true;
2345 Объявляет — TArray<FString> Tokens;
2346 Вызывает InTestCommand.ParseIntoArray(Tokens, TEXT(" "), true)
2347 Обновляет bIsOK операцией &= с TestEqual<int32>(TEXT("Well formed Parameters"), Tokens.Num(), 3)
2349 Если (bIsOK)
2351   Объявляет — TArray<FString> Params;
2352   Вызывает Tokens[0].ParseIntoArray(Params, TEXT("-"), true)
2353   Объявляет — FString Test = Params[0];
2354   Вызывает Params.RemoveAt(0)
2356   Объявляет — FString Method = Tokens[1];
2357   Объявляет — FString Stage = Tokens[2];
2359   Если (Stage == "Stage1")
2361     Обновляет bIsOK операцией &= с TestInvalid(TEXT("Test helper set"), TestHelper)
2363     Если (bIsOK)
2365       Записывает в TestHelper значение MakeShared<FPipelineTestHelper>()
2366       Объявляет — FString PluginDir = IPluginManager::Get().FindPlugin(TEXT(UE_PLUGIN_NAME))->GetContentDir();
2367       Объявляет — FString TestDataDir = PluginDir + "/TestData/";
2369       Объявляет — FString OutputDir = FPaths::ProjectIntermediateDir() + "/TestOutput";
2371       Если (Test == "RealtimeMono")
2373         Объявляет — TSharedPtr<FUEImageLoadNode> Load = TestHelper->Pipeline.MakeNode<FUEImageLoadNode>("Load");
2374         Объявляет — TSharedPtr<FNeutralFrameNode> NeutralFrame = TestHelper->Pipeline.MakeNode<FNeutralFrameNode>("Neutral Frame");
2375         Объявляет — TSharedPtr<FHyprsenseRealtimeNode> Realtime = TestHelper->Pipeline.MakeNode<FHyprsenseRealtimeNode>("Realtime");
2377         Записывает в Load->FramePathResolver значение MakeUnique<FFramePathResolver>(TestDataDir + "Color/%04d.png")
2379         Вызывает Realtime->SetDebugImage(EHyprsenseRealtimeNodeDebugImage::None)
2380         Вызывает Realtime->LoadModels()
2382         Вызывает TestHelper->Pipeline.MakeConnection(Load, NeutralFrame)
2383         Вызывает TestHelper->Pipeline.MakeConnection(NeutralFrame, Realtime)
2385       Иначе
2387         Обновляет bIsOK операцией &= с TestTrue(TEXT("Known test"), false)
2390       Если (bIsOK)
2392         Если (Method == "PushSync")
2394           Вызывает TestHelper->Run(EPipelineMode::PushSync)
2396         Иначе
2396           Если (Method == "PushAsync")
2398             Вызывает TestHelper->Run(EPipelineMode::PushAsync)
2400           Иначе
2400             Если (Method == "PushSyncNodes")
2402               Вызывает TestHelper->Run(EPipelineMode::PushSyncNodes)
2404             Иначе
2404               Если (Method == "PushAsyncNodes")
2406                 Вызывает TestHelper->Run(EPipelineMode::PushAsyncNodes)
2408               Иначе
2410                 Обновляет bIsOK операцией &= с TestTrue(TEXT("Known method"), false)
2415   Иначе
2415     Если (Stage == "Stage2")
2417       Вызывает ADD_LATENT_AUTOMATION_COMMAND(FPipelineTestNodesComplete(Test))
2419     Иначе
2419       Если (Stage == "Stage3")
2421         Обновляет bIsOK операцией &= с TestValid(TEXT("Test helper set"), TestHelper)
2423         Если (bIsOK)
2425           Обновляет bIsOK операцией &= с TestEqual(TEXT("Process complete count"), TestHelper->ProcessCompleteCount, 1)
2426           Обновляет bIsOK операцией &= с TestEqual(TEXT("Exit status"), TestHelper->ExitStatus, EPipelineExitStatus::Ok)
2427           Обновляет bIsOK операцией &= с TestEqual(TEXT("Error node code"), TestHelper->ErrorNodeCode, -1)
2429           Если (Test == "RealtimeMono")
2431             Обновляет bIsOK операцией &= с TestValid(TEXT("Test helper set"), TestHelper)
2432             Обновляет bIsOK операцией &= с TestEqual(TEXT("Frame completed count"), TestHelper->FrameCompleteCount, 100)
2434             Объявляет — TArray<double> Times;
2435             Объявляет — double TotalTime = 0;
2437             Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
2439               Обновляет bIsOK операцией &= с TestTrue(TEXT("Data present"), TestHelper->PipelineData[Frame]->HasData<FFrameAnimationData>("Realtime.Animation Out"))
2440               Обновляет bIsOK операцией &= с (bIsOK && TestEqual(TEXT("Expected value"), TestHelper->PipelineData[Frame]->GetData<FFrameAnimationData>("Realtime.Animation Out").AnimationData.Num(), 251))
2442               Объявляет — double Time = (TestHelper->PipelineData[Frame]->GetMarkerEndTime("Realtime") - TestHelper->PipelineData[Frame]->GetMarkerStartTime("Realtime")) * 1000;
2443               Обновляет TotalTime операцией += с Time
2444               Вызывает Times.Add(Time)
2447             Объявляет — double AvgTime = TotalTime / TestHelper->FrameCompleteCount;
2448             Объявляет — double StdDev = 0;
2450             Цикл — for (int32 Frame = 0; Frame < TestHelper->FrameCompleteCount; ++Frame)
2452               Обновляет StdDev операцией += с ((Times[Frame] - AvgTime) * (Times[Frame] - AvgTime))
2455             Обновляет StdDev операцией /= с (TestHelper->FrameCompleteCount - 1)
2456             Записывает в StdDev значение sqrt(StdDev)
2458             Если (bIsOK)
2460               Вызывает UE_LOGF(LogMHABenchmark, Display, "%ls: Average = %.2fms, SD = %.2fms", *Test, AvgTime, StdDev)
2462             Иначе
2464               Вызывает UE_LOGF(LogMHABenchmark, Warning, "Failed")
2467           Иначе
2469             Обновляет bIsOK операцией &= с TestTrue(TEXT("Known test"), false)
2473         Записывает в TestHelper значение nullptr
2475       Иначе
2477         Обновляет bIsOK операцией &= с TestTrue(TEXT("Known stage"), false)
2481 Возвращает bIsOK
```

<a id="sym-483315"></a>

## DoesNNEAssetExist

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/DoesNNEAssetExist.h, строка 7 · prototype

```
bool DoesNNEAssetExist(const FString & InAssetPath)
```

[Разбор связанной реализации](symbols-0484.md#sym-483082)

<a id="sym-483316"></a>

## UE::MetaHuman::Pipeline::FAnimationMergeNode::FAnimationMergeNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/AnimationUtilNodes.h, строка 23 · prototype

```
UE_API UE::MetaHuman::Pipeline::FAnimationMergeNode::FAnimationMergeNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483087)

<a id="sym-483317"></a>

## UE::MetaHuman::Pipeline::FAnimationMergeNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/AnimationUtilNodes.h, строка 25 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FAnimationMergeNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483088)

<a id="sym-483318"></a>

## UE::MetaHuman::Pipeline::FAsyncNode::FAsyncNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/AsyncNode.h, строка 21 · function

```
UE::MetaHuman::Pipeline::FAsyncNode::FAsyncNode(int32 NumberOfNodes,InArgTypes &&...InArgs)
```

AST · строки 21–36

```
21 Инициализирует — : FNode("", "")
23 Вызывает check(NumberOfNodes > 0)
25 Цикл — for (int32 Index = 0; Index < NumberOfNodes; ++Index)
27   Объявляет — TSharedPtr<NodeType> Node = MakeShared<NodeType>(Forward<InArgTypes>(InArgs)...);
29   Вызывает AllNodes.Add(Node)
30   Вызывает AvailableNodes.Add(Node)
33 Записывает в Name значение AllNodes[0]->Name
34 Записывает в TypeName значение AllNodes[0]->TypeName + "-Async"
35 Записывает в Pins значение AllNodes[0]->Pins
```

<a id="sym-483319"></a>

## UE::MetaHuman::Pipeline::FAsyncNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/AsyncNode.h, строка 38 · function

```
bool UE::MetaHuman::Pipeline::FAsyncNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 38–79

```
40 Перебор — for (TSharedPtr<NodeType> Node : AllNodes)
42   Записывает в Node->Pins значение Pins
44   Объявляет — TSharedPtr<FPipelineData> PipelineData = MakeShared<FPipelineData>();
46   Вызывает Futures.Add(Async(EAsyncExecution::ThreadPool, [PipelineData, Node]() { FProcessData ProcessData; ProcessData.PipelineData = PipelineData; ProcessData.bProcessOk = Node->Start(ProcessData.PipelineData); return ProcessData; }))
57 Объявляет — bool bStartOk = true;
59 Цикл с условием — while (!Futures.IsEmpty())
61   Если (Futures[0].IsReady())
63     Объявляет — FProcessData ProcessData = Futures[0].Get();
64     Вызывает Futures.RemoveAt(0)
66     Если (bStartOk && !ProcessData.bProcessOk)
68       Записывает в bStartOk значение false
69       Вызывает ProcessData.PipelineData->MoveTo(InPipelineData)
72   Иначе
74     Вызывает FPlatformProcess::Sleep(0.001f)
78 Возвращает bStartOk
```

<a id="sym-483320"></a>

## UE::MetaHuman::Pipeline::FAsyncNode::Start::__anond2d0e8640102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/AsyncNode.h, строка 47 · function

```
UE::MetaHuman::Pipeline::FAsyncNode::Start::__anond2d0e8640102()
```

Лямбда AST · строки 47–54

```
46 Захват лямбды — [PipelineData, Node]
48 Объявляет — FProcessData ProcessData;
50 Записывает в ProcessData.PipelineData значение PipelineData
51 Записывает в ProcessData.bProcessOk значение Node->Start(ProcessData.PipelineData)
53 Возвращает ProcessData
```

<a id="sym-483321"></a>

## UE::MetaHuman::Pipeline::FAsyncNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/AsyncNode.h, строка 81 · function

```
bool UE::MetaHuman::Pipeline::FAsyncNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 81–135

```
83 Объявляет — bool bProcessOk = true;
84 Объявляет — bool bGotResults = false;
86 Если (AvailableNodes.IsEmpty())
88   Вызывает Futures[0].Wait()
91 Объявляет — TSharedPtr<FPipelineData> PipelineData = MakeShared<FPipelineData>();
92 Вызывает InPipelineData->MoveTo(PipelineData)
94 Если (!Futures.IsEmpty() && Futures[0].IsReady())
96   Объявляет — FProcessData ProcessData = Futures[0].Get();
97   Вызывает Futures.RemoveAt(0)
99   Вызывает ProcessData.PipelineData->MoveTo(InPipelineData)
101   Вызывает AvailableNodes.Add(ProcessData.Node)
103   Записывает в bProcessOk значение ProcessData.bProcessOk
104   Записывает в bGotResults значение true
107 Если (!bGotResults)
109   Вызывает InPipelineData->SetDropFrame(true)
112 Объявляет — TSharedPtr<NodeType> Node = AvailableNodes[0];
113 Вызывает AvailableNodes.RemoveAt(0)
115 Вызывает Futures.Add(Async(EAsyncExecution::ThreadPool, [PipelineData, Node]() { FProcessData ProcessData; ProcessData.PipelineData = PipelineData; ProcessData.Node = Node; if (!ProcessData.PipelineData->GetEndFrameMarker() || ProcessData.Node->ProcessesExitFrame()) { ProcessData.bProcessOk = ProcessData.Node->Process(ProcessData.PipelineData); } else { ProcessData.bProcessOk = true; } return ProcessData; }))
134 Возвращает bProcessOk
```

<a id="sym-483322"></a>

## UE::MetaHuman::Pipeline::FAsyncNode::Process::__anond2d0e8640202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/AsyncNode.h, строка 116 · function

```
UE::MetaHuman::Pipeline::FAsyncNode::Process::__anond2d0e8640202()
```

Лямбда AST · строки 116–132

```
115 Захват лямбды — [PipelineData, Node]
117 Объявляет — FProcessData ProcessData;
119 Записывает в ProcessData.PipelineData значение PipelineData
120 Записывает в ProcessData.Node значение Node
122 Если (!ProcessData.PipelineData->GetEndFrameMarker() || ProcessData.Node->ProcessesExitFrame())
124   Записывает в ProcessData.bProcessOk значение ProcessData.Node->Process(ProcessData.PipelineData)
126 Иначе
128   Записывает в ProcessData.bProcessOk значение true
131 Возвращает ProcessData
```

<a id="sym-483323"></a>

## UE::MetaHuman::Pipeline::FAsyncNode::Idle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/AsyncNode.h, строка 137 · function

```
bool UE::MetaHuman::Pipeline::FAsyncNode::Idle(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 137–158

```
139 Объявляет — bool bProcessOk = true;
141 Если (!Futures.IsEmpty() && Futures[0].IsReady())
143   Объявляет — FProcessData ProcessData = Futures[0].Get();
144   Вызывает Futures.RemoveAt(0)
146   Вызывает ProcessData.PipelineData->MoveTo(InPipelineData)
148   Вызывает AvailableNodes.Add(ProcessData.Node)
150   Записывает в bProcessOk значение ProcessData.bProcessOk
152 Иначе
154   Вызывает InPipelineData->SetDropFrame(true)
157 Возвращает bProcessOk
```

<a id="sym-483324"></a>

## UE::MetaHuman::Pipeline::FAsyncNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/AsyncNode.h, строка 160 · function

```
bool UE::MetaHuman::Pipeline::FAsyncNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 160–205

```
162 Перебор — for (TFuture<FProcessData>& Future : Futures)
164   Вызывает Future.Wait()
166 Вызывает Futures.Reset()
168 Перебор — for (TSharedPtr<NodeType> Node : AllNodes)
170   Объявляет — TSharedPtr<FPipelineData> PipelineData = MakeShared<FPipelineData>();
172   Вызывает Futures.Add(Async(EAsyncExecution::ThreadPool, [PipelineData, Node]() { FProcessData ProcessData; ProcessData.PipelineData = PipelineData; ProcessData.bProcessOk = Node->End(ProcessData.PipelineData); return ProcessData; }))
183 Объявляет — bool bEndOk = true;
185 Цикл с условием — while (!Futures.IsEmpty())
187   Если (Futures[0].IsReady())
189     Объявляет — FProcessData ProcessData = Futures[0].Get();
190     Вызывает Futures.RemoveAt(0)
192     Если (bEndOk && !ProcessData.bProcessOk)
194       Записывает в bEndOk значение false
195       Вызывает ProcessData.PipelineData->MoveTo(InPipelineData)
198   Иначе
200     Вызывает FPlatformProcess::Sleep(0.001f)
204 Возвращает bEndOk
```

<a id="sym-483325"></a>

## UE::MetaHuman::Pipeline::FAsyncNode::End::__anond2d0e8640302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/AsyncNode.h, строка 173 · function

```
UE::MetaHuman::Pipeline::FAsyncNode::End::__anond2d0e8640302()
```

Лямбда AST · строки 173–180

```
172 Захват лямбды — [PipelineData, Node]
174 Объявляет — FProcessData ProcessData;
176 Записывает в ProcessData.PipelineData значение PipelineData
177 Записывает в ProcessData.bProcessOk значение Node->End(ProcessData.PipelineData)
179 Возвращает ProcessData
```

<a id="sym-483326"></a>

## UE::MetaHuman::Pipeline::FAsyncNode::RequiresIdle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/AsyncNode.h, строка 207 · function

```
bool UE::MetaHuman::Pipeline::FAsyncNode::RequiresIdle() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 207–210

```
209 Возвращает true
```

<a id="sym-483327"></a>

## UE::MetaHuman::Pipeline::FAsyncNode::ProcessesExitFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/AsyncNode.h, строка 212 · function

```
bool UE::MetaHuman::Pipeline::FAsyncNode::ProcessesExitFrame() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 212–215

```
214 Возвращает true
```

<a id="sym-483328"></a>

## UE::MetaHuman::Pipeline::FAsyncNode::GetNodes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/AsyncNode.h, строка 217 · function

```
const TArray<TSharedPtr<NodeType>> & UE::MetaHuman::Pipeline::FAsyncNode::GetNodes() const
```

Границы Ctags · строки 217–220

```
219 Возвращает AllNodes
```

<a id="sym-483329"></a>

## UE::MetaHuman::Pipeline::FDropFrameNode::FDropFrameNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/ControlUtilNodes.h, строка 19 · prototype

```
UE_API UE::MetaHuman::Pipeline::FDropFrameNode::FDropFrameNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483089)

<a id="sym-483330"></a>

## UE::MetaHuman::Pipeline::FDropFrameNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/ControlUtilNodes.h, строка 21 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FDropFrameNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483090)

<a id="sym-483331"></a>

## UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::FDepthMapDiagnosticsNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/DepthMapDiagnosticsNode.h, строка 40 · prototype

```
UE_API UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::FDepthMapDiagnosticsNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483091)

<a id="sym-483332"></a>

## UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/DepthMapDiagnosticsNode.h, строка 42 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483092)

<a id="sym-483333"></a>

## UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/DepthMapDiagnosticsNode.h, строка 43 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483093)

<a id="sym-483334"></a>

## UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/DepthMapDiagnosticsNode.h, строка 44 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483096)

<a id="sym-483335"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerStereoNode::FFaceTrackerStereoNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 69 · prototype

```
UE_API UE::MetaHuman::Pipeline::FFaceTrackerStereoNode::FFaceTrackerStereoNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483097)

<a id="sym-483336"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerStereoNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 71 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FFaceTrackerStereoNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483098)

<a id="sym-483337"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerStereoNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 72 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FFaceTrackerStereoNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483099)

<a id="sym-483338"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerStereoNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 73 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FFaceTrackerStereoNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483100)

<a id="sym-483339"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::FFaceTrackerIPhoneNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 80 · prototype

```
UE_API UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::FFaceTrackerIPhoneNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483101)

<a id="sym-483340"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 82 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483102)

<a id="sym-483341"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 83 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483103)

<a id="sym-483342"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 84 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FFaceTrackerIPhoneNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483106)

<a id="sym-483343"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerIPhoneManagedNode::FFaceTrackerIPhoneManagedNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 101 · prototype

```
UE_API UE::MetaHuman::Pipeline::FFaceTrackerIPhoneManagedNode::FFaceTrackerIPhoneManagedNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483107)

<a id="sym-483344"></a>

## UE::MetaHuman::Pipeline::FDepthGenerateNode::FDepthGenerateNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 110 · prototype

```
UE_API UE::MetaHuman::Pipeline::FDepthGenerateNode::FDepthGenerateNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483108)

<a id="sym-483345"></a>

## UE::MetaHuman::Pipeline::FDepthGenerateNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 112 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FDepthGenerateNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483109)

<a id="sym-483346"></a>

## UE::MetaHuman::Pipeline::FDepthGenerateNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 113 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FDepthGenerateNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483110)

<a id="sym-483347"></a>

## UE::MetaHuman::Pipeline::FDepthGenerateNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 114 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FDepthGenerateNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483111)

<a id="sym-483348"></a>

## UE::MetaHuman::Pipeline::FDepthGenerateNode::ConvertCameraCalibration

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 116 · prototype

```
FCalibrationDataType UE::MetaHuman::Pipeline::FDepthGenerateNode::ConvertCameraCalibration(const FCameraCalibration & InCameraCalibration)
```

[Разбор связанной реализации](symbols-0484.md#sym-483114)

<a id="sym-483349"></a>

## UE::MetaHuman::Pipeline::FDepthGenerateNode::ConvertCalibrationDataType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 117 · prototype

```
FCameraCalibration UE::MetaHuman::Pipeline::FDepthGenerateNode::ConvertCalibrationDataType(const FCalibrationDataType & InCalibrationDataType)
```

[Разбор связанной реализации](symbols-0484.md#sym-483115)

<a id="sym-483350"></a>

## UE::MetaHuman::Pipeline::FFlowNode::FFlowNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 139 · prototype

```
UE_API UE::MetaHuman::Pipeline::FFlowNode::FFlowNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483116)

<a id="sym-483351"></a>

## UE::MetaHuman::Pipeline::FFlowNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 141 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FFlowNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483117)

<a id="sym-483352"></a>

## UE::MetaHuman::Pipeline::FFlowNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 142 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FFlowNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483118)

<a id="sym-483353"></a>

## UE::MetaHuman::Pipeline::FFlowNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerNode.h, строка 143 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FFlowNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483119)

<a id="sym-483354"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterNode::FFaceTrackerPostProcessingFilterNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerPostProcessingFilterNode.h, строка 22 · prototype

```
UE_API UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterNode::FFaceTrackerPostProcessingFilterNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483120)

<a id="sym-483355"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerPostProcessingFilterNode.h, строка 24 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483121)

<a id="sym-483356"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerPostProcessingFilterNode.h, строка 25 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483122)

<a id="sym-483357"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerPostProcessingFilterNode.h, строка 26 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483123)

<a id="sym-483358"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterManagedNode::FFaceTrackerPostProcessingFilterManagedNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerPostProcessingFilterNode.h, строка 61 · prototype

```
UE_API UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingFilterManagedNode::FFaceTrackerPostProcessingFilterManagedNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483124)

<a id="sym-483359"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingNode::FFaceTrackerPostProcessingNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerPostProcessingNode.h, строка 25 · prototype

```
UE_API UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingNode::FFaceTrackerPostProcessingNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483125)

<a id="sym-483360"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerPostProcessingNode.h, строка 27 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483126)

<a id="sym-483361"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerPostProcessingNode.h, строка 28 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483127)

<a id="sym-483362"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerPostProcessingNode.h, строка 29 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483128)

<a id="sym-483363"></a>

## UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingManagedNode::FFaceTrackerPostProcessingManagedNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/FaceTrackerPostProcessingNode.h, строка 72 · prototype

```
UE_API UE::MetaHuman::Pipeline::FFaceTrackerPostProcessingManagedNode::FFaceTrackerPostProcessingManagedNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483129)

<a id="sym-483364"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNode::FHyprsenseNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNode.h, строка 13 · prototype

```
UE_API UE::MetaHuman::Pipeline::FHyprsenseNode::FHyprsenseNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483130)

<a id="sym-483365"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNode.h, строка 15 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FHyprsenseNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483131)

<a id="sym-483366"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNode.h, строка 16 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FHyprsenseNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483132)

<a id="sym-483367"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNode::SetTrackers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNode.h, строка 19 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FHyprsenseNode::SetTrackers(const TSharedPtr<UE::NNE::IModelInstanceGPU> & InFaceTracker,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InFaceDetector,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InEyebrowTracker,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InEyeTracker,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InLipsTracker,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InLipZipTracker,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InNasolabialNoseTracker,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InChinTracker,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InTeethTracker,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InTeethConfidenceTracker)
```

[Разбор связанной реализации](symbols-0484.md#sym-483133)

<a id="sym-483368"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNode::SetTrackers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNode.h, строка 21 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FHyprsenseNode::SetTrackers(const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InFaceTracker,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InFaceDetector,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InEyebrowTracker,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InEyeTracker,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InLipsTracker,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InLipZipTracker,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InNasolabialNoseTracker,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InChinTracker,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InTeethTracker,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InTeethConfidenceTracker)
```

[Разбор связанной реализации](symbols-0484.md#sym-483134)

<a id="sym-483369"></a>

## UE::MetaHuman::Pipeline::FHyprsenseManagedNode::FHyprsenseManagedNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNode.h, строка 34 · prototype

```
UE_API UE::MetaHuman::Pipeline::FHyprsenseManagedNode::FHyprsenseManagedNode(const FString & InName,const FString & InNNEBackend="")
```

[Разбор связанной реализации](symbols-0484.md#sym-483135)

<a id="sym-483370"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::FHyprsenseNodeBase

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNodeBase.h, строка 63 · prototype

```
UE_API UE::MetaHuman::Pipeline::FHyprsenseNodeBase::FHyprsenseNodeBase(const FString & InTypeName,const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483137)

<a id="sym-483371"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNodeBase.h, строка 65 · prototype

```
bool UE::MetaHuman::Pipeline::FHyprsenseNodeBase::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-483372"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNodeBase.h, строка 66 · prototype

```
bool UE::MetaHuman::Pipeline::FHyprsenseNodeBase::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-483373"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetErrorMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNodeBase.h, строка 68 · prototype

```
UE_API FString UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483144)

<a id="sym-483374"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetErrorCode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNodeBase.h, строка 69 · prototype

```
UE_API ErrorCode UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetErrorCode() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483145)

<a id="sym-483375"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetTransformFromLandmarkPart

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNodeBase.h, строка 94 · prototype

```
UE_API Matrix23f UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetTransformFromLandmarkPart(int32 InImageWidth,int32 InImageHeight,int32 InCropBoxSize,const TArray<float> & InLandmarks,float InRotation,bool bFlip,PartType InPartType)
```

[Разбор связанной реализации](symbols-0484.md#sym-483151)

<a id="sym-483376"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetTransformFromLandmarkFacePart

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNodeBase.h, строка 95 · prototype

```
UE_API Matrix23f UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetTransformFromLandmarkFacePart(int32 InImageWidth,int32 InImageHeight,int32 InCropBoxSize,const TArray<float> & InLandmarks,FacePart InPartName,float InRotation,bool bFlip,bool isRealtime)
```

[Разбор связанной реализации](symbols-0484.md#sym-483149)

<a id="sym-483377"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::SelectLandmarksToCrop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNodeBase.h, строка 97 · prototype

```
UE_API TArray<float> UE::MetaHuman::Pipeline::FHyprsenseNodeBase::SelectLandmarksToCrop(const TArray<float> & InLandmarks,const TArray<int32> & InLandmarkIndices,const TArray<int32> & LandmarkRangeIdxNormal,const TArray<int32> & InLandmarkIdxRangeExtra,const TArray<int32> & InLandmarkIdxCenter,const TArray<int32> & InLandmarkIdxCenterExtra,const TArray<int32> & InLandmarkIdxExtra)
```

[Разбор связанной реализации](symbols-0484.md#sym-483148)

<a id="sym-483378"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::AddContourToOutput

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNodeBase.h, строка 99 · prototype

```
UE_API void UE::MetaHuman::Pipeline::FHyprsenseNodeBase::AddContourToOutput(const TArray<float> & InPoints,const TArray<float> & InConfidences,const TMap<FString,Interval> & InCurveMap,const TMap<FString,int32> & InLandmarkMap,FFrameTrackingContourData & OutResult)
```

[Разбор связанной реализации](symbols-0484.md#sym-483138)

<a id="sym-483379"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetRotationToUpright

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNodeBase.h, строка 101 · prototype

```
UE_API float UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetRotationToUpright(const TArray<float> & InLandmarks)
```

[Разбор связанной реализации](symbols-0484.md#sym-483150)

<a id="sym-483380"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetInversedBbox

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNodeBase.h, строка 103 · prototype

```
UE_API Bbox UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetInversedBbox(Bbox & InBbox,const Matrix23f & InTransform)
```

[Разбор связанной реализации](symbols-0484.md#sym-483153)

<a id="sym-483381"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetInversedPoints

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNodeBase.h, строка 104 · prototype

```
UE_API TArray<float> UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetInversedPoints(float * InLandmarks,int32 InNum,const Matrix23f & InTransform)
```

[Разбор связанной реализации](symbols-0484.md#sym-483154)

<a id="sym-483382"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::InitTransformLandmark131to159

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNodeBase.h, строка 106 · prototype

```
UE_API void UE::MetaHuman::Pipeline::FHyprsenseNodeBase::InitTransformLandmark131to159()
```

[Разбор связанной реализации](symbols-0484.md#sym-483146)

<a id="sym-483383"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetLandmark131to159

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNodeBase.h, строка 107 · prototype

```
UE_API TArray<float> UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetLandmark131to159(const TArray<float> & InLandmarks131)
```

[Разбор связанной реализации](symbols-0484.md#sym-483147)

<a id="sym-483384"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::ProcessLandmarks

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNodeBase.h, строка 110 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FHyprsenseNodeBase::ProcessLandmarks(const FUEImageDataType & Input,bool isRealtime,TArray<PartPoints> & OutDenseTrackerPointsPerModelInversed,PartPoints & OutSparseTrackerPointsInversed,bool bInRunSparseTrackerOnly)
```

Реализация для этой записи пока не установлена.

<a id="sym-483385"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::EmptyConfidences

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNodeBase.h, строка 112 · function

```
TArray<float> UE::MetaHuman::Pipeline::FHyprsenseNodeBase::EmptyConfidences(int32 Size)
```

AST · строки 112–117

```
114 Объявляет — TArray<float> Confidences;
115 Вызывает Confidences.Init(1.0f, Size)
116 Возвращает Confidences
```

<a id="sym-483386"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::CheckTrackers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNodeBase.h, строка 119 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FHyprsenseNodeBase::CheckTrackers(const TMap<ETrackerType,UE::NNE::FTensorShape> & InputValidationMap,const TMap<ETrackerType,TArray<UE::NNE::FTensorShape>> & OutputValidationMap,const TMap<TSharedPtr<UE::NNE::IModelInstanceRunSync>,ETrackerType> & TrackerTypeMap)
```

[Разбор связанной реализации](symbols-0484.md#sym-483139)

<a id="sym-483387"></a>

## UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetNNEBackend

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseNodeBase.h, строка 175 · prototype

```
UE_API FString UE::MetaHuman::Pipeline::FHyprsenseNodeBase::GetNNEBackend(void) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483156)

<a id="sym-483388"></a>

## UE::MetaHuman::Pipeline::FHyprsenseSparseNode::FHyprsenseSparseNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseSparseNode.h, строка 13 · prototype

```
UE_API UE::MetaHuman::Pipeline::FHyprsenseSparseNode::FHyprsenseSparseNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483157)

<a id="sym-483389"></a>

## UE::MetaHuman::Pipeline::FHyprsenseSparseNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseSparseNode.h, строка 15 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FHyprsenseSparseNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483158)

<a id="sym-483390"></a>

## UE::MetaHuman::Pipeline::FHyprsenseSparseNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseSparseNode.h, строка 16 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FHyprsenseSparseNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483159)

<a id="sym-483391"></a>

## UE::MetaHuman::Pipeline::FHyprsenseSparseNode::SetTrackers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseSparseNode.h, строка 19 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FHyprsenseSparseNode::SetTrackers(const TSharedPtr<UE::NNE::IModelInstanceGPU> & InFaceTracker,const TSharedPtr<UE::NNE::IModelInstanceGPU> & InFaceDetector)
```

[Разбор связанной реализации](symbols-0484.md#sym-483160)

<a id="sym-483392"></a>

## UE::MetaHuman::Pipeline::FHyprsenseSparseNode::SetTrackers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseSparseNode.h, строка 21 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FHyprsenseSparseNode::SetTrackers(const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InFaceTracker,const TSharedPtr<UE::NNE::IModelInstanceRunSync> & InFaceDetector)
```

[Разбор связанной реализации](symbols-0484.md#sym-483161)

<a id="sym-483393"></a>

## UE::MetaHuman::Pipeline::FHyprsenseSparseManagedNode::FHyprsenseSparseManagedNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseSparseNode.h, строка 31 · prototype

```
UE_API UE::MetaHuman::Pipeline::FHyprsenseSparseManagedNode::FHyprsenseSparseManagedNode(const FString & InName,const FString & InNNEBackend="")
```

[Разбор связанной реализации](symbols-0484.md#sym-483162)

<a id="sym-483394"></a>

## UE::MetaHuman::Pipeline::FHyprsenseTestNode::FHyprsenseTestNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseTestNode.h, строка 27 · prototype

```
UE_API UE::MetaHuman::Pipeline::FHyprsenseTestNode::FHyprsenseTestNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483163)

<a id="sym-483395"></a>

## UE::MetaHuman::Pipeline::FHyprsenseTestNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseTestNode.h, строка 28 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FHyprsenseTestNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483164)

<a id="sym-483396"></a>

## UE::MetaHuman::Pipeline::FHyprsenseTestNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseTestNode.h, строка 29 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FHyprsenseTestNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483165)

<a id="sym-483397"></a>

## UE::MetaHuman::Pipeline::FHyprsenseTestNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/HyprsenseTestNode.h, строка 30 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FHyprsenseTestNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483166)

<a id="sym-483398"></a>

## UE::MetaHuman::Pipeline::FReplaceNode::FReplaceNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/MiscUtilNodes.h, строка 16 · function

```
UE::MetaHuman::Pipeline::FReplaceNode::FReplaceNode(const FString & InName)
```

AST · строки 16–21

```
16 Инициализирует — : FNode("Replace-" + InName, InName)
18 Вызывает Pins.Add(FPin("Replace", EPinDirection::Input, PinEnum, 0))
19 Вызывает Pins.Add(FPin("With", EPinDirection::Input, PinEnum, 1))
20 Вызывает Pins.Add(FPin("Output", EPinDirection::Output, PinEnum))
```

<a id="sym-483399"></a>

## UE::MetaHuman::Pipeline::FReplaceNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/MiscUtilNodes.h, строка 23 · function

```
bool UE::MetaHuman::Pipeline::FReplaceNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

AST · строки 23–32

```
25 Объявляет — const PinData& With = InPipelineData->GetData<PinData>(Pins[1]);
27 Объявляет — PinData Output = With;
29 Вызывает InPipelineData->SetData<PinData>(Pins[2], MoveTemp(Output))
31 Возвращает true
```

<a id="sym-483400"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::FSpeechToAnimNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/SpeechToAnimNode.h, строка 19 · prototype

```
UE::MetaHuman::Pipeline::FSpeechToAnimNode::FSpeechToAnimNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483173)

<a id="sym-483401"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::FSpeechToAnimNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/SpeechToAnimNode.h, строка 20 · prototype

```
UE::MetaHuman::Pipeline::FSpeechToAnimNode::FSpeechToAnimNode(const FString & InTypeName,const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483174)

<a id="sym-483402"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::LoadModels

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/SpeechToAnimNode.h, строка 23 · prototype

```
bool UE::MetaHuman::Pipeline::FSpeechToAnimNode::LoadModels()
```

[Разбор связанной реализации](symbols-0484.md#sym-483168)

<a id="sym-483403"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::LoadModels

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/SpeechToAnimNode.h, строка 24 · prototype

```
bool UE::MetaHuman::Pipeline::FSpeechToAnimNode::LoadModels(const FAudioDrivenAnimationModels & InModels)
```

[Разбор связанной реализации](symbols-0484.md#sym-483169)

<a id="sym-483404"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::SetMood

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/SpeechToAnimNode.h, строка 25 · prototype

```
void UE::MetaHuman::Pipeline::FSpeechToAnimNode::SetMood(const EAudioDrivenAnimationMood & InMood)
```

[Разбор связанной реализации](symbols-0484.md#sym-483170)

<a id="sym-483405"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::SetMoodIntensity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/SpeechToAnimNode.h, строка 26 · prototype

```
void UE::MetaHuman::Pipeline::FSpeechToAnimNode::SetMoodIntensity(float InMoodIntensity)
```

[Разбор связанной реализации](symbols-0484.md#sym-483171)

<a id="sym-483406"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::SetOutputControls

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/SpeechToAnimNode.h, строка 27 · prototype

```
void UE::MetaHuman::Pipeline::FSpeechToAnimNode::SetOutputControls(const EAudioDrivenAnimationOutputControls & InOutputControls)
```

[Разбор связанной реализации](symbols-0484.md#sym-483172)

<a id="sym-483407"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/SpeechToAnimNode.h, строка 29 · prototype

```
bool UE::MetaHuman::Pipeline::FSpeechToAnimNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483177)

<a id="sym-483408"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/SpeechToAnimNode.h, строка 30 · prototype

```
bool UE::MetaHuman::Pipeline::FSpeechToAnimNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483179)

<a id="sym-483409"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/SpeechToAnimNode.h, строка 31 · prototype

```
bool UE::MetaHuman::Pipeline::FSpeechToAnimNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483180)

<a id="sym-483410"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::CancelModelSolve

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/SpeechToAnimNode.h, строка 33 · prototype

```
void UE::MetaHuman::Pipeline::FSpeechToAnimNode::CancelModelSolve()
```

[Разбор связанной реализации](symbols-0484.md#sym-483176)

<a id="sym-483411"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::PreConversionModifyUiControls

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/SpeechToAnimNode.h, строка 63 · prototype

```
bool UE::MetaHuman::Pipeline::FSpeechToAnimNode::PreConversionModifyUiControls(TMap<FString,float> & InOutAnimationFrame,FString & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0484.md#sym-483181)

<a id="sym-483412"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::PostConversionModifyRawControls

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/SpeechToAnimNode.h, строка 64 · prototype

```
bool UE::MetaHuman::Pipeline::FSpeechToAnimNode::PostConversionModifyRawControls(TMap<FString,float> & InOutAnimationFrame,FString & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0484.md#sym-483182)

<a id="sym-483413"></a>

## UE::MetaHuman::Pipeline::FSpeechToAnimNode::PrepareFromOutputControls

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/SpeechToAnimNode.h, строка 65 · prototype

```
void UE::MetaHuman::Pipeline::FSpeechToAnimNode::PrepareFromOutputControls()
```

[Разбор связанной реализации](symbols-0484.md#sym-483183)

<a id="sym-483414"></a>

## UE::MetaHuman::Pipeline::FTongueTrackerNode::FTongueTrackerNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/TongueTrackerNode.h, строка 18 · prototype

```
UE::MetaHuman::Pipeline::FTongueTrackerNode::FTongueTrackerNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483281)

<a id="sym-483415"></a>

## UE::MetaHuman::Pipeline::FTongueTrackerNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/TongueTrackerNode.h, строка 21 · prototype

```
bool UE::MetaHuman::Pipeline::FTongueTrackerNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483284)

<a id="sym-483416"></a>

## UE::MetaHuman::Pipeline::FTongueTrackerNode::PostConversionModifyRawControls

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/TongueTrackerNode.h, строка 24 · prototype

```
bool UE::MetaHuman::Pipeline::FTongueTrackerNode::PostConversionModifyRawControls(TMap<FString,float> & InOutAnimationFrame,FString & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0484.md#sym-483283)

<a id="sym-483417"></a>

## UE::MetaHuman::Pipeline::FJsonTitanTrackerNode::FJsonTitanTrackerNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/TrackerUtilNodes.h, строка 19 · prototype

```
UE_API UE::MetaHuman::Pipeline::FJsonTitanTrackerNode::FJsonTitanTrackerNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483285)

<a id="sym-483418"></a>

## UE::MetaHuman::Pipeline::FJsonTitanTrackerNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/TrackerUtilNodes.h, строка 21 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FJsonTitanTrackerNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483286)

<a id="sym-483419"></a>

## UE::MetaHuman::Pipeline::FJsonTitanTrackerNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/TrackerUtilNodes.h, строка 22 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FJsonTitanTrackerNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483287)

<a id="sym-483420"></a>

## UE::MetaHuman::Pipeline::FJsonTitanTrackerNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/TrackerUtilNodes.h, строка 23 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FJsonTitanTrackerNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483288)

<a id="sym-483421"></a>

## UE::MetaHuman::Pipeline::FJsonTrackerNode::FJsonTrackerNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/TrackerUtilNodes.h, строка 42 · prototype

```
UE_API UE::MetaHuman::Pipeline::FJsonTrackerNode::FJsonTrackerNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483289)

<a id="sym-483422"></a>

## UE::MetaHuman::Pipeline::FJsonTrackerNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/TrackerUtilNodes.h, строка 44 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FJsonTrackerNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483290)

<a id="sym-483423"></a>

## UE::MetaHuman::Pipeline::FJsonTrackerNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/TrackerUtilNodes.h, строка 45 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FJsonTrackerNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483291)

<a id="sym-483424"></a>

## UE::MetaHuman::Pipeline::FJsonTrackerNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/TrackerUtilNodes.h, строка 46 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FJsonTrackerNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483292)

<a id="sym-483425"></a>

## UE::MetaHuman::Pipeline::FOffsetContoursNode::FOffsetContoursNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/TrackerUtilNodes.h, строка 65 · prototype

```
UE_API UE::MetaHuman::Pipeline::FOffsetContoursNode::FOffsetContoursNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483293)

<a id="sym-483426"></a>

## UE::MetaHuman::Pipeline::FOffsetContoursNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/TrackerUtilNodes.h, строка 67 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FOffsetContoursNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483294)

<a id="sym-483427"></a>

## UE::MetaHuman::Pipeline::FOffsetContoursNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/TrackerUtilNodes.h, строка 68 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FOffsetContoursNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483295)

<a id="sym-483428"></a>

## UE::MetaHuman::Pipeline::FSaveContoursToJsonNode::FSaveContoursToJsonNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/TrackerUtilNodes.h, строка 84 · prototype

```
UE_API UE::MetaHuman::Pipeline::FSaveContoursToJsonNode::FSaveContoursToJsonNode(const FString & InName)
```

[Разбор связанной реализации](symbols-0484.md#sym-483296)

<a id="sym-483429"></a>

## UE::MetaHuman::Pipeline::FSaveContoursToJsonNode::Start

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/TrackerUtilNodes.h, строка 86 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FSaveContoursToJsonNode::Start(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483297)

<a id="sym-483430"></a>

## UE::MetaHuman::Pipeline::FSaveContoursToJsonNode::Process

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/TrackerUtilNodes.h, строка 87 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FSaveContoursToJsonNode::Process(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483298)

<a id="sym-483431"></a>

## UE::MetaHuman::Pipeline::FSaveContoursToJsonNode::End

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPipeline/Public/Nodes/TrackerUtilNodes.h, строка 88 · prototype

```
UE_API bool UE::MetaHuman::Pipeline::FSaveContoursToJsonNode::End(const TSharedPtr<FPipelineData> & InPipelineData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483299)

<a id="sym-483432"></a>

## FMetaHumanPhysicalDeviceProvider::GetLUIDs

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Private/Linux/MetaHumanPhysicalDeviceProvider_Linux.cpp, строка 12 · function

```
bool FMetaHumanPhysicalDeviceProvider::GetLUIDs(FString & OutUEPhysicalDeviceLUID,TArray<FString> & OutAllPhysicalDeviceLUIDs)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_LINUX
```

AST · строки 12–32

```
14 Объявляет — IVulkanDynamicRHI* RHI = ((GDynamicRHI && GDynamicRHI->GetInterfaceType() == ERHIInterfaceType::Vulkan) ? GetIVulkanDynamicRHI() : nullptr);
15 Если (!RHI)
17   Вызывает UE_LOGF(LogMetaHumanPlatform, Warning, "Unable to enumerate GPUs - unsupported RHI")
18   Возвращает false
21 Объявляет — uint32 LUID = (uint32) (RHI->RHIGetGraphicsAdapterLUID(RHI->RHIGetVkPhysicalDevice()) & 0x00000000ffffffff);
22 Записывает в OutUEPhysicalDeviceLUID значение FString::Printf(TEXT("%08x"), LUID)
24 Объявляет — const FName& FeatureName = IDepthProcessingMetadataProvider::GetModularFeatureName();
25 Если (IModularFeatures::Get().IsModularFeatureAvailable(FeatureName))
27   Объявляет — IDepthProcessingMetadataProvider& DepthProcessingMetadata = IModularFeatures::Get().GetModularFeature<IDepthProcessingMetadataProvider>(FeatureName);
28   Возвращает DepthProcessingMetadata.ListPhysicalDeviceLUIDs(OutAllPhysicalDeviceLUIDs)
31 Возвращает false
```

<a id="sym-483433"></a>

## FMetaHumanPhysicalDeviceProvider::GetVRAMInMB

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Private/Linux/MetaHumanPhysicalDeviceProvider_Linux.cpp, строка 34 · function

```
int32 FMetaHumanPhysicalDeviceProvider::GetVRAMInMB()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_LINUX
```

AST · строки 34–63

```
36 Объявляет — int32 VRAMInMB = -1;
38 Если (GDynamicRHI && GDynamicRHI->GetInterfaceType() == ERHIInterfaceType::Vulkan)
40   Объявляет — IVulkanDynamicRHI* DynamicRHI = GetIVulkanDynamicRHI();
42   Объявляет — PFN_vkGetPhysicalDeviceMemoryProperties Fn = (PFN_vkGetPhysicalDeviceMemoryProperties)DynamicRHI->RHIGetVkInstanceProcAddr("vkGetPhysicalDeviceMemoryProperties");
43   Если (Fn)
45     Объявляет — VkPhysicalDeviceMemoryProperties MemProps;
46     Вызывает (*Fn)(DynamicRHI->RHIGetVkPhysicalDevice(), &MemProps)
48     Записывает в VRAMInMB значение 0
50     Цикл — for (uint32 HeapIndex = 0; HeapIndex < MemProps.memoryHeapCount; ++HeapIndex)
52       Объявляет — VkMemoryHeap Heap = MemProps.memoryHeaps[HeapIndex];
54       Если (Heap.flags & VK_MEMORY_HEAP_DEVICE_LOCAL_BIT)
56         Обновляет VRAMInMB операцией += с Heap.size / (1024 * 1024)
62 Возвращает VRAMInMB
```

<a id="sym-483434"></a>

## FMetaHumanPhysicalDeviceProvider::GetLUIDs

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Private/Mac/MetaHumanPhysicalDeviceProvider_Mac.cpp, строка 15 · function

```
bool FMetaHumanPhysicalDeviceProvider::GetLUIDs(FString & OutUEPhysicalDeviceLUID,TArray<FString> & OutAllPhysicalDeviceLUIDs)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC
```

AST с фрагментами · строки 15–41

```
17 Если (IsRHIMetal())
19   Объявляет — IMetalDynamicRHI* DynamicRHI = GetIMetalDynamicRHI();
20   Объявляет — id<MTLDevice> MetalDevice = (__bridge id<MTLDevice>)DynamicRHI->RHIGetDevice();
21   Объявляет — const uint64 RegistryId = [MetalDevice registryID];
30   Записывает в OutUEPhysicalDeviceLUID значение FString::Printf(TEXT("%08x"), static_cast<uint32>(RegistryId & 0x00000000ffffffff))
33 Объявляет — const FName& FeatureName = IDepthProcessingMetadataProvider::GetModularFeatureName();
34 Если (IModularFeatures::Get().IsModularFeatureAvailable(FeatureName))
36   Объявляет — IDepthProcessingMetadataProvider& DepthProcessingMetadata = IModularFeatures::Get().GetModularFeature<IDepthProcessingMetadataProvider>(FeatureName);
37   Возвращает DepthProcessingMetadata.ListPhysicalDeviceLUIDs(OutAllPhysicalDeviceLUIDs)
40 Возвращает false
```

<a id="sym-483435"></a>

## FMetaHumanPhysicalDeviceProvider::GetVRAMInMB

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Private/Mac/MetaHumanPhysicalDeviceProvider_Mac.cpp, строка 43 · function

```
int32 FMetaHumanPhysicalDeviceProvider::GetVRAMInMB()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_MAC
```

AST с фрагментами · строки 43–57

```
45 Объявляет — int32 VRAMInMB = -1;
47 Если (IsRHIMetal())
49   Объявляет — IMetalDynamicRHI* DynamicRHI = GetIMetalDynamicRHI();
50   Объявляет — id<MTLDevice> MetalDevice = (__bridge id<MTLDevice>)DynamicRHI->RHIGetDevice();
51   Объявляет — const uint64 Bytes = [MetalDevice recommendedMaxWorkingSetSize];
52   Объявляет — const uint64 MegaBytes = FUnitConversion::Convert(Bytes, EUnit::Bytes, EUnit::Megabytes);
53   Записывает в VRAMInMB значение static_cast<int32>(MegaBytes)
56 Возвращает VRAMInMB
```

<a id="sym-483436"></a>

## FMetaHumanMinSpec::IsSupported

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Private/MetaHumanMinSpec.cpp, строка 28 · function

```
bool FMetaHumanMinSpec::IsSupported()
```

AST · строки 28–58

```
30 Если (!bIsInitialized && GDynamicRHI)
32   Записывает в bIsInitialized значение true
33   Записывает в bIsSupported значение true
35   Объявляет — const FName& FeatureName = IDepthProcessingMetadataProvider::GetModularFeatureName();
37   Если (IModularFeatures::Get().IsModularFeatureAvailable(FeatureName))
39     Если (CVarCheckMinSpec.GetValueOnAnyThread())
41       Объявляет — FString PhysicalDeviceLUID;
42       Объявляет — TArray<FString> PhysicalDeviceLUIDs;
44       Обновляет bIsSupported операцией &= с FMetaHumanPhysicalDeviceProvider::GetLUIDs(PhysicalDeviceLUID, PhysicalDeviceLUIDs) && !PhysicalDeviceLUIDs.IsEmpty()
45       Обновляет bIsSupported операцией &= с FPlatformMisc::NumberOfCoresIncludingHyperthreads() >= 8
46       Обновляет bIsSupported операцией &= с FPlatformMemory::GetPhysicalGBRam() >= 32
47       Обновляет bIsSupported операцией &= с FMetaHumanPhysicalDeviceProvider::GetVRAMInMB() >= 7000
48       Обновляет bIsSupported операцией &= с FMetaHumanSupportedRHI::IsSupported()
50     Иначе
52       Вызывает UE_LOGF(LogMetaHumanPlatform, Display, "Min spec check disabled")
57 Возвращает bIsSupported
```

<a id="sym-483437"></a>

## FMetaHumanMinSpec::GetMinSpec

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Private/MetaHumanMinSpec.cpp, строка 60 · function

```
FText FMetaHumanMinSpec::GetMinSpec()
```

AST · строки 60–63

```
62 Возвращает FText::FromString(FString::Printf(TEXT("8 CPU threads, 32Gb memory, 8Gb VRAM, %s RHI and Vulkan"), *FMetaHumanSupportedRHI::GetSupportedRHINames().ToString()))
```

<a id="sym-483438"></a>

## FMetaHumanMinSpec::Reset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Private/MetaHumanMinSpec.cpp, строка 65 · function

```
void FMetaHumanMinSpec::Reset()
```

Выполняет присваивание bIsInitialized из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в bIsInitialized значение false
```

<a id="sym-483439"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Private/MetaHumanPlatformLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogMetaHumanPlatform)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-483440"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Private/MetaHumanPlatformLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMetaHumanPlatform,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-483441"></a>

## FMetaHumanPlatformModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Private/MetaHumanPlatformModule.cpp, строка 12 · prototype

```
void FMetaHumanPlatformModule::StartupModule()
```

[Разбор связанной реализации](symbols-0484.md#sym-483443)

<a id="sym-483442"></a>

## FMetaHumanPlatformModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Private/MetaHumanPlatformModule.cpp, строка 13 · prototype

```
void FMetaHumanPlatformModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0484.md#sym-483445)

<a id="sym-483443"></a>

## FMetaHumanPlatformModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Private/MetaHumanPlatformModule.cpp, строка 16 · function

```
void FMetaHumanPlatformModule::StartupModule()
```

AST · строки 16–27

```
18 Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(TEXT("mh.Core.CheckMinSpec"));
20 Если (ConsoleVariable)
22   Вызывает ConsoleVariable->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda([](IConsoleVariable*) { FMetaHumanMinSpec::Reset(); }))
```

<a id="sym-483444"></a>

## FMetaHumanPlatformModule::StartupModule::__anon1a5b39490102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Private/MetaHumanPlatformModule.cpp, строка 23 · function

```
FMetaHumanPlatformModule::StartupModule::__anon1a5b39490102(IConsoleVariable*)
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — []
24 Вызывает FMetaHumanMinSpec::Reset()
```

<a id="sym-483445"></a>

## FMetaHumanPlatformModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Private/MetaHumanPlatformModule.cpp, строка 29 · function

```
void FMetaHumanPlatformModule::ShutdownModule()
```

AST · строки 29–37

```
31 Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(TEXT("mh.Core.CheckMinSpec"));
33 Если (ConsoleVariable)
35   Вызывает ConsoleVariable->ClearOnChangedCallback()
```

<a id="sym-483446"></a>

## FMetaHumanPhysicalDeviceProvider::GetLUIDs

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Private/Other/MetaHumanPhysicalDeviceProvider_Other.cpp, строка 20 · function

```
bool FMetaHumanPhysicalDeviceProvider::GetLUIDs(FString & OutUEPhysicalDeviceLUID,TArray<FString> & OutAllPhysicalDeviceLUIDs)
```

Внешние ветви препроцессора по исходному тексту

```
#if !PLATFORM_WINDOWS && !PLATFORM_LINUX && !PLATFORM_MAC
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–23

```
22 Возвращает false
```

<a id="sym-483447"></a>

## FMetaHumanPhysicalDeviceProvider::GetVRAMInMB

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Private/Other/MetaHumanPhysicalDeviceProvider_Other.cpp, строка 25 · function

```
int32 FMetaHumanPhysicalDeviceProvider::GetVRAMInMB()
```

Внешние ветви препроцессора по исходному тексту

```
#if !PLATFORM_WINDOWS && !PLATFORM_LINUX && !PLATFORM_MAC
```

AST · строки 25–28

```
27 Возвращает -1
```

<a id="sym-483448"></a>

## FMetaHumanPhysicalDeviceProvider::GetLUIDs

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Private/Windows/MetaHumanPhysicalDeviceProvider_Windows.cpp, строка 12 · function

```
bool FMetaHumanPhysicalDeviceProvider::GetLUIDs(FString & OutUEPhysicalDeviceLUID,TArray<FString> & OutAllPhysicalDeviceLUIDs)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
```

AST · строки 12–37

```
14 Объявляет — ID3D12DynamicRHI* RHI = ((GDynamicRHI && GDynamicRHI->GetInterfaceType() == ERHIInterfaceType::D3D12) ? GetID3D12DynamicRHI() : nullptr);
15 Если (!RHI)
17   Вызывает UE_LOGF(LogMetaHumanPlatform, Warning, "Unable to enumerate GPUs - unsupported RHI")
18   Возвращает false
21 Объявляет — const TArray<FD3D12MinimalAdapterDesc> Adapters = RHI->RHIGetAdapterDescs();
22 Если (Adapters.Num() != 1)
24   Вызывает UE_LOGF(LogMetaHumanPlatform, Warning, "Unable to enumerate GPUs - multiple adapters")
25   Возвращает false
27 Записывает в OutUEPhysicalDeviceLUID значение FString::Printf(TEXT("%08x"), Adapters[0].Desc.AdapterLuid.LowPart)
29 Объявляет — const FName& FeatureName = IDepthProcessingMetadataProvider::GetModularFeatureName();
30 Если (IModularFeatures::Get().IsModularFeatureAvailable(FeatureName))
32   Объявляет — IDepthProcessingMetadataProvider& DepthProcessingMetadata = IModularFeatures::Get().GetModularFeature<IDepthProcessingMetadataProvider>(FeatureName);
33   Возвращает DepthProcessingMetadata.ListPhysicalDeviceLUIDs(OutAllPhysicalDeviceLUIDs)
36 Возвращает false
```

<a id="sym-483449"></a>

## FMetaHumanPhysicalDeviceProvider::GetVRAMInMB

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Private/Windows/MetaHumanPhysicalDeviceProvider_Windows.cpp, строка 39 · function

```
int32 FMetaHumanPhysicalDeviceProvider::GetVRAMInMB()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
```

AST · строки 39–50

```
41 Объявляет — int32 VRAMInMB = -1;
43 Если (GDynamicRHI && GDynamicRHI->GetInterfaceType() == ERHIInterfaceType::D3D12)
45   Объявляет — ID3D12DynamicRHI* DynamicRHI = GetID3D12DynamicRHI();
46   Записывает в VRAMInMB значение DynamicRHI->RHIGetAdapterDescs()[0].Desc.DedicatedVideoMemory / (1024 * 1024)
49 Возвращает VRAMInMB
```

<a id="sym-483450"></a>

## FMetaHumanMinSpec::IsSupported

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Public/MetaHumanMinSpec.h, строка 15 · prototype

```
UE_API bool FMetaHumanMinSpec::IsSupported()
```

[Разбор связанной реализации](symbols-0484.md#sym-483436)

<a id="sym-483451"></a>

## FMetaHumanMinSpec::GetMinSpec

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Public/MetaHumanMinSpec.h, строка 16 · prototype

```
UE_API FText FMetaHumanMinSpec::GetMinSpec()
```

[Разбор связанной реализации](symbols-0484.md#sym-483437)

<a id="sym-483452"></a>

## FMetaHumanMinSpec::Reset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Public/MetaHumanMinSpec.h, строка 17 · prototype

```
UE_API void FMetaHumanMinSpec::Reset()
```

[Разбор связанной реализации](symbols-0484.md#sym-483438)

<a id="sym-483453"></a>

## FMetaHumanPhysicalDeviceProvider::GetLUIDs

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Public/MetaHumanPhysicalDeviceProvider.h, строка 12 · prototype

```
UE_API bool FMetaHumanPhysicalDeviceProvider::GetLUIDs(FString & OutUEPhysicalDeviceLUID,TArray<FString> & OutAllPhysicalDeviceLUIDs)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0484.md#sym-483432) · [вариант 2](symbols-0484.md#sym-483434) · [вариант 3](symbols-0484.md#sym-483446) · [вариант 4](symbols-0484.md#sym-483448)

<a id="sym-483454"></a>

## FMetaHumanPhysicalDeviceProvider::GetVRAMInMB

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanPlatform/Public/MetaHumanPhysicalDeviceProvider.h, строка 13 · prototype

```
UE_API int32 FMetaHumanPhysicalDeviceProvider::GetVRAMInMB()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0484.md#sym-483433) · [вариант 2](symbols-0484.md#sym-483435) · [вариант 3](symbols-0484.md#sym-483447) · [вариант 4](symbols-0484.md#sym-483449)

<a id="sym-483455"></a>

## FMetaHumanAudioSection::FMetaHumanAudioSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanAudioSection.cpp, строка 5 · function

```
FMetaHumanAudioSection::FMetaHumanAudioSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 5–8

```
6 Инициализирует — : FAudioSection{ InSection, InSequencer }
7 Пустое тело функции.
```

<a id="sym-483456"></a>

## FMetaHumanAudioSection::SectionIsResizable

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanAudioSection.cpp, строка 10 · function

```
bool FMetaHumanAudioSection::SectionIsResizable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 10–13

```
12 Возвращает false
```

<a id="sym-483457"></a>

## FMetaHumanAudioSection::IsReadOnly

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanAudioSection.cpp, строка 15 · function

```
bool FMetaHumanAudioSection::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–18

```
17 Возвращает true
```

<a id="sym-483458"></a>

## UMetaHumanAudioTrack::UMetaHumanAudioTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanAudioTrack.cpp, строка 8 · function

```
UMetaHumanAudioTrack::UMetaHumanAudioTrack(const FObjectInitializer & InObjectInitializer)
```

AST · строки 8–13

```
9 Инициализирует — : Super{ InObjectInitializer }
12 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::None()
```

<a id="sym-483459"></a>

## FMetaHumanAudioTrackEditor::FMetaHumanAudioTrackEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanAudioTrackEditor.cpp, строка 9 · function

```
FMetaHumanAudioTrackEditor::FMetaHumanAudioTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 9–12

```
10 Инициализирует — : FAudioTrackEditor{ InSequencer }
11 Пустое тело функции.
```

<a id="sym-483460"></a>

## FMetaHumanAudioTrackEditor::SupportsSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanAudioTrackEditor.cpp, строка 14 · function

```
bool FMetaHumanAudioTrackEditor::SupportsSequence(class UMovieSceneSequence * InSequence) const
```

AST · строки 14–17

```
16 Возвращает InSequence && InSequence->IsA(UMetaHumanSceneSequence::StaticClass())
```

<a id="sym-483461"></a>

## FMetaHumanAudioTrackEditor::SupportsType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanAudioTrackEditor.cpp, строка 19 · function

```
bool FMetaHumanAudioTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

AST · строки 19–22

```
21 Возвращает TrackClass.Get() && TrackClass.Get()->IsChildOf(UMovieSceneAudioTrack::StaticClass())
```

<a id="sym-483462"></a>

## FMetaHumanAudioTrackEditor::BuildAddTrackMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanAudioTrackEditor.cpp, строка 24 · function

```
void FMetaHumanAudioTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-483463"></a>

## FMetaHumanAudioTrackEditor::BuildOutlinerEditWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanAudioTrackEditor.cpp, строка 28 · function

```
TSharedPtr<SWidget> FMetaHumanAudioTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 28–31

```
30 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-483464"></a>

## FMetaHumanAudioTrackEditor::BuildObjectBindingTrackMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanAudioTrackEditor.cpp, строка 33 · function

```
void FMetaHumanAudioTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-483465"></a>

## FMetaHumanAudioTrackEditor::MakeSectionInterface

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanAudioTrackEditor.cpp, строка 37 · function

```
TSharedRef<ISequencerSection> FMetaHumanAudioTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 37–41

```
39 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()))
40 Возвращает MakeShared<FMetaHumanAudioSection>(SectionObject, GetSequencer())
```

<a id="sym-483466"></a>

## FMetaHumanMediaSection::FMetaHumanMediaSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMediaSection.cpp, строка 12 · function

```
FMetaHumanMediaSection::FMetaHumanMediaSection(UMovieSceneMediaSection & InSection,TSharedPtr<class FTrackEditorThumbnailPool> InThumbnailPool,TSharedPtr<class ISequencer> InSequencer)
```

AST · строки 12–20

```
13 Инициализирует — : FMediaThumbnailSection{ InSection, InThumbnailPool, InSequencer }
15 Объявляет — TArrayView<FMetaHumanMovieSceneChannel*> MetaHumanChannels = InSection.GetChannelProxy().GetChannels<FMetaHumanMovieSceneChannel>();
16 Если (!MetaHumanChannels.IsEmpty())
18   Записывает в KeyContainer значение MetaHumanChannels.Last()
```

<a id="sym-483467"></a>

## FMetaHumanMediaSection::IsReadOnly

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMediaSection.cpp, строка 22 · function

```
bool FMetaHumanMediaSection::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–25

```
24 Возвращает true
```

<a id="sym-483468"></a>

## FMetaHumanMediaSection::SectionIsResizable

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMediaSection.cpp, строка 27 · function

```
bool FMetaHumanMediaSection::SectionIsResizable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–30

```
29 Возвращает false
```

<a id="sym-483469"></a>

## FMetaHumanMediaSection::OnPaintSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMediaSection.cpp, строка 32 · function

```
int32 FMetaHumanMediaSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

AST · строки 32–67

```
34 Объявляет — int32 LayerId = InPainter.LayerId + 1;
35 Объявляет — TSharedPtr<ISequencer> Sequencer = SequencerPtr.Pin();
37 Вызывает FMediaThumbnailSection::OnPaintSection(InPainter)
39 Если (KeyContainer && Sequencer.IsValid())
41   Объявляет — const FGeometry& Geometry = InPainter.SectionGeometry;
42   Объявляет — const FPaintGeometry PaintGeometry = Geometry.ToPaintGeometry();
43   Объявляет — const FVector2f& PaintSize = PaintGeometry.GetLocalSize();
44   Объявляет — static const FSlateBrush* GenericBrush = FCoreStyle::Get().GetBrush("GenericWhiteBox");
46   Объявляет — const FFrameNumber& SectionEndFrame = Section->GetRange().GetUpperBoundValue();
47   Объявляет — FFrameRate TickResolution = Sequencer->GetRootTickResolution();
48   Объявляет — double FrameLength = TickResolution.AsDecimal() / Sequencer->GetRootDisplayRate().AsDecimal();
50   Перебор — for(const FFrameNumber &FrameTime : KeyContainer->GetTimes())
52     Объявляет — const float StartFramePosition = FrameTime.Value * PaintSize.X / SectionEndFrame.Value;
53     Объявляет — const float EndFramePosition = (FrameTime.Value + FrameLength) * PaintSize.X / SectionEndFrame.Value;
54     Объявляет — const float PaintFrameSize = EndFramePosition - StartFramePosition;
56     Объявляет — auto BoxGeometry = InPainter.SectionGeometry.ToPaintGeometry({ StartFramePosition, 0.0f }, FSlateLayoutTransform(FVector2f{ PaintFrameSize, PaintSize.Y }));
57     Вызывает FSlateDrawElement::MakeBox(InPainter.DrawElements, LayerId, BoxGeometry, GenericBrush, ESlateDrawEffect::None, FLinearColor(1.0f, 1.0f, 1.0f, 1.0f))
61 Если (Sequencer.IsValid())
63   Записывает в LayerId значение MetaHumanSectionPainterHelper::PaintExcludedFrames(InPainter, LayerId, Sequencer.Get(), Section)
66 Возвращает LayerId
```

<a id="sym-483470"></a>

## FMetaHumanMediaSection::GetSectionHeight

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMediaSection.cpp, строка 69 · function

```
float FMetaHumanMediaSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & InViewDensity) const
```

AST · строки 69–82

```
71 Объявляет — const float DefaultHeight = FMediaThumbnailSection::GetSectionHeight(InViewDensity);
73 Если (UMetaHumanMovieSceneMediaSection* MediaSection = Cast<UMetaHumanMovieSceneMediaSection>(Section))
75   Если (UMetaHumanMovieSceneMediaTrack* MediaTrack = MediaSection->GetTypedOuter<UMetaHumanMovieSceneMediaTrack>())
77     Возвращает FMath::Min(DefaultHeight, MediaTrack->GetRowHeight())
81 Возвращает DefaultHeight
```

<a id="sym-483471"></a>

## FMetaHumanMediaSection::GetSectionTitle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMediaSection.cpp, строка 84 · function

```
FText FMetaHumanMediaSection::GetSectionTitle() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FText()
```

<a id="sym-483472"></a>

## MetaHumanSectionPainterHelper::PaintExcludedFrames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMediaSection.cpp, строка 100 · function

```
int32 MetaHumanSectionPainterHelper::PaintExcludedFrames(FSequencerSectionPainter & InPainter,int32 InLayerId,ISequencer * InSequencer,UMovieSceneSection * InSection)
```

AST · строки 100–185

```
102 Объявляет — int32 LayerId = InLayerId;
104 Если (UMetaHumanSceneSequence* MetaHumanSceneSequence = Cast<UMetaHumanSceneSequence>(InSequencer->GetRootMovieSceneSequence()))
106   Объявляет — FFrameRate SourceRate;
107   Объявляет — FFrameRangeMap ExcludedFramesMap;
108   Объявляет — int32 MediaStartFrame;
109   Объявляет — TRange<FFrameNumber> ProcessingLimit;
111   Если (MetaHumanSceneSequence->GetExcludedFrameInfo.ExecuteIfBound(SourceRate, ExcludedFramesMap, MediaStartFrame, ProcessingLimit))
113     Объявляет — const FSlateBrush* SingleFrameBrush = FAppStyle::Get().GetBrush("Sequencer.LayerBar.Background");
115     Объявляет — const TRange<FFrameNumber> SectionRange = InSection->GetRange();
116     Объявляет — const FFrameNumber& SectionStartFrame = SectionRange.GetLowerBoundValue();
117     Объявляет — const FFrameNumber& SectionEndFrame = SectionRange.GetUpperBoundValue();
118     Объявляет — const FFrameNumber SectionLength = SectionEndFrame - SectionStartFrame;
120     Объявляет — const FFrameTime SectionStartFrameSourceRate = FFrameRate::TransformTime(SectionStartFrame, InSequencer->GetRootTickResolution(), SourceRate);
122     Объявляет — const FGeometry& Geometry = InPainter.SectionGeometry;
123     Объявляет — const FPaintGeometry PaintGeometry = Geometry.ToPaintGeometry();
124     Объявляет — const FVector2f& PaintSize = PaintGeometry.GetLocalSize();
126     Перебор — for (const TPair<EFrameRangeType, TArray<FFrameRange>>& ExcludedFramesPair : ExcludedFramesMap)
128       Операция — LayerId++
130       Объявляет — const TArray<FFrameRange>& ExcludedFrames = ExcludedFramesPair.Value;
131       Объявляет — const FLinearColor& ExcludedColour = UEColorExcludedFrames[ExcludedFramesPair.Key];
134       Объявляет — const int32 FrameOffset = (ExcludedFramesPair.Key == EFrameRangeType::CaptureExcluded ? MediaStartFrame : 0);
136       Цикл — for (int32 Index = 0; Index < ExcludedFrames.Num(); ++Index)
138         Объявляет — int32 StartFrame = ExcludedFrames[Index].StartFrame;
139         Объявляет — int32 EndFrame = ExcludedFrames[Index].EndFrame;
141         Если (StartFrame < 0 && EndFrame < 0)
143           Переходит к следующей итерации — continue;
146         Если (StartFrame == -1)
148           Записывает в StartFrame значение ProcessingLimit.GetLowerBound().GetValue().Value
150         Иначе
152           Обновляет StartFrame операцией += с FrameOffset
155         Если (EndFrame == -1)
157           Записывает в EndFrame значение ProcessingLimit.GetUpperBound().GetValue().Value - 1
159         Иначе
161           Обновляет EndFrame операцией += с FrameOffset
164         Объявляет — const FFrameTime TickStartFrame = FFrameRate::TransformTime(FFrameTime{ StartFrame - SectionStartFrameSourceRate.GetFrame().Value }, SourceRate, InSequencer->GetRootTickResolution());
165         Объявляет — const FFrameTime TickEndFrame = FFrameRate::TransformTime(FFrameTime{ EndFrame - SectionStartFrameSourceRate.GetFrame().Value + 1 }, SourceRate, InSequencer->GetRootTickResolution());
167         Объявляет — const float StartFramePosition = PaintSize.X * TickStartFrame.FrameNumber.Value / SectionLength.Value;
168         Объявляет — const float EndFramePosition = PaintSize.X * TickEndFrame.FrameNumber.Value / SectionLength.Value;
170         Вызывает FSlateDrawElement::MakeBox( InPainter.DrawElements, LayerId, InPainter.SectionGeometry.ToPaintGeometry( FVector2f{ EndFramePosition - StartFramePosition, PaintSize.Y }, FSlateLayoutTransform(FVector2f{ StartFramePosition, 0 })), SingleFrameBrush, ESlateDrawEffect::InvertAlpha, ExcludedColour )
184 Возвращает LayerId
```

<a id="sym-483473"></a>

## FMetaHumanMediaTrackEditor::FMetaHumanMediaTrackEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMediaTrackEditor.cpp, строка 9 · function

```
FMetaHumanMediaTrackEditor::FMetaHumanMediaTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 9–12

```
10 Инициализирует — : FMediaTrackEditor{ InSequencer }
11 Пустое тело функции.
```

<a id="sym-483474"></a>

## FMetaHumanMediaTrackEditor::SupportsSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMediaTrackEditor.cpp, строка 14 · function

```
bool FMetaHumanMediaTrackEditor::SupportsSequence(class UMovieSceneSequence * InSequence) const
```

AST · строки 14–17

```
16 Возвращает InSequence && InSequence->IsA(UMetaHumanSceneSequence::StaticClass())
```

<a id="sym-483475"></a>

## FMetaHumanMediaTrackEditor::SupportsType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMediaTrackEditor.cpp, строка 19 · function

```
bool FMetaHumanMediaTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

AST · строки 19–22

```
21 Возвращает TrackClass.Get() && TrackClass.Get()->IsChildOf(UMetaHumanMovieSceneMediaTrack::StaticClass())
```

<a id="sym-483476"></a>

## FMetaHumanMediaTrackEditor::BuildAddTrackMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMediaTrackEditor.cpp, строка 24 · function

```
void FMetaHumanMediaTrackEditor::BuildAddTrackMenu(FMenuBuilder &)
```

AST · строки 24–27

```
25 Пустое тело функции.
```

<a id="sym-483477"></a>

## FMetaHumanMediaTrackEditor::BuildOutlinerEditWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMediaTrackEditor.cpp, строка 29 · function

```
TSharedPtr<SWidget> FMetaHumanMediaTrackEditor::BuildOutlinerEditWidget(const FGuid &,UMovieSceneTrack *,const FBuildEditWidgetParams &)
```

AST · строки 29–33

```
32 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-483478"></a>

## FMetaHumanMediaTrackEditor::MakeSectionInterface

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMediaTrackEditor.cpp, строка 35 · function

```
TSharedRef<ISequencerSection> FMetaHumanMediaTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack &,FGuid)
```

AST · строки 35–41

```
37 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()))
39 Объявляет — UMetaHumanMovieSceneMediaSection* MovieSceneMediaSection = CastChecked<UMetaHumanMovieSceneMediaSection>(&SectionObject);
40 Возвращает MakeShareable(new FMetaHumanMediaSection{ *MovieSceneMediaSection, GetThumbnailPool(), GetSequencer() })
```

<a id="sym-483479"></a>

## FMetaHumanMediaTrackEditor::IsResizable

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMediaTrackEditor.cpp, строка 43 · function

```
bool FMetaHumanMediaTrackEditor::IsResizable(UMovieSceneTrack * InTrack) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-483480"></a>

## FMetaHumanMediaTrackEditor::Resize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMediaTrackEditor.cpp, строка 48 · function

```
void FMetaHumanMediaTrackEditor::Resize(float NewSize,UMovieSceneTrack * InTrack)
```

AST · строки 48–62

```
50 Если (UMetaHumanMovieSceneMediaTrack* MediaTrack = Cast<UMetaHumanMovieSceneMediaTrack>(InTrack))
52   Вызывает MediaTrack->Modify()
54   Объявляет — int32 MaxNumRows = 1;
55   Перебор — for (UMovieSceneSection* Section : MediaTrack->GetAllSections())
57     Записывает в MaxNumRows значение FMath::Max(MaxNumRows, Section->GetRowIndex() + 1)
60   Вызывает MediaTrack->SetRowHeight(FMath::RoundToInt(NewSize) / MaxNumRows)
```

<a id="sym-483481"></a>

## FMetaHumanMovieSceneChannel::Evaluate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneChannel.cpp, строка 11 · function

```
bool FMetaHumanMovieSceneChannel::Evaluate(FFrameTime InTime,bool & OutValue) const
```

AST · строки 11–20

```
13 Если (Times.Num() && Times.Contains(InTime.FrameNumber))
15   Объявляет — const int32 Index = FMath::Max(0, Algo::UpperBound(Times, InTime.FrameNumber)-1);
16   Записывает в OutValue значение Values[Index]
17   Возвращает true
19 Возвращает false
```

<a id="sym-483482"></a>

## FMetaHumanMovieSceneChannel::GetKeys

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneChannel.cpp, строка 22 · function

```
void FMetaHumanMovieSceneChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 22–25

```
24 Вызывает GetData().GetKeys(WithinRange, OutKeyTimes, OutKeyHandles)
```

<a id="sym-483483"></a>

## FMetaHumanMovieSceneChannel::GetKeyTimes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneChannel.cpp, строка 27 · function

```
void FMetaHumanMovieSceneChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 27–30

```
29 Вызывает GetData().GetKeyTimes(InHandles, OutKeyTimes)
```

<a id="sym-483484"></a>

## FMetaHumanMovieSceneChannel::SetKeyTimes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneChannel.cpp, строка 32 · function

```
void FMetaHumanMovieSceneChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 32–35

```
34 Вызывает GetData().SetKeyTimes(InHandles, InKeyTimes)
```

<a id="sym-483485"></a>

## FMetaHumanMovieSceneChannel::DuplicateKeys

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneChannel.cpp, строка 37 · function

```
void FMetaHumanMovieSceneChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 37–40

```
39 Вызывает GetData().DuplicateKeys(InHandles, OutNewHandles)
```

<a id="sym-483486"></a>

## FMetaHumanMovieSceneChannel::DeleteKeys

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneChannel.cpp, строка 42 · function

```
void FMetaHumanMovieSceneChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 42–45

```
44 Вызывает GetData().DeleteKeys(InHandles)
```

<a id="sym-483487"></a>

## FMetaHumanMovieSceneChannel::DeleteKeysFrom

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneChannel.cpp, строка 47 · function

```
void FMetaHumanMovieSceneChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 47–60

```
50 Если (GetData().GetTimes().Num() > 0)
52   Объявляет — bool Value = false;
53   Если (Evaluate(InTime, Value))
55     Вызывает GetData().UpdateOrAddKey(InTime, Value)
59 Вызывает GetData().DeleteKeysFrom(InTime, bDeleteKeysBefore)
```

<a id="sym-483488"></a>

## FMetaHumanMovieSceneChannel::RemapTimes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneChannel.cpp, строка 62 · function

```
void FMetaHumanMovieSceneChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 62–65

```
64 Вызывает GetData().RemapTimes(Retimer)
```

<a id="sym-483489"></a>

## FMetaHumanMovieSceneChannel::ComputeEffectiveRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneChannel.cpp, строка 67 · function

```
TRange<FFrameNumber> FMetaHumanMovieSceneChannel::ComputeEffectiveRange() const
```

AST · строки 67–70

```
69 Возвращает GetData().GetTotalRange()
```

<a id="sym-483490"></a>

## FMetaHumanMovieSceneChannel::GetNumKeys

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneChannel.cpp, строка 72 · function

```
int32 FMetaHumanMovieSceneChannel::GetNumKeys() const
```

Возвращает результат Times.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает Times.Num()
```

<a id="sym-483491"></a>

## FMetaHumanMovieSceneChannel::Reset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneChannel.cpp, строка 77 · function

```
void FMetaHumanMovieSceneChannel::Reset()
```

AST · строки 77–83

```
79 Вызывает Times.Reset()
80 Вызывает Values.Reset()
81 Вызывает KeyHandles.Reset()
82 Записывает в bHasDefaultValue значение false
```

<a id="sym-483492"></a>

## FMetaHumanMovieSceneChannel::Optimize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneChannel.cpp, строка 85 · function

```
void FMetaHumanMovieSceneChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

Передаёт управление UE::MovieScene::Optimize с аргументами this, InParameters. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает UE::MovieScene::Optimize(this, InParameters)
```

<a id="sym-483493"></a>

## FMetaHumanMovieSceneChannel::Offset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneChannel.cpp, строка 90 · function

```
void FMetaHumanMovieSceneChannel::Offset(FFrameNumber DeltaPosition)
```

AST · строки 90–93

```
92 Вызывает GetData().Offset(DeltaPosition)
```

<a id="sym-483494"></a>

## FMetaHumanMovieSceneChannel::ClearDefault

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneChannel.cpp, строка 95 · function

```
void FMetaHumanMovieSceneChannel::ClearDefault()
```

Выполняет присваивание bHasDefaultValue из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в bHasDefaultValue значение false
```

<a id="sym-483495"></a>

## FMetaHumanMediaSectionEditorData::FMetaHumanMediaSectionEditorData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneMediaSection.cpp, строка 10 · function

```
FMetaHumanMediaSectionEditorData::FMetaHumanMediaSectionEditorData()
```

AST · строки 10–13

```
12 Вызывает Data.SetIdentifiers("KeyFrame", NSLOCTEXT("MetaHumanMovieSceneMediaSection", "KeyFrameText", "KeyFrame"))
```

<a id="sym-483496"></a>

## UMetaHumanMovieSceneMediaSection::UMetaHumanMovieSceneMediaSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneMediaSection.cpp, строка 18 · function

```
UMetaHumanMovieSceneMediaSection::UMetaHumanMovieSceneMediaSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–21

```
19 Инициализирует — : Super{ ObjectInitializer }
20 Пустое тело функции.
```

<a id="sym-483497"></a>

## UMetaHumanMovieSceneMediaSection::OnKeyAddedEventDelegate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneMediaSection.cpp, строка 23 · function

```
FMovieSceneChannelDataKeyAddedEvent & UMetaHumanMovieSceneMediaSection::OnKeyAddedEventDelegate()
```

Возвращает результат MetaHumanChannel.OnKeyAddedEvent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 23–26

```
25 Возвращает MetaHumanChannel.OnKeyAddedEvent()
```

<a id="sym-483498"></a>

## UMetaHumanMovieSceneMediaSection::OnKeyDeletedEventDelegate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneMediaSection.cpp, строка 28 · function

```
FMovieSceneChannelDataKeyDeletedEvent & UMetaHumanMovieSceneMediaSection::OnKeyDeletedEventDelegate()
```

Возвращает результат MetaHumanChannel.OnKeyDeletedEvent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 28–31

```
30 Возвращает MetaHumanChannel.OnKeyDeletedEvent()
```

<a id="sym-483499"></a>

## UMetaHumanMovieSceneMediaSection::GetMetaHumanChannelRef

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneMediaSection.cpp, строка 33 · function

```
FMetaHumanMovieSceneChannel & UMetaHumanMovieSceneMediaSection::GetMetaHumanChannelRef()
```

Границы Ctags · строки 33–36

```
35 Возвращает MetaHumanChannel
```

<a id="sym-483500"></a>

## UMetaHumanMovieSceneMediaSection::AddChannelToMovieSceneSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneMediaSection.cpp, строка 38 · function

```
void UMetaHumanMovieSceneMediaSection::AddChannelToMovieSceneSection()
```

AST · строки 38–45

```
40 Объявляет — FMovieSceneChannelProxyData Channels;
41 Объявляет — FMetaHumanMediaSectionEditorData EditorData;
43 Вызывает Channels.Add(MetaHumanChannel, EditorData.Data, TMovieSceneExternalValue<bool>())
44 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
```

<a id="sym-483501"></a>

## UMetaHumanMovieSceneMediaTrack::UMetaHumanMovieSceneMediaTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneMediaTrack.cpp, строка 9 · function

```
UMetaHumanMovieSceneMediaTrack::UMetaHumanMovieSceneMediaTrack(const FObjectInitializer & InObjectInitializer)
```

AST · строки 9–21

```
10 Инициализирует — : Super{ InObjectInitializer }
12 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13   Записывает в RowHeight значение MinRowHeight
17 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::None()
20 Записывает в bSynchronousScrubbing значение true
```

<a id="sym-483502"></a>

## UMetaHumanMovieSceneMediaTrack::AddNewMediaSourceOnRow

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneMediaTrack.cpp, строка 23 · function

```
UMovieSceneSection * UMetaHumanMovieSceneMediaTrack::AddNewMediaSourceOnRow(UMediaSource & MediaSource,FFrameNumber Time,int32 RowIndex)
```

AST · строки 23–42

```
25 Объявляет — const float DefaultMediaSectionDuration = 1.0f;
26 Объявляет — FFrameRate TickResolution = GetTypedOuter<UMovieScene>()->GetTickResolution();
27 Объявляет — FFrameTime DurationToUse = DefaultMediaSectionDuration * TickResolution;
30 Объявляет — UMetaHumanMovieSceneMediaSection* NewSection = NewObject<UMetaHumanMovieSceneMediaSection>(this, NAME_None, RF_Transactional);
31 Вызывает check(NewSection)
33 Вызывает NewSection->InitialPlacementOnRow(GetAllSections(), Time, DurationToUse.FrameNumber.Value, RowIndex)
34 Вызывает NewSection->SetMediaSource(&MediaSource)
36 Вызывает AddSection(*NewSection)
38 Вызывает NewSection->AddChannelToMovieSceneSection()
39 Вызывает NewSection->ClearFlags(RF_Transactional)
41 Возвращает NewSection
```

<a id="sym-483503"></a>

## UMetaHumanMovieSceneMediaTrack::SupportsType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneMediaTrack.cpp, строка 44 · function

```
bool UMetaHumanMovieSceneMediaTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 44–47

```
46 Возвращает SectionClass == UMetaHumanMovieSceneMediaTrack::StaticClass()
```

<a id="sym-483504"></a>

## UMetaHumanMovieSceneMediaTrack::RemoveAllAnimationData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneMediaTrack.cpp, строка 49 · function

```
void UMetaHumanMovieSceneMediaTrack::RemoveAllAnimationData()
```

AST · строки 49–56

```
51 Объявляет — const TArray<UMovieSceneSection*> Sections = GetAllSections();
52 Перебор — for (UMovieSceneSection* Section : Sections)
54   Вызывает RemoveSection(*Section)
```

<a id="sym-483505"></a>

## UMetaHumanMovieSceneMediaTrack::GetRowHeight

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneMediaTrack.cpp, строка 59 · function

```
float UMetaHumanMovieSceneMediaTrack::GetRowHeight() const
```

AST · строки 59–62

```
61 Возвращает RowHeight
```

<a id="sym-483506"></a>

## UMetaHumanMovieSceneMediaTrack::SetRowHeight

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanMovieSceneMediaTrack.cpp, строка 64 · function

```
void UMetaHumanMovieSceneMediaTrack::SetRowHeight(int32 NewRowHeight)
```

AST · строки 64–67

```
66 Записывает в RowHeight значение FMath::Max(MinRowHeight, NewRowHeight)
```

<a id="sym-483507"></a>

## UMetaHumanSceneSequence::UMetaHumanSceneSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanSequence.cpp, строка 19 · function

```
UMetaHumanSceneSequence::UMetaHumanSceneSequence(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–23

```
20 Инициализирует — : Super{ ObjectInitializer } , MovieScene{ nullptr }
22 Пустое тело функции.
```

<a id="sym-483508"></a>

## UMetaHumanSceneSequence::BindPossessableObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanSequence.cpp, строка 25 · function

```
void UMetaHumanSceneSequence::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

AST · строки 25–31

```
27 Если (Context != nullptr)
29   Вызывает Bindings.Emplace(ObjectId, &PossessedObject)
```

<a id="sym-483509"></a>

## UMetaHumanSceneSequence::CanPossessObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanSequence.cpp, строка 33 · function

```
bool UMetaHumanSceneSequence::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

AST · строки 33–36

```
35 Возвращает Object.IsA<AActor>() || Object.IsA<UActorComponent>() || Object.IsA<UAnimInstance>()
```

<a id="sym-483510"></a>

## UMetaHumanSceneSequence::LocateBoundObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanSequence.cpp, строка 38 · function

```
void UMetaHumanSceneSequence::LocateBoundObjects(const FGuid & ObjectId,UObject * Context,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 38–44

```
40 Если (Context != nullptr && Bindings.Contains(ObjectId))
42   Вызывает OutObjects.Add(Bindings[ObjectId])
```

<a id="sym-483511"></a>

## UMetaHumanSceneSequence::GetMovieScene

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanSequence.cpp, строка 46 · function

```
UMovieScene * UMetaHumanSceneSequence::GetMovieScene() const
```

AST · строки 46–50

```
48 Вызывает checkf(MovieScene != nullptr, TEXT("Invalid MovieScene"))
49 Возвращает MovieScene
```

<a id="sym-483512"></a>

## UMetaHumanSceneSequence::GetParentObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanSequence.cpp, строка 52 · function

```
UObject * UMetaHumanSceneSequence::GetParentObject(UObject * Object) const
```

AST · строки 52–68

```
54 Если (UActorComponent* Component = Cast<UActorComponent>(Object))
56   Возвращает Component->GetOwner()
59 Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(Object))
61   Если (AnimInstance->GetWorld())
63     Возвращает AnimInstance->GetOwningComponent()
67 Возвращает nullptr
```

<a id="sym-483513"></a>

## UMetaHumanSceneSequence::UnbindPossessableObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanSequence.cpp, строка 70 · function

```
void UMetaHumanSceneSequence::UnbindPossessableObjects(const FGuid & ObjectId)
```

AST · строки 70–76

```
72 Если (Bindings.Contains(ObjectId))
74   Вызывает Bindings.Remove(ObjectId)
```

<a id="sym-483514"></a>

## UMetaHumanSceneSequence::UnbindObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanSequence.cpp, строка 78 · function

```
void UMetaHumanSceneSequence::UnbindObjects(const FGuid &,const TArray<UObject * > &,UObject *)
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-483515"></a>

## UMetaHumanSceneSequence::UnbindInvalidObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanSequence.cpp, строка 82 · function

```
void UMetaHumanSceneSequence::UnbindInvalidObjects(const FGuid &,UObject *)
```

AST · строки 82–84

```
83 Пустое тело функции.
```

<a id="sym-483516"></a>

## UMetaHumanSceneSequence::GetDisplayName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanSequence.cpp, строка 88 · function

```
FText UMetaHumanSceneSequence::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MetaHumanSequence", "DisplayName", "MetaHuman Sequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает NSLOCTEXT("MetaHumanSequence", "DisplayName", "MetaHuman Sequence")
```

<a id="sym-483517"></a>

## UMetaHumanSceneSequence::IsTrackSupportedImpl

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanSequence.cpp, строка 93 · function

```
ETrackSupport UMetaHumanSceneSequence::IsTrackSupportedImpl(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

AST · строки 93–104

```
95 Если (InTrackClass == UMetaHumanMovieSceneMediaTrack::StaticClass() || InTrackClass == UMetaHumanAudioTrack::StaticClass() || InTrackClass == UMovieSceneSkeletalAnimationTrack::StaticClass() || InTrackClass == UMovieSceneControlRigParameterTrack::StaticClass())
100   Возвращает ETrackSupport::Supported
103 Возвращает Super::IsTrackSupportedImpl(InTrackClass)
```

<a id="sym-483518"></a>

## UMetaHumanSceneSequence::SetTickRate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanSequence.cpp, строка 106 · function

```
void UMetaHumanSceneSequence::SetTickRate(UFootageCaptureData * InFootageCaptureData)
```

AST · строки 106–135

```
108 Вызывает check(MovieScene)
117 Объявляет — FFrameRate TickRate = FFrameRate(24000, 1);
119 Если (InFootageCaptureData != nullptr && InFootageCaptureData->IsInitialized(ECaptureDataInitializedCheck::ImageSequencesOnly))
121   Объявляет — FFrameRate FrameRate = InFootageCaptureData->ImageSequences[0]->FrameRateOverride;
123   Если (FrameRate.IsValid())
125     Объявляет — double DecimalFrameRate = FrameRate.AsDecimal();
127     Если (DecimalFrameRate != int32(DecimalFrameRate))
129       Записывает в TickRate значение FrameRate
134 Вызывает MovieScene->SetTickResolutionDirectly(TickRate)
```

<a id="sym-483519"></a>

## FMetaHumanSequencerModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanSequencerModule.cpp, строка 12 · function

```
void FMetaHumanSequencerModule::StartupModule()
```

AST · строки 12–19

```
14 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
15 Записывает в MediaTrackEditorBindingHandle значение SequencerModule.RegisterPropertyTrackEditor<FMetaHumanMediaTrackEditor>()
16 Записывает в AudioTrackEditorBindingHandle значение SequencerModule.RegisterPropertyTrackEditor<FMetaHumanAudioTrackEditor>()
18 Вызывает SequencerModule.RegisterChannelInterface<FMetaHumanMovieSceneChannel>()
```

<a id="sym-483520"></a>

## FMetaHumanSequencerModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanSequencerModule.cpp, строка 21 · function

```
void FMetaHumanSequencerModule::ShutdownModule()
```

AST · строки 21–28

```
23 Если (ISequencerModule* SequencerModulePtr = FModuleManager::Get().GetModulePtr<ISequencerModule>("Sequencer"))
25   Вызывает SequencerModulePtr->UnRegisterTrackEditor(MediaTrackEditorBindingHandle)
26   Вызывает SequencerModulePtr->UnRegisterTrackEditor(AudioTrackEditorBindingHandle)
```

<a id="sym-483521"></a>

## FMetaHumanSequencerPlaybackContext::GetPlaybackContext

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanSequencerPlaybackContext.cpp, строка 6 · function

```
UObject * FMetaHumanSequencerPlaybackContext::GetPlaybackContext() const
```

AST · строки 6–18

```
8 Объявляет — UWorld* Context = WeakCurrentContext.Get();
9 Если (Context != nullptr)
11   Возвращает Context
14 Записывает в Context значение ComputePlaybackContext()
15 Вызывает check(Context)
16 Записывает в WeakCurrentContext значение Context
17 Возвращает Context
```

<a id="sym-483522"></a>

## FMetaHumanSequencerPlaybackContext::ComputePlaybackContext

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Private/MetaHumanSequencerPlaybackContext.cpp, строка 20 · function

```
UWorld * FMetaHumanSequencerPlaybackContext::ComputePlaybackContext() const
```

AST · строки 20–43

```
22 Объявляет — UWorld* EditorWorld = nullptr;
24 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
26   Если (Context.WorldType == EWorldType::PIE)
28     Объявляет — UWorld* ThisWorld = Context.World();
29     Если (ThisWorld)
31       Записывает в EditorWorld значение ThisWorld
32       Выходит из ближайшего цикла или switch — break;
35   Иначе
35     Если (Context.WorldType == EWorldType::Editor)
37       Записывает в EditorWorld значение Context.World()
41 Вызывает check(EditorWorld)
42 Возвращает EditorWorld
```

<a id="sym-483523"></a>

## FMetaHumanAudioSection::FMetaHumanAudioSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanAudioSection.h, строка 11 · prototype

```
FMetaHumanAudioSection::FMetaHumanAudioSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0484.md#sym-483455)

<a id="sym-483524"></a>

## FMetaHumanAudioSection::SectionIsResizable

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanAudioSection.h, строка 14 · prototype

```
bool FMetaHumanAudioSection::SectionIsResizable() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483456)

Комментарий исходника

```
ISequencerSectionInterface
```

<a id="sym-483525"></a>

## FMetaHumanAudioSection::IsReadOnly

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanAudioSection.h, строка 15 · prototype

```
bool FMetaHumanAudioSection::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483457)

<a id="sym-483526"></a>

## UMetaHumanAudioTrack::UMetaHumanAudioTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanAudioTrack.h, строка 20 · prototype

```
UMetaHumanAudioTrack::UMetaHumanAudioTrack(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0484.md#sym-483458)

<a id="sym-483527"></a>

## FMetaHumanAudioTrackEditor::CreateTrackEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanAudioTrackEditor.h, строка 16 · function

```
TSharedRef<ISequencerTrackEditor> FMetaHumanAudioTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InOwningSequencer)
```

Возвращает результат MakeShareable с аргументами new FMetaHumanAudioTrackEditor{ InOwningSequencer }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FMetaHumanAudioTrackEditor{ InOwningSequencer })
```

<a id="sym-483528"></a>

## FMetaHumanAudioTrackEditor::GetAnimatedPropertyTypes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanAudioTrackEditor.h, строка 25 · function

```
TArray<FAnimatedPropertyKey,TInlineAllocator<1>> FMetaHumanAudioTrackEditor::GetAnimatedPropertyTypes()
```

AST · строки 25–28

```
27 Возвращает TArray<FAnimatedPropertyKey, TInlineAllocator<1>>{}
```

<a id="sym-483529"></a>

## FMetaHumanAudioTrackEditor::FMetaHumanAudioTrackEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanAudioTrackEditor.h, строка 30 · prototype

```
FMetaHumanAudioTrackEditor::FMetaHumanAudioTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0484.md#sym-483459)

<a id="sym-483530"></a>

## FMetaHumanAudioTrackEditor::SupportsSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanAudioTrackEditor.h, строка 33 · prototype

```
bool FMetaHumanAudioTrackEditor::SupportsSequence(class UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483460)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-483531"></a>

## FMetaHumanAudioTrackEditor::SupportsType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanAudioTrackEditor.h, строка 34 · prototype

```
bool FMetaHumanAudioTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483461)

<a id="sym-483532"></a>

## FMetaHumanAudioTrackEditor::BuildObjectBindingTrackMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanAudioTrackEditor.h, строка 35 · prototype

```
void FMetaHumanAudioTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0484.md#sym-483464)

<a id="sym-483533"></a>

## FMetaHumanAudioTrackEditor::BuildAddTrackMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanAudioTrackEditor.h, строка 36 · prototype

```
void FMetaHumanAudioTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0484.md#sym-483462)

<a id="sym-483534"></a>

## FMetaHumanAudioTrackEditor::BuildOutlinerEditWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanAudioTrackEditor.h, строка 37 · prototype

```
TSharedPtr<SWidget> FMetaHumanAudioTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0484.md#sym-483463)

<a id="sym-483535"></a>

## FMetaHumanAudioTrackEditor::MakeSectionInterface

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanAudioTrackEditor.h, строка 38 · prototype

```
TSharedRef<ISequencerSection> FMetaHumanAudioTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0484.md#sym-483465)

<a id="sym-483536"></a>

## FMetaHumanMediaSection::FMetaHumanMediaSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMediaSection.h, строка 22 · prototype

```
UE_API FMetaHumanMediaSection::FMetaHumanMediaSection(UMovieSceneMediaSection & InSection,TSharedPtr<class FTrackEditorThumbnailPool> InThumbnailPool,TSharedPtr<class ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0484.md#sym-483466)

<a id="sym-483537"></a>

## FMetaHumanMediaSection::IsReadOnly

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMediaSection.h, строка 25 · prototype

```
UE_API bool FMetaHumanMediaSection::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483467)

Комментарий исходника

```
~ ISequencerSection interface
```

<a id="sym-483538"></a>

## FMetaHumanMediaSection::SectionIsResizable

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMediaSection.h, строка 26 · prototype

```
UE_API bool FMetaHumanMediaSection::SectionIsResizable() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483468)

<a id="sym-483539"></a>

## FMetaHumanMediaSection::OnPaintSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMediaSection.h, строка 27 · prototype

```
UE_API int32 FMetaHumanMediaSection::OnPaintSection(FSequencerSectionPainter & InPainter) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483469)

<a id="sym-483540"></a>

## FMetaHumanMediaSection::GetSectionHeight

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMediaSection.h, строка 28 · prototype

```
UE_API float FMetaHumanMediaSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & InViewDensity) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483470)

<a id="sym-483541"></a>

## FMetaHumanMediaSection::GetSectionTitle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMediaSection.h, строка 29 · prototype

```
UE_API FText FMetaHumanMediaSection::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483471)

<a id="sym-483542"></a>

## MetaHumanSectionPainterHelper::PaintExcludedFrames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMediaSection.h, строка 41 · prototype

```
int32 MetaHumanSectionPainterHelper::PaintExcludedFrames(FSequencerSectionPainter & InPainter,int32 InLayerId,ISequencer * InSequencer,UMovieSceneSection * InSection)
```

[Разбор связанной реализации](symbols-0484.md#sym-483472)

<a id="sym-483543"></a>

## FMetaHumanMediaTrackEditor::CreateTrackEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMediaTrackEditor.h, строка 23 · function

```
TSharedRef<ISequencerTrackEditor> FMetaHumanMediaTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InOwningSequencer)
```

AST · строки 23–26

```
25 Возвращает MakeShared<FMetaHumanMediaTrackEditor>(InOwningSequencer)
```

<a id="sym-483544"></a>

## FMetaHumanMediaTrackEditor::FMetaHumanMediaTrackEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMediaTrackEditor.h, строка 28 · prototype

```
UE_API FMetaHumanMediaTrackEditor::FMetaHumanMediaTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0484.md#sym-483473)

<a id="sym-483545"></a>

## FMetaHumanMediaTrackEditor::SupportsSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMediaTrackEditor.h, строка 31 · prototype

```
UE_API bool FMetaHumanMediaTrackEditor::SupportsSequence(class UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483474)

Комментарий исходника

```
~ FMovieSceneTrackEditor interface
```

<a id="sym-483546"></a>

## FMetaHumanMediaTrackEditor::SupportsType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMediaTrackEditor.h, строка 32 · prototype

```
UE_API bool FMetaHumanMediaTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> TrackClass) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483475)

<a id="sym-483547"></a>

## FMetaHumanMediaTrackEditor::BuildAddTrackMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMediaTrackEditor.h, строка 33 · prototype

```
UE_API void FMetaHumanMediaTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0484.md#sym-483476)

<a id="sym-483548"></a>

## FMetaHumanMediaTrackEditor::BuildOutlinerEditWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMediaTrackEditor.h, строка 34 · prototype

```
UE_API TSharedPtr<SWidget> FMetaHumanMediaTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0484.md#sym-483477)

<a id="sym-483549"></a>

## FMetaHumanMediaTrackEditor::MakeSectionInterface

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMediaTrackEditor.h, строка 35 · prototype

```
UE_API TSharedRef<ISequencerSection> FMetaHumanMediaTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0484.md#sym-483478)

<a id="sym-483550"></a>

## FMetaHumanMediaTrackEditor::IsResizable

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMediaTrackEditor.h, строка 36 · prototype

```
UE_API bool FMetaHumanMediaTrackEditor::IsResizable(UMovieSceneTrack * InTrack) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483479)

<a id="sym-483551"></a>

## FMetaHumanMediaTrackEditor::Resize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMediaTrackEditor.h, строка 37 · prototype

```
UE_API void FMetaHumanMediaTrackEditor::Resize(float NewSize,UMovieSceneTrack * InTrack)
```

[Разбор связанной реализации](symbols-0484.md#sym-483480)

<a id="sym-483552"></a>

## FMetaHumanMovieSceneChannel::FMetaHumanMovieSceneChannel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 27 · function

```
FMetaHumanMovieSceneChannel::FMetaHumanMovieSceneChannel()
```

AST · строки 27–29

```
28 Инициализирует — : DefaultValue(), bHasDefaultValue(false)
29 Пустое тело функции.
```

<a id="sym-483553"></a>

## FMetaHumanMovieSceneChannel::GetData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 36 · function

```
TMovieSceneChannelData<bool> FMetaHumanMovieSceneChannel::GetData()
```

AST · строки 36–39

```
38 Возвращает TMovieSceneChannelData<bool>(&Times, &Values, this, &KeyHandles)
```

<a id="sym-483554"></a>

## FMetaHumanMovieSceneChannel::GetData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 46 · function

```
TMovieSceneChannelData<const bool> FMetaHumanMovieSceneChannel::GetData() const
```

AST · строки 46–49

```
48 Возвращает TMovieSceneChannelData<const bool>(&Times, &Values)
```

<a id="sym-483555"></a>

## FMetaHumanMovieSceneChannel::GetTimes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 54 · function

```
TArrayView<const FFrameNumber> FMetaHumanMovieSceneChannel::GetTimes() const
```

AST · строки 54–57

```
56 Возвращает Times
```

<a id="sym-483556"></a>

## FMetaHumanMovieSceneChannel::GetValues

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 62 · function

```
TArrayView<const bool> FMetaHumanMovieSceneChannel::GetValues() const
```

AST · строки 62–65

```
64 Возвращает Values
```

<a id="sym-483557"></a>

## FMetaHumanMovieSceneChannel::HasAnyData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 70 · function

```
bool FMetaHumanMovieSceneChannel::HasAnyData() const
```

AST · строки 70–73

```
72 Возвращает Times.Num() != 0 || bHasDefaultValue == true
```

<a id="sym-483558"></a>

## FMetaHumanMovieSceneChannel::Evaluate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 82 · prototype

```
UE_API bool FMetaHumanMovieSceneChannel::Evaluate(FFrameTime InTime,bool & OutValue) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483481)

Комментарий исходника

```
Evaluate this channel

@param InTime     The time to evaluate at
@param OutValue   A value to receive the result
@return true if the channel was evaluated successfully, false otherwise
```

<a id="sym-483559"></a>

## FMetaHumanMovieSceneChannel::GetKeys

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 87 · prototype

```
UE_API void FMetaHumanMovieSceneChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

[Разбор связанной реализации](symbols-0484.md#sym-483482)

Комментарий исходника

```
~ FMovieSceneChannel Interface
```

<a id="sym-483560"></a>

## FMetaHumanMovieSceneChannel::GetKeyTimes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 88 · prototype

```
UE_API void FMetaHumanMovieSceneChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

[Разбор связанной реализации](symbols-0484.md#sym-483483)

<a id="sym-483561"></a>

## FMetaHumanMovieSceneChannel::SetKeyTimes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 89 · prototype

```
UE_API void FMetaHumanMovieSceneChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

[Разбор связанной реализации](symbols-0484.md#sym-483484)

<a id="sym-483562"></a>

## FMetaHumanMovieSceneChannel::DuplicateKeys

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 90 · prototype

```
UE_API void FMetaHumanMovieSceneChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

[Разбор связанной реализации](symbols-0484.md#sym-483485)

<a id="sym-483563"></a>

## FMetaHumanMovieSceneChannel::DeleteKeys

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 91 · prototype

```
UE_API void FMetaHumanMovieSceneChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

[Разбор связанной реализации](symbols-0484.md#sym-483486)

<a id="sym-483564"></a>

## FMetaHumanMovieSceneChannel::DeleteKeysFrom

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 92 · prototype

```
UE_API void FMetaHumanMovieSceneChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-0484.md#sym-483487)

<a id="sym-483565"></a>

## FMetaHumanMovieSceneChannel::RemapTimes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 93 · prototype

```
UE_API void FMetaHumanMovieSceneChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-0484.md#sym-483488)

<a id="sym-483566"></a>

## FMetaHumanMovieSceneChannel::ComputeEffectiveRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 94 · prototype

```
UE_API TRange<FFrameNumber> FMetaHumanMovieSceneChannel::ComputeEffectiveRange() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483489)

<a id="sym-483567"></a>

## FMetaHumanMovieSceneChannel::GetNumKeys

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 95 · prototype

```
UE_API int32 FMetaHumanMovieSceneChannel::GetNumKeys() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483490)

<a id="sym-483568"></a>

## FMetaHumanMovieSceneChannel::Reset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 96 · prototype

```
UE_API void FMetaHumanMovieSceneChannel::Reset()
```

[Разбор связанной реализации](symbols-0484.md#sym-483491)

<a id="sym-483569"></a>

## FMetaHumanMovieSceneChannel::Offset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 97 · prototype

```
UE_API void FMetaHumanMovieSceneChannel::Offset(FFrameNumber DeltaPosition)
```

[Разбор связанной реализации](symbols-0484.md#sym-483493)

<a id="sym-483570"></a>

## FMetaHumanMovieSceneChannel::Optimize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 98 · prototype

```
UE_API void FMetaHumanMovieSceneChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

[Разбор связанной реализации](symbols-0484.md#sym-483492)

<a id="sym-483571"></a>

## FMetaHumanMovieSceneChannel::ClearDefault

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 99 · prototype

```
UE_API void FMetaHumanMovieSceneChannel::ClearDefault()
```

[Разбор связанной реализации](symbols-0484.md#sym-483494)

<a id="sym-483572"></a>

## FMetaHumanMovieSceneChannel::SetDefault

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 108 · function

```
void FMetaHumanMovieSceneChannel::SetDefault(bool InDefaultValue)
```

AST · строки 108–112

```
110 Записывает в bHasDefaultValue значение true
111 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-483573"></a>

## FMetaHumanMovieSceneChannel::GetDefault

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 119 · function

```
TOptional<bool> FMetaHumanMovieSceneChannel::GetDefault() const
```

AST · строки 119–122

```
121 Возвращает bHasDefaultValue ? TOptional<bool>(DefaultValue) : TOptional<bool>()
```

<a id="sym-483574"></a>

## FMetaHumanMovieSceneChannel::RemoveDefault

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneChannel.h, строка 127 · function

```
void FMetaHumanMovieSceneChannel::RemoveDefault()
```

Выполняет присваивание bHasDefaultValue из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–130

```
129 Записывает в bHasDefaultValue значение false
```

<a id="sym-483575"></a>

## UMetaHumanMovieSceneMediaSection::UMetaHumanMovieSceneMediaSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneMediaSection.h, строка 23 · prototype

```
UE_API UMetaHumanMovieSceneMediaSection::UMetaHumanMovieSceneMediaSection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0484.md#sym-483496)

<a id="sym-483576"></a>

## UMetaHumanMovieSceneMediaSection::OnKeyAddedEventDelegate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneMediaSection.h, строка 25 · prototype

```
UE_API FMovieSceneChannelDataKeyAddedEvent & UMetaHumanMovieSceneMediaSection::OnKeyAddedEventDelegate()
```

[Разбор связанной реализации](symbols-0484.md#sym-483497)

<a id="sym-483577"></a>

## UMetaHumanMovieSceneMediaSection::OnKeyDeletedEventDelegate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneMediaSection.h, строка 26 · prototype

```
UE_API FMovieSceneChannelDataKeyDeletedEvent & UMetaHumanMovieSceneMediaSection::OnKeyDeletedEventDelegate()
```

[Разбор связанной реализации](symbols-0484.md#sym-483498)

<a id="sym-483578"></a>

## UMetaHumanMovieSceneMediaSection::GetMetaHumanChannelRef

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneMediaSection.h, строка 28 · prototype

```
UE_API FMetaHumanMovieSceneChannel & UMetaHumanMovieSceneMediaSection::GetMetaHumanChannelRef()
```

[Разбор связанной реализации](symbols-0484.md#sym-483499)

<a id="sym-483579"></a>

## UMetaHumanMovieSceneMediaSection::AddChannelToMovieSceneSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneMediaSection.h, строка 30 · prototype

```
UE_API void UMetaHumanMovieSceneMediaSection::AddChannelToMovieSceneSection()
```

[Разбор связанной реализации](symbols-0484.md#sym-483500)

<a id="sym-483580"></a>

## UMetaHumanMovieSceneMediaTrack::UMetaHumanMovieSceneMediaTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneMediaTrack.h, строка 21 · prototype

```
UE_API UMetaHumanMovieSceneMediaTrack::UMetaHumanMovieSceneMediaTrack(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0484.md#sym-483501)

<a id="sym-483581"></a>

## UMetaHumanMovieSceneMediaTrack::AddNewMediaSourceOnRow

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneMediaTrack.h, строка 24 · prototype

```
UE_API UMovieSceneSection * UMetaHumanMovieSceneMediaTrack::AddNewMediaSourceOnRow(UMediaSource & MediaSource,FFrameNumber Time,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0484.md#sym-483502)

Комментарий исходника

```
~ UMovieSceneMediaTrack interface
```

<a id="sym-483582"></a>

## UMetaHumanMovieSceneMediaTrack::SupportsType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneMediaTrack.h, строка 25 · prototype

```
UE_API bool UMetaHumanMovieSceneMediaTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483503)

<a id="sym-483583"></a>

## UMetaHumanMovieSceneMediaTrack::RemoveAllAnimationData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneMediaTrack.h, строка 26 · prototype

```
UE_API void UMetaHumanMovieSceneMediaTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-0484.md#sym-483504)

<a id="sym-483584"></a>

## UMetaHumanMovieSceneMediaTrack::GetRowHeight

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneMediaTrack.h, строка 35 · prototype

```
UE_API float UMetaHumanMovieSceneMediaTrack::GetRowHeight() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483505)

Комментарий исходника

```
Get the height of this track's rows
```

<a id="sym-483585"></a>

## UMetaHumanMovieSceneMediaTrack::SetRowHeight

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanMovieSceneMediaTrack.h, строка 40 · prototype

```
UE_API void UMetaHumanMovieSceneMediaTrack::SetRowHeight(int32 NewRowHeight)
```

[Разбор связанной реализации](symbols-0484.md#sym-483506)

Комментарий исходника

```
Set the height of this track's rows
```

<a id="sym-483586"></a>

## UMetaHumanSceneSequence::UMetaHumanSceneSequence

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanSequence.h, строка 22 · prototype

```
UE_API UMetaHumanSceneSequence::UMetaHumanSceneSequence(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0484.md#sym-483507)

<a id="sym-483587"></a>

## UMetaHumanSceneSequence::BindPossessableObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanSequence.h, строка 25 · prototype

```
UE_API void UMetaHumanSceneSequence::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

[Разбор связанной реализации](symbols-0484.md#sym-483508)

Комментарий исходника

```
~ UMovieSceneSequence interface
```

<a id="sym-483588"></a>

## UMetaHumanSceneSequence::CanPossessObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanSequence.h, строка 26 · prototype

```
UE_API bool UMetaHumanSceneSequence::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483509)

<a id="sym-483589"></a>

## UMetaHumanSceneSequence::LocateBoundObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanSequence.h, строка 27 · prototype

```
UE_API void UMetaHumanSceneSequence::LocateBoundObjects(const FGuid & ObjectId,UObject * Context,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483510)

<a id="sym-483590"></a>

## UMetaHumanSceneSequence::GetMovieScene

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanSequence.h, строка 28 · prototype

```
UE_API UMovieScene * UMetaHumanSceneSequence::GetMovieScene() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483511)

<a id="sym-483591"></a>

## UMetaHumanSceneSequence::GetParentObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanSequence.h, строка 29 · prototype

```
UE_API UObject * UMetaHumanSceneSequence::GetParentObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483512)

<a id="sym-483592"></a>

## UMetaHumanSceneSequence::UnbindPossessableObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanSequence.h, строка 30 · prototype

```
UE_API void UMetaHumanSceneSequence::UnbindPossessableObjects(const FGuid & ObjectId)
```

[Разбор связанной реализации](symbols-0484.md#sym-483513)

<a id="sym-483593"></a>

## UMetaHumanSceneSequence::UnbindObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanSequence.h, строка 31 · prototype

```
UE_API void UMetaHumanSceneSequence::UnbindObjects(const FGuid & ObjectId,const TArray<UObject * > & InObjects,UObject * Context)
```

[Разбор связанной реализации](symbols-0484.md#sym-483514)

<a id="sym-483594"></a>

## UMetaHumanSceneSequence::UnbindInvalidObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanSequence.h, строка 32 · prototype

```
UE_API void UMetaHumanSceneSequence::UnbindInvalidObjects(const FGuid & ObjectId,UObject * Context)
```

[Разбор связанной реализации](symbols-0484.md#sym-483515)

<a id="sym-483595"></a>

## UMetaHumanSceneSequence::GetDisplayName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanSequence.h, строка 35 · prototype

```
UE_API FText UMetaHumanSceneSequence::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483516)

<a id="sym-483596"></a>

## UMetaHumanSceneSequence::IsTrackSupportedImpl

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanSequence.h, строка 36 · prototype

```
UE_API ETrackSupport UMetaHumanSceneSequence::IsTrackSupportedImpl(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483517)

<a id="sym-483597"></a>

## UMetaHumanSceneSequence::SetTickRate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanSequence.h, строка 37 · prototype

```
UE_API void UMetaHumanSceneSequence::SetTickRate(class UFootageCaptureData * InFootageCaptureData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483518)

<a id="sym-483598"></a>

## UMetaHumanSceneSequence::DECLARE_DELEGATE_FourParams

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanSequence.h, строка 45 · prototype

```
UMetaHumanSceneSequence::DECLARE_DELEGATE_FourParams(FGetExcludedFrameInfo,FFrameRate & OutSourceRate,FFrameRangeMap & OutExcludedFramesMap,int32 & OutMediaStartFrame,TRange<FFrameNumber> & OutProcessingLimit)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FGetExcludedFrameInfo,FFrameRate & OutSourceRate,FFrameRangeMap & OutExcludedFramesMap,int32 & OutMediaStartFrame,TRange<FFrameNumber> & OutProcessingLimit). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-483599"></a>

## FMetaHumanSequencerModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanSequencerModule.h, строка 14 · prototype

```
void FMetaHumanSequencerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0484.md#sym-483519)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-483600"></a>

## FMetaHumanSequencerModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanSequencerModule.h, строка 15 · prototype

```
void FMetaHumanSequencerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0484.md#sym-483520)

<a id="sym-483601"></a>

## FMetaHumanSequencerPlaybackContext::GetPlaybackContext

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanSequencerPlaybackContext.h, строка 14 · prototype

```
UE_API UObject * FMetaHumanSequencerPlaybackContext::GetPlaybackContext() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483521)

<a id="sym-483602"></a>

## FMetaHumanSequencerPlaybackContext::ComputePlaybackContext

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSequencer/Public/MetaHumanSequencerPlaybackContext.h, строка 17 · prototype

```
UE_API class UWorld * FMetaHumanSequencerPlaybackContext::ComputePlaybackContext() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483522)

<a id="sym-483603"></a>

## FAudioDrivenAnimationModels::FAudioDrivenAnimationModels

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/AudioDrivenAnimationConfig.cpp, строка 7 · function

```
FAudioDrivenAnimationModels::FAudioDrivenAnimationModels()
```

AST · строки 7–11

```
9 Записывает в AudioEncoder значение TEXT("/MetaHuman/Speech2Face/NNE_AudioDrivenAnimation_AudioEncoder.NNE_AudioDrivenAnimation_AudioEncoder")
10 Записывает в AnimationDecoder значение TEXT("/MetaHuman/Speech2Face/NNE_AudioDrivenAnimation_AnimationDecoder.NNE_AudioDrivenAnimation_AnimationDecoder")
```

<a id="sym-483604"></a>

## UE::MetaHuman::Private::FAudioSolveOverridesPropertyTypeCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/AudioDrivenAnimationCustomizations.cpp, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> UE::MetaHuman::Private::FAudioSolveOverridesPropertyTypeCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FAudioSolveOverridesPropertyTypeCustomization>()
```

<a id="sym-483605"></a>

## UE::MetaHuman::Private::FAudioSolveOverridesPropertyTypeCustomization::CustomizeHeader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/AudioDrivenAnimationCustomizations.cpp, строка 18 · function

```
void UE::MetaHuman::Private::FAudioSolveOverridesPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 18–23

```
20 Операция — HeaderRow .NameContent()[StructPropertyHandle->CreatePropertyNameWidget()] .ValueContent()[StructPropertyHandle->CreatePropertyValueWidget()]
```

<a id="sym-483606"></a>

## UE::MetaHuman::Private::FAudioSolveOverridesPropertyTypeCustomization::CustomizeChildren

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/AudioDrivenAnimationCustomizations.cpp, строка 25 · function

```
void UE::MetaHuman::Private::FAudioSolveOverridesPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 25–63

```
27 Объявляет — TSharedRef<IPropertyHandle> MoodPropertyHandle = StructPropertyHandle->GetChildHandle( GET_MEMBER_NAME_CHECKED(FAudioDrivenAnimationSolveOverrides, Mood) ).ToSharedRef();
31 Операция — StructBuilder.AddProperty(MoodPropertyHandle) .CustomWidget() .NameContent()[MoodPropertyHandle->CreatePropertyNameWidget()] .ValueContent() [ SNew(SAudioDrivenAnimationMood, true, MoodPropertyHandle) ]
39 Объявляет — TSharedRef<IPropertyHandle> MoodIntensityPropertyHandle = StructPropertyHandle->GetChildHandle( GET_MEMBER_NAME_CHECKED(FAudioDrivenAnimationSolveOverrides, MoodIntensity) ).ToSharedRef();
43 Вызывает StructBuilder .AddProperty(MoodIntensityPropertyHandle) .IsEnabled( MakeAttributeLambda( [MoodPropertyHandle]() { uint8 MoodPropertyValue; const FPropertyAccess::Result Result = MoodPropertyHandle->GetValue(MoodPropertyValue); if (Result == FPropertyAccess::Success) { EAudioDrivenAnimationMood Mood = static_cast<EAudioDrivenAnimationMood>(MoodPropertyValue); // We disable the mood intensity property for the neutral mood, it has no meaning there. return Mood != EAudioDrivenAnimationMood::Neutral; } return false; } ) )
```

<a id="sym-483607"></a>

## UE::MetaHuman::Private::FAudioSolveOverridesPropertyTypeCustomization::CustomizeChildren::__anon773458180102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/AudioDrivenAnimationCustomizations.cpp, строка 48 · function

```
UE::MetaHuman::Private::FAudioSolveOverridesPropertyTypeCustomization::CustomizeChildren::__anon773458180102()
```

Лямбда AST · строки 48–60

```
47 Захват лямбды — [MoodPropertyHandle]
49 Объявляет — uint8 MoodPropertyValue;
50 Объявляет — const FPropertyAccess::Result Result = MoodPropertyHandle->GetValue(MoodPropertyValue);
52 Если (Result == FPropertyAccess::Success)
54   Объявляет — EAudioDrivenAnimationMood Mood = static_cast<EAudioDrivenAnimationMood>(MoodPropertyValue);
56   Возвращает Mood != EAudioDrivenAnimationMood::Neutral
59 Возвращает false
```

<a id="sym-483608"></a>

## UE::MetaHuman::Private::FAudioSolveOverridesPropertyTypeCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/AudioDrivenAnimationCustomizations.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::MetaHuman::Private::FAudioSolveOverridesPropertyTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0484.md#sym-483604)

<a id="sym-483609"></a>

## UE::MetaHuman::Private::FAudioSolveOverridesPropertyTypeCustomization::CustomizeHeader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/AudioDrivenAnimationCustomizations.h, строка 20 · prototype

```
void UE::MetaHuman::Private::FAudioSolveOverridesPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0484.md#sym-483605)

<a id="sym-483610"></a>

## UE::MetaHuman::Private::FAudioSolveOverridesPropertyTypeCustomization::CustomizeChildren

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/AudioDrivenAnimationCustomizations.h, строка 21 · prototype

```
void UE::MetaHuman::Private::FAudioSolveOverridesPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0484.md#sym-483606)

<a id="sym-483611"></a>

## UE::MetaHuman::__anon5a55c7130102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/DataDefs.h, строка 114 · function

```
UE::MetaHuman::__anon5a55c7130102()
```

Лямбда AST · строки 114–126

```
113 Захват лямбды — []
115 Объявляет — TMap<FString, FString> Table;
117 Вызывает Table.Add(TEXT("HeadTranslationX"), TEXT("mha_head_ik_ctrl.tx"))
118 Вызывает Table.Add(TEXT("HeadTranslationY"), TEXT("mha_head_ik_ctrl.ty"))
119 Вызывает Table.Add(TEXT("HeadTranslationZ"), TEXT("mha_head_ik_ctrl.tz"))
121 Вызывает Table.Add(TEXT("HeadRoll"), TEXT("mha_head_ik_ctrl.rx"))
122 Вызывает Table.Add(TEXT("HeadPitch"), TEXT("mha_head_ik_ctrl.ry"))
123 Вызывает Table.Add(TEXT("HeadYaw"), TEXT("mha_head_ik_ctrl.rz"))
125 Возвращает Table
```

<a id="sym-483612"></a>

## FMetaHumanSpeech2FaceModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/MetaHumanSpeech2FaceModule.cpp, строка 12 · function

```
void FMetaHumanSpeech2FaceModule::StartupModule()
```

AST · строки 12–27

```
14 Ветка препроцессора — #if WITH_EDITOR
15   Объявляет — using namespace UE::MetaHuman::Private;
17   Записывает в AudioDrivenAnimationSolveOverridesName значение FAudioDrivenAnimationSolveOverrides::StaticStruct()->GetFName()
19   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
20   Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( AudioDrivenAnimationSolveOverridesName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAudioSolveOverridesPropertyTypeCustomization::MakeInstance) )
25   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-483613"></a>

## FMetaHumanSpeech2FaceModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/MetaHumanSpeech2FaceModule.cpp, строка 29 · function

```
void FMetaHumanSpeech2FaceModule::ShutdownModule()
```

AST · строки 29–43

```
31 Ветка препроцессора — #if WITH_EDITOR
32   Если (UObjectInitialized())
34     Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
36     Если (PropertyModule)
38       Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(AudioDrivenAnimationSolveOverridesName)
39       Вызывает PropertyModule->NotifyCustomizationModuleChanged()
```

<a id="sym-483614"></a>

## FMetaHumanSpeech2FaceModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/MetaHumanSpeech2FaceModule.h, строка 11 · prototype

```
void FMetaHumanSpeech2FaceModule::StartupModule()
```

[Разбор связанной реализации](symbols-0484.md#sym-483612)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-483615"></a>

## FMetaHumanSpeech2FaceModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/MetaHumanSpeech2FaceModule.h, строка 12 · prototype

```
void FMetaHumanSpeech2FaceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0484.md#sym-483613)

<a id="sym-483616"></a>

## FSpeech2Face::~FSpeech2Face

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.cpp, строка 10 · prototype

```
FSpeech2Face::~FSpeech2Face()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-483617"></a>

## FSpeech2Face::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.cpp, строка 12 · function

```
TUniquePtr<FSpeech2Face> FSpeech2Face::Create()
```

AST · строки 12–16

```
14 Объявляет — FAudioDrivenAnimationModels DefaultModels;
15 Возвращает FSpeech2Face::Create(DefaultModels)
```

<a id="sym-483618"></a>

## FSpeech2Face::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.cpp, строка 18 · function

```
TUniquePtr<FSpeech2Face> FSpeech2Face::Create(const FAudioDrivenAnimationModels & InModels)
```

AST · строки 18–27

```
20 Объявляет — TUniquePtr<FSpeech2FaceInternal> Pimpl = FSpeech2FaceInternal::Create(InModels);
22 Если (!Pimpl)
24   Возвращает nullptr
26 Возвращает TUniquePtr<FSpeech2Face>(new FSpeech2Face(MoveTemp(Pimpl)))
```

<a id="sym-483619"></a>

## FSpeech2Face::SetMood

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.cpp, строка 29 · function

```
void FSpeech2Face::SetMood(const EAudioDrivenAnimationMood & InMood)
```

Передаёт управление Pimpl->SetMood с аргументами InMood. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Pimpl->SetMood(InMood)
```

<a id="sym-483620"></a>

## FSpeech2Face::SetMoodIntensity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.cpp, строка 34 · function

```
void FSpeech2Face::SetMoodIntensity(const float InMoodIntensity)
```

Передаёт управление Pimpl->SetMoodIntensity с аргументами InMoodIntensity. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Pimpl->SetMoodIntensity(InMoodIntensity)
```

<a id="sym-483621"></a>

## FSpeech2Face::FSpeech2Face

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.cpp, строка 39 · function

```
FSpeech2Face::FSpeech2Face(TUniquePtr<FSpeech2FaceInternal> InPimpl)
```

AST · строки 39–42

```
39 Инициализирует — : Pimpl(MoveTemp(InPimpl))
41 Вызывает check(Pimpl)
```

<a id="sym-483622"></a>

## FSpeech2Face::GenerateFaceAnimation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.cpp, строка 44 · function

```
bool FSpeech2Face::GenerateFaceAnimation(const FAudioParams & InAudioParams,float InOutputAnimationFps,bool bInGenerateBlinks,TFunction<bool ()> InShouldCancelCallback,TArray<FAnimationFrame> & OutAnimation,TArray<FAnimationFrame> & OutHeadAnimation)
```

Возвращает результат Pimpl->GenerateFaceAnimation с аргументами InAudioParams, InOutputAnimationFps, bInGenerateBlinks, InShouldCancelCallback, OutAnimation, OutHeadAnimation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–52

```
51 Возвращает Pimpl->GenerateFaceAnimation(InAudioParams, InOutputAnimationFps, bInGenerateBlinks, InShouldCancelCallback, OutAnimation, OutHeadAnimation)
```

<a id="sym-483623"></a>

## UE::MetaHuman::ReplaceHeadGuiControlsWithRaw

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.cpp, строка 58 · function

```
void UE::MetaHuman::ReplaceHeadGuiControlsWithRaw(TMap<FString,float> & OutControlMap)
```

AST · строки 58–70

```
60 Перебор — for (const TPair<FString, FString>& GuiToRaw : HeadControlsGuiToRawLookupTable)
62   Объявляет — float ControlValue;
63   Объявляет — const bool bWasFound = OutControlMap.RemoveAndCopyValue(GuiToRaw.Key, ControlValue);
65   Если (bWasFound)
67     Вызывает OutControlMap.Emplace(GuiToRaw.Value, ControlValue)
```

<a id="sym-483624"></a>

## UE::MetaHuman::GetMouthOnlyRawControls

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.cpp, строка 72 · function

```
TSet<FString> UE::MetaHuman::GetMouthOnlyRawControls()
```

AST · строки 72–75

```
74 Возвращает MouthOnlyRawControls
```

<a id="sym-483625"></a>

## UE::MetaHuman::GetHeadPoseTransformFromRawControls

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.cpp, строка 77 · function

```
FTransform UE::MetaHuman::GetHeadPoseTransformFromRawControls(const TMap<FString,float> & InAnimationData)
```

AST · строки 77–116

```
79 Объявляет — const float* Rx = InAnimationData.Find(TEXT("mha_head_ik_ctrl.rx"));
80 Вызывает check(Rx)
82 Объявляет — const float* Ry = InAnimationData.Find(TEXT("mha_head_ik_ctrl.ry"));
83 Вызывает check(Ry)
85 Объявляет — const float* Rz = InAnimationData.Find(TEXT("mha_head_ik_ctrl.rz"));
86 Вызывает check(Rz)
88 Объявляет — const float* Tx = InAnimationData.Find(TEXT("mha_head_ik_ctrl.tx"));
89 Вызывает check(Tx)
91 Объявляет — const float* Ty = InAnimationData.Find(TEXT("mha_head_ik_ctrl.ty"));
92 Вызывает check(Ty)
94 Объявляет — const float* Tz = InAnimationData.Find(TEXT("mha_head_ik_ctrl.tz"));
95 Вызывает check(Tz)
97 Если (Rx && Ry && Rz && Tx && Ty && Tz)
101   Объявляет — FRotator Rotator;
102   Записывает в Rotator.Roll значение *Rx
103   Записывает в Rotator.Pitch значение *Ry * -1.0
104   Записывает в Rotator.Yaw значение *Rz * -1.0
106   Объявляет — FVector Translation;
107   Записывает в Translation.X значение *Tx
108   Записывает в Translation.Y значение *Ty * -1.0
109   Записывает в Translation.Z значение *Tz
111   Объявляет — FTransform HeadPoseTransform = FTransform(Rotator, Translation);
112   Возвращает HeadPoseTransform
115 Возвращает FTransform::Identity
```

<a id="sym-483626"></a>

## ProcessAudio

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 20 · prototype

```
bool ProcessAudio(const FString & InAssetName,uint32 InExpectedFrameCount,bool bGenerateBlinks=false,bool bInMixChannels=false,uint32 InAudioChannelIndex=0,float InOutputAnimationFps=50.0f)
```

Реализация для этой записи пока не установлена.

<a id="sym-483627"></a>

## ProcessAudioAndCompareOutput

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 26 · prototype

```
bool ProcessAudioAndCompareOutput(const FString & InAssetName,const FString & InValidationDataJson,bool bGenerateBlinks=false,bool bInMixChannels=false,uint32 InAudioChannelIndex=0,float InOutputAnimationFps=50.0f,float InTolerance=DefaultTolerance)
```

Реализация для этой записи пока не установлена.

<a id="sym-483628"></a>

## ProcessAudioInternal

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 33 · prototype

```
bool ProcessAudioInternal(const FString & InAssetName,bool bGenerateBlinks,bool bInMixChannels,uint32 InAudioChannelIndex,float InOutputAnimationFps,TArray<FSpeech2Face::FAnimationFrame> & OutAnimation,TArray<FSpeech2Face::FAnimationFrame> & OutHeadAnimation)
```

Реализация для этой записи пока не установлена.

<a id="sym-483629"></a>

## GenerateValidationData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 40 · prototype

```
void GenerateValidationData(const FString & InPathToJson,const TArray<FSpeech2Face::FAnimationFrame> & InValidationData)
```

Реализация для этой записи пока не установлена.

<a id="sym-483630"></a>

## LoadValidationDataFromJsonFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 41 · prototype

```
bool LoadValidationDataFromJsonFile(const FString & InPathToJson,TArray<FSpeech2Face::FAnimationFrame> & OutValidationData)
```

Реализация для этой записи пока не установлена.

<a id="sym-483631"></a>

## IsAnimationDataEqualIsh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 42 · prototype

```
bool IsAnimationDataEqualIsh(const TArray<FSpeech2Face::FAnimationFrame> & InLeft,const TArray<FSpeech2Face::FAnimationFrame> & InRight,float InTolerance)
```

Реализация для этой записи пока не установлена.

<a id="sym-483632"></a>

## IsAnimationFrameEqualIsh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 43 · prototype

```
bool IsAnimationFrameEqualIsh(int32 InFrame,const FSpeech2Face::FAnimationFrame & InLeft,const FSpeech2Face::FAnimationFrame & InRight,float InTolerance)
```

Реализация для этой записи пока не установлена.

<a id="sym-483633"></a>

## END_DEFINE_SPEC

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 45 · function

```
END_DEFINE_SPEC(TSpeech2FaceTest)
```

Границы Ctags · строки 45–60

```
49 Объявляет — TArray<FSpeech2Face::FAnimationFrame> Animation;
50 Объявляет — TArray<FSpeech2Face::FAnimationFrame> HeadAnimation;
51 Объявляет — bool bIsSuccess = ProcessAudioInternal(InAssetName, bGenerateBlinks, bInMixChannels, InAudioChannelIndex, InOutputAnimationFps, Animation, HeadAnimation);
52 Если (!bIsSuccess)
54   Возвращает false
57 Вызывает UTEST_EQUAL(TEXT("Correct number of frames was generated for the face"), Animation.Num(), InExpectedFrameCount)
58 Вызывает UTEST_EQUAL(TEXT("Correct number of frames was generated for the head"), HeadAnimation.Num(), InExpectedFrameCount)
59 Возвращает true
```

<a id="sym-483634"></a>

## TSpeech2FaceTest::ProcessAudioAndCompareOutput

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 62 · function

```
bool TSpeech2FaceTest::ProcessAudioAndCompareOutput(const FString & InAssetName,const FString & InValidationDataJson,bool bGenerateBlinks,bool bInMixChannels,uint32 InAudioChannelIndex,float InOutputAnimationFps,float InTolerance)
```

AST · строки 62–80

```
64 Объявляет — TArray<FSpeech2Face::FAnimationFrame> Animation;
65 Объявляет — TArray<FSpeech2Face::FAnimationFrame> UnusedHeadAnimation;
66 Объявляет — bool bIsSuccess = ProcessAudioInternal(InAssetName, bGenerateBlinks, bInMixChannels, InAudioChannelIndex, InOutputAnimationFps, Animation, UnusedHeadAnimation);
67 Если (!bIsSuccess)
69   Возвращает false
72 Объявляет — FString ValidationJsonPath = TestDataDir + InValidationDataJson;
74 Объявляет — TArray<FSpeech2Face::FAnimationFrame> ValidationData;
75 Записывает в bIsSuccess значение LoadValidationDataFromJsonFile(ValidationJsonPath, ValidationData)
76 Вызывает UTEST_TRUE(TEXT("Validation data loaded successfully"), bIsSuccess)
77 Вызывает UTEST_TRUE(TEXT("Produced animation matches validation data with tolerance of ") + FString::Format(TEXT("{0}"), { InTolerance }), IsAnimationDataEqualIsh(ValidationData, Animation, InTolerance))
79 Возвращает true
```

<a id="sym-483635"></a>

## TSpeech2FaceTest::ProcessAudioInternal

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 82 · function

```
bool TSpeech2FaceTest::ProcessAudioInternal(const FString & InAssetName,bool bGenerateBlinks,bool bInMixChannels,uint32 InAudioChannelIndex,float InOutputAnimationFps,TArray<FSpeech2Face::FAnimationFrame> & OutAnimation,TArray<FSpeech2Face::FAnimationFrame> & OutHeadAnimation)
```

AST · строки 82–102

```
90 Объявляет — TUniquePtr<FSpeech2Face> Speech2Face = FSpeech2Face::Create();
91 Вызывает UTEST_TRUE(TEXT("FSpeech2Face::Create succeeded"), Speech2Face != nullptr)
93 Объявляет — FString AssetPath = TestAssetDir + InAssetName;
94 Объявляет — USoundWave* SoundSample = LoadObject<USoundWave>(GetTransientPackage(), AssetPath.GetCharArray().GetData());
95 Вызывает UTEST_TRUE(TEXT("Test audio asset loaded successfully"), SoundSample != nullptr)
97 Объявляет — FSpeech2Face::FAudioParams AudioParams(SoundSample, FSpeech2Face::AudioEncoderWarmUpSec, bInMixChannels, InAudioChannelIndex);
99 Объявляет — bool bIsSuccess = Speech2Face->GenerateFaceAnimation(AudioParams, InOutputAnimationFps, bGenerateBlinks, [](){return false;}, OutAnimation, OutHeadAnimation);
100 Вызывает UTEST_TRUE(TEXT("FSpeech2Face::GenerateFaceAnimation succeeded"), bIsSuccess)
101 Возвращает true
```

<a id="sym-483636"></a>

## TSpeech2FaceTest::ProcessAudioInternal::__anon8008fc240102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 99 · function

```
TSpeech2FaceTest::ProcessAudioInternal::__anon8008fc240102()
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — []
99 Возвращает false
```

<a id="sym-483637"></a>

## TSpeech2FaceTest::GenerateValidationData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 104 · function

```
void TSpeech2FaceTest::GenerateValidationData(const FString & InPathToJson,const TArray<FSpeech2Face::FAnimationFrame> & InValidationData)
```

AST · строки 104–127

```
106 Объявляет — TSharedRef<FJsonObject> RootJsonObject = MakeShareable(new FJsonObject());
107 Объявляет — TSharedRef<FJsonObject> SequenceJsonObject = MakeShareable(new FJsonObject());
108 Вызывает RootJsonObject->SetObjectField(TEXT("sequence"), SequenceJsonObject)
110 Цикл — for (int32 FrameIndex = 0; FrameIndex < InValidationData.Num(); ++FrameIndex)
112   Объявляет — const FSpeech2Face::FAnimationFrame& FrameData = InValidationData[FrameIndex];
113   Объявляет — TSharedRef<FJsonObject> FrameJsonObject = MakeShareable(new FJsonObject());
114   Вызывает SequenceJsonObject->SetObjectField(FString::FromInt(FrameIndex), FrameJsonObject)
116   Перебор — for (const TPair<FString, float>& ControlValue : FrameData)
118     Вызывает FrameJsonObject->SetNumberField(ControlValue.Key, ControlValue.Value)
122 Объявляет — FString JsonString;
123 Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&JsonString, 0);
124 Вызывает FJsonSerializer::Serialize(RootJsonObject, JsonWriter, true)
126 Вызывает FFileHelper::SaveStringToFile(JsonString, *InPathToJson)
```

<a id="sym-483638"></a>

## TSpeech2FaceTest::LoadValidationDataFromJsonFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 129 · function

```
bool TSpeech2FaceTest::LoadValidationDataFromJsonFile(const FString & InPathToJson,TArray<FSpeech2Face::FAnimationFrame> & OutValidationData)
```

AST · строки 129–158

```
131 Объявляет — FString TestDataString;
132 Объявляет — bool bIsSuccess = FFileHelper::LoadFileToString(TestDataString, InPathToJson.GetCharArray().GetData());
133 Вызывает UTEST_TRUE(TEXT("Loading JSON validation file succeeded"), bIsSuccess)
135 Объявляет — TSharedPtr<FJsonObject> TestDataJson;
136 Записывает в bIsSuccess значение FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(TestDataString), TestDataJson)
137 Вызывает UTEST_TRUE(TEXT("Parsing JSON validation file succeeded"), bIsSuccess)
139 Объявляет — TSharedPtr<FJsonObject> SequenceObject = TestDataJson->GetObjectField(TEXT("sequence"));
140 Вызывает UTEST_TRUE(TEXT("Find 'sequence' object in JSON validation file"), SequenceObject != nullptr)
141 Объявляет — int32 FrameCountJson = SequenceObject->Values.Num();
142 Вызывает OutValidationData.Reset(FrameCountJson)
143 Цикл — for (int32 I = 0; I < FrameCountJson; ++I)
145   Объявляет — TSharedPtr<FJsonObject> FrameObject = SequenceObject->GetObjectField(FString::FromInt(I));
146   Объявляет — TArray<FJsonObject::FStringType> FrameObjectKeys;
147   Вызывает FrameObject->Values.GetKeys(FrameObjectKeys)
149   Объявляет — FSpeech2Face::FAnimationFrame AnimFrame;
150   Перебор — for (const FJsonObject::FStringType& Key : FrameObjectKeys)
152     Вызывает AnimFrame.Add(FString(Key), static_cast<float>(FrameObject->GetNumberField(Key)))
154   Вызывает OutValidationData.Emplace(MoveTemp(AnimFrame))
157 Возвращает true
```

<a id="sym-483639"></a>

## TSpeech2FaceTest::IsAnimationDataEqualIsh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 160 · function

```
bool TSpeech2FaceTest::IsAnimationDataEqualIsh(const TArray<FSpeech2Face::FAnimationFrame> & InExpected,const TArray<FSpeech2Face::FAnimationFrame> & InGenerated,float InTolerance)
```

AST · строки 160–171

```
162 Вызывает UTEST_TRUE(TEXT("Generated animation length is the same as in validation data"), InExpected.Num() == InGenerated.Num())
164 Цикл — for (int32 I = 0; I < InExpected.Num(); ++I)
166   Вызывает UTEST_TRUE(TEXT("Compare animation frame number ") + FString::FromInt(I), IsAnimationFrameEqualIsh(I, InExpected[I], InGenerated[I], InTolerance))
170 Возвращает true
```

<a id="sym-483640"></a>

## TSpeech2FaceTest::IsAnimationFrameEqualIsh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 173 · function

```
bool TSpeech2FaceTest::IsAnimationFrameEqualIsh(int32 InFrame,const FSpeech2Face::FAnimationFrame & InExpected,const FSpeech2Face::FAnimationFrame & InGenerated,float InTolerance)
```

AST · строки 173–193

```
175 Вызывает UTEST_TRUE(TEXT("Check that number of controls in an animation frame is the same: ") + FString::FromInt(InExpected.Num()) + TEXT(", ") + FString::FromInt(InGenerated.Num()), InExpected.Num() == InGenerated.Num())
177 Объявляет — TArray<FString> Controls;
178 Вызывает InExpected.GetKeys(Controls)
179 Перебор — for (const TPair<FString, float>& ExpectedControlValue : InExpected)
181   Объявляет — const float* GeneratedControlValue = InGenerated.Find(ExpectedControlValue.Key);
182   Вызывает UTEST_TRUE(TEXT("Rig control ") + ExpectedControlValue.Key + TEXT(" is present in the generated frame("), GeneratedControlValue != nullptr)
184   Если (GeneratedControlValue)
186     Вызывает UTEST_EQUAL_TOLERANCE(TEXT("Rig control (") + ExpectedControlValue.Key + TEXT(") value matches expected"), ExpectedControlValue.Value, *GeneratedControlValue, InTolerance)
192 Возвращает true
```

<a id="sym-483641"></a>

## TSpeech2FaceTest::Define

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 195 · function

```
void TSpeech2FaceTest::Define()
```

AST · строки 195–274

```
197 Объявляет — FString PluginDir = IPluginManager::Get().FindPlugin(TEXT(UE_PLUGIN_NAME))->GetContentDir();
198 Записывает в TestDataDir значение PluginDir / "TestData/Audio/"
199 Записывает в TestAssetDir значение TEXT("/MetaHuman/TestData/Audio/")
201 Вызывает Describe("GenerateAnimation()", [this]() { It("should process mono audio, 44100 Hz and pass checks", [this]() { const uint32 ExpectedFrameCount = 308; return ProcessAudio(TEXT("44_1kHz_1channel.44_1kHz_1channel"), ExpectedFrameCount); }); It("should process mono audio, 16 kHz and match validation data", [this]() { return ProcessAudioAndCompareOutput(TEXT("16kHz_1channel.16kHz_1channel"), TEXT("16kHz_1channel.json")); }); It("should process stereo audio, second channel, 16 kHz and match validation data", [this]() { const bool bGenerateBlinks = false; const bool bMixChannels = false; const int32 AudioChannel = 1; return ProcessAudioAndCompareOutput(TEXT("16kHz_2channels.16kHz_2channels"), TEXT("16kHz_2channels.json"), bGenerateBlinks, bMixChannels, AudioChannel); }); It("should process stereo audio, mix channels, 16 kHz and match validation data", [this]() { const bool bGenerateBlinks = false; const bool bMixChannels = true; return ProcessAudioAndCompareOutput(TEXT("16kHz_2channels.16kHz_2channels"), TEXT("16kHz_2channels_mixed.json"), bGenerateBlinks, bMixChannels); }); It("should process mono audio, 16 kHz, resample to 60 fps and match validation data", [this]() { const bool bGenerateBlinks = false; const bool bMixChannels = false; const int32 AudioChannel = 0; const float OutputFPS = 60; return ProcessAudioAndCompareOutput(TEXT("16kHz_1channel.16kHz_1channel"), TEXT("16kHz_1channel_resample_to_60fps.json"), bGenerateBlinks, bMixChannels, AudioChannel, OutputFPS); }); It("should process mono 16kHz audio, generate blinks and match validation data", [this]() { const bool bGenerateBlinks = true; const bool bMixChannels = false; return ProcessAudioAndCompareOutput(TEXT("16kHz_1channel.16kHz_1channel"), TEXT("16kHz_1channel_blinks.json"), bGenerateBlinks, bMixChannels); }); It("should process mono 16kHz audio, generate blinks, resample to 60pfs and match validation data", [this]() { const bool bGenerateBlinks = true; const bool bMixChannels = false; const int32 AudioChannel = 0; const float OutputFPS = 60; return ProcessAudioAndCompareOutput(TEXT("16kHz_1channel.16kHz_1channel"), TEXT("16kHz_1channel_blinks_resample_to_60fps.json"), bGenerateBlinks, bMixChannels, AudioChannel, OutputFPS); }); })
```

<a id="sym-483642"></a>

## TSpeech2FaceTest::Define::__anon8008fc240202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 202 · function

```
TSpeech2FaceTest::Define::__anon8008fc240202()
```

Лямбда AST · строки 202–273

```
201 Захват лямбды — [this]
203 Вызывает It("should process mono audio, 44100 Hz and pass checks", [this]() { const uint32 ExpectedFrameCount = 308; return ProcessAudio(TEXT("44_1kHz_1channel.44_1kHz_1channel"), ExpectedFrameCount); })
209 Вызывает It("should process mono audio, 16 kHz and match validation data", [this]() { return ProcessAudioAndCompareOutput(TEXT("16kHz_1channel.16kHz_1channel"), TEXT("16kHz_1channel.json")); })
214 Вызывает It("should process stereo audio, second channel, 16 kHz and match validation data", [this]() { const bool bGenerateBlinks = false; const bool bMixChannels = false; const int32 AudioChannel = 1; return ProcessAudioAndCompareOutput(TEXT("16kHz_2channels.16kHz_2channels"), TEXT("16kHz_2channels.json"), bGenerateBlinks, bMixChannels, AudioChannel); })
226 Вызывает It("should process stereo audio, mix channels, 16 kHz and match validation data", [this]() { const bool bGenerateBlinks = false; const bool bMixChannels = true; return ProcessAudioAndCompareOutput(TEXT("16kHz_2channels.16kHz_2channels"), TEXT("16kHz_2channels_mixed.json"), bGenerateBlinks, bMixChannels); })
236 Вызывает It("should process mono audio, 16 kHz, resample to 60 fps and match validation data", [this]() { const bool bGenerateBlinks = false; const bool bMixChannels = false; const int32 AudioChannel = 0; const float OutputFPS = 60; return ProcessAudioAndCompareOutput(TEXT("16kHz_1channel.16kHz_1channel"), TEXT("16kHz_1channel_resample_to_60fps.json"), bGenerateBlinks, bMixChannels, AudioChannel, OutputFPS); })
250 Вызывает It("should process mono 16kHz audio, generate blinks and match validation data", [this]() { const bool bGenerateBlinks = true; const bool bMixChannels = false; return ProcessAudioAndCompareOutput(TEXT("16kHz_1channel.16kHz_1channel"), TEXT("16kHz_1channel_blinks.json"), bGenerateBlinks, bMixChannels); })
260 Вызывает It("should process mono 16kHz audio, generate blinks, resample to 60pfs and match validation data", [this]() { const bool bGenerateBlinks = true; const bool bMixChannels = false; const int32 AudioChannel = 0; const float OutputFPS = 60; return ProcessAudioAndCompareOutput(TEXT("16kHz_1channel.16kHz_1channel"), TEXT("16kHz_1channel_blinks_resample_to_60fps.json"), bGenerateBlinks, bMixChannels, AudioChannel, OutputFPS); })
```

<a id="sym-483643"></a>

## TSpeech2FaceTest::Define::__anon8008fc240202::__anon8008fc240302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 204 · function

```
TSpeech2FaceTest::Define::__anon8008fc240202::__anon8008fc240302()
```

Лямбда AST · строки 204–207

```
203 Захват лямбды — [this]
205 Объявляет — const uint32 ExpectedFrameCount = 308;
206 Возвращает ProcessAudio(TEXT("44_1kHz_1channel.44_1kHz_1channel"), ExpectedFrameCount)
```

<a id="sym-483644"></a>

## TSpeech2FaceTest::Define::__anon8008fc240202::__anon8008fc240402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 210 · function

```
TSpeech2FaceTest::Define::__anon8008fc240202::__anon8008fc240402()
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [this]
211 Возвращает ProcessAudioAndCompareOutput(TEXT("16kHz_1channel.16kHz_1channel"), TEXT("16kHz_1channel.json"))
```

<a id="sym-483645"></a>

## TSpeech2FaceTest::Define::__anon8008fc240202::__anon8008fc240502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 215 · function

```
TSpeech2FaceTest::Define::__anon8008fc240202::__anon8008fc240502()
```

Лямбда AST · строки 215–224

```
214 Захват лямбды — [this]
216 Объявляет — const bool bGenerateBlinks = false;
217 Объявляет — const bool bMixChannels = false;
218 Объявляет — const int32 AudioChannel = 1;
219 Возвращает ProcessAudioAndCompareOutput(TEXT("16kHz_2channels.16kHz_2channels"), TEXT("16kHz_2channels.json"), bGenerateBlinks, bMixChannels, AudioChannel)
```

<a id="sym-483646"></a>

## TSpeech2FaceTest::Define::__anon8008fc240202::__anon8008fc240602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 227 · function

```
TSpeech2FaceTest::Define::__anon8008fc240202::__anon8008fc240602()
```

Лямбда AST · строки 227–234

```
226 Захват лямбды — [this]
228 Объявляет — const bool bGenerateBlinks = false;
229 Объявляет — const bool bMixChannels = true;
230 Возвращает ProcessAudioAndCompareOutput(TEXT("16kHz_2channels.16kHz_2channels"), TEXT("16kHz_2channels_mixed.json"), bGenerateBlinks, bMixChannels)
```

<a id="sym-483647"></a>

## TSpeech2FaceTest::Define::__anon8008fc240202::__anon8008fc240702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 237 · function

```
TSpeech2FaceTest::Define::__anon8008fc240202::__anon8008fc240702()
```

Лямбда AST · строки 237–248

```
236 Захват лямбды — [this]
238 Объявляет — const bool bGenerateBlinks = false;
239 Объявляет — const bool bMixChannels = false;
240 Объявляет — const int32 AudioChannel = 0;
241 Объявляет — const float OutputFPS = 60;
242 Возвращает ProcessAudioAndCompareOutput(TEXT("16kHz_1channel.16kHz_1channel"), TEXT("16kHz_1channel_resample_to_60fps.json"), bGenerateBlinks, bMixChannels, AudioChannel, OutputFPS)
```

<a id="sym-483648"></a>

## TSpeech2FaceTest::Define::__anon8008fc240202::__anon8008fc240802

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 251 · function

```
TSpeech2FaceTest::Define::__anon8008fc240202::__anon8008fc240802()
```

Лямбда AST · строки 251–258

```
250 Захват лямбды — [this]
252 Объявляет — const bool bGenerateBlinks = true;
253 Объявляет — const bool bMixChannels = false;
254 Возвращает ProcessAudioAndCompareOutput(TEXT("16kHz_1channel.16kHz_1channel"), TEXT("16kHz_1channel_blinks.json"), bGenerateBlinks, bMixChannels)
```

<a id="sym-483649"></a>

## TSpeech2FaceTest::Define::__anon8008fc240202::__anon8008fc240902

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2Face.spec.cpp, строка 261 · function

```
TSpeech2FaceTest::Define::__anon8008fc240202::__anon8008fc240902()
```

Лямбда AST · строки 261–272

```
260 Захват лямбды — [this]
262 Объявляет — const bool bGenerateBlinks = true;
263 Объявляет — const bool bMixChannels = false;
264 Объявляет — const int32 AudioChannel = 0;
265 Объявляет — const float OutputFPS = 60;
266 Возвращает ProcessAudioAndCompareOutput(TEXT("16kHz_1channel.16kHz_1channel"), TEXT("16kHz_1channel_blinks_resample_to_60fps.json"), bGenerateBlinks, bMixChannels, AudioChannel, OutputFPS)
```

<a id="sym-483650"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogSpeech2FaceSolver)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-483651"></a>

## FSpeech2FaceInternal::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.cpp, строка 21 · function

```
TUniquePtr<FSpeech2FaceInternal> FSpeech2FaceInternal::Create(const FAudioDrivenAnimationModels & InModels)
```

AST · строки 21–30

```
23 Объявляет — TUniquePtr<FSpeech2FaceInternal> Result = TUniquePtr<FSpeech2FaceInternal>(new FSpeech2FaceInternal());
25 Если (!Result->Init(InModels))
27   Возвращает nullptr
29 Возвращает Result
```

<a id="sym-483652"></a>

## FSpeech2FaceInternal::Init

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.cpp, строка 32 · function

```
bool FSpeech2FaceInternal::Init(const FAudioDrivenAnimationModels & InModels)
```

AST · строки 32–40

```
34 Вызывает check(IsInGameThread())
36 Записывает в AudioExtractor значение TryLoadModelData(InModels.AudioEncoder)
37 Записывает в RigLogicPredictor значение TryLoadModelData(InModels.AnimationDecoder)
39 Возвращает AudioExtractor && RigLogicPredictor
```

<a id="sym-483653"></a>

## FSpeech2FaceInternal::TryLoadModelData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.cpp, строка 42 · function

```
TSharedPtr<UE::NNE::IModelInstanceCPU> FSpeech2FaceInternal::TryLoadModelData(const FSoftObjectPath & InModelAssetPath)
```

AST · строки 42–88

```
44 Объявляет — const FSoftObjectPtr ModelAsset(InModelAssetPath);
45 Объявляет — UNNEModelData* ModelData = Cast<UNNEModelData>(ModelAsset.LoadSynchronous());
47 Если (!IsValid(ModelData))
49   Вызывает check(false)
50   Вызывает UE_LOGF(LogSpeech2FaceSolver, Error, "Failed to load model, it is invalid (nullptr)")
51   Возвращает nullptr
54 Если (!FModuleManager::Get().LoadModule(TEXT("NNERuntimeORT")))
56   Вызывает UE_LOGF(LogSpeech2FaceSolver, Error, "Failed to load model, could not load NNE Runtime module (NNERuntimeORT): %ls", *ModelData->GetPathName())
57   Возвращает nullptr
60 Объявляет — const TWeakInterfacePtr<INNERuntimeCPU> NNERuntimeCPU = UE::NNE::GetRuntime<INNERuntimeCPU>(TEXT("NNERuntimeORTCpu"));
62 Если (!NNERuntimeCPU.IsValid())
64   Вызывает UE_LOGF(LogSpeech2FaceSolver, Error, "Failed to load model, could not load NNE Runtime: %ls", *ModelData->GetPathName())
65   Возвращает nullptr
68 Объявляет — TSharedPtr<UE::NNE::IModelCPU> ModelCpu = NNERuntimeCPU->CreateModelCPU(ModelData);
70 Если (!ModelCpu.IsValid())
72   Вызывает UE_LOGF(LogSpeech2FaceSolver, Error, "Failed to load model, could not create model CPU: %ls", *ModelData->GetPathName())
73   Возвращает nullptr
76 Объявляет — TSharedPtr<UE::NNE::IModelInstanceCPU> ModelInstance = ModelCpu->CreateModelInstanceCPU();
78 Если (ModelInstance.IsValid())
80   Вызывает UE_LOGF(LogSpeech2FaceSolver, Display, "Loaded model: %ls", *ModelData->GetPathName())
82 Иначе
84   Вызывает UE_LOGF(LogSpeech2FaceSolver, Error, "Failed to load model, could not create model instance: %ls", *ModelData->GetPathName())
87 Возвращает ModelInstance
```

<a id="sym-483654"></a>

## FSpeech2FaceInternal::GenerateFaceAnimation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.cpp, строка 90 · function

```
bool FSpeech2FaceInternal::GenerateFaceAnimation(const FSpeech2Face::FAudioParams & InAudioParams,float InOutputAnimationFps,bool bInGenerateBlinks,TFunction<bool ()> InShouldCancelCallback,TArray<FSpeech2Face::FAnimationFrame> & OutAnimation,TArray<FSpeech2Face::FAnimationFrame> & OutHeadAnimation) const
```

AST · строки 90–262

```
97 Объявляет — using namespace UE::MetaHuman;
99 Вызывает check(InAudioParams.SpeechRecording.IsValid())
100 Вызывает check(InAudioParams.AudioStartOffsetSec >= 0)
103 Вызывает check(InAudioParams.bDownmixChannels || (InAudioParams.AudioChannelIndex < InAudioParams.SpeechRecording->NumChannels && InAudioParams.AudioChannelIndex >= 0))
104 Вызывает check(InOutputAnimationFps > 0)
106 Объявляет — TArray<uint8> PcmData;
107 Объявляет — uint16 ChannelNum;
108 Объявляет — uint32 SampleRate;
109 Если (!InAudioParams.SpeechRecording->GetImportedSoundWaveData(PcmData, SampleRate, ChannelNum))
111   Вызывает UE_LOGF(LogSpeech2FaceSolver, Error, "Could not get imported PCM data for SoundWave %ls", *InAudioParams.SpeechRecording->GetName())
112   Возвращает false
115 Если (InShouldCancelCallback())
117   Возвращает false
121 Вызывает UE_LOGF(LogSpeech2FaceSolver, Log, "Preparing samples for solve")
122 Объявляет — FloatSamples Samples;
123 Если (!GetFloatSamples(InAudioParams.SpeechRecording, PcmData, SampleRate, InAudioParams.bDownmixChannels, InAudioParams.AudioChannelIndex, InAudioParams.AudioStartOffsetSec, Samples))
125   Возвращает false
128 Если (InShouldCancelCallback())
130   Возвращает false
133 Вызывает UE_LOGF(LogSpeech2FaceSolver, Log, "Extracting audio features")
134 Объявляет — TArray<float> ExtractedAudioData;
135 Если (!ExtractAudioFeatures(Samples, AudioExtractor, ExtractedAudioData))
137   Возвращает false
140 Если (InShouldCancelCallback())
142   Возвращает false
145 Объявляет — TArray<float> RigLogicValues;
146 Объявляет — TArray<float> RigLogicBlinkValues;
147 Объявляет — TArray<float> RigLogicHeadValues;
149 Вызывает UE_LOGF(LogSpeech2FaceSolver, Log, "Running predictor")
151 Если (!RunPredictor(RigControlNames.Num(), BlinkRigControlNames.Num(), Samples.Num(), ExtractedAudioData, RigLogicValues, RigLogicBlinkValues, RigLogicHeadValues))
153   Возвращает false
156 Если (InShouldCancelCallback())
158   Возвращает false
161 Объявляет — TArray<FString> HeadControlNamesGui;
162 Вызывает HeadControlsGuiToRawLookupTable.GetKeys(HeadControlNamesGui)
165 Если (InOutputAnimationFps == RigLogicPredictorOutputFps)
167   Вызывает UE_LOGF(LogSpeech2FaceSolver, Log, "Copying samples")
168   Объявляет — const int32 NumFrames = RigLogicValues.Num() / RigControlNames.Num();
169   Вызывает OutAnimation.Empty(NumFrames)
170   Вызывает OutHeadAnimation.Empty(NumFrames)
172   Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; FrameIndex++)
175     Вызывает OutAnimation.AddDefaulted()
176     Вызывает OutAnimation.Last().Reserve(RigControlNames.Num())
178     Цикл — for (int32 ControlIndex = 0; ControlIndex < RigControlNames.Num(); ControlIndex++)
180       Вызывает OutAnimation.Last().Add(RigControlNames[ControlIndex], RigLogicValues[FrameIndex * RigControlNames.Num() + ControlIndex])
183     Если (bInGenerateBlinks)
185       Цикл — for (int32 BlinkControlIndex = 0; BlinkControlIndex < BlinkRigControlNames.Num(); BlinkControlIndex++)
187         Записывает в OutAnimation.Last()[BlinkRigControlNames[BlinkControlIndex]] значение RigLogicBlinkValues[FrameIndex * BlinkRigControlNames.Num() + BlinkControlIndex]
192     Объявляет — FSpeech2Face::FAnimationFrame& HeadAnimationFrame = OutHeadAnimation.AddDefaulted_GetRef();
194     Перебор — for (const FString& HeadControlNameGui : HeadControlNamesGui)
196       Объявляет — const int32 ModelHeadControlIndex = ModelHeadControls.IndexOfByKey(HeadControlNameGui);
198       Если (ModelHeadControlIndex != INDEX_NONE)
200         Объявляет — const int32 HeadValueIndex = FrameIndex * ModelHeadControls.Num() + ModelHeadControlIndex;
201         Вызывает check(RigLogicHeadValues.IsValidIndex(HeadValueIndex))
203         Объявляет — const float ModelHeadControlValue = RigLogicHeadValues[HeadValueIndex];
204         Вызывает HeadAnimationFrame.Emplace(HeadControlNameGui, ModelHeadControlValue)
206       Иначе
209         Вызывает HeadAnimationFrame.Emplace(HeadControlNameGui, 0.0f)
214 Иначе
216   Вызывает UE_LOGF(LogSpeech2FaceSolver, Log, "Resampling")
219   Записывает в OutAnimation значение ResampleAnimation(RigLogicValues, RigControlNames, RigControlNames.Num(), InOutputAnimationFps)
221   Если (bInGenerateBlinks)
223     Объявляет — TArray<FSpeech2Face::FAnimationFrame> BlinkAnimation = ResampleAnimation(RigLogicBlinkValues, BlinkRigControlNames, BlinkRigControlNames.Num(), InOutputAnimationFps);
224     Цикл — for (int32 FrameIndex = 0; FrameIndex < BlinkAnimation.Num(); FrameIndex++)
226       Перебор — for (const FString& BlinkControlName : BlinkRigControlNames)
228         Обновляет OutAnimation[FrameIndex][BlinkControlName] операцией += с BlinkAnimation[FrameIndex][BlinkControlName]
234   Объявляет — TArray<FSpeech2Face::FAnimationFrame> ResampledHeadAnimation = ResampleAnimation(RigLogicHeadValues, ModelHeadControls, ModelHeadControls.Num(), InOutputAnimationFps);
236   Перебор — for (const FSpeech2Face::FAnimationFrame& ResampledHeadAnimationFrame : ResampledHeadAnimation)
238     Объявляет — FSpeech2Face::FAnimationFrame& HeadAnimationFrame = OutHeadAnimation.AddDefaulted_GetRef();
240     Перебор — for (const FString& HeadControlNameGui : HeadControlNamesGui)
242       Объявляет — const float* HeadControlValue = ResampledHeadAnimationFrame.Find(HeadControlNameGui);
244       Если (HeadControlValue)
246         Вызывает HeadAnimationFrame.Emplace(HeadControlNameGui, *HeadControlValue)
248       Иначе
251         Вызывает HeadAnimationFrame.Emplace(HeadControlNameGui, 0.0f)
258 Вызывает check(OutHeadAnimation.Num() == OutAnimation.Num())
260 Вызывает UE_LOGF(LogSpeech2FaceSolver, Log, "Sound Wave Processing Complete")
261 Возвращает true
```

<a id="sym-483655"></a>

## FSpeech2FaceInternal::SetMood

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.cpp, строка 264 · function

```
void FSpeech2FaceInternal::SetMood(const EAudioDrivenAnimationMood & InMood)
```

Выполняет присваивание DesiredMood из InMood. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 264–267

```
266 Записывает в DesiredMood значение InMood
```

<a id="sym-483656"></a>

## FSpeech2FaceInternal::SetMoodIntensity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.cpp, строка 269 · function

```
void FSpeech2FaceInternal::SetMoodIntensity(const float InMoodIntensity)
```

AST · строки 269–273

```
271 Вызывает check(InMoodIntensity >= 0.0f)
272 Записывает в DesiredMoodIntensity значение InMoodIntensity
```

<a id="sym-483657"></a>

## FSpeech2FaceInternal::ExtractAudioFeatures

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.cpp, строка 275 · function

```
bool FSpeech2FaceInternal::ExtractAudioFeatures(const FloatSamples & Samples,const TSharedPtr<UE::NNE::IModelInstanceCPU> & AudioExtractor,TArray<float> & OutAudioData)
```

AST · строки 275–312

```
277 Объявляет — using namespace UE::NNE;
279 Вызывает OutAudioData.Empty((Samples.Num() / SamplesPerFrame) * 512)
282 Цикл — for (int32 SampleIndex = 0; SampleIndex < Samples.Num(); SampleIndex += RigLogicPredictorMaxAudioSamples)
284   Объявляет — const uint32 SamplesCount = FMath::Clamp(Samples.Num() - SampleIndex, 0, RigLogicPredictorMaxAudioSamples);
286   Объявляет — TArray<uint32, TInlineAllocator<2>> ExtractorInputShapesData = { 1, SamplesCount };
287   Объявляет — TArray<FTensorShape, TInlineAllocator<1>> ExtractorInputShapes = { FTensorShape::Make(ExtractorInputShapesData) };
288   Если (AudioExtractor->SetInputTensorShapes(ExtractorInputShapes) != IModelInstanceCPU::ESetInputTensorShapesStatus::Ok)
290     Вызывает UE_LOGF(LogSpeech2FaceSolver, Error, "Could not set the audio extractor input tensor shapes")
291     Возвращает false
295   Объявляет — const uint32 NumFrames = static_cast<uint32>(SamplesCount / SamplesPerFrame);
296   Объявляет — TArray<uint32, TInlineAllocator<3>> ExtractorOutputShapeData = { 1, NumFrames, 512 };
297   Объявляет — FTensorShape ExtractorOutputShape = FTensorShape::Make(ExtractorOutputShapeData);
298   Объявляет — TArray<float> ExtractorOutputData;
299   Вызывает ExtractorOutputData.SetNumUninitialized(ExtractorOutputShape.Volume())
301   Объявляет — TArray<FTensorBindingCPU, TInlineAllocator<1>> ExtractorInputBindings = { {(void*)(Samples.GetData() + SampleIndex), SamplesCount * sizeof(float)} };
302   Объявляет — TArray<FTensorBindingCPU, TInlineAllocator<1>> ExtractorOutputBindings = { {(void*)ExtractorOutputData.GetData(), ExtractorOutputData.Num() * sizeof(float)} };
303   Если (AudioExtractor->RunSync(ExtractorInputBindings, ExtractorOutputBindings) != IModelInstanceCPU::ESetInputTensorShapesStatus::Ok)
305     Вызывает UE_LOGF(LogSpeech2FaceSolver, Error, "The audio extractor NNE model failed to execute")
306     Возвращает false
309   Вызывает OutAudioData.Append(ExtractorOutputData.GetData(), ExtractorOutputData.Num())
311 Возвращает true
```

<a id="sym-483658"></a>

## FSpeech2FaceInternal::RunPredictor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.cpp, строка 314 · function

```
bool FSpeech2FaceInternal::RunPredictor(const uint32 InFaceControlNum,const uint32 InBlinkControlNum,const uint32 InSamplesNum,const TArray<float> & InAudioData,TArray<float> & OutRigLogicValues,TArray<float> & OutRigLogicBlinkValues,TArray<float> & OutRigLogicHeadValues) const
```

AST · строки 314–401

```
324 Объявляет — using namespace UE::NNE;
326 Объявляет — const uint32 NumFrames = static_cast<uint32>(InSamplesNum / SamplesPerFrame);
327 Объявляет — TArray<uint32, TInlineAllocator<2>> AudioShapeData = { 1, NumFrames, 512 };
329 Объявляет — const int32 MoodIndex = GetModelMoodIndex();
330 Объявляет — const TArray<int32, TInlineAllocator<1>> MoodIndexArray = { MoodIndex, };
331 Объявляет — TArray<uint32, TInlineAllocator<1>> MoodIndexShapeData = { 1, };
333 Объявляет — const TArray<float, TInlineAllocator<1>> MoodIntensityArray = { DesiredMoodIntensity, };
334 Объявляет — TArray<uint32, TInlineAllocator<1>> MoodIntensityShapeData = { 1, };
336 Объявляет — TArray<FTensorShape, TInlineAllocator<3>> InputTensorShapes = { FTensorShape::Make(AudioShapeData), FTensorShape::Make(MoodIndexShapeData), FTensorShape::Make(MoodIntensityShapeData) };
342 Вызывает check(RigLogicPredictor)
344 Если (RigLogicPredictor->SetInputTensorShapes(InputTensorShapes) != IModelInstanceCPU::ESetInputTensorShapesStatus::Ok)
346   Возвращает false
352 Объявляет — void* AudioDataPtr = const_cast<void*>(static_cast<const void*>(InAudioData.GetData()));
353 Объявляет — void* MoodIndexDataPtr = const_cast<void*>(static_cast<const void*>(MoodIndexArray.GetData()));
354 Объявляет — void* MoodIntensityDataPtr = const_cast<void*>(static_cast<const void*>(MoodIntensityArray.GetData()));
356 Объявляет — TArray<FTensorBindingCPU, TInlineAllocator<3>> InputBindings = { {AudioDataPtr, InAudioData.Num() * sizeof(float)}, {MoodIndexDataPtr, MoodIndexArray.Num() * sizeof(float)}, {MoodIntensityDataPtr, MoodIntensityArray.Num() * sizeof(float)} };
363 Объявляет — TArray<float> FaceParameters;
364 Объявляет — TArray<uint32, TInlineAllocator<3>> FaceParametersShapeData = { 1, NumFrames, InFaceControlNum };
365 Объявляет — TArray<FTensorShape, TInlineAllocator<1>> FaceParametersShape = { FTensorShape::Make(FaceParametersShapeData) };
366 Вызывает FaceParameters.SetNumUninitialized(FaceParametersShape[0].Volume())
368 Объявляет — TArray<float> BlinkParameters;
369 Объявляет — TArray<uint32, TInlineAllocator<3>> BlinkParametersShapeData = { 1, NumFrames, InBlinkControlNum };
370 Объявляет — TArray<FTensorShape, TInlineAllocator<1>> BlinkParametersShape = { FTensorShape::Make(BlinkParametersShapeData) };
371 Вызывает BlinkParameters.SetNumUninitialized(BlinkParametersShape[0].Volume())
373 Объявляет — const uint32 NumOutputHeadControls = static_cast<uint32>(ModelHeadControls.Num());
375 Объявляет — TArray<float> HeadParameters;
376 Объявляет — TArray<uint32, TInlineAllocator<3>> HeadParametersShapeData = { 1, NumFrames, NumOutputHeadControls };
377 Объявляет — TArray<FTensorShape, TInlineAllocator<1>> HeadParametersShape = { FTensorShape::Make(HeadParametersShapeData) };
378 Вызывает HeadParameters.SetNumUninitialized(HeadParametersShape[0].Volume())
380 Объявляет — void* FaceParametersPtr = static_cast<void*>(FaceParameters.GetData());
381 Объявляет — void* BlinkParametersPtr = static_cast<void*>(BlinkParameters.GetData());
382 Объявляет — void* HeadParametersPtr = static_cast<void*>(HeadParameters.GetData());
384 Объявляет — TArray<FTensorBindingCPU, TInlineAllocator<2>> OutputBindings = { {FaceParametersPtr, FaceParameters.Num() * sizeof(float)}, {BlinkParametersPtr, BlinkParameters.Num() * sizeof(float)}, {HeadParametersPtr, HeadParameters.Num() * sizeof(float) } };
390 Если (RigLogicPredictor->RunSync(InputBindings, OutputBindings) != IModelInstanceCPU::ESetInputTensorShapesStatus::Ok)
392   Вызывает UE_LOGF(LogSpeech2FaceSolver, Error, "The rig logic model failed to execute")
393   Возвращает false
396 Записывает в OutRigLogicValues значение MoveTemp(FaceParameters)
397 Записывает в OutRigLogicBlinkValues значение MoveTemp(BlinkParameters)
398 Записывает в OutRigLogicHeadValues значение MoveTemp(HeadParameters)
400 Возвращает true
```

<a id="sym-483659"></a>

## FSpeech2FaceInternal::GetModelMoodIndex

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.cpp, строка 403 · function

```
int32 FSpeech2FaceInternal::GetModelMoodIndex() const
```

AST · строки 403–413

```
405 Если (DesiredMood == EAudioDrivenAnimationMood::AutoDetect)
409   Возвращает -1
412 Возвращает static_cast<uint8>(DesiredMood)
```

<a id="sym-483660"></a>

## FSpeech2FaceInternal::GetFloatSamples

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.cpp, строка 415 · function

```
bool FSpeech2FaceInternal::GetFloatSamples(const TWeakObjectPtr<const USoundWave> & SoundWave,const TArray<uint8> & PcmData,uint32 SampleRate,bool bDownmixChannels,uint32 ChannelToUse,float SecondsToSkip,FloatSamples & OutSamples)
```

AST · строки 415–480

```
417 Объявляет — int16 Sample;
418 Объявляет — const uint32 TotalSampleCount = PcmData.Num() / sizeof(Sample);
419 Объявляет — const uint32 TotalSamplesToSkip = SecondsToSkip * SampleRate * SoundWave->NumChannels;
420 Если (TotalSamplesToSkip >= TotalSampleCount)
422   Вызывает UE_LOGF(LogSpeech2FaceSolver, Error, "Could not get float samples with %d skipped samples from %d samples for SoundWave %ls", TotalSamplesToSkip, TotalSampleCount, *SoundWave->GetName())
423   Возвращает false
427 Объявляет — const uint8* PcmDataPtr = PcmData.GetData() + TotalSamplesToSkip * sizeof(Sample);
429 Объявляет — const uint32 SamplesToSkipPerChannel = SecondsToSkip * SampleRate;
430 Объявляет — const uint32 SampleCountPerChannel = PcmData.Num() / (sizeof(Sample) * SoundWave->NumChannels) - SamplesToSkipPerChannel;
431 Вызывает OutSamples.SetNumUninitialized(SampleCountPerChannel)
433 Если (bDownmixChannels && SoundWave->NumChannels > 1)
435   Объявляет — const int32 SampleCount = TotalSampleCount - TotalSamplesToSkip;
437   Объявляет — Audio::FAlignedFloatBuffer Buffer;
438   Вызывает Buffer.SetNumUninitialized(SampleCount)
439   Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView((int16*)PcmDataPtr, SampleCount), Buffer)
441   Объявляет — Audio::TSampleBuffer<float> FloatSampleBuffer(Buffer, SoundWave->NumChannels, SampleRate);
442   Вызывает FloatSampleBuffer.MixBufferToChannels(1)
443   Объявляет — Audio::FAlignedFloatBuffer MonoBuffer;
444   Вызывает MonoBuffer.SetNumUninitialized(FloatSampleBuffer.GetNumSamples())
445   Записывает в MonoBuffer значение FloatSampleBuffer.GetArrayView()
446   Объявляет — const float MaxValue = Audio::ArrayMaxAbsValue(MonoBuffer);
447   Если (MaxValue > 1.f)
449     Вызывает Audio::ArrayMultiplyByConstantInPlace(MonoBuffer, 1.f / MaxValue)
452   Записывает в OutSamples значение MonoBuffer
454 Иначе
456   Цикл — for (uint32 SampleIndex = 0; SampleIndex < SampleCountPerChannel; SampleIndex++)
459     Объявляет — const uint8* SampleData = PcmDataPtr + ChannelToUse * sizeof(uint16);
460     Вызывает FMemory::Memcpy(&Sample, SampleData, sizeof(Sample))
462     Записывает в OutSamples[SampleIndex] значение Sample / 32768.0f
464     Обновляет PcmDataPtr операцией += с sizeof(Sample) * SoundWave->NumChannels
468 Если (SampleRate != AudioEncoderSampleRateHz)
470   Объявляет — FloatSamples ResampledAudio;
471   Если (!ResampleAudio(MoveTemp(OutSamples), SampleRate, AudioEncoderSampleRateHz, ResampledAudio))
473     Вызывает UE_LOGF(LogSpeech2FaceSolver, Error, "Could not resample audio from %d to %d for SoundWave %ls", SampleRate, AudioEncoderSampleRateHz, *SoundWave->GetName())
474     Возвращает false
476   Записывает в OutSamples значение MoveTemp(ResampledAudio)
479 Возвращает true
```

<a id="sym-483661"></a>

## FSpeech2FaceInternal::ResampleAudio

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.cpp, строка 482 · function

```
bool FSpeech2FaceInternal::ResampleAudio(FloatSamples InSamples,int32 InSampleRate,int32 InResampleRate,FloatSamples & OutResampledSamples)
```

AST · строки 482–510

```
484 Объявляет — const Audio::FResamplingParameters Params = { Audio::EResamplingMethod::Linear, 1, // NumChannels static_cast<float>(InSampleRate), static_cast<float>(InResampleRate), InSamples };
492 Объявляет — const int32 ExpectedSampleCount = GetOutputBufferSize(Params);
493 Вызывает OutResampledSamples.SetNumUninitialized(ExpectedSampleCount)
495 Объявляет — Audio::FResamplerResults Result;
496 Записывает в Result.OutBuffer значение &OutResampledSamples
498 Объявляет — const bool bIsSuccess = Audio::Resample(Params, Result);
499 Если (!bIsSuccess)
501   Возвращает false
504 Если (Result.OutputFramesGenerated != ExpectedSampleCount)
506   Вызывает OutResampledSamples.SetNum(Result.OutputFramesGenerated, EAllowShrinking::No)
509 Возвращает true
```

<a id="sym-483662"></a>

## FSpeech2FaceInternal::ResampleAnimation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.cpp, строка 512 · function

```
TArray<FSpeech2Face::FAnimationFrame> FSpeech2FaceInternal::ResampleAnimation(TArrayView<const float> InRawAnimation,TArrayView<const FString> InRigControlNames,uint32 ControlNum,float InOutputFps)
```

AST · строки 512–546

```
514 Объявляет — const uint32 RawFrameCount = InRawAnimation.Num() / ControlNum;
515 Объявляет — const float AnimationLengthSec = RawFrameCount * RigLogicPredictorFrameDuration;
516 Объявляет — const uint32 ResampledFrameCount = FMath::FloorToInt32(AnimationLengthSec * InOutputFps);
519 Объявляет — TArray<FSpeech2Face::FAnimationFrame> ResampledAnimation;
520 Вызывает ResampledAnimation.AddDefaulted(ResampledFrameCount)
522 Цикл — for (uint32 ResampledFrameIndex = 0; ResampledFrameIndex < ResampledFrameCount; ++ResampledFrameIndex)
525   Объявляет — const float FrameStartSec = ResampledFrameIndex / InOutputFps;
526   Объявляет — const float RawFrameIndex = FMath::Clamp(FrameStartSec * RigLogicPredictorOutputFps, 0, RawFrameCount - 1);
529   Объявляет — const uint32 PrevRawFrameIndex = FMath::FloorToInt32(RawFrameIndex);
530   Объявляет — const uint32 NextRawFrameIndex = FMath::CeilToInt32(RawFrameIndex);
531   Объявляет — const float RawFramesDelta = RawFrameIndex - PrevRawFrameIndex;
534   Вызывает ResampledAnimation[ResampledFrameIndex].Reserve(ControlNum)
535   Цикл — for (uint32 ControlIndex = 0; ControlIndex < ControlNum; ++ControlIndex)
537     Объявляет — const float PrevRawControlValue = InRawAnimation[PrevRawFrameIndex * ControlNum + ControlIndex];
538     Объявляет — const float NextRawControlValue = InRawAnimation[NextRawFrameIndex * ControlNum + ControlIndex];
539     Объявляет — const float ResampledValue = FMath::Lerp(PrevRawControlValue, NextRawControlValue, RawFramesDelta);
541     Вызывает ResampledAnimation[ResampledFrameIndex].Add(InRigControlNames[ControlIndex], ResampledValue)
545 Возвращает ResampledAnimation
```

<a id="sym-483663"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSpeech2FaceSolver,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-483664"></a>

## FSpeech2FaceInternal::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.h, строка 17 · prototype

```
TUniquePtr<FSpeech2FaceInternal> FSpeech2FaceInternal::Create(const FAudioDrivenAnimationModels & InModels)
```

[Разбор связанной реализации](symbols-0484.md#sym-483651)

<a id="sym-483665"></a>

## FSpeech2FaceInternal::GenerateFaceAnimation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.h, строка 19 · prototype

```
bool FSpeech2FaceInternal::GenerateFaceAnimation(const FSpeech2Face::FAudioParams & InAudioParams,float InOutputAnimationFps,bool bInGenerateBlinks,TFunction<bool ()> InShouldCancelCallback,TArray<FSpeech2Face::FAnimationFrame> & OutAnimation,TArray<FSpeech2Face::FAnimationFrame> & OutHeadAnimation) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483654)

<a id="sym-483666"></a>

## FSpeech2FaceInternal::SetMood

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.h, строка 26 · prototype

```
void FSpeech2FaceInternal::SetMood(const EAudioDrivenAnimationMood & InMood)
```

[Разбор связанной реализации](symbols-0484.md#sym-483655)

<a id="sym-483667"></a>

## FSpeech2FaceInternal::SetMoodIntensity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.h, строка 27 · prototype

```
void FSpeech2FaceInternal::SetMoodIntensity(float InMoodIntensity)
```

[Разбор связанной реализации](symbols-0484.md#sym-483656)

<a id="sym-483668"></a>

## FSpeech2FaceInternal::FSpeech2FaceInternal

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.h, строка 36 · prototype

```
FSpeech2FaceInternal::FSpeech2FaceInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-483669"></a>

## FSpeech2FaceInternal::Init

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.h, строка 37 · prototype

```
bool FSpeech2FaceInternal::Init(const FAudioDrivenAnimationModels & InModels)
```

[Разбор связанной реализации](symbols-0484.md#sym-483652)

<a id="sym-483670"></a>

## FSpeech2FaceInternal::TryLoadModelData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.h, строка 38 · prototype

```
TSharedPtr<UE::NNE::IModelInstanceCPU> FSpeech2FaceInternal::TryLoadModelData(const FSoftObjectPath & InModelAssetPath)
```

[Разбор связанной реализации](symbols-0484.md#sym-483653)

<a id="sym-483671"></a>

## FSpeech2FaceInternal::GetFloatSamples

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.h, строка 40 · prototype

```
bool FSpeech2FaceInternal::GetFloatSamples(const TWeakObjectPtr<const USoundWave> & SoundWave,const TArray<uint8> & PcmData,uint32 SampleRate,bool bDownmixChannels,uint32 ChannelToUse,float SecondsToSkip,FloatSamples & OutSamples)
```

[Разбор связанной реализации](symbols-0484.md#sym-483660)

<a id="sym-483672"></a>

## FSpeech2FaceInternal::ResampleAudio

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.h, строка 41 · prototype

```
bool FSpeech2FaceInternal::ResampleAudio(FloatSamples InSamples,int32 InSampleRate,int32 InResampleRate,FloatSamples & OutResampledSamples)
```

[Разбор связанной реализации](symbols-0484.md#sym-483661)

<a id="sym-483673"></a>

## FSpeech2FaceInternal::ExtractAudioFeatures

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.h, строка 42 · prototype

```
bool FSpeech2FaceInternal::ExtractAudioFeatures(const FloatSamples & Samples,const TSharedPtr<UE::NNE::IModelInstanceCPU> & AudioExtractor,TArray<float> & OutAudioData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483657)

<a id="sym-483674"></a>

## FSpeech2FaceInternal::RunPredictor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.h, строка 44 · prototype

```
bool FSpeech2FaceInternal::RunPredictor(uint32 ControlNum,uint32 BlinkControlNum,uint32 SamplesNum,const TArray<float> & AudioData,TArray<float> & OutRigLogicValues,TArray<float> & OutRigLogicBlinkValues,TArray<float> & OutRigLogicHeadValues) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483658)

<a id="sym-483675"></a>

## FSpeech2FaceInternal::ResampleAnimation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.h, строка 55 · prototype

```
TArray<FSpeech2Face::FAnimationFrame> FSpeech2FaceInternal::ResampleAnimation(TArrayView<const float> InRawAnimation,TArrayView<const FString> InRigControlNames,uint32 ControlNum,float InOutputFps)
```

[Разбор связанной реализации](symbols-0484.md#sym-483662)

<a id="sym-483676"></a>

## FSpeech2FaceInternal::GetModelMoodIndex

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Private/Speech2FaceInternal.h, строка 56 · prototype

```
int32 FSpeech2FaceInternal::GetModelMoodIndex() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483659)

<a id="sym-483677"></a>

## FAudioDrivenAnimationModels::FAudioDrivenAnimationModels

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Public/AudioDrivenAnimationConfig.h, строка 17 · prototype

```
UE_API FAudioDrivenAnimationModels::FAudioDrivenAnimationModels()
```

[Разбор связанной реализации](symbols-0484.md#sym-483603)

<a id="sym-483678"></a>

## FSpeech2Face::FAudioParams::FAudioParams

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Public/Speech2Face.h, строка 25 · function

```
FSpeech2Face::FAudioParams::FAudioParams(TWeakObjectPtr<const USoundWave> InSpeechRecording,float InAudioStartOffsetSec=0,bool bInMixChannels=true,int32 InAudioChannelIndex=0)
```

AST · строки 25–28

```
25 Инициализирует — : SpeechRecording(MoveTemp(InSpeechRecording)), AudioStartOffsetSec(InAudioStartOffsetSec), bDownmixChannels(bInMixChannels), AudioChannelIndex(InAudioChannelIndex)
27 Пустое тело функции.
```

<a id="sym-483679"></a>

## FSpeech2Face::~FSpeech2Face

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Public/Speech2Face.h, строка 41 · prototype

```
FSpeech2Face::~FSpeech2Face()
```

[Разбор связанной реализации](symbols-0484.md#sym-483616)

<a id="sym-483680"></a>

## FSpeech2Face::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Public/Speech2Face.h, строка 49 · prototype

```
TUniquePtr<FSpeech2Face> FSpeech2Face::Create()
```

[Разбор связанной реализации](symbols-0484.md#sym-483617)

Комментарий исходника

```
Creates a FSpeech2Face instance. The instance can be reused and can be used to generate different animation in parallel. The necessary neural 
network models are loaded during creation.

@return Returns the instance of FSpeech2Face if successful, nullptr otherwise.
```

<a id="sym-483681"></a>

## FSpeech2Face::Create

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Public/Speech2Face.h, строка 57 · prototype

```
TUniquePtr<FSpeech2Face> FSpeech2Face::Create(const FAudioDrivenAnimationModels & InModels)
```

[Разбор связанной реализации](symbols-0484.md#sym-483618)

Комментарий исходника

```
Creates a FSpeech2Face instance, using the specified models. The instance can be reused and can be used to
generate different animation in parallel. The necessary neural network models are loaded during creation.

@return Returns the instance of FSpeech2Face if successful, nullptr otherwise.
```

<a id="sym-483682"></a>

## FSpeech2Face::SetMood

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Public/Speech2Face.h, строка 62 · prototype

```
void FSpeech2Face::SetMood(const EAudioDrivenAnimationMood & InMood)
```

[Разбор связанной реализации](symbols-0484.md#sym-483619)

Комментарий исходника

```
Sets the desired mood for the resulting animation.
```

<a id="sym-483683"></a>

## FSpeech2Face::SetMoodIntensity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Public/Speech2Face.h, строка 67 · prototype

```
void FSpeech2Face::SetMoodIntensity(float InMoodIntensity)
```

[Разбор связанной реализации](symbols-0484.md#sym-483620)

Комментарий исходника

```
Sets the desired mood intensity for the resulting animation.
```

<a id="sym-483684"></a>

## FSpeech2Face::GenerateFaceAnimation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Public/Speech2Face.h, строка 81 · prototype

```
bool FSpeech2Face::GenerateFaceAnimation(const FAudioParams & InAudioParams,float InOutputAnimationFps,bool bInGenerateBlinks,TFunction<bool ()> InShouldCancelCallback,TArray<FAnimationFrame> & OutAnimation,TArray<FAnimationFrame> & OutHeadAnimation)
```

[Разбор связанной реализации](symbols-0484.md#sym-483622)

Комментарий исходника

```
Generates RigLogic face animation based on the input audio. Generated animation uses the so called "face board" rig controls.

Raw animation is generated at 50 FPS which is then resampled to the specified FPS using the nearest neighbour algorithm.

@param InAudioParams Parameters for the audio - USoundWave asset, start offset and channel from the asset that should be used.
@param InOutputAnimationFps The FPS that the output animation should have.
@param bInGenerateBlinks Option to generate blink animation
@param OutAnimation Generated animation. Each AnimationFrame is map that maps a rig control to it's value for that frame.
@param OutHeadAnimation Generated animation for the head pose. Each AnimationFrame is map that maps a rig control to it's value for that frame.
@return Returns true if the operation was successful and false otherwise.
```

<a id="sym-483685"></a>

## FSpeech2Face::FSpeech2Face

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Public/Speech2Face.h, строка 90 · prototype

```
FSpeech2Face::FSpeech2Face(TUniquePtr<FSpeech2FaceInternal> InPimpl)
```

[Разбор связанной реализации](symbols-0484.md#sym-483621)

<a id="sym-483686"></a>

## UE::MetaHuman::ReplaceHeadGuiControlsWithRaw

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Public/Speech2Face.h, строка 100 · prototype

```
UE_INTERNAL void UE::MetaHuman::ReplaceHeadGuiControlsWithRaw(TMap<FString,float> & OutControlMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-483687"></a>

## UE::MetaHuman::GetMouthOnlyRawControls

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Public/Speech2Face.h, строка 103 · prototype

```
UE_INTERNAL TSet<FString> UE::MetaHuman::GetMouthOnlyRawControls()
```

Реализация для этой записи пока не установлена.

<a id="sym-483688"></a>

## UE::MetaHuman::GetHeadPoseTransformFromRawControls

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanSpeech2Face/Public/Speech2Face.h, строка 106 · prototype

```
UE_INTERNAL FTransform UE::MetaHuman::GetHeadPoseTransformFromRawControls(const TMap<FString,float> & InAnimationData)
```

Реализация для этой записи пока не установлена.

<a id="sym-483689"></a>

## FMetaHumanEditorViewportClient::FMetaHumanEditorViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 26 · function

```
FMetaHumanEditorViewportClient::FMetaHumanEditorViewportClient(FPreviewScene * InPreviewScene,UMetaHumanViewportSettings * InViewportSettings)
```

AST · строки 26–79

```
27 Инициализирует — : FEditorViewportClient{ nullptr, InPreviewScene }
29 Вызывает OverrideNearClipPlane(0.1f)
30 Записывает в WidgetMode значение UE::Widget::WM_None
31 Записывает в bIsManipulating значение false
33 Вызывает AddRealtimeOverride(true, LOCTEXT("RealtimeOverrideMessage_MetaHumanViewport", "MetaHuman"))
34 Вызывает SetRealtime(true)
36 Вызывает EngineShowFlags.SetSelectionOutline(GetDefault<ULevelEditorViewportSettings>()->bUseSelectionOutline)
37 Вызывает EngineShowFlags.SetAntiAliasing(false)
39 Записывает в ViewportSettings значение InViewportSettings != nullptr ? InViewportSettings : NewObject<UMetaHumanViewportSettings>()
41 Вызывает ABSceneCaptureComponents.Add(EABImageViewMode::A)
42 Вызывает ABSceneCaptureComponents.Add(EABImageViewMode::B)
44 Вызывает SetViewLocation(ViewportSettings->CameraState.Location)
45 Вызывает SetViewRotation(ViewportSettings->CameraState.Rotation)
46 Вызывает SetLookAtLocation(ViewportSettings->CameraState.LookAt)
47 Записывает в ViewFOV значение ViewportSettings->CameraState.ViewFOV
49 Записывает в CameraSpeedSettings значение FEditorViewportCameraSpeedSettings::FromUIRange( ViewportSettings->CameraState.CameraSpeed, ViewportSettings->CameraState.MinCameraSpeed, ViewportSettings->CameraState.MaxCameraSpeed )
55 Вызывает DepthDataFootage.SetNear(ViewportSettings->DepthNear)
56 Вызывает DepthDataFootage.SetFar(ViewportSettings->DepthFar)
58 Записывает в ExposureSettings.bFixed значение true
59 Записывает в ExposureSettings.FixedEV100 значение InViewportSettings->GetEV100(EABImageViewMode::Current)
61 Записывает в PostProcessComponent значение NewObject<UPostProcessComponent>(GetTransientPackage(), NAME_None, RF_Transient)
62 Записывает в PostProcessComponent->Settings значение GetDefaultPostProcessSettings()
65 Вызывает PreviewScene->AddComponent(PostProcessComponent, FTransform::Identity)
67 Вызывает EngineShowFlags.DisableAdvancedFeatures()
70 Вызывает OnGetAllPrimitiveComponentsDelegate.BindLambda([] { return TArray<UPrimitiveComponent*>{}; })
75 Вызывает OnGetPrimitiveComponentInstanceDelegate.BindLambda([](UPrimitiveComponent* InComponent) { return InComponent; })
```

<a id="sym-483690"></a>

## FMetaHumanEditorViewportClient::FMetaHumanEditorViewportClient::__anon88d27d650102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 71 · function

```
FMetaHumanEditorViewportClient::FMetaHumanEditorViewportClient::__anon88d27d650102
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — []
72 Возвращает TArray<UPrimitiveComponent*>{}
```

<a id="sym-483691"></a>

## FMetaHumanEditorViewportClient::FMetaHumanEditorViewportClient::__anon88d27d650202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 76 · function

```
FMetaHumanEditorViewportClient::FMetaHumanEditorViewportClient::__anon88d27d650202(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — []
77 Возвращает InComponent
```

<a id="sym-483692"></a>

## FMetaHumanEditorViewportClient::~FMetaHumanEditorViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 81 · prototype

```
FMetaHumanEditorViewportClient::~FMetaHumanEditorViewportClient()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-483693"></a>

## FMetaHumanEditorViewportClient::Tick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 83 · function

```
void FMetaHumanEditorViewportClient::Tick(float InDeltaSeconds)
```

AST · строки 83–98

```
85 Если (!IsNavigationLocked())
89   Вызывает FEditorViewportClient::Tick(InDeltaSeconds)
92 Если (!GIntraFrameDebuggingGameThread && GetPreviewScene() != nullptr)
96   Вызывает GetPreviewScene()->GetWorld()->Tick(LEVELTICK_ViewportsOnly, InDeltaSeconds)
```

<a id="sym-483694"></a>

## FMetaHumanEditorViewportClient::ProcessClick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 100 · function

```
void FMetaHumanEditorViewportClient::ProcessClick(FSceneView & InView,HHitProxy * InHitProxy,FKey InKey,EInputEvent InEvent,uint32 InHitX,uint32 InHitY)
```

AST · строки 100–116

```
102 Объявляет — const FViewportClick Click(&InView, this, InKey, InEvent, InHitX, InHitY);
104 Если (InHitProxy != nullptr)
106   Если (HActor* ActorProxy = HitProxyCast<HActor>(InHitProxy))
108     Если (ActorProxy->PrimComponent)
110       Вызывает OnPrimitiveComponentClickedDelegate.ExecuteIfBound(ActorProxy->PrimComponent)
115 Вызывает FEditorViewportClient::ProcessClick(InView, InHitProxy, InKey, InEvent, InHitX, InHitY)
```

<a id="sym-483695"></a>

## FMetaHumanEditorViewportClient::GetWidgetMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 118 · function

```
UE::Widget::EWidgetMode FMetaHumanEditorViewportClient::GetWidgetMode() const
```

AST · строки 118–121

```
120 Возвращает GetSelectedPrimitiveComponents().IsEmpty() ? UE::Widget::WM_None : WidgetMode
```

<a id="sym-483696"></a>

## FMetaHumanEditorViewportClient::SetWidgetMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 123 · function

```
void FMetaHumanEditorViewportClient::SetWidgetMode(UE::Widget::EWidgetMode InWidgetMode)
```

AST · строки 123–133

```
125 Записывает в WidgetMode значение InWidgetMode
127 Объявляет — const TArray<UPrimitiveComponent*> SelectedComponents = GetSelectedPrimitiveComponents();
129 Если (WidgetMode == UE::Widget::WM_Scale && !SelectedComponents.IsEmpty())
131   Записывает в InitialPivotLocation значение GetComponentsBoundingBox(SelectedComponents).GetCenter()
```

<a id="sym-483697"></a>

## FMetaHumanEditorViewportClient::GetWidgetLocation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 135 · function

```
FVector FMetaHumanEditorViewportClient::GetWidgetLocation() const
```

AST · строки 135–150

```
137 Объявляет — FVector Location = FVector::ZeroVector;
139 Если (WidgetMode == UE::Widget::WM_Scale)
141   Записывает в Location значение InitialPivotLocation
143 Иначе
145   Объявляет — const TArray<UPrimitiveComponent*> SelectedComponents = GetSelectedPrimitiveComponents();
146   Записывает в Location значение GetComponentsBoundingBox(SelectedComponents).GetCenter()
149 Возвращает Location
```

<a id="sym-483698"></a>

## FMetaHumanEditorViewportClient::TrackingStarted

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 152 · function

```
void FMetaHumanEditorViewportClient::TrackingStarted(const FInputEventState & InInputState,bool bInIsDraggingWidget,bool bInNudge)
```

AST · строки 152–178

```
154 Если (!bIsManipulating && bInIsDraggingWidget)
158   Вызывает GEditor->DisableDeltaModification(true)
160   Объявляет — const TArray<UPrimitiveComponent*> SelectedComponents = GetSelectedPrimitiveComponents();
162   Если (!ScopedTransaction.IsValid() && !SelectedComponents.IsEmpty())
164     Записывает в ScopedTransaction значение MakeUnique<FScopedTransaction>(LOCTEXT("MoveMultipleIdentityComponents", "Modify Multiple"))
167   Перебор — for (UPrimitiveComponent* SelectedComponentPtr : SelectedComponents)
169     Объявляет — TWeakObjectPtr<UPrimitiveComponent> SelectedComponent(SelectedComponentPtr);
170     Если (SelectedComponent.IsValid())
172       Вызывает SelectedComponent->Modify()
176   Записывает в bIsManipulating значение true
```

<a id="sym-483699"></a>

## FMetaHumanEditorViewportClient::TrackingStopped

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 180 · function

```
void FMetaHumanEditorViewportClient::TrackingStopped()
```

AST · строки 180–196

```
182 Если (bIsManipulating)
185   Вызывает ScopedTransaction.Reset()
188   Вызывает GEditor->DisableDeltaModification(false)
191   Объявляет — const TArray<UPrimitiveComponent*> SelectedComponents = GetSelectedPrimitiveComponents();
192   Записывает в InitialPivotLocation значение GetComponentsBoundingBox(SelectedComponents).GetCenter()
194   Записывает в bIsManipulating значение false
```

<a id="sym-483700"></a>

## FMetaHumanEditorViewportClient::InputWidgetDelta

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 198 · function

```
bool FMetaHumanEditorViewportClient::InputWidgetDelta(FViewport * InViewport,EAxisList::Type InCurrentAxis,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 198–243

```
200 Объявляет — bool bHandled = false;
202 Объявляет — const TArray<UPrimitiveComponent*> SelectedComponents = GetSelectedPrimitiveComponents();
203 Объявляет — TArray<UPrimitiveComponent*> SelectedComponentInstances;
204 Вызывает Algo::Transform(SelectedComponents, SelectedComponentInstances, [this](UPrimitiveComponent* InComponent) { return OnGetPrimitiveComponentInstanceDelegate.IsBound() ? OnGetPrimitiveComponentInstanceDelegate.Execute(InComponent) : nullptr; })
209 Если (bIsManipulating && InCurrentAxis != EAxisList::None && !SelectedComponents.IsEmpty())
212   Объявляет — const FVector PivotLocation = WidgetMode == UE::Widget::WM_Scale ? InitialPivotLocation : GetComponentsBoundingBox(SelectedComponents).GetCenter();
214   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < SelectedComponents.Num(); ++ComponentIndex)
216     Объявляет — UPrimitiveComponent* SceneComponent = SelectedComponents[ComponentIndex];
217     Объявляет — UPrimitiveComponent* SceneComponentInstance = SelectedComponentInstances[ComponentIndex];
220     Вызывает FComponentEditorUtils::AdjustComponentDelta(SceneComponent, InDrag, InRot)
223     Объявляет — const bool bDelta = true;
224     Вызывает GUnrealEd->ApplyDeltaToComponent(SceneComponent, bDelta, &InDrag, &InRot, &InScale, PivotLocation)
231     Если (SceneComponentInstance != nullptr)
233       Вызывает SceneComponentInstance->SetWorldTransform(SceneComponent->GetComponentTransform())
236     Вызывает SceneComponent->TransformUpdated.Broadcast(SceneComponent, EUpdateTransformFlags::None, ETeleportType::None)
239   Записывает в bHandled значение true
242 Возвращает bHandled
```

<a id="sym-483701"></a>

## FMetaHumanEditorViewportClient::InputWidgetDelta::__anon88d27d650302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 205 · function

```
FMetaHumanEditorViewportClient::InputWidgetDelta::__anon88d27d650302(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — [this]
206 Возвращает OnGetPrimitiveComponentInstanceDelegate.IsBound() ? OnGetPrimitiveComponentInstanceDelegate.Execute(InComponent) : nullptr
```

<a id="sym-483702"></a>

## FMetaHumanEditorViewportClient::PerspectiveCameraMoved

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 245 · function

```
void FMetaHumanEditorViewportClient::PerspectiveCameraMoved()
```

AST · строки 245–252

```
247 Записывает в bIsCameraMoving значение true
249 Вызывает OnCameraMovedDelegate.Broadcast()
251 Вызывает StoreCameraStateInViewportSettings()
```

<a id="sym-483703"></a>

## FMetaHumanEditorViewportClient::EndCameraMovement

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 254 · function

```
void FMetaHumanEditorViewportClient::EndCameraMovement()
```

AST · строки 254–262

```
256 Если (bIsCameraMoving && !bIsTracking)
258   Вызывает OnCameraStoppedDelegate.Broadcast()
260   Записывает в bIsCameraMoving значение false
```

<a id="sym-483704"></a>

## FMetaHumanEditorViewportClient::UpdateMouseDelta

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 264 · function

```
void FMetaHumanEditorViewportClient::UpdateMouseDelta()
```

AST · строки 264–270

```
266 Если (!IsNavigationLocked())
268   Вызывает FEditorViewportClient::UpdateMouseDelta()
```

<a id="sym-483705"></a>

## FMetaHumanEditorViewportClient::SetCameraSpeedSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 272 · function

```
void FMetaHumanEditorViewportClient::SetCameraSpeedSettings(const FEditorViewportCameraSpeedSettings & InCameraSpeedSettings)
```

AST · строки 272–278

```
274 Вызывает FEditorViewportClient::SetCameraSpeedSettings(InCameraSpeedSettings)
275 Записывает в ViewportSettings->CameraState.CameraSpeed значение InCameraSpeedSettings.GetCurrentSpeed()
276 Записывает в ViewportSettings->CameraState.MinCameraSpeed значение InCameraSpeedSettings.GetMinUISpeed()
277 Записывает в ViewportSettings->CameraState.MaxCameraSpeed значение InCameraSpeedSettings.GetMaxUISpeed()
```

<a id="sym-483706"></a>

## FMetaHumanEditorViewportClient::AddReferencedObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 280 · function

```
void FMetaHumanEditorViewportClient::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 280–288

```
282 Вызывает FEditorViewportClient::AddReferencedObjects(InCollector)
284 Если (ViewportSettings != nullptr)
286   Вызывает InCollector.AddReferencedObject(ViewportSettings)
```

<a id="sym-483707"></a>

## FMetaHumanEditorViewportClient::GetReferencerName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 290 · function

```
FString FMetaHumanEditorViewportClient::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMetaHumanEditorViewportClient". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает TEXT("FMetaHumanEditorViewportClient")
```

<a id="sym-483708"></a>

## FMetaHumanEditorViewportClient::FocusViewportOnSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 295 · function

```
void FMetaHumanEditorViewportClient::FocusViewportOnSelection()
```

AST · строки 295–300

```
297 Объявляет — const TArray<UPrimitiveComponent*> SelectedComponents = GetSelectedPrimitiveComponents();
298 Объявляет — const FBox BoundingBox = GetComponentsBoundingBox(SelectedComponents);
299 Вызывает FocusViewportOnBox(BoundingBox)
```

<a id="sym-483709"></a>

## FMetaHumanEditorViewportClient::UpdateABVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 302 · function

```
void FMetaHumanEditorViewportClient::UpdateABVisibility(bool bInSetViewpoint)
```

AST · строки 302–493

```
304 Если (!EditorViewportWidget.IsValid())
306   Завершает вызов без значения
310 Объявляет — TArray<UPrimitiveComponent*> AllComponents;
311 Объявляет — TMap<EABImageViewMode, TArray<UPrimitiveComponent*>> HiddenComponentsForView;
312 Вызывает GetAllComponentsAndComponentsHiddenForView(AllComponents, HiddenComponentsForView)
313 Объявляет — const bool bIsAnyFootageComponentVisible = IsAnyFootageComponentVisible(AllComponents, HiddenComponentsForView);
315 Вызывает UpdateCameraViewportFromFootage(AllComponents, bIsAnyFootageComponentVisible, bInSetViewpoint)
318 Объявляет — constexpr bool bDirect = true;
319 Объявляет — FAdvancedPreviewScene* AdvancedPreviewScene = static_cast<FAdvancedPreviewScene*>(GetPreviewScene());
320 Вызывает AdvancedPreviewScene->SetEnvironmentVisibility(!bIsAnyFootageComponentVisible, bDirect)
321 Вызывает AdvancedPreviewScene->SetFloorVisibility(!bIsAnyFootageComponentVisible, bDirect)
324 Объявляет — constexpr bool bClearHiddenComponents = true;
325 Вызывает UpdateSceneCaptureComponents(bClearHiddenComponents)
327 Объявляет — constexpr bool bPropagateToChildren = true;
330 Перебор — for (UPrimitiveComponent* Component : AllComponents)
332   Если (OnGetPrimitiveComponentInstanceDelegate.IsBound())
334     Если (UPrimitiveComponent* ComponentInstance = OnGetPrimitiveComponentInstanceDelegate.Execute(Component))
336       Вызывает ComponentInstance->SetVisibility(true, bPropagateToChildren)
340   Вызывает Component->SetVisibility(true, bPropagateToChildren)
343 Объявляет — bool bDepthMapIsVisible = false;
344 Если (IsShowingSingleView())
348   Объявляет — const EABImageViewMode CurrentABViewMode = GetABViewMode();
349   Объявляет — const EABImageViewMode OppositeABViewMode = CurrentABViewMode == EABImageViewMode::A ? EABImageViewMode::B : EABImageViewMode::A;
350   Записывает в bDepthMapIsVisible значение IsDepthMeshVisible(CurrentABViewMode)
352   Вызывает SetViewMode(ViewportSettings->GetViewModeIndex(CurrentABViewMode))
353   Записывает в ExposureSettings.FixedEV100 значение ViewportSettings->GetEV100(CurrentABViewMode)
355   Если (GetTrackerImageViewer()->IsTextureView())
357     Объявляет — UMetaHumanSceneCaptureComponent2D* SceneCaptureComponent = ABSceneCaptureComponents[CurrentABViewMode];
359     Если (!UMetaHumanViewportSettings::IsExtendDefaultLuminanceRangeEnabled())
361       Записывает в ExposureSettings.FixedEV100 значение EV100ToLuminance(ExposureSettings.FixedEV100)
366     Вызывает SceneCaptureComponent->SetViewMode(ViewportSettings->GetViewModeIndex(CurrentABViewMode))
368     Записывает в SceneCaptureComponent->PostProcessSettings.AutoExposureMinBrightness значение ExposureSettings.FixedEV100
369     Записывает в SceneCaptureComponent->PostProcessSettings.AutoExposureMaxBrightness значение ExposureSettings.FixedEV100
372   Объявляет — const TArray<UPrimitiveComponent*>& HiddenComponents = HiddenComponentsForView[CurrentABViewMode];
373   Перебор — for (UPrimitiveComponent* Component : HiddenComponents)
375     Если (OnGetPrimitiveComponentInstanceDelegate.IsBound())
377       Если (UPrimitiveComponent* InstanceComponent = OnGetPrimitiveComponentInstanceDelegate.Execute(Component))
379         Вызывает InstanceComponent->SetVisibility(false, bPropagateToChildren)
383     Вызывает Component->SetVisibility(false, bPropagateToChildren)
386   Перебор — for (UPrimitiveComponent* Component : AllComponents)
390     Если (UMetaHumanFootageComponent* FootageComponent = Cast<UMetaHumanFootageComponent>(Component))
392       Объявляет — const bool bIsVisibleInCurrentView = !HiddenComponents.Contains(FootageComponent);
394       Если (OnGetPrimitiveComponentInstanceDelegate.IsBound())
396         Если (UMetaHumanFootageComponent* FootageComponentInstance = Cast<UMetaHumanFootageComponent>(OnGetPrimitiveComponentInstanceDelegate.Execute(FootageComponent)))
398           Вызывает FootageComponentInstance->SetFootageVisible(CurrentABViewMode, bIsVisibleInCurrentView)
399           Вызывает FootageComponentInstance->SetFootageVisible(OppositeABViewMode, false)
403       Вызывает FootageComponent->SetFootageVisible(CurrentABViewMode, bIsVisibleInCurrentView)
404       Вызывает FootageComponent->SetFootageVisible(OppositeABViewMode, false)
408 Иначе
410   Записывает в bDepthMapIsVisible значение IsDepthMeshVisible(EABImageViewMode::A) || IsDepthMeshVisible(EABImageViewMode::B)
412   Перебор — for (const TPair<EABImageViewMode, TObjectPtr<UMetaHumanSceneCaptureComponent2D>>& ViewStatePair : ABSceneCaptureComponents)
414     Объявляет — const EABImageViewMode CurrentABViewMode = ViewStatePair.Key;
415     Объявляет — UMetaHumanSceneCaptureComponent2D* SceneCaptureComponent = ViewStatePair.Value;
418     Объявляет — const EViewModeIndex ViewMode = GetViewModeIndexForABViewMode(CurrentABViewMode);
419     Вызывает SceneCaptureComponent->SetViewMode(ViewMode)
422     Вызывает SceneCaptureComponent->ClearHiddenComponents()
424     Если (OnGetPrimitiveComponentInstanceDelegate.IsBound())
426       Объявляет — const TArray<UPrimitiveComponent*>& HiddenComponents = HiddenComponentsForView[CurrentABViewMode];
427       Перебор — for (UPrimitiveComponent* Component : HiddenComponents)
429         Если (UPrimitiveComponent* ComponentInstance = OnGetPrimitiveComponentInstanceDelegate.Execute(Component))
431           Вызывает SceneCaptureComponent->HideComponent(ComponentInstance)
433           Объявляет — constexpr bool bIncludeAllDescendants = true;
434           Объявляет — TArray<USceneComponent*> ChildComponents;
435           Вызывает ComponentInstance->GetChildrenComponents(bIncludeAllDescendants, ChildComponents)
437           Перебор — for (USceneComponent* ChildComponent : ChildComponents)
439             Если (UPrimitiveComponent* ChildPrimitiveComponent = Cast<UPrimitiveComponent>(ChildComponent))
441               Вызывает SceneCaptureComponent->HideComponent(ChildPrimitiveComponent)
445         Иначе
447           Вызывает SceneCaptureComponent->HideComponent(Component)
449           Объявляет — constexpr bool bIncludeAllDescendants = true;
450           Объявляет — TArray<USceneComponent*> ChildComponents;
451           Вызывает Component->GetChildrenComponents(bIncludeAllDescendants, ChildComponents)
453           Перебор — for (USceneComponent* ChildComponent : ChildComponents)
455             Если (UPrimitiveComponent* ChildPrimitiveComponent = Cast<UPrimitiveComponent>(ChildComponent))
457               Вызывает SceneCaptureComponent->HideComponent(ChildPrimitiveComponent)
465       Перебор — for (UPrimitiveComponent* Component : AllComponents)
467         Если (UMetaHumanFootageComponent* FootageSceneComponent = Cast<UMetaHumanFootageComponent>(Component))
469           Если (UMetaHumanFootageComponent* FootageComponentInstance = Cast<UMetaHumanFootageComponent>(OnGetPrimitiveComponentInstanceDelegate.Execute(FootageSceneComponent)))
471             Объявляет — const bool bIsVisibleInCurrentView = !HiddenComponents.Contains(FootageSceneComponent);
473             Вызывает FootageComponentInstance->SetFootageVisible(CurrentABViewMode, bIsVisibleInCurrentView)
475             Если (!bIsVisibleInCurrentView)
477               Вызывает SceneCaptureComponent->HideComponent(FootageComponentInstance->GetFootagePlaneComponent(CurrentABViewMode))
481             Объявляет — const EABImageViewMode OppositeABViewMode = CurrentABViewMode == EABImageViewMode::A ? EABImageViewMode::B : EABImageViewMode::A;
482             Вызывает SceneCaptureComponent->HideComponent(FootageComponentInstance->GetFootagePlaneComponent(OppositeABViewMode))
491 Вызывает OnUpdateDepthMapVisibilityDelegate.ExecuteIfBound(bDepthMapIsVisible)
492 Вызывает Invalidate()
```

<a id="sym-483710"></a>

## FMetaHumanEditorViewportClient::CanChangeEV100

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 495 · function

```
bool FMetaHumanEditorViewportClient::CanChangeEV100(EABImageViewMode InViewMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 495–498

```
497 Возвращает true
```

<a id="sym-483711"></a>

## FMetaHumanEditorViewportClient::CanChangeViewMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 500 · function

```
bool FMetaHumanEditorViewportClient::CanChangeViewMode(EABImageViewMode InViewMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 500–503

```
502 Возвращает true
```

<a id="sym-483712"></a>

## FMetaHumanEditorViewportClient::GetActiveFootageComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 505 · function

```
UMetaHumanFootageComponent * FMetaHumanEditorViewportClient::GetActiveFootageComponent(const TArray<UPrimitiveComponent * > & InAllComponents) const
```

AST · строки 505–512

```
507 Объявляет — UMetaHumanFootageComponent* FootageComponent = nullptr;
509 Вызывает InAllComponents.FindItemByClass<UMetaHumanFootageComponent>(&FootageComponent)
511 Возвращает FootageComponent
```

<a id="sym-483713"></a>

## FMetaHumanEditorViewportClient::GetSetViewpoint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 514 · function

```
bool FMetaHumanEditorViewportClient::GetSetViewpoint() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 514–517

```
516 Возвращает true
```

<a id="sym-483714"></a>

## FMetaHumanEditorViewportClient::UpdateCameraViewportFromFootage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 519 · function

```
void FMetaHumanEditorViewportClient::UpdateCameraViewportFromFootage(const TArray<UPrimitiveComponent * > & InAllComponents,bool bInIsAnyFootageComponentVisible,bool bInSetViewpoint)
```

AST · строки 519–587

```
521 Объявляет — TSharedRef<STrackerImageViewer> ABImage = GetTrackerImageViewer();
523 Объявляет — UMetaHumanFootageComponent* FootageComponent = GetActiveFootageComponent(InAllComponents);
524 Объявляет — FBox2D FootageScreenRect = {};
525 Объявляет — FTransform CameraTransform = FTransform::Identity;
527 Если (FootageComponent && bInIsAnyFootageComponentVisible)
529   Объявляет — const FVector2D WidgetSize = GetTrackerImageViewer()->GetCachedGeometry().GetLocalSize();
532   Вызывает FootageComponent->GetFootageScreenRect(WidgetSize, ViewFOV, FootageScreenRect, CameraTransform)
542 Если (bInIsAnyFootageComponentVisible || (GetSetViewpoint() && bInSetViewpoint))
545   Вызывает SetViewRotation(CameraTransform.GetRotation().Rotator())
546   Вызывает SetViewLocation(CameraTransform.GetLocation())
547   Вызывает StoreCameraStateInViewportSettings()
551 Если (bInIsAnyFootageComponentVisible)
554   Вызывает ABImage->SetNavigationMode(EABImageNavigationMode::TwoD)
557   Если (FootageScreenRect.GetSize().X > 0 && ABImage->GetViewMode() == EABImageViewMode::ABSide)
559     Вызывает ABImage->AdjustZoomForFootageInDualView(FootageScreenRect.GetSize().Y / FootageScreenRect.GetSize().X)
563   Если (FootageComponent)
565     Вызывает GetTrackerImageViewer()->ResetTrackerImageScreenRect(FootageScreenRect)
568 Иначе
571   Вызывает GetTrackerImageViewer()->ResetTrackerImageScreenRect()
574   Если (OnShouldUnlockNavigationDelegate.IsBound())
576     Если (OnShouldUnlockNavigationDelegate.Execute())
578       Вызывает ABImage->SetNavigationMode(EABImageNavigationMode::ThreeD)
581   Иначе
584     Вызывает ABImage->SetNavigationMode(EABImageNavigationMode::ThreeD)
```

<a id="sym-483715"></a>

## FMetaHumanEditorViewportClient::UpdateSceneCaptureComponents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 589 · function

```
void FMetaHumanEditorViewportClient::UpdateSceneCaptureComponents(bool bInClearHiddenComponents)
```

AST · строки 589–610

```
591 Если (!EditorViewportWidget.IsValid())
593   Завершает вызов без значения
596 Объявляет — const bool bIsTextureView = GetTrackerImageViewer()->IsTextureView();
598 Перебор — for (const TPair<EABImageViewMode, TObjectPtr<UMetaHumanSceneCaptureComponent2D>>& ViewStatePair : ABSceneCaptureComponents)
600   Объявляет — UMetaHumanSceneCaptureComponent2D* SceneCaptureComponent = ViewStatePair.Value;
601   Записывает в SceneCaptureComponent->bCaptureEveryFrame значение bIsTextureView
602   Записывает в SceneCaptureComponent->bCaptureOnMovement значение bIsTextureView
603   Вызывает SceneCaptureComponent->InvalidateCache()
605   Если (bInClearHiddenComponents)
607     Вызывает SceneCaptureComponent->ClearHiddenComponents()
```

<a id="sym-483716"></a>

## FMetaHumanEditorViewportClient::SetEditorViewportWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 612 · function

```
void FMetaHumanEditorViewportClient::SetEditorViewportWidget(TSharedRef<SMetaHumanEditorViewport> InEditorViewportWidget)
```

AST · строки 612–642

```
614 Записывает в EditorViewportWidget значение InEditorViewportWidget
617 Перебор — for (TPair<EABImageViewMode, TObjectPtr<UMetaHumanSceneCaptureComponent2D>>& ViewStatePair : ABSceneCaptureComponents)
619   Объявляет — const EABImageViewMode ViewMode = ViewStatePair.Key;
620   Объявляет — TObjectPtr<UMetaHumanSceneCaptureComponent2D>& SceneCaptureComponent = ViewStatePair.Value;
622   Объявляет — const FString ViewModeName = StaticEnum<EABImageViewMode>()->GetNameStringByValue(static_cast<int64>(ViewMode));
624   Записывает в SceneCaptureComponent значение NewObject<UMetaHumanSceneCaptureComponent2D>(GetTransientPackage(), NAME_None, RF_Transient)
625   Вызывает SceneCaptureComponent->SetViewportClient(SharedThis(this))
626   Записывает в SceneCaptureComponent->TextureTarget значение GetTrackerImageViewer()->GetRenderTarget(ViewMode)
627   Записывает в SceneCaptureComponent->CaptureSource значение ESceneCaptureSource::SCS_FinalToneCurveHDR
628   Записывает в SceneCaptureComponent->bCaptureEveryFrame значение false
629   Записывает в SceneCaptureComponent->bAlwaysPersistRenderingState значение true
630   Записывает в SceneCaptureComponent->PostProcessSettings значение GetDefaultPostProcessSettings()
633   Вызывает GetPreviewScene()->AddComponent(SceneCaptureComponent, FTransform::Identity)
636 Вызывает ViewportSettings->OnSettingsChangedDelegate.AddSP(this, &FMetaHumanEditorViewportClient::UpdateABVisibility, false)
639 Вызывает GetTrackerImageViewer()->SetViewMode(ViewportSettings->CurrentViewMode)
641 Вызывает UpdateABVisibility()
```

<a id="sym-483717"></a>

## FMetaHumanEditorViewportClient::IsViewModeIndexEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 644 · function

```
bool FMetaHumanEditorViewportClient::IsViewModeIndexEnabled(EABImageViewMode InViewMode,EViewModeIndex InViewModeIndex,bool) const
```

AST · строки 644–647

```
646 Возвращает ViewportSettings->GetViewModeIndex(InViewMode) == InViewModeIndex
```

<a id="sym-483718"></a>

## FMetaHumanEditorViewportClient::SetViewModeIndex

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 649 · function

```
void FMetaHumanEditorViewportClient::SetViewModeIndex(EABImageViewMode InViewMode,EViewModeIndex InViewModeIndex,bool bInNotify)
```

Передаёт управление ViewportSettings->SetViewModeIndex с аргументами InViewMode, InViewModeIndex, bInNotify. Сам вызов записан как отдельная инструкция.

AST · строки 649–652

```
651 Вызывает ViewportSettings->SetViewModeIndex(InViewMode, InViewModeIndex, bInNotify)
```

<a id="sym-483719"></a>

## FMetaHumanEditorViewportClient::GetEV100

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 654 · function

```
float FMetaHumanEditorViewportClient::GetEV100(EABImageViewMode InViewMode) const
```

Возвращает результат ViewportSettings->GetEV100 с аргументами InViewMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–657

```
656 Возвращает ViewportSettings->GetEV100(InViewMode)
```

<a id="sym-483720"></a>

## FMetaHumanEditorViewportClient::SetEV100

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 659 · function

```
void FMetaHumanEditorViewportClient::SetEV100(float InValue,EABImageViewMode InViewMode,bool bInNotify)
```

Передаёт управление ViewportSettings->SetEV100 с аргументами InViewMode, InValue, bInNotify. Сам вызов записан как отдельная инструкция.

AST · строки 659–662

```
661 Вызывает ViewportSettings->SetEV100(InViewMode, InValue, bInNotify)
```

<a id="sym-483721"></a>

## FMetaHumanEditorViewportClient::GetDefaultPostProcessSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 664 · function

```
FPostProcessSettings FMetaHumanEditorViewportClient::GetDefaultPostProcessSettings()
```

AST · строки 664–682

```
666 Объявляет — FPostProcessSettings PostProcessSettings;
668 Объявляет — const float DefaultBrightness = UMetaHumanViewportSettings::GetDefaultViewportBrightness();
670 Записывает в PostProcessSettings.bOverride_AutoExposureBias значение 1
671 Записывает в PostProcessSettings.AutoExposureBias значение 0
672 Записывает в PostProcessSettings.bOverride_AutoExposureMinBrightness значение 1
673 Записывает в PostProcessSettings.AutoExposureMinBrightness значение DefaultBrightness
674 Записывает в PostProcessSettings.bOverride_AutoExposureMaxBrightness значение 1
675 Записывает в PostProcessSettings.AutoExposureMaxBrightness значение DefaultBrightness
676 Записывает в PostProcessSettings.bOverride_ToneCurveAmount значение 1
677 Записывает в PostProcessSettings.ToneCurveAmount значение 0
678 Записывает в PostProcessSettings.bOverride_DynamicGlobalIlluminationMethod значение 1
679 Записывает в PostProcessSettings.DynamicGlobalIlluminationMethod значение EDynamicGlobalIlluminationMethod::None
681 Возвращает PostProcessSettings
```

<a id="sym-483722"></a>

## FMetaHumanEditorViewportClient::GetPostProcessSettingsForCurrentView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 684 · function

```
const FPostProcessSettings & FMetaHumanEditorViewportClient::GetPostProcessSettingsForCurrentView() const
```

Границы Ctags · строки 684–688

```
686 Объявляет — const EABImageViewMode ABViewMode = IsShowingSingleView() ? GetABViewMode() : EABImageViewMode::A;
687 Возвращает ABSceneCaptureComponents[ABViewMode]->PostProcessSettings
```

<a id="sym-483723"></a>

## FMetaHumanEditorViewportClient::SetDepthMeshComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 690 · function

```
void FMetaHumanEditorViewportClient::SetDepthMeshComponent(UMetaHumanDepthMeshComponent * InDepthMeshComponent)
```

AST · строки 690–695

```
692 Записывает в DepthMeshComponent значение InDepthMeshComponent
694 Вызывает SetFootageDepthData(DepthDataFootage)
```

<a id="sym-483724"></a>

## FMetaHumanEditorViewportClient::SetFootageDepthData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 697 · function

```
void FMetaHumanEditorViewportClient::SetFootageDepthData(const FMetaHumanViewportClientDepthData & InDepthData)
```

AST · строки 697–711

```
699 Записывает в DepthDataFootage значение InDepthData
701 Записывает в ViewportSettings->DepthNear значение DepthDataFootage.GetNear()
702 Записывает в ViewportSettings->DepthFar значение DepthDataFootage.GetFar()
705 Если (DepthMeshComponent.IsValid())
707   Вызывает DepthMeshComponent->SetDepthRange(DepthDataFootage.GetNear(), DepthDataFootage.GetFar())
710 Вызывает OnUpdateFootageDepthDataDelegate.ExecuteIfBound(DepthDataFootage.GetNear(), DepthDataFootage.GetFar())
```

<a id="sym-483725"></a>

## FMetaHumanEditorViewportClient::GetFootageDepthData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 713 · function

```
FMetaHumanViewportClientDepthData FMetaHumanEditorViewportClient::GetFootageDepthData() const
```

AST · строки 713–716

```
715 Возвращает DepthDataFootage
```

<a id="sym-483726"></a>

## FMetaHumanEditorViewportClient::SetMeshDepthData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 718 · function

```
void FMetaHumanEditorViewportClient::SetMeshDepthData(const FMetaHumanViewportClientDepthData & InDepthData)
```

AST · строки 718–728

```
720 Записывает в DepthDataMesh значение InDepthData
722 Если (DepthMeshComponent.IsValid())
724   Вызывает DepthMeshComponent->SetDepthRange(DepthDataFootage.GetNear(), DepthDataFootage.GetFar())
727 Вызывает OnUpdateMeshDepthDataDelegate.ExecuteIfBound(DepthDataMesh.GetNear(), DepthDataMesh.GetFar())
```

<a id="sym-483727"></a>

## FMetaHumanEditorViewportClient::GetMeshDepthData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 730 · function

```
FMetaHumanViewportClientDepthData FMetaHumanEditorViewportClient::GetMeshDepthData() const
```

AST · строки 730–733

```
732 Возвращает DepthDataMesh
```

<a id="sym-483728"></a>

## FMetaHumanEditorViewportClient::GetViewModeIndexForABViewMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 735 · function

```
EViewModeIndex FMetaHumanEditorViewportClient::GetViewModeIndexForABViewMode(EABImageViewMode InViewMode) const
```

Возвращает результат ViewportSettings->GetViewModeIndex с аргументами InViewMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 735–738

```
737 Возвращает ViewportSettings->GetViewModeIndex(InViewMode)
```

<a id="sym-483729"></a>

## FMetaHumanEditorViewportClient::GetABViewMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 740 · function

```
EABImageViewMode FMetaHumanEditorViewportClient::GetABViewMode() const
```

AST · строки 740–743

```
742 Возвращает GetTrackerImageViewer()->GetViewMode()
```

<a id="sym-483730"></a>

## FMetaHumanEditorViewportClient::SetNavigationLocked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 745 · function

```
void FMetaHumanEditorViewportClient::SetNavigationLocked(bool bIsLocked)
```

AST · строки 745–751

```
747 Вызывает GetTrackerImageViewer()->SetNavigationMode(bIsLocked ? EABImageNavigationMode::TwoD : EABImageNavigationMode::ThreeD)
749 Вызывает RefreshTrackerImageViewer()
750 Вызывает UpdateABVisibility()
```

<a id="sym-483731"></a>

## FMetaHumanEditorViewportClient::IsNavigationLocked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 753 · function

```
bool FMetaHumanEditorViewportClient::IsNavigationLocked() const
```

AST · строки 753–756

```
755 Возвращает GetTrackerImageViewer()->GetNavigationMode() == EABImageNavigationMode::TwoD
```

<a id="sym-483732"></a>

## FMetaHumanEditorViewportClient::IsCameraMoving

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 758 · function

```
bool FMetaHumanEditorViewportClient::IsCameraMoving() const
```

AST · строки 758–761

```
760 Возвращает bIsCameraMoving
```

<a id="sym-483733"></a>

## FMetaHumanEditorViewportClient::SetCurveDataController

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 763 · function

```
void FMetaHumanEditorViewportClient::SetCurveDataController(const TSharedPtr<FMetaHumanCurveDataController> InCurveDataController)
```

AST · строки 763–766

```
765 Вызывает GetTrackerImageViewer()->SetDataControllerForCurrentFrame(InCurveDataController)
```

<a id="sym-483734"></a>

## FMetaHumanEditorViewportClient::SetTrackerImageSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 768 · function

```
void FMetaHumanEditorViewportClient::SetTrackerImageSize(const FIntPoint & InTrackerImageSize)
```

AST · строки 768–771

```
770 Вызывает GetTrackerImageViewer()->SetTrackerImageSize(InTrackerImageSize)
```

<a id="sym-483735"></a>

## FMetaHumanEditorViewportClient::SetEditCurvesAndPointsEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 773 · function

```
void FMetaHumanEditorViewportClient::SetEditCurvesAndPointsEnabled(bool bInCanEdit)
```

AST · строки 773–776

```
775 Вызывает GetTrackerImageViewer()->SetEditCurvesAndPointsEnabled(bInCanEdit)
```

<a id="sym-483736"></a>

## FMetaHumanEditorViewportClient::RefreshTrackerImageViewer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 778 · function

```
void FMetaHumanEditorViewportClient::RefreshTrackerImageViewer()
```

AST · строки 778–784

```
780 Если (EditorViewportWidget.IsValid())
782   Вызывает GetTrackerImageViewer()->ResetView()
```

<a id="sym-483737"></a>

## FMetaHumanEditorViewportClient::ResetABWipePostion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 786 · function

```
void FMetaHumanEditorViewportClient::ResetABWipePostion()
```

AST · строки 786–792

```
788 Если (EditorViewportWidget.IsValid())
790   Вызывает GetTrackerImageViewer()->ResetABWipePostion()
```

<a id="sym-483738"></a>

## FMetaHumanEditorViewportClient::StoreCameraStateInViewportSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 794 · function

```
void FMetaHumanEditorViewportClient::StoreCameraStateInViewportSettings()
```

AST · строки 794–804

```
796 Вызывает ToggleOrbitCamera(false)
797 Записывает в ViewportSettings->CameraState.Location значение GetViewLocation()
798 Записывает в ViewportSettings->CameraState.Rotation значение GetViewRotation()
799 Записывает в ViewportSettings->CameraState.LookAt значение GetLookAtLocation()
800 Записывает в ViewportSettings->CameraState.ViewFOV значение ViewFOV
801 Записывает в ViewportSettings->CameraState.CameraSpeed значение GetCameraSpeedSettings().GetCurrentSpeed()
802 Записывает в ViewportSettings->CameraState.MinCameraSpeed значение GetCameraSpeedSettings().GetAbsoluteMinSpeed()
803 Записывает в ViewportSettings->CameraState.MaxCameraSpeed значение GetCameraSpeedSettings().GetAbsoluteMaxSpeed()
```

<a id="sym-483739"></a>

## FMetaHumanEditorViewportClient::SetABViewMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 806 · function

```
void FMetaHumanEditorViewportClient::SetABViewMode(EABImageViewMode InViewMode)
```

AST · строки 806–826

```
808 Если (GetABViewMode() != InViewMode)
810   Объявляет — const bool bWasDualView = IsShowingDualView();
812   Вызывает GetTrackerImageViewer()->SetViewMode(InViewMode)
814   Вызывает ViewportSettings->PreEditChange(nullptr)
815   Записывает в ViewportSettings->CurrentViewMode значение InViewMode
816   Вызывает ViewportSettings->PostEditChange()
818   Если (bWasDualView)
823     Вызывает RefreshTrackerImageViewer()
```

<a id="sym-483740"></a>

## FMetaHumanEditorViewportClient::NotifyViewportSettingsChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 828 · function

```
void FMetaHumanEditorViewportClient::NotifyViewportSettingsChanged() const
```

Передаёт управление ViewportSettings->NotifySettingsChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 828–831

```
830 Вызывает ViewportSettings->NotifySettingsChanged()
```

<a id="sym-483741"></a>

## FMetaHumanEditorViewportClient::IsShowingSingleView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 833 · function

```
bool FMetaHumanEditorViewportClient::IsShowingSingleView() const
```

AST · строки 833–836

```
835 Возвращает GetTrackerImageViewer()->IsSingleView()
```

<a id="sym-483742"></a>

## FMetaHumanEditorViewportClient::IsShowingDualView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 838 · function

```
bool FMetaHumanEditorViewportClient::IsShowingDualView() const
```

AST · строки 838–841

```
840 Возвращает GetTrackerImageViewer()->GetViewMode() == EABImageViewMode::ABSide
```

<a id="sym-483743"></a>

## FMetaHumanEditorViewportClient::IsShowingWipeView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 843 · function

```
bool FMetaHumanEditorViewportClient::IsShowingWipeView() const
```

AST · строки 843–846

```
845 Возвращает GetTrackerImageViewer()->GetViewMode() == EABImageViewMode::ABSplit
```

<a id="sym-483744"></a>

## FMetaHumanEditorViewportClient::IsShowingViewA

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 848 · function

```
bool FMetaHumanEditorViewportClient::IsShowingViewA() const
```

AST · строки 848–851

```
850 Возвращает GetABViewMode() == EABImageViewMode::A
```

<a id="sym-483745"></a>

## FMetaHumanEditorViewportClient::IsShowingViewB

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 853 · function

```
bool FMetaHumanEditorViewportClient::IsShowingViewB() const
```

AST · строки 853–856

```
855 Возвращает GetABViewMode() == EABImageViewMode::B
```

<a id="sym-483746"></a>

## FMetaHumanEditorViewportClient::ToggleABViews

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 858 · function

```
void FMetaHumanEditorViewportClient::ToggleABViews()
```

AST · строки 858–881

```
860 Объявляет — TSharedRef<SABImage> ABImageWidget = GetTrackerImageViewer();
862 Если (IsShowingSingleView())
864   Вызывает ViewportSettings->PreEditChange(nullptr)
866   Если (IsShowingViewA())
868     Вызывает ABImageWidget->SetViewMode(EABImageViewMode::B)
869     Записывает в ViewportSettings->CurrentViewMode значение EABImageViewMode::B
871   Иначе
871     Если (IsShowingViewB())
873       Вызывает ABImageWidget->SetViewMode(EABImageViewMode::A)
874       Записывает в ViewportSettings->CurrentViewMode значение EABImageViewMode::A
877   Вызывает ViewportSettings->PostEditChange()
880 Вызывает CameraController->ResetVelocity()
```

<a id="sym-483747"></a>

## FMetaHumanEditorViewportClient::ToggleShowCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 883 · function

```
void FMetaHumanEditorViewportClient::ToggleShowCurves(EABImageViewMode InViewMode)
```

Передаёт управление ViewportSettings->ToggleShowCurves с аргументами InViewMode. Сам вызов записан как отдельная инструкция.

AST · строки 883–886

```
885 Вызывает ViewportSettings->ToggleShowCurves(InViewMode)
```

<a id="sym-483748"></a>

## FMetaHumanEditorViewportClient::ToggleShowControlVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 888 · function

```
void FMetaHumanEditorViewportClient::ToggleShowControlVertices(EABImageViewMode InViewMode)
```

Передаёт управление ViewportSettings->ToggleShowControlVertices с аргументами InViewMode. Сам вызов записан как отдельная инструкция.

AST · строки 888–891

```
890 Вызывает ViewportSettings->ToggleShowControlVertices(InViewMode)
```

<a id="sym-483749"></a>

## FMetaHumanEditorViewportClient::CanToggleShowCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 893 · function

```
bool FMetaHumanEditorViewportClient::CanToggleShowCurves(EABImageViewMode InViewMode) const
```

AST · строки 893–897

```
896 Возвращает IsShowingSingleView() && !IsShowingUndistorted(InViewMode)
```

<a id="sym-483750"></a>

## FMetaHumanEditorViewportClient::CanToggleShowControlVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 899 · function

```
bool FMetaHumanEditorViewportClient::CanToggleShowControlVertices(EABImageViewMode InViewMode) const
```

AST · строки 899–903

```
902 Возвращает IsShowingSingleView() && !IsShowingUndistorted(InViewMode)
```

<a id="sym-483751"></a>

## FMetaHumanEditorViewportClient::IsShowingCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 905 · function

```
bool FMetaHumanEditorViewportClient::IsShowingCurves(EABImageViewMode InViewMode) const
```

Возвращает результат ViewportSettings->IsShowingCurves с аргументами InViewMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 905–908

```
907 Возвращает ViewportSettings->IsShowingCurves(InViewMode)
```

<a id="sym-483752"></a>

## FMetaHumanEditorViewportClient::IsShowingControlVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 910 · function

```
bool FMetaHumanEditorViewportClient::IsShowingControlVertices(EABImageViewMode InViewMode) const
```

Возвращает результат ViewportSettings->IsShowingControlVertices с аргументами InViewMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 910–913

```
912 Возвращает ViewportSettings->IsShowingControlVertices(InViewMode)
```

<a id="sym-483753"></a>

## FMetaHumanEditorViewportClient::ShouldShowCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 915 · function

```
bool FMetaHumanEditorViewportClient::ShouldShowCurves(EABImageViewMode InViewMode) const
```

Возвращает результат IsShowingCurves с аргументами InViewMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 915–918

```
917 Возвращает IsShowingCurves(InViewMode)
```

<a id="sym-483754"></a>

## FMetaHumanEditorViewportClient::ShouldShowControlVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 920 · function

```
bool FMetaHumanEditorViewportClient::ShouldShowControlVertices(EABImageViewMode InViewMode) const
```

Возвращает результат IsShowingControlVertices с аргументами InViewMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 920–923

```
922 Возвращает IsShowingControlVertices(InViewMode)
```

<a id="sym-483755"></a>

## FMetaHumanEditorViewportClient::IsRigVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 925 · function

```
bool FMetaHumanEditorViewportClient::IsRigVisible(EABImageViewMode InViewMode) const
```

Возвращает результат ViewportSettings->IsSkeletalMeshVisible с аргументами InViewMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 925–928

```
927 Возвращает ViewportSettings->IsSkeletalMeshVisible(InViewMode)
```

<a id="sym-483756"></a>

## FMetaHumanEditorViewportClient::IsFootageVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 930 · function

```
bool FMetaHumanEditorViewportClient::IsFootageVisible(EABImageViewMode InViewMode) const
```

Возвращает результат ViewportSettings->IsFootageVisible с аргументами InViewMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 930–933

```
932 Возвращает ViewportSettings->IsFootageVisible(InViewMode)
```

<a id="sym-483757"></a>

## FMetaHumanEditorViewportClient::IsDepthMeshVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 935 · function

```
bool FMetaHumanEditorViewportClient::IsDepthMeshVisible(EABImageViewMode InViewMode) const
```

Возвращает результат ViewportSettings->IsDepthMeshVisible с аргументами InViewMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 935–938

```
937 Возвращает ViewportSettings->IsDepthMeshVisible(InViewMode)
```

<a id="sym-483758"></a>

## FMetaHumanEditorViewportClient::IsShowingUndistorted

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 940 · function

```
bool FMetaHumanEditorViewportClient::IsShowingUndistorted(EABImageViewMode InViewMode) const
```

Возвращает результат ViewportSettings->IsShowingUndistorted с аргументами InViewMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 940–943

```
942 Возвращает ViewportSettings->IsShowingUndistorted(InViewMode)
```

<a id="sym-483759"></a>

## FMetaHumanEditorViewportClient::ToggleRigVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 945 · function

```
void FMetaHumanEditorViewportClient::ToggleRigVisibility(EABImageViewMode InViewMode)
```

Передаёт управление ViewportSettings->ToggleSkeletalMeshVisibility с аргументами InViewMode. Сам вызов записан как отдельная инструкция.

AST · строки 945–948

```
947 Вызывает ViewportSettings->ToggleSkeletalMeshVisibility(InViewMode)
```

<a id="sym-483760"></a>

## FMetaHumanEditorViewportClient::ToggleFootageVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 950 · function

```
void FMetaHumanEditorViewportClient::ToggleFootageVisibility(EABImageViewMode InViewMode)
```

Передаёт управление ViewportSettings->ToggleFootageVisibility с аргументами InViewMode. Сам вызов записан как отдельная инструкция.

AST · строки 950–953

```
952 Вызывает ViewportSettings->ToggleFootageVisibility(InViewMode)
```

<a id="sym-483761"></a>

## FMetaHumanEditorViewportClient::ToggleDepthMeshVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 955 · function

```
void FMetaHumanEditorViewportClient::ToggleDepthMeshVisible(EABImageViewMode InViewMode)
```

Передаёт управление ViewportSettings->ToggleDepthMeshVisibility с аргументами InViewMode. Сам вызов записан как отдельная инструкция.

AST · строки 955–958

```
957 Вызывает ViewportSettings->ToggleDepthMeshVisibility(InViewMode)
```

<a id="sym-483762"></a>

## FMetaHumanEditorViewportClient::ToggleDistortion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 960 · function

```
void FMetaHumanEditorViewportClient::ToggleDistortion(EABImageViewMode InViewMode)
```

Передаёт управление ViewportSettings->ToggleDistortion с аргументами InViewMode. Сам вызов записан как отдельная инструкция.

AST · строки 960–963

```
962 Вызывает ViewportSettings->ToggleDistortion(InViewMode)
```

<a id="sym-483763"></a>

## FMetaHumanEditorViewportClient::GetWidgetSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 965 · function

```
FVector2D FMetaHumanEditorViewportClient::GetWidgetSize() const
```

AST · строки 965–968

```
967 Возвращает GetTrackerImageViewer()->GetCachedGeometry().GetLocalSize()
```

<a id="sym-483764"></a>

## FMetaHumanEditorViewportClient::GetPointPositionOnImage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 970 · function

```
FVector2D FMetaHumanEditorViewportClient::GetPointPositionOnImage(const FVector2D & InScreenPosition) const
```

AST · строки 970–974

```
972 Объявляет — const bool bUseImageUV = false;
973 Возвращает GetTrackerImageViewer()->GetPointPositionOnImage(InScreenPosition, bUseImageUV)
```

<a id="sym-483765"></a>

## FMetaHumanEditorViewportClient::SetOverlay

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 976 · function

```
void FMetaHumanEditorViewportClient::SetOverlay(const FText & InOverlay) const
```

AST · строки 976–979

```
978 Вызывает GetTrackerImageViewer()->SetOverlay(InOverlay)
```

<a id="sym-483766"></a>

## FMetaHumanEditorViewportClient::GetMetaHumanEditorViewport

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 981 · function

```
TSharedRef<SMetaHumanEditorViewport> FMetaHumanEditorViewportClient::GetMetaHumanEditorViewport() const
```

AST · строки 981–985

```
983 Вызывает check(EditorViewportWidget.IsValid())
984 Возвращает StaticCastSharedPtr<SMetaHumanEditorViewport>(GetEditorViewportWidget()).ToSharedRef()
```

<a id="sym-483767"></a>

## FMetaHumanEditorViewportClient::GetTrackerImageViewer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 987 · function

```
TSharedRef<SMetaHumanOverlayWidget<STrackerImageViewer>> FMetaHumanEditorViewportClient::GetTrackerImageViewer() const
```

AST · строки 987–990

```
989 Возвращает GetMetaHumanEditorViewport()->GetTrackerImageViewer()
```

<a id="sym-483768"></a>

## FMetaHumanEditorViewportClient::GetSelectedPrimitiveComponents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 992 · function

```
TArray<UPrimitiveComponent * > FMetaHumanEditorViewportClient::GetSelectedPrimitiveComponents() const
```

AST · строки 992–1002

```
994 Объявляет — TArray<UPrimitiveComponent*> Components;
996 Если (OnGetSelectedPrimitivesComponentsDelegate.IsBound())
998   Записывает в Components значение OnGetSelectedPrimitivesComponentsDelegate.Execute()
1001 Возвращает Components
```

<a id="sym-483769"></a>

## FMetaHumanEditorViewportClient::GetComponentsBoundingBox

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 1004 · function

```
FBox FMetaHumanEditorViewportClient::GetComponentsBoundingBox(const TArray<UPrimitiveComponent * > & InComponents) const
```

AST · строки 1004–1023

```
1006 Объявляет — FBoxSphereBounds ComponentBounds = {};
1008 Если (!InComponents.IsEmpty())
1010   Вызывает InComponents[0]->UpdateBounds()
1012   Записывает в ComponentBounds значение InComponents[0]->Bounds
1014   Цикл — for (int32 CompIndex = 1; CompIndex < InComponents.Num(); ++CompIndex)
1016     Объявляет — UPrimitiveComponent* Component = InComponents[CompIndex];
1017     Вызывает Component->UpdateBounds()
1018     Записывает в ComponentBounds значение ComponentBounds + Component->Bounds
1022 Возвращает ComponentBounds.GetBox()
```

<a id="sym-483770"></a>

## FMetaHumanEditorViewportClient::GetAllComponentsAndComponentsHiddenForView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 1025 · function

```
void FMetaHumanEditorViewportClient::GetAllComponentsAndComponentsHiddenForView(TArray<class UPrimitiveComponent * > & OutAllComponents,TMap<EABImageViewMode,TArray<class UPrimitiveComponent * >> & OutHiddenComponentsForView) const
```

AST · строки 1025–1052

```
1027 Если (OnGetAllPrimitiveComponentsDelegate.IsBound())
1029   Записывает в OutAllComponents значение OnGetAllPrimitiveComponentsDelegate.Execute()
1032 Записывает в OutHiddenComponentsForView значение { { EABImageViewMode::A, GetHiddenComponentsForView(EABImageViewMode::A) }, { EABImageViewMode::B, GetHiddenComponentsForView(EABImageViewMode::B) }, }
1038 Если (DepthMeshComponent.IsValid())
1040   Вызывает OutAllComponents.Add(DepthMeshComponent.Get())
1042   Если (!IsDepthMeshVisible(EABImageViewMode::A))
1044     Вызывает OutHiddenComponentsForView[EABImageViewMode::A].Add(DepthMeshComponent.Get())
1047   Если (!IsDepthMeshVisible(EABImageViewMode::B))
1049     Вызывает OutHiddenComponentsForView[EABImageViewMode::B].Add(DepthMeshComponent.Get())
```

<a id="sym-483771"></a>

## FMetaHumanEditorViewportClient::IsAnyFootageComponentVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 1054 · function

```
bool FMetaHumanEditorViewportClient::IsAnyFootageComponentVisible(const TArray<UPrimitiveComponent * > & InAllComponents,const TMap<EABImageViewMode,TArray<UPrimitiveComponent * >> & InHiddenComponentsForView) const
```

AST · строки 1054–1078

```
1056 Объявляет — bool bIsAnyFootageComponentVisible = false;
1057 Если (IsShowingSingleView())
1060   Записывает в bIsAnyFootageComponentVisible значение Algo::AnyOf(InAllComponents, [CurrentABViewMode = GetABViewMode(), &InHiddenComponentsForView](const UPrimitiveComponent* InComponent) { return InComponent->IsA<UMetaHumanFootageComponent>() && !InHiddenComponentsForView[CurrentABViewMode].Contains(InComponent); })
1066 Иначе
1069   Записывает в bIsAnyFootageComponentVisible значение Algo::AnyOf(InAllComponents, [&InHiddenComponentsForView](const UPrimitiveComponent* InComponent) { const bool bIsVisibleViewA = !InHiddenComponentsForView[EABImageViewMode::A].Contains(InComponent); const bool bIsVisibleViewB = !InHiddenComponentsForView[EABImageViewMode::B].Contains(InComponent); return InComponent->IsA<UMetaHumanFootageComponent>() && (bIsVisibleViewA || bIsVisibleViewB); })
1077 Возвращает bIsAnyFootageComponentVisible
```

<a id="sym-483772"></a>

## FMetaHumanEditorViewportClient::IsAnyFootageComponentVisible::__anon88d27d650402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 1061 · function

```
FMetaHumanEditorViewportClient::IsAnyFootageComponentVisible::__anon88d27d650402(const UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 1061–1064

```
1060 Захват лямбды — [CurrentABViewMode = GetABViewMode(), &InHiddenComponentsForView]
1062 Возвращает InComponent->IsA<UMetaHumanFootageComponent>() && !InHiddenComponentsForView[CurrentABViewMode].Contains(InComponent)
```

<a id="sym-483773"></a>

## FMetaHumanEditorViewportClient::IsAnyFootageComponentVisible::__anon88d27d650502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanEditorViewportClient.cpp, строка 1070 · function

```
FMetaHumanEditorViewportClient::IsAnyFootageComponentVisible::__anon88d27d650502(const UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 1070–1074

```
1069 Захват лямбды — [&InHiddenComponentsForView]
1071 Объявляет — const bool bIsVisibleViewA = !InHiddenComponentsForView[EABImageViewMode::A].Contains(InComponent);
1072 Объявляет — const bool bIsVisibleViewB = !InHiddenComponentsForView[EABImageViewMode::B].Contains(InComponent);
1073 Возвращает InComponent->IsA<UMetaHumanFootageComponent>() && (bIsVisibleViewA || bIsVisibleViewB)
```

<a id="sym-483774"></a>

## STimeDisplayCombo::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 56 · function

```
STimeDisplayCombo::SLATE_BEGIN_ARGS(STimeDisplayCombo)
```

AST · строки 56–59

```
56 Инициализирует — : _TimelineSequencer()
58 Пустое тело функции.
```

<a id="sym-483775"></a>

## STimeDisplayCombo::SLATE_ATTRIBUTE

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 60 · function

```
STimeDisplayCombo::SLATE_ATTRIBUTE(TWeakPtr<ISequencer>,TimelineSequencer)
```

Границы Ctags · строки 60–102

```
65 Если (InArgs._TimelineSequencer.IsSet())
67   Записывает в TimelineSequencer значение InArgs._TimelineSequencer.Get()
70 Вызывает Options.Reserve(UE_ARRAY_COUNT(DisplayFormatLocTextMap))
71 Перебор — for (const TPair<FComboItemType, FText>& SequencerDisplayOption : DisplayFormatLocTextMap)
73   Вызывает Options.Add(SequencerDisplayOption.Key)
76 Объявляет — const FSlateFontInfo Font(FCoreStyle::GetDefaultFont(), 10, "Regular");
78 Перебор — for (const FComboItemType& Option : Options)
80   Объявляет — const float Width = FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->Measure(*Option, Font, 1.0).X + 10;
81   Если (Width > MinWidth)
83     Записывает в MinWidth значение Width
87 Записывает в CurrentItem значение Options[0]
89 Операция — ChildSlot [ SNew(SComboBox<FComboItemType>) .OptionsSource(&Options) .OnSelectionChanged(this, &STimeDisplayCombo::OnSelectionChanged) .OnGenerateWidget(this, &STimeDisplayCombo::MakeWidgetForOption) .InitiallySelectedItem(CurrentItem) [ SNew(STextBlock) .Text(this, &STimeDisplayCombo::GetCurrentItemLabel) .MinDesiredWidth(MinWidth) ] ]
```

<a id="sym-483776"></a>

## STimeDisplayCombo::MakeWidgetForOption

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 104 · function

```
TSharedRef<SWidget> STimeDisplayCombo::MakeWidgetForOption(FComboItemType InOption)
```

AST · строки 104–108

```
106 Объявляет — const TPair<FComboItemType, FText>* OptionLocTextMapping = Algo::FindBy(DisplayFormatLocTextMap, InOption, [](const auto& Item) -> const FComboItemType& { return Item.Key; });
107 Возвращает SNew(STextBlock).Text(OptionLocTextMapping ? OptionLocTextMapping->Value : FText::FromString(*InOption))
```

<a id="sym-483777"></a>

## STimeDisplayCombo::MakeWidgetForOption::__anon40cf13800102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 106 · function

```
const FComboItemType & STimeDisplayCombo::MakeWidgetForOption::__anon40cf13800102(const auto& Item)
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — []
106 Возвращает Item.Key
```

<a id="sym-483778"></a>

## STimeDisplayCombo::OnSelectionChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 110 · function

```
void STimeDisplayCombo::OnSelectionChanged(FComboItemType InNewValue,ESelectInfo::Type)
```

AST · строки 110–135

```
112 Записывает в CurrentItem значение InNewValue
114 Если (TimelineSequencer.IsValid() && CurrentItem.IsValid())
116   Объявляет — int32 Index = Options.Find(CurrentItem);
118   Если (Index == 0)
120     Вызывает TimelineSequencer.Pin()->GetSequencerSettings()->SetTimeDisplayFormat(EFrameNumberDisplayFormats::Frames)
122   Иначе
122     Если (Index == 1)
124       Вызывает TimelineSequencer.Pin()->GetSequencerSettings()->SetTimeDisplayFormat(EFrameNumberDisplayFormats::Seconds)
126     Иначе
126       Если (Index == 2)
128         Вызывает TimelineSequencer.Pin()->GetSequencerSettings()->SetTimeDisplayFormat(EFrameNumberDisplayFormats::NonDropFrameTimecode)
130       Иначе
130         Если (Index == 3)
132           Вызывает TimelineSequencer.Pin()->GetSequencerSettings()->SetTimeDisplayFormat(EFrameNumberDisplayFormats::DropFrameTimecode)
```

<a id="sym-483779"></a>

## STimeDisplayCombo::GetCurrentItemLabel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 137 · function

```
FText STimeDisplayCombo::GetCurrentItemLabel() const
```

AST · строки 137–146

```
139 Если (CurrentItem.IsValid())
141   Объявляет — const TPair<FComboItemType, FText>* CurrentItemLocTextMapping = Algo::FindBy(DisplayFormatLocTextMap, CurrentItem, [](const auto& Item) -> const FComboItemType& { return Item.Key; });
142   Возвращает CurrentItemLocTextMapping ? CurrentItemLocTextMapping->Value : FText::FromString(*CurrentItem)
145 Возвращает LOCTEXT("InvalidComboEntryText", "<<Invalid option>>")
```

<a id="sym-483780"></a>

## STimeDisplayCombo::GetCurrentItemLabel::__anon40cf13800202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 141 · function

```
const FComboItemType & STimeDisplayCombo::GetCurrentItemLabel::__anon40cf13800202(const auto& Item)
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — []
141 Возвращает Item.Key
```

<a id="sym-483781"></a>

## FMetaHumanToolkitBase::FMetaHumanToolkitBase

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 159 · function

```
FMetaHumanToolkitBase::FMetaHumanToolkitBase(UAssetEditor * InOwningAssetEditor)
```

AST · строки 159–164

```
160 Инициализирует — : FBaseAssetToolkit{ InOwningAssetEditor }
162 Вызывает CreateSequencerTimeline()
163 Вызывает CreatePreviewScene()
```

<a id="sym-483782"></a>

## FMetaHumanToolkitBase::~FMetaHumanToolkitBase

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 166 · function

```
FMetaHumanToolkitBase::~FMetaHumanToolkitBase()
```

AST · строки 166–181

```
170 Если (TimelineSequencer)
172   Вызывает TimelineSequencer->OnGlobalTimeChanged().RemoveAll(this)
173   Вызывает TimelineSequencer->OnMovieSceneDataChanged().RemoveAll(this)
177 Если (FLevelEditorModule* LevelEditor = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
179   Вызывает LevelEditor->OnMapChanged().RemoveAll(this)
```

<a id="sym-483783"></a>

## FMetaHumanToolkitBase::AddReferencedObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 183 · function

```
void FMetaHumanToolkitBase::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 183–189

```
185 Если (Sequence)
187   Вызывает InCollector.AddReferencedObject(Sequence)
```

<a id="sym-483784"></a>

## FMetaHumanToolkitBase::GetReferencerName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 191 · function

```
FString FMetaHumanToolkitBase::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMetaHumanToolkitBase". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает TEXT("FMetaHumanToolkitBase")
```

<a id="sym-483785"></a>

## FMetaHumanToolkitBase::IsPrimaryEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 196 · function

```
bool FMetaHumanToolkitBase::IsPrimaryEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 196–199

```
198 Возвращает true
```

<a id="sym-483786"></a>

## FMetaHumanToolkitBase::CreateWidgets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 201 · function

```
void FMetaHumanToolkitBase::CreateWidgets()
```

AST · строки 201–212

```
203 Вызывает FBaseAssetToolkit::CreateWidgets()
206 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
207 Объявляет — FDetailsViewArgs DetailsViewArgs;
208 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
209 Записывает в DetailsViewArgs.bHideSelectionTip значение true
210 Записывает в DetailsViewArgs.NotifyHook значение this
211 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
```

<a id="sym-483787"></a>

## FMetaHumanToolkitBase::RegisterTabSpawners

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 214 · function

```
void FMetaHumanToolkitBase::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 214–242

```
220 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
222 Вызывает InTabManager->RegisterTabSpawner(ViewportTabID, FOnSpawnTab::CreateSP(this, &FMetaHumanToolkitBase::SpawnTab_Viewport)) .SetDisplayName(LOCTEXT("ViewportTab", "A|B Viewport")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FMetaHumanToolkitStyle::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.Tabs.ABViewport")))
227 Вызывает InTabManager->RegisterTabSpawner(DetailsTabID, FOnSpawnTab::CreateSP(this, &FMetaHumanToolkitBase::SpawnTab_Details)) .SetDisplayName(LOCTEXT("Details", "Details")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("LevelEditor.Tabs.Details")))
233 Вызывает InTabManager->RegisterTabSpawner(TimelineTabId, FOnSpawnTab::CreateSP(this, &FMetaHumanToolkitBase::SpawnTab_Sequencer)) .SetDisplayName(LOCTEXT("TimelineTab", "Timeline")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FMetaHumanToolkitStyle::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.Tabs.Timeline")))
238 Вызывает InTabManager->RegisterTabSpawner(PreviewSettingsTabId, FOnSpawnTab::CreateSP(this, &FMetaHumanToolkitBase::SpawnTab_PreviewSettings)) .SetDisplayName(LOCTEXT("PreviewSettingsTab", "Preview Scene Settings")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-483788"></a>

## FMetaHumanToolkitBase::UnregisterTabSpawners

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 244 · function

```
void FMetaHumanToolkitBase::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

Передаёт управление FBaseAssetToolkit::UnregisterTabSpawners с аргументами InTabManager. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает FBaseAssetToolkit::UnregisterTabSpawners(InTabManager)
```

<a id="sym-483789"></a>

## FMetaHumanToolkitBase::PostInitAssetEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 249 · function

```
void FMetaHumanToolkitBase::PostInitAssetEditor()
```

AST · строки 249–263

```
251 Вызывает BindCommands()
254 Вызывает GetMetaHumanEditorViewportClient()->OnUpdateFootageDepthDataDelegate.BindSP(this, &FMetaHumanToolkitBase::HandleFootageDepthDataChanged)
255 Вызывает GetMetaHumanEditorViewportClient()->OnUpdateMeshDepthDataDelegate.BindSP(this, &FMetaHumanToolkitBase::HandleMeshDepthDataChanged)
256 Вызывает GetMetaHumanEditorViewportClient()->OnUpdateDepthMapVisibilityDelegate.BindSP(this, &FMetaHumanToolkitBase::HandleDepthMapVisibilityChanged)
258 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
259 Вызывает LevelEditorModule.OnMapChanged().AddSP(this, &FMetaHumanToolkitBase::HandleMapChanged)
262 Вызывает TabManager->TryInvokeTab(ViewportTabID)
```

<a id="sym-483790"></a>

## FMetaHumanToolkitBase::NotifyPostChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 265 · function

```
void FMetaHumanToolkitBase::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 265–268

```
267 Вызывает GetMetaHumanEditorViewportClient()->UpdateABVisibility()
```

<a id="sym-483791"></a>

## FMetaHumanToolkitBase::PostUndo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 270 · function

```
void FMetaHumanToolkitBase::PostUndo(bool bInSuccess)
```

AST · строки 270–277

```
272 Если (bInSuccess)
274   Объявляет — const FTransaction* Transaction = GEditor->Trans->GetTransaction(GEditor->Trans->GetQueueLength() - GEditor->Trans->GetUndoCount());
275   Вызывает HandleUndoOrRedoTransaction(Transaction)
```

<a id="sym-483792"></a>

## FMetaHumanToolkitBase::PostRedo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 279 · function

```
void FMetaHumanToolkitBase::PostRedo(bool bInSuccess)
```

AST · строки 279–286

```
281 Если (bInSuccess)
283   Объявляет — const FTransaction* Transaction = GEditor->Trans->GetTransaction(GEditor->Trans->GetQueueLength() - GEditor->Trans->GetUndoCount() - 1);
284   Вызывает HandleUndoOrRedoTransaction(Transaction)
```

<a id="sym-483793"></a>

## FMetaHumanToolkitBase::CreateEditorViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 288 · function

```
TSharedPtr<FEditorViewportClient> FMetaHumanToolkitBase::CreateEditorViewportClient() const
```

AST · строки 288–292

```
290 Вызывает check(PreviewScene.IsValid())
291 Возвращает MakeShared<FMetaHumanEditorViewportClient>(PreviewScene.Get())
```

<a id="sym-483794"></a>

## FMetaHumanToolkitBase::GetViewportDelegate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 294 · function

```
AssetEditorViewportFactoryFunction FMetaHumanToolkitBase::GetViewportDelegate()
```

AST · строки 294–308

```
296 Объявляет — AssetEditorViewportFactoryFunction TempViewportDelegate = [this](const FAssetEditorViewportConstructionArgs& InArgs) -> TSharedRef<SAssetEditorViewport> { return SNew(SMetaHumanEditorViewport, InArgs) .ViewportClient(GetMetaHumanEditorViewportClient()) .ABCommandList(ABCommandList) .OnGetABViewMenuContents(this, &FMetaHumanToolkitBase::HandleGetViewABMenuContents) [ GetViewportExtraContentWidget() ]; };
307 Возвращает TempViewportDelegate
```

<a id="sym-483795"></a>

## FMetaHumanToolkitBase::GetViewportDelegate::__anon40cf13800302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 297 · function

```
TSharedRef<SAssetEditorViewport> FMetaHumanToolkitBase::GetViewportDelegate::__anon40cf13800302(const FAssetEditorViewportConstructionArgs& InArgs)
```

Лямбда AST · строки 297–305

```
296 Захват лямбды — [this]
298 Возвращает SNew(SMetaHumanEditorViewport, InArgs) .ViewportClient(GetMetaHumanEditorViewportClient()) .ABCommandList(ABCommandList) .OnGetABViewMenuContents(this, &FMetaHumanToolkitBase::HandleGetViewABMenuContents) [ GetViewportExtraContentWidget() ]
```

<a id="sym-483796"></a>

## FMetaHumanToolkitBase::SpawnTab_Viewport

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 310 · function

```
TSharedRef<SDockTab> FMetaHumanToolkitBase::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

AST · строки 310–320

```
312 Объявляет — TSharedRef< SDockTab > DockableTab = SNew(SDockTab) .Label(LOCTEXT("ABViewportTabTitle", "A|B Viewport")) .ToolTipText(LOCTEXT("ABViewportTabTooltip", "AB Viewport\nInspect 2D and 3D components of the scene by switching between Single, Wipe and Dual View Mix Mode.\nIn Single View Mix mode, use A|B button to toggle between A and B view.\nIn Wipe mode, drag the splitting line to adjust the wiper position and orientation, and use the lever gizmo\nto control the transparency of A over B view.\nUse A or B button and/or View Mode buttons in the viewport toolbar corners to adjust the lighting and\nvisualization settings for each view.\nNOTE: Tracking curves can be viewed and edited in Single View Mix mode only."));
317 Объявляет — const FString LayoutId = FString("BaseAssetViewport");
318 Вызывает ViewportTabContent->Initialize(ViewportDelegate, DockableTab, LayoutId)
319 Возвращает DockableTab
```

<a id="sym-483797"></a>

## FMetaHumanToolkitBase::SpawnTab_Details

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 322 · function

```
TSharedRef<SDockTab> FMetaHumanToolkitBase::SpawnTab_Details(const FSpawnTabArgs & Args)
```

AST · строки 322–333

```
324 Объявляет — TSharedPtr<SDockTab> DetailsTab = SNew(SDockTab) .Label(LOCTEXT("BaseDetailsTabTitle", "Details")) .ToolTipText(LOCTEXT("BaseDetailsTabTooltip", "Details\nInspect and edit properties of the selected item")) [ DetailsView.ToSharedRef() ] ;
332 Возвращает DetailsTab.ToSharedRef()
```

<a id="sym-483798"></a>

## FMetaHumanToolkitBase::SpawnTab_PreviewSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 335 · function

```
TSharedRef<SDockTab> FMetaHumanToolkitBase::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

AST · строки 335–356

```
337 Объявляет — FAdvancedPreviewSceneModule& AdvancedPreviewSceneModule = FModuleManager::LoadModuleChecked<FAdvancedPreviewSceneModule>(TEXT("AdvancedPreviewScene"));
339 Объявляет — TSharedRef<SWidget> PreviewSceneSettingsWidget = SNullWidget::NullWidget;
340 Если (PreviewScene.IsValid())
342   Записывает в PreviewSceneSettingsWidget значение AdvancedPreviewSceneModule.CreateAdvancedPreviewSceneSettingsWidget(PreviewScene.ToSharedRef())
345 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("PreviewSceneSettingsTab", "Preview Scene Settings")) [ SNew(SBox) [ PreviewSceneSettingsWidget ] ];
355 Возвращает SpawnedTab
```

<a id="sym-483799"></a>

## FMetaHumanToolkitBase::SpawnTab_Sequencer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 358 · function

```
TSharedRef<SDockTab> FMetaHumanToolkitBase::SpawnTab_Sequencer(const FSpawnTabArgs & InArgs)
```

AST · строки 358–389

```
360 Вызывает check(InArgs.GetTabId() == TimelineTabId)
362 Возвращает SNew(SDockTab) .Label(LOCTEXT("TimelineTabTitle", "Footage Timeline")) .ToolTipText(LOCTEXT("TimelineTabTooltip", "Footage Timeline\n\nDrag the gizmo at the top of the vertical line to review frames in the footage\nand use A|B viewport to see how Components in the MetaHuman Identity Tree View behave in relation to them.")) .TabColorScale(GetTabColorScale()) [ SNew(SVerticalBox) .IsEnabled_Lambda([this]() { return IsTimelineEnabled(); }) + SVerticalBox::Slot() .Padding(0, 2) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) + SHorizontalBox::Slot() .Padding(0, 0, 2, 0) .AutoWidth() [ SNew(STimeDisplayCombo) .TimelineSequencer(TimelineSequencer) ] ] + SVerticalBox::Slot() [ TimelineSequencer->GetSequencerWidget() ] ]
```

<a id="sym-483800"></a>

## FMetaHumanToolkitBase::SpawnTab_Sequencer::__anon40cf13800402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 368 · function

```
FMetaHumanToolkitBase::SpawnTab_Sequencer::__anon40cf13800402()
```

Лямбда AST · строки 368–368

```
368 Захват лямбды — [this]
368 Возвращает IsTimelineEnabled()
```

<a id="sym-483801"></a>

## FMetaHumanToolkitBase::GetSequencerPlaybackRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 391 · function

```
TRange<int32> FMetaHumanToolkitBase::GetSequencerPlaybackRange() const
```

AST · строки 391–412

```
393 Объявляет — TRange<int32> PlaybackRange;
395 Если (Sequence)
397   Если (UMovieScene* MovieScene = Sequence->GetMovieScene())
399     Объявляет — const FFrameRate TickRate = MovieScene->GetTickResolution();
402     Объявляет — const FFrameRate SourceRate = MovieScene->GetDisplayRate();
403     Объявляет — TRange<FFrameNumber> RangeAsTime = MovieScene->GetPlaybackRange();
405     Объявляет — const FFrameTime TransformedLower = FFrameRate::TransformTime(FFrameTime{ RangeAsTime.GetLowerBoundValue().Value }, TickRate, SourceRate);
406     Объявляет — const FFrameTime TransformedUpper = FFrameRate::TransformTime(FFrameTime{ RangeAsTime.GetUpperBoundValue().Value }, TickRate, SourceRate);
407     Записывает в PlaybackRange значение TRange<int32>{ TransformedLower.FrameNumber.Value, TransformedUpper.FrameNumber.Value }
411 Возвращает PlaybackRange
```

<a id="sym-483802"></a>

## FMetaHumanToolkitBase::GetCurrentFrameNumber

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 414 · function

```
FFrameNumber FMetaHumanToolkitBase::GetCurrentFrameNumber() const
```

AST · строки 414–431

```
416 Если (Sequence)
418   Если (UMovieScene* MovieScene = Sequence->GetMovieScene())
421     Объявляет — const FFrameRate FrameRate = MovieScene->GetDisplayRate();
424     Объявляет — const FFrameTime CurrentFrameTime = TimelineSequencer->GetGlobalTime().ConvertTo(FrameRate);
426     Возвращает CurrentFrameTime.GetFrame()
430 Возвращает FFrameNumber{}
```

<a id="sym-483803"></a>

## FMetaHumanToolkitBase::SetMediaTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 433 · function

```
void FMetaHumanToolkitBase::SetMediaTrack(EMediaTrackType InTrackType,TSubclassOf<UMetaHumanMovieSceneMediaTrack> InTrackClass,UImgMediaSource * InImageSequence,FTimecode InTimeCode,FFrameNumber InStartFrameOffset)
```

AST · строки 433–515

```
435 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
436 Вызывает check(MovieScene)
438 Объявляет — UMediaTexture* MediaTexture = nullptr;
439 Объявляет — UMetaHumanMovieSceneMediaTrack* MediaTrack = nullptr;
441 Выбор ветви — switch (InTrackType)
443   Ветка EMediaTrackType::Colour
445     Если (ColourMediaTrack == nullptr)
447       Записывает в ColourMediaTrack значение CastChecked<UMetaHumanMovieSceneMediaTrack>(Sequence->GetMovieScene()->AddTrack(InTrackClass))
448       Вызывает ColourMediaTrack->ClearFlags(RF_Transactional)
449       Вызывает ColourMediaTrack->SetDisplayName(LOCTEXT("VideoSequenceTrack", "Video"))
452     Записывает в MediaTexture значение NewObject<UMediaTexture>(GetTransientPackage())
453     Записывает в MediaTrack значение ColourMediaTrack
455     Записывает в ColourMediaTexture значение MediaTexture
456     Выходит из ближайшего цикла или switch — break;
459   Ветка EMediaTrackType::Depth
461     Если (DepthMediaTrack == nullptr)
463       Записывает в DepthMediaTrack значение CastChecked<UMetaHumanMovieSceneMediaTrack>(Sequence->GetMovieScene()->AddTrack(InTrackClass))
464       Вызывает DepthMediaTrack->ClearFlags(RF_Transactional)
465       Вызывает DepthMediaTrack->SetDisplayName(LOCTEXT("DepthSequenceTrack", "Depth"))
468     Записывает в MediaTexture значение NewObject<UMediaTexture>(GetTransientPackage())
469     Записывает в MediaTrack значение DepthMediaTrack
471     Записывает в DepthMediaTexture значение MediaTexture
472     Выходит из ближайшего цикла или switch — break;
475   Ветка default
476     Вызывает check(false)
478     Выходит из ближайшего цикла или switch — break;
481 Вызывает check(MediaTexture)
482 Вызывает check(MediaTrack)
485 Записывает в MediaTexture->NewStyleOutput значение true
486 Вызывает MediaTexture->UpdateResource()
489 Объявляет — UMetaHumanMovieSceneMediaSection* MediaSection = CastChecked<UMetaHumanMovieSceneMediaSection>(MediaTrack->AddNewMediaSource(*InImageSequence, 0));
490 Записывает в MediaSection->MediaTexture значение MediaTexture
491 Записывает в MediaSection->TimecodeSource значение InTimeCode
493 Вызывает MediaSection->OnKeyAddedEventDelegate().AddSP(this, &FMetaHumanToolkitBase::HandleSequencerKeyAdded)
494 Вызывает MediaSection->OnKeyDeletedEventDelegate().AddSP(this, &FMetaHumanToolkitBase::HandleSequencerKeyRemoved)
496 Объявляет — int32 NumFrames = 0;
497 Объявляет — FIntVector2 ImageDimensions;
498 Объявляет — bool bImageOK = FImageSequenceUtils::GetImageSequenceInfoFromAsset(InImageSequence, ImageDimensions, NumFrames);
499 Вызывает verify(bImageOK)
502 Объявляет — const FFrameRate TickRate = MovieScene->GetTickResolution();
503 Объявляет — const FFrameRate SourceRate = InImageSequence->FrameRateOverride.IsValid() ? InImageSequence->FrameRateOverride : MovieScene->GetDisplayRate();
505 Объявляет — FFrameTime TransformedStartFrame = FFrameRate::TransformTime(FFrameTime{ 0 }, SourceRate, TickRate);
506 Объявляет — FFrameTime TransformedEndFrame = FFrameRate::TransformTime(FFrameTime{ NumFrames }, SourceRate, TickRate);
508 Обновляет TransformedStartFrame операцией += с InStartFrameOffset
509 Обновляет TransformedEndFrame операцией += с InStartFrameOffset
511 Объявляет — const TRange<FFrameNumber> PlaybackRange{ TransformedStartFrame.GetFrame(), TransformedEndFrame.GetFrame() };
512 Вызывает MediaSection->SetRange(PlaybackRange)
514 Вызывает RatchetMovieSceneDisplayRate(SourceRate)
```

<a id="sym-483804"></a>

## FMetaHumanToolkitBase::HandleDepthMapVisibilityChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 517 · function

```
void FMetaHumanToolkitBase::HandleDepthMapVisibilityChanged(bool bInDepthMapVisibility)
```

AST · строки 517–539

```
520 Если (DepthMediaTrack != nullptr && DepthMediaTexture != nullptr)
522   Объявляет — bool bCurVisibility = !DepthMediaTrack->IsEvalDisabled();
524   Если (bInDepthMapVisibility != bCurVisibility)
526     Вызывает DepthMediaTrack->Modify()
527     Вызывает DepthMediaTrack->SetEvalDisabled(!bInDepthMapVisibility)
529     Если (bInDepthMapVisibility)
533       Вызывает TimelineSequencer->SetLocalTime(TimelineSequencer->GetLastEvaluatedLocalTime().RoundToFrame())
536     Вызывает TimelineSequencer->RefreshTree()
```

<a id="sym-483805"></a>

## FMetaHumanToolkitBase::SetMediaTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 541 · function

```
void FMetaHumanToolkitBase::SetMediaTrack(TSubclassOf<class UMovieSceneAudioTrack> InTrackClass,class USoundBase * InAudio,FTimecode InTimecode,FFrameNumber InStartFrameOffset)
```

AST · строки 541–570

```
543 Если (InAudio != nullptr)
545   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
546   Вызывает check(MovieScene)
548   Если (AudioMediaTrack == nullptr)
550     Объявляет — UMovieSceneTrack* Track = Sequence->GetMovieScene()->AddTrack(InTrackClass);
551     Записывает в AudioMediaTrack значение CastChecked<UMovieSceneAudioTrack>(Track)
552     Вызывает AudioMediaTrack->SetDisplayName(LOCTEXT("AudioSequenceTrack", "Audio"))
555   Объявляет — UMovieSceneAudioSection* AudioSection = CastChecked<UMovieSceneAudioSection>(AudioMediaTrack->AddNewSound(InAudio, InStartFrameOffset));
556   Записывает в AudioSection->TimecodeSource значение InTimecode
557   Вызывает AudioSection->Modify()
562   Если (ColourMediaTrack == nullptr)
566     Объявляет — const FFrameRate DefaultAudioDisplayRate(30, 1);
567     Вызывает RatchetMovieSceneDisplayRate(DefaultAudioDisplayRate)
```

<a id="sym-483806"></a>

## FMetaHumanToolkitBase::ClearMediaTracks

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 572 · function

```
void FMetaHumanToolkitBase::ClearMediaTracks()
```

AST · строки 572–609

```
574 Перебор — for (UMetaHumanMovieSceneMediaTrack* MediaTrack : { ColourMediaTrack, DepthMediaTrack })
576   Если (MediaTrack != nullptr)
578     Перебор — for (UMovieSceneSection* Section : MediaTrack->GetAllSections())
580       Если (UMetaHumanMovieSceneMediaSection* MetaHumanSection = Cast<UMetaHumanMovieSceneMediaSection>(Section))
582         Вызывает MetaHumanSection->OnKeyAddedEventDelegate().RemoveAll(this)
583         Вызывает MetaHumanSection->OnKeyDeletedEventDelegate().RemoveAll(this)
590 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
591 Объявляет — TArray<UMovieSceneTrack*> MasterTracks = MovieScene->GetTracks();
592 Перебор — for (UMovieSceneTrack* MasterTrack : MasterTracks)
594   Вызывает MovieScene->RemoveTrack(*MasterTrack)
597 Записывает в ColourMediaTrack значение nullptr
598 Записывает в ColourMediaTexture значение nullptr
599 Записывает в DepthMediaTrack значение nullptr
600 Записывает в DepthMediaTexture значение nullptr
602 Если (AudioMediaTrack != nullptr)
604   Вызывает Sequence->GetMovieScene()->RemoveTrack(*AudioMediaTrack)
605   Записывает в AudioMediaTrack значение nullptr
608 Вызывает ResetMovieSceneDisplayRate()
```

<a id="sym-483807"></a>

## FMetaHumanToolkitBase::ChannelContainsKey

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 611 · function

```
bool FMetaHumanToolkitBase::ChannelContainsKey(UMetaHumanMovieSceneMediaTrack * InMediaTrack,const FFrameNumber & InFrameTime) const
```

AST · строки 611–631

```
613 Если (InMediaTrack != nullptr)
615   Объявляет — TArray<FFrameNumber> OurKeyTimes;
616   Объявляет — TArray<FKeyHandle> OurKeyHandles;
617   Объявляет — TRange<FFrameNumber> CurrentFrameRange;
619   Вызывает CurrentFrameRange.SetLowerBound(TRangeBound<FFrameNumber>(InFrameTime))
620   Вызывает CurrentFrameRange.SetUpperBound(TRangeBound<FFrameNumber>(InFrameTime))
622   Объявляет — UMovieSceneSection* Section = InMediaTrack->GetAllSections().Last();
623   Объявляет — TArrayView<FMetaHumanMovieSceneChannel*> MediaTrackChannel = Section->GetChannelProxy().GetChannels<FMetaHumanMovieSceneChannel>();
624   Объявляет — TMovieSceneChannelData<bool> ChannelData = MediaTrackChannel.Last()->GetData();
625   Вызывает ChannelData.GetKeys(CurrentFrameRange, &OurKeyTimes, &OurKeyHandles)
627   Возвращает !OurKeyTimes.IsEmpty()
630 Возвращает false
```

<a id="sym-483808"></a>

## FMetaHumanToolkitBase::HandleSequencerGlobalTimeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 633 · function

```
void FMetaHumanToolkitBase::HandleSequencerGlobalTimeChanged()
```

AST · строки 633–639

```
635 Если (ViewportClient)
637   Вызывает GetMetaHumanEditorViewportClient()->UpdateSceneCaptureComponents()
```

<a id="sym-483809"></a>

## FMetaHumanToolkitBase::GetViewportExtraContentWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 641 · function

```
TSharedRef<SWidget> FMetaHumanToolkitBase::GetViewportExtraContentWidget()
```

AST · строки 641–644

```
643 Возвращает SNullWidget::NullWidget
```

<a id="sym-483810"></a>

## FMetaHumanToolkitBase::CreateDepthMeshComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 646 · function

```
void FMetaHumanToolkitBase::CreateDepthMeshComponent(UCameraCalibration * InCameraCalibration)
```

AST · строки 646–665

```
648 Вызывает DestroyDepthMeshComponent()
650 Если (InCameraCalibration != nullptr)
652   Вызывает checkf(PreviewActor, TEXT("Preview Actor should have been created by CreatePreviewScene"))
654   Записывает в DepthMeshComponent значение NewObject<UMetaHumanDepthMeshComponent>(PreviewActor)
655   Вызывает PreviewActor->AddInstanceComponent(DepthMeshComponent)
656   Вызывает DepthMeshComponent->AttachToComponent(PreviewActor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
657   Вызывает DepthMeshComponent->RegisterComponent()
659   Вызывает DepthMeshComponent->SetCameraCalibration(InCameraCalibration)
661   Вызывает DepthMeshComponent->GetMaterial(0)->GetMaterial()->OnMaterialCompilationFinished().AddSP(this, &FMetaHumanToolkitBase::HandleDepthMeshMaterialCompiled)
663   Вызывает GetMetaHumanEditorViewportClient()->SetDepthMeshComponent(DepthMeshComponent)
```

<a id="sym-483811"></a>

## FMetaHumanToolkitBase::HandleDepthMeshMaterialCompiled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 667 · function

```
void FMetaHumanToolkitBase::HandleDepthMeshMaterialCompiled(UMaterialInterface *)
```

AST · строки 667–670

```
669 Вызывает GetMetaHumanEditorViewportClient()->UpdateSceneCaptureComponents()
```

<a id="sym-483812"></a>

## FMetaHumanToolkitBase::HandleMapChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 672 · function

```
void FMetaHumanToolkitBase::HandleMapChanged(UWorld * InNewWorld,EMapChangeType InMapChangeType)
```

AST · строки 672–679

```
674 Если ((InMapChangeType == EMapChangeType::LoadMap || InMapChangeType == EMapChangeType::NewMap || InMapChangeType == EMapChangeType::TearDownWorld))
676   Вызывает TimelineSequencer->GetSpawnRegister().CleanUp(*TimelineSequencer)
677   Вызывает CloseWindow(EAssetEditorCloseReason::EditorRefreshRequested)
```

<a id="sym-483813"></a>

## FMetaHumanToolkitBase::SetDepthMeshTexture

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 681 · function

```
void FMetaHumanToolkitBase::SetDepthMeshTexture(UTexture * InDepthTexture)
```

AST · строки 681–687

```
683 Если (DepthMeshComponent != nullptr)
685   Вызывает DepthMeshComponent->SetDepthTexture(InDepthTexture)
```

<a id="sym-483814"></a>

## FMetaHumanToolkitBase::DestroyDepthMeshComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 689 · function

```
void FMetaHumanToolkitBase::DestroyDepthMeshComponent()
```

AST · строки 689–696

```
691 Если (DepthMeshComponent != nullptr)
693   Вызывает DepthMeshComponent->DestroyComponent()
694   Записывает в DepthMeshComponent значение nullptr
```

<a id="sym-483815"></a>

## FMetaHumanToolkitBase::CreatePreviewScene

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 698 · function

```
void FMetaHumanToolkitBase::CreatePreviewScene()
```

AST · строки 698–716

```
700 Записывает в PreviewScene значение MakeShared<FAdvancedPreviewScene>(FPreviewScene::ConstructionValues(), InitialFloorOffset)
701 Вызывает check(PreviewScene)
703 Объявляет — FActorSpawnParameters SpawnInfo;
704 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
705 Записывает в SpawnInfo.bNoFail значение true
706 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
707 Записывает в PreviewActor значение PreviewScene->GetWorld()->SpawnActor<AActor>(SpawnInfo)
708 Вызывает check(PreviewActor)
712 Объявляет — const bool bManualAttachment = false;
713 Объявляет — const bool bDeferredFinish = false;
714 Объявляет — UActorComponent* RootComponent = PreviewActor->AddComponentByClass(USceneComponent::StaticClass(), bManualAttachment, FTransform{}, bDeferredFinish);
715 Вызывает check(RootComponent)
```

<a id="sym-483816"></a>

## FMetaHumanToolkitBase::CreateSequencerTimeline

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 718 · function

```
void FMetaHumanToolkitBase::CreateSequencerTimeline()
```

AST · строки 718–767

```
720 Записывает в Sequence значение NewObject<UMetaHumanSceneSequence>(GetTransientPackage())
721 Записывает в Sequence->MovieScene значение NewObject<UMovieScene>(Sequence, NAME_None, RF_Transactional)
724 Вызывает Sequence->MovieScene->SetTickResolutionDirectly(FFrameRate(24000, 1))
725 Вызывает ResetMovieSceneDisplayRate()
727 Записывает в PlaybackContext значение MakeShared<FMetaHumanSequencerPlaybackContext>()
729 Объявляет — FSequencerInitParams SequencerInitParams;
730 Записывает в SequencerInitParams.ViewParams.ScrubberStyle значение ESequencerScrubberStyle::FrameBlock
731 Записывает в SequencerInitParams.ViewParams.bShowPlaybackRangeInTimeSlider значение true
732 Записывает в SequencerInitParams.HostCapabilities.bSupportsDragAndDrop значение false
734 Записывает в SequencerInitParams.RootSequence значение Sequence
735 Записывает в SequencerInitParams.bEditWithinLevelEditor значение false
736 Записывает в SequencerInitParams.ToolkitHost значение nullptr
737 Вызывает SequencerInitParams.PlaybackContext.Bind(PlaybackContext.ToSharedRef(), &FMetaHumanSequencerPlaybackContext::GetPlaybackContext)
739 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>(TEXT("Sequencer"));
740 Записывает в TimelineSequencer значение SequencerModule.CreateSequencer(SequencerInitParams)
743 Объявляет — USequencerSettings* SequencerSettings = TimelineSequencer->GetSequencerSettings();
744 Вызывает SequencerSettings->SetTimeDisplayFormat(EFrameNumberDisplayFormats::Frames)
745 Вызывает SequencerSettings->SetKeepPlayRangeInSectionBounds(false)
746 Вызывает SequencerSettings->SetIsSnapEnabled(true)
747 Вызывает SequencerSettings->SetAutoScrollEnabled(true)
748 Вызывает SequencerSettings->SetShowRangeSlider(true)
749 Вызывает SequencerSettings->SetShowInfoButton(false)
751 Вызывает SequencerSettings->SetShowTickLines(false)
752 Вызывает SequencerSettings->SetShowSequencerToolbar(false)
754 Вызывает TimelineSequencer->OnMovieSceneDataChanged().AddRaw(this, &FMetaHumanToolkitBase::HandleSequencerMovieSceneDataChanged)
755 Вызывает TimelineSequencer->OnGlobalTimeChanged().AddRaw(this, &FMetaHumanToolkitBase::HandleSequencerGlobalTimeChanged)
758 Объявляет — const FGenericCommands& Gen = FGenericCommands::Get();
759 Объявляет — FUIAction DisableAction = FUIAction(FExecuteAction(),FCanExecuteAction::CreateLambda([] { return false; }));
761 Объявляет — TSharedPtr<FUICommandList> GenericSequencerCommands = TimelineSequencer->GetCommandBindings();
762 Вызывает GenericSequencerCommands->MapAction(Gen.Copy, DisableAction)
763 Вызывает GenericSequencerCommands->MapAction(Gen.Cut, DisableAction)
764 Вызывает GenericSequencerCommands->MapAction(Gen.Paste, DisableAction)
765 Вызывает GenericSequencerCommands->MapAction(Gen.Duplicate, DisableAction)
766 Вызывает GenericSequencerCommands->MapAction(Gen.Delete, DisableAction)
```

<a id="sym-483817"></a>

## FMetaHumanToolkitBase::CreateSequencerTimeline::__anon40cf13800502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 759 · function

```
FMetaHumanToolkitBase::CreateSequencerTimeline::__anon40cf13800502
```

Лямбда AST · строки 759–759

```
759 Захват лямбды — []
759 Возвращает false
```

<a id="sym-483818"></a>

## FMetaHumanToolkitBase::GetMetaHumanEditorViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 769 · function

```
TSharedRef<FMetaHumanEditorViewportClient> FMetaHumanToolkitBase::GetMetaHumanEditorViewportClient() const
```

AST · строки 769–772

```
771 Возвращает StaticCastSharedPtr<FMetaHumanEditorViewportClient>(ViewportClient).ToSharedRef()
```

<a id="sym-483819"></a>

## FMetaHumanToolkitBase::RatchetMovieSceneDisplayRate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 774 · function

```
void FMetaHumanToolkitBase::RatchetMovieSceneDisplayRate(const FFrameRate InFrameRate)
```

AST · строки 774–790

```
776 Если (IsValid(Sequence))
778   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
780   Если (IsValid(MovieScene))
782     Объявляет — const FFrameRate CurrentDisplayRate = MovieScene->GetDisplayRate();
784     Если (InFrameRate.AsDecimal() > CurrentDisplayRate.AsDecimal())
786       Вызывает MovieScene->SetDisplayRate(InFrameRate)
```

<a id="sym-483820"></a>

## FMetaHumanToolkitBase::ResetMovieSceneDisplayRate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitBase.cpp, строка 792 · function

```
void FMetaHumanToolkitBase::ResetMovieSceneDisplayRate()
```

AST · строки 792–804

```
794 Если (IsValid(Sequence))
796   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
798   Если (IsValid(MovieScene))
800     Объявляет — const FFrameRate InitialDisplayRate(1'000, 1'000);
801     Вызывает MovieScene->SetDisplayRate(InitialDisplayRate)
```

<a id="sym-483821"></a>

## UE_DEFINE_TCOMMANDS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitCommands.cpp, строка 8 · function

```
UE_DEFINE_TCOMMANDS(FMetaHumanToolkitCommands)
```

Границы Ctags · строки 8–15

```
15 Пустое тело функции.
```

<a id="sym-483822"></a>

## FMetaHumanToolkitCommands::RegisterCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitCommands.cpp, строка 17 · function

```
void FMetaHumanToolkitCommands::RegisterCommands()
```

AST · строки 17–32

```
19 Вызывает UI_COMMAND(ToggleSingleViewToA, "A", "View A parameters", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::One))
20 Вызывает UI_COMMAND(ToggleSingleViewToB, "B", "View B parameters", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::Two))
23 Вызывает UI_COMMAND(ViewMixToSingle, "Single", "View Mix Mode: Single\nToggle A and B views using buttons on the left\nTracking curves can be viewed only in this mode", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::Three))
24 Вызывает UI_COMMAND(ViewMixToWipe, "Wipe", "View Mix Mode: Wipe\nWipe A and B views\nTracking curves can be viewed only in Single View Mix Mode", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::Four))
25 Вызывает UI_COMMAND(ViewMixToDual, "Dual", "View Mix Mode: Dual\nShow A and B views side by side\nTracking curves can be viewed only in Single View Mix Mode", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::Five))
27 Вызывает UI_COMMAND(ToggleRGBChannel, "Footage", "Toggle Footage visibility", EUserInterfaceActionType::ToggleButton, FInputChord{ EKeys::R })
28 Вызывает UI_COMMAND(ToggleCurves, "Curves", "Toggle the visibility of landmark curves", EUserInterfaceActionType::ToggleButton, FInputChord{EKeys::Six})
29 Вызывает UI_COMMAND(ToggleControlVertices, "Control Vertices", "Toggle the visibility of landmark control vertices", EUserInterfaceActionType::ToggleButton, FInputChord{ EKeys::Seven })
30 Вызывает UI_COMMAND(ToggleDepthMesh, "Depth Mesh", "Toggle the display of the depth mesh in this view", EUserInterfaceActionType::ToggleButton, FInputChord{ EKeys::Zero })
31 Вызывает UI_COMMAND(ToggleUndistortion, "Undistort", "Toggle the display of undistorted footage", EUserInterfaceActionType::ToggleButton, FInputChord{ EKeys::U })
```

<a id="sym-483823"></a>

## FMetaHumanToolkitModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitModule.cpp, строка 13 · function

```
void FMetaHumanToolkitModule::StartupModule()
```

AST · строки 13–17

```
15 Вызывает FMetaHumanToolkitCommands::Register()
16 Вызывает FMetaHumanToolkitStyle::Register()
```

<a id="sym-483824"></a>

## FMetaHumanToolkitModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitModule.cpp, строка 19 · function

```
void FMetaHumanToolkitModule::ShutdownModule()
```

AST · строки 19–23

```
21 Вызывает FMetaHumanToolkitStyle::Unregister()
22 Вызывает FMetaHumanToolkitCommands::Unregister()
```

<a id="sym-483825"></a>

## FMetaHumanToolkitStyle::FMetaHumanToolkitStyle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitStyle.cpp, строка 8 · function

```
FMetaHumanToolkitStyle::FMetaHumanToolkitStyle()
```

AST · строки 8–29

```
9 Инициализирует — : FSlateStyleSet{ TEXT("MetaHumanToolkitStyle") }
11 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
13 Вызывает SetContentRoot(IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetContentDir())
15 Вызывает Set("MetaHuman Toolkit.Viewport.CameraOptions", new IMAGE_BRUSH_SVG("Icons/ToolkitCameraOptions_16", Icon16x16))
17 Вызывает Set("MetaHuman Toolkit.Viewport.ABMode.Single", new IMAGE_BRUSH_SVG("Icons/ToolkitABModeSingle_16", Icon16x16))
18 Вызывает Set("MetaHuman Toolkit.Viewport.ABMode.Wipe", new IMAGE_BRUSH_SVG("Icons/ToolkitABModeWipe_16", Icon16x16))
19 Вызывает Set("MetaHuman Toolkit.Viewport.ABMode.Dual", new IMAGE_BRUSH_SVG("Icons/ToolkitABModeDual_16", Icon16x16))
21 Вызывает Set("MetaHuman Toolkit.ABSplit.A.Small", new IMAGE_BRUSH_SVG("Icons/ToolkitABSplit_A_Small_16", Icon16x16))
22 Вызывает Set("MetaHuman Toolkit.ABSplit.A.Large", new IMAGE_BRUSH_SVG("Icons/ToolkitABSplit_A_Large_16", Icon16x16))
23 Вызывает Set("MetaHuman Toolkit.ABSplit.B.Small", new IMAGE_BRUSH_SVG("Icons/ToolkitABSplit_B_Small_16", Icon16x16))
24 Вызывает Set("MetaHuman Toolkit.ABSplit.B.Large", new IMAGE_BRUSH_SVG("Icons/ToolkitABSplit_B_Large_16", Icon16x16))
26 Вызывает Set("MetaHuman Toolkit.Tabs.Timeline", new IMAGE_BRUSH_SVG("Icons/ToolkitTabsTimeline_16", Icon16x16))
27 Вызывает Set("MetaHuman Toolkit.Tabs.Markers", new IMAGE_BRUSH_SVG("Icons/ToolkitTabsMarkers_16", Icon16x16))
28 Вызывает Set("MetaHuman Toolkit.Tabs.ABViewport", new IMAGE_BRUSH_SVG("Icons/ToolkitTabsABViewport_16", Icon16x16))
```

<a id="sym-483826"></a>

## FMetaHumanToolkitStyle::Register

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitStyle.cpp, строка 31 · function

```
void FMetaHumanToolkitStyle::Register()
```

AST · строки 31–34

```
33 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-483827"></a>

## FMetaHumanToolkitStyle::Unregister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitStyle.cpp, строка 36 · function

```
void FMetaHumanToolkitStyle::Unregister()
```

AST · строки 36–39

```
38 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-483828"></a>

## FMetaHumanToolkitStyle::Get

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/MetaHumanToolkitStyle.cpp, строка 41 · function

```
FMetaHumanToolkitStyle & FMetaHumanToolkitStyle::Get()
```

Границы Ctags · строки 41–45

```
43 Объявляет — static FMetaHumanToolkitStyle Inst;
44 Возвращает Inst
```

<a id="sym-483829"></a>

## SMetaHumanEditorViewport::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewport.cpp, строка 11 · function

```
void SMetaHumanEditorViewport::Construct(const FArguments & InArgs,const FAssetEditorViewportConstructionArgs & InViewportConstructionArgs)
```

AST · строки 11–65

```
13 Записывает в OnGetABViewMenuContentsDelegate значение InArgs._OnGetABViewMenuContents
15 Записывает в ABCommandList значение InArgs._ABCommandList
17 Объявляет — TSharedPtr<FMetaHumanEditorViewportClient> ViewportClient = InArgs._ViewportClient;
18 Вызывает check(ViewportClient.IsValid())
21 Вызывает SAssignNew(TrackerImageViewer, SMetaHumanOverlayWidget<STrackerImageViewer>) .ShouldDrawCurves(this, &SMetaHumanEditorViewport::IsShowingCurvesForCurrentView) .ShouldDrawPoints(this, &SMetaHumanEditorViewport::IsShowingPointsForCurrentView)
25 Объявляет — const bool bManagedTextures = true;
26 Вызывает TrackerImageViewer->Setup(bManagedTextures)
27 Вызывает TrackerImageViewer->OnInvalidate().AddLambda([this] { if (Client.IsValid()) { Client->Invalidate(); } })
34 Вызывает TrackerImageViewer->SetNavigationMode(EABImageNavigationMode::ThreeD)
38 Вызывает ViewportClient->SetEditorViewportWidget(SharedThis(this))
40 Вызывает SAssetEditorViewport::Construct(SAssetEditorViewport::FArguments() .EditorViewportClient(ViewportClient), InViewportConstructionArgs)
44 Если (InArgs._Content.Widget != SNullWidget::NullWidget)
46   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f) [ ChildSlot.GetWidget() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HeightOverride(28) // This could be customized as a parameter if needed [ InArgs._Content.Widget ] ] ]
```

<a id="sym-483830"></a>

## SMetaHumanEditorViewport::Construct::__anon2c4dcfb90102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewport.cpp, строка 28 · function

```
SMetaHumanEditorViewport::Construct::__anon2c4dcfb90102
```

Лямбда AST · строки 28–33

```
27 Захват лямбды — [this]
29 Если (Client.IsValid())
31   Вызывает Client->Invalidate()
```

<a id="sym-483831"></a>

## SMetaHumanEditorViewport::GetTrackerImageViewer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewport.cpp, строка 67 · function

```
TSharedRef<SMetaHumanOverlayWidget<STrackerImageViewer>> SMetaHumanEditorViewport::GetTrackerImageViewer() const
```

Возвращает результат TrackerImageViewer.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает TrackerImageViewer.ToSharedRef()
```

<a id="sym-483832"></a>

## SMetaHumanEditorViewport::Tick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewport.cpp, строка 72 · function

```
void SMetaHumanEditorViewport::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 72–95

```
74 Вызывает SAssetEditorViewport::Tick(InAllottedGeometry, InCurrentTime, InDeltaTime)
76 Если (ViewportWidget.IsValid())
78   Объявляет — const FGeometry& ViewportWidgetGeometry = ViewportWidget->GetCachedGeometry();
79   Если (ViewportWidgetGeometry != CurrentViewportGeometry)
81     Объявляет — bool UpdateGeometry = ViewportWidgetGeometry.GetLocalSize() != CurrentViewportGeometry.GetLocalSize();
82     Записывает в CurrentViewportGeometry значение ViewportWidgetGeometry
84     Объявляет — const FVector2D& ViewportSize = ViewportWidgetGeometry.GetLocalSize();
85     Если (UpdateGeometry && ViewportSize != FVector2D::ZeroVector)
88       Вызывает GetTrackerImageViewer()->ResetView()
91       Вызывает GetMetaHumanViewportClient()->UpdateABVisibility()
```

<a id="sym-483833"></a>

## SMetaHumanEditorViewport::BindCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewport.cpp, строка 97 · function

```
void SMetaHumanEditorViewport::BindCommands()
```

AST · строки 97–172

```
99 Вызывает SAssetEditorViewport::BindCommands()
101 Объявляет — TSharedRef<FMetaHumanEditorViewportClient> ViewportClient = GetMetaHumanViewportClient();
103 Объявляет — const FMetaHumanToolkitCommands& Commands = FMetaHumanToolkitCommands::Get();
105 Вызывает CommandList->MapAction(Commands.ToggleSingleViewToA, FExecuteAction::CreateSP(ViewportClient, &FMetaHumanEditorViewportClient::ToggleABViews), FCanExecuteAction::CreateSP(ViewportClient, &FMetaHumanEditorViewportClient::IsShowingSingleView), FIsActionChecked::CreateSP(ViewportClient, &FMetaHumanEditorViewportClient::IsShowingViewA))
109 Вызывает CommandList->MapAction(Commands.ToggleSingleViewToB, FExecuteAction::CreateSP(ViewportClient, &FMetaHumanEditorViewportClient::ToggleABViews), FCanExecuteAction::CreateSP(ViewportClient, &FMetaHumanEditorViewportClient::IsShowingSingleView), FIsActionChecked::CreateSP(ViewportClient, &FMetaHumanEditorViewportClient::IsShowingViewB))
114 Вызывает CommandList->MapAction(Commands.ViewMixToSingle, FExecuteAction::CreateSP(ViewportClient, &FMetaHumanEditorViewportClient::SetABViewMode, EABImageViewMode::A), FCanExecuteAction{}, FIsActionChecked::CreateSP(ViewportClient, &FMetaHumanEditorViewportClient::IsShowingSingleView))
119 Вызывает CommandList->MapAction(Commands.ViewMixToDual, FExecuteAction::CreateSP(ViewportClient, &FMetaHumanEditorViewportClient::SetABViewMode, EABImageViewMode::ABSide), FCanExecuteAction{}, FIsActionChecked::CreateSP(ViewportClient, &FMetaHumanEditorViewportClient::IsShowingDualView))
124 Вызывает CommandList->MapAction(Commands.ViewMixToWipe, FExecuteAction::CreateSP(ViewportClient, &FMetaHumanEditorViewportClient::SetABViewMode, EABImageViewMode::ABSplit), FCanExecuteAction{}, FIsActionChecked::CreateSP(ViewportClient, &FMetaHumanEditorViewportClient::IsShowingWipeView))
129 Объявляет — const FEditorViewportCommands& ViewportCommands = FEditorViewportCommands::Get();
131 Вызывает ABCommandList.MapAction(Commands.ToggleUndistortion, ViewportClient, &FMetaHumanEditorViewportClient::ToggleDistortion, &FMetaHumanEditorViewportClient::CanExecuteAction, &FMetaHumanEditorViewportClient::IsShowingUndistorted)
137 Вызывает ABCommandList.MapAction(Commands.ToggleDepthMesh, ViewportClient, &FMetaHumanEditorViewportClient::ToggleDepthMeshVisible, &FMetaHumanEditorViewportClient::CanExecuteAction, &FMetaHumanEditorViewportClient::IsDepthMeshVisible)
143 Вызывает ABCommandList.MapAction(Commands.ToggleCurves, ViewportClient, &FMetaHumanEditorViewportClient::ToggleShowCurves, &FMetaHumanEditorViewportClient::CanToggleShowCurves, &FMetaHumanEditorViewportClient::IsShowingCurves)
148 Вызывает ABCommandList.MapAction(Commands.ToggleControlVertices, ViewportClient, &FMetaHumanEditorViewportClient::ToggleShowControlVertices, &FMetaHumanEditorViewportClient::CanToggleShowControlVertices, &FMetaHumanEditorViewportClient::IsShowingControlVertices)
154 Вызывает ABCommandList.MapAction(ViewportCommands.LitMode, ViewportClient, &FMetaHumanEditorViewportClient::SetViewModeIndex, &FMetaHumanEditorViewportClient::CanChangeViewMode, &FMetaHumanEditorViewportClient::IsViewModeIndexEnabled, VMI_Lit, true)
160 Вызывает ABCommandList.MapAction(ViewportCommands.UnlitMode, ViewportClient, &FMetaHumanEditorViewportClient::SetViewModeIndex, &FMetaHumanEditorViewportClient::CanChangeViewMode, &FMetaHumanEditorViewportClient::IsViewModeIndexEnabled, VMI_Unlit, true)
166 Вызывает ABCommandList.MapAction(ViewportCommands.LightingOnlyMode, ViewportClient, &FMetaHumanEditorViewportClient::SetViewModeIndex, &FMetaHumanEditorViewportClient::CanChangeViewMode, &FMetaHumanEditorViewportClient::IsViewModeIndexEnabled, VMI_LightingOnly, true)
```

<a id="sym-483834"></a>

## SMetaHumanEditorViewport::PopulateViewportOverlays

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewport.cpp, строка 174 · function

```
void SMetaHumanEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> InOverlay)
```

AST · строки 174–192

```
176 Операция — InOverlay->AddSlot() [ TrackerImageViewer.ToSharedRef() ]
183 Операция — InOverlay->AddSlot() .VAlign(VAlign_Top) [ SNew(SMetaHumanEditorViewportToolBar) .ViewportCommandList(CommandList) .ABCommandList(ABCommandList) .ViewportClient(GetMetaHumanViewportClient()) .OnGetABMenuContents(OnGetABViewMenuContentsDelegate) ]
```

<a id="sym-483835"></a>

## SMetaHumanEditorViewport::OnFocusViewportToSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewport.cpp, строка 194 · function

```
void SMetaHumanEditorViewport::OnFocusViewportToSelection()
```

AST · строки 194–197

```
196 Вызывает GetMetaHumanViewportClient()->FocusViewportOnSelection()
```

<a id="sym-483836"></a>

## SMetaHumanEditorViewport::OnKeyDown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewport.cpp, строка 199 · function

```
FReply SMetaHumanEditorViewport::OnKeyDown(const FGeometry & InMyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 199–230

```
201 Объявляет — FReply Reply = FReply::Unhandled();
203 Если (GetTrackerImageViewer()->IsSingleView())
205   Объявляет — const EABImageViewMode ImageViewMode = GetTrackerImageViewer()->GetViewMode();
206   Если (ImageViewMode == EABImageViewMode::A || ImageViewMode == EABImageViewMode::B)
208     Если (ABCommandList.GetCommandList(ImageViewMode)->ProcessCommandBindings(InKeyEvent))
210       Записывает в Reply значение FReply::Handled()
215 Если (!Reply.IsEventHandled())
218   Если (CommandList->ProcessCommandBindings(InKeyEvent))
220     Записывает в Reply значение FReply::Handled()
224 Если (Reply.IsEventHandled())
226   Вызывает Client->Invalidate()
229 Возвращает Reply
```

<a id="sym-483837"></a>

## SMetaHumanEditorViewport::IsShowingCurvesForCurrentView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewport.cpp, строка 232 · function

```
bool SMetaHumanEditorViewport::IsShowingCurvesForCurrentView() const
```

AST · строки 232–242

```
234 Объявляет — TSharedRef<FMetaHumanEditorViewportClient> ViewportClient = GetMetaHumanViewportClient();
236 Если (ViewportClient->IsShowingSingleView() && !ViewportClient->IsMovingCamera())
238   Возвращает ViewportClient->ShouldShowCurves(ViewportClient->GetABViewMode())
241 Возвращает false
```

<a id="sym-483838"></a>

## SMetaHumanEditorViewport::IsShowingPointsForCurrentView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewport.cpp, строка 244 · function

```
bool SMetaHumanEditorViewport::IsShowingPointsForCurrentView() const
```

AST · строки 244–254

```
246 Объявляет — TSharedRef<FMetaHumanEditorViewportClient> ViewportClient = GetMetaHumanViewportClient();
248 Если (ViewportClient->IsShowingSingleView() && !ViewportClient->IsMovingCamera())
250   Возвращает ViewportClient->ShouldShowControlVertices(ViewportClient->GetABViewMode())
253 Возвращает false
```

<a id="sym-483839"></a>

## SMetaHumanEditorViewport::GetMetaHumanViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewport.cpp, строка 256 · function

```
TSharedRef<FMetaHumanEditorViewportClient> SMetaHumanEditorViewport::GetMetaHumanViewportClient() const
```

AST · строки 256–259

```
258 Возвращает StaticCastSharedPtr<FMetaHumanEditorViewportClient>(Client).ToSharedRef()
```

<a id="sym-483840"></a>

## SMetaHumanViewportViewMenu::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 40 · function

```
SMetaHumanViewportViewMenu::SLATE_BEGIN_ARGS(SMetaHumanViewportViewMenu)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-483841"></a>

## SMetaHumanViewportViewMenu::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 41 · function

```
SMetaHumanViewportViewMenu::SLATE_ARGUMENT(EABImageViewMode,ViewMode)
```

Границы Ctags · строки 41–62

```
48 Записывает в Viewport значение InViewport
49 Записывает в MenuName значение BaseMenuName
50 Записывает в MenuExtenders значение InArgs._MenuExtenders
51 Записывает в CommandList значение InArgs._CommandList
52 Записывает в ViewMode значение InArgs._ViewMode
54 Вызывает SEditorViewportToolbarMenu::Construct(SEditorViewportToolbarMenu::FArguments() .ParentToolBar(InParentToolBar) .Cursor(EMouseCursor::Default) .Label(this, &SMetaHumanViewportViewMenu::GetViewMenuLabelOverride) .LabelIcon(this, &SMetaHumanViewportViewMenu::GetViewMenuLabelIconOverride) .ToolTipText(this, &SMetaHumanViewportViewMenu::GetViewMenuToolTipTextOverride) .OnGetMenuContent(this, &SMetaHumanViewportViewMenu::GenerateViewMenuContent) )
```

<a id="sym-483842"></a>

## SMetaHumanViewportViewMenu::GetViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 66 · function

```
TSharedRef<FMetaHumanEditorViewportClient> SMetaHumanViewportViewMenu::GetViewportClient() const
```

AST · строки 66–70

```
68 Вызывает check(Viewport.IsValid())
69 Возвращает StaticCastSharedPtr<FMetaHumanEditorViewportClient>(Viewport.Pin()->GetViewportClient()).ToSharedRef()
```

<a id="sym-483843"></a>

## SMetaHumanViewportViewMenu::GetViewMenuLabelOverride

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 73 · function

```
FText SMetaHumanViewportViewMenu::GetViewMenuLabelOverride() const
```

AST · строки 73–77

```
75 Объявляет — const EViewModeIndex ViewModeIndex = GetViewportClient()->GetViewModeIndexForABViewMode(ViewMode);
76 Возвращает UViewModeUtils::GetViewModeDisplayName(ViewModeIndex)
```

<a id="sym-483844"></a>

## SMetaHumanViewportViewMenu::GetViewMenuToolTipTextOverride

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 79 · function

```
FText SMetaHumanViewportViewMenu::GetViewMenuToolTipTextOverride() const
```

AST · строки 79–83

```
81 Объявляет — const FText ViewName = ViewMode == EABImageViewMode::A ? LOCTEXT("ViewMenuAName", "A") : LOCTEXT("ViewMenuBName", "B");
82 Возвращает FText::Format(LOCTEXT("ViewModeOptionsMenuTooltip", "Set view mode and exposure for View {0}"), { ViewName })
```

<a id="sym-483845"></a>

## SMetaHumanViewportViewMenu::GetViewMenuLabelIconOverride

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 86 · function

```
const FSlateBrush * SMetaHumanViewportViewMenu::GetViewMenuLabelIconOverride() const
```

AST · строки 86–90

```
88 Объявляет — const EViewModeIndex ViewModeIndex = GetViewportClient()->GetViewModeIndexForABViewMode(ViewMode);
89 Возвращает UViewModeUtils::GetViewModeDisplayIcon(ViewModeIndex)
```

<a id="sym-483846"></a>

## SMetaHumanViewportViewMenu::BuildFixedEV100Menu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 92 · function

```
TSharedRef<SWidget> SMetaHumanViewportViewMenu::BuildFixedEV100Menu() const
```

AST · строки 92–120

```
94 Объявляет — const float EV100Min = -10.f;
95 Объявляет — const float EV100Max = 20.f;
97 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush(TEXT("Menu.WidgetBorder"))) .Padding(FMargin(1.0f)) [ SNew(SSpinBox<float>) .Style(&FAppStyle::Get(), TEXT("Menu.SpinBox")) .Font(FAppStyle::Get().GetFontStyle(TEXT("MenuItem.Font"))) .MinValue(EV100Min) .MaxValue(EV100Max) .IsEnabled(GetViewportClient(), &FMetaHumanEditorViewportClient::CanChangeEV100, ViewMode) .Value(GetViewportClient(), &FMetaHumanEditorViewportClient::GetEV100, ViewMode) .OnValueChanged(GetViewportClient(), &FMetaHumanEditorViewportClient::SetEV100, ViewMode, true) .ToolTipText(LOCTEXT("EV100ToolTip", "Sets the exposure value of the camera using the specified EV100. Exposure = 1 / (1.2 * 2^EV100)")) ] ] ]
```

<a id="sym-483847"></a>

## SMetaHumanViewportViewMenu::FillViewMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 122 · function

```
void SMetaHumanViewportViewMenu::FillViewMenu(UToolMenu * InMenu) const
```

AST · строки 122–145

```
124 Объявляет — const FEditorViewportCommands& BaseViewportActions = FEditorViewportCommands::Get();
129 Объявляет — FToolMenuSection& Section = InMenu->AddSection("ViewMode", LOCTEXT("ViewModeHeader", "View Mode"));
131 Вызывает Section.AddMenuEntry(BaseViewportActions.LitMode, UViewModeUtils::GetViewModeDisplayName(VMI_Lit))
132 Вызывает Section.AddMenuEntry(BaseViewportActions.UnlitMode, UViewModeUtils::GetViewModeDisplayName(VMI_Unlit))
133 Вызывает Section.AddMenuEntry(BaseViewportActions.LightingOnlyMode, UViewModeUtils::GetViewModeDisplayName(VMI_LightingOnly))
139 Объявляет — TSharedRef<SWidget> FixedEV100Menu = BuildFixedEV100Menu();
141 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Exposure", LOCTEXT("ExposureHeader", "Exposure"));
142 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("FixedEV100", FixedEV100Menu, LOCTEXT("FixedEV100", "EV100")))
```

<a id="sym-483848"></a>

## SMetaHumanViewportViewMenu::GenerateViewMenuContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 147 · function

```
TSharedRef<SWidget> SMetaHumanViewportViewMenu::GenerateViewMenuContent() const
```

AST · строки 147–157

```
149 Вызывает RegisterMenus()
151 Объявляет — UMetaHumanEditorViewportViewMenuContext* ContextObject = NewObject<UMetaHumanEditorViewportViewMenuContext>();
152 Записывает в ContextObject->EditorViewportViewMenu значение SharedThis(this)
153 Записывает в ContextObject->MetaHumanViewportViewMenu значение SharedThis(this)
155 Объявляет — FToolMenuContext MenuContext(CommandList, MenuExtenders, ContextObject);
156 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, MenuContext)
```

<a id="sym-483849"></a>

## SMetaHumanViewportViewMenu::RegisterMenus

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 159 · function

```
void SMetaHumanViewportViewMenu::RegisterMenus() const
```

AST · строки 159–172

```
161 Если (!UToolMenus::Get()->IsMenuRegistered(BaseMenuName))
163   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(BaseMenuName);
164   Вызывает Menu->AddDynamicSection("BaseSection", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (UMetaHumanEditorViewportViewMenuContext* Context = InMenu->FindContext<UMetaHumanEditorViewportViewMenuContext>()) { Context->MetaHumanViewportViewMenu.Pin()->FillViewMenu(InMenu); } }))
```

<a id="sym-483850"></a>

## SMetaHumanViewportViewMenu::RegisterMenus::__anon44119bec0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 165 · function

```
SMetaHumanViewportViewMenu::RegisterMenus::__anon44119bec0102(UToolMenu* InMenu)
```

Лямбда AST · строки 165–170

```
164 Захват лямбды — []
166 Если (UMetaHumanEditorViewportViewMenuContext* Context = InMenu->FindContext<UMetaHumanEditorViewportViewMenuContext>())
168   Вызывает Context->MetaHumanViewportViewMenu.Pin()->FillViewMenu(InMenu)
```

<a id="sym-483851"></a>

## SMetaHumanEditorViewportToolBar::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 188 · function

```
void SMetaHumanEditorViewportToolBar::Construct(const FArguments & InArgs)
```

AST · строки 188–263

```
190 Записывает в ViewportCommandList значение InArgs._ViewportCommandList
191 Записывает в ABCommandList значение InArgs._ABCommandList
192 Записывает в ViewportClient значение InArgs._ViewportClient
193 Записывает в OnGetABMenuContentsDelegate значение InArgs._OnGetABMenuContents
195 Вызывает check(ViewportClient.IsValid())
197 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("EditorViewportToolBar.Background")) .Cursor(EMouseCursor::Default) [ SAssignNew(ToolbarMenuHorizontalBox, SHorizontalBox) + SHorizontalBox::Slot() .Padding(ToolbarSlotPadding) .HAlign(HAlign_Fill) .FillWidth(1.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Left) [ CreateViewMenuWidget(EABImageViewMode::A) ] + SOverlay::Slot() .HAlign(HAlign_Right) [ CreateABToggleWidget() ] ] ] + SHorizontalBox::Slot() .Padding(ToolbarSlotPadding) .HAlign(HAlign_Center) .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) [ CreateViewMixToggleWidget() ] ] + SHorizontalBox::Slot() .Padding(ToolbarSlotPadding) .HAlign(HAlign_Fill) .FillWidth(1.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Left) [ CreateCameraOptionsToolbarButtonWidget() ] + SOverlay::Slot() .HAlign(HAlign_Right) [ CreateViewMenuWidget(EABImageViewMode::B) ] ] ] ] ]
262 Вызывает SViewportToolBar::Construct(SViewportToolBar::FArguments())
```

<a id="sym-483852"></a>

## SMetaHumanEditorViewportToolBar::CreateViewMixToggleWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 265 · function

```
TSharedRef<SWidget> SMetaHumanEditorViewportToolBar::CreateViewMixToggleWidget()
```

AST · строки 265–342

```
267 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(ViewportCommandList, FMultiBoxCustomization::None);
268 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), TEXT("EditorViewportToolBar"))
269 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
270 Вызывает ToolbarBuilder.SetIsFocusable(false)
272 Вызывает ToolbarBuilder.BeginSection(TEXT("ViewTypeSelection"))
274 Вызывает ToolbarBuilder.BeginBlockGroup()
276 Объявляет — TAttribute<FSlateIcon> AIcon = TAttribute<FSlateIcon>::CreateLambda([this] { if (ViewportClient->IsShowingViewA()) { return FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.A.Large") }; } else { return FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.A.Small") }; } });
288 Объявляет — TAttribute<FSlateIcon> BIcon = TAttribute<FSlateIcon>::CreateLambda([this] { if (ViewportClient->IsShowingViewB()) { return FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.B.Large") }; } else { return FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.B.Small") }; } });
300 Объявляет — TAttribute<FSlateIcon> CIcon = TAttribute<FSlateIcon>::CreateLambda([this] { if (ViewportClient->IsShowingViewB()) { return FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.A.Large") }; } else { return FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.A.Small") }; } });
313 Вызывает ToolbarBuilder.AddToolBarButton( FMetaHumanToolkitCommands::Get().ViewMixToSingle, FMetaHumanToolkitCommands::Get().ViewMixToSingle->GetCommandName(), FMetaHumanToolkitCommands::Get().ViewMixToSingle->GetLabel(), FMetaHumanToolkitCommands::Get().ViewMixToSingle->GetDescription(), FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.Viewport.ABMode.Single") } )
321 Вызывает ToolbarBuilder.AddToolBarButton( FMetaHumanToolkitCommands::Get().ViewMixToWipe, FMetaHumanToolkitCommands::Get().ViewMixToWipe->GetCommandName(), FMetaHumanToolkitCommands::Get().ViewMixToWipe->GetLabel(), FMetaHumanToolkitCommands::Get().ViewMixToWipe->GetDescription(), FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.Viewport.ABMode.Wipe") } )
329 Вызывает ToolbarBuilder.AddToolBarButton( FMetaHumanToolkitCommands::Get().ViewMixToDual, FMetaHumanToolkitCommands::Get().ViewMixToDual->GetCommandName(), FMetaHumanToolkitCommands::Get().ViewMixToDual->GetLabel(), FMetaHumanToolkitCommands::Get().ViewMixToDual->GetDescription(), FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.Viewport.ABMode.Dual") } )
337 Вызывает ToolbarBuilder.EndBlockGroup()
339 Вызывает ToolbarBuilder.EndSection()
341 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-483853"></a>

## SMetaHumanEditorViewportToolBar::CreateViewMixToggleWidget::__anon44119bec0202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 277 · function

```
SMetaHumanEditorViewportToolBar::CreateViewMixToggleWidget::__anon44119bec0202
```

Лямбда AST · строки 277–286

```
276 Захват лямбды — [this]
278 Если (ViewportClient->IsShowingViewA())
280   Возвращает FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.A.Large") }
282 Иначе
284   Возвращает FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.A.Small") }
```

<a id="sym-483854"></a>

## SMetaHumanEditorViewportToolBar::CreateViewMixToggleWidget::__anon44119bec0302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 289 · function

```
SMetaHumanEditorViewportToolBar::CreateViewMixToggleWidget::__anon44119bec0302
```

Лямбда AST · строки 289–298

```
288 Захват лямбды — [this]
290 Если (ViewportClient->IsShowingViewB())
292   Возвращает FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.B.Large") }
294 Иначе
296   Возвращает FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.B.Small") }
```

<a id="sym-483855"></a>

## SMetaHumanEditorViewportToolBar::CreateViewMixToggleWidget::__anon44119bec0402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 301 · function

```
SMetaHumanEditorViewportToolBar::CreateViewMixToggleWidget::__anon44119bec0402
```

Лямбда AST · строки 301–310

```
300 Захват лямбды — [this]
302 Если (ViewportClient->IsShowingViewB())
304   Возвращает FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.A.Large") }
306 Иначе
308   Возвращает FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.A.Small") }
```

<a id="sym-483856"></a>

## SMetaHumanEditorViewportToolBar::GetShowAVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 345 · function

```
EVisibility SMetaHumanEditorViewportToolBar::GetShowAVisibility() const
```

AST · строки 345–348

```
347 Возвращает ViewportClient->IsShowingViewA() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-483857"></a>

## SMetaHumanEditorViewportToolBar::GetShowBVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 350 · function

```
EVisibility SMetaHumanEditorViewportToolBar::GetShowBVisibility() const
```

AST · строки 350–353

```
352 Возвращает ViewportClient->IsShowingViewB() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-483858"></a>

## SMetaHumanEditorViewportToolBar::CreateViewMenuWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 355 · function

```
TSharedRef<SWidget> SMetaHumanEditorViewportToolBar::CreateViewMenuWidget(EABImageViewMode InViewMode)
```

AST · строки 355–394

```
357 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(ABCommandList.GetCommandList(InViewMode), FMultiBoxCustomization::None);
358 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), TEXT("EditorViewportToolBar"))
359 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Visible)
361 Вызывает ToolbarBuilder.BeginSection(InViewMode == EABImageViewMode::A ? TEXT("ViewMenuA") : TEXT("ViewMenuB"))
363 Объявляет — const FText ViewName = InViewMode == EABImageViewMode::A ? LOCTEXT("ViewA", "A") : LOCTEXT("ViewB", "B");
365 Объявляет — TSharedRef<SMetaHumanViewportViewMenu> ViewRenderingModeDropdownMenu = SNew(SMetaHumanViewportViewMenu, ViewportClient->GetEditorViewportWidget().ToSharedRef(), SharedThis(this)) .ViewMode(InViewMode) .CommandList(ABCommandList.GetCommandList(InViewMode));
370 Объявляет — TSharedRef<SEditorViewportToolbarMenu> ViewDisplayOptionsDropdownMenu = SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .ToolTipText(FText::Format(LOCTEXT("ViewDisplayOptionsMenuToolTip", "Display Options for View {0}"), { ViewName })) .Label(FText::Format(LOCTEXT("ViewDisplayOptionsMenu", "{0}"), { ViewName })) .OnGetMenuContent(this, &SMetaHumanEditorViewportToolBar::FillDisplayOptionsForViewMenu, InViewMode);
376 Если (InViewMode == EABImageViewMode::A)
378   Вызывает ToolbarBuilder.AddSeparator()
379   Вызывает ToolbarBuilder.AddWidget(ViewRenderingModeDropdownMenu)
380   Вызывает ToolbarBuilder.AddSeparator()
381   Вызывает ToolbarBuilder.AddWidget(ViewDisplayOptionsDropdownMenu)
383 Иначе
385   Вызывает ToolbarBuilder.AddSeparator()
386   Вызывает ToolbarBuilder.AddWidget(ViewDisplayOptionsDropdownMenu)
387   Вызывает ToolbarBuilder.AddSeparator()
388   Вызывает ToolbarBuilder.AddWidget(ViewRenderingModeDropdownMenu)
391 Вызывает ToolbarBuilder.EndSection()
393 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-483859"></a>

## SMetaHumanEditorViewportToolBar::CreateABToggleWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 396 · function

```
TSharedRef<SWidget> SMetaHumanEditorViewportToolBar::CreateABToggleWidget()
```

AST · строки 396–450

```
398 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(ViewportCommandList, FMultiBoxCustomization::None);
399 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), TEXT("EditorViewportToolBar"))
400 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
401 Вызывает ToolbarBuilder.SetIsFocusable(false)
403 Вызывает ToolbarBuilder.BeginSection(TEXT("ViewTypeSelection"))
405 Вызывает ToolbarBuilder.BeginBlockGroup()
407 Объявляет — TAttribute<FSlateIcon> AIcon = TAttribute<FSlateIcon>::CreateLambda([this] { if (ViewportClient->IsShowingViewA()) { return FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.A.Large") }; } else { return FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.A.Small") }; } });
419 Объявляет — TAttribute<FSlateIcon> BIcon = TAttribute<FSlateIcon>::CreateLambda([this] { if (ViewportClient->IsShowingViewB()) { return FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.B.Large") }; } else { return FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.B.Small") }; } });
431 Объявляет — const FMetaHumanToolkitCommands& Commands = FMetaHumanToolkitCommands::Get();
433 Вызывает ToolbarBuilder.AddToolBarButton(Commands.ToggleSingleViewToA, Commands.ToggleSingleViewToA->GetCommandName(), Commands.ToggleSingleViewToA->GetLabel(), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SMetaHumanEditorViewportToolBar::GetABToggleButtonATooltip)), AIcon)
439 Вызывает ToolbarBuilder.AddToolBarButton(Commands.ToggleSingleViewToB, Commands.ToggleSingleViewToB->GetCommandName(), Commands.ToggleSingleViewToB->GetLabel(), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SMetaHumanEditorViewportToolBar::GetABToggleButtonBTooltip)), BIcon)
445 Вызывает ToolbarBuilder.EndBlockGroup()
447 Вызывает ToolbarBuilder.EndSection()
449 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-483860"></a>

## SMetaHumanEditorViewportToolBar::CreateABToggleWidget::__anon44119bec0502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 408 · function

```
SMetaHumanEditorViewportToolBar::CreateABToggleWidget::__anon44119bec0502
```

Лямбда AST · строки 408–417

```
407 Захват лямбды — [this]
409 Если (ViewportClient->IsShowingViewA())
411   Возвращает FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.A.Large") }
413 Иначе
415   Возвращает FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.A.Small") }
```

<a id="sym-483861"></a>

## SMetaHumanEditorViewportToolBar::CreateABToggleWidget::__anon44119bec0602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 420 · function

```
SMetaHumanEditorViewportToolBar::CreateABToggleWidget::__anon44119bec0602
```

Лямбда AST · строки 420–429

```
419 Захват лямбды — [this]
421 Если (ViewportClient->IsShowingViewB())
423   Возвращает FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.B.Large") }
425 Иначе
427   Возвращает FSlateIcon{ FMetaHumanToolkitCommands::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.ABSplit.B.Small") }
```

<a id="sym-483862"></a>

## SMetaHumanEditorViewportToolBar::GetABToggleButtonATooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 452 · function

```
FText SMetaHumanEditorViewportToolBar::GetABToggleButtonATooltip() const
```

AST · строки 452–456

```
454 Объявляет — const FMetaHumanToolkitCommands& Commands = FMetaHumanToolkitCommands::Get();
455 Возвращает GetABToggleButtonTooltip(Commands.ToggleSingleViewToA->GetDescription())
```

<a id="sym-483863"></a>

## SMetaHumanEditorViewportToolBar::GetABToggleButtonBTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 458 · function

```
FText SMetaHumanEditorViewportToolBar::GetABToggleButtonBTooltip() const
```

AST · строки 458–462

```
460 Объявляет — const FMetaHumanToolkitCommands& Commands = FMetaHumanToolkitCommands::Get();
461 Возвращает GetABToggleButtonTooltip(Commands.ToggleSingleViewToB->GetDescription())
```

<a id="sym-483864"></a>

## SMetaHumanEditorViewportToolBar::GetABToggleButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 464 · function

```
FText SMetaHumanEditorViewportToolBar::GetABToggleButtonTooltip(FText InDefaultTooltipText) const
```

AST · строки 464–472

```
466 Если (!ViewportClient->IsShowingSingleView())
468   Возвращает FText::Format(LOCTEXT("ABToggleButtonTooltipDisabled", "{0}\n\nTo enable this option, switch to Single View Mix Mode"), InDefaultTooltipText)
471 Возвращает InDefaultTooltipText
```

<a id="sym-483865"></a>

## SMetaHumanEditorViewportToolBar::FillDisplayOptionsForViewMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 474 · function

```
TSharedRef<SWidget> SMetaHumanEditorViewportToolBar::FillDisplayOptionsForViewMenu(EABImageViewMode InViewMode)
```

AST · строки 474–494

```
476 Вызывает check(InViewMode == EABImageViewMode::A || InViewMode == EABImageViewMode::B)
478 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
479 Объявляет — TSharedPtr<FUICommandList> CommandList = ABCommandList.GetCommandList(InViewMode);
480 Объявляет — FMenuBuilder MenuBuilder{ bShouldCloseWindowAfterMenuSelection, CommandList };
482 Вызывает OnGetABMenuContentsDelegate.ExecuteIfBound(InViewMode, MenuBuilder)
484 Объявляет — const FMetaHumanToolkitCommands& Commands = FMetaHumanToolkitCommands::Get();
486 Вызывает MenuBuilder.BeginSection(TEXT("TrackingExtensionHook"), LOCTEXT("TrackingSectionLabel", "Tracking"))
488 Вызывает MenuBuilder.AddMenuEntry(Commands.ToggleCurves)
489 Вызывает MenuBuilder.AddMenuEntry(Commands.ToggleControlVertices)
491 Вызывает MenuBuilder.EndSection()
493 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-483866"></a>

## SMetaHumanEditorViewportToolBar::CreateCameraOptionsToolbarButtonWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 496 · function

```
TSharedRef<SWidget> SMetaHumanEditorViewportToolBar::CreateCameraOptionsToolbarButtonWidget()
```

AST · строки 496–517

```
498 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(nullptr, FMultiBoxCustomization::None);
499 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), TEXT("EditorViewportToolBar"))
500 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
501 Вызывает ToolbarBuilder.SetIsFocusable(false)
503 Вызывает ToolbarBuilder.BeginSection(TEXT("CameraOptions"))
505 Объявляет — TSharedRef<SWidget> ViewMixOptionsButton = SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .ToolTipText(LOCTEXT("ViewOptionsToolTip", "Viewport Options\nParameters to tweak display options of the A|B Viewport")) .LabelIcon(FMetaHumanToolkitStyle::Get().GetBrush("MetaHuman Toolkit.Viewport.CameraOptions")) .Label(this, &SMetaHumanEditorViewportToolBar::GetCameraSpeedLabel) .OnGetMenuContent(this, &SMetaHumanEditorViewportToolBar::CreateCameraOptionsDropDownMenuWidget);
512 Вызывает ToolbarBuilder.AddWidget(ViewMixOptionsButton)
514 Вызывает ToolbarBuilder.EndSection()
516 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-483867"></a>

## SMetaHumanEditorViewportToolBar::CanChangeFOV

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 519 · function

```
bool SMetaHumanEditorViewportToolBar::CanChangeFOV() const
```

AST · строки 519–522

```
521 Возвращает !ViewportClient->IsNavigationLocked()
```

<a id="sym-483868"></a>

## SMetaHumanEditorViewportToolBar::GetFOVValue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 524 · function

```
TOptional<float> SMetaHumanEditorViewportToolBar::GetFOVValue() const
```

AST · строки 524–527

```
526 Возвращает ViewportClient->ViewFOV
```

<a id="sym-483869"></a>

## SMetaHumanEditorViewportToolBar::HandleFOVValueChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 529 · function

```
void SMetaHumanEditorViewportToolBar::HandleFOVValueChanged(float InNewValue)
```

AST · строки 529–537

```
531 Записывает в ViewportClient->ViewFOV значение InNewValue
534 Вызывает ViewportClient->NotifyViewportSettingsChanged()
535 Вызывает ViewportClient->StoreCameraStateInViewportSettings()
536 Вызывает ViewportClient->Invalidate()
```

<a id="sym-483870"></a>

## SMetaHumanEditorViewportToolBar::CanChangeFootageDepthData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 539 · function

```
bool SMetaHumanEditorViewportToolBar::CanChangeFootageDepthData() const
```

Возвращает результат ViewportClient->IsDepthMeshVisible с аргументами EABImageViewMode::Current. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–542

```
541 Возвращает ViewportClient->IsDepthMeshVisible(EABImageViewMode::Current)
```

<a id="sym-483871"></a>

## SMetaHumanEditorViewportToolBar::GetFootageDepthDataNear

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 544 · function

```
TOptional<float> SMetaHumanEditorViewportToolBar::GetFootageDepthDataNear() const
```

AST · строки 544–547

```
546 Возвращает ViewportClient->GetFootageDepthData().GetNear()
```

<a id="sym-483872"></a>

## SMetaHumanEditorViewportToolBar::HandleFootageDepthDataNearChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 549 · function

```
void SMetaHumanEditorViewportToolBar::HandleFootageDepthDataNearChanged(float InNewValue)
```

AST · строки 549–554

```
551 Объявляет — FMetaHumanViewportClientDepthData DepthData = ViewportClient->GetFootageDepthData();
552 Вызывает DepthData.SetNear(InNewValue)
553 Вызывает ViewportClient->SetFootageDepthData(DepthData)
```

<a id="sym-483873"></a>

## SMetaHumanEditorViewportToolBar::GetFootageDepthDataFar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 556 · function

```
TOptional<float> SMetaHumanEditorViewportToolBar::GetFootageDepthDataFar() const
```

AST · строки 556–559

```
558 Возвращает ViewportClient->GetFootageDepthData().GetFar()
```

<a id="sym-483874"></a>

## SMetaHumanEditorViewportToolBar::HandleFootageDepthDataFarChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 561 · function

```
void SMetaHumanEditorViewportToolBar::HandleFootageDepthDataFarChanged(float InNewValue)
```

AST · строки 561–566

```
563 Объявляет — FMetaHumanViewportClientDepthData DepthData = ViewportClient->GetFootageDepthData();
564 Вызывает DepthData.SetFar(InNewValue)
565 Вызывает ViewportClient->SetFootageDepthData(DepthData)
```

<a id="sym-483875"></a>

## SMetaHumanEditorViewportToolBar::CreateCameraOptionsDropDownMenuWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 568 · function

```
TSharedRef<SWidget> SMetaHumanEditorViewportToolBar::CreateCameraOptionsDropDownMenuWidget()
```

AST · строки 568–731

```
570 Объявляет — constexpr float FOVMin = 5.f;
571 Объявляет — constexpr float FOVMax = 170.f;
572 Объявляет — const TRange<float> FootageDepthRangeNear = ViewportClient->GetFootageDepthData().GetRangeNear();
573 Объявляет — const TRange<float> FootageDepthRangeFar = ViewportClient->GetFootageDepthData().GetRangeFar();
575 Объявляет — TSharedPtr<SNumericEntryBox<float>> FieldOfView = SNew(SNumericEntryBox<float>) .Font(FAppStyle::Get().GetFontStyle(TEXT("MenuItem.Font"))) .AllowSpin(true) .MinValue(FOVMin) .MaxValue(FOVMax) .MinSliderValue(FOVMin) .MaxSliderValue(FOVMax) .IsEnabled(this, &SMetaHumanEditorViewportToolBar::CanChangeFOV) .Value(this, &SMetaHumanEditorViewportToolBar::GetFOVValue) .OnValueChanged(this, &SMetaHumanEditorViewportToolBar::HandleFOVValueChanged);
586 Объявляет — TSharedPtr<SNumericEntryBox<float>> DepthDataNear = SNew(SNumericEntryBox<float>) .Font(FAppStyle::Get().GetFontStyle(TEXT("MenuItem.Font"))) .AllowSpin(true) .MinValue(FootageDepthRangeNear.GetLowerBoundValue()) .MaxValue(FootageDepthRangeNear.GetUpperBoundValue()) .MinSliderValue(FootageDepthRangeNear.GetLowerBoundValue()) .MaxSliderValue(FootageDepthRangeNear.GetUpperBoundValue()) .IsEnabled(this, &SMetaHumanEditorViewportToolBar::CanChangeFootageDepthData) .Value(this, &SMetaHumanEditorViewportToolBar::GetFootageDepthDataNear) .OnValueChanged(this, &SMetaHumanEditorViewportToolBar::HandleFootageDepthDataNearChanged);
597 Объявляет — TSharedPtr<SNumericEntryBox<float>> DepthDataFar = SNew(SNumericEntryBox<float>) .Font(FAppStyle::Get().GetFontStyle(TEXT("MenuItem.Font"))) .AllowSpin(true) .MinValue(FootageDepthRangeFar.GetLowerBoundValue()) .MaxValue(FootageDepthRangeFar.GetUpperBoundValue()) .MinSliderValue(FootageDepthRangeFar.GetLowerBoundValue()) .MaxSliderValue(FootageDepthRangeFar.GetUpperBoundValue()) .IsEnabled(this, &SMetaHumanEditorViewportToolBar::CanChangeFootageDepthData) .Value(this, &SMetaHumanEditorViewportToolBar::GetFootageDepthDataFar) .OnValueChanged(this, &SMetaHumanEditorViewportToolBar::HandleFootageDepthDataFarChanged);
608 Вызывает FieldOfView->GetSpinBox()->SetToolTipText(LOCTEXT("ABViewFOVToolTip", "Field of View"))
609 Вызывает DepthDataNear->GetSpinBox()->SetToolTipText(LOCTEXT("ABViewDepthDataNearToolTip", "The nearest distance for the depth data visualization"))
610 Вызывает DepthDataFar->GetSpinBox()->SetToolTipText(LOCTEXT("ABViewDepthDataFarToolTip", "The farthest distance for the depth data visualization"))
612 Объявляет — TSharedRef<SWidget> CameraControlsWidget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Menu.Background"))) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(8.0f, 2.0f, 60.0f, 2.0f)) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("MouseSettingsCamSpeed", "Camera Speed")) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(8.0f, 4.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) .Padding(FMargin(0.0f, 2.0f)) [ UE::UnrealEd::CreateCameraSpeedWidget(ViewportClient) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 2.0f, 0.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SMetaHumanEditorViewportToolBar::GetCameraSpeedLabel) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) ] ] // Camera Field of View + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(8.0f, 2.0f, 60.0f, 2.0f)) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("CameraSettingFieldOfView", "Field of View (H)")) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(8.0f, 4.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin(0.0f, 2.0f)) [ FieldOfView.ToSharedRef() ] ] // Depth data near + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(8.0f, 2.0f, 60.0f, 2.0f)) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("DepthDataNear", "Depth Data Near (cm)")) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(8.0f, 4.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin(0.0f, 2.0f)) [ DepthDataNear.ToSharedRef() ] ] // Depth data far + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(8.0f, 2.0f, 60.0f, 2.0f)) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("DepthDataFar", "Depth Data Far (cm)")) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(8.0f, 4.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin(0.0f, 2.0f)) [ DepthDataFar.ToSharedRef() ] ] ];
713 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
714 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, ViewportCommandList);
716 Объявляет — const FMetaHumanToolkitCommands& Commands = FMetaHumanToolkitCommands::Get();
718 Вызывает MenuBuilder.BeginSection(TEXT("CameraControlsExtensionHook"), LOCTEXT("CameraControlsSectionLabel", "Camera"))
720 Вызывает MenuBuilder.AddWidget(CameraControlsWidget, FText::GetEmpty())
722 Вызывает MenuBuilder.EndSection()
724 Вызывает MenuBuilder.BeginSection(TEXT("CameraViewportControlsExtensionHook"), LOCTEXT("CameraViewportControlsSection", "Viewport"))
726 Вызывает MenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().FocusViewportToSelection)
728 Вызывает MenuBuilder.EndSection()
730 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-483876"></a>

## SMetaHumanEditorViewportToolBar::GetCameraSpeedLabel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Private/SMetaHumanEditorViewportToolBar.cpp, строка 733 · function

```
FText SMetaHumanEditorViewportToolBar::GetCameraSpeedLabel() const
```

Возвращает результат UE::UnrealEd::GetCameraSpeedLabel с аргументами ViewportClient. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 733–736

```
735 Возвращает UE::UnrealEd::GetCameraSpeedLabel(ViewportClient)
```

<a id="sym-483877"></a>

## FMetaHumanABCommandList::FMetaHumanABCommandList

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanABCommandList.h, строка 18 · function

```
FMetaHumanABCommandList::FMetaHumanABCommandList()
```

AST · строки 18–21

```
19 Инициализирует — : CommandListA{ MakeShared<FUICommandList>() } , CommandListB{ MakeShared<FUICommandList>() }
21 Пустое тело функции.
```

<a id="sym-483878"></a>

## FMetaHumanABCommandList::MapAction

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanABCommandList.h, строка 31 · function

```
void FMetaHumanABCommandList::MapAction(TSharedPtr<FUICommandInfo> InCommand,TSharedRef<UserClass,Mode> InObject,ExecuteActionFunc InExecuteActionFunc,CanExecuteActionFunc InCanExecuteActionFunc,IsActionCheckedFunc InIsActionCheckedFunc,VarTypes...InVars)
```

AST · строки 31–49

```
38 Вызывает check(CommandListA.IsValid() && CommandListB.IsValid())
40 Вызывает CommandListA->MapAction(InCommand, FExecuteAction::CreateSP(InObject, InExecuteActionFunc, EABImageViewMode::A, InVars...), FCanExecuteAction::CreateSP(InObject, InCanExecuteActionFunc, EABImageViewMode::A), FIsActionChecked::CreateSP(InObject, InIsActionCheckedFunc, EABImageViewMode::A, InVars...))
45 Вызывает CommandListB->MapAction(InCommand, FExecuteAction::CreateSP(InObject, InExecuteActionFunc, EABImageViewMode::B, InVars...), FCanExecuteAction::CreateSP(InObject, InCanExecuteActionFunc, EABImageViewMode::B), FIsActionChecked::CreateSP(InObject, InIsActionCheckedFunc, EABImageViewMode::B, InVars...))
```

<a id="sym-483879"></a>

## FMetaHumanABCommandList::GetCommandList

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanABCommandList.h, строка 52 · function

```
TSharedPtr<FUICommandList> FMetaHumanABCommandList::GetCommandList(EABImageViewMode InViewMode)
```

AST · строки 52–56

```
54 Вызывает check(InViewMode == EABImageViewMode::A || InViewMode == EABImageViewMode::B)
55 Возвращает InViewMode == EABImageViewMode::A ? CommandListA : CommandListB
```

<a id="sym-483880"></a>

## FMetaHumanViewportClientDepthData::FMetaHumanViewportClientDepthData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 21 · function

```
FMetaHumanViewportClientDepthData::FMetaHumanViewportClientDepthData(float InNear,float InFar,float InNearMin,float InNearMax,float InNearFarDelta=1.0f)
```

AST · строки 21–30

```
22 Инициализирует — : Near(InNear) , Far(InFar) , DepthRangeNear(TRange<float>::Inclusive(InNearMin, InNearMax)) , NearFarDelta(InNearFarDelta)
27 Вызывает check(Near < Far)
28 Вызывает check(InNearMin < InNearMax)
29 Вызывает check(NearFarDelta > 0.1f)
```

<a id="sym-483881"></a>

## FMetaHumanViewportClientDepthData::SetNear

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 32 · function

```
void FMetaHumanViewportClientDepthData::SetNear(float InValue)
```

AST · строки 32–36

```
34 Записывает в Near значение FMath::Clamp(InValue, DepthRangeNear.GetLowerBoundValue(), DepthRangeNear.GetUpperBoundValue())
35 Вызывает SetFar(Far)
```

<a id="sym-483882"></a>

## FMetaHumanViewportClientDepthData::GetNear

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 38 · function

```
float FMetaHumanViewportClientDepthData::GetNear() const
```

AST · строки 38–41

```
40 Возвращает Near
```

<a id="sym-483883"></a>

## FMetaHumanViewportClientDepthData::SetFar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 43 · function

```
void FMetaHumanViewportClientDepthData::SetFar(float InValue)
```

AST · строки 43–46

```
45 Записывает в Far значение FMath::Clamp(InValue, Near + NearFarDelta, DepthRangeNear.GetUpperBoundValue() + NearFarDelta)
```

<a id="sym-483884"></a>

## FMetaHumanViewportClientDepthData::GetFar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 48 · function

```
float FMetaHumanViewportClientDepthData::GetFar() const
```

AST · строки 48–51

```
50 Возвращает Far
```

<a id="sym-483885"></a>

## FMetaHumanViewportClientDepthData::GetRangeNear

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 53 · function

```
TRange<float> FMetaHumanViewportClientDepthData::GetRangeNear() const
```

AST · строки 53–56

```
55 Возвращает DepthRangeNear
```

<a id="sym-483886"></a>

## FMetaHumanViewportClientDepthData::GetRangeFar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 58 · function

```
TRange<float> FMetaHumanViewportClientDepthData::GetRangeFar() const
```

AST · строки 58–64

```
60 Возвращает TRange<float>::Inclusive( DepthRangeNear.GetLowerBoundValue() + NearFarDelta, DepthRangeNear.GetUpperBoundValue() + NearFarDelta )
```

<a id="sym-483887"></a>

## FMetaHumanEditorViewportClient::FMetaHumanEditorViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 96 · prototype

```
UE_API FMetaHumanEditorViewportClient::FMetaHumanEditorViewportClient(FPreviewScene * InPreviewScene,class UMetaHumanViewportSettings * InViewportSettings=nullptr)
```

[Разбор связанной реализации](symbols-0484.md#sym-483689)

<a id="sym-483888"></a>

## FMetaHumanEditorViewportClient::~FMetaHumanEditorViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 97 · prototype

```
UE_API FMetaHumanEditorViewportClient::~FMetaHumanEditorViewportClient()
```

[Разбор связанной реализации](symbols-0484.md#sym-483692)

<a id="sym-483889"></a>

## FMetaHumanEditorViewportClient::Tick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 100 · prototype

```
UE_API void FMetaHumanEditorViewportClient::Tick(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0484.md#sym-483693)

Комментарий исходника

```
~Begin FEditorViewportClient interface
```

<a id="sym-483890"></a>

## FMetaHumanEditorViewportClient::ProcessClick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 101 · prototype

```
UE_API void FMetaHumanEditorViewportClient::ProcessClick(FSceneView & InView,HHitProxy * InHitProxy,FKey InKey,EInputEvent InEvent,uint32 InHitX,uint32 InHitY)
```

[Разбор связанной реализации](symbols-0484.md#sym-483694)

<a id="sym-483891"></a>

## FMetaHumanEditorViewportClient::GetWidgetMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 102 · prototype

```
UE_API UE::Widget::EWidgetMode FMetaHumanEditorViewportClient::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483695)

<a id="sym-483892"></a>

## FMetaHumanEditorViewportClient::SetWidgetMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 103 · prototype

```
UE_API void FMetaHumanEditorViewportClient::SetWidgetMode(UE::Widget::EWidgetMode InWidgetMode)
```

[Разбор связанной реализации](symbols-0484.md#sym-483696)

<a id="sym-483893"></a>

## FMetaHumanEditorViewportClient::GetWidgetLocation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 104 · prototype

```
UE_API FVector FMetaHumanEditorViewportClient::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483697)

<a id="sym-483894"></a>

## FMetaHumanEditorViewportClient::TrackingStarted

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 105 · prototype

```
UE_API void FMetaHumanEditorViewportClient::TrackingStarted(const struct FInputEventState & InInputState,bool bInIsDraggingWidget,bool bInNudge)
```

[Разбор связанной реализации](symbols-0484.md#sym-483698)

<a id="sym-483895"></a>

## FMetaHumanEditorViewportClient::TrackingStopped

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 106 · prototype

```
UE_API void FMetaHumanEditorViewportClient::TrackingStopped()
```

[Разбор связанной реализации](symbols-0484.md#sym-483699)

<a id="sym-483896"></a>

## FMetaHumanEditorViewportClient::InputWidgetDelta

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 107 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::InputWidgetDelta(FViewport * InViewport,EAxisList::Type InCurrentAxis,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-0484.md#sym-483700)

<a id="sym-483897"></a>

## FMetaHumanEditorViewportClient::PerspectiveCameraMoved

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 108 · prototype

```
UE_API void FMetaHumanEditorViewportClient::PerspectiveCameraMoved()
```

[Разбор связанной реализации](symbols-0484.md#sym-483702)

<a id="sym-483898"></a>

## FMetaHumanEditorViewportClient::EndCameraMovement

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 109 · prototype

```
UE_API void FMetaHumanEditorViewportClient::EndCameraMovement()
```

[Разбор связанной реализации](symbols-0484.md#sym-483703)

<a id="sym-483899"></a>

## FMetaHumanEditorViewportClient::UpdateMouseDelta

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 110 · prototype

```
UE_API void FMetaHumanEditorViewportClient::UpdateMouseDelta()
```

[Разбор связанной реализации](symbols-0484.md#sym-483704)

<a id="sym-483900"></a>

## FMetaHumanEditorViewportClient::SetCameraSpeedSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 111 · prototype

```
UE_API void FMetaHumanEditorViewportClient::SetCameraSpeedSettings(const FEditorViewportCameraSpeedSettings & InCameraSpeedSettings)
```

[Разбор связанной реализации](symbols-0484.md#sym-483705)

<a id="sym-483901"></a>

## FMetaHumanEditorViewportClient::AddReferencedObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 115 · prototype

```
UE_API void FMetaHumanEditorViewportClient::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0484.md#sym-483706)

Комментарий исходника

```
The base class for viewport clients used in the MetaHuman asset editor viewports that need to support the AB split functionality and user manipulation of tracker contour data.

The viewport client is the point of contact between the toolkit and anything related to manipulating the viewport.
As a general guideline on using this class, any interaction with viewport by external classes should be handled by the viewport client. If the viewport client needs any information
from external classes it should request it through a delegate.

This class is meant to work on its own but it relies on delegates to get which components should be hidden for views A and B, see GetHiddenComponentsForView.
There is also functionality to manipulate components with UE's standard transform gizmo and delegates called when the camera moves and stops.
The viewport client also controls the active navigation mode by means of locking and unlocking the navigation
/
class FMetaHumanEditorViewportClient
: public FEditorViewportClient
, public TSharedFromThis<FMetaHumanEditorViewportClient>
{
public:
UE_API FMetaHumanEditorViewportClient(FPreviewScene* InPreviewScene, class UMetaHumanViewportSettings* InViewportSettings = nullptr);
UE_API virtual ~FMetaHumanEditorViewportClient();

//~Begin FEditorViewportClient interface
UE_API virtual void Tick(float InDeltaSeconds) override;
UE_API virtual void ProcessClick(FSceneView& InView, HHitProxy* InHitProxy, FKey InKey, EInputEvent InEvent, uint32 InHitX, uint32 InHitY) override;
UE_API virtual UE::Widget::EWidgetMode GetWidgetMode() const override;
UE_API virtual void SetWidgetMode(UE::Widget::EWidgetMode InWidgetMode) override;
UE_API virtual FVector GetWidgetLocation() const override;
UE_API virtual void TrackingStarted(const struct FInputEventState& InInputState, bool bInIsDraggingWidget, bool bInNudge) override;
UE_API virtual void TrackingStopped() override;
UE_API virtual bool InputWidgetDelta(FViewport* InViewport, EAxisList::Type InCurrentAxis, FVector& InDrag, FRotator& InRot, FVector& InScale) override;
UE_API virtual void PerspectiveCameraMoved() override;
UE_API virtual void EndCameraMovement() override;
UE_API virtual void UpdateMouseDelta() override;
UE_API virtual void SetCameraSpeedSettings(const FEditorViewportCameraSpeedSettings& InCameraSpeedSettings) override;
//~End FEditorViewportClient interface

//~Begin FGCObject interface
```

<a id="sym-483902"></a>

## FMetaHumanEditorViewportClient::GetReferencerName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 116 · prototype

```
UE_API FString FMetaHumanEditorViewportClient::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483707)

<a id="sym-483903"></a>

## FMetaHumanEditorViewportClient::DECLARE_DELEGATE_RetVal

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 122 · prototype

```
FMetaHumanEditorViewportClient::DECLARE_DELEGATE_RetVal(TArray<class UPrimitiveComponent * >,FOnGetAllPrimitiveComponents)
```

Явное объявление · строки 122–122

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<class UPrimitiveComponent * >,FOnGetAllPrimitiveComponents). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-483904"></a>

## FMetaHumanEditorViewportClient::DECLARE_DELEGATE_RetVal_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 126 · prototype

```
FMetaHumanEditorViewportClient::DECLARE_DELEGATE_RetVal_OneParam(class UPrimitiveComponent *,FOnGetPrimitiveComponentInstance,class UPrimitiveComponent * InPrimitiveComponent)
```

Явное объявление · строки 126–126

```
Объявляет одноадресный делегат. Аргументы объявления — (class UPrimitiveComponent *,FOnGetPrimitiveComponentInstance,class UPrimitiveComponent * InPrimitiveComponent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-483905"></a>

## FMetaHumanEditorViewportClient::DECLARE_DELEGATE_RetVal

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 130 · prototype

```
FMetaHumanEditorViewportClient::DECLARE_DELEGATE_RetVal(TArray<class UPrimitiveComponent * >,FOnGetSelectedPrimitiveComponents)
```

Явное объявление · строки 130–130

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<class UPrimitiveComponent * >,FOnGetSelectedPrimitiveComponents). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-483906"></a>

## FMetaHumanEditorViewportClient::DECLARE_DELEGATE_RetVal

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 134 · prototype

```
FMetaHumanEditorViewportClient::DECLARE_DELEGATE_RetVal(EIdentityPoseType,FOnGetSelectedPoseType)
```

Явное объявление · строки 134–134

```
Объявляет одноадресный делегат. Аргументы объявления — (EIdentityPoseType,FOnGetSelectedPoseType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-483907"></a>

## FMetaHumanEditorViewportClient::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 138 · prototype

```
FMetaHumanEditorViewportClient::DECLARE_DELEGATE_OneParam(FOnPrimitiveComponentClicked,const class UPrimitiveComponent *)
```

Явное объявление · строки 138–138

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPrimitiveComponentClicked,const class UPrimitiveComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-483908"></a>

## FMetaHumanEditorViewportClient::DECLARE_DELEGATE_RetVal

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 147 · prototype

```
FMetaHumanEditorViewportClient::DECLARE_DELEGATE_RetVal(bool,FOnShouldUnlockNavigation)
```

Явное объявление · строки 147–147

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnShouldUnlockNavigation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-483909"></a>

## FMetaHumanEditorViewportClient::DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 157 · prototype

```
FMetaHumanEditorViewportClient::DECLARE_DELEGATE_TwoParams(FOnUpdateDepthData,float,float)
```

Явное объявление · строки 157–157

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUpdateDepthData,float,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-483910"></a>

## FMetaHumanEditorViewportClient::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 164 · prototype

```
FMetaHumanEditorViewportClient::DECLARE_DELEGATE_OneParam(FOnUpdateDepthMapVisibility,bool)
```

Явное объявление · строки 164–164

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUpdateDepthMapVisibility,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-483911"></a>

## FMetaHumanEditorViewportClient::GetHiddenComponentsForView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 170 · function

```
TArray<class UPrimitiveComponent * > FMetaHumanEditorViewportClient::GetHiddenComponentsForView(EABImageViewMode InViewMode) const
```

AST · строки 170–170

```
170 Возвращает {}
```

<a id="sym-483912"></a>

## FMetaHumanEditorViewportClient::FocusViewportOnSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 173 · prototype

```
UE_API void FMetaHumanEditorViewportClient::FocusViewportOnSelection()
```

[Разбор связанной реализации](symbols-0484.md#sym-483708)

Комментарий исходника

```
Focus the viewport on the selected components. Uses OnGetSelectedPrimitivesComponentsDelegate to determine the bounding box to focus on
```

<a id="sym-483913"></a>

## FMetaHumanEditorViewportClient::UpdateABVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 180 · prototype

```
UE_API void FMetaHumanEditorViewportClient::UpdateABVisibility(bool bInSetViewpoint=true)
```

[Разбор связанной реализации](symbols-0484.md#sym-483709)

Комментарий исходника

```
Function that should be called anytime the visibility state of a component in the viewport changes.
This function will hide components depending on the active view mode and will manage the scene capture
components responsible for capturing the views A and B while in AB Split or AB Wipe modes.
```

<a id="sym-483914"></a>

## FMetaHumanEditorViewportClient::CanChangeEV100

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 183 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::CanChangeEV100(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483710)

Комментарий исходника

```
Return true if the EV100 value can be changed
```

<a id="sym-483915"></a>

## FMetaHumanEditorViewportClient::CanChangeViewMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 186 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::CanChangeViewMode(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483711)

Комментарий исходника

```
Returns true if the view mode can be changed
```

<a id="sym-483916"></a>

## FMetaHumanEditorViewportClient::GetActiveFootageComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 189 · prototype

```
UE_API class UMetaHumanFootageComponent * FMetaHumanEditorViewportClient::GetActiveFootageComponent(const TArray<UPrimitiveComponent * > & InAllComponents) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483712)

Комментарий исходника

```
Returns which of InAllComponents is the active, but not necessarily visible, footage component
```

<a id="sym-483917"></a>

## FMetaHumanEditorViewportClient::GetSetViewpoint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 192 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::GetSetViewpoint() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483713)

Комментарий исходника

```
Returns true if the view point is defined by the capture data (true for cases where you have footage, and thus a camera, but false for mesh capture data)
```

<a id="sym-483918"></a>

## FMetaHumanEditorViewportClient::UpdateSceneCaptureComponents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 195 · prototype

```
UE_API void FMetaHumanEditorViewportClient::UpdateSceneCaptureComponents(bool bInClearHiddenComponents=false)
```

[Разбор связанной реализации](symbols-0484.md#sym-483715)

Комментарий исходника

```
Updates the scene capture components based on the active view mode with the option to clear the hidden components
```

<a id="sym-483919"></a>

## FMetaHumanEditorViewportClient::SetEditorViewportWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 198 · prototype

```
UE_API void FMetaHumanEditorViewportClient::SetEditorViewportWidget(TSharedRef<class SMetaHumanEditorViewport> InEditorViewportWidget)
```

[Разбор связанной реализации](symbols-0484.md#sym-483716)

Комментарий исходника

```
Sets the viewport widget we are going to control and creates the scene capture components to handle views A and B.
```

<a id="sym-483920"></a>

## FMetaHumanEditorViewportClient::IsViewModeIndexEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 201 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::IsViewModeIndexEnabled(EABImageViewMode InViewMode,EViewModeIndex InViewModeIndex,bool) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483717)

Комментарий исходника

```
Returns if the given EViewModeIndex is enable for a particular EABImageViewMode
```

<a id="sym-483921"></a>

## FMetaHumanEditorViewportClient::SetViewModeIndex

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 204 · prototype

```
UE_API void FMetaHumanEditorViewportClient::SetViewModeIndex(EABImageViewMode InViewMode,EViewModeIndex InViewModeIndex,bool bInNotify)
```

[Разбор связанной реализации](symbols-0484.md#sym-483718)

Комментарий исходника

```
Sets the view mode index for view A or view B
```

<a id="sym-483922"></a>

## FMetaHumanEditorViewportClient::GetEV100

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 207 · prototype

```
UE_API float FMetaHumanEditorViewportClient::GetEV100(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483719)

Комментарий исходника

```
Returns the EV100 value for view A or view B
```

<a id="sym-483923"></a>

## FMetaHumanEditorViewportClient::SetEV100

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 210 · prototype

```
UE_API void FMetaHumanEditorViewportClient::SetEV100(float InValue,EABImageViewMode InViewMode,bool bInNotify)
```

[Разбор связанной реализации](symbols-0484.md#sym-483720)

Комментарий исходника

```
Sets the exposure for view A or view B. The value comes first to allow binding directly to the spinbox Value function
```

<a id="sym-483924"></a>

## FMetaHumanEditorViewportClient::GetDefaultPostProcessSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 213 · prototype

```
UE_API FPostProcessSettings FMetaHumanEditorViewportClient::GetDefaultPostProcessSettings()
```

[Разбор связанной реализации](symbols-0484.md#sym-483721)

Комментарий исходника

```
Returns the default post process settings to be used with this viewport
```

<a id="sym-483925"></a>

## FMetaHumanEditorViewportClient::GetPostProcessSettingsForCurrentView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 216 · prototype

```
UE_API const FPostProcessSettings & FMetaHumanEditorViewportClient::GetPostProcessSettingsForCurrentView() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483722)

Комментарий исходника

```
Returns the post process settings for the current view if single of View A if wipe or dual
```

<a id="sym-483926"></a>

## FMetaHumanEditorViewportClient::SetDepthMeshComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 219 · prototype

```
UE_API void FMetaHumanEditorViewportClient::SetDepthMeshComponent(class UMetaHumanDepthMeshComponent * InDepthMeshComponent)
```

[Разбор связанной реализации](symbols-0484.md#sym-483723)

Комментарий исходника

```
Sets the depth mesh component used to display depth data as a 3D mesh
```

<a id="sym-483927"></a>

## FMetaHumanEditorViewportClient::SetFootageDepthData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 222 · prototype

```
UE_API void FMetaHumanEditorViewportClient::SetFootageDepthData(const FMetaHumanViewportClientDepthData & InDepthData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483724)

Комментарий исходника

```
Updates footage depth data.
```

<a id="sym-483928"></a>

## FMetaHumanEditorViewportClient::GetFootageDepthData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 225 · prototype

```
UE_API FMetaHumanViewportClientDepthData FMetaHumanEditorViewportClient::GetFootageDepthData() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483725)

Комментарий исходника

```
Returns footage depth data.
```

<a id="sym-483929"></a>

## FMetaHumanEditorViewportClient::SetMeshDepthData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 228 · prototype

```
UE_API void FMetaHumanEditorViewportClient::SetMeshDepthData(const FMetaHumanViewportClientDepthData & InDepthData)
```

[Разбор связанной реализации](symbols-0484.md#sym-483726)

Комментарий исходника

```
Updates mesh depth data.
```

<a id="sym-483930"></a>

## FMetaHumanEditorViewportClient::GetMeshDepthData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 231 · prototype

```
UE_API FMetaHumanViewportClientDepthData FMetaHumanEditorViewportClient::GetMeshDepthData() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483727)

Комментарий исходника

```
Returns mesh depth data.
```

<a id="sym-483931"></a>

## FMetaHumanEditorViewportClient::GetViewModeIndexForABViewMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 234 · prototype

```
UE_API EViewModeIndex FMetaHumanEditorViewportClient::GetViewModeIndexForABViewMode(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483728)

Комментарий исходника

```
Returns the view mode index for view A or view B
```

<a id="sym-483932"></a>

## FMetaHumanEditorViewportClient::GetABViewMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 237 · prototype

```
UE_API EABImageViewMode FMetaHumanEditorViewportClient::GetABViewMode() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483729)

Комментарий исходника

```
Returns the current active AB view mode
```

<a id="sym-483933"></a>

## FMetaHumanEditorViewportClient::SetNavigationLocked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 240 · prototype

```
UE_API void FMetaHumanEditorViewportClient::SetNavigationLocked(bool bIsLocked)
```

[Разбор связанной реализации](symbols-0484.md#sym-483730)

Комментарий исходника

```
Lock the navigation by changing it to 2D navigation mode
```

<a id="sym-483934"></a>

## FMetaHumanEditorViewportClient::IsNavigationLocked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 243 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::IsNavigationLocked() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483731)

Комментарий исходника

```
Returns whether or not the navigation is locked for the active AB view mode
```

<a id="sym-483935"></a>

## FMetaHumanEditorViewportClient::IsCameraMoving

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 246 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::IsCameraMoving() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483732)

Комментарий исходника

```
Returns whether or not the camera is moving
```

<a id="sym-483936"></a>

## FMetaHumanEditorViewportClient::SetCurveDataController

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 249 · prototype

```
UE_API void FMetaHumanEditorViewportClient::SetCurveDataController(const TSharedPtr<class FMetaHumanCurveDataController> InCurveDataController)
```

[Разбор связанной реализации](symbols-0484.md#sym-483733)

Комментарий исходника

```
Sets the shape annotation with tracking data to be drawn in the viewport as an overlay
```

<a id="sym-483937"></a>

## FMetaHumanEditorViewportClient::SetTrackerImageSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 252 · prototype

```
UE_API void FMetaHumanEditorViewportClient::SetTrackerImageSize(const FIntPoint & InTrackerImageSize)
```

[Разбор связанной реализации](symbols-0484.md#sym-483734)

Комментарий исходника

```
Sets the size of the tracker image. This is used to place the contour data on screen
```

<a id="sym-483938"></a>

## FMetaHumanEditorViewportClient::SetEditCurvesAndPointsEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 255 · prototype

```
UE_API void FMetaHumanEditorViewportClient::SetEditCurvesAndPointsEnabled(bool bInCanEdit)
```

[Разбор связанной реализации](symbols-0484.md#sym-483735)

Комментарий исходника

```
Sets whether or not points and curves can be edited by means of user interaction
```

<a id="sym-483939"></a>

## FMetaHumanEditorViewportClient::RefreshTrackerImageViewer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 258 · prototype

```
UE_API void FMetaHumanEditorViewportClient::RefreshTrackerImageViewer()
```

[Разбор связанной реализации](symbols-0484.md#sym-483736)

Комментарий исходника

```
Updates the tracker image viewer by resetting its state
```

<a id="sym-483940"></a>

## FMetaHumanEditorViewportClient::ResetABWipePostion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 261 · prototype

```
UE_API void FMetaHumanEditorViewportClient::ResetABWipePostion()
```

[Разбор связанной реализации](symbols-0484.md#sym-483737)

Комментарий исходника

```
Calls a AB wipe reset on SABImage
```

<a id="sym-483941"></a>

## FMetaHumanEditorViewportClient::StoreCameraStateInViewportSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 264 · prototype

```
UE_API void FMetaHumanEditorViewportClient::StoreCameraStateInViewportSettings()
```

[Разбор связанной реализации](symbols-0484.md#sym-483738)

Комментарий исходника

```
Store the camera state in the viewport settings so it can be serialized and restored later
```

<a id="sym-483942"></a>

## FMetaHumanEditorViewportClient::SetABViewMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 267 · prototype

```
UE_API void FMetaHumanEditorViewportClient::SetABViewMode(EABImageViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0484.md#sym-483739)

Комментарий исходника

```
Sets the new active AB view mode
```

<a id="sym-483943"></a>

## FMetaHumanEditorViewportClient::NotifyViewportSettingsChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 270 · prototype

```
UE_API void FMetaHumanEditorViewportClient::NotifyViewportSettingsChanged() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483740)

Комментарий исходника

```
Trigger viewport settings changed delegate to broadcast
```

<a id="sym-483944"></a>

## FMetaHumanEditorViewportClient::IsShowingSingleView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 272 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::IsShowingSingleView() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483741)

<a id="sym-483945"></a>

## FMetaHumanEditorViewportClient::IsShowingDualView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 273 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::IsShowingDualView() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483742)

<a id="sym-483946"></a>

## FMetaHumanEditorViewportClient::IsShowingWipeView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 274 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::IsShowingWipeView() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483743)

<a id="sym-483947"></a>

## FMetaHumanEditorViewportClient::IsShowingViewA

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 276 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::IsShowingViewA() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483744)

<a id="sym-483948"></a>

## FMetaHumanEditorViewportClient::IsShowingViewB

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 277 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::IsShowingViewB() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483745)

<a id="sym-483949"></a>

## FMetaHumanEditorViewportClient::ToggleABViews

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 279 · prototype

```
UE_API void FMetaHumanEditorViewportClient::ToggleABViews()
```

[Разбор связанной реализации](symbols-0484.md#sym-483746)

<a id="sym-483950"></a>

## FMetaHumanEditorViewportClient::ToggleShowCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 280 · prototype

```
UE_API void FMetaHumanEditorViewportClient::ToggleShowCurves(EABImageViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0484.md#sym-483747)

<a id="sym-483951"></a>

## FMetaHumanEditorViewportClient::ToggleShowControlVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 281 · prototype

```
UE_API void FMetaHumanEditorViewportClient::ToggleShowControlVertices(EABImageViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0484.md#sym-483748)

<a id="sym-483952"></a>

## FMetaHumanEditorViewportClient::CanToggleShowCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 283 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::CanToggleShowCurves(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483749)

<a id="sym-483953"></a>

## FMetaHumanEditorViewportClient::CanToggleShowControlVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 284 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::CanToggleShowControlVertices(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483750)

<a id="sym-483954"></a>

## FMetaHumanEditorViewportClient::IsShowingCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 287 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::IsShowingCurves(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483751)

Комментарий исходника

```
Returns the state of the Curves toggle
```

<a id="sym-483955"></a>

## FMetaHumanEditorViewportClient::IsShowingControlVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 290 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::IsShowingControlVertices(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483752)

Комментарий исходника

```
Returns the state of the Control Vertices toggle
```

<a id="sym-483956"></a>

## FMetaHumanEditorViewportClient::ShouldShowCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 293 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::ShouldShowCurves(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483753)

Комментарий исходника

```
Returns whether the viewport allows the rendering of the curves
```

<a id="sym-483957"></a>

## FMetaHumanEditorViewportClient::ShouldShowControlVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 295 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::ShouldShowControlVertices(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483754)

Комментарий исходника

```
Returns whether the viewport allows the rendering of the control points
```

<a id="sym-483958"></a>

## FMetaHumanEditorViewportClient::IsFootageVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 297 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::IsFootageVisible(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483756)

<a id="sym-483959"></a>

## FMetaHumanEditorViewportClient::IsRigVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 299 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::IsRigVisible(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483755)

<a id="sym-483960"></a>

## FMetaHumanEditorViewportClient::IsDepthMeshVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 300 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::IsDepthMeshVisible(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483757)

<a id="sym-483961"></a>

## FMetaHumanEditorViewportClient::IsShowingUndistorted

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 301 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::IsShowingUndistorted(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483758)

<a id="sym-483962"></a>

## FMetaHumanEditorViewportClient::ToggleRigVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 303 · prototype

```
UE_API void FMetaHumanEditorViewportClient::ToggleRigVisibility(EABImageViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0484.md#sym-483759)

<a id="sym-483963"></a>

## FMetaHumanEditorViewportClient::ToggleFootageVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 304 · prototype

```
UE_API void FMetaHumanEditorViewportClient::ToggleFootageVisibility(EABImageViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0484.md#sym-483760)

<a id="sym-483964"></a>

## FMetaHumanEditorViewportClient::ToggleDepthMeshVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 305 · prototype

```
UE_API void FMetaHumanEditorViewportClient::ToggleDepthMeshVisible(EABImageViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0484.md#sym-483761)

<a id="sym-483965"></a>

## FMetaHumanEditorViewportClient::ToggleDistortion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 306 · prototype

```
UE_API void FMetaHumanEditorViewportClient::ToggleDistortion(EABImageViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0484.md#sym-483762)

<a id="sym-483966"></a>

## FMetaHumanEditorViewportClient::CanExecuteAction

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 309 · function

```
bool FMetaHumanEditorViewportClient::CanExecuteAction(EABImageViewMode InViewMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 309–312

```
311 Возвращает true
```

<a id="sym-483967"></a>

## FMetaHumanEditorViewportClient::GetWidgetSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 315 · prototype

```
UE_API FVector2D FMetaHumanEditorViewportClient::GetWidgetSize() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483763)

Комментарий исходника

```
Returns the size of the STrackerImageViewer widget
```

<a id="sym-483968"></a>

## FMetaHumanEditorViewportClient::GetPointPositionOnImage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 318 · prototype

```
UE_API FVector2D FMetaHumanEditorViewportClient::GetPointPositionOnImage(const FVector2D & InScreenPosition) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483764)

Комментарий исходника

```
Returns image coordinates for specified screen position
```

<a id="sym-483969"></a>

## FMetaHumanEditorViewportClient::SetOverlay

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 321 · prototype

```
UE_API void FMetaHumanEditorViewportClient::SetOverlay(const FText & InOverlay) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483765)

Комментарий исходника

```
Set a text overlay in the STrackerImageViewer widget
```

<a id="sym-483970"></a>

## FMetaHumanEditorViewportClient::GetMetaHumanEditorViewport

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 346 · prototype

```
UE_API TSharedRef<class SMetaHumanEditorViewport> FMetaHumanEditorViewportClient::GetMetaHumanEditorViewport() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483766)

Комментарий исходника

```
Returns a reference to the SMetaHumanEditorViewport we are controlling
```

<a id="sym-483971"></a>

## FMetaHumanEditorViewportClient::GetTrackerImageViewer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 349 · prototype

```
UE_API TSharedRef<SMetaHumanOverlayWidget<STrackerImageViewer>> FMetaHumanEditorViewportClient::GetTrackerImageViewer() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483767)

Комментарий исходника

```
Returns the STrackerImage widget we are controlling. The widget lives in SMetaHumanEditorViewport
```

<a id="sym-483972"></a>

## FMetaHumanEditorViewportClient::GetSelectedPrimitiveComponents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 352 · prototype

```
UE_API TArray<class UPrimitiveComponent * > FMetaHumanEditorViewportClient::GetSelectedPrimitiveComponents() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483768)

Комментарий исходника

```
Uses OnGetSelectedPrimitivesComponentsDelegate to determine which components are selected
```

<a id="sym-483973"></a>

## FMetaHumanEditorViewportClient::GetComponentsBoundingBox

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 355 · prototype

```
UE_API FBox FMetaHumanEditorViewportClient::GetComponentsBoundingBox(const TArray<class UPrimitiveComponent * > & InComponents) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483769)

Комментарий исходника

```
Calculates the bounding box of given list of primitive components
```

<a id="sym-483974"></a>

## FMetaHumanEditorViewportClient::GetAllComponentsAndComponentsHiddenForView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 358 · prototype

```
UE_API void FMetaHumanEditorViewportClient::GetAllComponentsAndComponentsHiddenForView(TArray<class UPrimitiveComponent * > & OutAllComponents,TMap<EABImageViewMode,TArray<class UPrimitiveComponent * >> & OutHiddenComponentsForView) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483770)

Комментарий исходника

```
Returns the list of all primitive components in the viewport and a map of which components are marked as hidden for view A and B
```

<a id="sym-483975"></a>

## FMetaHumanEditorViewportClient::IsAnyFootageComponentVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 361 · prototype

```
UE_API bool FMetaHumanEditorViewportClient::IsAnyFootageComponentVisible(const TArray<class UPrimitiveComponent * > & InAllComponents,const TMap<EABImageViewMode,TArray<class UPrimitiveComponent * >> & InHiddenComponentsForView) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483771)

Комментарий исходника

```
Determine if there is any footage components visible in the viewport
```

<a id="sym-483976"></a>

## FMetaHumanEditorViewportClient::UpdateCameraViewportFromFootage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanEditorViewportClient.h, строка 364 · prototype

```
UE_API void FMetaHumanEditorViewportClient::UpdateCameraViewportFromFootage(const TArray<UPrimitiveComponent * > & InAllComponents,bool bInIsAnyFootageComponentVisible,bool bInSetViewpoint)
```

[Разбор связанной реализации](symbols-0484.md#sym-483714)

Комментарий исходника

```
Update the camera viewport size based on the available footage image size
```

<a id="sym-483977"></a>

## FMetaHumanToolkitBase::FMetaHumanToolkitBase

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 32 · prototype

```
UE_API FMetaHumanToolkitBase::FMetaHumanToolkitBase(UAssetEditor * InOwningAssetEditor)
```

[Разбор связанной реализации](symbols-0484.md#sym-483781)

<a id="sym-483978"></a>

## FMetaHumanToolkitBase::~FMetaHumanToolkitBase

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 33 · prototype

```
UE_API FMetaHumanToolkitBase::~FMetaHumanToolkitBase()
```

[Разбор связанной реализации](symbols-0484.md#sym-483782)

<a id="sym-483979"></a>

## FMetaHumanToolkitBase::AddReferencedObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 38 · prototype

```
UE_API void FMetaHumanToolkitBase::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0484.md#sym-483783)

Комментарий исходника

```
~Begin FGCObject interface
```

<a id="sym-483980"></a>

## FMetaHumanToolkitBase::GetReferencerName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 39 · prototype

```
UE_API FString FMetaHumanToolkitBase::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483784)

<a id="sym-483981"></a>

## FMetaHumanToolkitBase::IsPrimaryEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 43 · prototype

```
UE_API bool FMetaHumanToolkitBase::IsPrimaryEditor() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483785)

Комментарий исходника

```
~Begin FBaseAssetToolkit interface
```

<a id="sym-483982"></a>

## FMetaHumanToolkitBase::CreateWidgets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 44 · prototype

```
UE_API void FMetaHumanToolkitBase::CreateWidgets()
```

[Разбор связанной реализации](symbols-0484.md#sym-483786)

<a id="sym-483983"></a>

## FMetaHumanToolkitBase::RegisterTabSpawners

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 45 · prototype

```
UE_API void FMetaHumanToolkitBase::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0484.md#sym-483787)

<a id="sym-483984"></a>

## FMetaHumanToolkitBase::UnregisterTabSpawners

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 46 · prototype

```
UE_API void FMetaHumanToolkitBase::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0484.md#sym-483788)

<a id="sym-483985"></a>

## FMetaHumanToolkitBase::PostInitAssetEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 47 · prototype

```
UE_API void FMetaHumanToolkitBase::PostInitAssetEditor()
```

[Разбор связанной реализации](symbols-0484.md#sym-483789)

<a id="sym-483986"></a>

## FMetaHumanToolkitBase::NotifyPostChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 51 · prototype

```
UE_API void FMetaHumanToolkitBase::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0484.md#sym-483790)

Комментарий исходника

```
~Begin FNotifyHook interface
```

<a id="sym-483987"></a>

## FMetaHumanToolkitBase::PostUndo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 55 · prototype

```
UE_API void FMetaHumanToolkitBase::PostUndo(bool bInSuccess)
```

[Разбор связанной реализации](symbols-0484.md#sym-483791)

Комментарий исходника

```
~Begin FSelfRegisteringEditorUndoClient interface
```

<a id="sym-483988"></a>

## FMetaHumanToolkitBase::PostRedo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 56 · prototype

```
UE_API void FMetaHumanToolkitBase::PostRedo(bool bInSuccess)
```

[Разбор связанной реализации](symbols-0484.md#sym-483792)

<a id="sym-483989"></a>

## FMetaHumanToolkitBase::CreateEditorViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 62 · prototype

```
UE_API TSharedPtr<FEditorViewportClient> FMetaHumanToolkitBase::CreateEditorViewportClient() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483793)

Комментарий исходника

```
~Begin FAssetEditorToolkit interface
```

<a id="sym-483990"></a>

## FMetaHumanToolkitBase::GetViewportDelegate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 63 · prototype

```
UE_API AssetEditorViewportFactoryFunction FMetaHumanToolkitBase::GetViewportDelegate()
```

[Разбор связанной реализации](symbols-0484.md#sym-483794)

<a id="sym-483991"></a>

## FMetaHumanToolkitBase::BindCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 69 · function

```
void FMetaHumanToolkitBase::BindCommands()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-483992"></a>

## FMetaHumanToolkitBase::GetViewportExtraContentWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 72 · prototype

```
UE_API TSharedRef<SWidget> FMetaHumanToolkitBase::GetViewportExtraContentWidget()
```

[Разбор связанной реализации](symbols-0484.md#sym-483809)

Комментарий исходника

```
Override to return a extra widget to be displayed in the bottom of the viewport
```

<a id="sym-483993"></a>

## FMetaHumanToolkitBase::HandleGetViewABMenuContents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 75 · function

```
void FMetaHumanToolkitBase::HandleGetViewABMenuContents(EABImageViewMode InViewMode,class FMenuBuilder & InMenuBuilder)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-483994"></a>

## FMetaHumanToolkitBase::IsTimelineEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 78 · function

```
bool FMetaHumanToolkitBase::IsTimelineEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-483995"></a>

## FMetaHumanToolkitBase::SpawnTab_Sequencer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 83 · prototype

```
UE_API TSharedRef<SDockTab> FMetaHumanToolkitBase::SpawnTab_Sequencer(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-0484.md#sym-483799)

Комментарий исходника

```
Spawns the sequencer tab
```

<a id="sym-483996"></a>

## FMetaHumanToolkitBase::SpawnTab_Viewport

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 85 · prototype

```
UE_API TSharedRef<SDockTab> FMetaHumanToolkitBase::SpawnTab_Viewport(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-0484.md#sym-483796)

<a id="sym-483997"></a>

## FMetaHumanToolkitBase::SpawnTab_Details

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 87 · prototype

```
UE_API TSharedRef<SDockTab> FMetaHumanToolkitBase::SpawnTab_Details(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-0484.md#sym-483797)

<a id="sym-483998"></a>

## FMetaHumanToolkitBase::SpawnTab_PreviewSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 89 · prototype

```
UE_API TSharedRef<SDockTab> FMetaHumanToolkitBase::SpawnTab_PreviewSettings(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-0484.md#sym-483798)

<a id="sym-483999"></a>

## FMetaHumanToolkitBase::GetSequencerPlaybackRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 92 · prototype

```
UE_API TRange<int32> FMetaHumanToolkitBase::GetSequencerPlaybackRange() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483801)

Комментарий исходника

```
Get the current sequencer playback range
```

<a id="sym-484000"></a>

## FMetaHumanToolkitBase::GetCurrentFrameNumber

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 95 · prototype

```
UE_API FFrameNumber FMetaHumanToolkitBase::GetCurrentFrameNumber() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483802)

Комментарий исходника

```
Returns the current frame number in sequencer
```

