# Записи 481001–482000

[По модулям](README.md) · [Предыдущий том](symbols-0481.md) · [Следующий том](symbols-0483.md)

<a id="sym-481001"></a>

## UMetaHumanIdentityFace::GetDeviceDNAToPCAConfig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 500 · prototype

```
UE_API FString UMetaHumanIdentityFace::GetDeviceDNAToPCAConfig(class UCaptureData * InCaptureData) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480600)

Комментарий исходника

```
Get the filename for the device specific DNA to PCA config
```

<a id="sym-481002"></a>

## UMetaHumanIdentityFace::UpdateRigTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 503 · prototype

```
UE_API void UMetaHumanIdentityFace::UpdateRigTransform()
```

[Разбор связанной реализации](symbols-0481.md#sym-480674)

Комментарий исходника

```
Moves rig component to the template mesh position.
```

<a id="sym-481003"></a>

## UMetaHumanIdentityFace::SetConformerCameraParameters

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 505 · prototype

```
UE_API bool UMetaHumanIdentityFace::SetConformerCameraParameters(UMetaHumanIdentityPose * InPose,UE::Wrappers::FMetaHumanConformer & OutConformer) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480691)

<a id="sym-481004"></a>

## UMetaHumanIdentityFace::SetConformerScanInputData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 506 · prototype

```
UE_API bool UMetaHumanIdentityFace::SetConformerScanInputData(const UMetaHumanIdentityPose * InPose,UE::Wrappers::FMetaHumanConformer & OutConformer,bool & bOutInvalidMeshTopology) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480692)

<a id="sym-481005"></a>

## UMetaHumanIdentityFace::SetConformerDepthInputData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 507 · prototype

```
UE_API bool UMetaHumanIdentityFace::SetConformerDepthInputData(const UMetaHumanIdentityPose * InPose,UE::Wrappers::FMetaHumanConformer & OutConformer) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480693)

<a id="sym-481006"></a>

## UMetaHumanIdentityFace::RunMeshConformer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 508 · prototype

```
UE_API EIdentityErrorCode UMetaHumanIdentityFace::RunMeshConformer(UMetaHumanIdentityPose * InPose,UE::Wrappers::FMetaHumanConformer & OutConformer)
```

[Разбор связанной реализации](symbols-0481.md#sym-480695)

<a id="sym-481007"></a>

## UMetaHumanIdentityFace::WriteConformalVerticesToFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 510 · prototype

```
UE_API void UMetaHumanIdentityFace::WriteConformalVerticesToFile(const FString & InNameSuffix=TEXT ("")) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480696)

<a id="sym-481008"></a>

## UMetaHumanIdentityFace::WriteTargetMeshToFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 511 · prototype

```
UE_API void UMetaHumanIdentityFace::WriteTargetMeshToFile(class UStaticMesh * InTargetMesh,const FString & InNameSuffix=TEXT ("")) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480698)

<a id="sym-481009"></a>

## UMetaHumanIdentityFace::GetPluginContentDir

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 513 · prototype

```
UE_API FString UMetaHumanIdentityFace::GetPluginContentDir() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480699)

<a id="sym-481010"></a>

## UMetaHumanIdentityFace::GetFrameNameForConforming

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 516 · prototype

```
UE_API FString UMetaHumanIdentityFace::GetFrameNameForConforming(class UMetaHumanIdentityPromotedFrame * InPromotedFrame,int32 InFrameIndex) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480700)

Комментарий исходника

```
Returns a name for a promoted frame suitable to be used with the conforming API
```

<a id="sym-481011"></a>

## UMetaHumanIdentityFace::CombineFrameNameAndCameraViewName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 519 · function

```
FString UMetaHumanIdentityFace::CombineFrameNameAndCameraViewName(const FString & InFrameName,const FString & InCameraViewName)
```

AST · строки 519–522

```
521 Возвращает FString::Format(TEXT("{0}_{1}"), { InFrameName, InCameraViewName })
```

<a id="sym-481012"></a>

## UMetaHumanIdentityFace::SaveDebuggingData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 524 · prototype

```
UE_API bool UMetaHumanIdentityFace::SaveDebuggingData(UMetaHumanIdentityPose * InPose,UE::Wrappers::FMetaHumanConformer & OutConformer,const FString & InAssetSavedFolder) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480694)

<a id="sym-481013"></a>

## UMetaHumanIdentityFace::UpdateSourceData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 530 · prototype

```
UE_API void UMetaHumanIdentityFace::UpdateSourceData(class USkeletalMesh * SkelMesh,class IDNAReader * DNAReader,class FDNAToSkelMeshMap * DNAToSkelMeshMap)
```

[Разбор связанной реализации](symbols-0481.md#sym-480648)

Комментарий исходника

```
Updates ImportData structs for SkeletalMesh to preserve the mesh
```

<a id="sym-481014"></a>

## UMetaHumanIdentityFace::SetHeadAlignmentForPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 533 · prototype

```
UE_API void UMetaHumanIdentityFace::SetHeadAlignmentForPose(class UMetaHumanIdentityPose * InPose,TConstArrayView<FMatrix44f> InStackedTransforms,TConstArrayView<float> InStackedScales)
```

[Разбор связанной реализации](symbols-0481.md#sym-480650)

Комментарий исходника

```
Sets the head alignments for the given pose
```

<a id="sym-481015"></a>

## UMetaHumanIdentityFace::UpdateCaptureDataConfigName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 536 · prototype

```
UE_API void UMetaHumanIdentityFace::UpdateCaptureDataConfigName()
```

[Разбор связанной реализации](symbols-0481.md#sym-480651)

Комментарий исходника

```
Updates the capture data config name in each pose
```

<a id="sym-481016"></a>

## UMetaHumanIdentityFace::GetCalibrations

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 539 · prototype

```
UE_API TArray<FCameraCalibration> UMetaHumanIdentityFace::GetCalibrations(UMetaHumanIdentityPose * InPose) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480690)

Комментарий исходника

```
Get the camera calibrations associated with the provided pose
```

<a id="sym-481017"></a>

## UMetaHumanIdentityFace::GetCalibrations

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 542 · prototype

```
UE_API TArray<FCameraCalibration> UMetaHumanIdentityFace::GetCalibrations(UMetaHumanIdentityPose * InPose,class UMetaHumanIdentityPromotedFrame * InPromotedFrame,int32 InFrameIndex) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480688)

Комментарий исходника

```
Get the calibration(s) for the supplied promoted frame and frame index
```

<a id="sym-481018"></a>

## UMetaHumanIdentityBody::UMetaHumanIdentityBody

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 556 · prototype

```
UE_API UMetaHumanIdentityBody::UMetaHumanIdentityBody()
```

[Разбор связанной реализации](symbols-0481.md#sym-480701)

<a id="sym-481019"></a>

## UMetaHumanIdentityBody::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 559 · function

```
void UMetaHumanIdentityBody::Initialize()
```

AST · строки 559–559

```
559 Пустое тело функции.
```

<a id="sym-481020"></a>

## UMetaHumanIdentityBody::GetPartName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 560 · prototype

```
UE_API FText UMetaHumanIdentityBody::GetPartName() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480702)

<a id="sym-481021"></a>

## UMetaHumanIdentityBody::GetPartDescription

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 561 · prototype

```
UE_API FText UMetaHumanIdentityBody::GetPartDescription() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480703)

<a id="sym-481022"></a>

## UMetaHumanIdentityBody::GetPartIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 562 · prototype

```
UE_API FSlateIcon UMetaHumanIdentityBody::GetPartIcon(const FName & InPropertyName=NAME_None) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480704)

<a id="sym-481023"></a>

## UMetaHumanIdentityBody::GetPartTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 563 · prototype

```
UE_API FText UMetaHumanIdentityBody::GetPartTooltip(const FName & InPropertyName=NAME_None) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480705)

<a id="sym-481024"></a>

## UMetaHumanIdentityBody::DiagnosticsIndicatesProcessingIssue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 564 · prototype

```
UE_API bool UMetaHumanIdentityBody::DiagnosticsIndicatesProcessingIssue(FText & OutDiagnosticsWarningMessage) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480706)

<a id="sym-481025"></a>

## UMetaHumanIdentityBody::PostTransacted

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 567 · prototype

```
UE_API void UMetaHumanIdentityBody::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0481.md#sym-480593)

<a id="sym-481026"></a>

## UMetaHumanIdentityHands::UMetaHumanIdentityHands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 591 · prototype

```
UE_API UMetaHumanIdentityHands::UMetaHumanIdentityHands()
```

[Разбор связанной реализации](symbols-0481.md#sym-480707)

<a id="sym-481027"></a>

## UMetaHumanIdentityHands::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 594 · function

```
void UMetaHumanIdentityHands::Initialize()
```

AST · строки 594–594

```
594 Пустое тело функции.
```

<a id="sym-481028"></a>

## UMetaHumanIdentityHands::GetPartName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 595 · prototype

```
UE_API FText UMetaHumanIdentityHands::GetPartName() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480708)

<a id="sym-481029"></a>

## UMetaHumanIdentityHands::GetPartDescription

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 596 · prototype

```
UE_API FText UMetaHumanIdentityHands::GetPartDescription() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480709)

<a id="sym-481030"></a>

## UMetaHumanIdentityHands::GetPartIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 597 · prototype

```
UE_API FSlateIcon UMetaHumanIdentityHands::GetPartIcon(const FName & InPropertyName=NAME_None) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480710)

<a id="sym-481031"></a>

## UMetaHumanIdentityHands::GetPartTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 598 · prototype

```
UE_API FText UMetaHumanIdentityHands::GetPartTooltip(const FName & InPropertyName=NAME_None) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480711)

<a id="sym-481032"></a>

## UMetaHumanIdentityHands::DiagnosticsIndicatesProcessingIssue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 599 · prototype

```
UE_API bool UMetaHumanIdentityHands::DiagnosticsIndicatesProcessingIssue(FText & OutDiagnosticsWarningMessage) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480712)

<a id="sym-481033"></a>

## UMetaHumanIdentityOutfit::UMetaHumanIdentityOutfit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 613 · prototype

```
UE_API UMetaHumanIdentityOutfit::UMetaHumanIdentityOutfit()
```

[Разбор связанной реализации](symbols-0481.md#sym-480713)

<a id="sym-481034"></a>

## UMetaHumanIdentityOutfit::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 616 · function

```
void UMetaHumanIdentityOutfit::Initialize()
```

AST · строки 616–616

```
616 Пустое тело функции.
```

<a id="sym-481035"></a>

## UMetaHumanIdentityOutfit::GetPartName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 617 · prototype

```
UE_API FText UMetaHumanIdentityOutfit::GetPartName() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480714)

<a id="sym-481036"></a>

## UMetaHumanIdentityOutfit::GetPartDescription

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 618 · prototype

```
UE_API FText UMetaHumanIdentityOutfit::GetPartDescription() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480715)

<a id="sym-481037"></a>

## UMetaHumanIdentityOutfit::GetPartIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 619 · prototype

```
UE_API FSlateIcon UMetaHumanIdentityOutfit::GetPartIcon(const FName & InPropertyName=NAME_None) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480716)

<a id="sym-481038"></a>

## UMetaHumanIdentityOutfit::GetPartTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 620 · prototype

```
UE_API FText UMetaHumanIdentityOutfit::GetPartTooltip(const FName & InPropertyName=NAME_None) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480717)

<a id="sym-481039"></a>

## UMetaHumanIdentityOutfit::DiagnosticsIndicatesProcessingIssue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 621 · prototype

```
UE_API bool UMetaHumanIdentityOutfit::DiagnosticsIndicatesProcessingIssue(FText & OutDiagnosticsWarningMessage) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480718)

<a id="sym-481040"></a>

## UMetaHumanIdentityProp::UMetaHumanIdentityProp

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 634 · prototype

```
UE_API UMetaHumanIdentityProp::UMetaHumanIdentityProp()
```

[Разбор связанной реализации](symbols-0481.md#sym-480719)

<a id="sym-481041"></a>

## UMetaHumanIdentityProp::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 637 · function

```
void UMetaHumanIdentityProp::Initialize()
```

AST · строки 637–637

```
637 Пустое тело функции.
```

<a id="sym-481042"></a>

## UMetaHumanIdentityProp::GetPartName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 638 · prototype

```
UE_API FText UMetaHumanIdentityProp::GetPartName() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480720)

<a id="sym-481043"></a>

## UMetaHumanIdentityProp::GetPartDescription

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 639 · prototype

```
UE_API FText UMetaHumanIdentityProp::GetPartDescription() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480721)

<a id="sym-481044"></a>

## UMetaHumanIdentityProp::GetPartIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 640 · prototype

```
UE_API FSlateIcon UMetaHumanIdentityProp::GetPartIcon(const FName & InPropertyName=NAME_None) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480722)

<a id="sym-481045"></a>

## UMetaHumanIdentityProp::GetPartTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 641 · prototype

```
UE_API FText UMetaHumanIdentityProp::GetPartTooltip(const FName & InPropertyName=NAME_None) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480723)

<a id="sym-481046"></a>

## UMetaHumanIdentityProp::DiagnosticsIndicatesProcessingIssue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 642 · prototype

```
UE_API bool UMetaHumanIdentityProp::DiagnosticsIndicatesProcessingIssue(FText & OutDiagnosticsWarningMessage) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480724)

<a id="sym-481047"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 29 · prototype

```
ENUM_RANGE_BY_COUNT(EIdentityPoseType,EIdentityPoseType::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-481048"></a>

## UMetaHumanIdentityPose::PoseTypeAsString

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 45 · prototype

```
UE_API FString UMetaHumanIdentityPose::PoseTypeAsString(EIdentityPoseType InPoseType)
```

[Разбор связанной реализации](symbols-0481.md#sym-480726)

Комментарий исходника

```
Utility function to convert the EIdentityPoseType to a FString
```

<a id="sym-481049"></a>

## UMetaHumanIdentityPose::UMetaHumanIdentityPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 47 · prototype

```
UE_API UMetaHumanIdentityPose::UMetaHumanIdentityPose()
```

[Разбор связанной реализации](symbols-0481.md#sym-480727)

<a id="sym-481050"></a>

## UMetaHumanIdentityPose::GetPoseIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 50 · prototype

```
UE_API FSlateIcon UMetaHumanIdentityPose::GetPoseIcon() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480729)

Комментарий исходника

```
Returns an icon that represents this pose
```

<a id="sym-481051"></a>

## UMetaHumanIdentityPose::GetPoseTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 53 · prototype

```
UE_API FText UMetaHumanIdentityPose::GetPoseTooltip() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480730)

Комментарий исходника

```
Returns an tooltip for this pose
```

<a id="sym-481052"></a>

## UMetaHumanIdentityPose::SetCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 56 · prototype

```
UE_API void UMetaHumanIdentityPose::SetCaptureData(class UCaptureData * InCaptureData)
```

[Разбор связанной реализации](symbols-0481.md#sym-480731)

<a id="sym-481053"></a>

## UMetaHumanIdentityPose::GetCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 59 · prototype

```
UE_API class UCaptureData * UMetaHumanIdentityPose::GetCaptureData() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480732)

<a id="sym-481054"></a>

## UMetaHumanIdentityPose::IsCaptureDataValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 63 · prototype

```
UE_API bool UMetaHumanIdentityPose::IsCaptureDataValid() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480733)

Комментарий исходника

```
Returns true if the capture is initialized
```

<a id="sym-481055"></a>

## UMetaHumanIdentityPose::AddNewPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 74 · prototype

```
UE_API UMetaHumanIdentityPromotedFrame * UMetaHumanIdentityPose::AddNewPromotedFrame(int32 & OutPromotedFrameIndex)
```

[Разбор связанной реализации](symbols-0481.md#sym-480734)

Комментарий исходника

```
@brief Creates a new promoted frame suitable for this pose.
The type of the promoted frame will be based on PromotedFrameClass.
It also sets the default tracker for the frame to be the same as DefaultTracker.

@param OutPromotedFrameIndex The index of the newly created promoted frame in the internal array
@return A new UMetaHumanIdentityPromotedFrame based on PromotedFrameClass
```

<a id="sym-481056"></a>

## UMetaHumanIdentityPose::RemovePromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 78 · prototype

```
UE_API void UMetaHumanIdentityPose::RemovePromotedFrame(UMetaHumanIdentityPromotedFrame * InPromotedFrame)
```

[Разбор связанной реализации](symbols-0481.md#sym-480735)

Комментарий исходника

```
Removes the given promoted frame from this pose
```

<a id="sym-481057"></a>

## UMetaHumanIdentityPose::OnCaptureDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 80 · function

```
FOnCaptureDataChanged & UMetaHumanIdentityPose::OnCaptureDataChanged()
```

Границы Ctags · строки 80–83

```
82 Возвращает OnCaptureDataChangedDelegate
```

<a id="sym-481058"></a>

## UMetaHumanIdentityPose::IsDefaultTrackerValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 86 · prototype

```
UE_API bool UMetaHumanIdentityPose::IsDefaultTrackerValid() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480736)

Комментарий исходника

```
Returns true iff the default tracker is a valid object that is ready to track
```

<a id="sym-481059"></a>

## UMetaHumanIdentityPose::GetAllPromotedFramesWithValidContourData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 89 · prototype

```
UE_API TArray<class UMetaHumanIdentityPromotedFrame * > UMetaHumanIdentityPose::GetAllPromotedFramesWithValidContourData() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480737)

Комментарий исходника

```
Returns all Promoted Frames that contain contour data
```

<a id="sym-481060"></a>

## UMetaHumanIdentityPose::GetValidContourDataFramesFrontFirst

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 92 · prototype

```
UE_API TArray<class UMetaHumanIdentityPromotedFrame * > UMetaHumanIdentityPose::GetValidContourDataFramesFrontFirst() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480738)

Комментарий исходника

```
If front view is set, returns promoted frames with valid contours with front view as first entry
```

<a id="sym-481061"></a>

## UMetaHumanIdentityPose::GetFrontalViewPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 95 · prototype

```
UE_API UMetaHumanIdentityPromotedFrame * UMetaHumanIdentityPose::GetFrontalViewPromotedFrame() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480739)

Комментарий исходника

```
Returns the promoted frame tagged as front view
```

<a id="sym-481062"></a>

## UMetaHumanIdentityPose::GetHeadAlignment

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 98 · prototype

```
UE_API const FTransform & UMetaHumanIdentityPose::GetHeadAlignment(int32 InFrameIndex=0)
```

[Разбор связанной реализации](symbols-0481.md#sym-480740)

Комментарий исходника

```
Returns the head alignment transform for a given promoted frame
```

<a id="sym-481063"></a>

## UMetaHumanIdentityPose::SetHeadAlignment

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 104 · prototype

```
UE_API void UMetaHumanIdentityPose::SetHeadAlignment(const FTransform & InTransform,int32 InFrameIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0481.md#sym-480741)

Комментарий исходника

```
Sets the head alignment transform for a promoted frame.
If InFrameIndex is not specified, sets the same transform to all promoted frames
```

<a id="sym-481064"></a>

## UMetaHumanIdentityPose::LoadDefaultTracker

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 108 · prototype

```
UE_API void UMetaHumanIdentityPose::LoadDefaultTracker()
```

[Разбор связанной реализации](symbols-0481.md#sym-480742)

Комментарий исходника

```
Sets the default tracker based on the PoseType. Only changes it DefaultTracker is not currently set
```

<a id="sym-481065"></a>

## UMetaHumanIdentityPose::UpdateCaptureDataSceneComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 111 · prototype

```
UE_API void UMetaHumanIdentityPose::UpdateCaptureDataSceneComponent()
```

[Разбор связанной реализации](symbols-0481.md#sym-480743)

Комментарий исходника

```
Adds or destroys the capture data scene component depending if it has valid capture data
```

<a id="sym-481066"></a>

## UMetaHumanIdentityPose::UpdateCaptureDataConfigName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 114 · prototype

```
UE_API void UMetaHumanIdentityPose::UpdateCaptureDataConfigName()
```

[Разбор связанной реализации](symbols-0481.md#sym-480755)

Комментарий исходника

```
Update the capture data config name
```

<a id="sym-481067"></a>

## UMetaHumanIdentityPose::PostLoad

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 121 · prototype

```
UE_API void UMetaHumanIdentityPose::PostLoad()
```

[Разбор связанной реализации](symbols-0481.md#sym-480744)

Комментарий исходника

```
UObject Interface
```

<a id="sym-481068"></a>

## UMetaHumanIdentityPose::PostInitProperties

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 122 · prototype

```
UE_API void UMetaHumanIdentityPose::PostInitProperties()
```

[Разбор связанной реализации](symbols-0481.md#sym-480728)

<a id="sym-481069"></a>

## UMetaHumanIdentityPose::PreEditChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 125 · prototype

```
UE_API void UMetaHumanIdentityPose::PreEditChange(FEditPropertyChain & InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0481.md#sym-480745)

<a id="sym-481070"></a>

## UMetaHumanIdentityPose::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 126 · prototype

```
UE_API void UMetaHumanIdentityPose::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0481.md#sym-480746)

<a id="sym-481071"></a>

## UMetaHumanIdentityPose::PostTransacted

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 127 · prototype

```
UE_API void UMetaHumanIdentityPose::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0481.md#sym-480747)

<a id="sym-481072"></a>

## UMetaHumanIdentityPose::NotifyCaptureDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 171 · prototype

```
UE_API void UMetaHumanIdentityPose::NotifyCaptureDataChanged(bool bInResetRanges)
```

[Разбор связанной реализации](symbols-0481.md#sym-480748)

<a id="sym-481073"></a>

## UMetaHumanIdentityPose::NotifyPoseTransformChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 172 · prototype

```
UE_API void UMetaHumanIdentityPose::NotifyPoseTransformChanged()
```

[Разбор связанной реализации](symbols-0481.md#sym-480749)

<a id="sym-481074"></a>

## UMetaHumanIdentityPose::HandleCaptureDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 174 · prototype

```
UE_API void UMetaHumanIdentityPose::HandleCaptureDataChanged(bool bInResetRanges)
```

[Разбор связанной реализации](symbols-0481.md#sym-480750)

<a id="sym-481075"></a>

## UMetaHumanIdentityPose::HandleCaptureDataSceneComponentTransformChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 175 · prototype

```
UE_API void UMetaHumanIdentityPose::HandleCaptureDataSceneComponentTransformChanged()
```

[Разбор связанной реализации](symbols-0481.md#sym-480751)

<a id="sym-481076"></a>

## UMetaHumanIdentityPose::RegisterCaptureDataInternalsChangedDelegate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 177 · prototype

```
UE_API void UMetaHumanIdentityPose::RegisterCaptureDataInternalsChangedDelegate()
```

[Разбор связанной реализации](symbols-0481.md#sym-480752)

<a id="sym-481077"></a>

## UMetaHumanIdentityPose::RegisterCaptureDataSceneComponentTransformChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 178 · prototype

```
UE_API void UMetaHumanIdentityPose::RegisterCaptureDataSceneComponentTransformChanged()
```

[Разбор связанной реализации](symbols-0481.md#sym-480753)

<a id="sym-481078"></a>

## UMetaHumanIdentityPose::UpdateRateMatchingDropFrames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 180 · prototype

```
UE_API void UMetaHumanIdentityPose::UpdateRateMatchingDropFrames()
```

[Разбор связанной реализации](symbols-0481.md#sym-480756)

<a id="sym-481079"></a>

## UMetaHumanIdentityPose::GetIsFrameValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 226 · prototype

```
UE_API ECurrentFrameValid UMetaHumanIdentityPose::GetIsFrameValid(int32 InFrameNumber) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480759)

<a id="sym-481080"></a>

## UMetaHumanIdentityPose::GetIsFrameValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 227 · prototype

```
UE_API ECurrentFrameValid UMetaHumanIdentityPose::GetIsFrameValid(int32 InFrameNumber,const TRange<FFrameNumber> & InProcessingFrameRange,const TMap<TWeakObjectPtr<UObject>,TRange<FFrameNumber>> & InMediaFrameRanges) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480757)

<a id="sym-481081"></a>

## UMetaHumanIdentityPose::GetRateMatchingExcludedFrameRanges

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPose.h, строка 229 · prototype

```
UE_API TArray<FFrameRange> UMetaHumanIdentityPose::GetRateMatchingExcludedFrameRanges() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480758)

<a id="sym-481082"></a>

## UMetaHumanIdentityPromotedFrame::UMetaHumanIdentityPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 28 · prototype

```
UE_API UMetaHumanIdentityPromotedFrame::UMetaHumanIdentityPromotedFrame()
```

[Разбор связанной реализации](symbols-0481.md#sym-480760)

<a id="sym-481083"></a>

## UMetaHumanIdentityPromotedFrame::PostLoad

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 33 · prototype

```
UE_API void UMetaHumanIdentityPromotedFrame::PostLoad()
```

[Разбор связанной реализации](symbols-0481.md#sym-480761)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-481084"></a>

## UMetaHumanIdentityPromotedFrame::InitializeMarkersFromParsedConfig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 37 · prototype

```
UE_API void UMetaHumanIdentityPromotedFrame::InitializeMarkersFromParsedConfig(const FFrameTrackingContourData & InContourData,const FString & InConfigVersion)
```

[Разбор связанной реализации](symbols-0481.md#sym-480762)

Комментарий исходника

```
Initialize the contour data for this frame with curves, specified in the config
```

<a id="sym-481085"></a>

## UMetaHumanIdentityPromotedFrame::UpdateContourDataFromFrameTrackingContours

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 40 · prototype

```
UE_API void UMetaHumanIdentityPromotedFrame::UpdateContourDataFromFrameTrackingContours(const FFrameTrackingContourData & InContourData,bool bUpdateCurveStates=false) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480763)

Комментарий исходника

```
Updates the ContourData for curves initialized from the config. Bool controls if visibility and "curveModified" status should be updated
```

<a id="sym-481086"></a>

## UMetaHumanIdentityPromotedFrame::UpdateContourDataForIndividualCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 43 · prototype

```
UE_API void UMetaHumanIdentityPromotedFrame::UpdateContourDataForIndividualCurves(const FFrameTrackingContourData & InContourData) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480764)

Комментарий исходника

```
Updates the individual curves in contour data
```

<a id="sym-481087"></a>

## UMetaHumanIdentityPromotedFrame::AreActiveCurvesValidForConforming

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 46 · prototype

```
UE_API bool UMetaHumanIdentityPromotedFrame::AreActiveCurvesValidForConforming(const FBox2D & InTexCanvas) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480766)

Комментарий исходника

```
Returns true if all active curves are inside the viewport
```

<a id="sym-481088"></a>

## UMetaHumanIdentityPromotedFrame::GetFrameTrackingContourData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 48 · prototype

```
UE_API const FFrameTrackingContourData * UMetaHumanIdentityPromotedFrame::GetFrameTrackingContourData() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480768)

<a id="sym-481089"></a>

## UMetaHumanIdentityPromotedFrame::GetCurveDataController

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 51 · prototype

```
UE_API TSharedPtr<class FMetaHumanCurveDataController> UMetaHumanIdentityPromotedFrame::GetCurveDataController() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480769)

Комментарий исходника

```
Return the Curve Data Controller for this frame
```

<a id="sym-481090"></a>

## UMetaHumanIdentityPromotedFrame::FrameContoursContainActiveData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 55 · prototype

```
UE_API bool UMetaHumanIdentityPromotedFrame::FrameContoursContainActiveData() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480765)

Комментарий исходника

```
Returns true if ContourData in ShapeAnnotation contains any curves that are active
```

<a id="sym-481091"></a>

## UMetaHumanIdentityPromotedFrame::CanTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 59 · prototype

```
UE_API bool UMetaHumanIdentityPromotedFrame::CanTrack() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480770)

Комментарий исходника

```
Returns true if this Promoted Frame has all the required information to track
```

<a id="sym-481092"></a>

## UMetaHumanIdentityPromotedFrame::IsTrackingOnChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 62 · prototype

```
UE_API bool UMetaHumanIdentityPromotedFrame::IsTrackingOnChange() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480771)

<a id="sym-481093"></a>

## UMetaHumanIdentityPromotedFrame::IsTrackingManually

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 65 · prototype

```
UE_API bool UMetaHumanIdentityPromotedFrame::IsTrackingManually() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480772)

<a id="sym-481094"></a>

## UMetaHumanIdentityPromotedFrame::IsNavigationLocked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 68 · prototype

```
UE_API bool UMetaHumanIdentityPromotedFrame::IsNavigationLocked() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480773)

<a id="sym-481095"></a>

## UMetaHumanIdentityPromotedFrame::SetNavigationLocked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 71 · prototype

```
UE_API void UMetaHumanIdentityPromotedFrame::SetNavigationLocked(bool bIsLocked)
```

[Разбор связанной реализации](symbols-0481.md#sym-480774)

<a id="sym-481096"></a>

## UMetaHumanIdentityPromotedFrame::ToggleNavigationLocked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 74 · prototype

```
UE_API void UMetaHumanIdentityPromotedFrame::ToggleNavigationLocked()
```

[Разбор связанной реализации](symbols-0481.md#sym-480775)

<a id="sym-481097"></a>

## UMetaHumanIdentityPromotedFrame::DiagnosticsIndicatesProcessingIssue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 79 · prototype

```
UE_API bool UMetaHumanIdentityPromotedFrame::DiagnosticsIndicatesProcessingIssue(float InMinimumDepthMapFaceCoverage,float InMinimumDepthMapFaceWidth,FText & OutDiagnosticsWarningMessage) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480767)

Комментарий исходника

```
Returns true if the diagnostics associated with the promoted frame indicate a potential issue, and returns a warning message if so. Note that the thresholds
supplied for checking whether an issue exists are properties of UMetaHumanIdentityFace and can be obtained from there
```

<a id="sym-481098"></a>

## UMetaHumanIdentityCameraFrame::UMetaHumanIdentityCameraFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 141 · prototype

```
UE_API UMetaHumanIdentityCameraFrame::UMetaHumanIdentityCameraFrame()
```

[Разбор связанной реализации](symbols-0481.md#sym-480776)

<a id="sym-481099"></a>

## UMetaHumanIdentityCameraFrame::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 145 · prototype

```
UE_API void UMetaHumanIdentityCameraFrame::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0481.md#sym-480777)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-481100"></a>

## UMetaHumanIdentityCameraFrame::GetCameraTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 151 · prototype

```
UE_API FTransform UMetaHumanIdentityCameraFrame::GetCameraTransform() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480778)

Комментарий исходника

```
Returns the viewport transform as a FTransform object
```

<a id="sym-481101"></a>

## UMetaHumanIdentityCameraFrame::OnCameraTransformChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 153 · function

```
FSimpleDelegate & UMetaHumanIdentityCameraFrame::OnCameraTransformChanged()
```

Границы Ctags · строки 153–156

```
155 Возвращает OnCameraTransformChangedDelegate
```

<a id="sym-481102"></a>

## UMetaHumanIdentityCameraFrame::GetMinimalViewInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityPromotedFrames.h, строка 159 · prototype

```
UE_API FMinimalViewInfo UMetaHumanIdentityCameraFrame::GetMinimalViewInfo() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480779)

Комментарий исходника

```
Returns the minimal view info for this camera frame
```

<a id="sym-481103"></a>

## FMetaHumanIdentityStyle::Get

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityStyle.h, строка 13 · prototype

```
UE_API FMetaHumanIdentityStyle & FMetaHumanIdentityStyle::Get()
```

[Разбор связанной реализации](symbols-0481.md#sym-480783)

<a id="sym-481104"></a>

## FMetaHumanIdentityStyle::Register

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityStyle.h, строка 15 · prototype

```
UE_API void FMetaHumanIdentityStyle::Register()
```

[Разбор связанной реализации](symbols-0481.md#sym-480781)

<a id="sym-481105"></a>

## FMetaHumanIdentityStyle::Unregister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityStyle.h, строка 16 · prototype

```
UE_API void FMetaHumanIdentityStyle::Unregister()
```

[Разбор связанной реализации](symbols-0481.md#sym-480782)

<a id="sym-481106"></a>

## FMetaHumanIdentityStyle::FMetaHumanIdentityStyle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityStyle.h, строка 19 · prototype

```
UE_API FMetaHumanIdentityStyle::FMetaHumanIdentityStyle()
```

[Разбор связанной реализации](symbols-0481.md#sym-480780)

<a id="sym-481107"></a>

## FMetaHumanIdentityABViewportState::FMetaHumanIdentityABViewportState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityViewportSettings.h, строка 23 · function

```
FMetaHumanIdentityABViewportState::FMetaHumanIdentityABViewportState()
```

AST · строки 23–26

```
24 Инициализирует — : bShowCurrentPose(true) , bShowTemplateMesh(false)
26 Пустое тело функции.
```

<a id="sym-481108"></a>

## UMetaHumanIdentityViewportSettings::UMetaHumanIdentityViewportSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityViewportSettings.h, строка 69 · prototype

```
UE_API UMetaHumanIdentityViewportSettings::UMetaHumanIdentityViewportSettings()
```

[Разбор связанной реализации](symbols-0481.md#sym-480784)

<a id="sym-481109"></a>

## UMetaHumanIdentityViewportSettings::ToggleCurrentPoseVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityViewportSettings.h, строка 72 · prototype

```
UE_API void UMetaHumanIdentityViewportSettings::ToggleCurrentPoseVisibility(EABImageViewMode InView)
```

[Разбор связанной реализации](symbols-0481.md#sym-480785)

<a id="sym-481110"></a>

## UMetaHumanIdentityViewportSettings::IsCurrentPoseVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityViewportSettings.h, строка 75 · prototype

```
UE_API bool UMetaHumanIdentityViewportSettings::IsCurrentPoseVisible(EABImageViewMode InView) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480786)

<a id="sym-481111"></a>

## UMetaHumanIdentityViewportSettings::ToggleTemplateMeshVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityViewportSettings.h, строка 78 · prototype

```
UE_API void UMetaHumanIdentityViewportSettings::ToggleTemplateMeshVisibility(EABImageViewMode InView)
```

[Разбор связанной реализации](symbols-0481.md#sym-480787)

<a id="sym-481112"></a>

## UMetaHumanIdentityViewportSettings::IsTemplateMeshVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityViewportSettings.h, строка 81 · prototype

```
UE_API bool UMetaHumanIdentityViewportSettings::IsTemplateMeshVisible(EABImageViewMode InView) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480788)

<a id="sym-481113"></a>

## UMetaHumanIdentityViewportSettings::SetSelectedPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityViewportSettings.h, строка 84 · prototype

```
UE_API void UMetaHumanIdentityViewportSettings::SetSelectedPromotedFrame(EIdentityPoseType InPoseType,int32 InPromotedFrameIndex)
```

[Разбор связанной реализации](symbols-0481.md#sym-480789)

<a id="sym-481114"></a>

## UMetaHumanIdentityViewportSettings::GetSelectedPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityViewportSettings.h, строка 87 · prototype

```
UE_API int32 UMetaHumanIdentityViewportSettings::GetSelectedPromotedFrame(EIdentityPoseType InPoseType) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480790)

<a id="sym-481115"></a>

## UMetaHumanIdentityViewportSettings::SetFrameTimeForPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityViewportSettings.h, строка 90 · prototype

```
UE_API void UMetaHumanIdentityViewportSettings::SetFrameTimeForPose(EIdentityPoseType InPoseType,const FFrameTime & InFrameTime)
```

[Разбор связанной реализации](symbols-0481.md#sym-480791)

<a id="sym-481116"></a>

## UMetaHumanIdentityViewportSettings::GetFrameTimeForPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityViewportSettings.h, строка 93 · prototype

```
UE_API FFrameTime UMetaHumanIdentityViewportSettings::GetFrameTimeForPose(EIdentityPoseType InPoseType) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480792)

<a id="sym-481117"></a>

## FPredictiveSolversWorker::FPredictiveSolversWorker

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 46 · prototype

```
FPredictiveSolversWorker::FPredictiveSolversWorker(bool bInIsAsync,const FPredictiveSolversTaskConfig & InConfig,SolverProgressFunc InOnProgress,SolverCompletedFunc InOnCompleted,std::atomic<bool> & bInIsCancelled,std::atomic<float> & InProgress)
```

[Разбор связанной реализации](symbols-0481.md#sym-480793)

<a id="sym-481118"></a>

## FPredictiveSolversWorker::GetStatId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 48 · function

```
TStatId FPredictiveSolversWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FPredictiveSolversWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FPredictiveSolversWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-481119"></a>

## FPredictiveSolversWorker::DoWork

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 53 · prototype

```
void FPredictiveSolversWorker::DoWork()
```

[Разбор связанной реализации](symbols-0481.md#sym-480794)

<a id="sym-481120"></a>

## FPredictiveSolversWorker::RunTraining

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 57 · prototype

```
void FPredictiveSolversWorker::RunTraining()
```

[Разбор связанной реализации](symbols-0481.md#sym-480795)

<a id="sym-481121"></a>

## DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 70 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPredictiveSolversCompleted,const FPredictiveSolversResult &)
```

Явное объявление · строки 70–70

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPredictiveSolversCompleted,const FPredictiveSolversResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-481122"></a>

## DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 71 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPredictiveSolversProgress,float)
```

Явное объявление · строки 71–71

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPredictiveSolversProgress,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-481123"></a>

## FPredictiveSolversTask::FPredictiveSolversTask

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 79 · prototype

```
UE_API FPredictiveSolversTask::FPredictiveSolversTask(const FPredictiveSolversTaskConfig & InConfig)
```

[Разбор связанной реализации](symbols-0481.md#sym-480796)

<a id="sym-481124"></a>

## FPredictiveSolversTask::StartSync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 81 · prototype

```
UE_API FPredictiveSolversResult FPredictiveSolversTask::StartSync()
```

[Разбор связанной реализации](symbols-0481.md#sym-480797)

<a id="sym-481125"></a>

## FPredictiveSolversTask::StartAsync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 82 · prototype

```
UE_API void FPredictiveSolversTask::StartAsync()
```

[Разбор связанной реализации](symbols-0481.md#sym-480799)

<a id="sym-481126"></a>

## FPredictiveSolversTask::OnCompletedCallback

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 85 · prototype

```
UE_API FOnPredictiveSolversCompleted & FPredictiveSolversTask::OnCompletedCallback()
```

[Разбор связанной реализации](symbols-0481.md#sym-480802)

Комментарий исходника

```
Only triggered when task is executed asynchronously
```

<a id="sym-481127"></a>

## FPredictiveSolversTask::OnProgressCallback

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 86 · prototype

```
UE_API FOnPredictiveSolversProgress & FPredictiveSolversTask::OnProgressCallback()
```

[Разбор связанной реализации](symbols-0481.md#sym-480803)

<a id="sym-481128"></a>

## FPredictiveSolversTask::IsDone

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 88 · prototype

```
UE_API bool FPredictiveSolversTask::IsDone() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480804)

<a id="sym-481129"></a>

## FPredictiveSolversTask::WasCancelled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 89 · prototype

```
UE_API bool FPredictiveSolversTask::WasCancelled() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480805)

<a id="sym-481130"></a>

## FPredictiveSolversTask::Cancel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 91 · prototype

```
UE_API void FPredictiveSolversTask::Cancel()
```

[Разбор связанной реализации](symbols-0481.md#sym-480806)

<a id="sym-481131"></a>

## FPredictiveSolversTask::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 92 · prototype

```
UE_API void FPredictiveSolversTask::Stop()
```

[Разбор связанной реализации](symbols-0481.md#sym-480807)

<a id="sym-481132"></a>

## FPredictiveSolversTask::PollProgress

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 95 · prototype

```
UE_API bool FPredictiveSolversTask::PollProgress(float & OutProgress) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480808)

Комментарий исходника

```
Obtains current training progress in range [0..1]. Return true if it was successful (task is still active), false otherwise
```

<a id="sym-481133"></a>

## FPredictiveSolversTask::OnProgress_Thread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 106 · prototype

```
UE_API void FPredictiveSolversTask::OnProgress_Thread(float InProgress)
```

[Разбор связанной реализации](symbols-0481.md#sym-480809)

<a id="sym-481134"></a>

## FPredictiveSolversTask::OnCompleted_Thread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 107 · prototype

```
UE_API void FPredictiveSolversTask::OnCompleted_Thread()
```

[Разбор связанной реализации](symbols-0481.md#sym-480811)

<a id="sym-481135"></a>

## FPredictiveSolversTaskManager::Get

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 116 · prototype

```
UE_API FPredictiveSolversTaskManager & FPredictiveSolversTaskManager::Get()
```

[Разбор связанной реализации](symbols-0481.md#sym-480813)

<a id="sym-481136"></a>

## FPredictiveSolversTaskManager::FPredictiveSolversTaskManager

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 118 · prototype

```
FPredictiveSolversTaskManager::FPredictiveSolversTaskManager()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-481137"></a>

## FPredictiveSolversTaskManager::~FPredictiveSolversTaskManager

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 119 · prototype

```
FPredictiveSolversTaskManager::~FPredictiveSolversTaskManager()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-481138"></a>

## FPredictiveSolversTaskManager::FPredictiveSolversTaskManager

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 121 · prototype

```
FPredictiveSolversTaskManager::FPredictiveSolversTaskManager(FPredictiveSolversTaskManager const &)
```

Явное объявление · строки 121–121

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-481139"></a>

## FPredictiveSolversTaskManager::operator =

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 122 · prototype

```
FPredictiveSolversTaskManager & FPredictiveSolversTaskManager::operator =(const FPredictiveSolversTaskManager &)
```

Явное объявление · строки 122–122

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-481140"></a>

## FPredictiveSolversTaskManager::New

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 125 · prototype

```
UE_API FPredictiveSolversTask * FPredictiveSolversTaskManager::New(const FPredictiveSolversTaskConfig & InConfig)
```

[Разбор связанной реализации](symbols-0481.md#sym-480814)

Комментарий исходника

```
Creates new solver tasks and adds to the list of active tasks
```

<a id="sym-481141"></a>

## FPredictiveSolversTaskManager::Remove

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 128 · prototype

```
UE_API bool FPredictiveSolversTaskManager::Remove(FPredictiveSolversTask * & InOutTask)
```

[Разбор связанной реализации](symbols-0481.md#sym-480816)

Комментарий исходника

```
Removes given task from the list and nullifies the reference
```

<a id="sym-481142"></a>

## FPredictiveSolversTaskManager::StopAll

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanPredictiveSolversTask.h, строка 131 · prototype

```
UE_API void FPredictiveSolversTaskManager::StopAll()
```

[Разбор связанной реализации](symbols-0481.md#sym-480815)

Комментарий исходника

```
Stops all active tasks
```

<a id="sym-481143"></a>

## UMetaHumanTemplateMeshComponent::UMetaHumanTemplateMeshComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 35 · prototype

```
UE_API UMetaHumanTemplateMeshComponent::UMetaHumanTemplateMeshComponent()
```

[Разбор связанной реализации](symbols-0481.md#sym-480820)

<a id="sym-481144"></a>

## UMetaHumanTemplateMeshComponent::OnRegister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 38 · prototype

```
UE_API void UMetaHumanTemplateMeshComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0481.md#sym-480821)

Комментарий исходника

```
~Begin UActorComponent Interface
```

<a id="sym-481145"></a>

## UMetaHumanTemplateMeshComponent::OnUnregister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 39 · prototype

```
UE_API void UMetaHumanTemplateMeshComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0481.md#sym-480822)

<a id="sym-481146"></a>

## UMetaHumanTemplateMeshComponent::OnVisibilityChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 40 · prototype

```
UE_API void UMetaHumanTemplateMeshComponent::OnVisibilityChanged()
```

[Разбор связанной реализации](symbols-0481.md#sym-480823)

<a id="sym-481147"></a>

## UMetaHumanTemplateMeshComponent::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 44 · prototype

```
UE_API void UMetaHumanTemplateMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0481.md#sym-480826)

<a id="sym-481148"></a>

## UMetaHumanTemplateMeshComponent::CalcBounds

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 49 · prototype

```
UE_API FBoxSphereBounds UMetaHumanTemplateMeshComponent::CalcBounds(const FTransform & InLocalToWorld) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480827)

Комментарий исходника

```
~Begin USceneComponent interface
```

<a id="sym-481149"></a>

## UMetaHumanTemplateMeshComponent::LoadMeshAssets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 54 · prototype

```
UE_API void UMetaHumanTemplateMeshComponent::LoadMeshAssets()
```

[Разбор связанной реализации](symbols-0481.md#sym-480825)

Комментарий исходника

```
Load the mesh assets used by the template
```

<a id="sym-481150"></a>

## UMetaHumanTemplateMeshComponent::LoadMaterialsForMeshes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 57 · prototype

```
UE_API void UMetaHumanTemplateMeshComponent::LoadMaterialsForMeshes()
```

[Разбор связанной реализации](symbols-0481.md#sym-480824)

Комментарий исходника

```
Set the override materials for template component meshes. Only needs to happen once
```

<a id="sym-481151"></a>

## UMetaHumanTemplateMeshComponent::GetPoseHeadMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 60 · prototype

```
UE_API class UDynamicMesh * UMetaHumanTemplateMeshComponent::GetPoseHeadMesh(EIdentityPoseType InPoseType) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480828)

Комментарий исходника

```
Returns the dynamic mesh object for the given pose type
```

<a id="sym-481152"></a>

## UMetaHumanTemplateMeshComponent::ShowHeadMeshForPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 63 · prototype

```
UE_API void UMetaHumanTemplateMeshComponent::ShowHeadMeshForPose(EIdentityPoseType InPoseType) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480829)

Комментарий исходника

```
Set the currently active head pose mesh
```

<a id="sym-481153"></a>

## UMetaHumanTemplateMeshComponent::SetPoseHeadMeshVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 66 · prototype

```
UE_API void UMetaHumanTemplateMeshComponent::SetPoseHeadMeshVertices(EIdentityPoseType InPoseType,TConstArrayView<FVector3f> InNewVertices,ETemplateVertexConversion InConversionType) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480830)

Комментарий исходника

```
Set the pose head mesh from the given array of vertices. The conversion type is used to perform conversions between the different spaces MetaHuman Identity operates in
```

<a id="sym-481154"></a>

## UMetaHumanTemplateMeshComponent::GetPoseHeadMeshVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 69 · prototype

```
UE_API void UMetaHumanTemplateMeshComponent::GetPoseHeadMeshVertices(EIdentityPoseType InPoseType,const FTransform & InTransform,ETemplateVertexConversion InConversionType,TArray<FVector> & OutPoseHeadVertices) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480832)

Комментарий исходника

```
Returns the vertices for the head mesh of the given pose type. The conversion type can be used to convert from UE space to rig space, which is the space expected by the autorigging service for example
```

<a id="sym-481155"></a>

## UMetaHumanTemplateMeshComponent::GetEyeMeshesVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 72 · prototype

```
UE_API void UMetaHumanTemplateMeshComponent::GetEyeMeshesVertices(const FTransform & InTransform,ETemplateVertexConversion InConversionType,TArray<FVector> & OutLeftEyeVertices,TArray<FVector> & OutRightEyeVertices) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480833)

Комментарий исходника

```
Returns the vertices for both left and right eyes. A transform can be passed in to be baked in the vertices before doing the conversion to the requested space
```

<a id="sym-481156"></a>

## UMetaHumanTemplateMeshComponent::GetTeethMeshVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 75 · prototype

```
UE_API void UMetaHumanTemplateMeshComponent::GetTeethMeshVertices(const FTransform & InTransform,ETemplateVertexConversion InConversionType,TArray<FVector> & OutTeethVertices) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480834)

Комментарий исходника

```
Returns the vertices for teeth mesh. A transform can be passed in to be baked in the vertices before doing the conversion to the requested space
```

<a id="sym-481157"></a>

## UMetaHumanTemplateMeshComponent::SetEyeMeshesVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 78 · prototype

```
UE_API void UMetaHumanTemplateMeshComponent::SetEyeMeshesVertices(TConstArrayView<FVector3f> InLeftEyeVertices,TConstArrayView<FVector3f> InRightEyeVertices,ETemplateVertexConversion InConversionType)
```

[Разбор связанной реализации](symbols-0481.md#sym-480835)

Комментарий исходника

```
Set the vertices for both left and right eyes. The conversion type can be used to convert from rig to UE space or vice versa
```

<a id="sym-481158"></a>

## UMetaHumanTemplateMeshComponent::SetEyeMeshesVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 81 · prototype

```
UE_API void UMetaHumanTemplateMeshComponent::SetEyeMeshesVisibility(bool bInVisible)
```

[Разбор связанной реализации](symbols-0481.md#sym-480838)

Комментарий исходника

```
Updates the eye meshes visibility
```

<a id="sym-481159"></a>

## UMetaHumanTemplateMeshComponent::SetTeethMeshVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 84 · prototype

```
UE_API void UMetaHumanTemplateMeshComponent::SetTeethMeshVisibility(bool bInVisible)
```

[Разбор связанной реализации](symbols-0481.md#sym-480839)

Комментарий исходника

```
Updates the teeth mesh visibility
```

<a id="sym-481160"></a>

## UMetaHumanTemplateMeshComponent::BakeEyeMeshesTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 87 · prototype

```
UE_API void UMetaHumanTemplateMeshComponent::BakeEyeMeshesTransform(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0481.md#sym-480840)

Комментарий исходника

```
Bake a transform into the vertices of the eye meshes
```

<a id="sym-481161"></a>

## UMetaHumanTemplateMeshComponent::SetTeethMeshVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 90 · prototype

```
UE_API void UMetaHumanTemplateMeshComponent::SetTeethMeshVertices(TConstArrayView<FVector3f> InNewVertices,ETemplateVertexConversion InConversionType) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480842)

Комментарий исходника

```
Set the vertices of the teeth mesh
```

<a id="sym-481162"></a>

## UMetaHumanTemplateMeshComponent::BakeTeethMeshTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 93 · prototype

```
UE_API void UMetaHumanTemplateMeshComponent::BakeTeethMeshTransform(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0481.md#sym-480844)

Комментарий исходника

```
Bake a transform into the vertices of the teeth meshes
```

<a id="sym-481163"></a>

## UMetaHumanTemplateMeshComponent::ResetMeshes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 96 · prototype

```
UE_API void UMetaHumanTemplateMeshComponent::ResetMeshes()
```

[Разбор связанной реализации](symbols-0481.md#sym-480846)

Комментарий исходника

```
Resets the template mesh
```

<a id="sym-481164"></a>

## UMetaHumanTemplateMeshComponent::ConvertVertex

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanTemplateMeshComponent.h, строка 99 · prototype

```
UE_API FVector UMetaHumanTemplateMeshComponent::ConvertVertex(const FVector & InVertex,ETemplateVertexConversion InConversionType)
```

[Разбор связанной реализации](symbols-0481.md#sym-480819)

Комментарий исходника

```
Convert a vector from one coordinate system to another
```

<a id="sym-481165"></a>

## UPromotedFrameUtils::InitializeContourDataForFootageFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/PromotedFrameUtils.h, строка 31 · prototype

```
UE_API bool UPromotedFrameUtils::InitializeContourDataForFootageFrame(class UMetaHumanIdentityPose * InPose,class UMetaHumanIdentityFootageFrame * InFootageFrame)
```

[Разбор связанной реализации](symbols-0481.md#sym-480847)

Комментарий исходника

```
Initialization function exposed for scripting - parses contour data config & updates footage frame
```

<a id="sym-481166"></a>

## UPromotedFrameUtils::GetPromotedFrameAsPixelArrayFromDisk

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/PromotedFrameUtils.h, строка 35 · prototype

```
UE_API bool UPromotedFrameUtils::GetPromotedFrameAsPixelArrayFromDisk(const FString & InImagePath,FIntPoint & OutImageSize,TArray<FColor> & OutLocalSamples)
```

[Разбор связанной реализации](symbols-0481.md#sym-480848)

Комментарий исходника

```
Assigns loaded texture from specified path to TArray of BGRA colors. Returns true if successfully read and assigned data
```

<a id="sym-481167"></a>

## UPromotedFrameUtils::GetBGRATextureFromFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/PromotedFrameUtils.h, строка 38 · prototype

```
UE_API class UTexture2D * UPromotedFrameUtils::GetBGRATextureFromFile(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0481.md#sym-480849)

Комментарий исходника

```
Uses image wrapper to determine image format and returns BGRA texture
```

<a id="sym-481168"></a>

## UPromotedFrameUtils::GetDepthTextureFromFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/PromotedFrameUtils.h, строка 41 · prototype

```
UE_API class UTexture2D * UPromotedFrameUtils::GetDepthTextureFromFile(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0481.md#sym-480850)

Комментарий исходника

```
Returns a depth texture, loaded from a file on disk specified in the path
```

<a id="sym-481169"></a>

## UPromotedFrameUtils::GetImagePathForFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/PromotedFrameUtils.h, строка 45 · prototype

```
UE_API FString UPromotedFrameUtils::GetImagePathForFrame(const class UFootageCaptureData * InFootageCaptureData,const FString & InCamera,const int32 InFrameId,bool bInIsImageSequence,ETimecodeAlignment InAlignment)
```

[Разбор связанной реализации](symbols-0481.md#sym-480851)

Комментарий исходника

```
A helper function to determine the full path to a frame, taking into account timecode alignment
```

<a id="sym-481170"></a>

## UPromotedFrameUtils::IdentityFrameNumberToImageSequenceFrameNumber

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/PromotedFrameUtils.h, строка 50 · prototype

```
UE_API int32 UPromotedFrameUtils::IdentityFrameNumberToImageSequenceFrameNumber(const class UFootageCaptureData * InFootageCaptureData,const FString & InCamera,const int32 InFrameId,bool bInIsImageSequence,ETimecodeAlignment InAlignment)
```

[Разбор связанной реализации](symbols-0481.md#sym-480852)

Комментарий исходника

```
Converts a frame number used by identity into the corresponding frame number in the underlying image sequence.
Accounts for the case where the media track in sequencer does not start at zero.
@param InFrameId  Must be in the sequencer display rate.
```

<a id="sym-481171"></a>

## UpdateImageSequencePathChecker

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.cpp, строка 25 · function

```
void UpdateImageSequencePathChecker(const UMetaHumanIdentity & InIdentity,UE::CaptureData::FImageSequencePathChecker & OutImageSequencePathChecker)
```

AST · строки 25–54

```
30 Объявляет — const UMetaHumanIdentityFace* Face = InIdentity.FindPartOfClass<UMetaHumanIdentityFace>();
32 Если (!Face)
34   Завершает вызов без значения
37 Перебор — for (const UMetaHumanIdentityPose* Pose : Face->GetPoses())
39   Если (Pose)
41     Объявляет — const UCaptureData* CaptureData = Pose->GetCaptureData();
43     Если (CaptureData && CaptureData->IsA<UFootageCaptureData>())
45       Объявляет — const UFootageCaptureData* FootageCaptureData = Cast<UFootageCaptureData>(CaptureData);
47       Если (FootageCaptureData)
49         Вызывает OutImageSequencePathChecker.Check(*FootageCaptureData)
```

<a id="sym-481172"></a>

## UAssetDefinition_MetaHumanIdentity::GetAssetDisplayName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.cpp, строка 56 · function

```
FText UAssetDefinition_MetaHumanIdentity::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MetaHumanIdentityAssetName", "MetaHuman Identity". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает LOCTEXT("MetaHumanIdentityAssetName", "MetaHuman Identity")
```

<a id="sym-481173"></a>

## UAssetDefinition_MetaHumanIdentity::GetAssetColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.cpp, строка 61 · function

```
FLinearColor UAssetDefinition_MetaHumanIdentity::GetAssetColor() const
```

AST · строки 61–64

```
63 Возвращает FColor::Cyan
```

<a id="sym-481174"></a>

## UAssetDefinition_MetaHumanIdentity::GetAssetClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.cpp, строка 66 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MetaHumanIdentity::GetAssetClass() const
```

Возвращает результат UMetaHumanIdentity::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает UMetaHumanIdentity::StaticClass()
```

<a id="sym-481175"></a>

## UAssetDefinition_MetaHumanIdentity::GetAssetCategories

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.cpp, строка 71 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaHumanIdentity::GetAssetCategories() const
```

AST · строки 71–74

```
73 Возвращает FModuleManager::GetModuleChecked<IMetaHumanCoreEditorModule>(TEXT("MetaHumanCoreEditor")).GetMetaHumanAssetCategoryPath()
```

<a id="sym-481176"></a>

## UAssetDefinition_MetaHumanIdentity::LoadThumbnailInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.cpp, строка 76 · function

```
UThumbnailInfo * UAssetDefinition_MetaHumanIdentity::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

AST · строки 76–79

```
78 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAssetData.GetAsset(), UMetaHumanIdentityThumbnailInfo::StaticClass())
```

<a id="sym-481177"></a>

## UAssetDefinition_MetaHumanIdentity::OpenAssets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.cpp, строка 81 · function

```
EAssetCommandResult UAssetDefinition_MetaHumanIdentity::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

AST · строки 81–171

```
83 Объявляет — UE::CaptureData::FImageSequencePathChecker ImageSequencePathChecker(GetAssetDisplayName());
85 Перебор — for (UMetaHumanIdentity* Identity : InOpenArgs.LoadObjects<UMetaHumanIdentity>())
87   Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
89     Объявляет — FString RigCompatibilityMsg;
90     Объявляет — bool bRigCompatible = Face->CheckRigCompatible(RigCompatibilityMsg);
91     Объявляет — bool UpdatePromotedFrameVersion = false;
92     Объявляет — bool bContoursCompatible = ContourDataIsCompatible(Face, UpdatePromotedFrameVersion);
94     Если (!bRigCompatible || !bContoursCompatible)
96       Если (!bRigCompatible)
98         Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "Identity %ls uses face skel mesh DNA that is incompatible with the Face archetype:\n%ls", *Identity->GetName(), *RigCompatibilityMsg)
101       Объявляет — FFormatNamedArguments Arguments;
102       Вызывает Arguments.Add(TEXT("IdentityName"), FText::FromString(Identity->GetName()))
103       Вызывает Arguments.Add(TEXT("CompatibilityMessage"), GetCompatibilityMessage(bRigCompatible, bContoursCompatible))
104       Объявляет — const FText MessageFormat = LOCTEXT("IdentityIncompatibleData", "MetaHuman Identity {IdentityName} is incompatible with this plugin version without the system making modifications." "\n\n{CompatibilityMessage}\n\nDo you wish to proceed ?");
106       Объявляет — const FText MessageText = FText::Format(MessageFormat, Arguments);
108       Объявляет — const FText TitleText = LOCTEXT("IdentityDataIncompatibilityMessageTitle", "Incompatible MetaHuman Identity");
109       Объявляет — const EAppReturnType::Type DialogResult = FMessageDialog::Open(EAppMsgType::YesNo, MessageText, TitleText);
111       Если (DialogResult == EAppReturnType::Yes)
113         Если (!bRigCompatible)
115           Вызывает Face->ResetRigComponent()
116           Вызывает Identity->MarkPackageDirty()
119       Иначе
122         Переходит к следующей итерации — continue;
126     Если (UpdatePromotedFrameVersion)
128       Вызывает ResolveContourDataCompatibility(Face)
129       Вызывает Identity->MarkPackageDirty()
133   Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
135     Объявляет — UMetaHumanIdentityAssetEditor* IdentityAssetEditor = NewObject<UMetaHumanIdentityAssetEditor>(AssetEditorSubsystem, NAME_None, RF_Transient);
136     Вызывает IdentityAssetEditor->SetObjectToEdit(Identity)
137     Вызывает IdentityAssetEditor->Initialize()
139     Объявляет — FString FunctionalityMessage;
141     Если (!FMetaHumanMinSpec::IsSupported())
143       Обновляет FunctionalityMessage операцией += с FText::Format(LOCTEXT("MinSpecIdentityMessage", "Minimum specification for using an Identity is not met. Stability and performance maybe effected.\n\nMinimum specification is: {0}."), FMetaHumanMinSpec::GetMinSpec()).ToString()
146     Если (!FMetaHumanSupportedRHI::IsSupported())
148       Если (!FunctionalityMessage.IsEmpty())
150         Обновляет FunctionalityMessage операцией += с TEXT("\n\n")
153       Обновляет FunctionalityMessage операцией += с FText::Format(LOCTEXT("UnsupportedRHIIdentityMessage", "Tracking a promoted frames in an Identity will not be possible with the current RHI. To enable tracking promoted frames make sure the RHI is set to {0}."), FMetaHumanSupportedRHI::GetSupportedRHINames()).ToString()
156     Если (!FunctionalityMessage.IsEmpty())
158       Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::FromString(FunctionalityMessage), LOCTEXT("MinSpecIdentityTitle", "Minimum specification"))
162   Вызывает UpdateImageSequencePathChecker(*Identity, ImageSequencePathChecker)
165 Если (ImageSequencePathChecker.HasError())
167   Вызывает ImageSequencePathChecker.DisplayDialog()
170 Возвращает EAssetCommandResult::Handled
```

<a id="sym-481178"></a>

## UAssetDefinition_MetaHumanIdentity::ResolveContourDataCompatibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.cpp, строка 173 · function

```
void UAssetDefinition_MetaHumanIdentity::ResolveContourDataCompatibility(const UMetaHumanIdentityFace * InFacePart) const
```

AST · строки 173–190

```
175 Объявляет — const FString ContourDataString = FMetaHumanContourDataVersion::GetContourDataVersionString();
176 Если (const UMetaHumanIdentityPose* NeutralPose = InFacePart->FindPoseByType(EIdentityPoseType::Neutral))
178   Перебор — for (const TObjectPtr<UMetaHumanIdentityPromotedFrame>& Frame : NeutralPose->PromotedFrames)
180     Записывает в Frame->ContourData->ContourDataConfigVersion значение ContourDataString
183 Если (const UMetaHumanIdentityPose* TeethPose = InFacePart->FindPoseByType(EIdentityPoseType::Teeth))
185   Перебор — for (const TObjectPtr<UMetaHumanIdentityPromotedFrame>& Frame : TeethPose->PromotedFrames)
187     Записывает в Frame->ContourData->ContourDataConfigVersion значение ContourDataString
```

<a id="sym-481179"></a>

## UAssetDefinition_MetaHumanIdentity::ContourDataIsCompatible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.cpp, строка 192 · function

```
bool UAssetDefinition_MetaHumanIdentity::ContourDataIsCompatible(const class UMetaHumanIdentityFace * InFacePart,bool & bOutUpdateRequired) const
```

AST · строки 192–229

```
194 Объявляет — bool Compatible = true;
195 Объявляет — TArray<FString> PromotedFrameVersions;
196 Объявляет — FMetaHumanContourDataVersion::ECompatibilityResult Compatibility = FMetaHumanContourDataVersion::ECompatibilityResult::NoUpgrade;
198 Перебор — for (EIdentityPoseType PoseType : TEnumRange<EIdentityPoseType>())
200   Если (const UMetaHumanIdentityPose* Pose = InFacePart->FindPoseByType(PoseType))
202     Если (!Pose->PromotedFrames.IsEmpty())
205       Обновляет Compatible операцией &= с Algo::AllOf(Pose->PromotedFrames, [](const TObjectPtr<UMetaHumanIdentityPromotedFrame> InPromotedFrame) { return InPromotedFrame->ContourData->FrameTrackingContourData.ContainsData(); })
209       Если (Compatible)
211         Перебор — for (const TObjectPtr<UMetaHumanIdentityPromotedFrame>& Frame : Pose->PromotedFrames)
213           Вызывает PromotedFrameVersions.Add(Frame->ContourData->ContourDataConfigVersion)
216       Иначе
218         Записывает в bOutUpdateRequired значение false
219         Возвращает false
225 Записывает в Compatible значение FMetaHumanContourDataVersion::CheckVersionCompatibility(PromotedFrameVersions, Compatibility)
226 Записывает в bOutUpdateRequired значение Compatibility == FMetaHumanContourDataVersion::ECompatibilityResult::AutoUpgrade
228 Возвращает Compatible
```

<a id="sym-481180"></a>

## UAssetDefinition_MetaHumanIdentity::ContourDataIsCompatible::__anon1e6111e70102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.cpp, строка 205 · function

```
UAssetDefinition_MetaHumanIdentity::ContourDataIsCompatible::__anon1e6111e70102(const TObjectPtr<UMetaHumanIdentityPromotedFrame> InPromotedFrame)
```

Лямбда AST · строки 205–207

```
205 Захват лямбды — []
206 Возвращает InPromotedFrame->ContourData->FrameTrackingContourData.ContainsData()
```

<a id="sym-481181"></a>

## UAssetDefinition_MetaHumanIdentity::GetCompatibilityMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.cpp, строка 231 · function

```
FText UAssetDefinition_MetaHumanIdentity::GetCompatibilityMessage(bool bRigCompatible,bool bContoursCompatible) const
```

AST · строки 231–252

```
233 Объявляет — FString CompatibilityMessage;
235 Объявляет — FString RigIncompatibleMessage = "If you proceed the MetaHuman Identity will be reset to it's state before the \"MetaHuman Identity Solve\"" "step was completed. The solve and subsequent steps will need to be completed again.\n" "This process will also cause a new Skeletal Mesh asset to be created and assigned to the Identity.";
239 Объявляет — FString ContoursIncompatibleMessage = "Promoted frames contain invalid contour data. \nPlease make sure that the frames " "are re-promoted and re-tracked before running the \"MetaHuman Identity Solve\" step";
242 Если (!bRigCompatible)
244   Обновляет CompatibilityMessage операцией += с RigIncompatibleMessage
246 Если (!bContoursCompatible)
248   Записывает в CompatibilityMessage значение CompatibilityMessage.IsEmpty() ? ContoursIncompatibleMessage : CompatibilityMessage + "\n\n" + ContoursIncompatibleMessage
251 Возвращает FText::FromString(CompatibilityMessage)
```

<a id="sym-481182"></a>

## UAssetDefinition_MetaHumanIdentity::GetAssetDisplayName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.h, строка 17 · prototype

```
FText UAssetDefinition_MetaHumanIdentity::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481172)

Комментарий исходника

```
~Begin UAssetDefinitionDefault interface
```

<a id="sym-481183"></a>

## UAssetDefinition_MetaHumanIdentity::GetAssetColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.h, строка 18 · prototype

```
FLinearColor UAssetDefinition_MetaHumanIdentity::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481173)

<a id="sym-481184"></a>

## UAssetDefinition_MetaHumanIdentity::GetAssetClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.h, строка 19 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_MetaHumanIdentity::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481174)

<a id="sym-481185"></a>

## UAssetDefinition_MetaHumanIdentity::GetAssetCategories

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaHumanIdentity::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481175)

<a id="sym-481186"></a>

## UAssetDefinition_MetaHumanIdentity::LoadThumbnailInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.h, строка 21 · prototype

```
UThumbnailInfo * UAssetDefinition_MetaHumanIdentity::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481176)

<a id="sym-481187"></a>

## UAssetDefinition_MetaHumanIdentity::OpenAssets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.h, строка 22 · prototype

```
EAssetCommandResult UAssetDefinition_MetaHumanIdentity::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481177)

<a id="sym-481188"></a>

## UAssetDefinition_MetaHumanIdentity::ResolveContourDataCompatibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.h, строка 27 · prototype

```
void UAssetDefinition_MetaHumanIdentity::ResolveContourDataCompatibility(const class UMetaHumanIdentityFace * InFacePart) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481178)

<a id="sym-481189"></a>

## UAssetDefinition_MetaHumanIdentity::ContourDataIsCompatible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.h, строка 28 · prototype

```
bool UAssetDefinition_MetaHumanIdentity::ContourDataIsCompatible(const class UMetaHumanIdentityFace * InFacePart,bool & bOutUpdateRequired) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481179)

<a id="sym-481190"></a>

## UAssetDefinition_MetaHumanIdentity::GetCompatibilityMessage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanIdentity.h, строка 29 · prototype

```
FText UAssetDefinition_MetaHumanIdentity::GetCompatibilityMessage(bool bRigCompatible,bool bContoursCompatible) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481181)

<a id="sym-481191"></a>

## SMetaHumanIdentityBodyTile::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 41 · function

```
SMetaHumanIdentityBodyTile::SLATE_BEGIN_ARGS(SMetaHumanIdentityBodyTile)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-481192"></a>

## SMetaHumanIdentityBodyTile::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 42 · function

```
SMetaHumanIdentityBodyTile::SLATE_ARGUMENT(TSharedPtr<FMetaHumanIdentityBodyType>,Item)
```

Границы Ctags · строки 42–53

```
47 Если (!ensure(Item.IsValid()))
49   Возвращает SNew(STableRow<TSharedPtr<FMetaHumanIdentityBodyType>>, OwnerTable)
52 Возвращает SNew(SMetaHumanIdentityBodyTile, OwnerTable).Item(Item)
```

<a id="sym-481193"></a>

## SMetaHumanIdentityBodyTile::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 55 · function

```
void SMetaHumanIdentityBodyTile::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 55–102

```
57 Вызывает check(InArgs._Item.IsValid())
59 Записывает в Item значение InArgs._Item
61 Вызывает STableRow::Construct( STableRow::FArguments() .Style(FAppStyle::Get(), "ProjectBrowser.TableRow") .Padding(2.0f) .Content() [ SNew(SBorder) .Padding(FMargin(0.0f, 0.0f, 5.0f, 5.0f)) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.DropShadow")) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBox) .WidthOverride(128) .HeightOverride(128) [ SNew(SBorder) .Padding(FMargin(0)) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.ThumbnailAreaBackground")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SImage) .Image_Lambda([this]() { return Item->ThumbnailBrush; }) ] ] ] + SOverlay::Slot() [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .Image(this, &SMetaHumanIdentityBodyTile::GetSelectionOutlineBrush) ] ] ], OwnerTable )
```

<a id="sym-481194"></a>

## SMetaHumanIdentityBodyTile::Construct::__anon6b63f8120102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 86 · function

```
SMetaHumanIdentityBodyTile::Construct::__anon6b63f8120102()
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [this]
87 Возвращает Item->ThumbnailBrush
```

<a id="sym-481195"></a>

## SMetaHumanIdentityBodyTile::GetSelectionOutlineBrush

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 107 · function

```
const FSlateBrush * SMetaHumanIdentityBodyTile::GetSelectionOutlineBrush() const
```

AST · строки 107–129

```
109 Объявляет — const bool bIsSelected = IsSelected();
110 Объявляет — const bool bIsTileHovered = IsHovered();
112 Если (bIsSelected && bIsTileHovered)
114   Объявляет — static const FName SelectedHover("ProjectBrowser.ProjectTile.SelectedHoverBorder");
115   Возвращает FAppStyle::Get().GetBrush(SelectedHover)
117 Иначе
117   Если (bIsSelected)
119     Объявляет — static const FName Selected("ProjectBrowser.ProjectTile.SelectedBorder");
120     Возвращает FAppStyle::Get().GetBrush(Selected)
122   Иначе
122     Если (bIsTileHovered)
124       Объявляет — static const FName Hovered("ProjectBrowser.ProjectTile.HoverBorder");
125       Возвращает FAppStyle::Get().GetBrush(Hovered)
128 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-481196"></a>

## FTrackingContourLayoutBuilder::FTrackingContourLayoutBuilder

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 144 · function

```
FTrackingContourLayoutBuilder::FTrackingContourLayoutBuilder(TSharedRef<IPropertyHandle> InTrackingContourProperty,int32 InFrameIndex)
```

AST · строки 144–148

```
145 Инициализирует — : TrackingContourProperty{ InTrackingContourProperty } , TrackingContourMapProperty{ InTrackingContourProperty->AsMap().ToSharedRef() }
147 Пустое тело функции.
```

<a id="sym-481197"></a>

## FTrackingContourLayoutBuilder::GenerateHeaderRowContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 150 · function

```
void FTrackingContourLayoutBuilder::GenerateHeaderRowContent(FDetailWidgetRow & InNodeRow)
```

AST · строки 150–182

```
152 Объявляет — FSimpleDelegate OnNumElementsChanged = FSimpleDelegate::CreateSP(this, &FTrackingContourLayoutBuilder::OnNumMarkersChanged);
153 Вызывает TrackingContourMapProperty->SetOnNumElementsChanged(OnNumElementsChanged)
155 Объявляет — uint32 NumMarkers = 0;
156 Если (TrackingContourMapProperty->GetNumElements(NumMarkers) == FPropertyAccess::Success)
158   Операция — InNodeRow.NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MarkersLabel", "Markers")) ] .ValueContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FTrackingContourLayoutBuilder::GetHeaderRowText) ]
171 Иначе
173   Операция — InNodeRow.WholeRowContent() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontItalic()) .Text(LOCTEXT("InvalidMarkersLabel", "Invalid Markers Property")) ]
```

<a id="sym-481198"></a>

## FTrackingContourLayoutBuilder::GenerateChildContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 184 · function

```
void FTrackingContourLayoutBuilder::GenerateChildContent(IDetailChildrenBuilder & InChildrenBuilder)
```

AST · строки 184–215

```
186 Объявляет — uint32 NumMarkers = 0;
187 Если (TrackingContourMapProperty->GetNumElements(NumMarkers) == FPropertyAccess::Success)
189   Цикл — for (uint32 MarkerIndex = 0; MarkerIndex < NumMarkers; ++MarkerIndex)
192     Объявляет — TSharedPtr<IPropertyHandle> MarkerPropertyHandle = TrackingContourProperty->GetChildHandle(MarkerIndex);
195     Объявляет — TSharedPtr<IPropertyHandle> MarkerNameHandle = MarkerPropertyHandle->GetKeyHandle();
198     Объявляет — FText MarkerName;
199     Если (MarkerNameHandle->GetValueAsDisplayText(MarkerName) == FPropertyAccess::Success)
201       Объявляет — IDetailGroup& Group = InChildrenBuilder.AddGroup(*MarkerName.ToString(), MarkerName);
204       Объявляет — uint32 NumChildren = 0;
205       Вызывает MarkerPropertyHandle->GetNumChildren(NumChildren)
207       Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
209         Вызывает Group.AddPropertyRow(MarkerPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef())
```

<a id="sym-481199"></a>

## FTrackingContourLayoutBuilder::GetName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 217 · function

```
FName FTrackingContourLayoutBuilder::GetName() const
```

AST · строки 217–220

```
219 Возвращает *FString::Format(TEXT("FTrackingContourLayoutBuilder_{0}"), { FrameIndex })
```

<a id="sym-481200"></a>

## FTrackingContourLayoutBuilder::SetOnRebuildChildren

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 222 · function

```
void FTrackingContourLayoutBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRebuildChildrenDelegate из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–225

```
224 Записывает в OnRebuildChildrenDelegate значение InOnRegenerateChildren
```

<a id="sym-481201"></a>

## FTrackingContourLayoutBuilder::OnNumMarkersChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 230 · function

```
void FTrackingContourLayoutBuilder::OnNumMarkersChanged() const
```

Передаёт управление OnRebuildChildrenDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает OnRebuildChildrenDelegate.ExecuteIfBound()
```

<a id="sym-481202"></a>

## FTrackingContourLayoutBuilder::GetHeaderRowText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 236 · function

```
FText FTrackingContourLayoutBuilder::GetHeaderRowText() const
```

AST · строки 236–247

```
238 Объявляет — uint32 NumMarkers = 0;
239 Если (TrackingContourMapProperty->GetNumElements(NumMarkers) == FPropertyAccess::Success)
241   Возвращает FText::Format(LOCTEXT("NumMarkersLabel", "{0} Markers"), { NumMarkers })
243 Иначе
245   Возвращает LOCTEXT("FailToReadNumMarkersLabel", "Error reading number of markers")
```

<a id="sym-481203"></a>

## FMetaHumanIdentityPromotedFramePropertyCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 259 · function

```
TSharedRef<IPropertyTypeCustomization> FMetaHumanIdentityPromotedFramePropertyCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMetaHumanIdentityPromotedFramePropertyCustomization{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает MakeShareable(new FMetaHumanIdentityPromotedFramePropertyCustomization{})
```

<a id="sym-481204"></a>

## FMetaHumanIdentityPromotedFramePropertyCustomization::CustomizeHeader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 264 · function

```
void FMetaHumanIdentityPromotedFramePropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 264–273

```
266 Операция — InHeaderRow.WholeRowContent() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("PromotedFrameIndex", "Frame {0}"), FText::AsNumber(InPropertyHandle->GetIndexInArray()))) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-481205"></a>

## FMetaHumanIdentityPromotedFramePropertyCustomization::CustomizeChildren

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 275 · function

```
void FMetaHumanIdentityPromotedFramePropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 275–358

```
277 Объявляет — TSharedRef<IPropertyHandle> FrameNameProperty = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityPromotedFrame, FrameName)).ToSharedRef();
278 Объявляет — TSharedRef<IPropertyHandle> UseToSolveProperty = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityPromotedFrame, bUseToSolve)).ToSharedRef();
279 Объявляет — TSharedRef<IPropertyHandle> NavigationLockedProperty = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityPromotedFrame, bIsNavigationLocked)).ToSharedRef();
280 Объявляет — TSharedRef<IPropertyHandle> ContourTrackerProperty = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityPromotedFrame, ContourTracker)).ToSharedRef();
281 Объявляет — TSharedRef<IPropertyHandle> HeadAlignmentProperty = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityPromotedFrame, HeadAlignment)).ToSharedRef();
282 Объявляет — TSharedRef<IPropertyHandle> IsHeadAlignmentSetProperty = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityPromotedFrame, bIsHeadAlignmentSet)).ToSharedRef();
284 Вызывает InChildBuilder.AddProperty(FrameNameProperty)
285 Вызывает InChildBuilder.AddProperty(UseToSolveProperty)
286 Вызывает InChildBuilder.AddProperty(NavigationLockedProperty)
287 Вызывает InChildBuilder.AddProperty(ContourTrackerProperty)
289 Объявляет — UObject* PromotedFrameObject = nullptr;
290 Если (InPropertyHandle->GetValue(PromotedFrameObject) == FPropertyAccess::Success)
292   Если (PromotedFrameObject->IsA<UMetaHumanIdentityCameraFrame>())
294     Объявляет — TSharedRef<IPropertyHandle> ViewLocationProperty = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityCameraFrame, ViewLocation)).ToSharedRef();
295     Объявляет — TSharedRef<IPropertyHandle> ViewRotationProperty = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityCameraFrame, ViewRotation)).ToSharedRef();
296     Объявляет — TSharedRef<IPropertyHandle> ViewFOVProperty = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityCameraFrame, CameraViewFOV)).ToSharedRef();
297     Объявляет — TSharedRef<IPropertyHandle> ViewLookAtProperty = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityCameraFrame, LookAtLocation)).ToSharedRef();
298     Объявляет — TSharedRef<IPropertyHandle> ViewModeProperty = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityCameraFrame, ViewMode)).ToSharedRef();
299     Объявляет — TSharedRef<IPropertyHandle> FixedEV100Property = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityCameraFrame, FixedEV100)).ToSharedRef();
301     Объявляет — IDetailGroup& CameraGroup = InChildBuilder.AddGroup(TEXT("CameraGroupName"), LOCTEXT("CameraGroupLabel", "Camera Transform"));
303     Объявляет — const float ValueContentWidth = 125.0f * 3.0f;
305     Операция — CameraGroup.AddWidgetRow() .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("CameraLocationLabel", "Location")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(ValueContentWidth) .MaxDesiredWidth(ValueContentWidth) [ MakeNumericVectorInputBoxWidget(ViewLocationProperty, NavigationLockedProperty, ETransformField::Location) ]
319     Операция — CameraGroup.AddWidgetRow() .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("CameraRotationLabel", "Rotation")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(ValueContentWidth) .MaxDesiredWidth(ValueContentWidth) [ MakeNumericVectorInputBoxWidget(ViewRotationProperty, NavigationLockedProperty, ETransformField::Rotation) ]
333     Операция — CameraGroup.AddWidgetRow() .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("CameraOrbitPivotLabel", "Orbit Pivot")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(ValueContentWidth) .MaxDesiredWidth(ValueContentWidth) [ MakeNumericVectorInputBoxWidget(ViewLookAtProperty, NavigationLockedProperty, ETransformField::Location) ]
348     Вызывает InChildBuilder.AddProperty(ViewFOVProperty)
349     Вызывает InChildBuilder.AddProperty(ViewModeProperty)
350     Вызывает InChildBuilder.AddProperty(FixedEV100Property)
352   Иначе
352     Если (UMetaHumanIdentityFootageFrame* FootageFrame = Cast<UMetaHumanIdentityFootageFrame>(PromotedFrameObject))
354       Вызывает InChildBuilder.AddProperty(IsHeadAlignmentSetProperty)
355       Вызывает InChildBuilder.AddProperty(HeadAlignmentProperty)
```

<a id="sym-481206"></a>

## FMetaHumanIdentityPromotedFramePropertyCustomization::GetAxisValue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 360 · function

```
TOptional<FVector::FReal> FMetaHumanIdentityPromotedFramePropertyCustomization::GetAxisValue(TSharedRef<IPropertyHandle> InPropertyHandle,ETransformField InField,EAxis::Type InAxis) const
```

AST · строки 360–394

```
362 Объявляет — TOptional<FVector::FReal> Result;
364 Если (InPropertyHandle->IsValidHandle())
366   Выбор ветви — switch (InField)
368     Ветка ETransformField::Location
370       Объявляет — FVector Location = FVector::ZeroVector;
371       Если (InPropertyHandle->GetValue(Location) == FPropertyAccess::Success)
373         Записывает в Result значение Location.GetComponentForAxis(InAxis)
375       Выходит из ближайшего цикла или switch — break;
378     Ветка ETransformField::Rotation
380       Объявляет — FRotator Rotator = FRotator::ZeroRotator;
381       Если (InPropertyHandle->GetValue(Rotator) == FPropertyAccess::Success)
383         Записывает в Result значение Rotator.GetComponentForAxis(InAxis)
385       Выходит из ближайшего цикла или switch — break;
388     Ветка default
389       Выходит из ближайшего цикла или switch — break;
393 Возвращает Result
```

<a id="sym-481207"></a>

## FMetaHumanIdentityPromotedFramePropertyCustomization::SetAxisValue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 396 · function

```
void FMetaHumanIdentityPromotedFramePropertyCustomization::SetAxisValue(FVector::FReal InNewValue,TSharedRef<IPropertyHandle> InPropertyHandle,ETransformField InField,EAxis::Type InAxis) const
```

AST · строки 396–429

```
398 Если (InPropertyHandle->IsValidHandle())
400   Выбор ветви — switch (InField)
403     Ветка ETransformField::Location
405       Объявляет — FVector Vector = FVector::ZeroVector;
406       Если (InPropertyHandle->GetValue(Vector) == FPropertyAccess::Success)
408         Вызывает Vector.SetComponentForAxis(InAxis, InNewValue)
409         Вызывает InPropertyHandle->SetValue(Vector)
411       Выходит из ближайшего цикла или switch — break;
414     Ветка ETransformField::Rotation
416       Объявляет — FRotator Rotator = FRotator::ZeroRotator;
417       Если (InPropertyHandle->GetValue(Rotator) == FPropertyAccess::Success)
419         Вызывает Rotator.SetComponentForAxis(InAxis, InNewValue)
420         Вызывает InPropertyHandle->SetValue(Rotator)
422       Выходит из ближайшего цикла или switch — break;
425     Ветка default
426       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-481208"></a>

## FMetaHumanIdentityPromotedFramePropertyCustomization::CanEditCameraTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 431 · function

```
bool FMetaHumanIdentityPromotedFramePropertyCustomization::CanEditCameraTransform(TSharedRef<IPropertyHandle> InNavigationLockedHandle) const
```

AST · строки 431–436

```
433 Объявляет — bool bIsLocked = false;
434 Вызывает InNavigationLockedHandle->GetValue(bIsLocked)
435 Возвращает !bIsLocked
```

<a id="sym-481209"></a>

## FMetaHumanIdentityPromotedFramePropertyCustomization::MakeNumericVectorInputBoxWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 438 · function

```
TSharedRef<SWidget> FMetaHumanIdentityPromotedFramePropertyCustomization::MakeNumericVectorInputBoxWidget(TSharedRef<IPropertyHandle> InPropertyHandle,TSharedRef<IPropertyHandle> InIsEnabledProperty,ETransformField InField) const
```

AST · строки 438–475

```
440 Выбор ветви — switch (InField)
442   Ветка ETransformField::Location
443     Возвращает SNew(SNumericVectorInputBox<FVector::FReal>) .X(this, &FMetaHumanIdentityPromotedFramePropertyCustomization::GetAxisValue, InPropertyHandle, ETransformField::Location, EAxis::X) .Y(this, &FMetaHumanIdentityPromotedFramePropertyCustomization::GetAxisValue, InPropertyHandle, ETransformField::Location, EAxis::Y) .Z(this, &FMetaHumanIdentityPromotedFramePropertyCustomization::GetAxisValue, InPropertyHandle, ETransformField::Location, EAxis::Z) .OnXChanged(this, &FMetaHumanIdentityPromotedFramePropertyCustomization::SetAxisValue, InPropertyHandle, ETransformField::Location, EAxis::X) .OnYChanged(this, &FMetaHumanIdentityPromotedFramePropertyCustomization::SetAxisValue, InPropertyHandle, ETransformField::Location, EAxis::Y) .OnZChanged(this, &FMetaHumanIdentityPromotedFramePropertyCustomization::SetAxisValue, InPropertyHandle, ETransformField::Location, EAxis::Z) .IsEnabled(this, &FMetaHumanIdentityPromotedFramePropertyCustomization::CanEditCameraTransform, InIsEnabledProperty) .Font(IDetailLayoutBuilder::GetDetailFont()) .bColorAxisLabels(true) .AllowSpin(true) .SpinDelta(1.0f)
456   Ветка ETransformField::Rotation
457     Возвращает SNew(SNumericRotatorInputBox<FRotator::FReal>) .Roll(this, &FMetaHumanIdentityPromotedFramePropertyCustomization::GetAxisValue, InPropertyHandle, ETransformField::Rotation, EAxis::X) .Pitch(this, &FMetaHumanIdentityPromotedFramePropertyCustomization::GetAxisValue, InPropertyHandle, ETransformField::Rotation, EAxis::Y) .Yaw(this, &FMetaHumanIdentityPromotedFramePropertyCustomization::GetAxisValue, InPropertyHandle, ETransformField::Rotation, EAxis::Z) .OnRollChanged(this, &FMetaHumanIdentityPromotedFramePropertyCustomization::SetAxisValue, InPropertyHandle, ETransformField::Rotation, EAxis::X) .OnPitchChanged(this, &FMetaHumanIdentityPromotedFramePropertyCustomization::SetAxisValue, InPropertyHandle, ETransformField::Rotation, EAxis::Y) .OnYawChanged(this, &FMetaHumanIdentityPromotedFramePropertyCustomization::SetAxisValue, InPropertyHandle, ETransformField::Rotation, EAxis::Z) .IsEnabled(this, &FMetaHumanIdentityPromotedFramePropertyCustomization::CanEditCameraTransform, InIsEnabledProperty) .Font(IDetailLayoutBuilder::GetDetailFont()) .bColorAxisLabels(true) .AllowSpin(true)
469   Ветка default
470     Выходит из ближайшего цикла или switch — break;
473 Возвращает SNew(STextBlock) .Text(LOCTEXT("InvalidFieldText", "Invalid value for ETransformField"))
```

<a id="sym-481210"></a>

## FMetaHumanIdentityPoseCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 480 · function

```
TSharedRef<IDetailCustomization> FMetaHumanIdentityPoseCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMetaHumanIdentityPoseCustomization{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–483

```
482 Возвращает MakeShareable(new FMetaHumanIdentityPoseCustomization{})
```

<a id="sym-481211"></a>

## FMetaHumanIdentityPoseCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 485 · function

```
void FMetaHumanIdentityPoseCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 485–576

```
487 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
488 Вызывает InDetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
490 Если (!ObjectsBeingCustomized.IsEmpty() && ObjectsBeingCustomized[0].IsValid())
492   Если (UMetaHumanIdentityPose* Pose = Cast<UMetaHumanIdentityPose>(ObjectsBeingCustomized[0]))
494     Если (Pose->PoseType != EIdentityPoseType::Neutral)
496       Объявляет — TSharedRef<IPropertyHandle> FitEyesProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityPose, bFitEyes));
498       Вызывает FitEyesProperty->MarkHiddenByCustomization()
501     Если (Pose->PoseType != EIdentityPoseType::Teeth)
503       Объявляет — TSharedRef<IPropertyHandle> ManualTeethOffsetProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityPose, ManualTeethDepthOffset));
504       Вызывает ManualTeethOffsetProperty->MarkHiddenByCustomization()
507     Объявляет — TSharedRef<IPropertyHandle> TimecodeAlignmentProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityPose, TimecodeAlignment));
508     Объявляет — IDetailPropertyRow* TimecodeAlignmentRow = InDetailBuilder.EditDefaultProperty(TimecodeAlignmentProperty);
509     Вызывает check(TimecodeAlignmentRow)
511     Объявляет — TSharedPtr<SWidget> NameWidget;
512     Объявляет — TSharedPtr<SWidget> ValueWidget;
514     Вызывает TimecodeAlignmentRow->GetDefaultWidgets(NameWidget, ValueWidget)
516     Операция — TimecodeAlignmentRow->CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0.0f) [ SNew(SBox) .IsEnabled_Lambda([Pose]() { UCaptureData* CaptureData = Pose->GetCaptureData(); return CaptureData && CaptureData->IsA<UFootageCaptureData>(); }) [ ValueWidget.ToSharedRef() ] ]
536     Объявляет — TSharedRef<IPropertyHandle> CameraProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityPose, Camera));
537     Объявляет — IDetailPropertyRow* CameraRow = InDetailBuilder.EditDefaultProperty(CameraProperty);
538     Вызывает check(CameraRow)
540     Вызывает CameraRow->GetDefaultWidgets(NameWidget, ValueWidget)
542     Объявляет — TSharedRef<SMetaHumanCameraCombo> CameraCombo = SNew(SMetaHumanCameraCombo, &Pose->CameraNames, &Pose->Camera, Pose, CameraProperty.ToSharedPtr());
543     Вызывает Pose->OnCaptureDataChanged().AddSP(CameraCombo, &SMetaHumanCameraCombo::HandleSourceDataChanged)
545     Операция — CameraRow->CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0.0f) [ SNew(SBox) .IsEnabled_Lambda([Pose]() { UCaptureData* CaptureData = Pose->GetCaptureData(); return CaptureData && CaptureData->IsA<UFootageCaptureData>(); }) [ CameraCombo ] ]
567 Объявляет — IDetailCategoryBuilder& PoseCategory = InDetailBuilder.EditCategory(TEXT("Pose"));
568 Объявляет — IDetailCategoryBuilder& TargetCategory = InDetailBuilder.EditCategory(TEXT("Target"));
569 Объявляет — IDetailCategoryBuilder& TrackersCategory = InDetailBuilder.EditCategory(TEXT("Trackers"));
570 Объявляет — IDetailCategoryBuilder& FramePromotionCategory = InDetailBuilder.EditCategory(TEXT("Frame Promotion"));
572 Вызывает PoseCategory.SetSortOrder(1000)
573 Вызывает TrackersCategory.SetSortOrder(1001)
574 Вызывает TargetCategory.SetSortOrder(1002)
575 Вызывает FramePromotionCategory.SetSortOrder(1003)
```

<a id="sym-481212"></a>

## FMetaHumanIdentityPoseCustomization::CustomizeDetails::__anon6b63f8120202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 527 · function

```
FMetaHumanIdentityPoseCustomization::CustomizeDetails::__anon6b63f8120202()
```

Лямбда AST · строки 527–530

```
526 Захват лямбды — [Pose]
528 Объявляет — UCaptureData* CaptureData = Pose->GetCaptureData();
529 Возвращает CaptureData && CaptureData->IsA<UFootageCaptureData>()
```

<a id="sym-481213"></a>

## FMetaHumanIdentityPoseCustomization::CustomizeDetails::__anon6b63f8120302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 556 · function

```
FMetaHumanIdentityPoseCustomization::CustomizeDetails::__anon6b63f8120302()
```

Лямбда AST · строки 556–559

```
555 Захват лямбды — [Pose]
557 Объявляет — UCaptureData* CaptureData = Pose->GetCaptureData();
558 Возвращает CaptureData && CaptureData->IsA<UFootageCaptureData>()
```

<a id="sym-481214"></a>

## FMetaHumanIdentityBodyCustomization::FMetaHumanIdentityBodyCustomization

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 581 · function

```
FMetaHumanIdentityBodyCustomization::FMetaHumanIdentityBodyCustomization()
```

AST · строки 581–604

```
584 Вызывает BodyTypes.Emplace(MakeShareable(new FMetaHumanIdentityBodyType(0, FMetaHumanIdentityStyle::Get().GetBrush("Identity.Body.000"))))
585 Вызывает BodyTypes.Emplace(MakeShareable(new FMetaHumanIdentityBodyType(1, FMetaHumanIdentityStyle::Get().GetBrush("Identity.Body.001"))))
586 Вызывает BodyTypes.Emplace(MakeShareable(new FMetaHumanIdentityBodyType(2, FMetaHumanIdentityStyle::Get().GetBrush("Identity.Body.010"))))
587 Вызывает BodyTypes.Emplace(MakeShareable(new FMetaHumanIdentityBodyType(3, FMetaHumanIdentityStyle::Get().GetBrush("Identity.Body.011"))))
588 Вызывает BodyTypes.Emplace(MakeShareable(new FMetaHumanIdentityBodyType(4, FMetaHumanIdentityStyle::Get().GetBrush("Identity.Body.020"))))
589 Вызывает BodyTypes.Emplace(MakeShareable(new FMetaHumanIdentityBodyType(5, FMetaHumanIdentityStyle::Get().GetBrush("Identity.Body.021"))))
591 Вызывает BodyTypes.Emplace(MakeShareable(new FMetaHumanIdentityBodyType(0, FMetaHumanIdentityStyle::Get().GetBrush("Identity.Body.100"))))
592 Вызывает BodyTypes.Emplace(MakeShareable(new FMetaHumanIdentityBodyType(1, FMetaHumanIdentityStyle::Get().GetBrush("Identity.Body.101"))))
593 Вызывает BodyTypes.Emplace(MakeShareable(new FMetaHumanIdentityBodyType(2, FMetaHumanIdentityStyle::Get().GetBrush("Identity.Body.110"))))
594 Вызывает BodyTypes.Emplace(MakeShareable(new FMetaHumanIdentityBodyType(3, FMetaHumanIdentityStyle::Get().GetBrush("Identity.Body.111"))))
595 Вызывает BodyTypes.Emplace(MakeShareable(new FMetaHumanIdentityBodyType(4, FMetaHumanIdentityStyle::Get().GetBrush("Identity.Body.120"))))
596 Вызывает BodyTypes.Emplace(MakeShareable(new FMetaHumanIdentityBodyType(5, FMetaHumanIdentityStyle::Get().GetBrush("Identity.Body.121"))))
598 Вызывает BodyTypes.Emplace(MakeShareable(new FMetaHumanIdentityBodyType(0, FMetaHumanIdentityStyle::Get().GetBrush("Identity.Body.200"))))
599 Вызывает BodyTypes.Emplace(MakeShareable(new FMetaHumanIdentityBodyType(1, FMetaHumanIdentityStyle::Get().GetBrush("Identity.Body.201"))))
600 Вызывает BodyTypes.Emplace(MakeShareable(new FMetaHumanIdentityBodyType(2, FMetaHumanIdentityStyle::Get().GetBrush("Identity.Body.210"))))
601 Вызывает BodyTypes.Emplace(MakeShareable(new FMetaHumanIdentityBodyType(3, FMetaHumanIdentityStyle::Get().GetBrush("Identity.Body.211"))))
602 Вызывает BodyTypes.Emplace(MakeShareable(new FMetaHumanIdentityBodyType(4, FMetaHumanIdentityStyle::Get().GetBrush("Identity.Body.220"))))
603 Вызывает BodyTypes.Emplace(MakeShareable(new FMetaHumanIdentityBodyType(5, FMetaHumanIdentityStyle::Get().GetBrush("Identity.Body.221"))))
```

<a id="sym-481215"></a>

## FMetaHumanIdentityBodyCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 606 · function

```
TSharedRef<IDetailCustomization> FMetaHumanIdentityBodyCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMetaHumanIdentityBodyCustomization{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–609

```
608 Возвращает MakeShareable(new FMetaHumanIdentityBodyCustomization{})
```

<a id="sym-481216"></a>

## FMetaHumanIdentityBodyCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 611 · function

```
void FMetaHumanIdentityBodyCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 611–712

```
613 Объявляет — UMetaHumanIdentityBody* Body = nullptr;
616 Если (!InDetailBuilder.GetSelectedObjects().IsEmpty())
618   Записывает в Body значение Cast<UMetaHumanIdentityBody>(InDetailBuilder.GetSelectedObjects()[0].Get())
620   Вызывает Body->OnMetaHumanIdentityBodyChangedDelegate.AddSPLambda(this, [this, Body]() { if (Body && Body->BodyTypeIndex != INDEX_NONE && Body->BodyTypeIndex < BodyTypeSubRangeByHeight.Num()) { TileWidget->SetSelection(BodyTypeSubRangeByHeight[Body->BodyTypeIndex]); } })
630 Операция — InDetailBuilder.EditCategory("Body") .AddCustomRow(LOCTEXT("Detail_Height", "Height")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Detail_Height", "Height")) ] .ValueContent() [ SNew(SSlider) .MinValue(0) .MaxValue(2) .StepSize(1) .MouseUsesStep(true) .Style(&FAppStyle::Get().GetWidgetStyle<FSliderStyle>("AnimBlueprint.AssetPlayerSlider")) .Value_Lambda([Body] { return Body != nullptr ? Body->Height : 1; }) .OnValueChanged_Lambda([this, Body](float NewHeight) { if (Body) { const FScopedTransaction Transaction{ UMetaHumanIdentity::IdentityTransactionContext, LOCTEXT("BodyHeightTransaction", "Change Body Height"), Body }; Body->Modify(); Body->Height = NewHeight; this->SwapThumbnails(Body, NewHeight); FProperty* BoundActorClassProperty = FindFProperty<FProperty>(UMetaHumanIdentityBody::StaticClass(), GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityBody, Height)); FPropertyChangedEvent PropertyEvent(BoundActorClassProperty, EPropertyChangeType::ValueSet); Body->PostEditChangeProperty(PropertyEvent); //setting the Pose Hash is done in PostEditChangeProperty } }) ]
668 Записывает в BodyTypeSubRangeByHeight значение GetBodyTypeSubRangeByHeight(BodyTypes, Body->Height)
671 Операция — InDetailBuilder.EditCategory("Body") .AddCustomRow(LOCTEXT("Detail_BodyType", "Body Type")) .WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 8, 0, 0)) .MaxWidth(300) [ SAssignNew(TileWidget, STileView<TSharedPtr<FMetaHumanIdentityBodyType>>) .ListItemsSource(&BodyTypeSubRangeByHeight) .SelectionMode(ESelectionMode::Single) .ClearSelectionOnClick(false) .ItemAlignment(EListItemAlignment::LeftAligned) .OnGenerateTile_Static(&SMetaHumanIdentityBodyTile::BuildTile) .ItemHeight(137) .ItemWidth(137) .ScrollbarVisibility(EVisibility::Visible) .OnMouseButtonClick_Lambda([Body](TSharedPtr<FMetaHumanIdentityBodyType> BodyType) { if (Body != nullptr) { const FScopedTransaction Transaction{ UMetaHumanIdentity::IdentityTransactionContext, LOCTEXT("BodyTypeTransaction", "Change Body Type"), Body }; Body->Modify(); Body->BodyTypeIndex = BodyType->Index; FProperty* BoundActorClassProperty = FindFProperty<FProperty>(UMetaHumanIdentityBody::StaticClass(), GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityBody, BodyTypeIndex)); FPropertyChangedEvent PropertyEvent(BoundActorClassProperty, EPropertyChangeType::ValueSet); Body->PostEditChangeProperty(PropertyEvent); //setting the Pose Hash is done in PostEditChangeProperty } }) ] ]
708 Если (Body && BodyTypeSubRangeByHeight.Num() > Body->BodyTypeIndex && Body->BodyTypeIndex != INDEX_NONE)
710   Вызывает TileWidget->SetSelection(BodyTypeSubRangeByHeight[Body->BodyTypeIndex])
```

<a id="sym-481217"></a>

## FMetaHumanIdentityBodyCustomization::CustomizeDetails::__anon6b63f8120402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 621 · function

```
FMetaHumanIdentityBodyCustomization::CustomizeDetails::__anon6b63f8120402()
```

Лямбда AST · строки 621–626

```
620 Захват лямбды — [this, Body]
622 Если (Body && Body->BodyTypeIndex != INDEX_NONE && Body->BodyTypeIndex < BodyTypeSubRangeByHeight.Num())
624   Вызывает TileWidget->SetSelection(BodyTypeSubRangeByHeight[Body->BodyTypeIndex])
```

<a id="sym-481218"></a>

## FMetaHumanIdentityBodyCustomization::CustomizeDetails::__anon6b63f8120502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 647 · function

```
FMetaHumanIdentityBodyCustomization::CustomizeDetails::__anon6b63f8120502
```

Лямбда AST · строки 647–649

```
646 Захват лямбды — [Body]
648 Возвращает Body != nullptr ? Body->Height : 1
```

<a id="sym-481219"></a>

## FMetaHumanIdentityBodyCustomization::CustomizeDetails::__anon6b63f8120602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 651 · function

```
FMetaHumanIdentityBodyCustomization::CustomizeDetails::__anon6b63f8120602(float NewHeight)
```

Лямбда AST · строки 651–665

```
650 Захват лямбды — [this, Body]
652 Если (Body)
654   Объявляет — const FScopedTransaction Transaction{ UMetaHumanIdentity::IdentityTransactionContext, LOCTEXT("BodyHeightTransaction", "Change Body Height"), Body };
655   Вызывает Body->Modify()
656   Записывает в Body->Height значение NewHeight
657   Вызывает this->SwapThumbnails(Body, NewHeight)
659   Объявляет — FProperty* BoundActorClassProperty = FindFProperty<FProperty>(UMetaHumanIdentityBody::StaticClass(), GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityBody, Height));
660   Объявляет — FPropertyChangedEvent PropertyEvent(BoundActorClassProperty, EPropertyChangeType::ValueSet);
661   Вызывает Body->PostEditChangeProperty(PropertyEvent)
```

<a id="sym-481220"></a>

## FMetaHumanIdentityBodyCustomization::CustomizeDetails::__anon6b63f8120702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 690 · function

```
FMetaHumanIdentityBodyCustomization::CustomizeDetails::__anon6b63f8120702(TSharedPtr<FMetaHumanIdentityBodyType> BodyType)
```

Лямбда AST · строки 690–703

```
689 Захват лямбды — [Body]
691 Если (Body != nullptr)
693   Объявляет — const FScopedTransaction Transaction{ UMetaHumanIdentity::IdentityTransactionContext, LOCTEXT("BodyTypeTransaction", "Change Body Type"), Body };
694   Вызывает Body->Modify()
695   Записывает в Body->BodyTypeIndex значение BodyType->Index
697   Объявляет — FProperty* BoundActorClassProperty = FindFProperty<FProperty>(UMetaHumanIdentityBody::StaticClass(), GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityBody, BodyTypeIndex));
698   Объявляет — FPropertyChangedEvent PropertyEvent(BoundActorClassProperty, EPropertyChangeType::ValueSet);
699   Вызывает Body->PostEditChangeProperty(PropertyEvent)
```

<a id="sym-481221"></a>

## FMetaHumanIdentityBodyCustomization::SwapThumbnails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 714 · function

```
void FMetaHumanIdentityBodyCustomization::SwapThumbnails(UMetaHumanIdentityBody * Body,int32 NewHeight)
```

AST · строки 714–733

```
716 Записывает в BodyTypeSubRangeByHeight значение GetBodyTypeSubRangeByHeight(BodyTypes, NewHeight)
717 Объявляет — FChildren* Children = TileWidget->GetChildren();
719 Цикл — for (int32 BodyTypeIndex = 0; BodyTypeIndex < BodyTypeSubRangeSize; BodyTypeIndex++)
721   Записывает в BodyTypeSubRangeByHeight[BodyTypeIndex]->ThumbnailBrush значение BodyTypes[NewHeight * BodyTypeSubRangeSize + BodyTypeIndex]->ThumbnailBrush
725 Если (Body != nullptr)
727   Если (Body && Body->BodyTypeIndex != INDEX_NONE && Body->BodyTypeIndex < BodyTypeSubRangeByHeight.Num())
729     Вызывает TileWidget->SetSelection(BodyTypeSubRangeByHeight[Body->BodyTypeIndex])
732 Вызывает TileWidget->RequestListRefresh()
```

<a id="sym-481222"></a>

## FMetaHumanIdentityBodyCustomization::GetBodyTypeSubRangeByHeight

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 735 · function

```
TArray<TSharedPtr<FMetaHumanIdentityBodyType>> FMetaHumanIdentityBodyCustomization::GetBodyTypeSubRangeByHeight(TArray<TSharedPtr<FMetaHumanIdentityBodyType>> & BodyTypesFullRange,int32 Height)
```

AST · строки 735–749

```
739 Объявляет — TArray<TSharedPtr<FMetaHumanIdentityBodyType>> BodyTypeSubRange;
741 Объявляет — int32 BodyTypeSubRangeStart = Height * BodyTypeSubRangeSize;
742 Объявляет — int32 BodyTypeSubRangeEnd = BodyTypeSubRangeSize * (Height + 1);
744 Цикл — for (int BodyTypeIndex = BodyTypeSubRangeStart; BodyTypeIndex < BodyTypeSubRangeEnd; BodyTypeIndex++)
746   Вызывает BodyTypeSubRange.Add(BodyTypesFullRange[BodyTypeIndex])
748 Возвращает BodyTypeSubRange
```

<a id="sym-481223"></a>

## FMetaHumanIdentityCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 754 · function

```
TSharedRef<IDetailCustomization> FMetaHumanIdentityCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMetaHumanIdentityCustomization{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 754–757

```
756 Возвращает MakeShareable(new FMetaHumanIdentityCustomization{})
```

<a id="sym-481224"></a>

## FMetaHumanIdentityCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 759 · function

```
void FMetaHumanIdentityCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 759–762

```
761 Вызывает InDetailBuilder.EditCategory(TEXT("MetaHuman Identity"), LOCTEXT("MetaHumanIdentity", "MetaHuman Identity"))
```

<a id="sym-481225"></a>

## FMetaHumanTemplateMeshCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 767 · function

```
TSharedRef<IDetailCustomization> FMetaHumanTemplateMeshCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMetaHumanTemplateMeshCustomization{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–770

```
769 Возвращает MakeShareable(new FMetaHumanTemplateMeshCustomization{})
```

<a id="sym-481226"></a>

## FMetaHumanTemplateMeshCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 772 · function

```
void FMetaHumanTemplateMeshCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 772–826

```
774 Объявляет — const int32 NumMaskPresets = 4;
776 Объявляет — UMetaHumanTemplateMesh* Mesh = nullptr;
777 Объявляет — IDetailCategoryBuilder& MaskCategory = InDetailBuilder.EditCategory(TEXT("Mask Painting"));
778 Объявляет — TSharedPtr<SHorizontalBox> ButtonBar;
781 Если (!InDetailBuilder.GetSelectedObjects().IsEmpty())
783   Записывает в Mesh значение Cast<UMetaHumanTemplateMesh>(InDetailBuilder.GetSelectedObjects()[0].Get())
787 Операция — MaskCategory.AddCustomRow(LOCTEXT("Detail_MaskPainting", "Mask Painting")) .WholeRowContent() [ SAssignNew(ButtonBar, SHorizontalBox) ]
794 Цикл — for (int32 MaskIndex = 0; MaskIndex < NumMaskPresets; MaskIndex++)
796   Объявляет — const FName ThumbnailName = FName(FString::Format(TEXT("Identity.Mask.{0}"), { FString::FromInt(MaskIndex) }));
798   Операция — ButtonBar->AddSlot() //.AutoWidth() .FillWidth(1) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) .UserSpecifiedScale(1.0f) [ SNew(SButton) .ContentPadding(0) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([Mesh, MaskIndex]() { if (Mesh != nullptr) { Mesh->MaskPreset = MaskIndex; } return FReply::Handled(); }) [ SNew(SImage) .Image(FMetaHumanIdentityStyle::Get().GetBrush(ThumbnailName)) ] ] ]
825 Вызывает MaskCategory.SetSortOrder(1000)
```

<a id="sym-481227"></a>

## FMetaHumanTemplateMeshCustomization::CustomizeDetails::__anon6b63f8120802

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 810 · function

```
FMetaHumanTemplateMeshCustomization::CustomizeDetails::__anon6b63f8120802()
```

Лямбда AST · строки 810–816

```
809 Захват лямбды — [Mesh, MaskIndex]
811 Если (Mesh != nullptr)
813   Записывает в Mesh->MaskPreset значение MaskIndex
815 Возвращает FReply::Handled()
```

<a id="sym-481228"></a>

## FMetaHumanTemplateMeshComponentCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 831 · function

```
TSharedRef<IDetailCustomization> FMetaHumanTemplateMeshComponentCustomization::MakeInstance()
```

AST · строки 831–834

```
833 Возвращает MakeShared<FMetaHumanTemplateMeshComponentCustomization>()
```

<a id="sym-481229"></a>

## FMetaHumanTemplateMeshComponentCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 836 · function

```
void FMetaHumanTemplateMeshComponentCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 836–849

```
838 Объявляет — TArray<FName> CategoriesList;
839 Вызывает InDetailBuilder.GetCategoryNames(CategoriesList)
842 Перебор — for (const FName& CategoryName : CategoriesList)
844   Если (CategoryName != TEXT("Preview"))
846     Вызывает InDetailBuilder.HideCategory(CategoryName)
```

<a id="sym-481230"></a>

## FMetaHumanIdentityFaceCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 855 · function

```
TSharedRef<IDetailCustomization> FMetaHumanIdentityFaceCustomization::MakeInstance()
```

AST · строки 855–858

```
857 Возвращает MakeShared<FMetaHumanIdentityFaceCustomization>()
```

<a id="sym-481231"></a>

## FMetaHumanIdentityFaceCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.cpp, строка 860 · function

```
void FMetaHumanIdentityFaceCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 860–888

```
862 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
863 Вызывает InDetailBuilder.GetObjectsBeingCustomized(SelectedObjects)
865 Если (SelectedObjects.Num() > 0)
867   Если (UMetaHumanIdentityFace* Face = Cast<UMetaHumanIdentityFace>(SelectedObjects[0].Get()))
869     Объявляет — bool bIsFootageData = false;
870     Объявляет — UMetaHumanIdentityPose* NeutralPose = Face->FindPoseByType(EIdentityPoseType::Neutral);
871     Если (NeutralPose && NeutralPose->GetCaptureData() && NeutralPose->GetCaptureData()->IsA<UFootageCaptureData>())
873       Записывает в bIsFootageData значение true
876     Объявляет — bool bDepthProcessingEnabled = IPluginManager::Get().FindEnabledPlugin("MetaHumanDepthProcessing").IsValid();
879     Если (!bIsFootageData || !bDepthProcessingEnabled)
881       Объявляет — TSharedRef<IPropertyHandle> MinimumDepthMapFaceCoverageProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityFace, MinimumDepthMapFaceCoverage));
882       Объявляет — TSharedRef<IPropertyHandle> MinimumDepthMapFaceWidthProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityFace, MinimumDepthMapFaceWidth));
883       Вызывает MinimumDepthMapFaceCoverageProperty->MarkHiddenByCustomization()
884       Вызывает MinimumDepthMapFaceWidthProperty->MarkHiddenByCustomization()
```

<a id="sym-481232"></a>

## FMetaHumanIdentityPromotedFramePropertyCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 22 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMetaHumanIdentityPromotedFramePropertyCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0482.md#sym-481203)

<a id="sym-481233"></a>

## FMetaHumanIdentityPromotedFramePropertyCustomization::CustomizeHeader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 25 · prototype

```
void FMetaHumanIdentityPromotedFramePropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0482.md#sym-481204)

Комментарий исходника

```
~ IPropertyTypeCustomization interface
```

<a id="sym-481234"></a>

## FMetaHumanIdentityPromotedFramePropertyCustomization::CustomizeChildren

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 26 · prototype

```
void FMetaHumanIdentityPromotedFramePropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0482.md#sym-481205)

<a id="sym-481235"></a>

## FMetaHumanIdentityPromotedFramePropertyCustomization::GetAxisValue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 36 · prototype

```
TOptional<FVector::FReal> FMetaHumanIdentityPromotedFramePropertyCustomization::GetAxisValue(TSharedRef<IPropertyHandle> InPropertyHandle,ETransformField InField,EAxis::Type InAxis) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481206)

Комментарий исходника

```
Get the axis value of the given PropertyHandle
```

<a id="sym-481236"></a>

## FMetaHumanIdentityPromotedFramePropertyCustomization::SetAxisValue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 39 · prototype

```
void FMetaHumanIdentityPromotedFramePropertyCustomization::SetAxisValue(FVector::FReal InNewValue,TSharedRef<IPropertyHandle> InPropertyHandle,ETransformField InField,EAxis::Type InAxis) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481207)

Комментарий исходника

```
Sets the axis value of given PropertyHandle
```

<a id="sym-481237"></a>

## FMetaHumanIdentityPromotedFramePropertyCustomization::CanEditCameraTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 42 · prototype

```
bool FMetaHumanIdentityPromotedFramePropertyCustomization::CanEditCameraTransform(TSharedRef<IPropertyHandle> InNavigationLockedHandle) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481208)

Комментарий исходника

```
Whether or not the camera transform can be edited based on the NavigationLocked property
```

<a id="sym-481238"></a>

## FMetaHumanIdentityPromotedFramePropertyCustomization::MakeNumericVectorInputBoxWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 50 · prototype

```
TSharedRef<SWidget> FMetaHumanIdentityPromotedFramePropertyCustomization::MakeNumericVectorInputBoxWidget(TSharedRef<IPropertyHandle> InPropertyHandle,TSharedRef<IPropertyHandle> InIsEnabledProperty,ETransformField InField) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481209)

Комментарий исходника

```
Create a SNumericVectorInputBox widget for the given property handle
@param InPropertyHandle The property handle to read and write values to
@param InIsEnabledProperty The property handle used to enable/disable the widget
@param InField If the field represents a location or rotation value
```

<a id="sym-481239"></a>

## FMetaHumanIdentityPoseCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 63 · prototype

```
TSharedRef<IDetailCustomization> FMetaHumanIdentityPoseCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0482.md#sym-481210)

<a id="sym-481240"></a>

## FMetaHumanIdentityPoseCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 66 · prototype

```
void FMetaHumanIdentityPoseCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0482.md#sym-481211)

Комментарий исходника

```
~ IDetailCustomization interface
```

<a id="sym-481241"></a>

## FMetaHumanIdentityBodyType::FMetaHumanIdentityBodyType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 77 · function

```
FMetaHumanIdentityBodyType::FMetaHumanIdentityBodyType(int32 InIndex,const FSlateBrush * InThumbnailBrush)
```

AST · строки 77–80

```
78 Инициализирует — : Index(InIndex) , ThumbnailBrush(InThumbnailBrush)
80 Пустое тело функции.
```

<a id="sym-481242"></a>

## FMetaHumanIdentityBodyCustomization::FMetaHumanIdentityBodyCustomization

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 91 · prototype

```
FMetaHumanIdentityBodyCustomization::FMetaHumanIdentityBodyCustomization()
```

[Разбор связанной реализации](symbols-0482.md#sym-481214)

<a id="sym-481243"></a>

## FMetaHumanIdentityBodyCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 93 · prototype

```
TSharedRef<IDetailCustomization> FMetaHumanIdentityBodyCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0482.md#sym-481215)

<a id="sym-481244"></a>

## FMetaHumanIdentityBodyCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 96 · prototype

```
void FMetaHumanIdentityBodyCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0482.md#sym-481216)

Комментарий исходника

```
~ IDetailCustomization interface
```

<a id="sym-481245"></a>

## FMetaHumanIdentityBodyCustomization::SwapThumbnails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 100 · prototype

```
void FMetaHumanIdentityBodyCustomization::SwapThumbnails(UMetaHumanIdentityBody * Body,int32 NewHeight)
```

[Разбор связанной реализации](symbols-0482.md#sym-481221)

<a id="sym-481246"></a>

## FMetaHumanIdentityBodyCustomization::GetBodyTypeSubRangeByHeight

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 102 · prototype

```
TArray<TSharedPtr<FMetaHumanIdentityBodyType>> FMetaHumanIdentityBodyCustomization::GetBodyTypeSubRangeByHeight(TArray<TSharedPtr<FMetaHumanIdentityBodyType>> & BodyTypesFullRange,int32 Height)
```

[Разбор связанной реализации](symbols-0482.md#sym-481222)

<a id="sym-481247"></a>

## FMetaHumanIdentityFaceCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 121 · prototype

```
TSharedRef<IDetailCustomization> FMetaHumanIdentityFaceCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0482.md#sym-481230)

<a id="sym-481248"></a>

## FMetaHumanIdentityFaceCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 124 · prototype

```
void FMetaHumanIdentityFaceCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0482.md#sym-481231)

Комментарий исходника

```
~ IDetailCustomization interface
```

<a id="sym-481249"></a>

## FMetaHumanIdentityCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 139 · prototype

```
TSharedRef<IDetailCustomization> FMetaHumanIdentityCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0482.md#sym-481223)

<a id="sym-481250"></a>

## FMetaHumanIdentityCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 142 · prototype

```
void FMetaHumanIdentityCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0482.md#sym-481224)

Комментарий исходника

```
~ IDetailCustomization interface
```

<a id="sym-481251"></a>

## FMetaHumanTemplateMeshCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 152 · prototype

```
TSharedRef<IDetailCustomization> FMetaHumanTemplateMeshCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0482.md#sym-481225)

<a id="sym-481252"></a>

## FMetaHumanTemplateMeshCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 155 · prototype

```
void FMetaHumanTemplateMeshCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0482.md#sym-481226)

Комментарий исходника

```
~ IDetailCustomization interface
```

<a id="sym-481253"></a>

## FMetaHumanTemplateMeshComponentCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 169 · prototype

```
TSharedRef<IDetailCustomization> FMetaHumanTemplateMeshComponentCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0482.md#sym-481228)

<a id="sym-481254"></a>

## FMetaHumanTemplateMeshComponentCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Customizations/MetaHumanIdentityPoseCustomizations.h, строка 172 · prototype

```
void FMetaHumanTemplateMeshComponentCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0482.md#sym-481229)

Комментарий исходника

```
~Begin IDetailCustomization interface
```

<a id="sym-481255"></a>

## UMetaHumanIdentityAssetEditor::GetObjectsToEdit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditor.cpp, строка 9 · function

```
void UMetaHumanIdentityAssetEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

Передаёт управление InObjectsToEdit.Add с аргументами ObjectToEdit. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает InObjectsToEdit.Add(ObjectToEdit)
```

<a id="sym-481256"></a>

## UMetaHumanIdentityAssetEditor::CreateToolkit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditor.cpp, строка 14 · function

```
TSharedPtr<FBaseAssetToolkit> UMetaHumanIdentityAssetEditor::CreateToolkit()
```

AST · строки 14–17

```
16 Возвращает MakeShared<FMetaHumanIdentityAssetEditorToolkit>(this)
```

<a id="sym-481257"></a>

## UMetaHumanIdentityAssetEditor::SetObjectToEdit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditor.cpp, строка 19 · function

```
void UMetaHumanIdentityAssetEditor::SetObjectToEdit(UObject * InObject)
```

AST · строки 19–22

```
21 Записывает в ObjectToEdit значение CastChecked<UMetaHumanIdentity>(InObject)
```

<a id="sym-481258"></a>

## UMetaHumanIdentityAssetEditor::GetObjectsToEdit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditor.h, строка 16 · prototype

```
void UMetaHumanIdentityAssetEditor::GetObjectsToEdit(TArray<UObject * > & InObjectsToEdit)
```

[Разбор связанной реализации](symbols-0482.md#sym-481255)

<a id="sym-481259"></a>

## UMetaHumanIdentityAssetEditor::CreateToolkit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditor.h, строка 17 · prototype

```
TSharedPtr<FBaseAssetToolkit> UMetaHumanIdentityAssetEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-0482.md#sym-481256)

<a id="sym-481260"></a>

## UMetaHumanIdentityAssetEditor::SetObjectToEdit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditor.h, строка 19 · prototype

```
void UMetaHumanIdentityAssetEditor::SetObjectToEdit(UObject * InObject)
```

[Разбор связанной реализации](symbols-0482.md#sym-481257)

<a id="sym-481261"></a>

## FMetaHumanIdentityAssetEditorToolkit::FMetaHumanIdentityAssetEditorToolkit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 87 · function

```
FMetaHumanIdentityAssetEditorToolkit::FMetaHumanIdentityAssetEditorToolkit(UAssetEditor * InOwningAssetEditor)
```

AST · строки 87–157

```
88 Инициализирует — : FMetaHumanToolkitBase{ InOwningAssetEditor }
91 Объявляет — TArray<UObject*> ObjectsToEdit;
92 Вызывает OwningAssetEditor->GetObjectsToEdit(ObjectsToEdit)
93 Вызывает check(!ObjectsToEdit.IsEmpty() && ObjectsToEdit[0] != nullptr)
95 Записывает в Identity значение CastChecked<UMetaHumanIdentity>(ObjectsToEdit[0])
97 Вызывает LoadGenericFaceContourTracker()
100 Вызывает FMetaHumanIdentityEditorCommands::Register()
102 Записывает в LandmarkConfigHelper значение MakeShared<FLandmarkConfigIdentityHelper>()
104 Объявляет — const FString LayoutString = TEXT("Standalone_MetaHumanIdentityAssetEditorToolkit_Layout_v1");
105 Записывает в StandaloneDefaultLayout значение FTabManager::NewLayout(FName{ LayoutString }) ->AddArea ( // Create a vertical area and spawn the toolbar FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.35f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(PartsTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab(DetailsTabID, ETabState::OpenedTab) ->SetHideTabWell(true) ->AddTab(PreviewSettingsTabId, ETabState::ClosedTab) ->SetHideTabWell(false) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.97f) ->AddTab(ViewportTabID, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(OutlinerTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.1f) ->SetHideTabWell(true) ->AddTab(TimelineTabId, ETabState::OpenedTab) ) )
```

<a id="sym-481262"></a>

## FMetaHumanIdentityAssetEditorToolkit::~FMetaHumanIdentityAssetEditorToolkit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 159 · function

```
FMetaHumanIdentityAssetEditorToolkit::~FMetaHumanIdentityAssetEditorToolkit()
```

AST · строки 159–171

```
161 Если (TimelineSequencer)
163   Вызывает TimelineSequencer->OnMovieSceneDataChanged().RemoveAll(this)
164   Вызывает TimelineSequencer->Close()
167 Если (Identity->OnAutoRigServiceFinishedDelegate.IsBound())
169   Вызывает Identity->OnAutoRigServiceFinishedDelegate.RemoveAll(this)
```

<a id="sym-481263"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetToolkitFName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 173 · function

```
FName FMetaHumanIdentityAssetEditorToolkit::GetToolkitFName() const
```

Возвращает результат TEXT с аргументами "MetaHumanIdentityAssetEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает TEXT("MetaHumanIdentityAssetEditorToolkit")
```

<a id="sym-481264"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetBaseToolkitName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 178 · function

```
FText FMetaHumanIdentityAssetEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "BaseToolkitName", "MetaHuman Identity Asset Editor Toolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает LOCTEXT("BaseToolkitName", "MetaHuman Identity Asset Editor Toolkit")
```

<a id="sym-481265"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetToolkitToolTipText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 183 · function

```
FText FMetaHumanIdentityAssetEditorToolkit::GetToolkitToolTipText() const
```

AST · строки 183–187

```
185 Объявляет — FText AssetName = FText::FromString(Identity->GetName());
186 Возвращает FText::Format(LOCTEXT("IdentityToolkitToolTipTextExtended", "Asset: {0} (MetaHuman Identity)"), AssetName)
```

<a id="sym-481266"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 189 · function

```
FString FMetaHumanIdentityAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 189–192

```
191 Возвращает LOCTEXT("WorldCentricTabPrefix", "MetaHuman").ToString()
```

<a id="sym-481267"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 194 · function

```
FLinearColor FMetaHumanIdentityAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 194–197

```
196 Возвращает FColor::White
```

<a id="sym-481268"></a>

## FMetaHumanIdentityAssetEditorToolkit::RegisterTabSpawners

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 199 · function

```
void FMetaHumanIdentityAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 199–214

```
201 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenuCategory", "MetaHuman Identity"))
203 Вызывает FMetaHumanToolkitBase::RegisterTabSpawners(InTabManager)
205 Вызывает InTabManager->RegisterTabSpawner(PartsTabId, FOnSpawnTab::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::SpawnPartsTab)) .SetDisplayName(LOCTEXT("PartsIdTabName", "Parts")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon{ FMetaHumanIdentityStyle::Get().GetStyleSetName(), TEXT("Identity.Tab.Parts") })
210 Вызывает InTabManager->RegisterTabSpawner(OutlinerTabId, FOnSpawnTab::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::SpawnOutlinerTab)) .SetDisplayName(LOCTEXT("OutlinerTabName", "Markers")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon{ FMetaHumanToolkitStyle::Get().GetStyleSetName(), TEXT("MetaHuman Toolkit.Tabs.Markers") })
```

<a id="sym-481269"></a>

## FMetaHumanIdentityAssetEditorToolkit::UnregisterTabSpawners

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 216 · function

```
void FMetaHumanIdentityAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 216–220

```
218 Вызывает FMetaHumanToolkitBase::UnregisterTabSpawners(InTabManager)
219 Вызывает InTabManager->UnregisterAllTabSpawners()
```

<a id="sym-481270"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleSequencerGlobalTimeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 222 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleSequencerGlobalTimeChanged()
```

AST · строки 222–248

```
224 Вызывает FMetaHumanToolkitBase::HandleSequencerGlobalTimeChanged()
226 Если (SelectedIdentityPose != nullptr && IsUsingFootageData())
228   Вызывает Identity->ViewportSettings->SetFrameTimeForPose(SelectedIdentityPose->PoseType, TimelineSequencer->GetGlobalTime().Time)
231 Объявляет — FText Overlay;
232 Объявляет — UFootageCaptureData* FootageCaptureData = GetFootageCaptureData();
234 Если (FootageCaptureData && !FootageCaptureData->ImageSequences.IsEmpty() && FootageCaptureData->ImageSequences[0] && MediaFrameRanges.Contains(FootageCaptureData->ImageSequences[0]))
237   Объявляет — int32 FrameForExclusionCheck = GetCurrentFrameNumber().Value - MediaFrameRanges[FootageCaptureData->ImageSequences[0]].GetLowerBoundValue().Value;
238   Если (FFrameRange::ContainsFrame(FrameForExclusionCheck, GetFootageCaptureData()->CaptureExcludedFrames))
240     Вызывает UEnum::GetDisplayValueAsText(EFrameRangeType::CaptureExcluded, Overlay)
244 Если (ViewportClient)
246   Вызывает GetMetaHumanIdentityViewportClient()->SetOverlay(Overlay)
```

<a id="sym-481271"></a>

## FMetaHumanIdentityAssetEditorToolkit::AddReferencedObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 250 · function

```
void FMetaHumanIdentityAssetEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 250–264

```
252 Если (Sequence)
254   Вызывает Collector.AddReferencedObject(Sequence)
256 Если (PromotedFrameTexture.Key)
258   Вызывает Collector.AddReferencedObject(PromotedFrameTexture.Key)
260 Если (PromotedFrameTexture.Value)
262   Вызывает Collector.AddReferencedObject(PromotedFrameTexture.Value)
```

<a id="sym-481272"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetReferencerName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 266 · function

```
FString FMetaHumanIdentityAssetEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMetaHumanIdentityAssetEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает TEXT("FMetaHumanIdentityAssetEditorToolkit")
```

<a id="sym-481273"></a>

## FMetaHumanIdentityAssetEditorToolkit::NotifyPostChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 271 · function

```
void FMetaHumanIdentityAssetEditorToolkit::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 271–284

```
273 Вызывает FMetaHumanToolkitBase::NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
275 Если (IdentityPartsEditor.IsValid())
277   Вызывает IdentityPartsEditor->NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
280 Если (PromotedFramesEditorWidget.IsValid())
282   Вызывает PromotedFramesEditorWidget->NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
```

<a id="sym-481274"></a>

## FMetaHumanIdentityAssetEditorToolkit::InitToolMenuContext

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 286 · function

```
void FMetaHumanIdentityAssetEditorToolkit::InitToolMenuContext(struct FToolMenuContext & InMenuContext)
```

AST · строки 286–294

```
288 Вызывает FAssetEditorToolkit::InitToolMenuContext(InMenuContext)
291 Объявляет — TStrongObjectPtr<UMetaHumanIdentityAssetEditorContext> Context(NewObject<UMetaHumanIdentityAssetEditorContext>());
292 Записывает в Context->MetaHumanIdentityAssetEditor значение SharedThis(this)
293 Вызывает InMenuContext.AddObject(Context.Get())
```

<a id="sym-481275"></a>

## FMetaHumanIdentityAssetEditorToolkit::SetEditingObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 296 · function

```
void FMetaHumanIdentityAssetEditorToolkit::SetEditingObject(UObject * InObject)
```

AST · строки 296–303

```
297 Пустое тело функции.
```

<a id="sym-481276"></a>

## FMetaHumanIdentityAssetEditorToolkit::CreateEditorViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 305 · function

```
TSharedPtr<FEditorViewportClient> FMetaHumanIdentityAssetEditorToolkit::CreateEditorViewportClient() const
```

AST · строки 305–310

```
307 Объявляет — TSharedRef<FMetaHumanIdentityViewportClient> IdentityViewportClient = MakeShared<FMetaHumanIdentityViewportClient>(PreviewScene.Get(), Identity);
308 Вызывает IdentityViewportClient->OnCameraStoppedDelegate.AddSP(const_cast<FMetaHumanIdentityAssetEditorToolkit*>(this), &FMetaHumanIdentityAssetEditorToolkit::HandleCameraStopped)
309 Возвращает IdentityViewportClient
```

<a id="sym-481277"></a>

## FMetaHumanIdentityAssetEditorToolkit::CreateWidgets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 312 · function

```
void FMetaHumanIdentityAssetEditorToolkit::CreateWidgets()
```

AST · строки 312–339

```
314 Вызывает FMetaHumanToolkitBase::CreateWidgets()
316 Вызывает SAssignNew(IdentityPartsEditor, SMetaHumanIdentityPartsEditor) .Identity(Identity) .PreviewActor(PreviewActor) .ViewportClient(GetMetaHumanIdentityViewportClient()) .OnIdentityTreeSelectionChanged(this, &FMetaHumanIdentityAssetEditorToolkit::HandleIdentityTreeSelectionChanged) .OnCaptureSourceSelectionChanged(this, &FMetaHumanIdentityAssetEditorToolkit::HandleCaptureDataChanged) .OnIdentityPartRemoved(this, &FMetaHumanIdentityAssetEditorToolkit::HandleIdentityPartRemoved) .OnIdentityPoseAdded(this, &FMetaHumanIdentityAssetEditorToolkit::HandleIdentityPoseAdded) .OnIdentityPoseRemoved(this, &FMetaHumanIdentityAssetEditorToolkit::HandleIdentityPoseRemoved)
326 Вызывает SAssignNew(PromotedFramesEditorWidget, SMetaHumanIdentityPromotedFramesEditor) .ViewportClient(GetMetaHumanIdentityViewportClient()) .Identity(Identity) .CommandList(GetToolkitCommands()) .FrameRange(this, &FMetaHumanIdentityAssetEditorToolkit::GetSequencerPlaybackRange) .IsCurrentFrameValid(this, &FMetaHumanIdentityAssetEditorToolkit::GetIsCurrentFrameValid) .IsTrackingCurrentFrame_Lambda([this] { return Identity->IsFrameTrackingPipelineProcessing(); }) .OnPromotedFrameSelectionChanged(this, &FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameSelectedInPromotedFramesPanel) .OnPromotedFrameAdded(this, &FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameAdded) .OnPromotedFrameRemoved(this, &FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameRemoved) .OnPromotedFrameTrackingModeChanged(this, &FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameTrackingModeChanged)
338 Вызывает PromotedFramesEditorWidget->SetToolTipText(TAttribute<FText>(PromotedFramesEditorWidget.ToSharedRef(), &SMetaHumanIdentityPromotedFramesEditor::GetPromotedFramesContainerTooltip))
```

<a id="sym-481278"></a>

## FMetaHumanIdentityAssetEditorToolkit::CreateWidgets::__anonfcfb10a10102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 332 · function

```
FMetaHumanIdentityAssetEditorToolkit::CreateWidgets::__anonfcfb10a10102
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — [this]
332 Возвращает Identity->IsFrameTrackingPipelineProcessing()
```

<a id="sym-481279"></a>

## FMetaHumanIdentityAssetEditorToolkit::PostInitAssetEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 341 · function

```
void FMetaHumanIdentityAssetEditorToolkit::PostInitAssetEditor()
```

AST · строки 341–380

```
343 Вызывает FMetaHumanToolkitBase::PostInitAssetEditor()
345 Вызывает CreateSceneCaptureComponent()
347 Вызывает ExtendMenu()
348 Вызывает ExtendToolBar()
350 Вызывает Sequence->GetExcludedFrameInfo.BindSP(this, &FMetaHumanIdentityAssetEditorToolkit::GetExcludedFrameInfo)
353 Вызывает GetMetaHumanIdentityViewportClient()->SetTrackerImageSize(UMetaHumanIdentityPromotedFrame::DefaultTrackerImageSize)
355 Если (!Identity->OnAutoRigServiceFinishedDelegate.IsBound())
357   Вызывает Identity->OnAutoRigServiceFinishedDelegate.AddSP(this, &FMetaHumanIdentityAssetEditorToolkit::HandleAutoriggingServiceFinished)
360 Вызывает SetUpEditorForCaptureDataType()
361 Записывает в PromotedFrameTexture.Key значение UTexture2D::CreateTransient(256, 256)
362 Записывает в PromotedFrameTexture.Value значение UTexture2D::CreateTransient(256, 256)
365 Вызывает IdentityPartsEditor->SelectNode(Identity->ViewportSettings->SelectedTreeNode)
368 Если (SelectedIdentityPose != nullptr)
370   Объявляет — constexpr bool bForceNotify = true;
371   Вызывает PromotedFramesEditorWidget->SetSelection(Identity->ViewportSettings->GetSelectedPromotedFrame(SelectedIdentityPose->PoseType), bForceNotify)
374 Если (IModularFeatures::Get().IsModularFeatureAvailable(IPredictiveSolverInterface::GetModularFeatureName()))
376   Записывает в bDepthProcessingEnabled значение true
379 Вызывает GetMetaHumanIdentityViewportClient()->UpdateABVisibility()
```

<a id="sym-481280"></a>

## FMetaHumanIdentityAssetEditorToolkit::SpawnPartsTab

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 382 · function

```
TSharedRef<SDockTab> FMetaHumanIdentityAssetEditorToolkit::SpawnPartsTab(const FSpawnTabArgs & InArgs)
```

AST · строки 382–390

```
384 Возвращает SNew(SDockTab) .Label(LOCTEXT("PartsTabTitle", "Identity Parts")) .ToolTipText(LOCTEXT("IdentityPartsTabTooltip", "MetaHuman Identity Parts Tree View\n\nIn this tab you can add body parts to MetaHuman Identity and Pose data specific to each part.\nClick on the component items in the Tree View to select them in the AB Viewport\nand review their details in the Details tab.\nClick on Pose items to enable their Promoted Frames Timeline (and Footage Timeline in case\nof poses containing footage Capture Data)")) [ IdentityPartsEditor.ToSharedRef() ]
```

<a id="sym-481281"></a>

## FMetaHumanIdentityAssetEditorToolkit::SpawnOutlinerTab

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 392 · function

```
TSharedRef<SDockTab> FMetaHumanIdentityAssetEditorToolkit::SpawnOutlinerTab(const FSpawnTabArgs & InArgs)
```

AST · строки 392–416

```
394 Объявляет — UMetaHumanIdentityPromotedFrame* SelectedPromotedFrame = nullptr;
395 Объявляет — int32 PromotedFrameIndex = INDEX_NONE;
397 Если (PromotedFramesEditorWidget.IsValid())
399   Записывает в SelectedPromotedFrame значение PromotedFramesEditorWidget->GetSelectedPromotedFrame()
401   Если (UMetaHumanIdentityPose* Pose = PromotedFramesEditorWidget->GetIdentityPose())
403     Записывает в PromotedFrameIndex значение Pose->PromotedFrames.IndexOfByKey(SelectedPromotedFrame)
407 Возвращает SNew(SDockTab) .Label(LOCTEXT("OutlinerTabTitle", "Markers")) .ToolTipText(LOCTEXT("IdentityOutlinerTooltip", "Marker Curves\n\nIn this tab you can toggle the visibility of Markers or Marker Groups and whether they are used for solving the MetaHuman Identity\nThe contents of the panel show only when a Pose is selected in MetaHuman Identity Parts tab, and at least one frame is promoted.")) [ SAssignNew(OutlinerWidget, SMetaHumanIdentityOutliner) .LandmarkConfigHelper(LandmarkConfigHelper) .ViewportClient(GetMetaHumanIdentityViewportClient()) .FaceIsConformed(this, &FMetaHumanIdentityAssetEditorToolkit::FaceIsConformed) ]
```

<a id="sym-481282"></a>

## FMetaHumanIdentityAssetEditorToolkit::BindCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 418 · function

```
void FMetaHumanIdentityAssetEditorToolkit::BindCommands()
```

AST · строки 418–491

```
420 Вызывает FMetaHumanToolkitBase::BindCommands()
422 Объявляет — const FMetaHumanIdentityEditorCommands& Commands = FMetaHumanIdentityEditorCommands::Get();
424 Вызывает ToolkitCommands->MapAction(Commands.RigidFitCurrent, FExecuteAction{}, FCanExecuteAction::CreateLambda([] { return false; }))
428 Вызывает ToolkitCommands->MapAction(Commands.RigidFitAll, FExecuteAction{}, FCanExecuteAction::CreateLambda([] { return false; }))
432 Вызывает ToolkitCommands->MapAction(Commands.TrackCurrent, FExecuteAction::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::HandleTrackCurrent), FCanExecuteAction::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::CanTrackCurrent))
436 Вызывает ToolkitCommands->MapAction(Commands.IdentitySolve, FExecuteAction::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::HandleConform), FCanExecuteAction::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::CanConform))
440 Вызывает ToolkitCommands->MapAction(Commands.MeshToMetaHumanDNAOnly, FExecuteAction::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::HandleSubmitToAutoRigging), FCanExecuteAction::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::CanSubmitToAutoRigging))
444 Вызывает ToolkitCommands->MapAction(Commands.ImportDNA, FExecuteAction::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::HandleImportDNA), FCanExecuteAction::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::CanImportDNA))
448 Вызывает ToolkitCommands->MapAction(Commands.ExportDNA, FExecuteAction::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::HandleExportDNA), FCanExecuteAction::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::CanExportDNA))
452 Вызывает ToolkitCommands->MapAction(Commands.FitTeeth, FExecuteAction::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::HandleFitTeeth), FCanExecuteAction::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::CanFitTeeth))
456 Вызывает ToolkitCommands->MapAction(Commands.PrepareForPerformance, FExecuteAction::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::HandlePredictiveSolverTraining), FCanExecuteAction::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::CanRunSolverTraining))
460 Вызывает ToolkitCommands->MapAction(Commands.ResetTemplateMesh, FExecuteAction::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::HandleResetTemplateMesh), FCanExecuteAction::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::CanResetTemplateMesh))
464 Вызывает ToolkitCommands->MapAction(Commands.ExportTemplateMesh, FExecuteAction::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::HandleExportTemplateMeshClicked), FCanExecuteAction::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::CanExportTemplateMesh))
468 Вызывает ABCommandList.MapAction(Commands.ToggleCurrentPose, GetMetaHumanIdentityViewportClient(), &FMetaHumanIdentityViewportClient::ToggleCurrentPoseVisibility, &FMetaHumanIdentityViewportClient::CanExecuteAction, &FMetaHumanIdentityViewportClient::IsCurrentPoseVisible)
474 Вызывает ABCommandList.MapAction(Commands.ToggleConformalMesh, GetMetaHumanIdentityViewportClient(), &FMetaHumanIdentityViewportClient::ToggleConformalMeshVisibility, &FMetaHumanIdentityViewportClient::CanExecuteAction, &FMetaHumanIdentityViewportClient::IsTemplateMeshVisible)
480 Вызывает ABCommandList.MapAction(Commands.ToggleRig, GetMetaHumanIdentityViewportClient(), &FMetaHumanIdentityViewportClient::ToggleRigVisibility, &FMetaHumanIdentityViewportClient::CanExecuteAction, &FMetaHumanIdentityViewportClient::IsRigVisible)
486 Вызывает ABCommandList.MapAction(Commands.TogglePlayback, SharedThis(this), &FMetaHumanIdentityAssetEditorToolkit::HandleTogglePlayback, &FMetaHumanIdentityAssetEditorToolkit::CanTogglePlayback, &FMetaHumanIdentityAssetEditorToolkit::CanTogglePlayback)
```

<a id="sym-481283"></a>

## FMetaHumanIdentityAssetEditorToolkit::BindCommands::__anonfcfb10a10202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 426 · function

```
FMetaHumanIdentityAssetEditorToolkit::BindCommands::__anonfcfb10a10202
```

Лямбда AST · строки 426–426

```
426 Захват лямбды — []
426 Возвращает false
```

<a id="sym-481284"></a>

## FMetaHumanIdentityAssetEditorToolkit::BindCommands::__anonfcfb10a10302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 430 · function

```
FMetaHumanIdentityAssetEditorToolkit::BindCommands::__anonfcfb10a10302
```

Лямбда AST · строки 430–430

```
430 Захват лямбды — []
430 Возвращает false
```

<a id="sym-481285"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetViewportExtraContentWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 493 · function

```
TSharedRef<SWidget> FMetaHumanIdentityAssetEditorToolkit::GetViewportExtraContentWidget()
```

Возвращает результат PromotedFramesEditorWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–496

```
495 Возвращает PromotedFramesEditorWidget.ToSharedRef()
```

<a id="sym-481286"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleGetViewABMenuContents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 498 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleGetViewABMenuContents(EABImageViewMode InViewMode,FMenuBuilder & InMenuBuilder)
```

AST · строки 498–532

```
500 Объявляет — const FMetaHumanIdentityEditorCommands& Commands = FMetaHumanIdentityEditorCommands::Get();
501 Объявляет — const FMetaHumanToolkitCommands& BaseCommands = FMetaHumanToolkitCommands::Get();
503 Объявляет — UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>();
504 Объявляет — const bool bShowNeutral = Face && Face->FindPoseByType(EIdentityPoseType::Neutral);
505 Объявляет — const bool bShowTeeth = Face && Face->FindPoseByType(EIdentityPoseType::Teeth);
507 Вызывает InMenuBuilder.BeginSection(TEXT("GeometryExtensionsHook"), LOCTEXT("GeometrySectionLabel", "Geometry"))
509 Если (bShowNeutral || bShowTeeth)
511   Вызывает InMenuBuilder.AddMenuEntry(Commands.ToggleCurrentPose)
514 Вызывает InMenuBuilder.AddMenuEntry(Commands.ToggleConformalMesh)
515 Вызывает InMenuBuilder.AddMenuEntry(Commands.ToggleRig)
517 Если (IsUsingFootageData())
519   Вызывает InMenuBuilder.AddMenuEntry(BaseCommands.ToggleDepthMesh)
522 Вызывает InMenuBuilder.EndSection()
524 Если (IsUsingFootageData())
526   Вызывает InMenuBuilder.BeginSection(TEXT("ChannelsExtensionHook"), LOCTEXT("FootageExtensionHook", "Video"))
528   Вызывает InMenuBuilder.AddMenuEntry(BaseCommands.ToggleUndistortion)
530   Вызывает InMenuBuilder.EndSection()
```

<a id="sym-481287"></a>

## FMetaHumanIdentityAssetEditorToolkit::ExtendMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 534 · function

```
void FMetaHumanIdentityAssetEditorToolkit::ExtendMenu()
```

AST · строки 534–700

```
536 Объявляет — const FMetaHumanIdentityEditorCommands& Commands = FMetaHumanIdentityEditorCommands::Get();
538 Объявляет — const FName IdentityMenuName = UToolMenus::JoinMenuPaths(GetToolMenuAppName(), TEXT("Identity"));
539 Объявляет — const FName SectionName = UToolMenus::JoinMenuPaths(IdentityMenuName, TEXT("DynamicIdentityMenuSection"));
541 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
543 Если (!ToolMenus->IsMenuRegistered(IdentityMenuName))
545   Объявляет — UToolMenu* IdentityMenu = ToolMenus->RegisterMenu(IdentityMenuName);
547   Вызывает IdentityMenu->AddDynamicSection(SectionName, FNewToolMenuDelegate::CreateLambda([Commands](UToolMenu* InMenu) { UMetaHumanIdentityAssetEditorContext* Context = InMenu->FindContext<UMetaHumanIdentityAssetEditorContext>(); if (Context && Context->MetaHumanIdentityAssetEditor.IsValid()) { FMetaHumanIdentityAssetEditorToolkit* MetaHumanIdentityAssetEditor = Context->MetaHumanIdentityAssetEditor.Pin().Get(); FToolMenuSection& ComponentCreationSection = InMenu->AddSection(TEXT("IdentityMenuComponentCreation"), LOCTEXT("IdentityMenuComponentCreationSection", "Component Creation")); { ComponentCreationSection.AddSubMenu(TEXT("FromMeshSubMenu"), LOCTEXT("FromMeshSubMenuLabel", "Create Components From Mesh"), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetComponentsFromMeshTooltip), FNewToolMenuChoice{ FOnGetContent::CreateSP(MetaHumanIdentityAssetEditor , &FMetaHumanIdentityAssetEditorToolkit::MakeAssetPickerForCaptureDataType, UMeshCaptureData::StaticClass()) }, false, FSlateIcon(TEXT("MetaHumanIdentityStyle"), TEXT("Identity.Tools.ComponentsFromMesh"), TEXT("Identity.Tools.ComponentsFromMesh")) ); ComponentCreationSection.AddSubMenu(TEXT("FromFootageSubMenu"), LOCTEXT("FromFootageSubMenuLabel", "Create Components From Footage"), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetComponentsFromFootageTooltip), FNewToolMenuChoice{ FOnGetContent::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::MakeAssetPickerForCaptureDataType, UFootageCaptureData::StaticClass()) }, false, FSlateIcon(TEXT("MetaHumanIdentityStyle"), TEXT("Identity.Tools.ComponentsFromFootage"), TEXT("Identity.Tools.ComponentsFromFootage")) ); } FToolMenuSection& FramesSection = InMenu->AddSection(TEXT("IdentityMenuFrames"), LOCTEXT("IdentityMenuFramesSection", "Frames")); { FramesSection.AddMenuEntry( Commands.PromoteFrame, Commands.PromoteFrame->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetPromoteFrameButtonTooltip), Commands.PromoteFrame->GetIcon() ); FramesSection.AddMenuEntry( Commands.DemoteFrame, Commands.DemoteFrame->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetDemoteFrameButtonTooltip), Commands.DemoteFrame->GetIcon() ); } FToolMenuSection& TrackingSection = InMenu->AddSection(TEXT("IdentityMenuTrackers"), LOCTEXT("TrackMenuTrackersSection", "Trackers")); { TrackingSection.AddMenuEntry ( Commands.TrackCurrent, Commands.TrackCurrent->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetTrackActiveFrameButtonTooltip), Commands.TrackCurrent->GetIcon() ); } FToolMenuSection& SolveSection = InMenu->AddSection(TEXT("IdentityMenuLocalSolve"), LOCTEXT("IdentityMenuLocalSolveSection", "Local Solve")); { SolveSection.AddMenuEntry ( Commands.IdentitySolve, Commands.IdentitySolve->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetIdentitySolveButtonTooltip), Commands.IdentitySolve->GetIcon() ); } FToolMenuSection& MetaHumanServiceSection = InMenu->AddSection(TEXT("IdentityMenuMetaHumanService"), LOCTEXT("IdentityMenuMetaHumanServiceSection", "MetaHuman Service")); { MetaHumanServiceSection.AddMenuEntry ( Commands.MeshToMetaHumanDNAOnly, Commands.MeshToMetaHumanDNAOnly->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanDNAOnlyButtonTooltip), Commands.MeshToMetaHumanDNAOnly->GetIcon() ); } FToolMenuSection& AdjustmentsSection = InMenu->AddSection(TEXT("IdentityMenuAdjustments"), LOCTEXT("IdentityMenuAdjustmentsSection", "Adjustments")); { AdjustmentsSection.AddMenuEntry ( Commands.FitTeeth, Commands.FitTeeth->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetFitTeethButtonTooltip), Commands.FitTeeth->GetIcon() ); AdjustmentsSection.AddMenuEntry ( Commands.PrepareForPerformance, Commands.PrepareForPerformance->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetPrepareForPerformanceButtonTooltip), Commands.PrepareForPerformance->GetIcon() ); } FToolMenuSection& DNASection = InMenu->AddSection(TEXT("IdentityMenuDNAImportExport"), LOCTEXT("IdentityMenuDNAImportExportSection", "MetaHuman DNA")); { DNASection.AddMenuEntry ( Commands.ImportDNA, Commands.ImportDNA->GetLabel(), Commands.ImportDNA->GetDescription(), Commands.ImportDNA->GetIcon() ); DNASection.AddMenuEntry ( Commands.ExportDNA, Commands.ExportDNA->GetLabel(), Commands.ExportDNA->GetDescription(), Commands.ExportDNA->GetIcon() ); } FToolMenuSection& MeshExportSection = InMenu->AddSection(TEXT("IdentityMeshExport"), LOCTEXT("IdentityMeshExportSection", "Mesh Export")); { MeshExportSection.AddMenuEntry ( Commands.ExportTemplateMesh, Commands.ExportTemplateMesh->GetLabel(), Commands.ExportTemplateMesh->GetDescription(), Commands.ExportTemplateMesh->GetIcon() ); } } }) )
672 Объявляет — const FName IdentityMainMenuName = UToolMenus::JoinMenuPaths(GetToolMenuName(), TEXT("Identity"));
674 Если (!ToolMenus->IsMenuRegistered(IdentityMainMenuName))
676   Вызывает ToolMenus->RegisterMenu(IdentityMainMenuName, IdentityMenuName)
679 Если (UToolMenu* MainMenu = ToolMenus->ExtendMenu(GetToolMenuName()))
681   Объявляет — const FToolMenuInsert MenuInsert{ TEXT("Tools"), EToolMenuInsertType::After };
683   Объявляет — FToolMenuSection& Section = MainMenu->FindOrAddSection(NAME_None);
685   Объявляет — FToolMenuEntry& IdentityEntry = Section.AddSubMenu(TEXT("Identity"), LOCTEXT("IdentityEditorIdentityMenuLabel", "MetaHuman Identity"), LOCTEXT("IdentityEditorIdentityMenuTooltip", "Commands used in MetaHuman Identity workflow"), FNewToolMenuChoice{});
690   Записывает в IdentityEntry.InsertPosition значение MenuInsert
693 Объявляет — const FName AssetMainMenuName = UToolMenus::JoinMenuPaths(GetToolMenuName(), TEXT("Asset"));
694 Если (UToolMenu* AssetMenu = ToolMenus->ExtendMenu(AssetMainMenuName))
696   Объявляет — FToolMenuSection& Section = AssetMenu->AddSection(TEXT("MetaHumanIdentityAssetActions"), LOCTEXT("MetaHumanIdentityAssetActionsSection", "MetaHuman Identity"));
697   Вызывает Section.AddMenuEntry(Commands.ResetTemplateMesh)
699 Вызывает AddTemplateToMetaHumanToAssetMenu()
```

<a id="sym-481288"></a>

## FMetaHumanIdentityAssetEditorToolkit::ExtendMenu::__anonfcfb10a10402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 548 · function

```
FMetaHumanIdentityAssetEditorToolkit::ExtendMenu::__anonfcfb10a10402(UToolMenu* InMenu)
```

Лямбда AST · строки 548–668

```
547 Захват лямбды — [Commands]
549 Объявляет — UMetaHumanIdentityAssetEditorContext* Context = InMenu->FindContext<UMetaHumanIdentityAssetEditorContext>();
550 Если (Context && Context->MetaHumanIdentityAssetEditor.IsValid())
552   Объявляет — FMetaHumanIdentityAssetEditorToolkit* MetaHumanIdentityAssetEditor = Context->MetaHumanIdentityAssetEditor.Pin().Get();
554   Объявляет — FToolMenuSection& ComponentCreationSection = InMenu->AddSection(TEXT("IdentityMenuComponentCreation"), LOCTEXT("IdentityMenuComponentCreationSection", "Component Creation"));
556   Вызывает ComponentCreationSection.AddSubMenu(TEXT("FromMeshSubMenu"), LOCTEXT("FromMeshSubMenuLabel", "Create Components From Mesh"), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetComponentsFromMeshTooltip), FNewToolMenuChoice{ FOnGetContent::CreateSP(MetaHumanIdentityAssetEditor , &FMetaHumanIdentityAssetEditorToolkit::MakeAssetPickerForCaptureDataType, UMeshCaptureData::StaticClass()) }, false, FSlateIcon(TEXT("MetaHumanIdentityStyle"), TEXT("Identity.Tools.ComponentsFromMesh"), TEXT("Identity.Tools.ComponentsFromMesh")) )
564   Вызывает ComponentCreationSection.AddSubMenu(TEXT("FromFootageSubMenu"), LOCTEXT("FromFootageSubMenuLabel", "Create Components From Footage"), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetComponentsFromFootageTooltip), FNewToolMenuChoice{ FOnGetContent::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::MakeAssetPickerForCaptureDataType, UFootageCaptureData::StaticClass()) }, false, FSlateIcon(TEXT("MetaHumanIdentityStyle"), TEXT("Identity.Tools.ComponentsFromFootage"), TEXT("Identity.Tools.ComponentsFromFootage")) )
574   Объявляет — FToolMenuSection& FramesSection = InMenu->AddSection(TEXT("IdentityMenuFrames"), LOCTEXT("IdentityMenuFramesSection", "Frames"));
576   Вызывает FramesSection.AddMenuEntry( Commands.PromoteFrame, Commands.PromoteFrame->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetPromoteFrameButtonTooltip), Commands.PromoteFrame->GetIcon() )
582   Вызывает FramesSection.AddMenuEntry( Commands.DemoteFrame, Commands.DemoteFrame->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetDemoteFrameButtonTooltip), Commands.DemoteFrame->GetIcon() )
590   Объявляет — FToolMenuSection& TrackingSection = InMenu->AddSection(TEXT("IdentityMenuTrackers"), LOCTEXT("TrackMenuTrackersSection", "Trackers"));
592   Вызывает TrackingSection.AddMenuEntry ( Commands.TrackCurrent, Commands.TrackCurrent->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetTrackActiveFrameButtonTooltip), Commands.TrackCurrent->GetIcon() )
600   Объявляет — FToolMenuSection& SolveSection = InMenu->AddSection(TEXT("IdentityMenuLocalSolve"), LOCTEXT("IdentityMenuLocalSolveSection", "Local Solve"));
602   Вызывает SolveSection.AddMenuEntry ( Commands.IdentitySolve, Commands.IdentitySolve->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetIdentitySolveButtonTooltip), Commands.IdentitySolve->GetIcon() )
610   Объявляет — FToolMenuSection& MetaHumanServiceSection = InMenu->AddSection(TEXT("IdentityMenuMetaHumanService"), LOCTEXT("IdentityMenuMetaHumanServiceSection", "MetaHuman Service"));
612   Вызывает MetaHumanServiceSection.AddMenuEntry ( Commands.MeshToMetaHumanDNAOnly, Commands.MeshToMetaHumanDNAOnly->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanDNAOnlyButtonTooltip), Commands.MeshToMetaHumanDNAOnly->GetIcon() )
620   Объявляет — FToolMenuSection& AdjustmentsSection = InMenu->AddSection(TEXT("IdentityMenuAdjustments"), LOCTEXT("IdentityMenuAdjustmentsSection", "Adjustments"));
622   Вызывает AdjustmentsSection.AddMenuEntry ( Commands.FitTeeth, Commands.FitTeeth->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetFitTeethButtonTooltip), Commands.FitTeeth->GetIcon() )
629   Вызывает AdjustmentsSection.AddMenuEntry ( Commands.PrepareForPerformance, Commands.PrepareForPerformance->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetPrepareForPerformanceButtonTooltip), Commands.PrepareForPerformance->GetIcon() )
638   Объявляет — FToolMenuSection& DNASection = InMenu->AddSection(TEXT("IdentityMenuDNAImportExport"), LOCTEXT("IdentityMenuDNAImportExportSection", "MetaHuman DNA"));
640   Вызывает DNASection.AddMenuEntry ( Commands.ImportDNA, Commands.ImportDNA->GetLabel(), Commands.ImportDNA->GetDescription(), Commands.ImportDNA->GetIcon() )
647   Вызывает DNASection.AddMenuEntry ( Commands.ExportDNA, Commands.ExportDNA->GetLabel(), Commands.ExportDNA->GetDescription(), Commands.ExportDNA->GetIcon() )
656   Объявляет — FToolMenuSection& MeshExportSection = InMenu->AddSection(TEXT("IdentityMeshExport"), LOCTEXT("IdentityMeshExportSection", "Mesh Export"));
658   Вызывает MeshExportSection.AddMenuEntry ( Commands.ExportTemplateMesh, Commands.ExportTemplateMesh->GetLabel(), Commands.ExportTemplateMesh->GetDescription(), Commands.ExportTemplateMesh->GetIcon() )
```

<a id="sym-481289"></a>

## FMetaHumanIdentityAssetEditorToolkit::ExtendToolBar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 702 · function

```
void FMetaHumanIdentityAssetEditorToolkit::ExtendToolBar()
```

AST · строки 702–798

```
704 Объявляет — const FName MainToolbarMenuName = GetToolMenuToolbarName();
705 Объявляет — const FName SectionName = UToolMenus::JoinMenuPaths(MainToolbarMenuName, TEXT("DynamicToolbarSection"));
707 Если (UToolMenu* ToolBarMenu = UToolMenus::Get()->ExtendMenu(MainToolbarMenuName))
711   Если (!ToolBarMenu->FindSection(SectionName))
713     Вызывает ToolBarMenu->AddDynamicSection(SectionName, FNewToolMenuDelegate::CreateLambda([this](UToolMenu* InMenu) { const FMetaHumanIdentityEditorCommands& Commands = FMetaHumanIdentityEditorCommands::Get(); UMetaHumanIdentityAssetEditorContext* Context = InMenu->FindContext<UMetaHumanIdentityAssetEditorContext>(); if (Context && Context->MetaHumanIdentityAssetEditor.IsValid()) { FMetaHumanIdentityAssetEditorToolkit* MetaHumanIdentityAssetEditor = Context->MetaHumanIdentityAssetEditor.Pin().Get(); FToolMenuSection& IdentityToolsSection = InMenu->AddSection(TEXT("MetaHumanIdentityTools")); { const bool bSimpleComboBox = false; IdentityToolsSection.AddEntry(FToolMenuEntry::InitComboButton( TEXT("CreateComponentsToolButton"), FUIAction{ FExecuteAction{}, FCanExecuteAction::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::CanCreateComponents) }, FNewToolMenuDelegate::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::MakeCreateComponentsMenu), LOCTEXT("CreateComponentsToolButtonLabel", "Create Components"), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetCreateComponentsToolbarComboTooltip), FSlateIcon{ FMetaHumanIdentityStyle::Get().GetStyleSetName(), TEXT("MetaHuman Identity.Toolbar.CreateComponents") }, bSimpleComboBox)); IdentityToolsSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.PromoteFrame, Commands.PromoteFrame->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetPromoteFrameButtonTooltip), FSlateIcon{ FMetaHumanIdentityStyle::Get().GetStyleSetName(), TEXT("MetaHuman Identity.Toolbar.PromoteFrame") } )); IdentityToolsSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.TrackCurrent, Commands.TrackCurrent->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetTrackActiveFrameButtonTooltip), FSlateIcon{ FMetaHumanIdentityStyle::Get().GetStyleSetName(), TEXT("MetaHuman Identity.Toolbar.TrackCurrent") } )); IdentityToolsSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.IdentitySolve, Commands.IdentitySolve->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetIdentitySolveButtonTooltip), FSlateIcon{ FMetaHumanIdentityStyle::Get().GetStyleSetName(), TEXT("MetaHuman Identity.Toolbar.IdentitySolve") } )); } FToolMenuSection& AutoRiggingSection = InMenu->AddSection(TEXT("AutoRigging")); { AutoRiggingSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.MeshToMetaHumanDNAOnly, Commands.MeshToMetaHumanDNAOnly->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanButtonTooltip), FSlateIcon{ FMetaHumanIdentityStyle::Get().GetStyleSetName(), TEXT("MetaHuman Identity.Toolbar.MeshToMetaHuman") } )); } FToolMenuSection& FitTeethSection = InMenu->AddSection(TEXT("FitTeeth")); { FitTeethSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.FitTeeth, Commands.FitTeeth->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetFitTeethButtonTooltip), FSlateIcon{ FMetaHumanIdentityStyle::Get().GetStyleSetName(), TEXT("MetaHuman Identity.Toolbar.FitTeeth") } )); } FToolMenuSection& PrepareForPerformanceSection = InMenu->AddSection(TEXT("PrepareForPerformance")); { PrepareForPerformanceSection.AddEntry( FToolMenuEntry::InitToolBarButton( Commands.PrepareForPerformance, Commands.PrepareForPerformance->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetPrepareForPerformanceButtonTooltip), FSlateIcon(FMetaHumanIdentityStyle::Get().GetStyleSetName(), "MetaHuman Identity.Toolbar.PrepareForPerformance", "MetaHuman Identity.PrepareForPerformance") ) ); } FToolMenuSection& AccountSection = InMenu->AddSection(TEXT("Authentication")); { AccountSection.AddEntry ( FToolMenuEntry::InitWidget ( TEXT("AuthenticationMenuButton"), SNew(SMetaHumanAuthenticationMenuButton), LOCTEXT("AuthenticationMenuButton_Label", "Authentication Menu") ) ); } } }) )
```

<a id="sym-481290"></a>

## FMetaHumanIdentityAssetEditorToolkit::ExtendToolBar::__anonfcfb10a10502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 714 · function

```
FMetaHumanIdentityAssetEditorToolkit::ExtendToolBar::__anonfcfb10a10502(UToolMenu* InMenu)
```

Лямбда AST · строки 714–794

```
713 Захват лямбды — [this]
715 Объявляет — const FMetaHumanIdentityEditorCommands& Commands = FMetaHumanIdentityEditorCommands::Get();
716 Объявляет — UMetaHumanIdentityAssetEditorContext* Context = InMenu->FindContext<UMetaHumanIdentityAssetEditorContext>();
717 Если (Context && Context->MetaHumanIdentityAssetEditor.IsValid())
719   Объявляет — FMetaHumanIdentityAssetEditorToolkit* MetaHumanIdentityAssetEditor = Context->MetaHumanIdentityAssetEditor.Pin().Get();
721   Объявляет — FToolMenuSection& IdentityToolsSection = InMenu->AddSection(TEXT("MetaHumanIdentityTools"));
723   Объявляет — const bool bSimpleComboBox = false;
724   Вызывает IdentityToolsSection.AddEntry(FToolMenuEntry::InitComboButton( TEXT("CreateComponentsToolButton"), FUIAction{ FExecuteAction{}, FCanExecuteAction::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::CanCreateComponents) }, FNewToolMenuDelegate::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::MakeCreateComponentsMenu), LOCTEXT("CreateComponentsToolButtonLabel", "Create Components"), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetCreateComponentsToolbarComboTooltip), FSlateIcon{ FMetaHumanIdentityStyle::Get().GetStyleSetName(), TEXT("MetaHuman Identity.Toolbar.CreateComponents") }, bSimpleComboBox))
732   Вызывает IdentityToolsSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.PromoteFrame, Commands.PromoteFrame->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetPromoteFrameButtonTooltip), FSlateIcon{ FMetaHumanIdentityStyle::Get().GetStyleSetName(), TEXT("MetaHuman Identity.Toolbar.PromoteFrame") } ))
738   Вызывает IdentityToolsSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.TrackCurrent, Commands.TrackCurrent->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetTrackActiveFrameButtonTooltip), FSlateIcon{ FMetaHumanIdentityStyle::Get().GetStyleSetName(), TEXT("MetaHuman Identity.Toolbar.TrackCurrent") } ))
744   Вызывает IdentityToolsSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.IdentitySolve, Commands.IdentitySolve->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetIdentitySolveButtonTooltip), FSlateIcon{ FMetaHumanIdentityStyle::Get().GetStyleSetName(), TEXT("MetaHuman Identity.Toolbar.IdentitySolve") } ))
751   Объявляет — FToolMenuSection& AutoRiggingSection = InMenu->AddSection(TEXT("AutoRigging"));
753   Вызывает AutoRiggingSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.MeshToMetaHumanDNAOnly, Commands.MeshToMetaHumanDNAOnly->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanButtonTooltip), FSlateIcon{ FMetaHumanIdentityStyle::Get().GetStyleSetName(), TEXT("MetaHuman Identity.Toolbar.MeshToMetaHuman") } ))
760   Объявляет — FToolMenuSection& FitTeethSection = InMenu->AddSection(TEXT("FitTeeth"));
762   Вызывает FitTeethSection.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.FitTeeth, Commands.FitTeeth->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetFitTeethButtonTooltip), FSlateIcon{ FMetaHumanIdentityStyle::Get().GetStyleSetName(), TEXT("MetaHuman Identity.Toolbar.FitTeeth") } ))
768   Объявляет — FToolMenuSection& PrepareForPerformanceSection = InMenu->AddSection(TEXT("PrepareForPerformance"));
770   Вызывает PrepareForPerformanceSection.AddEntry( FToolMenuEntry::InitToolBarButton( Commands.PrepareForPerformance, Commands.PrepareForPerformance->GetLabel(), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetPrepareForPerformanceButtonTooltip), FSlateIcon(FMetaHumanIdentityStyle::Get().GetStyleSetName(), "MetaHuman Identity.Toolbar.PrepareForPerformance", "MetaHuman Identity.PrepareForPerformance") ) )
780   Объявляет — FToolMenuSection& AccountSection = InMenu->AddSection(TEXT("Authentication"));
782   Вызывает AccountSection.AddEntry ( FToolMenuEntry::InitWidget ( TEXT("AuthenticationMenuButton"), SNew(SMetaHumanAuthenticationMenuButton), LOCTEXT("AuthenticationMenuButton_Label", "Authentication Menu") ) )
```

<a id="sym-481291"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanCreateComponents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 800 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::CanCreateComponents() const
```

AST · строки 800–803

```
802 Возвращает Identity->FindPartOfClass<UMetaHumanIdentityFace>() == nullptr
```

<a id="sym-481292"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetCreateComponentsToolbarComboTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 805 · function

```
FText FMetaHumanIdentityAssetEditorToolkit::GetCreateComponentsToolbarComboTooltip() const
```

AST · строки 805–816

```
807 Объявляет — FText TooltipText = LOCTEXT("CreateComponentsToolbarButtonTooltip", "Create a Face part from a mesh or footage with a Neutral Pose and Body");
808 Если (Identity->FindPartOfClass<UMetaHumanIdentityFace>() != nullptr)
810   Возвращает FText::Format(LOCTEXT("CreateComponentsToolbarButtonNoFaceTooltip", "{0}\n\nTo enable this option, delete the existing Face Part in the MetaHuman Identity Treeview"), TooltipText)
812 Иначе
814   Возвращает TooltipText
```

<a id="sym-481293"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetPromoteFrameButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 818 · function

```
FText FMetaHumanIdentityAssetEditorToolkit::GetPromoteFrameButtonTooltip() const
```

Возвращает результат PromotedFramesEditorWidget->GetPromoteFrameButtonTooltip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 818–821

```
820 Возвращает PromotedFramesEditorWidget->GetPromoteFrameButtonTooltip()
```

<a id="sym-481294"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetDemoteFrameButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 823 · function

```
FText FMetaHumanIdentityAssetEditorToolkit::GetDemoteFrameButtonTooltip() const
```

Возвращает результат PromotedFramesEditorWidget->GetDemoteFrameButtonTooltip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 823–826

```
825 Возвращает PromotedFramesEditorWidget->GetDemoteFrameButtonTooltip()
```

<a id="sym-481295"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetTrackActiveFrameButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 828 · function

```
FText FMetaHumanIdentityAssetEditorToolkit::GetTrackActiveFrameButtonTooltip() const
```

AST · строки 828–837

```
830 Объявляет — UMetaHumanIdentityPromotedFrame* SelectedPromotedFrame = nullptr;
831 Если (PromotedFramesEditorWidget.IsValid())
833   Записывает в SelectedPromotedFrame значение PromotedFramesEditorWidget->GetSelectedPromotedFrame()
836 Возвращает FMetaHumanIdentityTooltipProvider::GetTrackActiveFrameButtonTooltip(Identity, SelectedIdentityPose, SelectedPromotedFrame)
```

<a id="sym-481296"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetIdentitySolveButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 839 · function

```
FText FMetaHumanIdentityAssetEditorToolkit::GetIdentitySolveButtonTooltip() const
```

Возвращает результат FMetaHumanIdentityTooltipProvider::GetIdentitySolveButtonTooltip с аргументами Identity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–842

```
841 Возвращает FMetaHumanIdentityTooltipProvider::GetIdentitySolveButtonTooltip(Identity)
```

<a id="sym-481297"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 844 · function

```
FText FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanButtonTooltip() const
```

Возвращает результат FMetaHumanIdentityTooltipProvider::GetMeshToMetaHumanButtonTooltip с аргументами Identity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–847

```
846 Возвращает FMetaHumanIdentityTooltipProvider::GetMeshToMetaHumanButtonTooltip(Identity)
```

<a id="sym-481298"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetFitTeethButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 849 · function

```
FText FMetaHumanIdentityAssetEditorToolkit::GetFitTeethButtonTooltip() const
```

AST · строки 849–852

```
851 Возвращает FMetaHumanIdentityTooltipProvider::GetFitTeethButtonTooltip(Identity, CanFitTeeth())
```

<a id="sym-481299"></a>

## FMetaHumanIdentityAssetEditorToolkit::WarnUnknownDeviceModelDialog

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 854 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::WarnUnknownDeviceModelDialog() const
```

AST · строки 854–867

```
856 Объявляет — FSuppressableWarningDialog::FSetupInfo Info( LOCTEXT("IdentityWarnUnknownDeviceModelDialog_Message", "The Device Model in the footage has not been set. Default settings will be used and fitting quality may be affected."), LOCTEXT("IdentityWarnUnknownDeviceModelDialog_Title", "Unspecified Capture Device"), TEXT("IdentityWarnUnknownDeviceModelDialog"));
860 Записывает в Info.ConfirmText значение LOCTEXT("IdentityWarnUnknownDeviceModelDialog_ConfirmText", "Continue")
861 Записывает в Info.CancelText значение LOCTEXT("IdentityWarnUnknownDeviceModelDialog_CancelText", "Cancel")
863 Объявляет — FSuppressableWarningDialog ShouldRecordDialog(Info);
864 Объявляет — FSuppressableWarningDialog::EResult UserInput = ShouldRecordDialog.ShowModal();
866 Возвращает UserInput == FSuppressableWarningDialog::EResult::Cancel ? false : true
```

<a id="sym-481300"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetMetaHumanIdentityViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 869 · function

```
TSharedRef<FMetaHumanIdentityViewportClient> FMetaHumanIdentityAssetEditorToolkit::GetMetaHumanIdentityViewportClient() const
```

AST · строки 869–872

```
871 Возвращает StaticCastSharedPtr<FMetaHumanIdentityViewportClient>(ViewportClient).ToSharedRef()
```

<a id="sym-481301"></a>

## FMetaHumanIdentityAssetEditorToolkit::CreateSceneCaptureComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 874 · function

```
void FMetaHumanIdentityAssetEditorToolkit::CreateSceneCaptureComponent()
```

AST · строки 874–890

```
877 Объявляет — UTextureRenderTarget2D* RenderTarget = NewObject<UTextureRenderTarget2D>(GetTransientPackage(), NAME_None, RF_Transient);
878 Вызывает RenderTarget->InitAutoFormat(UMetaHumanIdentityPromotedFrame::DefaultTrackerImageSize.X, UMetaHumanIdentityPromotedFrame::DefaultTrackerImageSize.Y)
879 Вызывает RenderTarget->UpdateResourceImmediate(false)
881 Записывает в SceneCaptureComponent значение NewObject<USceneCaptureComponent2D>(GetTransientPackage(), NAME_None, RF_Transient)
882 Записывает в SceneCaptureComponent->TextureTarget значение RenderTarget
883 Записывает в SceneCaptureComponent->CaptureSource значение ESceneCaptureSource::SCS_FinalToneCurveHDR
884 Записывает в SceneCaptureComponent->bCaptureEveryFrame значение false
885 Записывает в SceneCaptureComponent->bCaptureOnMovement значение false
886 Записывает в SceneCaptureComponent->bAlwaysPersistRenderingState значение true
887 Записывает в SceneCaptureComponent->PostProcessSettings значение FMetaHumanEditorViewportClient::GetDefaultPostProcessSettings()
889 Вызывает ViewportClient->GetPreviewScene()->AddComponent(SceneCaptureComponent, FTransform::Identity)
```

<a id="sym-481302"></a>

## FMetaHumanIdentityAssetEditorToolkit::LoadGenericFaceContourTracker

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 892 · function

```
void FMetaHumanIdentityAssetEditorToolkit::LoadGenericFaceContourTracker()
```

AST · строки 892–930

```
894 Объявляет — UMetaHumanFaceContourTrackerAsset* Tracker = nullptr;
895 Если (GetMutableDefault<UMetaHumanEditorSettings>()->bLoadTrackersOnStartup && Identity->GetMetaHumanAuthoringObjectsPresent() && FMetaHumanSupportedRHI::IsSupported())
897   Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
899     Если (UMetaHumanIdentityPose* NeutralPose = Face->FindPoseByType(EIdentityPoseType::Neutral))
901       Если (NeutralPose->IsDefaultTrackerValid())
903         Записывает в Tracker значение NeutralPose->DefaultTracker.Get()
907   Если (!Tracker)
910     Записывает в Tracker значение UMetaHumanFaceContourTrackerAsset::LoadDefaultTracker()
913   Если (Tracker)
915     Объявляет — const bool bShowProgress = true;
916     Вызывает Tracker->LoadTrackers(bShowProgress, [=](bool bTrackersLoaded) { if (!bTrackersLoaded) { UE_LOGF(LogMetaHumanIdentity, Warning, "Failed to load trackers"); } })
924   Иначе
926     Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "Failed to load face tracker asset")
```

<a id="sym-481303"></a>

## FMetaHumanIdentityAssetEditorToolkit::LoadGenericFaceContourTracker::__anonfcfb10a10602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 917 · function

```
FMetaHumanIdentityAssetEditorToolkit::LoadGenericFaceContourTracker::__anonfcfb10a10602(bool bTrackersLoaded)
```

Лямбда AST · строки 917–922

```
916 Захват лямбды — [=]
918 Если (!bTrackersLoaded)
920   Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "Failed to load trackers")
```

<a id="sym-481304"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleIdentityTreeSelectionChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 932 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleIdentityTreeSelectionChanged(UObject * InObject,EIdentityTreeNodeIdentifier InNodeIdentifier)
```

AST · строки 932–986

```
934 Вызывает DetailsView->SetObject(InObject)
936 Записывает в SelectedIdentityPose значение Cast<UMetaHumanIdentityPose>(InObject)
938 Если (PromotedFramesEditorWidget.IsValid())
940   Вызывает PromotedFramesEditorWidget->SetIdentityPose(SelectedIdentityPose.IsValid() ? SelectedIdentityPose.Get() : nullptr)
943 Вызывает UpdateTimelineTabVisibility(IsUsingFootageData())
944 Объявляет — UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>();
946 Если (SelectedIdentityPose.IsValid())
948   Вызывает ClearMediaTracks()
950   Если (SelectedIdentityPose->GetCaptureData())
952     Если (UFootageCaptureData* FootageCaptureData = Cast<UFootageCaptureData>(SelectedIdentityPose->GetCaptureData()))
954       Вызывает UpdatedViewportForCaptureData(FootageCaptureData, SelectedIdentityPose->TimecodeAlignment, SelectedIdentityPose->Camera)
958   Если (Face)
960     Вызывает Face->ShowHeadMeshForPose(SelectedIdentityPose->PoseType)
965 Если (Face && Face->TemplateMeshComponent)
967   Если (SelectedIdentityPose.IsValid() && SelectedIdentityPose->PoseType == EIdentityPoseType::Teeth)
969     Вызывает Face->TemplateMeshComponent->SetTeethMeshVisibility(true)
971   Иначе
973     Вызывает Face->TemplateMeshComponent->SetTeethMeshVisibility(false)
978 Если (SelectedIdentityPose.IsValid() && IsUsingFootageData())
980   Вызывает TimelineSequencer->SetGlobalTime(Identity->ViewportSettings->GetFrameTimeForPose(SelectedIdentityPose->PoseType))
983 Объявляет — TSharedRef<FMetaHumanIdentityViewportClient> IdentityViewportClient = GetMetaHumanIdentityViewportClient();
984 Вызывает IdentityViewportClient->ResetABWipePostion()
985 Вызывает IdentityViewportClient->UpdateABVisibility()
```

<a id="sym-481305"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameTrackingModeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 988 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameTrackingModeChanged(class UMetaHumanIdentityPromotedFrame * InPromotedFrame)
```

AST · строки 988–996

```
990 Если (PromotedFramesEditorWidget.IsValid() && InPromotedFrame == PromotedFramesEditorWidget->GetSelectedPromotedFrame() && InPromotedFrame->IsTrackingOnChange())
994   Вызывает HandleCameraStopped()
```

<a id="sym-481306"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameSelectedInPromotedFramesPanel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 998 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameSelectedInPromotedFramesPanel(UMetaHumanIdentityPromotedFrame * InPromotedFrame,bool bForceNotify)
```

AST · строки 998–1075

```
1000 Если (InPromotedFrame != nullptr)
1002   Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1004     Если (SelectedIdentityPose.IsValid())
1006       Объявляет — int32 PromotedFrameIndex = SelectedIdentityPose->PromotedFrames.IndexOfByKey(InPromotedFrame);
1008       Если (OutlinerWidget.IsValid())
1010         Вызывает OutlinerWidget->SetPromotedFrame(InPromotedFrame, PromotedFrameIndex, SelectedIdentityPose->PoseType)
1013       Если (UMetaHumanIdentityFootageFrame* FootageFrame = Cast<UMetaHumanIdentityFootageFrame>(InPromotedFrame))
1015         Если (UpdatePromotedFrameTexture(FootageFrame->FrameNumber))
1017           Объявляет — UMetaHumanFootageComponent* FootageComponent = Cast<UMetaHumanFootageComponent>(SelectedIdentityPose->CaptureDataSceneComponent);
1018           Если (UMetaHumanFootageComponent* FootageComponentInstance = Cast<UMetaHumanFootageComponent>(IdentityPartsEditor->GetPrimitiveComponent(FootageComponent, true)))
1020             Если (FootageComponentInstance)
1022               Вызывает FootageComponentInstance->SetMediaTextures(PromotedFrameTexture.Key, PromotedFrameTexture.Value)
1027           Вызывает SetDepthMeshTexture(PromotedFrameTexture.Value)
1030         Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1031         Вызывает check(MovieScene)
1033         Объявляет — FFrameRate TickRate = MovieScene->GetTickResolution();
1034         Объявляет — FFrameRate SourceRate = MovieScene->GetDisplayRate();
1036         Объявляет — const FFrameTime FrameTime = FFrameRate::TransformTime(FFrameTime{ FootageFrame->FrameNumber }, SourceRate, TickRate);
1038         Вызывает Identity->ViewportSettings->SetFrameTimeForPose(SelectedIdentityPose->PoseType, FrameTime)
1041       Если (InPromotedFrame->bIsHeadAlignmentSet)
1044         Объявляет — constexpr bool bUpdateRigPosition = true;
1045         Вызывает Face->SetTemplateMeshTransform(InPromotedFrame->HeadAlignment, bUpdateRigPosition)
1048       Вызывает GetMetaHumanIdentityViewportClient()->RefreshTrackerImageViewer()
1052 Иначе
1054   Если (OutlinerWidget.IsValid())
1057     Вызывает OutlinerWidget->SetPromotedFrame(nullptr, INDEX_NONE, EIdentityPoseType::Invalid)
1060   Если (UMetaHumanIdentityPose* Pose = PromotedFramesEditorWidget->GetIdentityPose())
1062     Объявляет — UMetaHumanFootageComponent* FootageComponent = Cast<UMetaHumanFootageComponent>(Pose->CaptureDataSceneComponent);
1063     Объявляет — UMetaHumanFootageComponent* FootageComponentInstance = Cast<UMetaHumanFootageComponent>(IdentityPartsEditor->GetPrimitiveComponent(FootageComponent, true));
1064     Если (FootageComponentInstance)
1066       Вызывает FootageComponentInstance->SetMediaTextures(ColourMediaTexture, DepthMediaTexture)
1070     Вызывает SetDepthMeshTexture(DepthMediaTexture)
1074 Вызывает GetMetaHumanIdentityViewportClient()->UpdateABVisibility()
```

<a id="sym-481307"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameAdded

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1077 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameAdded(UMetaHumanIdentityPromotedFrame * InPromotedFrame)
```

AST · строки 1077–1143

```
1079 Объявляет — FFrameTrackingContourData Contours = GetPoseSpecificContourDataForPromotedFrame(InPromotedFrame, SelectedIdentityPose);
1080 Объявляет — const FString ConfigVersion = FMetaHumanContourDataVersion::GetContourDataVersionString();
1081 Вызывает InPromotedFrame->InitializeMarkersFromParsedConfig(Contours, ConfigVersion)
1083 Если (IsUsingFootageData() && ColourMediaTrack != nullptr)
1085   Объявляет — FFrameNumber CurrentFrame = GetCurrentFrameNumber();
1086   Объявляет — UMetaHumanIdentityFootageFrame* FootageFrame = Cast<UMetaHumanIdentityFootageFrame>(InPromotedFrame);
1087   Записывает в FootageFrame->FrameNumber значение CurrentFrame.Value
1089   Объявляет — FFrameTime FrameTime = TimelineSequencer->GetGlobalTime().Time;
1092   Если (!ChannelContainsKey(ColourMediaTrack, FrameTime.GetFrame()))
1094     Объявляет — UMovieSceneSection* Section = ColourMediaTrack->GetAllSections().Last();
1095     Вызывает Section->Modify()
1096     Вызывает Section->GetChannelProxy().GetChannels<FMetaHumanMovieSceneChannel>()[0]->GetData().AddKey(FrameTime.GetFrame(), true)
1099   Вызывает InPromotedFrame->SetNavigationLocked(true)
1100   Вызывает TimelineSequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
1102   Объявляет — TArray<FColor> LocalSamples;
1103   Объявляет — FString DepthFramePath;
1104   Объявляет — FIntPoint ImageSize;
1105   Если (CaptureSceneForPromotedFrame(InPromotedFrame, ImageSize, LocalSamples, DepthFramePath))
1107     Если (Identity->GetMetaHumanAuthoringObjectsPresent())
1109       Если (FMetaHumanSupportedRHI::IsSupported())
1111         Вызывает TrackPromotedFrame(InPromotedFrame, LocalSamples, ImageSize.X, ImageSize.Y, DepthFramePath)
1113       Иначе
1115         Объявляет — FSuppressableWarningDialog::FSetupInfo Info( FText::Format(LOCTEXT("UnsupportedRHIMessage", "Unable to track the promoted frame with the current RHI. To enable tracking make sure the RHI is set to {0}."), FMetaHumanSupportedRHI::GetSupportedRHINames()), LOCTEXT("UnsupportedRHITitle", "Unable to track"), TEXT("SuppressUnsupportedRHIMessage"));
1120         Записывает в Info.ConfirmText значение LOCTEXT("OkText", "OK")
1122         Объявляет — FSuppressableWarningDialog UnsupportedRHIDialog{ Info };
1123         Вызывает UnsupportedRHIDialog.ShowModal()
1126     Иначе
1128       Объявляет — FSuppressableWarningDialog::FSetupInfo Info( LOCTEXT("MissingAuthoringObjectsMessage", "Unable to track the promoted frame since authoring objects are not present"), LOCTEXT("MissingAuthoringObjectsTitle", "Unable to track"), TEXT("SuppressMissingAuthoringObjectsMessage"));
1133       Записывает в Info.ConfirmText значение LOCTEXT("OkText", "OK")
1135       Объявляет — FSuppressableWarningDialog MissingAuthoringObjectsDialog{ Info };
1136       Вызывает MissingAuthoringObjectsDialog.ShowModal()
```

<a id="sym-481308"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameRemoved

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1145 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameRemoved(UMetaHumanIdentityPromotedFrame * InPromotedFrame)
```

AST · строки 1145–1213

```
1147 Объявляет — TArray<FFrameNumber> OurKeyTimes;
1148 Объявляет — TArray<FKeyHandle> OurKeyHandles;
1149 Объявляет — TRange<FFrameNumber> CurrentFrameRange;
1151 Если (UMetaHumanIdentityFootageFrame* Frame = Cast<UMetaHumanIdentityFootageFrame>(InPromotedFrame))
1154   Объявляет — bool bShouldRemoveKeys = false;
1155   Если (PromotedFramesEditorWidget)
1157     Если (UMetaHumanIdentityPose* Pose = PromotedFramesEditorWidget->GetIdentityPose())
1160       Объявляет — const int32 FrameNumberToBeRemoved = Frame->FrameNumber;
1161       Объявляет — TArray<TObjectPtr<UMetaHumanIdentityPromotedFrame>> PromotedFramesWithRemovedFrameNumber = Pose->PromotedFrames.FilterByPredicate( [FrameNumberToBeRemoved](const UMetaHumanIdentityPromotedFrame* InPromotedFrame) { if (const UMetaHumanIdentityFootageFrame* FootageFrame = Cast<UMetaHumanIdentityFootageFrame>(InPromotedFrame)) { return FootageFrame->FrameNumber == FrameNumberToBeRemoved; } return false; });
1172       Записывает в bShouldRemoveKeys значение PromotedFramesWithRemovedFrameNumber.IsEmpty()
1174       Если (Pose->PromotedFrames.IsEmpty())
1177         Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1179           Вызывает Face->ResetTemplateMeshTransform()
1185   Если (bShouldRemoveKeys && ColourMediaTrack != nullptr)
1187     Объявляет — const FFrameRate SourceRate = TimelineSequencer->GetRootDisplayRate();
1188     Объявляет — const FFrameTime TickFrameNumber = FFrameRate::TransformTime( FFrameTime{ Frame->FrameNumber }, SourceRate, TimelineSequencer->GetRootTickResolution());
1191     Вызывает CurrentFrameRange.SetLowerBound(TRangeBound<FFrameNumber>(TickFrameNumber.FrameNumber))
1192     Вызывает CurrentFrameRange.SetUpperBound(TRangeBound<FFrameNumber>(TickFrameNumber.FrameNumber))
1194     Если (!ColourMediaTrack->GetAllSections().IsEmpty())
1196       Объявляет — UMovieSceneSection* Section = ColourMediaTrack->GetAllSections().Last();
1197       Вызывает Section->Modify()
1199       Объявляет — TArrayView<FMetaHumanMovieSceneChannel*> MediaTrackChannel = Section->GetChannelProxy().GetChannels<FMetaHumanMovieSceneChannel>();
1200       Если (!MediaTrackChannel.IsEmpty())
1202         Объявляет — TMovieSceneChannelData<bool> ChannelData = MediaTrackChannel.Last()->GetData();
1203         Вызывает ChannelData.GetKeys(CurrentFrameRange, &OurKeyTimes, &OurKeyHandles)
1205         Вызывает MediaTrackChannel.Last()->DeleteKeys(OurKeyHandles)
```

<a id="sym-481309"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameRemoved::__anonfcfb10a10702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1163 · function

```
FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameRemoved::__anonfcfb10a10702(const UMetaHumanIdentityPromotedFrame* InPromotedFrame)
```

Лямбда AST · строки 1163–1170

```
1162 Захват лямбды — [FrameNumberToBeRemoved]
1164 Если (const UMetaHumanIdentityFootageFrame* FootageFrame = Cast<UMetaHumanIdentityFootageFrame>(InPromotedFrame))
1166   Возвращает FootageFrame->FrameNumber == FrameNumberToBeRemoved
1169 Возвращает false
```

<a id="sym-481310"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleCameraStopped

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1215 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleCameraStopped()
```

AST · строки 1215–1235

```
1217 Если (PromotedFramesEditorWidget.IsValid())
1219   Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1221     Если (UMetaHumanIdentityPromotedFrame* PromotedFrame = PromotedFramesEditorWidget->GetSelectedPromotedFrame())
1223       Объявляет — FFrameTrackingContourData Contours = GetPoseSpecificContourDataForPromotedFrame(PromotedFrame, SelectedIdentityPose);
1224       Вызывает PromotedFrame->UpdateContourDataFromFrameTrackingContours(Contours)
1226       Если (PromotedFrame->IsTrackingOnChange())
1228         Вызывает HandleTrackCurrent()
1231       Вызывает GetMetaHumanIdentityViewportClient()->UpdateABVisibility()
```

<a id="sym-481311"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleTrackCurrent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1237 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleTrackCurrent()
```

AST · строки 1237–1286

```
1239 Если (UMetaHumanIdentityPromotedFrame* PromotedFrame = PromotedFramesEditorWidget->GetSelectedPromotedFrame())
1242   Объявляет — TSharedRef<FMetaHumanIdentityViewportClient> IdentityViewportClient = GetMetaHumanIdentityViewportClient();
1244   Если (IdentityViewportClient->IsShowingSingleView())
1246     Объявляет — const EABImageViewMode ABViewMode = IdentityViewportClient->GetABViewMode();
1249     Если (IdentityViewportClient->IsShowingUndistorted(ABViewMode))
1251       Вызывает IdentityViewportClient->ToggleDistortion(ABViewMode)
1254     Если (!IdentityViewportClient->IsShowingCurves(ABViewMode))
1256       Вызывает IdentityViewportClient->ToggleShowCurves(ABViewMode)
1259     Если (!IdentityViewportClient->IsShowingControlVertices(ABViewMode))
1261       Вызывает IdentityViewportClient->ToggleShowControlVertices(ABViewMode)
1266   Объявляет — const bool bShouldTransact = PromotedFrame->IsTrackingManually();
1267   Объявляет — const FScopedTransaction Transaction{ UMetaHumanIdentity::IdentityTransactionContext, LOCTEXT("TrackCurrentTransactionLabel", "Track Promoted Frame"), PromotedFrame, bShouldTransact };
1269   Вызывает PromotedFrame->Modify()
1271   Объявляет — TArray<FColor> LocalSamples;
1272   Объявляет — FString DepthFramePath;
1273   Объявляет — FIntPoint ImageSize;
1274   Если (CaptureSceneForPromotedFrame(PromotedFrame, ImageSize, LocalSamples, DepthFramePath))
1276     Вызывает TrackPromotedFrame(PromotedFrame, LocalSamples, ImageSize.X, ImageSize.Y, DepthFramePath)
1279     Если (PromotedFrame->IsTrackingManually())
1281       Вызывает PromotedFrame->SetNavigationLocked(true)
1282       Вызывает GetMetaHumanIdentityViewportClient()->SetNavigationLocked(true)
```

<a id="sym-481312"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleConform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1288 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleConform()
```

AST · строки 1288–1358

```
1290 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1292   Если (!ActiveCurvesAreValidForConforming())
1294     Объявляет — const FText MessageText = LOCTEXT("UnableToConformMeshMessage", "Some active curves are placed outside the promoted frame area.");
1295     Объявляет — const FText TitleText = LOCTEXT("CurvesInvalid", "Unable to solve");
1296     Вызывает FMessageDialog::Open(EAppMsgType::Ok, MessageText, TitleText)
1297     Завершает вызов без значения
1301   Объявляет — FString ConfigName;
1302   Если (IsUsingFootageData() && !Face->DefaultSolver->GetConfigDisplayName(GetFootageCaptureData(), ConfigName))
1304     Если (!WarnUnknownDeviceModelDialog())
1306       Вызывает UE_LOGF(LogMetaHumanIdentity, Display, "Conforming cancelled by user")
1307       Завершает вызов без значения
1311   Вызывает Face->Modify()
1313   Объявляет — const EIdentityErrorCode Conformed = Face->Conform();
1314   Если (Conformed != EIdentityErrorCode::None)
1316     Объявляет — const bool bIsError = UMetaHumanIdentity::HandleError(Conformed);
1317     Если (bIsError)
1319       Завершает вызов без значения
1324   Если (Face->bIsConformed)
1326     Если (IdentityPartsEditor.IsValid())
1329       Объявляет — const bool bInstance = true;
1330       Если (UDynamicMeshComponent* TemplateMeshComponentInstance = Cast<UDynamicMeshComponent>(IdentityPartsEditor->GetSceneComponentOfType(EIdentityTreeNodeIdentifier::TemplateMesh, bInstance)))
1332         Вызывает TemplateMeshComponentInstance->NotifyMeshUpdated()
1336     Объявляет — constexpr bool bUpdateRigTransform = true;
1337     Объявляет — UMetaHumanIdentityPromotedFrame* SelectedPromotedFrame = PromotedFramesEditorWidget->GetSelectedPromotedFrame();
1338     Если (SelectedPromotedFrame && SelectedPromotedFrame->bIsHeadAlignmentSet)
1340       Вызывает Face->SetTemplateMeshTransform(SelectedPromotedFrame->HeadAlignment, bUpdateRigTransform)
1342     Иначе
1345       Вызывает Face->SetTemplateMeshTransform(Face->GetFrontalViewFrameTransform(), bUpdateRigTransform)
1348     Если (UMetaHumanIdentityPose* NeutralPose = Face->FindPoseByType(EIdentityPoseType::Neutral))
1350       Вызывает UpdateContourDataAfterHeadAlignment(NeutralPose)
1355     Вызывает GetMetaHumanIdentityViewportClient()->UpdateABVisibility()
```

<a id="sym-481313"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleResetTemplateMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1360 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleResetTemplateMesh()
```

AST · строки 1360–1370

```
1362 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1364   Объявляет — const FScopedTransaction Transaction{ LOCTEXT("ResetTemplateMeshTransaction", "Reset Template Mesh" ) };
1365   Вызывает Face->Modify()
1367   Записывает в Face->bIsConformed значение false
1368   Вызывает Face->ResetTemplateMesh()
```

<a id="sym-481314"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleTogglePlayback

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1372 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleTogglePlayback(EABImageViewMode)
```

AST · строки 1372–1393

```
1374 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1376   Если (Face->RigComponent != nullptr)
1378     Объявляет — USkeletalMeshComponent* PrimitiveComponent = Cast<USkeletalMeshComponent>(IdentityPartsEditor->GetPrimitiveComponent(Face->RigComponent, true));
1380     Если (PrimitiveComponent != nullptr)
1382       Если (PrimitiveComponent->IsPlaying())
1384         Вызывает PrimitiveComponent->Stop()
1386       Иначе
1388         Вызывает PrimitiveComponent->Play(true)
```

<a id="sym-481315"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanTogglePlayback

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1395 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::CanTogglePlayback(EABImageViewMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1395–1398

```
1397 Возвращает true
```

<a id="sym-481316"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleSubmitToAutoRigging

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1400 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleSubmitToAutoRigging()
```

AST · строки 1400–1410

```
1402 Если (Identity->IsAutoRiggingInProgress())
1404   Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Autorigging service is already running for this MetaHuman Identity")
1405   Завершает вызов без значения
1408 Объявляет — bool bLogOnly = false;
1409 Вызывает Identity->CreateDNAForIdentity(bLogOnly)
```

<a id="sym-481317"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandlePredictiveSolverTraining

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1412 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandlePredictiveSolverTraining()
```

AST · строки 1412–1544

```
1414 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1416   Если (Face->RigComponent)
1418     Объявляет — FOnPredictiveSolversProgress OnProgressCallback;
1419     Объявляет — FOnPredictiveSolversCompleted OnCompletedCallback;
1421     Вызывает OnCompletedCallback.BindLambda([this](FPredictiveSolversResult InResult) { bool bWasCancelled = false; if (UMetaHumanIdentityFace* FaceInner = Identity->FindPartOfClass<UMetaHumanIdentityFace>()) { bWasCancelled = FaceInner->IsAsyncPredictiveSolverTrainingCancelling(); } if (bWasCancelled) { if (PredictiveSolversTaskProgressNotification.IsValid()) { PredictiveSolversTaskProgressNotification.Pin()->SetText(LOCTEXT("PredictiveSolversTrainingCancelled", "Preparing for Performance cancelled.")); PredictiveSolversTaskProgressNotification.Pin()->SetCompletionState(SNotificationItem::CS_None); PredictiveSolversTaskProgressNotification.Pin()->ExpireAndFadeout(); } } else { bool bSuccess = false; // Apply results if successful if (InResult.bSuccess) { if (UMetaHumanIdentityFace* FaceInner = Identity->FindPartOfClass<UMetaHumanIdentityFace>()) { if (FaceInner->RigComponent) { bSuccess = true; FaceInner->SetPredictiveSolvers(InResult.PredictiveSolvers); FaceInner->SetPredictiveWithoutTeethSolver(InResult.PredictiveWithoutTeethSolver); Identity->MarkPackageDirty(); } } } // Notification settings FNotificationInfo ResultInfo(FText::GetEmpty()); ResultInfo.bFireAndForget = true; SNotificationItem::ECompletionState Status = SNotificationItem::CS_None; if (bSuccess) { ResultInfo.Text = LOCTEXT("PredictiveSolversTrainingCompleted", "Preparing for Performance completed."); Status = SNotificationItem::CS_Success; } else { ResultInfo.Text = LOCTEXT("PredictiveSolversTrainingFailed", "Preparing for Performance failed!"); Status = SNotificationItem::CS_Fail; } // Show result notification TWeakPtr<class SNotificationItem> SolveNotification = FSlateNotificationManager::Get().AddNotification(ResultInfo); SolveNotification.Pin()->SetCompletionState(Status); SolveNotification.Pin()->ExpireAndFadeout(); } })
1484     Если (!Face->RunAsyncPredictiveSolverTraining(OnProgressCallback, OnCompletedCallback))
1486       Завершает вызов без значения
1491     Объявляет — FScopedSlowTask Dialog = FScopedSlowTask(100.0f, LOCTEXT("TrainingProgress", "Training the MetaHuman Identity for Performance processing..."));
1492     Объявляет — float CurrentProgress = 0.0f;
1493     Объявляет — float PrevProgress = 0.0f;
1495     Вызывает Dialog.MakeDialog(true)
1497     Цикл с условием — while (true)
1499       Если (!Face->IsAsyncPredictiveSolverTrainingActive())
1501         Выходит из ближайшего цикла или switch — break;
1504       Если (Dialog.ShouldCancel())
1506         Вызывает Face->CancelAsyncPredictiveSolverTraining()
1507         Выходит из ближайшего цикла или switch — break;
1510       Вызывает FPlatformProcess::Sleep(0.2f)
1512       Если (Face->PollAsyncPredictiveSolverTrainingProgress(CurrentProgress))
1514         Обновляет CurrentProgress операцией *= с 100.0f
1517       Если (CurrentProgress > PrevProgress)
1519         Объявляет — float ExpectedWorkThisFrame = CurrentProgress - PrevProgress;
1520         Записывает в PrevProgress значение CurrentProgress
1521         Вызывает Dialog.EnterProgressFrame(ExpectedWorkThisFrame)
1523       Иначе
1525         Вызывает Dialog.TickProgress()
1530     Если (Face->IsAsyncPredictiveSolverTrainingCancelling())
1532       Объявляет — FNotificationInfo CancelInfo(FText::Format(LOCTEXT("PredictiveSolversTrainingCancelling", "Cancelling preparing {0}..."), FText::FromString(GetNameSafe(Identity))));
1533       Записывает в CancelInfo.bFireAndForget значение false
1535       Записывает в PredictiveSolversTaskProgressNotification значение FSlateNotificationManager::Get().AddNotification(CancelInfo)
1537       Если (PredictiveSolversTaskProgressNotification.IsValid())
1539         Вызывает PredictiveSolversTaskProgressNotification.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-481318"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandlePredictiveSolverTraining::__anonfcfb10a10802

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1422 · function

```
FMetaHumanIdentityAssetEditorToolkit::HandlePredictiveSolverTraining::__anonfcfb10a10802(FPredictiveSolversResult InResult)
```

Лямбда AST · строки 1422–1482

```
1421 Захват лямбды — [this]
1423 Объявляет — bool bWasCancelled = false;
1425 Если (UMetaHumanIdentityFace* FaceInner = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1427   Записывает в bWasCancelled значение FaceInner->IsAsyncPredictiveSolverTrainingCancelling()
1430 Если (bWasCancelled)
1432   Если (PredictiveSolversTaskProgressNotification.IsValid())
1434     Вызывает PredictiveSolversTaskProgressNotification.Pin()->SetText(LOCTEXT("PredictiveSolversTrainingCancelled", "Preparing for Performance cancelled."))
1435     Вызывает PredictiveSolversTaskProgressNotification.Pin()->SetCompletionState(SNotificationItem::CS_None)
1437     Вызывает PredictiveSolversTaskProgressNotification.Pin()->ExpireAndFadeout()
1440 Иначе
1442   Объявляет — bool bSuccess = false;
1445   Если (InResult.bSuccess)
1447     Если (UMetaHumanIdentityFace* FaceInner = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1449       Если (FaceInner->RigComponent)
1451         Записывает в bSuccess значение true
1452         Вызывает FaceInner->SetPredictiveSolvers(InResult.PredictiveSolvers)
1453         Вызывает FaceInner->SetPredictiveWithoutTeethSolver(InResult.PredictiveWithoutTeethSolver)
1455         Вызывает Identity->MarkPackageDirty()
1461   Объявляет — FNotificationInfo ResultInfo(FText::GetEmpty());
1462   Записывает в ResultInfo.bFireAndForget значение true
1464   Объявляет — SNotificationItem::ECompletionState Status = SNotificationItem::CS_None;
1466   Если (bSuccess)
1468     Записывает в ResultInfo.Text значение LOCTEXT("PredictiveSolversTrainingCompleted", "Preparing for Performance completed.")
1469     Записывает в Status значение SNotificationItem::CS_Success
1471   Иначе
1473     Записывает в ResultInfo.Text значение LOCTEXT("PredictiveSolversTrainingFailed", "Preparing for Performance failed!")
1474     Записывает в Status значение SNotificationItem::CS_Fail
1478   Объявляет — TWeakPtr<class SNotificationItem> SolveNotification = FSlateNotificationManager::Get().AddNotification(ResultInfo);
1479   Вызывает SolveNotification.Pin()->SetCompletionState(Status)
1480   Вызывает SolveNotification.Pin()->ExpireAndFadeout()
```

<a id="sym-481319"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleImportDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1546 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleImportDNA()
```

AST · строки 1546–1579

```
1548 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1549 Объявляет — TArray<FString> DNAFilenames, BrowsFilenames;
1551 Если (DesktopPlatform->OpenFileDialog(nullptr, "Select DNA file", "", "", "DNA file (*.dna)|*.dna", 0, DNAFilenames))
1553   Если (DesktopPlatform->OpenFileDialog(nullptr, "Select Brows file", "", "", "Brows data (*.json)|*.json", 0, BrowsFilenames))
1555     Если (DNAFilenames.Num() == 1 && BrowsFilenames.Num() == 1)
1557       Объявляет — const EIdentityErrorCode ImportDNA = Identity->ImportDNAFile(*DNAFilenames[0], EDNADataLayer::All, *BrowsFilenames[0]);
1558       Если (ImportDNA == EIdentityErrorCode::MLRig)
1560         Объявляет — const FText MessageText = LOCTEXT("ImportDNAMLRigText", "Selected DNA file contains an ML rig; ML rigs may be used in Identity assets but this functionality is considered experimental.");
1561         Объявляет — const FText TitleText = LOCTEXT("ImportDNAMLRigTitle", "ML Rig");
1562         Вызывает FMessageDialog::Open(EAppMsgType::Ok, MessageText, TitleText)
1564       Иначе
1564         Если (ImportDNA != EIdentityErrorCode::None)
1566           Вызывает UMetaHumanIdentity::HandleError(ImportDNA, true)
1568           Объявляет — const FText MessageText = LOCTEXT("ImportDNAIncompatibleText", "The selected DNA file is not compatible with the chosen Skeletal Mesh, please check the UE log for more details.");
1569           Объявляет — const FText TitleText = LOCTEXT("ImportDNAIncompatibleTitle", "DNA Incompatible");
1570           Вызывает FMessageDialog::Open(EAppMsgType::Ok, MessageText, TitleText)
1575       Вызывает GetMetaHumanIdentityViewportClient()->UpdateABVisibility()
```

<a id="sym-481320"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleExportDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1581 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleExportDNA()
```

AST · строки 1581–1596

```
1583 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1584 Объявляет — TArray<FString> DNAFilenames, BrowsFilenames;
1586 Если (DesktopPlatform->SaveFileDialog(nullptr, "Select DNA file", "", "", TEXT("DNA File (*.dna)|*.dna"), 0, DNAFilenames))
1588   Если (DesktopPlatform->SaveFileDialog(nullptr, "Select Brows file", "", "", TEXT("Brows data (*.json)|*.json"), 0, BrowsFilenames))
1590     Если (DNAFilenames.Num() == 1 && BrowsFilenames.Num() == 1)
1592       Вызывает Identity->ExportDNADataToFiles(DNAFilenames.Last(), BrowsFilenames.Last())
```

<a id="sym-481321"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleFitTeeth

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1598 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleFitTeeth()
```

AST · строки 1598–1648

```
1600 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1603   Объявляет — FString ConfigName;
1604   Если (IsUsingFootageData() && !Face->DefaultSolver->GetConfigDisplayName(GetFootageCaptureData(), ConfigName))
1606     Если (!WarnUnknownDeviceModelDialog())
1608       Вызывает UE_LOGF(LogMetaHumanIdentity, Display, "Teeth fitting cancelled by user")
1609       Завершает вызов без значения
1614 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1616   Объявляет — const EIdentityErrorCode FitTeeth = Face->FitTeeth();
1617   Если (FitTeeth != EIdentityErrorCode::None)
1619     Объявляет — const bool bIsError = UMetaHumanIdentity::HandleError(FitTeeth);
1620     Если (bIsError)
1622       Завершает вызов без значения
1626   Объявляет — constexpr bool bUpdateRigTransform = true;
1627   Объявляет — UMetaHumanIdentityPromotedFrame* SelectedPromotedFrame = PromotedFramesEditorWidget->GetSelectedPromotedFrame();
1628   Если (SelectedPromotedFrame && SelectedPromotedFrame->bIsHeadAlignmentSet)
1630     Вызывает Face->SetTemplateMeshTransform(SelectedPromotedFrame->HeadAlignment, bUpdateRigTransform)
1632   Иначе
1635     Вызывает Face->SetTemplateMeshTransform(Face->GetFrontalViewFrameTransform(), bUpdateRigTransform)
1638   Если (SelectedIdentityPose.IsValid())
1640     Вызывает Face->ShowHeadMeshForPose(SelectedIdentityPose->PoseType)
1643   Если (UMetaHumanIdentityPose* TeethPose = Face->FindPoseByType(EIdentityPoseType::Teeth))
1645     Вызывает UpdateContourDataAfterHeadAlignment(TeethPose)
```

<a id="sym-481322"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleExportTemplateMeshClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1650 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleExportTemplateMeshClicked()
```

AST · строки 1650–1668

```
1653 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
1654 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SelectDestination", "Select Destination")
1655 Записывает в SaveAssetDialogConfig.DefaultPath значение "/Game"
1656 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(UStaticMesh::StaticClass()->GetClassPathName())
1657 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
1659 Объявляет — const FString SaveObjectPath = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
1660 Если (!SaveObjectPath.IsEmpty())
1662   Объявляет — const FString PackageName = FPackageName::ObjectPathToPackageName(SaveObjectPath);
1663   Объявляет — const FString ObjectName = FPackageName::ObjectPathToObjectName(SaveObjectPath);
1665   Объявляет — UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>();
1666   Вызывает Face->ExportTemplateMesh(PackageName, ObjectName)
```

<a id="sym-481323"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanExportTemplateMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1670 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::CanExportTemplateMesh() const
```

AST · строки 1670–1678

```
1672 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1674   Возвращает Face->bIsConformed
1677 Возвращает false
```

<a id="sym-481324"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanActivateMarkersForCurrent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1680 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::CanActivateMarkersForCurrent() const
```

AST · строки 1680–1691

```
1682 Если (PromotedFramesEditorWidget.IsValid())
1684   Если (UMetaHumanIdentityPromotedFrame* SelectedPromotedFrame = PromotedFramesEditorWidget->GetSelectedPromotedFrame())
1686     Возвращает SelectedPromotedFrame->FrameContoursContainActiveData() && !SelectedPromotedFrame->bUseToSolve
1690 Возвращает false
```

<a id="sym-481325"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanActivateMarkersForAll

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1693 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::CanActivateMarkersForAll() const
```

AST · строки 1693–1713

```
1695 Если (PromotedFramesEditorWidget.IsValid())
1697   Если (UMetaHumanIdentityPose* Pose = PromotedFramesEditorWidget->GetIdentityPose())
1699     Перебор — for (UMetaHumanIdentityPromotedFrame* PromotedFrame : Pose->PromotedFrames)
1701       Если (PromotedFrame != nullptr)
1703         Если (PromotedFrame->FrameContoursContainActiveData() && !PromotedFrame->bUseToSolve)
1705           Возвращает true
1712 Возвращает false
```

<a id="sym-481326"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanTrackCurrent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1715 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::CanTrackCurrent() const
```

AST · строки 1715–1731

```
1717 Если (Identity->IsFrameTrackingPipelineProcessing() || !Identity->GetMetaHumanAuthoringObjectsPresent() || !FMetaHumanSupportedRHI::IsSupported())
1719   Возвращает false
1722 Если (PromotedFramesEditorWidget.IsValid())
1724   Если (UMetaHumanIdentityPromotedFrame* PromotedFrame = PromotedFramesEditorWidget->GetSelectedPromotedFrame())
1726     Возвращает PromotedFrame->CanTrack()
1730 Возвращает false
```

<a id="sym-481327"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanTrackAll

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1733 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::CanTrackAll() const
```

AST · строки 1733–1756

```
1735 Если (Identity->IsFrameTrackingPipelineProcessing())
1737   Возвращает false
1740 Если (PromotedFramesEditorWidget.IsValid())
1742   Если (UMetaHumanIdentityPose* Pose = PromotedFramesEditorWidget->GetIdentityPose())
1744     Перебор — for (UMetaHumanIdentityPromotedFrame* PromotedFrame : Pose->PromotedFrames)
1746       Если (PromotedFrame->CanTrack())
1749         Возвращает true
1755 Возвращает false
```

<a id="sym-481328"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanConform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1758 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::CanConform() const
```

AST · строки 1758–1766

```
1760 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1762   Возвращает Face->CanConform()
1765 Возвращает false
```

<a id="sym-481329"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanResetTemplateMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1768 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::CanResetTemplateMesh() const
```

Возвращает результат CanConform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1768–1772

```
1771 Возвращает CanConform()
```

<a id="sym-481330"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanSubmitToAutoRigging

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1774 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::CanSubmitToAutoRigging() const
```

AST · строки 1774–1790

```
1776 Если (Identity->IsAutoRiggingInProgress())
1779   Возвращает false
1782 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1785   Возвращает Face->CanSubmitToAutorigging()
1789 Возвращает false
```

<a id="sym-481331"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanImportDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1792 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::CanImportDNA() const
```

AST · строки 1792–1800

```
1794 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1796   Возвращает true
1799 Возвращает false
```

<a id="sym-481332"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanExportDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1802 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::CanExportDNA() const
```

AST · строки 1802–1810

```
1804 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1806   Возвращает Face->HasDNABuffer()
1809 Возвращает false
```

<a id="sym-481333"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanFitTeeth

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1812 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::CanFitTeeth() const
```

AST · строки 1812–1820

```
1814 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1816   Возвращает Face->CanFitTeeth()
1819 Возвращает false
```

<a id="sym-481334"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanRunSolverTraining

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1822 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::CanRunSolverTraining() const
```

AST · строки 1822–1831

```
1824 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1826   Возвращает bDepthProcessingEnabled && Face->bIsAutoRigged && !Face->IsAsyncPredictiveSolverTrainingActive() && !Face->IsAsyncPredictiveSolverTrainingCancelling() && Face->DefaultSolver && Face->DefaultSolver->CanProcess()
1830 Возвращает false
```

<a id="sym-481335"></a>

## FMetaHumanIdentityAssetEditorToolkit::FaceIsConformed

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1833 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::FaceIsConformed() const
```

AST · строки 1833–1841

```
1835 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1837   Возвращает Face->bIsConformed
1840 Возвращает false
```

<a id="sym-481336"></a>

## FMetaHumanIdentityAssetEditorToolkit::CaptureDataIsConsistentForPoses

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1844 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::CaptureDataIsConsistentForPoses(const UCaptureData * InCaptureData) const
```

AST · строки 1844–1872

```
1846 Объявляет — bool bSelectedIsMeshData = InCaptureData->IsA<UMeshCaptureData>();
1848 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1850   Перебор — for (EIdentityPoseType PoseType : TEnumRange<EIdentityPoseType>())
1852     Если (UMetaHumanIdentityPose* Pose = Face->FindPoseByType(PoseType))
1854       Если (UCaptureData* CaptureData = Pose->GetCaptureData())
1856         Объявляет — bool ExistingPoseIsMesh = CaptureData->IsA<UMeshCaptureData>();
1858         Если (bSelectedIsMeshData != ExistingPoseIsMesh)
1860           Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("CaptureSource", "Incompatible selection", "Selected CaptureData is incompatible. \n Please select CaptureData sources of the same type for all poses"))
1863           Вызывает SelectedIdentityPose->SetCaptureData(nullptr)
1864           Возвращает false
1871 Возвращает true
```

<a id="sym-481337"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetPoseSpecificContourDataForPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1874 · function

```
FFrameTrackingContourData FMetaHumanIdentityAssetEditorToolkit::GetPoseSpecificContourDataForPromotedFrame(UMetaHumanIdentityPromotedFrame * InPromotedFrame,TWeakObjectPtr<UMetaHumanIdentityPose> InPose,bool bInProjectFootage) const
```

AST · строки 1874–1934

```
1877 Объявляет — FFrameTrackingContourData ContourData;
1879 Если (InPose.IsValid())
1881   Объявляет — EIdentityPoseType PoseType = InPose->PoseType;
1883   Если (UMetaHumanIdentityCameraFrame* CameraFrame = Cast<UMetaHumanIdentityCameraFrame>(InPromotedFrame))
1885     Объявляет — FMinimalViewInfo ViewInfo = CameraFrame->GetMinimalViewInfo();
1887     Объявляет — UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>();
1888     Объявляет — const TMap<EIdentityPartMeshes, TArray<FVector>> Vertices = Face->GetConformalVerticesWorldPos(PoseType);
1890     Объявляет — FIntRect ViewRect = { 0, 0, UMetaHumanIdentityPromotedFrame::DefaultTrackerImageSize.X, UMetaHumanIdentityPromotedFrame::DefaultTrackerImageSize.Y };
1891     Объявляет — ECurvePresetType CurvePreset = LandmarkConfigHelper->GetCurvePresetFromIdentityPose(PoseType);
1892     Записывает в ContourData значение LandmarkConfigHelper->ProjectPromotedFrameCurvesOnTemplateMesh(ViewInfo, Vertices, CurvePreset, ViewRect)
1894   Иначе
1894     Если (InPromotedFrame->IsA<UMetaHumanIdentityFootageFrame>())
1896       Если (UFootageCaptureData* FootageCaptureData = Cast<UFootageCaptureData>(InPose->GetCaptureData()))
1898         Объявляет — ECurvePresetType CurvePreset = LandmarkConfigHelper->GetCurvePresetFromIdentityPose(PoseType);
1900         Если (bInProjectFootage)
1902           Объявляет — FMinimalViewInfo ViewInfo;
1903           Вызывает SceneCaptureComponent->GetCameraView(0, ViewInfo)
1905           Объявляет — FVector2D WidgetSize = GetMetaHumanIdentityViewportClient()->GetWidgetSize();
1906           Объявляет — FIntRect ViewRect = FIntRect(0, 0, WidgetSize.X, WidgetSize.Y);
1907           Записывает в ViewInfo.AspectRatio значение WidgetSize.X / WidgetSize.Y
1908           Записывает в ViewInfo.FOV значение ViewportClient->ViewFOV
1910           Объявляет — UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>();
1911           Объявляет — FTransform PoseMeshTransform = InPromotedFrame->HeadAlignment;
1912           Объявляет — const TMap<EIdentityPartMeshes, TArray<FVector>> Vertices = Face->GetConformalVerticesForTransform(PoseMeshTransform, PoseType);
1913           Записывает в ContourData значение LandmarkConfigHelper->ProjectPromotedFrameCurvesOnTemplateMesh(ViewInfo, Vertices, CurvePreset, ViewRect)
1916           Перебор — for (TPair<FString, FTrackingContour>& Data : ContourData.TrackingContours)
1918             Перебор — for (FVector2D& Point : Data.Value.DensePoints)
1920               Записывает в Point значение GetMetaHumanIdentityViewportClient()->GetPointPositionOnImage(Point)
1924         Иначе
1926           Объявляет — const FIntPoint TextureResolution = FootageCaptureData->GetFootageColorResolution();
1927           Записывает в ContourData значение LandmarkConfigHelper->GetDefaultContourDataFromConfig(FVector2D(TextureResolution.X, TextureResolution.Y), CurvePreset)
1933 Возвращает ContourData
```

<a id="sym-481338"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetIdentityPartsEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1936 · function

```
const TSharedPtr<SMetaHumanIdentityPartsEditor> FMetaHumanIdentityAssetEditorToolkit::GetIdentityPartsEditor() const
```

AST · строки 1936–1939

```
1938 Возвращает IdentityPartsEditor
```

<a id="sym-481339"></a>

## FMetaHumanIdentityAssetEditorToolkit::ActiveCurvesAreValidForConforming

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1941 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::ActiveCurvesAreValidForConforming() const
```

AST · строки 1941–1963

```
1943 Объявляет — FBox2D TexCanvas = FBox2D(FVector2D(0,0), FVector2D(UMetaHumanIdentityPromotedFrame::DefaultTrackerImageSize.X, UMetaHumanIdentityPromotedFrame::DefaultTrackerImageSize.Y));
1944 Если (IsUsingFootageData())
1946   Объявляет — const UFootageCaptureData* FootageData = Cast<UFootageCaptureData>(GetAvailableCaptureDataFromExistingPoses());
1947   Объявляет — const FIntPoint TextureResolution = FootageData->GetFootageColorResolution();
1948   Записывает в TexCanvas значение FBox2D(FVector2D(0, 0), FVector2D(TextureResolution.X, TextureResolution.Y))
1951 Если (UMetaHumanIdentityPose* Pose = PromotedFramesEditorWidget->GetIdentityPose())
1953   Перебор — for (const UMetaHumanIdentityPromotedFrame* PromotedFrame : Pose->PromotedFrames)
1955     Если (!PromotedFrame->AreActiveCurvesValidForConforming(TexCanvas))
1957       Возвращает false
1962 Возвращает true
```

<a id="sym-481340"></a>

## FMetaHumanIdentityAssetEditorToolkit::TrackPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1965 · function

```
void FMetaHumanIdentityAssetEditorToolkit::TrackPromotedFrame(UMetaHumanIdentityPromotedFrame * InPromotedFrame,const TArray<FColor> & InImageData,int32 InWidth,int32 InHeight,const FString & InDepthFramePath)
```

AST · строки 1965–1974

```
1967 Если (!InPromotedFrame->ContourTracker || Identity->IsFrameTrackingPipelineProcessing() || !Identity->GetMetaHumanAuthoringObjectsPresent() || !FMetaHumanSupportedRHI::IsSupported())
1969   Завершает вызов без значения
1972 Объявляет — const bool bShowProgress = true;
1973 Вызывает Identity->StartFrameTrackingPipeline(InImageData, InWidth, InHeight, InDepthFramePath, SelectedIdentityPose.Get(), InPromotedFrame, bShowProgress)
```

<a id="sym-481341"></a>

## FMetaHumanIdentityAssetEditorToolkit::CaptureSceneForPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 1976 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::CaptureSceneForPromotedFrame(class UMetaHumanIdentityPromotedFrame * InPromotedFrame,FIntPoint & OutImageSize,TArray<FColor> & OutLocalSamples,FString & OutDepthFramePath)
```

AST · строки 1976–2067

```
1978 Если (UMetaHumanIdentityCameraFrame* CameraFrame = Cast<UMetaHumanIdentityCameraFrame>(InPromotedFrame))
1980   Записывает в OutDepthFramePath значение FString{}
1983   Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1985     Объявляет — constexpr bool bInstance = true;
1986     Если (UPrimitiveComponent* TemplateMeshComponentInstance = IdentityPartsEditor->GetPrimitiveComponent(Face->TemplateMeshComponent, bInstance))
1988       Вызывает SceneCaptureComponent->HideComponent(TemplateMeshComponentInstance)
1991       Объявляет — constexpr bool bIncludeAllDescendants = true;
1992       Объявляет — TArray<USceneComponent*> ChildComponents;
1993       Вызывает TemplateMeshComponentInstance->GetChildrenComponents(bIncludeAllDescendants, ChildComponents)
1995       Перебор — for (USceneComponent* ChildComponent : ChildComponents)
1997         Если (UPrimitiveComponent* ChildPrimitiveComponent = Cast<UPrimitiveComponent>(ChildComponent))
1999           Вызывает SceneCaptureComponent->HideComponent(ChildPrimitiveComponent)
2004     Если (UPrimitiveComponent* RigComponentInstance = IdentityPartsEditor->GetPrimitiveComponent(Face->RigComponent, bInstance))
2006       Вызывает SceneCaptureComponent->HideComponent(RigComponentInstance)
2011   Записывает в SceneCaptureComponent->FOVAngle значение CameraFrame->CameraViewFOV
2012   Вызывает SceneCaptureComponent->SetWorldTransform(CameraFrame->GetCameraTransform())
2015   Записывает в SceneCaptureComponent->ShowFlags значение FEngineShowFlags{ ESFIM_Editor }
2016   Вызывает SceneCaptureComponent->ShowFlags.SetSelectionOutline(GetDefault<ULevelEditorViewportSettings>()->bUseSelectionOutline)
2017   Вызывает SceneCaptureComponent->ShowFlags.SetAntiAliasing(false)
2020   Объявляет — const EViewModeIndex ViewMode = CameraFrame->ViewMode;
2021   Вызывает ensure(ViewMode == EViewModeIndex::VMI_Lit || ViewMode == EViewModeIndex::VMI_Unlit || ViewMode == EViewModeIndex::VMI_LightingOnly)
2022   Объявляет — const bool bCanDisableToneMapping = false;
2023   Вызывает EngineShowFlagOverride(ESFIM_Editor, ViewMode, SceneCaptureComponent->ShowFlags, bCanDisableToneMapping)
2026   Записывает в SceneCaptureComponent->PostProcessSettings значение GetMetaHumanIdentityViewportClient()->GetPostProcessSettingsForCurrentView()
2028   Вызывает SceneCaptureComponent->CaptureScene()
2029   Вызывает SceneCaptureComponent->ClearHiddenComponents()
2031   Если (UKismetRenderingLibrary::ReadRenderTarget(SceneCaptureComponent->TextureTarget, SceneCaptureComponent->TextureTarget, OutLocalSamples))
2033     Записывает в OutImageSize значение UMetaHumanIdentityPromotedFrame::DefaultTrackerImageSize
2035     Возвращает true
2037   Иначе
2039     Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Failed to read image for tracking from Promoted Frame '%ls'", *InPromotedFrame->GetName())
2042 Иначе
2042   Если (UMetaHumanIdentityFootageFrame* FootageFrame = Cast<UMetaHumanIdentityFootageFrame>(InPromotedFrame))
2044     Объявляет — UFootageCaptureData* FootageCaptureData = GetFootageCaptureData();
2045     Если (FootageCaptureData)
2047       Объявляет — UFootageCaptureData::FVerifyResult Result = FootageCaptureData->VerifyData(ECaptureDataInitializedCheck::Full);
2049       Если (!Result.HasError())
2051         Объявляет — FString ImagePath = UPromotedFrameUtils::GetImagePathForFrame(FootageCaptureData, GetCamera(), FootageFrame->FrameNumber, true /* image sequence */, GetTimecodeAlignment());
2052         Записывает в OutDepthFramePath значение UPromotedFrameUtils::GetImagePathForFrame(FootageCaptureData, GetCamera(), FootageFrame->FrameNumber, false /* depth sequence */, GetTimecodeAlignment())
2054         Если (!ImagePath.IsEmpty())
2056           Возвращает UPromotedFrameUtils::GetPromotedFrameAsPixelArrayFromDisk(ImagePath, OutImageSize, OutLocalSamples)
2059       Иначе
2061         Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Footage Capture Data asset doesn't contain valid data: '%ls'", *Result.StealError())
2066 Возвращает false
```

<a id="sym-481342"></a>

## FMetaHumanIdentityAssetEditorToolkit::UpdatePromotedFrameTexture

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2069 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::UpdatePromotedFrameTexture(const FFrameNumber & InFrameNumber)
```

AST · строки 2069–2090

```
2071 Объявляет — bool bSuccess = false;
2072 Объявляет — FString FilePath;
2073 Если (PopulateImageTextureFromDisk(InFrameNumber, FilePath))
2075   Если (PopulateDepthTextureFromDisk(InFrameNumber, FilePath))
2077     Записывает в bSuccess значение true
2079   Иначе
2081     Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Failed to load the depth texture: '%ls'", *FilePath)
2084 Иначе
2086   Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Failed to load the image texture: '%ls'", *FilePath)
2089 Возвращает bSuccess
```

<a id="sym-481343"></a>

## FMetaHumanIdentityAssetEditorToolkit::PopulateImageTextureFromDisk

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2092 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::PopulateImageTextureFromDisk(const FFrameNumber & InFrameNumber,FString & OutTexturePath)
```

AST · строки 2092–2121

```
2094 Объявляет — UFootageCaptureData* FootageCaptureData = GetFootageCaptureData();
2095 Если (FootageCaptureData)
2097   Объявляет — UFootageCaptureData::FVerifyResult Result = FootageCaptureData->VerifyData(ECaptureDataInitializedCheck::Full);
2099   Если (!Result.HasError())
2101     Объявляет — const bool bIsImageSequence = true;
2102     Записывает в OutTexturePath значение UPromotedFrameUtils::GetImagePathForFrame(FootageCaptureData, GetCamera(), InFrameNumber.Value, bIsImageSequence, GetTimecodeAlignment())
2104     Если (!OutTexturePath.IsEmpty())
2106       Если (UTexture2D* LoadedTex = UPromotedFrameUtils::GetBGRATextureFromFile(OutTexturePath))
2108         Записывает в PromotedFrameTexture.Key значение LoadedTex
2109         Возвращает true
2113   Иначе
2115     Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Footage Capture Data asset doesn't contain valid data: '%ls'", *Result.StealError())
2119 Записывает в PromotedFrameTexture.Key значение nullptr
2120 Возвращает false
```

<a id="sym-481344"></a>

## FMetaHumanIdentityAssetEditorToolkit::PopulateDepthTextureFromDisk

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2123 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::PopulateDepthTextureFromDisk(const FFrameNumber & InFrameNumber,FString & OutTexturePath)
```

AST · строки 2123–2150

```
2125 Объявляет — bool bSuccess = false;
2127 Объявляет — UFootageCaptureData* FootageCaptureData = GetFootageCaptureData();
2128 Если (FootageCaptureData)
2130   Объявляет — UFootageCaptureData::FVerifyResult Result = FootageCaptureData->VerifyData(ECaptureDataInitializedCheck::Full);
2132   Если (!Result.HasError())
2134     Объявляет — const bool bIsImageSequence = false;
2135     Записывает в OutTexturePath значение UPromotedFrameUtils::GetImagePathForFrame(FootageCaptureData, GetCamera(), InFrameNumber.Value, bIsImageSequence, GetTimecodeAlignment())
2137     Если (!OutTexturePath.IsEmpty())
2139       Записывает в PromotedFrameTexture.Value значение UPromotedFrameUtils::GetDepthTextureFromFile(OutTexturePath)
2140       Записывает в bSuccess значение PromotedFrameTexture.Value != nullptr
2143   Иначе
2145     Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Footage Capture Data asset doesn't contain valid data: '%ls'", *Result.StealError())
2149 Возвращает bSuccess
```

<a id="sym-481345"></a>

## FMetaHumanIdentityAssetEditorToolkit::MakeMeshAssetPickerMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2152 · function

```
void FMetaHumanIdentityAssetEditorToolkit::MakeMeshAssetPickerMenu(UToolMenu * InToolMenu,TFunction<void (const FAssetData & InAssetData)> InCallbackFunction) const
```

AST · строки 2152–2208

```
2154 Если (Identity->FindPartOfClass<UMetaHumanIdentityFace>() != nullptr)
2156   Объявляет — TSharedRef<SWidget> WarningMessageBox = SNew(SBox) .Padding(FMargin{ 0.0f, 4.0f }) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("CantSelectMeshMessage", "This MetaHuman Identity already has a Face part. Remove it first to use this functionality")) ];
2165   Вызывает InToolMenu->AddMenuEntry(TEXT("CantSelectMesh"), FToolMenuEntry::InitMenuEntry(TEXT("CantSelectMesh"), FToolUIActionChoice{}, WarningMessageBox))
2167 Иначе
2169   Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")).Get();
2171   Объявляет — FAssetPickerConfig AssetPickerConfig;
2172   Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
2174   Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UStaticMesh::StaticClass()->GetClassPathName())
2175   Вызывает AssetPickerConfig.Filter.ClassPaths.Add(USkeletalMesh::StaticClass()->GetClassPathName())
2177   Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
2178   Записывает в AssetPickerConfig.bAllowNullSelection значение false
2179   Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
2181   Объявляет — auto HandleAssetSelected = [InCallbackFunction](const FAssetData& InAssetData) { InCallbackFunction(InAssetData); FSlateApplication::Get().DismissAllMenus(); };
2188   Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda(HandleAssetSelected)
2190   Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateLambda([HandleAssetSelected](const TArray<FAssetData>& InAssetDataList) { if (!InAssetDataList.IsEmpty()) { HandleAssetSelected(InAssetDataList[0].GetAsset()); } })
2198   Объявляет — TSharedRef<SWidget> AssetPicker = SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) .Padding(FMargin{ 10.0f }) [ ContentBrowser.CreateAssetPicker(AssetPickerConfig) ];
2206   Вызывает InToolMenu->AddMenuEntry(TEXT("SelectMeshMenu"), FToolMenuEntry::InitMenuEntry(TEXT("MeshAssetPicker"), FToolUIActionChoice{}, AssetPicker))
```

<a id="sym-481346"></a>

## FMetaHumanIdentityAssetEditorToolkit::MakeMeshAssetPickerMenu::__anonfcfb10a10902

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2182 · function

```
FMetaHumanIdentityAssetEditorToolkit::MakeMeshAssetPickerMenu::__anonfcfb10a10902(const FAssetData& InAssetData)
```

Лямбда AST · строки 2182–2186

```
2181 Захват лямбды — [InCallbackFunction]
2183 Вызывает InCallbackFunction(InAssetData)
2185 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-481347"></a>

## FMetaHumanIdentityAssetEditorToolkit::MakeMeshAssetPickerMenu::__anonfcfb10a10a02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2191 · function

```
FMetaHumanIdentityAssetEditorToolkit::MakeMeshAssetPickerMenu::__anonfcfb10a10a02(const TArray<FAssetData>& InAssetDataList)
```

Лямбда AST · строки 2191–2196

```
2190 Захват лямбды — [HandleAssetSelected]
2192 Если (!InAssetDataList.IsEmpty())
2194   Вызывает HandleAssetSelected(InAssetDataList[0].GetAsset())
```

<a id="sym-481348"></a>

## FMetaHumanIdentityAssetEditorToolkit::MakeAssetPickerForCaptureDataType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2210 · function

```
TSharedRef<SWidget> FMetaHumanIdentityAssetEditorToolkit::MakeAssetPickerForCaptureDataType(UClass * InCaptureDataClass)
```

AST · строки 2210–2268

```
2212 Если (!CanCreateComponents())
2214   Возвращает SNew(SBox) .Padding(FMargin{ 0.0f, 4.0f }) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("CantCreateComponentsMessage", "This MetaHuman Identity already has a Face part. Remove it first to use this functionality")) ]
2223 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")).Get();
2225 Объявляет — FAssetPickerConfig AssetPickerConfig;
2226 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
2228 Если (InCaptureDataClass->IsChildOf<UMeshCaptureData>())
2231   Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UStaticMesh::StaticClass()->GetClassPathName())
2232   Вызывает AssetPickerConfig.Filter.ClassPaths.Add(USkeletalMesh::StaticClass()->GetClassPathName())
2234 Иначе
2237   Вызывает AssetPickerConfig.Filter.ClassPaths.Add(InCaptureDataClass->GetClassPathName())
2240 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
2241 Записывает в AssetPickerConfig.bAllowNullSelection значение false
2242 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
2244 Объявляет — auto HandleAssetSelected = [this](const FAssetData& InAssetData) { IdentityPartsEditor->AddPartsFromAsset(InAssetData.GetAsset()); FSlateApplication::Get().DismissAllMenus(); };
2251 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda(HandleAssetSelected)
2253 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateLambda([HandleAssetSelected](const TArray<FAssetData>& InAssetDataList) { if (!InAssetDataList.IsEmpty()) { HandleAssetSelected(InAssetDataList[0].GetAsset()); } })
2261 Возвращает SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) .Padding(FMargin{ 10.0f }) [ ContentBrowser.CreateAssetPicker(AssetPickerConfig) ]
```

<a id="sym-481349"></a>

## FMetaHumanIdentityAssetEditorToolkit::MakeAssetPickerForCaptureDataType::__anonfcfb10a10b02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2245 · function

```
FMetaHumanIdentityAssetEditorToolkit::MakeAssetPickerForCaptureDataType::__anonfcfb10a10b02(const FAssetData& InAssetData)
```

Лямбда AST · строки 2245–2249

```
2244 Захват лямбды — [this]
2246 Вызывает IdentityPartsEditor->AddPartsFromAsset(InAssetData.GetAsset())
2248 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-481350"></a>

## FMetaHumanIdentityAssetEditorToolkit::MakeAssetPickerForCaptureDataType::__anonfcfb10a10c02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2254 · function

```
FMetaHumanIdentityAssetEditorToolkit::MakeAssetPickerForCaptureDataType::__anonfcfb10a10c02(const TArray<FAssetData>& InAssetDataList)
```

Лямбда AST · строки 2254–2259

```
2253 Захват лямбды — [HandleAssetSelected]
2255 Если (!InAssetDataList.IsEmpty())
2257   Вызывает HandleAssetSelected(InAssetDataList[0].GetAsset())
```

<a id="sym-481351"></a>

## FMetaHumanIdentityAssetEditorToolkit::MakeCreateComponentsMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2270 · function

```
void FMetaHumanIdentityAssetEditorToolkit::MakeCreateComponentsMenu(UToolMenu * InToolMenu)
```

AST · строки 2270–2290

```
2272 Объявляет — FToolMenuSection& CreateComponentsSection = InToolMenu->AddSection(TEXT("CreateComponentsSection"), LOCTEXT("CreateComponentsSection", "Create Components"));
2274 Вызывает CreateComponentsSection.AddSubMenu(TEXT("FromMeshSubMenu"), LOCTEXT("ComponentsFromMeshSubMenuLabel", "From Mesh"), TAttribute<FText>::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::GetComponentsFromMeshTooltip), FNewToolMenuChoice{ FOnGetContent::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::MakeAssetPickerForCaptureDataType, UMeshCaptureData::StaticClass()) }, false, FSlateIcon(TEXT("MetaHumanIdentityStyle"), TEXT("Identity.Tools.ComponentsFromMesh"), TEXT("Identity.Tools.ComponentsFromMesh")) )
2282 Вызывает CreateComponentsSection.AddSubMenu(TEXT("FromFootageSubMenu"), LOCTEXT("ComponentsFromFootageSubMenuLabel", "From Footage"), TAttribute<FText>::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::GetComponentsFromFootageTooltip), FNewToolMenuChoice{ FOnGetContent::CreateSP(this, &FMetaHumanIdentityAssetEditorToolkit::MakeAssetPickerForCaptureDataType, UFootageCaptureData::StaticClass()) }, false, FSlateIcon(TEXT("MetaHumanIdentityStyle"), TEXT("Identity.Tools.ComponentsFromFootage"), TEXT("Identity.Tools.ComponentsFromFootage")) )
```

<a id="sym-481352"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetComponentsFromMeshTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2292 · function

```
FText FMetaHumanIdentityAssetEditorToolkit::GetComponentsFromMeshTooltip() const
```

AST · строки 2292–2302

```
2294 Если (CanCreateComponents())
2296   Возвращает LOCTEXT("FromMeshSubMenuTooltip", "Create all the required components for this MetaHuman Identity from a Static or Skeletal Mesh")
2298 Иначе
2300   Возвращает LOCTEXT("FromMeshSubMenuTooltipDisabled", "Remove existing Face component to enable this option")
```

<a id="sym-481353"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetComponentsFromFootageTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2304 · function

```
FText FMetaHumanIdentityAssetEditorToolkit::GetComponentsFromFootageTooltip() const
```

AST · строки 2304–2314

```
2306 Если (CanCreateComponents())
2308   Возвращает LOCTEXT("FromFootageSubMenuTooltip", "Create all the required components for this MetaHuman Identity from a Capture Data (Footage)")
2310 Иначе
2312   Возвращает LOCTEXT("FromFootageSubMenuTooltipDisabled", "Remove existing Face component to enable this option")
```

<a id="sym-481354"></a>

## FMetaHumanIdentityAssetEditorToolkit::IsUsingFootageData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2316 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::IsUsingFootageData() const
```

AST · строки 2316–2324

```
2318 Если (UCaptureData* CaptureData = GetAvailableCaptureDataFromExistingPoses())
2320   Возвращает CaptureData->IsA<UFootageCaptureData>()
2323 Возвращает false
```

<a id="sym-481355"></a>

## FMetaHumanIdentityAssetEditorToolkit::IsUsingMeshData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2326 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::IsUsingMeshData() const
```

AST · строки 2326–2334

```
2328 Если (UCaptureData* CaptureData = GetAvailableCaptureDataFromExistingPoses())
2330   Возвращает CaptureData->IsA<UMeshCaptureData>()
2333 Возвращает false
```

<a id="sym-481356"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetFootageCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2336 · function

```
UFootageCaptureData * FMetaHumanIdentityAssetEditorToolkit::GetFootageCaptureData() const
```

AST · строки 2336–2347

```
2338 Если (UCaptureData* CaptureData = GetAvailableCaptureDataFromExistingPoses())
2340   Если (UFootageCaptureData* FootageData = Cast<UFootageCaptureData>(CaptureData))
2342     Возвращает FootageData
2346 Возвращает nullptr
```

<a id="sym-481357"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetTimecodeAlignment

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2349 · function

```
ETimecodeAlignment FMetaHumanIdentityAssetEditorToolkit::GetTimecodeAlignment() const
```

AST · строки 2349–2357

```
2351 Если (const UMetaHumanIdentityPose* Pose = GetAvailablePoseWithCaptureData())
2353   Возвращает Pose->TimecodeAlignment
2356 Возвращает ETimecodeAlignment::None
```

<a id="sym-481358"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetCamera

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2359 · function

```
FString FMetaHumanIdentityAssetEditorToolkit::GetCamera() const
```

AST · строки 2359–2367

```
2361 Если (const UMetaHumanIdentityPose* Pose = GetAvailablePoseWithCaptureData())
2363   Возвращает Pose->Camera
2366 Возвращает TEXT("")
```

<a id="sym-481359"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetAvailableCaptureDataFromExistingPoses

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2369 · function

```
UCaptureData * FMetaHumanIdentityAssetEditorToolkit::GetAvailableCaptureDataFromExistingPoses() const
```

AST · строки 2369–2380

```
2371 Если (const UMetaHumanIdentityPose* Pose = GetAvailablePoseWithCaptureData())
2373   Если (Pose->GetCaptureData() != nullptr)
2375     Возвращает Pose->GetCaptureData()
2379 Возвращает nullptr
```

<a id="sym-481360"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetAvailablePoseWithCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2382 · function

```
UMetaHumanIdentityPose * FMetaHumanIdentityAssetEditorToolkit::GetAvailablePoseWithCaptureData() const
```

AST · строки 2382–2404

```
2384 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
2387   Если (SelectedIdentityPose.IsValid() && SelectedIdentityPose->GetCaptureData())
2389     Возвращает SelectedIdentityPose.Get()
2392   Перебор — for (EIdentityPoseType PoseType : TEnumRange<EIdentityPoseType>())
2394     Если (UMetaHumanIdentityPose* Pose = Face->FindPoseByType(PoseType))
2396       Если (Pose->GetCaptureData() != nullptr)
2398         Возвращает Pose
2403 Возвращает nullptr
```

<a id="sym-481361"></a>

## FMetaHumanIdentityAssetEditorToolkit::SetUpEditorForCaptureDataType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2406 · function

```
void FMetaHumanIdentityAssetEditorToolkit::SetUpEditorForCaptureDataType()
```

AST · строки 2406–2423

```
2408 Объявляет — bool bShowTimeline = false;
2410 Если (UCaptureData* CaptureData = GetAvailableCaptureDataFromExistingPoses())
2412   Вызывает UpdatedViewportForCaptureData(CaptureData, GetTimecodeAlignment(), GetCamera())
2414   Если (CaptureData->IsA<UFootageCaptureData>())
2416     Вызывает GetMetaHumanIdentityViewportClient()->UpdateABVisibility()
2418     Записывает в bShowTimeline значение true
2422 Вызывает UpdateTimelineTabVisibility(bShowTimeline)
```

<a id="sym-481362"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleCaptureDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2425 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleCaptureDataChanged(UCaptureData * InCaptureData,ETimecodeAlignment InTimecodeAlignment,const FString & InCamera,bool bInResetRanges)
```

AST · строки 2425–2447

```
2428 Объявляет — bool bUpdateCurrentSelection = SelectedIdentityPose.IsValid() && SelectedIdentityPose->GetCaptureData() == InCaptureData;
2431 Если (InCaptureData == nullptr || bUpdateCurrentSelection)
2433   Вызывает ClearMediaTracks()
2434   Вызывает DestroyDepthMeshComponent()
2435   Вызывает UpdatedViewportForCaptureData(InCaptureData, InTimecodeAlignment, InCamera)
2437   Если (IsUsingFootageData() && bInResetRanges)
2439     Объявляет — FFrameNumber FirstFrameInRange = Sequence->GetMovieScene()->GetPlaybackRange().GetLowerBoundValue();
2440     Объявляет — FFrameTime FirstFrameAsTime = FFrameTime{ FirstFrameInRange };
2441     Вызывает TimelineSequencer->SetGlobalTime(FirstFrameAsTime)
2442     Вызывает HandleSequencerGlobalTimeChanged()
2446 Вызывает UpdateTimelineTabVisibility(IsUsingFootageData())
```

<a id="sym-481363"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleIdentityPartRemoved

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2449 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleIdentityPartRemoved(UMetaHumanIdentityPart * InIdentityPart)
```

AST · строки 2449–2455

```
2451 Если (InIdentityPart != nullptr && InIdentityPart->IsA<UMetaHumanIdentityFace>())
2453   Вызывает HandleCaptureDataChanged(nullptr, ETimecodeAlignment::None, TEXT(""), true)
```

<a id="sym-481364"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleIdentityPoseAdded

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2457 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleIdentityPoseAdded(UMetaHumanIdentityPose * InIdentityPose,UMetaHumanIdentityPart * InIdentityPart)
```

AST · строки 2457–2470

```
2459 Если (InIdentityPose != nullptr && InIdentityPose->PoseType == EIdentityPoseType::Teeth)
2461   Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
2463     Если (UMetaHumanIdentityPose* NeutralPose = Face->FindPoseByType(EIdentityPoseType::Neutral))
2465       Вызывает InIdentityPose->SetCaptureData(NeutralPose->GetCaptureData())
2466       Записывает в InIdentityPose->Camera значение NeutralPose->Camera
```

<a id="sym-481365"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleIdentityPoseRemoved

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2472 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleIdentityPoseRemoved(UMetaHumanIdentityPose * InIdentityPose,UMetaHumanIdentityPart * InIdentityPart)
```

AST · строки 2472–2481

```
2474 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
2476   Если (Face->GetPoses().IsEmpty())
2478     Вызывает HandleCaptureDataChanged(nullptr, ETimecodeAlignment::None, TEXT(""), true)
```

<a id="sym-481366"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleSequencerMovieSceneDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2483 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleSequencerMovieSceneDataChanged(EMovieSceneDataChangeType InDataChangeType)
```

AST · строки 2483–2498

```
2485 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FMetaHumanIdentityAssetEditorToolkit::HandleSequencerMovieSceneDataChanged)
2487 Если (PromotedFramesEditorWidget && IsUsingFootageData())
2489   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
2490   Вызывает check(MovieScene)
2493   Если (UMetaHumanIdentityPose* Pose = PromotedFramesEditorWidget->GetIdentityPose())
2495     Вызывает PromotedFramesEditorWidget->RecreateAllPromotedFramesButtons()
```

<a id="sym-481367"></a>

## FMetaHumanIdentityAssetEditorToolkit::UpdateTimelineTabVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2500 · function

```
void FMetaHumanIdentityAssetEditorToolkit::UpdateTimelineTabVisibility(bool InIsCaptureFootage)
```

AST · строки 2500–2515

```
2502 Если (TabManager.IsValid())
2504   Объявляет — TSharedPtr<SDockTab> ActiveTab = TabManager->FindExistingLiveTab(TimelineTabId);
2506   Если (ActiveTab && !InIsCaptureFootage)
2508     Вызывает ActiveTab->RequestCloseTab()
2510   Иначе
2510     Если (!ActiveTab && InIsCaptureFootage)
2512       Вызывает TabManager->TryInvokeTab(TimelineTabId)
```

<a id="sym-481368"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleSequencerKeyAdded

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2517 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleSequencerKeyAdded(FMovieSceneChannel * InChannel,const TArray<FKeyAddOrDeleteEventItem> & InItems)
```

AST · строки 2517–2537

```
2519 Если (PromotedFramesEditorWidget && InItems.Num() == 1)
2521   Объявляет — TArrayView<const FKeyHandle> Handles;
2522   Объявляет — TArrayView<FFrameNumber> FrameNumbers;
2523   Вызывает InChannel->GetKeyTimes(Handles, FrameNumbers)
2525   Объявляет — FMetaHumanMovieSceneChannel* MetaHumanChannel = static_cast<FMetaHumanMovieSceneChannel*>(InChannel);
2526   Если (MetaHumanChannel)
2528     Объявляет — int32 CurrentKeyIndex = MetaHumanChannel->GetTimes().Find(InItems.Last().Frame);
2529     Объявляет — bool CreatedWithWidgetButton = MetaHumanChannel->GetValues()[CurrentKeyIndex];
2531     Если (!CreatedWithWidgetButton)
2533       Вызывает PromotedFramesEditorWidget->HandleOnAddPromotedFrameClicked()
```

<a id="sym-481369"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleSequencerKeyRemoved

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2539 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleSequencerKeyRemoved(FMovieSceneChannel * InChannel,const TArray<FKeyAddOrDeleteEventItem> & InItems)
```

AST · строки 2539–2572

```
2541 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
2542 Вызывает check(MovieScene)
2543 Если (PromotedFramesEditorWidget)
2545   Если (UMetaHumanIdentityPose* Pose = PromotedFramesEditorWidget->GetIdentityPose())
2547     Перебор — for (const FKeyAddOrDeleteEventItem& Item : InItems)
2549       Объявляет — const FFrameTime FrameTime = FFrameRate::TransformTime(Item.Frame.Value, MovieScene->GetTickResolution(), MovieScene->GetDisplayRate());
2552       Объявляет — TObjectPtr<UMetaHumanIdentityPromotedFrame>* FrameToRemove = Pose->PromotedFrames.FindByPredicate([FrameTime](const UMetaHumanIdentityPromotedFrame* InPromotedFrame) { if (const UMetaHumanIdentityFootageFrame* FootageFrame = Cast<UMetaHumanIdentityFootageFrame>(InPromotedFrame)) { return FootageFrame->FrameNumber == FrameTime.FrameNumber.Value; } return false; });
2562       Если (FrameToRemove != nullptr)
2564         Если (UMetaHumanIdentityFootageFrame* FootageFrame = Cast<UMetaHumanIdentityFootageFrame>(*FrameToRemove))
2566           Вызывает PromotedFramesEditorWidget->HandlePromotedFrameRemovedFromSequencer(FootageFrame->FrameNumber)
```

<a id="sym-481370"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleSequencerKeyRemoved::__anonfcfb10a10d02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2553 · function

```
FMetaHumanIdentityAssetEditorToolkit::HandleSequencerKeyRemoved::__anonfcfb10a10d02(const UMetaHumanIdentityPromotedFrame* InPromotedFrame)
```

Лямбда AST · строки 2553–2560

```
2552 Захват лямбды — [FrameTime]
2554 Если (const UMetaHumanIdentityFootageFrame* FootageFrame = Cast<UMetaHumanIdentityFootageFrame>(InPromotedFrame))
2556   Возвращает FootageFrame->FrameNumber == FrameTime.FrameNumber.Value
2559 Возвращает false
```

<a id="sym-481371"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleFootageDepthDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2574 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleFootageDepthDataChanged(float InNear,float InFar)
```

AST · строки 2574–2594

```
2576 Если (UMetaHumanIdentityPose* Pose = GetAvailablePoseWithCaptureData())
2578   Объявляет — UMetaHumanFootageComponent* FootageComponent = CastChecked<UMetaHumanFootageComponent>(Pose->CaptureDataSceneComponent);
2580   Если (UMetaHumanFootageComponent* FootageComponentInstance = Cast<UMetaHumanFootageComponent>(IdentityPartsEditor->GetPrimitiveComponent(FootageComponent, true)))
2582     Вызывает FootageComponentInstance->SetDepthRange(InNear, InFar)
2589     Вызывает FMetaHumanToolkitBase::HandleSequencerGlobalTimeChanged()
2591     Вызывает GetMetaHumanIdentityViewportClient()->Invalidate()
```

<a id="sym-481372"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleUndoOrRedoTransaction

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2596 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleUndoOrRedoTransaction(const FTransaction * InTransaction)
```

AST · строки 2596–2633

```
2600 Объявляет — bool bIdentityPartsEditorModified = false;
2601 Если (IdentityPartsEditor.IsValid())
2603   Записывает в bIdentityPartsEditorModified значение IdentityPartsEditor->HandleUndoOrRedoTransaction(InTransaction)
2606 Если (PromotedFramesEditorWidget.IsValid())
2608   Вызывает PromotedFramesEditorWidget->HandleUndoOrRedoTransaction(InTransaction)
2610   Если (!PromotedFramesEditorWidget->GetSelectedPromotedFrame())
2612     Вызывает OutlinerWidget->SetPromotedFrame(nullptr, INDEX_NONE, EIdentityPoseType::Invalid)
2617 Если (bIdentityPartsEditorModified && IsUsingFootageData())
2619   Объявляет — UMetaHumanIdentityPose* Pose = GetAvailablePoseWithCaptureData();
2621   Вызывает ClearMediaTracks()
2623   Вызывает UpdateTimelineTabVisibility(IsUsingFootageData())
2625   Если (PromotedFramesEditorWidget.IsValid())
2627     Вызывает PromotedFramesEditorWidget->SetIdentityPose(SelectedIdentityPose.IsValid() ? SelectedIdentityPose.Get() : nullptr)
2630   Вызывает UpdateTimelineForFootage(Cast<UFootageCaptureData>(Pose->GetCaptureData()), Pose->TimecodeAlignment, Pose->Camera)
2631   Вызывает GetMetaHumanIdentityViewportClient()->UpdateABVisibility()
```

<a id="sym-481373"></a>

## FMetaHumanIdentityAssetEditorToolkit::IsTimelineEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2635 · function

```
bool FMetaHumanIdentityAssetEditorToolkit::IsTimelineEnabled() const
```

AST · строки 2635–2650

```
2637 Вызывает MHA_CPUPROFILER_EVENT_SCOPE(FMetaHumanIdentityAssetEditorToolkit::IsTimelineEnabled)
2639 Объявляет — bool TimelineEnabled = false;
2641 Если (Sequence && Sequence->GetMovieScene() && ColourMediaTrack)
2643   Если (SelectedIdentityPose.IsValid() && SelectedIdentityPose->IsCaptureDataValid())
2645     Записывает в TimelineEnabled значение PromotedFramesEditorWidget->GetSelectedPromotedFrame() == nullptr
2649 Возвращает TimelineEnabled
```

<a id="sym-481374"></a>

## FMetaHumanIdentityAssetEditorToolkit::UpdateKeysForSelectedPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2652 · function

```
void FMetaHumanIdentityAssetEditorToolkit::UpdateKeysForSelectedPose()
```

AST · строки 2652–2674

```
2654 Если (ColourMediaTrack && !ColourMediaTrack->GetAllSections().IsEmpty())
2656   Объявляет — UMovieSceneSection* Section = ColourMediaTrack->GetAllSections().Last();
2657   Вызывает check(Section)
2658   Вызывает Section->Modify()
2659   Объявляет — TArrayView<FMetaHumanMovieSceneChannel*> MediaTrackChannel = Section->GetChannelProxy().GetChannels<FMetaHumanMovieSceneChannel>();
2660   Вызывает MediaTrackChannel.Last()->Reset()
2662   Если (SelectedIdentityPose.IsValid())
2664     Перебор — for (UMetaHumanIdentityPromotedFrame* PromotedFrame : SelectedIdentityPose->PromotedFrames)
2666       Если (UMetaHumanIdentityFootageFrame* FootageFrame = Cast<UMetaHumanIdentityFootageFrame>(PromotedFrame))
2668         Объявляет — int32 FrameNumber = FootageFrame->FrameNumber;
2669         Вызывает AddSequencerKeyForFrameNumber(FrameNumber)
```

<a id="sym-481375"></a>

## FMetaHumanIdentityAssetEditorToolkit::AddSequencerKeyForFrameNumber

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2676 · function

```
void FMetaHumanIdentityAssetEditorToolkit::AddSequencerKeyForFrameNumber(int32 InFrameNumber)
```

AST · строки 2676–2691

```
2678 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
2679 Вызывает check(MovieScene)
2681 Объявляет — FFrameRate TickRate = MovieScene->GetTickResolution();
2682 Объявляет — FFrameRate SourceRate = MovieScene->GetDisplayRate();
2683 Объявляет — const FFrameTime FrameTime = FFrameRate::TransformTime(FFrameTime{ InFrameNumber }, SourceRate, TickRate);
2685 Если (!ChannelContainsKey(ColourMediaTrack, FrameTime.GetFrame()))
2687   Объявляет — UMovieSceneSection* Section = ColourMediaTrack->GetAllSections().Last();
2688   Вызывает Section->Modify()
2689   Вызывает Section->GetChannelProxy().GetChannels<FMetaHumanMovieSceneChannel>()[0]->GetData().AddKey(FrameTime.GetFrame(), true)
```

<a id="sym-481376"></a>

## FMetaHumanIdentityAssetEditorToolkit::UpdateTimelineForFootage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2693 · function

```
void FMetaHumanIdentityAssetEditorToolkit::UpdateTimelineForFootage(UFootageCaptureData * InFootageCaptureData,ETimecodeAlignment InTimecodeAlignment,const FString & InCamera)
```

AST · строки 2693–2786

```
2695 Записывает в ProcessingFrameRange значение TRange<FFrameNumber>(0, 0)
2696 Вызывает MediaFrameRanges.Reset()
2698 Если (InFootageCaptureData != nullptr)
2700   Объявляет — UFootageCaptureData::FVerifyResult Result = InFootageCaptureData->VerifyData(ECaptureDataInitializedCheck::Full);
2702   Объявляет — int32 ViewIndex = -1;
2704   Если (!Result.HasError() && InFootageCaptureData)
2706     Записывает в ViewIndex значение InFootageCaptureData->GetViewIndexByCameraName(InCamera)
2709   Если (ViewIndex >= 0 && ViewIndex < InFootageCaptureData->ImageSequences.Num() && ViewIndex < InFootageCaptureData->DepthSequences.Num())
2712     Вызывает Sequence->SetTickRate(InFootageCaptureData)
2715     Вызывает Sequence->GetMovieScene()->SetReadOnly(false)
2717     Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
2718     Вызывает check(MovieScene)
2720     Объявляет — const FFrameRate TickRate = MovieScene->GetTickResolution();
2722     Объявляет — TRange<FFrameNumber> MaxFrameRange;
2723     Вызывает InFootageCaptureData->GetFrameRanges(TickRate, InTimecodeAlignment, false, MediaFrameRanges, ProcessingFrameRange, MaxFrameRange)
2725     Объявляет — TObjectPtr<class UImgMediaSource> ImageSequence = InFootageCaptureData->ImageSequences[ViewIndex];
2726     Объявляет — TObjectPtr<class UImgMediaSource> DepthSequence = InFootageCaptureData->DepthSequences[ViewIndex];
2728     Объявляет — FTimecode ImageTimecode = UImageSequenceTimecodeUtils::GetTimecode(ImageSequence.Get());
2729     Объявляет — FTimecode DepthTimecode = UImageSequenceTimecodeUtils::GetTimecode(DepthSequence.Get());
2731     Объявляет — const TRange<FFrameNumber>& ImageFrameRange = MediaFrameRanges[ImageSequence];
2732     Объявляет — const TRange<FFrameNumber>& DepthFrameRange = MediaFrameRanges[DepthSequence];
2735     Вызывает SetMediaTrack(EMediaTrackType::Colour, UMetaHumanMovieSceneMediaTrack::StaticClass(), ImageSequence, ImageTimecode, ImageFrameRange.GetLowerBoundValue())
2736     Вызывает SetMediaTrack(EMediaTrackType::Depth, UMetaHumanMovieSceneMediaTrack::StaticClass(), DepthSequence, DepthTimecode, DepthFrameRange.GetLowerBoundValue())
2739     Объявляет — FMovieSceneEditorData& EditorData = MovieScene->GetEditorData();
2740     Объявляет — const float ViewTimeOffset = .1f;
2741     Записывает в EditorData.WorkStart значение TickRate.AsSeconds(MaxFrameRange.GetLowerBoundValue()) - ViewTimeOffset
2742     Записывает в EditorData.WorkEnd значение TickRate.AsSeconds(MaxFrameRange.GetUpperBoundValue()) + ViewTimeOffset
2743     Записывает в EditorData.ViewStart значение EditorData.WorkStart
2744     Записывает в EditorData.ViewEnd значение EditorData.WorkEnd
2746     Вызывает MovieScene->SetPlaybackRange(ProcessingFrameRange)
2749     Вызывает InFootageCaptureData->GetFrameRanges(ImageSequence->FrameRateOverride, InTimecodeAlignment, false, MediaFrameRanges, ProcessingFrameRange, MaxFrameRange)
2751     Объявляет — UMetaHumanIdentityPose* Pose = GetAvailablePoseWithCaptureData();
2753     Если (Pose && Pose->CaptureDataSceneComponent != nullptr)
2755       Объявляет — UMetaHumanFootageComponent* FootageComponent = CastChecked<UMetaHumanFootageComponent>(Pose->CaptureDataSceneComponent);
2756       Вызывает FootageComponent->SetCamera(Pose->Camera)
2757       Вызывает FootageComponent->SetMediaTextures(ColourMediaTexture, DepthMediaTexture)
2759       Объявляет — UMetaHumanFootageComponent* FootageComponentInstance = Cast<UMetaHumanFootageComponent>(IdentityPartsEditor->GetPrimitiveComponent(FootageComponent, true));
2760       Если (FootageComponentInstance)
2762         Вызывает FootageComponentInstance->SetCamera(Pose->Camera)
2764         Объявляет — constexpr bool bNotifyMaterial = false;
2765         Вызывает FootageComponentInstance->SetMediaTextures(ColourMediaTexture, DepthMediaTexture, bNotifyMaterial)
2769       Вызывает SetDepthMeshTexture(DepthMediaTexture)
2772     Вызывает TimelineSequencer->RefreshTree()
2774     Вызывает GetMetaHumanIdentityViewportClient()->SetTrackerImageSize(InFootageCaptureData->GetFootageColorResolution())
2776     Вызывает UpdateKeysForSelectedPose()
2779     Вызывает Sequence->GetMovieScene()->SetReadOnly(true)
2781   Иначе
2783     Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Footage Capture Data asset doesn't contain valid data: '%ls'", Result.HasError() ? *Result.StealError() : TEXT("Bad camera"))
```

<a id="sym-481377"></a>

## FMetaHumanIdentityAssetEditorToolkit::UpdateContourDataAfterHeadAlignment

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2788 · function

```
void FMetaHumanIdentityAssetEditorToolkit::UpdateContourDataAfterHeadAlignment(const TWeakObjectPtr<UMetaHumanIdentityPose> InPose)
```

AST · строки 2788–2809

```
2790 Если (InPose.IsValid())
2792   Перебор — for (UMetaHumanIdentityPromotedFrame* PromotedFrame : InPose->PromotedFrames)
2794     Объявляет — FFrameTrackingContourData ReprojectedContours = GetPoseSpecificContourDataForPromotedFrame(PromotedFrame, InPose, true);
2795     Перебор — for (const TPair<FString, FTrackingContour>& Contours : PromotedFrame->GetFrameTrackingContourData()->TrackingContours)
2797       Если (Contours.Value.State.bActive)
2799         Вызывает ReprojectedContours.TrackingContours.Remove(Contours.Key)
2803     Если (ReprojectedContours.ContainsData())
2805       Вызывает PromotedFrame->UpdateContourDataForIndividualCurves(ReprojectedContours)
```

<a id="sym-481378"></a>

## FMetaHumanIdentityAssetEditorToolkit::AddTemplateToMetaHumanToAssetMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2811 · function

```
void FMetaHumanIdentityAssetEditorToolkit::AddTemplateToMetaHumanToAssetMenu()
```

AST · строки 2811–2852

```
2813 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
2814 Объявляет — const FName AssetMainMenuName = UToolMenus::JoinMenuPaths(GetToolMenuName(), TEXT("Asset"));
2815 Объявляет — const FName SectionName = UToolMenus::JoinMenuPaths(AssetMainMenuName, TEXT("DynamicIdentityAssetMenuSection"));
2817 Если (UToolMenu* AssetMenu = ToolMenus->ExtendMenu(AssetMainMenuName))
2820   Если (!AssetMenu->FindSection(SectionName))
2822     Вызывает AssetMenu->AddDynamicSection(SectionName, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { const FMetaHumanIdentityEditorCommands& Commands = FMetaHumanIdentityEditorCommands::Get(); UMetaHumanIdentityAssetEditorContext* Context = InMenu->FindContext<UMetaHumanIdentityAssetEditorContext>(); if (Context && Context->MetaHumanIdentityAssetEditor.IsValid()) { FMetaHumanIdentityAssetEditorToolkit* MetaHumanIdentityAssetEditor = Context->MetaHumanIdentityAssetEditor.Pin().Get(); const FName MenuName = TEXT("AddComponentsFromConformedMeshMenu"); TFunction<void(const FAssetData&)> MeshSelectedCallback = [MetaHumanIdentityAssetEditor](const FAssetData& InAssetData) { if (MetaHumanIdentityAssetEditor->IdentityPartsEditor.IsValid()) { const bool bIsInputConformed = true; MetaHumanIdentityAssetEditor->IdentityPartsEditor->AddPartsFromAsset(InAssetData.GetAsset(), bIsInputConformed); } }; FToolMenuSection& Section = InMenu->AddSection(TEXT("MetaHumanIdentityAssetActions"), LOCTEXT("MetaHumanIdentityAssetActionsSection", "MetaHuman Identity")); Section.AddEntry(FToolMenuEntry::InitSubMenu(MenuName, LOCTEXT("AddComponentsFromConformedMesh", "Configure Components from Conformed"), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetConfigureComponentsFromConformedTooltipText), FNewToolMenuDelegate::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::MakeMeshAssetPickerMenu, MeshSelectedCallback), false, FSlateIcon(TEXT("MetaHumanIdentityStyle"), TEXT("Identity.Tools.ComponentsFromConformed"), TEXT("Identity.Tools.ComponentsFromConformed"))) ); } }))
```

<a id="sym-481379"></a>

## FMetaHumanIdentityAssetEditorToolkit::AddTemplateToMetaHumanToAssetMenu::__anonfcfb10a10e02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2823 · function

```
FMetaHumanIdentityAssetEditorToolkit::AddTemplateToMetaHumanToAssetMenu::__anonfcfb10a10e02(UToolMenu* InMenu)
```

Лямбда AST · строки 2823–2849

```
2822 Захват лямбды — []
2824 Объявляет — const FMetaHumanIdentityEditorCommands& Commands = FMetaHumanIdentityEditorCommands::Get();
2825 Объявляет — UMetaHumanIdentityAssetEditorContext* Context = InMenu->FindContext<UMetaHumanIdentityAssetEditorContext>();
2826 Если (Context && Context->MetaHumanIdentityAssetEditor.IsValid())
2828   Объявляет — FMetaHumanIdentityAssetEditorToolkit* MetaHumanIdentityAssetEditor = Context->MetaHumanIdentityAssetEditor.Pin().Get();
2830   Объявляет — const FName MenuName = TEXT("AddComponentsFromConformedMeshMenu");
2831   Объявляет — TFunction<void(const FAssetData&)> MeshSelectedCallback = [MetaHumanIdentityAssetEditor](const FAssetData& InAssetData) { if (MetaHumanIdentityAssetEditor->IdentityPartsEditor.IsValid()) { const bool bIsInputConformed = true; MetaHumanIdentityAssetEditor->IdentityPartsEditor->AddPartsFromAsset(InAssetData.GetAsset(), bIsInputConformed); } };
2840   Объявляет — FToolMenuSection& Section = InMenu->AddSection(TEXT("MetaHumanIdentityAssetActions"), LOCTEXT("MetaHumanIdentityAssetActionsSection", "MetaHuman Identity"));
2841   Вызывает Section.AddEntry(FToolMenuEntry::InitSubMenu(MenuName, LOCTEXT("AddComponentsFromConformedMesh", "Configure Components from Conformed"), TAttribute<FText>::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::GetConfigureComponentsFromConformedTooltipText), FNewToolMenuDelegate::CreateSP(MetaHumanIdentityAssetEditor, &FMetaHumanIdentityAssetEditorToolkit::MakeMeshAssetPickerMenu, MeshSelectedCallback), false, FSlateIcon(TEXT("MetaHumanIdentityStyle"), TEXT("Identity.Tools.ComponentsFromConformed"), TEXT("Identity.Tools.ComponentsFromConformed"))) )
```

<a id="sym-481380"></a>

## FMetaHumanIdentityAssetEditorToolkit::AddTemplateToMetaHumanToAssetMenu::__anonfcfb10a10e02::__anonfcfb10a10f02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2832 · function

```
FMetaHumanIdentityAssetEditorToolkit::AddTemplateToMetaHumanToAssetMenu::__anonfcfb10a10e02::__anonfcfb10a10f02(const FAssetData& InAssetData)
```

Лямбда AST · строки 2832–2838

```
2831 Захват лямбды — [MetaHumanIdentityAssetEditor]
2833 Если (MetaHumanIdentityAssetEditor->IdentityPartsEditor.IsValid())
2835   Объявляет — const bool bIsInputConformed = true;
2836   Вызывает MetaHumanIdentityAssetEditor->IdentityPartsEditor->AddPartsFromAsset(InAssetData.GetAsset(), bIsInputConformed)
```

<a id="sym-481381"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetConfigureComponentsFromConformedTooltipText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2854 · function

```
FText FMetaHumanIdentityAssetEditorToolkit::GetConfigureComponentsFromConformedTooltipText() const
```

AST · строки 2854–2864

```
2856 Если (CanCreateComponents())
2858   Возвращает LOCTEXT("AddComponentsFromConformedMeshTooltip", "Configure all the components in this MetaHuman Identity using a mesh already conformed to the MetaHuman topology")
2860 Иначе
2862   Возвращает LOCTEXT("AddComponentsFromConformedMeshDisabledTooltip", "Remove existing Face component to enable this option")
```

<a id="sym-481382"></a>

## FMetaHumanIdentityAssetEditorToolkit::UpdatedViewportForCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2866 · function

```
void FMetaHumanIdentityAssetEditorToolkit::UpdatedViewportForCaptureData(UCaptureData * InCaptureData,ETimecodeAlignment InTimecodeAlignment,const FString & InCamera)
```

AST · строки 2866–2889

```
2868 Если (InCaptureData != nullptr && CaptureDataIsConsistentForPoses(InCaptureData))
2870   Если (UFootageCaptureData* FootageCaptureData = Cast<UFootageCaptureData>(InCaptureData))
2872     Объявляет — UFootageCaptureData::FVerifyResult Result = FootageCaptureData->VerifyData(ECaptureDataInitializedCheck::Full);
2873     Если (!Result.HasError())
2875       Вызывает CreateDepthMeshComponent(FootageCaptureData->CameraCalibrations[0])
2877     Иначе
2879       Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Footage Capture Data asset doesn't contain valid data: '%ls'", *Result.StealError())
2882     Вызывает UpdateTimelineForFootage(FootageCaptureData, InTimecodeAlignment, InCamera)
2884   Иначе
2884     Если (InCaptureData->IsA<UMeshCaptureData>())
2886       Вызывает GetMetaHumanIdentityViewportClient()->SetTrackerImageSize(UMetaHumanIdentityPromotedFrame::DefaultTrackerImageSize)
```

<a id="sym-481383"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanDNAOnlyButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2891 · function

```
FText FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanDNAOnlyButtonTooltip() const
```

AST · строки 2891–2899

```
2893 Объявляет — FText MeshToMetaHumanDNAOnlyButtonTooltipText = LOCTEXT("MeshToMetaHumanDNAOnlyButtonTooltip", "Submit the Template to the Mesh to MetaHuman Service for auto-rigging.");
2895 Объявляет — bool bFullMetaHuman = false;
2896 Объявляет — FText TooltipTextWithAfterProcessingInfo = GetMeshToMetaHumanButtonTooltipWithAfterProcessingInfo(MeshToMetaHumanDNAOnlyButtonTooltipText, bFullMetaHuman);
2898 Возвращает GetMeshToMetaHumanButtonTooltipWithEnableInstructionsAdded(TooltipTextWithAfterProcessingInfo)
```

<a id="sym-481384"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanButtonTooltipWithAfterProcessingInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2901 · function

```
FText FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanButtonTooltipWithAfterProcessingInfo(FText Tooltip,bool bFullMetaHuman) const
```

AST · строки 2901–2909

```
2903 Объявляет — FText AfterProcessingText = FText::Format(LOCTEXT("MeshToMetaHumanAfterProcessingCommonInfoTooltip", "{0}\n\nAfter the processing is finished, a Skeletal Mesh matching the Identity\nwill appear in the Content Browser. Having a MetaHuman DNA embedded\ninside, it can be used for solving the animation in the Performance asset."), Tooltip);
2904 Если (bFullMetaHuman)
2906   Записывает в AfterProcessingText значение FText::Format(LOCTEXT("MeshToMetaHumanAfterProcessingFullMetaHumanTooltip", "{0}\n\nAlso, a full MetaHuman will appear in MetaHuman Creator for further editing.\nIt can be imported into Unreal Editor through Quixel Bridge.\n\nNOTE: The retrieved Skeletal Mesh can be further processed to fit its teeth\nto actor's using the Fit Teeth command, so it will differ from the downloaded\nMetaHuman, which should NOT be used for solving the Performance."), AfterProcessingText)
2908 Возвращает AfterProcessingText
```

<a id="sym-481385"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanButtonTooltipWithEnableInstructionsAdded

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2911 · function

```
FText FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanButtonTooltipWithEnableInstructionsAdded(FText MainTooltipText) const
```

AST · строки 2911–2928

```
2913 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
2915   Если (Face->CanSubmitToAutorigging())
2917     Возвращает MainTooltipText
2919   Иначе
2921     Возвращает FText::Format(LOCTEXT("MeshToMetaHumanToolbarButtonNotConformedTooltip", "{0}\n\nTo enable this option, the Template needs to be conformed to the given\nMetaHuman Identity by using MetaHuman Identity Solve button on the Toolbar,\nand the Neutral Pose must have a valid Capture Data set."), MainTooltipText)
2924 Иначе
2926   Возвращает FText::Format(LOCTEXT("MeshToMetaHumanToolbarButtonNoFaceTooltip", "{0}\n\nTo enable this option, first add Face Part to the MetaHuman Identity treeview\nby using Add(+) or Create Components button on the Toolbar"), MainTooltipText)
```

<a id="sym-481386"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetPrepareForPerformanceButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2930 · function

```
FText FMetaHumanIdentityAssetEditorToolkit::GetPrepareForPerformanceButtonTooltip() const
```

AST · строки 2930–2947

```
2932 Если (!bDepthProcessingEnabled)
2934   Возвращает LOCTEXT("PrepareForPerformanceButtonDisabledNoPluginTooltip", "To enable this option please make sure Depth Processing plugin is enabled. (Available on Fab)")
2937 Объявляет — const FMetaHumanIdentityEditorCommands& Commands = FMetaHumanIdentityEditorCommands::Get();
2938 Объявляет — FText PrepareForPerformanceTooltip = Commands.PrepareForPerformance->GetDescription();
2939 Если (CanRunSolverTraining())
2941   Возвращает PrepareForPerformanceTooltip
2943 Иначе
2945   Возвращает FText::Format(LOCTEXT("PrepareForPerformanceButtonDisabledTooltip", "{0}\nTo enable this option run Auto-Rig MetaHuman Identity first"), PrepareForPerformanceTooltip)
```

<a id="sym-481387"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetIsCurrentFrameValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2949 · function

```
UMetaHumanIdentityPose::ECurrentFrameValid FMetaHumanIdentityAssetEditorToolkit::GetIsCurrentFrameValid() const
```

AST · строки 2949–2957

```
2951 Если (UMetaHumanIdentityPose* Pose = GetAvailablePoseWithCaptureData())
2953   Возвращает Pose->GetIsFrameValid(GetCurrentFrameNumber().Value, ProcessingFrameRange, MediaFrameRanges)
2956 Возвращает UMetaHumanIdentityPose::ECurrentFrameValid::Invalid_NoCaptureData
```

<a id="sym-481388"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleAutoriggingServiceFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2959 · function

```
void FMetaHumanIdentityAssetEditorToolkit::HandleAutoriggingServiceFinished(bool InSuccess)
```

AST · строки 2959–2971

```
2961 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
2964   Объявляет — UMetaHumanIdentityPose* TeethPose = Face->FindPoseByType(EIdentityPoseType::Teeth);
2965   Если (InSuccess && TeethPose != nullptr && TeethPose->PromotedFrames.Num() > 0)
2968     Вызывает HandleFitTeeth()
```

<a id="sym-481389"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetExcludedFrameInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.cpp, строка 2973 · function

```
void FMetaHumanIdentityAssetEditorToolkit::GetExcludedFrameInfo(FFrameRate & OutSourceRate,FFrameRangeMap & OutExcludedFramesMap,int32 & OutRGBMediaStartFrame,TRange<FFrameNumber> & OutProcessingLimit) const
```

AST · строки 2973–2996

```
2975 Объявляет — UFootageCaptureData* FootageCaptureData = GetFootageCaptureData();
2976 Если (FootageCaptureData && !FootageCaptureData->ImageSequences.IsEmpty() && FootageCaptureData->ImageSequences[0] && MediaFrameRanges.Contains(FootageCaptureData->ImageSequences[0]))
2978   Объявляет — const FFrameRate ProcessingFrameRate = FootageCaptureData->ImageSequences[0]->FrameRateOverride;
2979   Записывает в OutSourceRate значение ProcessingFrameRate.IsValid() ? ProcessingFrameRate : TimelineSequencer->GetRootDisplayRate()
2981   Вызывает OutExcludedFramesMap.Add(EFrameRangeType::CaptureExcluded, GetFootageCaptureData()->CaptureExcludedFrames)
2983   Записывает в OutRGBMediaStartFrame значение MediaFrameRanges[FootageCaptureData->ImageSequences[0]].GetLowerBoundValue().Value
2985   Если (UMetaHumanIdentityPose* Pose = GetAvailablePoseWithCaptureData())
2987     Объявляет — TArray<FFrameRange> RateMatchingExcludedFrames = Pose->GetRateMatchingExcludedFrameRanges();
2988     Если (!RateMatchingExcludedFrames.IsEmpty())
2990       Вызывает OutExcludedFramesMap.Add(EFrameRangeType::RateMatchingExcluded, RateMatchingExcludedFrames)
2994   Записывает в OutProcessingLimit значение ProcessingFrameRange
```

<a id="sym-481390"></a>

## FMetaHumanIdentityAssetEditorToolkit::FMetaHumanIdentityAssetEditorToolkit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 21 · prototype

```
FMetaHumanIdentityAssetEditorToolkit::FMetaHumanIdentityAssetEditorToolkit(UAssetEditor * InOwningAssetEditor)
```

[Разбор связанной реализации](symbols-0482.md#sym-481261)

<a id="sym-481391"></a>

## FMetaHumanIdentityAssetEditorToolkit::~FMetaHumanIdentityAssetEditorToolkit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 22 · prototype

```
FMetaHumanIdentityAssetEditorToolkit::~FMetaHumanIdentityAssetEditorToolkit()
```

[Разбор связанной реализации](symbols-0482.md#sym-481262)

<a id="sym-481392"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetToolkitFName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 26 · prototype

```
FName FMetaHumanIdentityAssetEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481263)

Комментарий исходника

```
~ FMetaHumanToolkitBase interface
```

<a id="sym-481393"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetBaseToolkitName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 27 · prototype

```
FText FMetaHumanIdentityAssetEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481264)

<a id="sym-481394"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetToolkitToolTipText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 28 · prototype

```
FText FMetaHumanIdentityAssetEditorToolkit::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481265)

<a id="sym-481395"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 29 · prototype

```
FString FMetaHumanIdentityAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481266)

<a id="sym-481396"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 30 · prototype

```
FLinearColor FMetaHumanIdentityAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481267)

<a id="sym-481397"></a>

## FMetaHumanIdentityAssetEditorToolkit::RegisterTabSpawners

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 31 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0482.md#sym-481268)

<a id="sym-481398"></a>

## FMetaHumanIdentityAssetEditorToolkit::UnregisterTabSpawners

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 32 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0482.md#sym-481269)

<a id="sym-481399"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleSequencerGlobalTimeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 33 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleSequencerGlobalTimeChanged()
```

[Разбор связанной реализации](symbols-0482.md#sym-481270)

<a id="sym-481400"></a>

## FMetaHumanIdentityAssetEditorToolkit::AddReferencedObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 36 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0482.md#sym-481271)

<a id="sym-481401"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetReferencerName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 37 · prototype

```
FString FMetaHumanIdentityAssetEditorToolkit::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481272)

<a id="sym-481402"></a>

## FMetaHumanIdentityAssetEditorToolkit::NotifyPostChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 40 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0482.md#sym-481273)

Комментарий исходника

```
~ Begin FNotifyHook interface
```

<a id="sym-481403"></a>

## FMetaHumanIdentityAssetEditorToolkit::InitToolMenuContext

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 44 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::InitToolMenuContext(struct FToolMenuContext & InMenuContext)
```

[Разбор связанной реализации](symbols-0482.md#sym-481274)

Комментарий исходника

```
~ Begin FAssetEditorToolkit interface
```

<a id="sym-481404"></a>

## FMetaHumanIdentityAssetEditorToolkit::SetEditingObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 45 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::SetEditingObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0482.md#sym-481275)

<a id="sym-481405"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleIdentityTreeSelectionChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 49 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleIdentityTreeSelectionChanged(UObject * InObject,EIdentityTreeNodeIdentifier InNodeIdentifier)
```

[Разбор связанной реализации](symbols-0482.md#sym-481304)

Комментарий исходника

```
Updates which objects is being displayed in the details panel
```

<a id="sym-481406"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameAdded

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 52 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameAdded(class UMetaHumanIdentityPromotedFrame * InPromotedFrame)
```

[Разбор связанной реализации](symbols-0482.md#sym-481307)

Комментарий исходника

```
Handle to a newly created promoted frame to initialize curve and group data
```

<a id="sym-481407"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleTrackCurrent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 55 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleTrackCurrent()
```

[Разбор связанной реализации](symbols-0482.md#sym-481311)

Комментарий исходника

```
Applies tracking related viewport settings and runs tracking pipeline
```

<a id="sym-481408"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetPoseSpecificContourDataForPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 58 · prototype

```
FFrameTrackingContourData FMetaHumanIdentityAssetEditorToolkit::GetPoseSpecificContourDataForPromotedFrame(UMetaHumanIdentityPromotedFrame * InPromotedFrame,TWeakObjectPtr<class UMetaHumanIdentityPose> InPose,bool bInProjectFootage=false) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481337)

Комментарий исходника

```
Gets the default contour position for promoted frame based on what curves are available for this pose
```

<a id="sym-481409"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetIdentityPartsEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 61 · prototype

```
const TSharedPtr<class SMetaHumanIdentityPartsEditor> FMetaHumanIdentityAssetEditorToolkit::GetIdentityPartsEditor() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481338)

<a id="sym-481410"></a>

## FMetaHumanIdentityAssetEditorToolkit::CreateEditorViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 65 · prototype

```
TSharedPtr<FEditorViewportClient> FMetaHumanIdentityAssetEditorToolkit::CreateEditorViewportClient() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481276)

Комментарий исходника

```
~Begin FMetaHumanToolkitBase interface
```

<a id="sym-481411"></a>

## FMetaHumanIdentityAssetEditorToolkit::CreateWidgets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 66 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::CreateWidgets()
```

[Разбор связанной реализации](symbols-0482.md#sym-481277)

<a id="sym-481412"></a>

## FMetaHumanIdentityAssetEditorToolkit::PostInitAssetEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 67 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::PostInitAssetEditor()
```

[Разбор связанной реализации](symbols-0482.md#sym-481279)

<a id="sym-481413"></a>

## FMetaHumanIdentityAssetEditorToolkit::BindCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 68 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::BindCommands()
```

[Разбор связанной реализации](symbols-0482.md#sym-481282)

<a id="sym-481414"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetViewportExtraContentWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 69 · prototype

```
TSharedRef<SWidget> FMetaHumanIdentityAssetEditorToolkit::GetViewportExtraContentWidget()
```

[Разбор связанной реализации](symbols-0482.md#sym-481285)

<a id="sym-481415"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleGetViewABMenuContents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 70 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleGetViewABMenuContents(EABImageViewMode InViewMode,class FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0482.md#sym-481286)

<a id="sym-481416"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleSequencerMovieSceneDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 71 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleSequencerMovieSceneDataChanged(EMovieSceneDataChangeType InDataChangeType)
```

[Разбор связанной реализации](symbols-0482.md#sym-481366)

<a id="sym-481417"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleSequencerKeyAdded

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 72 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleSequencerKeyAdded(struct FMovieSceneChannel * InChannel,const TArray<struct FKeyAddOrDeleteEventItem> & InItems)
```

[Разбор связанной реализации](symbols-0482.md#sym-481368)

<a id="sym-481418"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleSequencerKeyRemoved

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 73 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleSequencerKeyRemoved(struct FMovieSceneChannel * InChannel,const TArray<struct FKeyAddOrDeleteEventItem> & InItems)
```

[Разбор связанной реализации](symbols-0482.md#sym-481369)

<a id="sym-481419"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleFootageDepthDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 74 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleFootageDepthDataChanged(float InNear,float InFar)
```

[Разбор связанной реализации](symbols-0482.md#sym-481371)

<a id="sym-481420"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleUndoOrRedoTransaction

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 75 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleUndoOrRedoTransaction(const class FTransaction * InTransaction)
```

[Разбор связанной реализации](symbols-0482.md#sym-481372)

<a id="sym-481421"></a>

## FMetaHumanIdentityAssetEditorToolkit::IsTimelineEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 76 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::IsTimelineEnabled() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481373)

<a id="sym-481422"></a>

## FMetaHumanIdentityAssetEditorToolkit::SpawnPartsTab

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 80 · prototype

```
TSharedRef<SDockTab> FMetaHumanIdentityAssetEditorToolkit::SpawnPartsTab(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-0482.md#sym-481280)

<a id="sym-481423"></a>

## FMetaHumanIdentityAssetEditorToolkit::SpawnOutlinerTab

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 81 · prototype

```
TSharedRef<SDockTab> FMetaHumanIdentityAssetEditorToolkit::SpawnOutlinerTab(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-0482.md#sym-481281)

<a id="sym-481424"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetMetaHumanIdentityViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 84 · prototype

```
TSharedRef<class FMetaHumanIdentityViewportClient> FMetaHumanIdentityAssetEditorToolkit::GetMetaHumanIdentityViewportClient() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481300)

Комментарий исходника

```
Get the viewport client as a FMetaHumanIdentityViewportClient
```

<a id="sym-481425"></a>

## FMetaHumanIdentityAssetEditorToolkit::CreateSceneCaptureComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 87 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::CreateSceneCaptureComponent()
```

[Разбор связанной реализации](symbols-0482.md#sym-481301)

Комментарий исходника

```
Create the scene capture component used to take screenshots for tracking
```

<a id="sym-481426"></a>

## FMetaHumanIdentityAssetEditorToolkit::LoadGenericFaceContourTracker

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 90 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::LoadGenericFaceContourTracker()
```

[Разбор связанной реализации](symbols-0482.md#sym-481302)

Комментарий исходника

```
Load generic face contour tracker models
```

<a id="sym-481427"></a>

## FMetaHumanIdentityAssetEditorToolkit::ExtendMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 93 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::ExtendMenu()
```

[Разбор связанной реализации](symbols-0482.md#sym-481287)

Комментарий исходника

```
Extend the editor's main menu with custom entries
```

<a id="sym-481428"></a>

## FMetaHumanIdentityAssetEditorToolkit::ExtendToolBar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 96 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::ExtendToolBar()
```

[Разбор связанной реализации](symbols-0482.md#sym-481289)

Комментарий исходника

```
Extend the editor's toolbar with custom entries
```

<a id="sym-481429"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetIsCurrentFrameValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 99 · prototype

```
UMetaHumanIdentityPose::ECurrentFrameValid FMetaHumanIdentityAssetEditorToolkit::GetIsCurrentFrameValid() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481387)

Комментарий исходника

```
Called to retrieve if the current frame is valid (has both image and depth)
```

<a id="sym-481430"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameTrackingModeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 102 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameTrackingModeChanged(class UMetaHumanIdentityPromotedFrame * InPromotedFrame)
```

[Разбор связанной реализации](symbols-0482.md#sym-481305)

Комментарий исходника

```
Called when the tracking mode of a promoted frame changes
```

<a id="sym-481431"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameSelectedInPromotedFramesPanel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 105 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameSelectedInPromotedFramesPanel(class UMetaHumanIdentityPromotedFrame * InPromotedFrame,bool bForceNotify)
```

[Разбор связанной реализации](symbols-0482.md#sym-481306)

Комментарий исходника

```
Handles when a Promoted Frame is selected in the Promoted Frames panel
```

<a id="sym-481432"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameRemoved

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 108 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandlePromotedFrameRemoved(UMetaHumanIdentityPromotedFrame * InPromotedFrame)
```

[Разбор связанной реализации](symbols-0482.md#sym-481308)

Комментарий исходника

```
Handle to a removed promoted frame to deal with removing sequencer keys
```

<a id="sym-481433"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleCameraStopped

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 111 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleCameraStopped()
```

[Разбор связанной реализации](symbols-0482.md#sym-481310)

Комментарий исходника

```
Called when the camera in the viewport stops moving. Used for retracking in case track on change is enabled
```

<a id="sym-481434"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleConform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 113 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleConform()
```

[Разбор связанной реализации](symbols-0482.md#sym-481312)

<a id="sym-481435"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleResetTemplateMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 114 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleResetTemplateMesh()
```

[Разбор связанной реализации](symbols-0482.md#sym-481313)

<a id="sym-481436"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleSubmitToAutoRigging

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 116 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleSubmitToAutoRigging()
```

[Разбор связанной реализации](symbols-0482.md#sym-481316)

<a id="sym-481437"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandlePredictiveSolverTraining

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 118 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandlePredictiveSolverTraining()
```

[Разбор связанной реализации](symbols-0482.md#sym-481317)

<a id="sym-481438"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleImportDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 120 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleImportDNA()
```

[Разбор связанной реализации](symbols-0482.md#sym-481319)

<a id="sym-481439"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleExportDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 121 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleExportDNA()
```

[Разбор связанной реализации](symbols-0482.md#sym-481320)

<a id="sym-481440"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleFitTeeth

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 122 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleFitTeeth()
```

[Разбор связанной реализации](symbols-0482.md#sym-481321)

<a id="sym-481441"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleExportTemplateMeshClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 123 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleExportTemplateMeshClicked()
```

[Разбор связанной реализации](symbols-0482.md#sym-481322)

<a id="sym-481442"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleTogglePlayback

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 125 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleTogglePlayback(EABImageViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0482.md#sym-481314)

<a id="sym-481443"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanExportTemplateMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 127 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::CanExportTemplateMesh() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481323)

<a id="sym-481444"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanActivateMarkersForCurrent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 128 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::CanActivateMarkersForCurrent() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481324)

<a id="sym-481445"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanActivateMarkersForAll

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 129 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::CanActivateMarkersForAll() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481325)

<a id="sym-481446"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanTrackCurrent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 130 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::CanTrackCurrent() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481326)

<a id="sym-481447"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanTrackAll

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 131 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::CanTrackAll() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481327)

<a id="sym-481448"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanConform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 132 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::CanConform() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481328)

<a id="sym-481449"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanResetTemplateMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 133 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::CanResetTemplateMesh() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481329)

<a id="sym-481450"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanSubmitToAutoRigging

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 134 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::CanSubmitToAutoRigging() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481330)

<a id="sym-481451"></a>

## FMetaHumanIdentityAssetEditorToolkit::ActiveCurvesAreValidForConforming

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 135 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::ActiveCurvesAreValidForConforming() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481339)

<a id="sym-481452"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanImportDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 136 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::CanImportDNA() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481331)

<a id="sym-481453"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanExportDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 137 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::CanExportDNA() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481332)

<a id="sym-481454"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanFitTeeth

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 138 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::CanFitTeeth() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481333)

<a id="sym-481455"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanRunSolverTraining

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 139 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::CanRunSolverTraining() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481334)

<a id="sym-481456"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanCreateComponents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 140 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::CanCreateComponents() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481291)

<a id="sym-481457"></a>

## FMetaHumanIdentityAssetEditorToolkit::CanTogglePlayback

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 141 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::CanTogglePlayback(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481315)

<a id="sym-481458"></a>

## FMetaHumanIdentityAssetEditorToolkit::FaceIsConformed

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 142 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::FaceIsConformed() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481335)

<a id="sym-481459"></a>

## FMetaHumanIdentityAssetEditorToolkit::CaptureDataIsConsistentForPoses

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 145 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::CaptureDataIsConsistentForPoses(const UCaptureData * InCaptureData) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481336)

Комментарий исходника

```
TODO: Instead of checking for consistency filter out the classes that should be selectable
```

<a id="sym-481460"></a>

## FMetaHumanIdentityAssetEditorToolkit::TrackPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 148 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::TrackPromotedFrame(UMetaHumanIdentityPromotedFrame * InPromotedFrame,const TArray<FColor> & InImageData,int32 InWidth,int32 InHeight,const FString & InDepthFramePath)
```

[Разбор связанной реализации](symbols-0482.md#sym-481340)

Комментарий исходника

```
Track the given Promoted Frame using the image data provided
```

<a id="sym-481461"></a>

## FMetaHumanIdentityAssetEditorToolkit::CaptureSceneForPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 152 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::CaptureSceneForPromotedFrame(class UMetaHumanIdentityPromotedFrame * InPromotedFrame,FIntPoint & OutImageSize,TArray<FColor> & OutLocalSamples,FString & OutDepthFramePath)
```

[Разбор связанной реализации](symbols-0482.md#sym-481341)

Комментарий исходника

```
Captures the scene using SceneCaptureComponent and the camera transform from the given Promoted Frame. 
For footage 2 MetaHuman this also returns the path of the depthmap used (empty if Mesh 2 MetaHuman case)
```

<a id="sym-481462"></a>

## FMetaHumanIdentityAssetEditorToolkit::UpdatePromotedFrameTexture

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 155 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::UpdatePromotedFrameTexture(const FFrameNumber & InFrameNumber)
```

[Разбор связанной реализации](symbols-0482.md#sym-481342)

Комментарий исходника

```
Returns true if PromotedFrameTexture has been updated with valid texture
```

<a id="sym-481463"></a>

## FMetaHumanIdentityAssetEditorToolkit::PopulateImageTextureFromDisk

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 158 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::PopulateImageTextureFromDisk(const FFrameNumber & InFrameNumber,FString & OutTexturePath)
```

[Разбор связанной реализации](symbols-0482.md#sym-481343)

Комментарий исходника

```
Returns true if image component of the PromotedFrameTexture has been successfully loaded
```

<a id="sym-481464"></a>

## FMetaHumanIdentityAssetEditorToolkit::PopulateDepthTextureFromDisk

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 161 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::PopulateDepthTextureFromDisk(const FFrameNumber & InFrameNumber,FString & OutTexturePath)
```

[Разбор связанной реализации](symbols-0482.md#sym-481344)

Комментарий исходника

```
Returns true if depth component of the PromotedFrameTexture has been successfully loaded
```

<a id="sym-481465"></a>

## FMetaHumanIdentityAssetEditorToolkit::MakeAssetPickerForCaptureDataType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 164 · prototype

```
TSharedRef<SWidget> FMetaHumanIdentityAssetEditorToolkit::MakeAssetPickerForCaptureDataType(UClass * InCaptureDataClass)
```

[Разбор связанной реализации](symbols-0482.md#sym-481348)

Комментарий исходника

```
Creates an Asset Picker widget based on the given CaptureData type
```

<a id="sym-481466"></a>

## FMetaHumanIdentityAssetEditorToolkit::MakeCreateComponentsMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 167 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::MakeCreateComponentsMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0482.md#sym-481351)

Комментарий исходника

```
Adds the "Create Components" menu in the toolbar
```

<a id="sym-481467"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetComponentsFromMeshTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 170 · prototype

```
FText FMetaHumanIdentityAssetEditorToolkit::GetComponentsFromMeshTooltip() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481352)

Комментарий исходника

```
Get tooltip for Components from Mesh
```

<a id="sym-481468"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetComponentsFromFootageTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 173 · prototype

```
FText FMetaHumanIdentityAssetEditorToolkit::GetComponentsFromFootageTooltip() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481353)

Комментарий исходника

```
Get tooltip for Components from Mesh
```

<a id="sym-481469"></a>

## FMetaHumanIdentityAssetEditorToolkit::MakeMeshAssetPickerMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 176 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::MakeMeshAssetPickerMenu(UToolMenu * InToolMenu,TFunction<void (const FAssetData & InAssetData)> InCallbackFunction) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481345)

<a id="sym-481470"></a>

## FMetaHumanIdentityAssetEditorToolkit::SetUpEditorForCaptureDataType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 179 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::SetUpEditorForCaptureDataType()
```

[Разбор связанной реализации](symbols-0482.md#sym-481361)

Комментарий исходника

```
Setups the editor based on the current capture data type being help by the neutral pose
```

<a id="sym-481471"></a>

## FMetaHumanIdentityAssetEditorToolkit::IsUsingFootageData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 182 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::IsUsingFootageData() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481354)

Комментарий исходника

```
Check for a first valid capture data source set on the pose and return true if it's type is Footage
```

<a id="sym-481472"></a>

## FMetaHumanIdentityAssetEditorToolkit::IsUsingMeshData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 185 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::IsUsingMeshData() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481355)

Комментарий исходника

```
Check for a first valid capture data source set on the pose and return true if it's type is Mesh
```

<a id="sym-481473"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetFootageCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 188 · prototype

```
UFootageCaptureData * FMetaHumanIdentityAssetEditorToolkit::GetFootageCaptureData() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481356)

Комментарий исходника

```
Returns first available footage data source is there is one
```

<a id="sym-481474"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetAvailableCaptureDataFromExistingPoses

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 191 · prototype

```
UCaptureData * FMetaHumanIdentityAssetEditorToolkit::GetAvailableCaptureDataFromExistingPoses() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481359)

Комментарий исходника

```
Returns first available capture data source if there is one
```

<a id="sym-481475"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetTimecodeAlignment

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 194 · prototype

```
ETimecodeAlignment FMetaHumanIdentityAssetEditorToolkit::GetTimecodeAlignment() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481357)

Комментарий исходника

```
Returns first available timecode alignment
```

<a id="sym-481476"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetCamera

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 197 · prototype

```
FString FMetaHumanIdentityAssetEditorToolkit::GetCamera() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481358)

Комментарий исходника

```
Returns first available camera
```

<a id="sym-481477"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetAvailablePoseWithCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 200 · prototype

```
UMetaHumanIdentityPose * FMetaHumanIdentityAssetEditorToolkit::GetAvailablePoseWithCaptureData() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481360)

Комментарий исходника

```
Returns the pose with capture source, if there is one. Checks selected pose first
```

<a id="sym-481478"></a>

## FMetaHumanIdentityAssetEditorToolkit::UpdateTimelineTabVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 202 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::UpdateTimelineTabVisibility(bool InIsCaptureFootage)
```

[Разбор связанной реализации](symbols-0482.md#sym-481367)

<a id="sym-481479"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleCaptureDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 203 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleCaptureDataChanged(class UCaptureData * InFootageCaptureData,ETimecodeAlignment InTimecodeAlignment,const FString & InCamera,bool bInResetRanges)
```

[Разбор связанной реализации](symbols-0482.md#sym-481362)

<a id="sym-481480"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleIdentityPartRemoved

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 204 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleIdentityPartRemoved(class UMetaHumanIdentityPart * InIdentityPart)
```

[Разбор связанной реализации](symbols-0482.md#sym-481363)

<a id="sym-481481"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleIdentityPoseAdded

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 205 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleIdentityPoseAdded(class UMetaHumanIdentityPose * InIdentityPose,class UMetaHumanIdentityPart * InIdentityPart)
```

[Разбор связанной реализации](symbols-0482.md#sym-481364)

<a id="sym-481482"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleIdentityPoseRemoved

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 206 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleIdentityPoseRemoved(class UMetaHumanIdentityPose * InIdentityPose,class UMetaHumanIdentityPart * InIdentityPart)
```

[Разбор связанной реализации](symbols-0482.md#sym-481365)

<a id="sym-481483"></a>

## FMetaHumanIdentityAssetEditorToolkit::UpdateKeysForSelectedPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 208 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::UpdateKeysForSelectedPose()
```

[Разбор связанной реализации](symbols-0482.md#sym-481374)

<a id="sym-481484"></a>

## FMetaHumanIdentityAssetEditorToolkit::AddSequencerKeyForFrameNumber

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 209 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::AddSequencerKeyForFrameNumber(int32 InFrameNumber)
```

[Разбор связанной реализации](symbols-0482.md#sym-481375)

<a id="sym-481485"></a>

## FMetaHumanIdentityAssetEditorToolkit::UpdateTimelineForFootage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 210 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::UpdateTimelineForFootage(UFootageCaptureData * InFootageCaptureData,ETimecodeAlignment InTimecodeAlignment,const FString & InCamera)
```

[Разбор связанной реализации](symbols-0482.md#sym-481376)

<a id="sym-481486"></a>

## FMetaHumanIdentityAssetEditorToolkit::UpdateContourDataAfterHeadAlignment

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 211 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::UpdateContourDataAfterHeadAlignment(const TWeakObjectPtr<class UMetaHumanIdentityPose> InPose)
```

[Разбор связанной реализации](symbols-0482.md#sym-481377)

<a id="sym-481487"></a>

## FMetaHumanIdentityAssetEditorToolkit::AddTemplateToMetaHumanToAssetMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 256 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::AddTemplateToMetaHumanToAssetMenu()
```

[Разбор связанной реализации](symbols-0482.md#sym-481378)

Комментарий исходника

```
Called to show/hide the TemplateToMetaHuman menu item in response to setting the mh.Identity.EnableTemplateToMetaHuman cvar
```

<a id="sym-481488"></a>

## FMetaHumanIdentityAssetEditorToolkit::UpdatedViewportForCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 259 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::UpdatedViewportForCaptureData(UCaptureData * InCaptureData,ETimecodeAlignment InTimecodeAlignment,const FString & InCamera)
```

[Разбор связанной реализации](symbols-0482.md#sym-481382)

<a id="sym-481489"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetCreateComponentsToolbarComboTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 262 · prototype

```
FText FMetaHumanIdentityAssetEditorToolkit::GetCreateComponentsToolbarComboTooltip() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481292)

Комментарий исходника

```
A delegate returning the CreateComponents toolbar combo button tooltip
```

<a id="sym-481490"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetPromoteFrameButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 265 · prototype

```
FText FMetaHumanIdentityAssetEditorToolkit::GetPromoteFrameButtonTooltip() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481293)

Комментарий исходника

```
A delegate returning the PromoteFrame button tooltip
```

<a id="sym-481491"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetDemoteFrameButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 268 · prototype

```
FText FMetaHumanIdentityAssetEditorToolkit::GetDemoteFrameButtonTooltip() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481294)

Комментарий исходника

```
A delegate returning the DemoteFrame button tooltip
```

<a id="sym-481492"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetTrackActiveFrameButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 271 · prototype

```
FText FMetaHumanIdentityAssetEditorToolkit::GetTrackActiveFrameButtonTooltip() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481295)

Комментарий исходника

```
A delegate returning the Track Active Frame button tooltip
```

<a id="sym-481493"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetTrackAllFramesButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 274 · prototype

```
FText FMetaHumanIdentityAssetEditorToolkit::GetTrackAllFramesButtonTooltip() const
```

Комментарий исходника

```
A delegate returning the Track All Frames button tooltip
```

<a id="sym-481494"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetIdentitySolveButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 277 · prototype

```
FText FMetaHumanIdentityAssetEditorToolkit::GetIdentitySolveButtonTooltip() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481296)

Комментарий исходника

```
A delegate returning the IdentitySolve button tooltip
```

<a id="sym-481495"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 280 · prototype

```
FText FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanButtonTooltip() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481297)

Комментарий исходника

```
A delegate returning the MeshToMetaHuman button tooltip
```

<a id="sym-481496"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanButtonTooltipWithAfterProcessingInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 283 · prototype

```
FText FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanButtonTooltipWithAfterProcessingInfo(FText Tooltip,bool bFullMetaHuman) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481384)

Комментарий исходника

```
A method to append after-processing info to the MeshToMetaHuman button tooltip depending on whether it's coming from mesh or footage capture data
```

<a id="sym-481497"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetFitTeethButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 286 · prototype

```
FText FMetaHumanIdentityAssetEditorToolkit::GetFitTeethButtonTooltip() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481298)

Комментарий исходника

```
A delegate returning the Fit Teeth button tooltip
```

<a id="sym-481498"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanDNAOnlyButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 289 · prototype

```
FText FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanDNAOnlyButtonTooltip() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481383)

Комментарий исходника

```
A delegate returning MeshToMetaHuman (DNA Only) button tooltip
```

<a id="sym-481499"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanButtonTooltipWithEnableInstructionsAdded

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 292 · prototype

```
FText FMetaHumanIdentityAssetEditorToolkit::GetMeshToMetaHumanButtonTooltipWithEnableInstructionsAdded(FText MainTooltipText) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481385)

Комментарий исходника

```
A method to get dynamic tooltip text for MeshToMetaHuman command, with additional info how to enable the button added
```

<a id="sym-481500"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetPrepareForPerformanceButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 295 · prototype

```
FText FMetaHumanIdentityAssetEditorToolkit::GetPrepareForPerformanceButtonTooltip() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481386)

Комментарий исходника

```
A method to get dynamic tooltip text for Prepare for Performance
```

<a id="sym-481501"></a>

## FMetaHumanIdentityAssetEditorToolkit::WarnUnknownDeviceModelDialog

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 298 · prototype

```
bool FMetaHumanIdentityAssetEditorToolkit::WarnUnknownDeviceModelDialog() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481299)

Комментарий исходника

```
Creates a dialog warning the user that the Device Model has not been set, returns whether the user agrees to continue
```

<a id="sym-481502"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetConfigureComponentsFromConformedTooltipText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 301 · prototype

```
FText FMetaHumanIdentityAssetEditorToolkit::GetConfigureComponentsFromConformedTooltipText() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481381)

Комментарий исходника

```
Returns a tooltip for Configure Components from Conformed command
```

<a id="sym-481503"></a>

## FMetaHumanIdentityAssetEditorToolkit::HandleAutoriggingServiceFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 303 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::HandleAutoriggingServiceFinished(bool InSuccess)
```

[Разбор связанной реализации](symbols-0482.md#sym-481388)

<a id="sym-481504"></a>

## FMetaHumanIdentityAssetEditorToolkit::GetExcludedFrameInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityAssetEditorToolkit.h, строка 305 · prototype

```
void FMetaHumanIdentityAssetEditorToolkit::GetExcludedFrameInfo(FFrameRate & OutSourceRate,FFrameRangeMap & OutExcludedFramesMap,int32 & OutRGBMediaStartFrame,TRange<FFrameNumber> & OutProcessingLimit) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481389)

<a id="sym-481505"></a>

## FMetaHumanIdentityEditorCommands::FMetaHumanIdentityEditorCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityCommands.cpp, строка 8 · function

```
FMetaHumanIdentityEditorCommands::FMetaHumanIdentityEditorCommands()
```

AST · строки 8–13

```
9 Инициализирует — : TCommands<FMetaHumanIdentityEditorCommands>(TEXT("MetaHuman Identity"), NSLOCTEXT("Contexts", "FMetaHumanIdentityModule", "MetaHuman Identity Asset Editor"), NAME_None, FMetaHumanIdentityStyle::Get().GetStyleSetName())
13 Пустое тело функции.
```

<a id="sym-481506"></a>

## FMetaHumanIdentityEditorCommands::RegisterCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityCommands.cpp, строка 15 · function

```
void FMetaHumanIdentityEditorCommands::RegisterCommands()
```

AST · строки 15–45

```
17 Вызывает UI_COMMAND(ComponentsFromMesh, "Create Components from Mesh", "Create the required MetaHuman Identity Components from a Mesh", EUserInterfaceActionType::Button, FInputChord{})
18 Вызывает UI_COMMAND(ComponentsFromFootage, "Create Components from Footage", "Create the required MetaHuman Identity Components from some Footage", EUserInterfaceActionType::Button, FInputChord{})
20 Вызывает UI_COMMAND(TrackCurrent, "Track Markers (Active Frame)", "Track the active frame", EUserInterfaceActionType::Button, FInputChord{})
22 Вызывает UI_COMMAND(ActivateMarkersForCurrent, "Activate Markers (Active Frame)", "Activate the display of markers for the selected frame", EUserInterfaceActionType::Button, FInputChord{})
23 Вызывает UI_COMMAND(ActivateMarkersForAll, "Activate Markers (All Frames)", "Activate the display of markers for all promoted frames", EUserInterfaceActionType::Button, FInputChord{})
25 Вызывает UI_COMMAND(ResetTemplateMesh, "Reset Template Mesh", "Resets the Template Mesh", EUserInterfaceActionType::Button, FInputChord{})
26 Вызывает UI_COMMAND(IdentitySolve, "MetaHuman Identity Solve", "MetaHuman Identity Solve", EUserInterfaceActionType::Button, FInputChord{})
27 Вызывает UI_COMMAND(MeshToMetaHumanDNAOnly, "Auto-Rig MetaHuman Identity", "", EUserInterfaceActionType::Button, FInputChord{})
28 Вызывает UI_COMMAND(ImportDNA, "Import DNA", "Load DNA from disk to create the MetaHuman Identity", EUserInterfaceActionType::Button, FInputChord{})
29 Вызывает UI_COMMAND(ExportDNA, "Export DNA", "Save DNA and brows data for current MetaHuman Identity", EUserInterfaceActionType::Button, FInputChord{})
30 Вызывает UI_COMMAND(FitTeeth, "Fit Teeth", "Apply teeth fitting to the MetaHuman Identity", EUserInterfaceActionType::Button, FInputChord{})
31 Вызывает UI_COMMAND(PrepareForPerformance, "Prepare for Performance", "Prepare the MetaHuman Identity so it can be used for processing Performance assets", EUserInterfaceActionType::Button, FInputChord{})
33 Вызывает UI_COMMAND(RigidFitCurrent, "Rigid Fit (Active Frame)", "Rigid fit the head of the active frame", EUserInterfaceActionType::Button, FInputChord{})
34 Вызывает UI_COMMAND(RigidFitAll, "Rigid Fit (All Frames)", "Rigid fit the head in all frames", EUserInterfaceActionType::Button, FInputChord{})
36 Вызывает UI_COMMAND(PromoteFrame, "Promote Frame", "Promote a Frame", EUserInterfaceActionType::Button, FInputChord{})
37 Вызывает UI_COMMAND(DemoteFrame, "Demote Frame", "Demote a Frame", EUserInterfaceActionType::Button, FInputChord{})
39 Вызывает UI_COMMAND(ToggleConformalMesh, "Template Mesh", "Toggle the visibility of the Template Mesh", EUserInterfaceActionType::ToggleButton, FInputChord{ EKeys::Eight })
40 Вызывает UI_COMMAND(ToggleRig, "Skeletal Mesh", "Toggle the visibility of the Skeletal Mesh", EUserInterfaceActionType::ToggleButton, FInputChord{ EKeys::Nine })
41 Вызывает UI_COMMAND(ToggleCurrentPose, "Current Pose", "Toggle selected pose", EUserInterfaceActionType::ToggleButton, FInputChord{})
43 Вызывает UI_COMMAND(TogglePlayback, "Toggle playback", "Toggle playback of selected animation", EUserInterfaceActionType::ToggleButton, FInputChord{ EKeys::SpaceBar })
44 Вызывает UI_COMMAND(ExportTemplateMesh, "Export Template Mesh", "Export conformed template mesh as a static mesh", EUserInterfaceActionType::Button, FInputChord{})
```

<a id="sym-481507"></a>

## FMetaHumanIdentityEditorCommands::FMetaHumanIdentityEditorCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityCommands.h, строка 13 · prototype

```
FMetaHumanIdentityEditorCommands::FMetaHumanIdentityEditorCommands()
```

[Разбор связанной реализации](symbols-0482.md#sym-481505)

<a id="sym-481508"></a>

## FMetaHumanIdentityEditorCommands::RegisterCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityCommands.h, строка 16 · prototype

```
void FMetaHumanIdentityEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0482.md#sym-481506)

Комментарий исходника

```
TCommands<> interface
```

<a id="sym-481509"></a>

## FMetaHumanIdentityEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityEditorModule.cpp, строка 20 · function

```
void FMetaHumanIdentityEditorModule::StartupModule()
```

AST · строки 20–41

```
22 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
23 Записывает в ClassesToUnregisterOnShutdown значение { UMetaHumanIdentity::StaticClass()->GetFName(), UMetaHumanIdentityPose::StaticClass()->GetFName(), UMetaHumanIdentityBody::StaticClass()->GetFName(), UMetaHumanIdentityFace::StaticClass()->GetFName(), UMetaHumanTemplateMesh::StaticClass()->GetFName(), UMetaHumanTemplateMeshComponent::StaticClass()->GetFName() }
25 Записывает в PropertyToUnregisterOnShutdown значение UMetaHumanIdentityPromotedFrame::StaticClass()->GetFName()
27 Вызывает PropertyEditorModule.RegisterCustomClassLayout(ClassesToUnregisterOnShutdown[0], FOnGetDetailCustomizationInstance::CreateStatic(&FMetaHumanIdentityCustomization::MakeInstance))
28 Вызывает PropertyEditorModule.RegisterCustomClassLayout(ClassesToUnregisterOnShutdown[1], FOnGetDetailCustomizationInstance::CreateStatic(&FMetaHumanIdentityPoseCustomization::MakeInstance))
29 Вызывает PropertyEditorModule.RegisterCustomClassLayout(ClassesToUnregisterOnShutdown[2], FOnGetDetailCustomizationInstance::CreateStatic(&FMetaHumanIdentityBodyCustomization::MakeInstance))
30 Вызывает PropertyEditorModule.RegisterCustomClassLayout(ClassesToUnregisterOnShutdown[3], FOnGetDetailCustomizationInstance::CreateStatic(&FMetaHumanIdentityFaceCustomization::MakeInstance))
31 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(PropertyToUnregisterOnShutdown, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMetaHumanIdentityPromotedFramePropertyCustomization::MakeInstance))
33 Ветка препроцессора — #ifdef MASK_SELECTION_UI
34   Вызывает PropertyEditorModule.RegisterCustomClassLayout(ClassesToUnregisterOnShutdown[4], FOnGetDetailCustomizationInstance::CreateStatic(&FMetaHumanTemplateMeshCustomization::MakeInstance))
37 Вызывает PropertyEditorModule.RegisterCustomClassLayout(ClassesToUnregisterOnShutdown[5], FOnGetDetailCustomizationInstance::CreateStatic(&FMetaHumanTemplateMeshComponentCustomization::MakeInstance))
40 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UMetaHumanIdentity::StaticClass(), UMetaHumanIdentityThumbnailRenderer::StaticClass())
```

<a id="sym-481510"></a>

## FMetaHumanIdentityEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityEditorModule.cpp, строка 43 · function

```
void FMetaHumanIdentityEditorModule::ShutdownModule()
```

AST · строки 43–60

```
45 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
47   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
48   Вызывает PropertyEditorModule.UnregisterCustomClassLayout(ClassesToUnregisterOnShutdown[0])
49   Вызывает PropertyEditorModule.UnregisterCustomClassLayout(ClassesToUnregisterOnShutdown[1])
50   Вызывает PropertyEditorModule.UnregisterCustomClassLayout(ClassesToUnregisterOnShutdown[2])
51   Вызывает PropertyEditorModule.UnregisterCustomClassLayout(ClassesToUnregisterOnShutdown[3])
52   Ветка препроцессора — #ifdef MASK_SELECTION_UI
53     Вызывает PropertyEditorModule.UnregisterCustomClassLayout(ClassesToUnregisterOnShutdown[4])
55   Вызывает PropertyEditorModule.UnregisterCustomClassLayout(ClassesToUnregisterOnShutdown[5])
56   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout(PropertyToUnregisterOnShutdown)
59 Вызывает FPredictiveSolversTaskManager::Get().StopAll()
```

<a id="sym-481511"></a>

## FMetaHumanIdentityEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityEditorModule.h, строка 13 · prototype

```
void FMetaHumanIdentityEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0482.md#sym-481509)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-481512"></a>

## FMetaHumanIdentityEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityEditorModule.h, строка 14 · prototype

```
void FMetaHumanIdentityEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0482.md#sym-481510)

<a id="sym-481513"></a>

## UMetaHumanIdentityFactoryNew::UMetaHumanIdentityFactoryNew

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityFactoryNew.cpp, строка 11 · function

```
UMetaHumanIdentityFactoryNew::UMetaHumanIdentityFactoryNew()
```

AST · строки 11–16

```
13 Записывает в bCreateNew значение true
14 Записывает в bEditAfterNew значение true
15 Записывает в SupportedClass значение UMetaHumanIdentity::StaticClass()
```

<a id="sym-481514"></a>

## UMetaHumanIdentityFactoryNew::FactoryCreateNew

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityFactoryNew.cpp, строка 18 · function

```
UObject * UMetaHumanIdentityFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 18–29

```
20 Объявляет — UObject* NewIdentity = NewObject<UMetaHumanIdentity>(InParent, InClass, InName, InFlags | RF_Transactional);
24 Вызывает check(NewIdentity)
25 Вызывает check(NewIdentity->GetPackage())
26 Вызывает NewIdentity->GetPackage()->SetPackageFlags(PKG_DisallowExport)
28 Возвращает NewIdentity
```

<a id="sym-481515"></a>

## UMetaHumanIdentityFactoryNew::GetToolTip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityFactoryNew.cpp, строка 31 · function

```
FText UMetaHumanIdentityFactoryNew::GetToolTip() const
```

AST · строки 31–45

```
33 Возвращает LOCTEXT("MetaHumanIdentityFactory_ToolTip", "MetaHuman Identity Asset\n" "\nProvides the tools to auto-generate a fully rigged Skeletal Mesh\n" "of a human face from Capture Data(Mesh or Footage) by tracking\n" "the facial features, fitting a Template Mesh having MetaHuman\n" "topology to the tracked curves, and sending the resulting mesh\n" "to MetaHuman Service, which returns an auto - rigged SkeletalMesh\n" "resembling the person from the Capture Data.\n" "\nThe obtained Skeletal Mesh can be used by MetaHuman Performance\n" "asset to generate an Animation Sequence from video footage.\n" "\nMetaHuman Identity Asset Toolkit can also create a full MetaHuman in MetaHuman\n" "Creator, downloadable through Quixel Bridge.")
```

<a id="sym-481516"></a>

## UMetaHumanIdentityFactoryNew::UMetaHumanIdentityFactoryNew

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityFactoryNew.h, строка 19 · prototype

```
UE_API UMetaHumanIdentityFactoryNew::UMetaHumanIdentityFactoryNew()
```

[Разбор связанной реализации](symbols-0482.md#sym-481513)

<a id="sym-481517"></a>

## UMetaHumanIdentityFactoryNew::FactoryCreateNew

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityFactoryNew.h, строка 22 · prototype

```
UE_API UObject * UMetaHumanIdentityFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0482.md#sym-481514)

Комментарий исходника

```
~Begin UFactory interface
```

<a id="sym-481518"></a>

## UMetaHumanIdentityFactoryNew::GetToolTip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityFactoryNew.h, строка 23 · prototype

```
UE_API FText UMetaHumanIdentityFactoryNew::GetToolTip() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481515)

<a id="sym-481519"></a>

## FMetaHumanIdentityTooltipProvider::GetTrackActiveFrameButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityTooltipProvider.cpp, строка 13 · function

```
FText FMetaHumanIdentityTooltipProvider::GetTrackActiveFrameButtonTooltip(const TWeakObjectPtr<UMetaHumanIdentity> InIdentity,const TWeakObjectPtr<UMetaHumanIdentityPose> InSelectedIdentityPose,const UMetaHumanIdentityPromotedFrame * InSelectedFrame)
```

AST · строки 13–102

```
17 Объявляет — FText TrackMarkersTooltipText = LOCTEXT("TrackActiveToolbarButtonTooltip", "Track Markers for currently active frame");
18 Объявляет — ETrackPromotedFrameTooltipState CurrentTooltip = ETrackPromotedFrameTooltipState::Default;
20 Если (UMetaHumanIdentityFace* Face = InIdentity->FindPartOfClass<UMetaHumanIdentityFace>())
22   Если (Face->GetPoses().IsEmpty())
24     Записывает в CurrentTooltip значение ETrackPromotedFrameTooltipState::AddPose
27 Иначе
29   Записывает в CurrentTooltip значение ETrackPromotedFrameTooltipState::AddFacePart
32 Если (CurrentTooltip == ETrackPromotedFrameTooltipState::Default)
34   Если (InSelectedIdentityPose == nullptr)
36     Записывает в CurrentTooltip значение ETrackPromotedFrameTooltipState::SelectPose
38   Иначе
38     Если (InSelectedIdentityPose->PromotedFrames.IsEmpty())
40       Записывает в CurrentTooltip значение ETrackPromotedFrameTooltipState::AddPromotedFrame
42     Иначе
42       Если (InSelectedFrame == nullptr)
44         Записывает в CurrentTooltip значение ETrackPromotedFrameTooltipState::SelectFrame
46       Иначе
46         Если (InSelectedFrame->ContourTracker == nullptr)
48           Записывает в CurrentTooltip значение ETrackPromotedFrameTooltipState::SetTracker
50         Иначе
50           Если (!InIdentity->GetMetaHumanAuthoringObjectsPresent())
52             Записывает в CurrentTooltip значение ETrackPromotedFrameTooltipState::MissingAuthoringObjects
54           Иначе
54             Если (!FMetaHumanSupportedRHI::IsSupported())
56               Записывает в CurrentTooltip значение ETrackPromotedFrameTooltipState::UnsupportedRHI
60 Выбор ветви — switch (ETrackPromotedFrameTooltipState(CurrentTooltip))
62   Ветка ETrackPromotedFrameTooltipState::AddFacePart
63     Записывает в TrackMarkersTooltipText значение FText::Format(LOCTEXT("TrackActiveToolbarButtonNoFaceTooltip", "{0}\nTo enable this option, " "first add Face Part to the MetaHuman Identity by using\n+Add button in the MetaHuman Identity Parts Tree View, or Create Components button on the Toolbar"), TrackMarkersTooltipText)
65     Выходит из ближайшего цикла или switch — break;
67   Ветка ETrackPromotedFrameTooltipState::AddPose
68     Записывает в TrackMarkersTooltipText значение FText::Format(LOCTEXT("TrackActiveToolbarButtonNoPoseTooltip", "{0}\nTo enable this option, add a Pose to the Face Part of MetaHuman Identity\n" "by using the Pose sub - menu under + Add button in the MetaHuman Identity Parts Tree View."), TrackMarkersTooltipText)
70     Выходит из ближайшего цикла или switch — break;
72   Ветка ETrackPromotedFrameTooltipState::AddPromotedFrame
73     Записывает в TrackMarkersTooltipText значение FText::Format(LOCTEXT("TrackActiveToolbarButtonPoseExistsTooltip", "{0}\nTo enable this option, first promote a frame by using\n" "Promote Frame button on the Toolbar."), TrackMarkersTooltipText)
75     Выходит из ближайшего цикла или switch — break;
77   Ветка ETrackPromotedFrameTooltipState::SelectPose
78     Записывает в TrackMarkersTooltipText значение FText::Format(LOCTEXT("TrackActiveToolbarButtonPoseNotSelectedTooltip", "{0}\nTo enable this option, select a Pose in MetaHuman Identity Parts Tree View"), TrackMarkersTooltipText)
79     Выходит из ближайшего цикла или switch — break;
81   Ветка ETrackPromotedFrameTooltipState::SelectFrame
82     Записывает в TrackMarkersTooltipText значение FText::Format(LOCTEXT("TrackActiveToolbarButtonNoPromotedFrameSelectedTooltip", "{0}\nTo enable this option, select a frame on the Promoted Frames Timeline"), TrackMarkersTooltipText)
83     Выходит из ближайшего цикла или switch — break;
85   Ветка ETrackPromotedFrameTooltipState::SetTracker
86     Записывает в TrackMarkersTooltipText значение FText::Format(LOCTEXT("TrackActiveToolbarButtonNoDefaultTrackerTooltip", "{0}\nTo enable this option, promoted frame has to be created with a default tracker selected for a pose."), TrackMarkersTooltipText)
87     Выходит из ближайшего цикла или switch — break;
89   Ветка ETrackPromotedFrameTooltipState::MissingAuthoringObjects
90     Записывает в TrackMarkersTooltipText значение FText::Format(LOCTEXT("TrackActiveToolbarButtonMissingAuthoringObjectsTooltip", "{0}\nTo enable this option, ensure authoring objects are present."), TrackMarkersTooltipText)
91     Выходит из ближайшего цикла или switch — break;
93   Ветка ETrackPromotedFrameTooltipState::UnsupportedRHI
94     Записывает в TrackMarkersTooltipText значение FText::Format(LOCTEXT("TrackActiveToolbarButtonUnsupportedRHITooltip", "{0}\nTo enable this option, ensure RHI is set to {1}."), TrackMarkersTooltipText, FMetaHumanSupportedRHI::GetSupportedRHINames())
95     Выходит из ближайшего цикла или switch — break;
97   Ветка default
98     Выходит из ближайшего цикла или switch — break;
101 Возвращает TrackMarkersTooltipText
```

<a id="sym-481520"></a>

## FMetaHumanIdentityTooltipProvider::GetIdentitySolveButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityTooltipProvider.cpp, строка 104 · function

```
FText FMetaHumanIdentityTooltipProvider::GetIdentitySolveButtonTooltip(const TWeakObjectPtr<class UMetaHumanIdentity> InIdentity)
```

AST · строки 104–148

```
106 Объявляет — FText IdentitySolveDefaultTooltipText = LOCTEXT("IdentitySolveToolbarButtonTooltip", "Conforms the Template Mesh to Markers obtained by Track Markers\ncommand, so it can be sent to MetaHuman Service for auto-rigging.");
107 Если (UMetaHumanIdentityFace* Face = InIdentity->FindPartOfClass<UMetaHumanIdentityFace>())
109   Если (UMetaHumanIdentityPose* NeutralPose = Face->FindPoseByType(EIdentityPoseType::Neutral))
111     Если (NeutralPose->PromotedFrames.Num() > 0)
113       Объявляет — bool AnyFramesTracked = false;
114       Перебор — for (TObjectPtr<UMetaHumanIdentityPromotedFrame> PromotedFrame : NeutralPose->PromotedFrames)
116         Записывает в AnyFramesTracked значение AnyFramesTracked || PromotedFrame->GetFrameTrackingContourData()->ContainsData()
118       Если (AnyFramesTracked)
120         Если (NeutralPose->GetFrontalViewPromotedFrame())
122           Возвращает IdentitySolveDefaultTooltipText
124         Иначе
126           Возвращает FText::Format(LOCTEXT("IdentitySolveToolbarButtonNoFrontFrameTooltip", "{0}\n\nTo enable this option, set Front View using the right-click context menu on any Promoted Frame"), IdentitySolveDefaultTooltipText)
129       Иначе
131         Возвращает FText::Format(LOCTEXT("IdentitySolveToolbarButtonTrackOneFrameTooltip", "{0}\n\nTo enable this option, first Track at least one Promoted Frame"), IdentitySolveDefaultTooltipText)
134     Иначе
136       Возвращает FText::Format(LOCTEXT("IdentitySolveToolbarButtonNoPromotedFramesTooltip", "{0}\n\nTo enable this option, add at least one Promoted Frame\nby using Promote Frame button"), IdentitySolveDefaultTooltipText)
139   Иначе
141     Возвращает FText::Format(LOCTEXT("IdentitySolveToolbarButtonNoNeutralTooltip", "{0}\n\nTo enable this option, first add Neutral Pose to Face Part of the MetaHuman Identity\nby using a Pose sub-menu under Add (+) button on the Toolbar"), IdentitySolveDefaultTooltipText)
144 Иначе
146   Возвращает FText::Format(LOCTEXT("IdentitySolveToolbarButtonNoFaceTooltip", "{0}\n\nTo enable this option, first add Face Part to the MetaHuman Identity treeview\nby using Add(+) or Create Components button on the Toolbar"), IdentitySolveDefaultTooltipText)
```

<a id="sym-481521"></a>

## FMetaHumanIdentityTooltipProvider::GetMeshToMetaHumanButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityTooltipProvider.cpp, строка 150 · function

```
FText FMetaHumanIdentityTooltipProvider::GetMeshToMetaHumanButtonTooltip(const TWeakObjectPtr<class UMetaHumanIdentity> InIdentity)
```

AST · строки 150–168

```
152 Объявляет — FText MeshToMetaHumanCaptionTooltipText = LOCTEXT("MeshToMetaHumanToolbarButtonTooltip", "Send the Template Mesh to MetaHuman Service for auto-rigging\n\nWhen it finishes, the Service will return a Skeletal Mesh asset with\nthe likeness of the given MetaHuman Identity into your Content Browser");
153 Если (UMetaHumanIdentityFace* Face = InIdentity->FindPartOfClass<UMetaHumanIdentityFace>())
155   Если (Face->CanSubmitToAutorigging())
157     Возвращает MeshToMetaHumanCaptionTooltipText
159   Иначе
161     Возвращает FText::Format(LOCTEXT("MeshToMetaHumanToolbarButtonNotConformedTooltip", "{0}\n\nTo enable this option, the Template Mesh needs to be conformed\nto the given MetaHuman Identity by using MetaHuman Identity Solve command,\nand the Neutral Pose must have a valid Capture Data set."), MeshToMetaHumanCaptionTooltipText)
164 Иначе
166   Возвращает FText::Format(LOCTEXT("MeshToMetaHumanToolbarButtonNoFaceTooltip", "{0}\n\nTo enable this option, first add Face Part to the MetaHuman Identity treeview\nby using Add(+) or Create Components button on the Toolbar"), MeshToMetaHumanCaptionTooltipText)
```

<a id="sym-481522"></a>

## FMetaHumanIdentityTooltipProvider::GetFitTeethButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityTooltipProvider.cpp, строка 170 · function

```
FText FMetaHumanIdentityTooltipProvider::GetFitTeethButtonTooltip(const TWeakObjectPtr<class UMetaHumanIdentity> InIdentity,bool bInCanFitTeeth)
```

AST · строки 170–216

```
172 Объявляет — FText FitTeethTooltipText = LOCTEXT("FitTeethToolbarButtonTooltip", "Adjust the teeth of the Skeletal Mesh to fit the teeth in Teeth Pose");
173 Если (!bInCanFitTeeth)
175   Записывает в FitTeethTooltipText значение FText::Format(LOCTEXT("FitTeethToolbarButtonCannotFitTeethTooltip", "{0}\n\nThis command requires a Skeletal Mesh with an embedded MetaHuman DNA,\nwhich can be obtained from MetaHuman Service by using Mesh To MetaHuman command"), FitTeethTooltipText)
177 Если (UMetaHumanIdentityFace* Face = InIdentity->FindPartOfClass<UMetaHumanIdentityFace>())
179   Если (UMetaHumanIdentityPose* TeethPose = Face->FindPoseByType(EIdentityPoseType::Teeth))
181     Если (TeethPose->GetCaptureData() != nullptr)
183       Объявляет — bool AnyFramesTracked = false;
184       Перебор — for (TObjectPtr<UMetaHumanIdentityPromotedFrame> PromotedFrame : TeethPose->PromotedFrames)
186         Если (PromotedFrame->GetFrameTrackingContourData()->ContainsData())
188           Записывает в AnyFramesTracked значение true
189           Выходит из ближайшего цикла или switch — break;
192       Если (AnyFramesTracked)
195         Возвращает FitTeethTooltipText
197       Иначе
199         Возвращает FText::Format(LOCTEXT("FitTeethToolbarButtonNoTrackedFramesTooltip", "{0}\n\nTo enable this option, first Track at least one Promoted Frame for Teeth Pose"), FitTeethTooltipText)
202     Иначе
204       Возвращает FText::Format(LOCTEXT("FitTeethToolbarButtonNoCaptureDataTooltip", "{0}\n\nTo enable this option, set Capture Data in the Details panel of Teeth Pose"), FitTeethTooltipText)
207   Иначе
209     Возвращает FText::Format(LOCTEXT("FitTeethToolbarButtonNoTeethPoseTooltip", "{0}\n\nTo enable this option, add Teeth Pose to Face Part of MetaHuman Identity by using\n+Add->Add Pose->Add Teeth in the MetaHuman Identity Parts Tree View"), FitTeethTooltipText)
212 Иначе
214   Возвращает FText::Format(LOCTEXT("FitTeethToolbarButtonNoFaceTooltip", "{0}\n\nTo enable this option, first add Face Part to MetaHuman Identity by using\n+Add->Add Part->Add Face in MetaHuman Identity Parts Tree View, or\nCreate Components button on the Toolbar"), FitTeethTooltipText)
```

<a id="sym-481523"></a>

## FMetaHumanIdentityTooltipProvider::GetTrackActiveFrameButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityTooltipProvider.h, строка 15 · prototype

```
FText FMetaHumanIdentityTooltipProvider::GetTrackActiveFrameButtonTooltip(const TWeakObjectPtr<class UMetaHumanIdentity> InIdentity,const TWeakObjectPtr<class UMetaHumanIdentityPose> SelectedIdentityPose,const class UMetaHumanIdentityPromotedFrame * InSelectedFrame)
```

[Разбор связанной реализации](symbols-0482.md#sym-481519)

<a id="sym-481524"></a>

## FMetaHumanIdentityTooltipProvider::GetIdentitySolveButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityTooltipProvider.h, строка 19 · prototype

```
FText FMetaHumanIdentityTooltipProvider::GetIdentitySolveButtonTooltip(const TWeakObjectPtr<class UMetaHumanIdentity> InIdentity)
```

[Разбор связанной реализации](symbols-0482.md#sym-481520)

<a id="sym-481525"></a>

## FMetaHumanIdentityTooltipProvider::GetMeshToMetaHumanButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityTooltipProvider.h, строка 20 · prototype

```
FText FMetaHumanIdentityTooltipProvider::GetMeshToMetaHumanButtonTooltip(const TWeakObjectPtr<class UMetaHumanIdentity> InIdentity)
```

[Разбор связанной реализации](symbols-0482.md#sym-481521)

<a id="sym-481526"></a>

## FMetaHumanIdentityTooltipProvider::GetFitTeethButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/MetaHumanIdentityTooltipProvider.h, строка 21 · prototype

```
FText FMetaHumanIdentityTooltipProvider::GetFitTeethButtonTooltip(const TWeakObjectPtr<class UMetaHumanIdentity> InIdentity,bool bInCanFitTeeth)
```

[Разбор связанной реализации](symbols-0482.md#sym-481522)

<a id="sym-481527"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_FOUR_PARAMETER

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Tests/MetaHumanIdentityEditorTests.cpp, строка 30 · prototype

```
FMetaHumanIdentityEditorTest,"MetaHuman.Identity",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter DEFINE_LATENT_AUTOMATION_COMMAND_FOUR_PARAMETER(FRunIdentityCreationCheck,FAutomationTestBase *,Test,FMetaHumanIdentityAssetEditorToolkit *,Toolkit,TStrongObjectPtr<UMetaHumanIdentity>,Identity,UE::Geometry::FDynamicMesh3,GoldDataMesh)
```

[Одноимённые определения макроса](macros.md#macro-417)

<a id="sym-481528"></a>

## FWaitForTexturesToStream::FWaitForTexturesToStream

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Tests/MetaHumanIdentityEditorTests.cpp, строка 40 · function

```
FWaitForTexturesToStream::FWaitForTexturesToStream(UStaticMeshComponent * InMeshComponent)
```

AST · строки 40–43

```
40 Инициализирует — : MeshComponent(InMeshComponent)
42 Пустое тело функции.
```

<a id="sym-481529"></a>

## FWaitForTexturesToStream::Update

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Tests/MetaHumanIdentityEditorTests.cpp, строка 45 · function

```
bool FWaitForTexturesToStream::Update()
```

AST · строки 45–59

```
47 Объявляет — TArray<UTexture*> Textures;
48 Вызывает MeshComponent->GetUsedTextures(Textures, EMaterialQualityLevel::Num)
50 Перебор — for (const auto& Tex : Textures)
52   Если (!Tex->IsFullyStreamedIn())
54     Возвращает ++CurrentAttempt >= NumOfAttempts
58 Возвращает true
```

<a id="sym-481530"></a>

## FRunIdentityCreationCheck::Update

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Tests/MetaHumanIdentityEditorTests.cpp, строка 67 · function

```
bool FRunIdentityCreationCheck::Update()
```

AST · строки 67–101

```
69 Объявляет — UMetaHumanIdentityFace* Face = Cast<UMetaHumanIdentityFace>(Identity->GetOrCreatePartOfClass(UMetaHumanIdentityFace::StaticClass()));
71 Объявляет — UMetaHumanIdentityPose* NeutralPose = Face->FindPoseByType(EIdentityPoseType::Neutral);
72 Объявляет — TObjectPtr<UMetaHumanIdentityPromotedFrame> PromotedFrame = NeutralPose->PromotedFrames[0];
73 Вызывает Toolkit->HandleTrackCurrent()
74 Вызывает Face->Conform()
77 Объявляет — UDynamicMesh* Head = Face->TemplateMeshComponent->GetPoseHeadMesh(EIdentityPoseType::Neutral);
78 Объявляет — UE::Geometry::FDynamicMesh3 DynMesh = Head->GetMeshRef();
80 Вызывает Face->SetTemplateMeshTransform(PromotedFrame->HeadAlignment, true /*bUpdateRigTransform*/)
81 Объявляет — UE::Geometry::FTransformSRT3d TemplateMeshTransform = Face->TemplateMeshComponent->GetRelativeTransform();
82 Вызывает MeshTransforms::ApplyTransform(DynMesh, TemplateMeshTransform, true /*bReverseOrientationIfNeeded*/)
85 Объявляет — UE::Geometry::TDynamicVector<FVector3d> GoldVertData = GoldDataMesh.GetVerticesBuffer();
86 Объявляет — UE::Geometry::TDynamicVector<FVector3d> LocalVertData = DynMesh.GetVerticesBuffer();
87 Объявляет — float MaxLength = TNumericLimits<float>::Lowest();
89 Цикл — for (int32 Ctr = 0; Ctr < GoldDataMesh.GetVerticesBuffer().Num(); ++Ctr)
91   Объявляет — float Length = FVector::Distance(GoldVertData[Ctr], LocalVertData[Ctr]);
92   Если (Length > MaxLength)
94     Записывает в MaxLength значение Length
98 Вызывает Test->TestLessThan(TEXT("Check conforming from mesh"), MaxLength, 0.005f, UE_SMALL_NUMBER)
100 Возвращает true
```

<a id="sym-481531"></a>

## FMetaHumanIdentityEditorTest::GetTests

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Tests/MetaHumanIdentityEditorTests.cpp, строка 103 · function

```
void FMetaHumanIdentityEditorTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 103–125

```
105 Объявляет — TArray<FString> Tests;
107 Вызывает Tests.Add("Blueprint")
120 Перебор — for (const FString& Test : Tests)
122   Вызывает OutBeautifiedNames.Add(Test)
123   Вызывает OutTestCommands.Add(Test)
```

<a id="sym-481532"></a>

## FMetaHumanIdentityEditorTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/Tests/MetaHumanIdentityEditorTests.cpp, строка 127 · function

```
bool FMetaHumanIdentityEditorTest::RunTest(const FString & InTestCommand)
```

AST с фрагментами · строки 127–253

```
129 Объявляет — bool bIsOK = true;
131 Если (InTestCommand == "Blueprint")
133   Объявляет — const FString PluginFile = "/" UE_PLUGIN_NAME "/IdentityTemplate/Face_PostProcess_AnimBP.Face_PostProcess_AnimBP";
134   Объявляет — const FName AnimGraphName = FName(TEXT("AnimGraph"));
137   Объявляет — UAnimBlueprint* PluginBlueprint = LoadObject<UAnimBlueprint>(GetTransientPackage(), *PluginFile);
138   Обновляет bIsOK операцией &= с TestNotNull(TEXT("Plugin Blueprint"), PluginBlueprint)
140   Если (bIsOK)
143     Обновляет bIsOK операцией &= с TestEqual(TEXT("Blueprint name"), PluginBlueprint->GetName(), TEXT("Face_PostProcess_AnimBP"))
146     Объявляет — const TSet<TWeakObjectPtr<UBlueprint>>& PluginDependencies = PluginBlueprint->CachedDependencies;
147     Обновляет bIsOK операцией &= с TestEqual(TEXT("Blueprint dependencies count"), PluginDependencies.Num(), 2)
150     Объявляет — TArray<UEdGraph*> PluginGraphs;
151     Вызывает PluginBlueprint->GetAllGraphs(PluginGraphs)
152     Обновляет bIsOK операцией &= с TestEqual(TEXT("Graph count"), PluginGraphs.Num(), 2)
154     Если (bIsOK)
156       Объявляет — bool bAnimGraphExists = false;
157       Цикл — for (int32 GraphIndex = 0; GraphIndex < PluginGraphs.Num(); ++GraphIndex)
159         Объявляет — UEdGraph* PluginGraph = PluginGraphs[GraphIndex];
160         Объявляет — FName PluginGraphName = PluginGraph->GetFName();
162         Если (PluginGraphName == AnimGraphName)
164           Записывает в bAnimGraphExists значение true
168           Обновляет bIsOK операцией &= с TestEqual(TEXT("Plugin Postprocess AnimGraph Node count"), PluginGraph->Nodes.Num(), 7)
172       Обновляет bIsOK операцией &= с TestTrue("AnimGraph exists", bAnimGraphExists)
176 Иначе
176   Если (InTestCommand == "IdFromMesh")
180     Объявляет — bool bLatentTestRunning = false;
182     Объявляет — TStrongObjectPtr<UMetaHumanIdentity> MockIdentity(NewObject<UMetaHumanIdentity>(GetTransientPackage()));
184     Если (MockIdentity.Get())
186       Объявляет — UMetaHumanIdentityFace* Face = Cast<UMetaHumanIdentityFace>(MockIdentity->GetOrCreatePartOfClass(UMetaHumanIdentityFace::StaticClass()));
187       Объявляет — UMetaHumanIdentityPose* NeutralPose = NewObject<UMetaHumanIdentityPose>(Face, UMetaHumanIdentityPose::StaticClass(), NAME_None, RF_Transactional);
188       Вызывает Face->AddPoseOfType(EIdentityPoseType::Neutral, NeutralPose)
191       Объявляет — TStrongObjectPtr<UMeshCaptureData> CaptureData(NewObject<UMeshCaptureData>());
192       Объявляет — bool EditorOpened = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(MockIdentity.Get());
194       Вызывает UTEST_TRUE("Asset editor should be successfully opened", EditorOpened)
197       Объявляет — UStaticMesh* TheMesh = LoadObject<UStaticMesh>(nullptr, TEXT("/MetaHuman/TestData/Meshes/Ada_StaticMesh.Ada_StaticMesh"));
198       Записывает в CaptureData->TargetMesh значение TheMesh
199       Вызывает NeutralPose->SetCaptureData(CaptureData.Get())
201       Объявляет — int32 PromotedFrameIndex = 0;
202       Объявляет — UMetaHumanIdentityPromotedFrame* PromotedFrame = NeutralPose->AddNewPromotedFrame(PromotedFrameIndex);
203       Записывает в PromotedFrame->bIsFrontView значение true
205       Если (UMetaHumanIdentityCameraFrame* CameraFrame = Cast<UMetaHumanIdentityCameraFrame>(PromotedFrame))
207         Записывает в CameraFrame->ViewMode значение EViewModeIndex::VMI_Unlit
208         Записывает в CameraFrame->CameraViewFOV значение 45.0f
209         Записывает в CameraFrame->ViewLocation значение FVector(0.0, 60.0, 140.0)
210         Записывает в CameraFrame->ViewRotation значение FRotator(0.0, -90.0, 0.0)
211         Записывает в CameraFrame->LookAtLocation значение FVector(0.0, 0.0, 0.0)
212         Записывает в CameraFrame->bIsNavigationLocked значение true
214         Объявляет — IAssetEditorInstance* MockIDEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(MockIdentity.Get(), false /*bFocusIfOpen*/);
216         Вызывает MockIdentity->SetBlockingProcessing(true)
217         Если (FMetaHumanIdentityAssetEditorToolkit* IdEditor = static_cast<FMetaHumanIdentityAssetEditorToolkit*>(MockIDEditor))
219           Объявляет — UStaticMeshComponent* Comp = Cast<UStaticMeshComponent>(NeutralPose->CaptureDataSceneComponent);
220           Объявляет — auto CompInstance = Cast<UStaticMeshComponent>(IdEditor->GetIdentityPartsEditor()->GetPrimitiveComponent(Comp, true));
221           Записывает в CompInstance->bForceMipStreaming значение true
223           Объявляет — FFrameTrackingContourData Contours = IdEditor->GetPoseSpecificContourDataForPromotedFrame(CameraFrame, NeutralPose);
224           Объявляет — const FString ConfigVersion = "0.0.0";
225           Вызывает CameraFrame->InitializeMarkersFromParsedConfig(Contours, ConfigVersion)
227           Вызывает MockIdentity->ViewportSettings->SetSelectedPromotedFrame(EIdentityPoseType::Neutral, 0)
228           Вызывает IdEditor->HandleIdentityTreeSelectionChanged(NeutralPose, EIdentityTreeNodeIdentifier::FaceNeutralPose)
230           Если (UStaticMesh* GoldenConformedMesh = LoadObject<UStaticMesh>(nullptr, TEXT("/MetaHuman/TestData/Meshes/Remeshed_Ada_StaticMesh.Remeshed_Ada_StaticMesh")))
232             Объявляет — FMeshDescriptionToDynamicMesh GetLOD0Mesh;
233             Объявляет — UE::Geometry::FDynamicMesh3 GoldDataMesh;
234             Объявляет — const FMeshDescription* MeshDescription = GoldenConformedMesh->GetMeshDescription(0);
235             Вызывает GetLOD0Mesh.Convert(MeshDescription, GoldDataMesh)
238             Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForTexturesToStream(CompInstance))
241             Вызывает ADD_LATENT_AUTOMATION_COMMAND(FRunIdentityCreationCheck(this, IdEditor, MockIdentity, GoldDataMesh))
243             Записывает в bLatentTestRunning значение true
249     Обновляет bIsOK операцией &= с bLatentTestRunning
252 Возвращает bIsOK
```

<a id="sym-481533"></a>

## GetNeutralPoseMeshComponentFromMetaHumanIdentity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/ThumbnailRendering/MetaHumanIdentityThumbnailRenderer.cpp, строка 30 · function

```
USceneComponent * GetNeutralPoseMeshComponentFromMetaHumanIdentity(UMetaHumanIdentity * InIdentity)
```

AST · строки 30–44

```
32 Если (InIdentity != nullptr)
34   Если (UMetaHumanIdentityFace* FacePart = InIdentity->FindPartOfClass<UMetaHumanIdentityFace>())
36     Если (UMetaHumanIdentityPose* NeutralPose = FacePart->FindPoseByType(EIdentityPoseType::Neutral))
38       Возвращает NeutralPose->CaptureDataSceneComponent
43 Возвращает nullptr
```

<a id="sym-481534"></a>

## GetFrontalFootageFrameAsRGBImage

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/ThumbnailRendering/MetaHumanIdentityThumbnailRenderer.cpp, строка 46 · function

```
FImage GetFrontalFootageFrameAsRGBImage(UMetaHumanIdentity * InIdentity)
```

AST · строки 46–88

```
48 Если (InIdentity != nullptr)
50   Если (UMetaHumanIdentityFace* Face = InIdentity->FindPartOfClass<UMetaHumanIdentityFace>())
52     Если (UMetaHumanIdentityPose* NeutralPose = Face->FindPoseByType(EIdentityPoseType::Neutral))
54       Если (UFootageCaptureData* FootageCaptureData = Cast<UFootageCaptureData>(NeutralPose->GetCaptureData()))
56         Объявляет — int32 ViewIndex = FootageCaptureData->GetViewIndexByCameraName(NeutralPose->Camera);
58         Если (FootageCaptureData->ImageSequences.IsValidIndex(ViewIndex))
60           Если (UMetaHumanIdentityFootageFrame* FrontalFootageFrame = Cast<UMetaHumanIdentityFootageFrame>(NeutralPose->GetFrontalViewPromotedFrame()))
62             Объявляет — UImgMediaSource* ImageSequence = FootageCaptureData->ImageSequences[ViewIndex];
63             Объявляет — TArray<FString> FrameImageNames;
64             Если (FImageSequenceUtils::GetImageSequenceFilesFromPath(ImageSequence->GetFullPath(), FrameImageNames))
66               Если (FrameImageNames.IsValidIndex(FrontalFootageFrame->FrameNumber))
68                 Объявляет — const FString CurrentImagePath = ImageSequence->GetFullPath() / FrameImageNames[FrontalFootageFrame->FrameNumber];
70                 Объявляет — FImage Image;
71                 Если (FImageUtils::LoadImage(*CurrentImagePath, Image))
73                   Объявляет — FImage ImageRGB;
74                   Вызывает Image.CopyTo(ImageRGB, ERawImageFormat::BGRA8, EGammaSpace::sRGB)
76                   Возвращает ImageRGB
87 Возвращает FImage{}
```

<a id="sym-481535"></a>

## FMetaHumanIdentityThumbnailScene::FMetaHumanIdentityThumbnailScene

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/ThumbnailRendering/MetaHumanIdentityThumbnailRenderer.cpp, строка 93 · function

```
FMetaHumanIdentityThumbnailScene::FMetaHumanIdentityThumbnailScene()
```

AST · строки 93–97

```
94 Инициализирует — : FThumbnailPreviewScene{}
96 Записывает в bForceAllUsedMipsResident значение false
```

<a id="sym-481536"></a>

## FMetaHumanIdentityThumbnailScene::SetMetaHumanIdentity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/ThumbnailRendering/MetaHumanIdentityThumbnailRenderer.cpp, строка 99 · function

```
void FMetaHumanIdentityThumbnailScene::SetMetaHumanIdentity(UMetaHumanIdentity * InIdentity)
```

AST с фрагментами · строки 99–207

```
101 Если (InIdentity != nullptr)
103   Записывает в Identity значение InIdentity
105   Если (USceneComponent* PreviewComponent = GetNeutralPoseMeshComponentFromMetaHumanIdentity(InIdentity))
107     Объявляет — FActorSpawnParameters SpawnInfo;
108     Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
109     Записывает в SpawnInfo.bNoFail значение true
110     Записывает в SpawnInfo.ObjectFlags значение RF_Transient
112     Если (PreviewActor != nullptr)
115       Вызывает PreviewActor->Destroy()
116       Записывает в PreviewActor значение nullptr
119     Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(PreviewComponent))
121       Объявляет — AStaticMeshActor* StaticMeshActor = GetWorld()->SpawnActor<AStaticMeshActor>(SpawnInfo);
123       Вызывает StaticMeshActor->GetStaticMeshComponent()->SetStaticMesh(StaticMeshComponent->GetStaticMesh())
126       Вызывает StaticMeshActor->GetStaticMeshComponent()->SetForcedLodModel(1)
128       Записывает в PreviewActor значение StaticMeshActor
130     Иначе
130       Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(PreviewComponent))
132         Объявляет — ASkeletalMeshActor* SkeletalMeshActor = GetWorld()->SpawnActor<ASkeletalMeshActor>(SpawnInfo);
134         Вызывает SkeletalMeshActor->GetSkeletalMeshComponent()->SetSkeletalMesh(SkeletalMeshComponent->GetSkeletalMeshAsset())
137         Вызывает SkeletalMeshActor->GetSkeletalMeshComponent()->SetForcedLOD(1)
139         Записывает в PreviewActor значение SkeletalMeshActor
141       Иначе
141         Если (UMetaHumanFootageComponent* FootageComponent = Cast<UMetaHumanFootageComponent>(PreviewComponent))
143           Объявляет — const FImage FrontalFrameImage = GetFrontalFootageFrameAsRGBImage(InIdentity);
145           Если (FrontalFrameImage.GetWidth() != 0 && FrontalFrameImage.GetHeight() != 0)
148             Если (!FrameTexture.IsValid() || (FrameTexture.IsValid() && (FrameTexture->GetSurfaceWidth() != FrontalFrameImage.GetWidth() || FrameTexture->GetSurfaceHeight() != FrontalFrameImage.GetHeight())))
152               Записывает в FrameTexture значение TStrongObjectPtr<UTexture2D>(FImageUtils::CreateTexture2DFromImage(FrontalFrameImage))
154             Иначе
157               Если (uint8* MipData = static_cast<uint8*>(FrameTexture->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE)))
159                 Вызывает check(MipData != nullptr)
160                 Объявляет — int64 MipDataSize = FrameTexture->GetPlatformData()->Mips[0].BulkData.GetBulkDataSize();
162                 Объявляет — ERawImageFormat::Type PixelFormatRawFormat;
163                 Вызывает FImageCoreUtils::GetPixelFormatForRawImageFormat(FrontalFrameImage.Format, &PixelFormatRawFormat)
165                 Объявляет — constexpr uint32 NumSlices = 1;
166                 Объявляет — FImageView MipImage(MipData, FrontalFrameImage.GetWidth(), FrontalFrameImage.GetHeight(), NumSlices, PixelFormatRawFormat, FrontalFrameImage.GammaSpace);
168                 Вызывает FImageCore::CopyImage(FrontalFrameImage, MipImage)
170                 Вызывает FrameTexture->GetPlatformData()->Mips[0].BulkData.Unlock()
172                 Вызывает FrameTexture->UpdateResource()
176             Объявляет — AStaticMeshActor* FootageComponentActor = GetWorld()->SpawnActor<AStaticMeshActor>(SpawnInfo);
178             Объявляет — const UStaticMeshComponent* FootagePlaneComponent = FootageComponent->GetFootagePlaneComponent(EABImageViewMode::A);
179             Вызывает FootageComponentActor->GetStaticMeshComponent()->SetStaticMesh(FootagePlaneComponent->GetStaticMesh())
180             Вызывает FootageComponentActor->GetStaticMeshComponent()->SetWorldTransform(FootagePlaneComponent->GetComponentTransform())
182             Если (UMaterial* FootageThumbnailMaterial = LoadObject<UMaterial>(FootageComponentActor, TEXT("/Script/Engine.Material'/" UE_PLUGIN_NAME "/Exporter/M_ImagePlaneMaterial.M_ImagePlaneMaterial'")))
184               Объявляет — UMaterialInstanceDynamic* FootageThumbnailMaterialInstance = UMaterialInstanceDynamic::Create(FootageThumbnailMaterial, FootageComponentActor);
185               Вызывает FootageThumbnailMaterialInstance->SetTextureParameterValue(TEXT("MediaTexture"), FrameTexture.Get())
186               Вызывает FootageThumbnailMaterialInstance->PostEditChange()
187               Вызывает FootageComponentActor->GetStaticMeshComponent()->SetMaterial(0, FootageThumbnailMaterialInstance)
190             Записывает в PreviewActor значение FootageComponentActor
194     Если (PreviewActor != nullptr && PreviewActor->GetRootComponent() != nullptr)
196       Вызывает PreviewActor->GetRootComponent()->UpdateBounds()
197       Вызывает PreviewActor->SetActorEnableCollision(false)
200       Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewComponent->Bounds);
201       Вызывает PreviewActor->SetActorLocation(FVector{ 0.0f, 0.0f, BoundsZOffset })
203       Вызывает PreviewActor->GetRootComponent()->RecreateRenderState_Concurrent()
```

<a id="sym-481537"></a>

## FMetaHumanIdentityThumbnailScene::GetViewMatrixParameters

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/ThumbnailRendering/MetaHumanIdentityThumbnailRenderer.cpp, строка 209 · function

```
void FMetaHumanIdentityThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 209–261

```
211 Если (PreviewActor == nullptr || !Identity.IsValid())
213   Завершает вызов без значения
216 Объявляет — UMetaHumanIdentityThumbnailInfo* ThumbnailInfo = Cast<UMetaHumanIdentityThumbnailInfo>(Identity->ThumbnailInfo);
217 Если (ThumbnailInfo == nullptr)
219   Записывает в ThumbnailInfo значение UMetaHumanIdentityThumbnailInfo::StaticClass()->GetDefaultObject<UMetaHumanIdentityThumbnailInfo>()
222 Если (UMetaHumanIdentityFace* FacePart = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
224   Если (UMetaHumanIdentityPose* NeutralPose = FacePart->FindPoseByType(EIdentityPoseType::Neutral))
226     Если (!NeutralPose->PromotedFrames.IsEmpty())
228       Объявляет — const int32 PromotedFrameIndex = ThumbnailInfo->OverridePromotedFrame < NeutralPose->PromotedFrames.Num() ? ThumbnailInfo->OverridePromotedFrame : 0;
229       Если (UMetaHumanIdentityCameraFrame* PromotedFrame = Cast<UMetaHumanIdentityCameraFrame>(NeutralPose->PromotedFrames[PromotedFrameIndex]))
231         Объявляет — const FVector& ViewDirection = PromotedFrame->ViewLocation - PromotedFrame->LookAtLocation;
236         Объявляет — const float OrbitYaw = -HALF_PI - FMath::Atan2(ViewDirection.Y, ViewDirection.X);
237         Объявляет — const float OrbitPitch = FMath::Atan2(FMath::Sqrt(FMath::Square(ViewDirection.X) + FMath::Square(ViewDirection.Y)), ViewDirection.Z) - HALF_PI;
239         Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetRootComponent()->Bounds);
241         Записывает в OutOrbitYaw значение FMath::RadiansToDegrees<float>(OrbitYaw)
242         Записывает в OutOrbitPitch значение FMath::RadiansToDegrees<float>(OrbitPitch)
245         Записывает в OutOrigin значение -PromotedFrame->LookAtLocation + FVector{ 0.0f, 0.0f, -BoundsZOffset }
247         Объявляет — const float BoundsMultiplier = 1.15f;
248         Записывает в OutOrbitZoom значение ViewDirection.Length() * BoundsMultiplier
250       Иначе
250         Если (UMetaHumanIdentityFootageFrame* FootageFrame = Cast<UMetaHumanIdentityFootageFrame>(NeutralPose->PromotedFrames[PromotedFrameIndex]))
252           Записывает в OutOrbitYaw значение 90.0f
253           Записывает в OutOrbitPitch значение 0.0f
254           Записывает в OutOrigin значение FVector::ZeroVector
255           Объявляет — const FVector Extents = PreviewActor->GetRootComponent()->Bounds.GetBox().GetExtent();
256           Записывает в OutOrbitZoom значение Extents.Z / FMath::Tan(FMath::DegreesToRadians(InFOVDegrees)) * 1.3f
```

<a id="sym-481538"></a>

## UMetaHumanIdentityThumbnailRenderer::CanVisualizeAsset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/ThumbnailRendering/MetaHumanIdentityThumbnailRenderer.cpp, строка 266 · function

```
bool UMetaHumanIdentityThumbnailRenderer::CanVisualizeAsset(UObject * InObject)
```

AST · строки 266–280

```
268 Если (UMetaHumanIdentity* Identity = Cast<UMetaHumanIdentity>(InObject))
270   Если (UMetaHumanIdentityFace* FacePart = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
272     Если (UMetaHumanIdentityPose* NeutralPose = FacePart->FindPoseByType(EIdentityPoseType::Neutral))
274       Возвращает NeutralPose->CaptureDataSceneComponent != nullptr && NeutralPose->GetFrontalViewPromotedFrame() != nullptr
279 Возвращает false
```

<a id="sym-481539"></a>

## UMetaHumanIdentityThumbnailRenderer::Draw

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/ThumbnailRendering/MetaHumanIdentityThumbnailRenderer.cpp, строка 282 · function

```
void UMetaHumanIdentityThumbnailRenderer::Draw(UObject * InObject,int32 InX,int32 InY,uint32 InWidth,uint32 InHeight,FRenderTarget * InRenderTarget,class FCanvas * InCanvas,bool bInAdditionalViewFamily)
```

AST · строки 282–304

```
284 Если (UMetaHumanIdentity* Identity = Cast<UMetaHumanIdentity>(InObject))
286   Если (!ThumbnailScene.IsValid())
288     Записывает в ThumbnailScene значение MakeUnique<FMetaHumanIdentityThumbnailScene>()
291   Вызывает ThumbnailScene->SetMetaHumanIdentity(Identity)
293   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(InRenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game)) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bInAdditionalViewFamily));
297   Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
298   Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
299   Записывает в ViewFamily.EngineShowFlags.LOD значение 0
301   Вызывает RenderViewFamily(InCanvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, InX, InY, InWidth, InHeight))
302   Вызывает ThumbnailScene->SetMetaHumanIdentity(nullptr)
```

<a id="sym-481540"></a>

## UMetaHumanIdentityThumbnailRenderer::BeginDestroy

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/ThumbnailRendering/MetaHumanIdentityThumbnailRenderer.cpp, строка 306 · function

```
void UMetaHumanIdentityThumbnailRenderer::BeginDestroy()
```

AST · строки 306–311

```
308 Вызывает ThumbnailScene.Reset()
310 Вызывает Super::BeginDestroy()
```

<a id="sym-481541"></a>

## FMetaHumanIdentityThumbnailScene::FMetaHumanIdentityThumbnailScene

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/ThumbnailRendering/MetaHumanIdentityThumbnailRenderer.h, строка 19 · prototype

```
FMetaHumanIdentityThumbnailScene::FMetaHumanIdentityThumbnailScene()
```

[Разбор связанной реализации](symbols-0482.md#sym-481535)

<a id="sym-481542"></a>

## FMetaHumanIdentityThumbnailScene::SetMetaHumanIdentity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/ThumbnailRendering/MetaHumanIdentityThumbnailRenderer.h, строка 21 · prototype

```
void FMetaHumanIdentityThumbnailScene::SetMetaHumanIdentity(class UMetaHumanIdentity * InIdentity)
```

[Разбор связанной реализации](symbols-0482.md#sym-481536)

<a id="sym-481543"></a>

## FMetaHumanIdentityThumbnailScene::GetViewMatrixParameters

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/ThumbnailRendering/MetaHumanIdentityThumbnailRenderer.h, строка 26 · prototype

```
void FMetaHumanIdentityThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481537)

Комментарий исходника

```
~ FThumbnailPreviewScene interface
```

<a id="sym-481544"></a>

## UMetaHumanIdentityThumbnailRenderer::CanVisualizeAsset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/ThumbnailRendering/MetaHumanIdentityThumbnailRenderer.h, строка 51 · prototype

```
bool UMetaHumanIdentityThumbnailRenderer::CanVisualizeAsset(UObject * InObject)
```

[Разбор связанной реализации](symbols-0482.md#sym-481538)

Комментарий исходника

```
~UDefaultSizedThumbnailRenderer interface
```

<a id="sym-481545"></a>

## UMetaHumanIdentityThumbnailRenderer::Draw

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/ThumbnailRendering/MetaHumanIdentityThumbnailRenderer.h, строка 52 · prototype

```
void UMetaHumanIdentityThumbnailRenderer::Draw(UObject * InObject,int32 InX,int32 InY,uint32 InWidth,uint32 InHeight,class FRenderTarget * InRenderTarget,class FCanvas * InCanvas,bool bInAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0482.md#sym-481539)

<a id="sym-481546"></a>

## UMetaHumanIdentityThumbnailRenderer::BeginDestroy

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/ThumbnailRendering/MetaHumanIdentityThumbnailRenderer.h, строка 53 · prototype

```
void UMetaHumanIdentityThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0482.md#sym-481540)

<a id="sym-481547"></a>

## FMetaHumanIdentityViewportClient::FMetaHumanIdentityViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 17 · function

```
FMetaHumanIdentityViewportClient::FMetaHumanIdentityViewportClient(FPreviewScene * InPreviewScene,UMetaHumanIdentity * InIdentity)
```

AST · строки 17–23

```
18 Инициализирует — : FMetaHumanEditorViewportClient{ InPreviewScene, InIdentity->ViewportSettings } , Identity{ InIdentity }
21 Вызывает check(Identity)
22 Вызывает check(Identity->ViewportSettings)
```

<a id="sym-481548"></a>

## FMetaHumanIdentityViewportClient::GetHiddenComponentsForView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 25 · function

```
TArray<UPrimitiveComponent * > FMetaHumanIdentityViewportClient::GetHiddenComponentsForView(EABImageViewMode InViewMode) const
```

AST · строки 25–73

```
27 Объявляет — TArray<UPrimitiveComponent*> HiddenComponents;
29 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
31   Объявляет — EIdentityPoseType SelectedPoseType = EIdentityPoseType::Invalid;
32   Если (OnGetSelectedPoseTypeDelegate.IsBound())
34     Записывает в SelectedPoseType значение OnGetSelectedPoseTypeDelegate.Execute()
35     Если (SelectedPoseType != EIdentityPoseType::Invalid)
37       Если (UMetaHumanIdentityPose* NeutralPose = Face->FindPoseByType(EIdentityPoseType::Neutral))
39         Если (SelectedPoseType != EIdentityPoseType::Neutral || (!IsCurrentPoseVisible(InViewMode) && NeutralPose->IsCaptureDataValid()))
41           Если (UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(NeutralPose->CaptureDataSceneComponent))
43             Вызывает HiddenComponents.Add(Component)
48       Если (UMetaHumanIdentityPose* TeethPose = Face->FindPoseByType(EIdentityPoseType::Teeth))
50         Если (SelectedPoseType != EIdentityPoseType::Teeth || (!IsCurrentPoseVisible(InViewMode) && TeethPose->IsCaptureDataValid()))
52           Если (UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(TeethPose->CaptureDataSceneComponent))
54             Вызывает HiddenComponents.Add(Component)
61   Если (!IsRigVisible(InViewMode) && Face->IsConformalRigValid())
63     Вызывает HiddenComponents.Add(Face->RigComponent)
66   Если (!IsTemplateMeshVisible(InViewMode))
68     Вызывает HiddenComponents.Add(Face->TemplateMeshComponent)
72 Возвращает HiddenComponents
```

<a id="sym-481549"></a>

## FMetaHumanIdentityViewportClient::UpdateABVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 75 · function

```
void FMetaHumanIdentityViewportClient::UpdateABVisibility(bool bInSetViewpoint)
```

AST · строки 75–128

```
77 Если (!EditorViewportWidget.IsValid())
79   Завершает вызов без значения
82 Вызывает FMetaHumanEditorViewportClient::UpdateABVisibility(bInSetViewpoint)
84 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
87   Если (UMetaHumanTemplateMeshComponent* TemplateMeshComponentInstance = Cast<UMetaHumanTemplateMeshComponent>(OnGetPrimitiveComponentInstanceDelegate.Execute(Face->TemplateMeshComponent)))
89     Вызывает TemplateMeshComponentInstance->SetEyeMeshesVisibility(Face->TemplateMeshComponent->bShowEyes)
90     Вызывает TemplateMeshComponentInstance->SetTeethMeshVisibility(Face->TemplateMeshComponent->bShowTeethMesh)
93   Объявляет — EIdentityPoseType PoseType = EIdentityPoseType::Invalid;
95   Если (OnGetSelectedPoseTypeDelegate.IsBound())
97     Записывает в PoseType значение OnGetSelectedPoseTypeDelegate.Execute()
100   Если (UMetaHumanIdentityPose* Pose = Face->FindPoseByType(PoseType))
102     Если (Pose->IsCaptureDataValid())
104       Если (UFootageCaptureData* FootageCaptureData = Cast<UFootageCaptureData>(Pose->GetCaptureData()))
106         Если (UMetaHumanFootageComponent* FootageSceneComponent = Cast<UMetaHumanFootageComponent>(Pose->CaptureDataSceneComponent))
109           Если (UMetaHumanFootageComponent* FootageSceneComponentInstance = Cast<UMetaHumanFootageComponent>(OnGetPrimitiveComponentInstanceDelegate.Execute(FootageSceneComponent)))
111             Перебор — for (EABImageViewMode ViewMode : { EABImageViewMode::A, EABImageViewMode::B })
113               Если (IsFootageVisible(ViewMode))
115                 Вызывает FootageSceneComponent->ShowColorChannel(ViewMode)
116                 Вызывает FootageSceneComponentInstance->ShowColorChannel(ViewMode)
119               Вызывает FootageSceneComponent->SetUndistortionEnabled(ViewMode, IsShowingUndistorted(ViewMode))
120               Вызывает FootageSceneComponentInstance->SetUndistortionEnabled(ViewMode, IsShowingUndistorted(ViewMode))
```

<a id="sym-481550"></a>

## FMetaHumanIdentityViewportClient::Tick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 130 · function

```
void FMetaHumanIdentityViewportClient::Tick(float InDeltaSeconds)
```

AST · строки 130–146

```
132 Вызывает FMetaHumanEditorViewportClient::Tick(InDeltaSeconds)
136 Если (IsNavigationLocked() && IsRigVisible(EABImageViewMode::Current))
138   Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
140     Если (Face->RigComponent->AnimationData.bSavedPlaying)
142       Вызывает UpdateSceneCaptureComponents()
```

<a id="sym-481551"></a>

## FMetaHumanIdentityViewportClient::CanToggleShowCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 148 · function

```
bool FMetaHumanIdentityViewportClient::CanToggleShowCurves(EABImageViewMode InViewMode) const
```

AST · строки 148–152

```
151 Возвращает FMetaHumanEditorViewportClient::CanToggleShowCurves(InViewMode) && HasSelectedPromotedFrame()
```

<a id="sym-481552"></a>

## FMetaHumanIdentityViewportClient::CanToggleShowControlVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 154 · function

```
bool FMetaHumanIdentityViewportClient::CanToggleShowControlVertices(EABImageViewMode InViewMode) const
```

AST · строки 154–158

```
157 Возвращает FMetaHumanEditorViewportClient::CanToggleShowControlVertices(InViewMode) && HasSelectedPromotedFrame()
```

<a id="sym-481553"></a>

## FMetaHumanIdentityViewportClient::CanChangeViewMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 160 · function

```
bool FMetaHumanIdentityViewportClient::CanChangeViewMode(EABImageViewMode InViewMode) const
```

AST · строки 160–171

```
162 Если (OnGetSelectedPromotedFrameDelegate.IsBound())
164   Если (UMetaHumanIdentityPromotedFrame* SelectedPromotedFrame = Cast<UMetaHumanIdentityPromotedFrame>(OnGetSelectedPromotedFrameDelegate.Execute()))
166     Возвращает !SelectedPromotedFrame->IsNavigationLocked()
170 Возвращает FMetaHumanEditorViewportClient::CanChangeViewMode(InViewMode)
```

<a id="sym-481554"></a>

## FMetaHumanIdentityViewportClient::CanChangeEV100

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 173 · function

```
bool FMetaHumanIdentityViewportClient::CanChangeEV100(EABImageViewMode InViewMode) const
```

AST · строки 173–184

```
175 Если (OnGetSelectedPromotedFrameDelegate.IsBound())
177   Если (UMetaHumanIdentityPromotedFrame* SelectedPromotedFrame = Cast<UMetaHumanIdentityPromotedFrame>(OnGetSelectedPromotedFrameDelegate.Execute()))
179     Возвращает !SelectedPromotedFrame->IsNavigationLocked()
183 Возвращает FMetaHumanEditorViewportClient::CanChangeEV100(InViewMode)
```

<a id="sym-481555"></a>

## FMetaHumanIdentityViewportClient::GetActiveFootageComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 186 · function

```
UMetaHumanFootageComponent * FMetaHumanIdentityViewportClient::GetActiveFootageComponent(const TArray<UPrimitiveComponent * > & InAllComponents) const
```

AST · строки 186–210

```
188 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
190   Объявляет — EIdentityPoseType PoseType = EIdentityPoseType::Invalid;
192   Если (OnGetSelectedPoseTypeDelegate.IsBound())
194     Записывает в PoseType значение OnGetSelectedPoseTypeDelegate.Execute()
197   Если (UMetaHumanIdentityPose* Pose = Face->FindPoseByType(PoseType))
199     Если (Pose->IsCaptureDataValid())
201       Если (UFootageCaptureData* FootageCaptureData = Cast<UFootageCaptureData>(Pose->GetCaptureData()))
203         Возвращает Cast<UMetaHumanFootageComponent>(Pose->CaptureDataSceneComponent)
209 Возвращает FMetaHumanEditorViewportClient::GetActiveFootageComponent(InAllComponents)
```

<a id="sym-481556"></a>

## FMetaHumanIdentityViewportClient::GetSetViewpoint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 212 · function

```
bool FMetaHumanIdentityViewportClient::GetSetViewpoint() const
```

AST · строки 212–236

```
214 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
216   Объявляет — EIdentityPoseType PoseType = EIdentityPoseType::Invalid;
218   Если (OnGetSelectedPoseTypeDelegate.IsBound())
220     Записывает в PoseType значение OnGetSelectedPoseTypeDelegate.Execute()
223   Если (UMetaHumanIdentityPose* Pose = Face->FindPoseByType(PoseType))
225     Если (Pose->IsCaptureDataValid())
227       Если (Pose->GetCaptureData()->IsA<UMeshCaptureData>())
229         Возвращает false
235 Возвращает FMetaHumanEditorViewportClient::GetSetViewpoint()
```

<a id="sym-481557"></a>

## FMetaHumanIdentityViewportClient::ShouldShowCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 238 · function

```
bool FMetaHumanIdentityViewportClient::ShouldShowCurves(EABImageViewMode InViewMode) const
```

AST · строки 238–241

```
240 Возвращает FMetaHumanEditorViewportClient::ShouldShowCurves(InViewMode) && IsCurrentPoseVisible(InViewMode) && HasSelectedPromotedFrame()
```

<a id="sym-481558"></a>

## FMetaHumanIdentityViewportClient::ShouldShowControlVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 243 · function

```
bool FMetaHumanIdentityViewportClient::ShouldShowControlVertices(EABImageViewMode InViewMode) const
```

AST · строки 243–246

```
245 Возвращает FMetaHumanEditorViewportClient::ShouldShowControlVertices(InViewMode) && IsCurrentPoseVisible(InViewMode) && HasSelectedPromotedFrame()
```

<a id="sym-481559"></a>

## FMetaHumanIdentityViewportClient::IsFootageVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 248 · function

```
bool FMetaHumanIdentityViewportClient::IsFootageVisible(EABImageViewMode InViewMode) const
```

AST · строки 248–269

```
254 Если (IsCurrentPoseVisible(InViewMode))
256   Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
258     Если (UMetaHumanIdentityPose* NeutralPose = Face->FindPoseByType(EIdentityPoseType::Neutral))
260       Если (NeutralPose->IsCaptureDataValid())
262         Возвращает NeutralPose->GetCaptureData()->IsA<UFootageCaptureData>()
268 Возвращает false
```

<a id="sym-481560"></a>

## FMetaHumanIdentityViewportClient::FocusViewportOnSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 271 · function

```
void FMetaHumanIdentityViewportClient::FocusViewportOnSelection()
```

AST · строки 271–306

```
273 Если (IsFootageVisible(EABImageViewMode::Current))
275   Вызывает RefreshTrackerImageViewer()
277   Вызывает CameraController->ResetVelocity()
279   Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
280   Вызывает ViewTransform.SetLookAt(FVector::ZeroVector)
282   Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
284     Если (Face->bIsConformed && OnGetPrimitiveComponentInstanceDelegate.IsBound())
286       Объявляет — UPrimitiveComponent* RigComponentInstance = OnGetPrimitiveComponentInstanceDelegate.Execute(Face->RigComponent);
287       Объявляет — const FVector Center = RigComponentInstance->Bounds.GetBox().GetCenter();
288       Вызывает ViewTransform.SetLookAt(FVector{ Center.X, 0.0, 0.0 })
289       Вызывает ViewTransform.SetLocation(FVector::ZeroVector)
290       Вызывает ViewTransform.SetRotation(FRotator::ZeroRotator)
291       Вызывает StoreCameraStateInViewportSettings()
293     Иначе
296       Вызывает FMetaHumanEditorViewportClient::FocusViewportOnSelection()
300 Иначе
302   Вызывает FMetaHumanEditorViewportClient::FocusViewportOnSelection()
305 Вызывает UpdateABVisibility()
```

<a id="sym-481561"></a>

## FMetaHumanIdentityViewportClient::HasSelectedPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 308 · function

```
bool FMetaHumanIdentityViewportClient::HasSelectedPromotedFrame() const
```

AST · строки 308–311

```
310 Возвращает OnGetSelectedPromotedFrameDelegate.IsBound() && OnGetSelectedPromotedFrameDelegate.Execute() != nullptr
```

<a id="sym-481562"></a>

## FMetaHumanIdentityViewportClient::IsCurrentPoseVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 313 · function

```
bool FMetaHumanIdentityViewportClient::IsCurrentPoseVisible(EABImageViewMode InViewMode) const
```

Возвращает результат Identity->ViewportSettings->IsCurrentPoseVisible с аргументами InViewMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает Identity->ViewportSettings->IsCurrentPoseVisible(InViewMode)
```

<a id="sym-481563"></a>

## FMetaHumanIdentityViewportClient::IsTemplateMeshVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 318 · function

```
bool FMetaHumanIdentityViewportClient::IsTemplateMeshVisible(EABImageViewMode InViewMode) const
```

Возвращает результат Identity->ViewportSettings->IsTemplateMeshVisible с аргументами InViewMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает Identity->ViewportSettings->IsTemplateMeshVisible(InViewMode)
```

<a id="sym-481564"></a>

## FMetaHumanIdentityViewportClient::ToggleCurrentPoseVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 323 · function

```
void FMetaHumanIdentityViewportClient::ToggleCurrentPoseVisibility(EABImageViewMode InViewMode)
```

Передаёт управление Identity->ViewportSettings->ToggleCurrentPoseVisibility с аргументами InViewMode. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает Identity->ViewportSettings->ToggleCurrentPoseVisibility(InViewMode)
```

<a id="sym-481565"></a>

## FMetaHumanIdentityViewportClient::ToggleConformalMeshVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.cpp, строка 328 · function

```
void FMetaHumanIdentityViewportClient::ToggleConformalMeshVisibility(EABImageViewMode InViewMode)
```

Передаёт управление Identity->ViewportSettings->ToggleTemplateMeshVisibility с аргументами InViewMode. Сам вызов записан как отдельная инструкция.

AST · строки 328–331

```
330 Вызывает Identity->ViewportSettings->ToggleTemplateMeshVisibility(InViewMode)
```

<a id="sym-481566"></a>

## FMetaHumanIdentityViewportClient::FMetaHumanIdentityViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 11 · prototype

```
FMetaHumanIdentityViewportClient::FMetaHumanIdentityViewportClient(FPreviewScene * InPreviewScene,class UMetaHumanIdentity * InIdentity)
```

[Разбор связанной реализации](symbols-0482.md#sym-481547)

<a id="sym-481567"></a>

## FMetaHumanIdentityViewportClient::GetHiddenComponentsForView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 14 · prototype

```
TArray<class UPrimitiveComponent * > FMetaHumanIdentityViewportClient::GetHiddenComponentsForView(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481548)

Комментарий исходника

```
~Begin FMetaHumanEditorViewportClient interface
```

<a id="sym-481568"></a>

## FMetaHumanIdentityViewportClient::UpdateABVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 15 · prototype

```
void FMetaHumanIdentityViewportClient::UpdateABVisibility(bool bInSetViewpoint=true)
```

[Разбор связанной реализации](symbols-0482.md#sym-481549)

<a id="sym-481569"></a>

## FMetaHumanIdentityViewportClient::Tick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 16 · prototype

```
void FMetaHumanIdentityViewportClient::Tick(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0482.md#sym-481550)

<a id="sym-481570"></a>

## FMetaHumanIdentityViewportClient::CanToggleShowCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 17 · prototype

```
bool FMetaHumanIdentityViewportClient::CanToggleShowCurves(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481551)

<a id="sym-481571"></a>

## FMetaHumanIdentityViewportClient::CanToggleShowControlVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 18 · prototype

```
bool FMetaHumanIdentityViewportClient::CanToggleShowControlVertices(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481552)

<a id="sym-481572"></a>

## FMetaHumanIdentityViewportClient::CanChangeViewMode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 19 · prototype

```
bool FMetaHumanIdentityViewportClient::CanChangeViewMode(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481553)

<a id="sym-481573"></a>

## FMetaHumanIdentityViewportClient::CanChangeEV100

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 20 · prototype

```
bool FMetaHumanIdentityViewportClient::CanChangeEV100(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481554)

<a id="sym-481574"></a>

## FMetaHumanIdentityViewportClient::GetActiveFootageComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 21 · prototype

```
UMetaHumanFootageComponent * FMetaHumanIdentityViewportClient::GetActiveFootageComponent(const TArray<UPrimitiveComponent * > & InAllComponents) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481555)

<a id="sym-481575"></a>

## FMetaHumanIdentityViewportClient::GetSetViewpoint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 22 · prototype

```
bool FMetaHumanIdentityViewportClient::GetSetViewpoint() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481556)

<a id="sym-481576"></a>

## FMetaHumanIdentityViewportClient::ShouldShowCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 23 · prototype

```
bool FMetaHumanIdentityViewportClient::ShouldShowCurves(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481557)

<a id="sym-481577"></a>

## FMetaHumanIdentityViewportClient::ShouldShowControlVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 24 · prototype

```
bool FMetaHumanIdentityViewportClient::ShouldShowControlVertices(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481558)

<a id="sym-481578"></a>

## FMetaHumanIdentityViewportClient::IsFootageVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 25 · prototype

```
bool FMetaHumanIdentityViewportClient::IsFootageVisible(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481559)

<a id="sym-481579"></a>

## FMetaHumanIdentityViewportClient::FocusViewportOnSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 26 · prototype

```
void FMetaHumanIdentityViewportClient::FocusViewportOnSelection()
```

[Разбор связанной реализации](symbols-0482.md#sym-481560)

<a id="sym-481580"></a>

## FMetaHumanIdentityViewportClient::IsCurrentPoseVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 29 · prototype

```
bool FMetaHumanIdentityViewportClient::IsCurrentPoseVisible(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481562)

<a id="sym-481581"></a>

## FMetaHumanIdentityViewportClient::IsTemplateMeshVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 30 · prototype

```
bool FMetaHumanIdentityViewportClient::IsTemplateMeshVisible(EABImageViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481563)

<a id="sym-481582"></a>

## FMetaHumanIdentityViewportClient::ToggleCurrentPoseVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 32 · prototype

```
void FMetaHumanIdentityViewportClient::ToggleCurrentPoseVisibility(EABImageViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0482.md#sym-481564)

<a id="sym-481583"></a>

## FMetaHumanIdentityViewportClient::ToggleConformalMeshVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 33 · prototype

```
void FMetaHumanIdentityViewportClient::ToggleConformalMeshVisibility(EABImageViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0482.md#sym-481565)

<a id="sym-481584"></a>

## FMetaHumanIdentityViewportClient::DECLARE_DELEGATE_RetVal

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 35 · prototype

```
FMetaHumanIdentityViewportClient::DECLARE_DELEGATE_RetVal(class UMetaHumanIdentityPromotedFrame *,FOnGetSelectedPromotedFrame)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (class UMetaHumanIdentityPromotedFrame *,FOnGetSelectedPromotedFrame). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-481585"></a>

## FMetaHumanIdentityViewportClient::HasSelectedPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/MetaHumanIdentityViewportClient.h, строка 40 · prototype

```
bool FMetaHumanIdentityViewportClient::HasSelectedPromotedFrame() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481561)

<a id="sym-481586"></a>

## FIdentityOutlinerTreeNode::IsGroupNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 33 · function

```
bool FIdentityOutlinerTreeNode::IsGroupNode() const
```

AST · строки 33–36

```
35 Возвращает !InternalGroupName.IsEmpty()
```

<a id="sym-481587"></a>

## FIdentityOutlinerTreeNode::IsCurveNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 38 · function

```
bool FIdentityOutlinerTreeNode::IsCurveNode() const
```

AST · строки 38–41

```
40 Возвращает !OutlinerCurveName.IsEmpty()
```

<a id="sym-481588"></a>

## FIdentityOutlinerTreeNode::IsFrameNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 43 · function

```
bool FIdentityOutlinerTreeNode::IsFrameNode() const
```

AST · строки 43–46

```
45 Возвращает PromotedFrame.IsValid() && FrameIndex != INDEX_NONE
```

<a id="sym-481589"></a>

## FIdentityOutlinerTreeNode::GetLabel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 48 · function

```
FText FIdentityOutlinerTreeNode::GetLabel() const
```

AST · строки 48–70

```
50 Если (IsGroupNode())
52   Возвращает OutlinerGroupName
55 Если (IsCurveNode())
57   Возвращает OutlinerCurveName
60 Если (PromotedFrame.IsValid() && !PromotedFrame->FrameName.IsEmptyOrWhitespace())
62   Возвращает PromotedFrame->FrameName
64 Иначе
66   Возвращает FText::Format(LOCTEXT("FrameLabel", "Frame {0}"), { FrameIndex })
69 Возвращает LOCTEXT("InvalidNodeName", "<Invalid Node>")
```

<a id="sym-481590"></a>

## FIdentityOutlinerTreeNode::GetCurveNamesRecursive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 72 · function

```
void FIdentityOutlinerTreeNode::GetCurveNamesRecursive(TArray<FString> & OutCurveNames)
```

AST · строки 72–86

```
74 Если (IsGroupNode() || IsFrameNode())
76   Перебор — for (const TSharedRef<FIdentityOutlinerTreeNode>& Child : Children)
78     Вызывает Child->GetCurveNamesRecursive(OutCurveNames)
82 Если (IsCurveNode() && PromotedFrame.IsValid())
84   Вызывает OutCurveNames.Add(InternalCurveName)
```

<a id="sym-481591"></a>

## FIdentityOutlinerTreeNode::GetCurveOrGroupIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 88 · function

```
const FSlateBrush * FIdentityOutlinerTreeNode::GetCurveOrGroupIcon()
```

AST · строки 88–106

```
90 Если (IsGroupNode())
92   Возвращает FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.MarkerGroup")
94 Иначе
94   Если (IsCurveNode())
96     Возвращает FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.MarkerCurve")
98   Иначе
98     Если (IsFrameNode())
100       Возвращает FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.Frame")
102     Иначе
104       Возвращает FAppStyle::GetNoBrush()
```

<a id="sym-481592"></a>

## FIdentityOutlinerTreeNode::GetCurveOrGroupIconTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 108 · function

```
const FText FIdentityOutlinerTreeNode::GetCurveOrGroupIconTooltip()
```

AST · строки 108–124

```
110 Если (IsGroupNode())
112   Возвращает LOCTEXT("IdentityOutlinerItemTypeGroupTooltip", "This is a Group of Marker Curves\nClick on icons on the right to turn on/off Visibility or Used for Solve for the entire group of curves")
114 Иначе
114   Если (IsCurveNode())
116     Возвращает LOCTEXT("IdentityOutlinerItemTypeCurveTooltip", "This is a Marker Curve")
118   Иначе
118     Если (IsFrameNode())
120       Возвращает LOCTEXT("IdentityOutlinerItemTypeFrameTooltip", "This is a Promoted Frame")
123 Возвращает LOCTEXT("IdentityOutlinerItemTypeUndefinedTooltip", "[Item type undefined]")
```

<a id="sym-481593"></a>

## FIdentityOutlinerTreeNode::GetTooltipForVisibilityCheckBox

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 126 · function

```
FText FIdentityOutlinerTreeNode::GetTooltipForVisibilityCheckBox() const
```

AST · строки 126–142

```
128 Объявляет — ECheckBoxState VisibleCheckBoxState = IsVisibleCheckState();
130 Если (VisibleCheckBoxState == ECheckBoxState::Checked)
132   Возвращает FText::Format(LOCTEXT("IdentityOutlinerVisibilityCheckBoxTooltipVisible", "This {0} is currently visible"), GetNodeTypeName())
134 Иначе
134   Если (VisibleCheckBoxState == ECheckBoxState::Unchecked)
136     Возвращает FText::Format(LOCTEXT("IdentityOutlinerVisibilityCheckBoxTooltipHidden", "This {0} is currently hidden"), GetNodeTypeName())
138   Иначе
140     Возвращает LOCTEXT("IdentityOutlinerVisibilityCheckBoxTooltipMixed", "The sub-nodes contain mixed values")
```

<a id="sym-481594"></a>

## FIdentityOutlinerTreeNode::GetTooltipForUsedToSolveCheckBox

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 144 · function

```
FText FIdentityOutlinerTreeNode::GetTooltipForUsedToSolveCheckBox() const
```

AST · строки 144–159

```
146 Объявляет — ECheckBoxState ActiveCheckBoxState = IsActiveCheckState();
147 Если (ActiveCheckBoxState == ECheckBoxState::Checked)
149   Возвращает FText::Format(LOCTEXT("IdentityOutlinerUsedForSolveCheckBoxTooltipChecked", "This {0} is currently used for solve"), GetNodeTypeName())
151 Иначе
151   Если (ActiveCheckBoxState == ECheckBoxState::Unchecked)
153     Возвращает FText::Format(LOCTEXT("IdentityOutlinerUsedForSolveCheckBoxTooltipUnchecked", "This {0} is currently not used for solve"), GetNodeTypeName())
155   Иначе
157     Возвращает LOCTEXT("IdentityOutlinerUsedForSolveCheckBoxTooltipMixed", "The sub-nodes contain mixed values")
```

<a id="sym-481595"></a>

## FIdentityOutlinerTreeNode::GetNodeTypeName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 161 · function

```
FText FIdentityOutlinerTreeNode::GetNodeTypeName() const
```

AST · строки 161–177

```
163 Если (IsGroupNode())
165   Возвращает LOCTEXT("IdentityOutlinerNodeTypeNameCurveGroup", "curve group")
167 Иначе
167   Если (IsCurveNode())
169     Возвращает LOCTEXT("IdentityOutlinerNodeTypeNameCurve", "curve")
171   Иначе
171     Если (IsFrameNode())
173       Возвращает LOCTEXT("IdentityOutlinerNodeTypeNameFrame", "frame")
176 Возвращает LOCTEXT("IdentityOutlinerNodeTypeNameUnknown", "<Unknown type>")
```

<a id="sym-481596"></a>

## FIdentityOutlinerTreeNode::IsEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 179 · function

```
bool FIdentityOutlinerTreeNode::IsEnabled() const
```

AST · строки 179–182

```
181 Возвращает PromotedFrame->bUseToSolve
```

<a id="sym-481597"></a>

## FIdentityOutlinerTreeNode::OnVisibleStateChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 184 · function

```
void FIdentityOutlinerTreeNode::OnVisibleStateChanged(ECheckBoxState InNewState)
```

AST · строки 184–194

```
186 Если (EnableFaceRefinementWorkflowDelegate.IsBound() && EnableFaceRefinementWorkflowDelegate.Execute())
188   Вызывает VisibleStateChangedRecursive(InNewState)
190   Объявляет — TArray<FString> ChangedCurves;
191   Вызывает GetCurveNamesRecursive(ChangedCurves)
192   Вызывает PromotedFrame->CurveDataController->ResolvePointSelectionOnCurveVisibilityChanged(ChangedCurves, IsCurveNode(), bIsNodeVisible)
```

<a id="sym-481598"></a>

## FIdentityOutlinerTreeNode::VisibleStateChangedRecursive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 196 · function

```
void FIdentityOutlinerTreeNode::VisibleStateChangedRecursive(ECheckBoxState InNewState)
```

AST · строки 196–244

```
198 Если (IsGroupNode())
200   Объявляет — const FScopedTransaction Transaction(IdentityOutlinerTransactionContext, LOCTEXT("GroupVisibilityChangedTransaction", "Edit Group Is Visible"), PromotedFrame.Get());
201   Вызывает PromotedFrame->Modify()
203   Перебор — for (const TSharedRef<FIdentityOutlinerTreeNode>& Child : Children)
205     Вызывает Child->VisibleStateChangedRecursive(InNewState)
209 Если (IsCurveNode() && PromotedFrame.IsValid())
211   Объявляет — const FScopedTransaction Transaction(IdentityOutlinerTransactionContext, LOCTEXT("CurveVisibilityChangedTransaction", "Edit Curve Is Visible"), PromotedFrame.Get());
212   Вызывает PromotedFrame->Modify()
214   Объявляет — const bool bIsVisible = (InNewState == ECheckBoxState::Checked);
216   Объявляет — TMap<FString, FTrackingContour>& Contours = PromotedFrame->ContourData->FrameTrackingContourData.TrackingContours;
218   Объявляет — const FString& CurveStartPoint = Contours[InternalCurveName].StartPointName;
219   Объявляет — const FString& CurveEndPointName = Contours[InternalCurveName].EndPointName;
221   Записывает в Contours[InternalCurveName].State.bVisible значение bIsVisible
223   Если (!CurveStartPoint.IsEmpty())
225     Записывает в Contours[CurveStartPoint].State.bVisible значение IsKeypointVisibleForAnyCurve(CurveStartPoint)
228   Если (!CurveEndPointName.IsEmpty())
230     Записывает в Contours[CurveEndPointName].State.bVisible значение IsKeypointVisibleForAnyCurve(CurveEndPointName)
234 Если (IsFrameNode())
236   Объявляет — const FScopedTransaction Transaction(IdentityOutlinerTransactionContext, LOCTEXT("FrameVisibilityChangedTransaction", "Edit PromotedFrame Is Visible"), PromotedFrame.Get());
237   Вызывает PromotedFrame->Modify()
239   Перебор — for (const TSharedRef<FIdentityOutlinerTreeNode>& Child : Children)
241     Вызывает Child->VisibleStateChangedRecursive(InNewState)
```

<a id="sym-481599"></a>

## FIdentityOutlinerTreeNode::IsKeypointVisibleForAnyCurve

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 246 · function

```
bool FIdentityOutlinerTreeNode::IsKeypointVisibleForAnyCurve(const FString & InKeypointName)
```

AST · строки 246–260

```
248 Объявляет — const TMap<FString, FTrackingContour>& Contours = PromotedFrame->GetFrameTrackingContourData()->TrackingContours;
249 Объявляет — bool bVisible = false;
251 Перебор — for(const TPair<FString, FTrackingContour>& Contour : Contours)
253   Если (Contour.Value.StartPointName == InKeypointName || Contour.Value.EndPointName == InKeypointName)
255     Обновляет bVisible операцией |= с Contour.Value.State.bVisible
259 Возвращает bVisible
```

<a id="sym-481600"></a>

## FIdentityOutlinerTreeNode::IsVisibleCheckState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 262 · function

```
ECheckBoxState FIdentityOutlinerTreeNode::IsVisibleCheckState() const
```

AST · строки 262–295

```
264 Если (IsCurveNode() && PromotedFrame.IsValid())
266   Если (PromotedFrame->GetFrameTrackingContourData()->TrackingContours[InternalCurveName].State.bVisible)
268     Возвращает ECheckBoxState::Checked
270   Иначе
272     Возвращает ECheckBoxState::Unchecked
276 Если (IsGroupNode() || IsFrameNode())
278   Объявляет — const int32 NumVisibleChildren = Algo::CountIf(Children, [](const TSharedRef<FIdentityOutlinerTreeNode>& Child) { return Child->IsVisibleCheckState() == ECheckBoxState::Checked; });
283   Если (NumVisibleChildren == Children.Num())
285     Возвращает ECheckBoxState::Checked
288   Если (NumVisibleChildren == 0)
290     Возвращает ECheckBoxState::Unchecked
294 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-481601"></a>

## FIdentityOutlinerTreeNode::IsVisibleCheckState::__anon9d3e55260102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 279 · function

```
FIdentityOutlinerTreeNode::IsVisibleCheckState::__anon9d3e55260102(const TSharedRef<FIdentityOutlinerTreeNode>& Child)
```

Лямбда AST · строки 279–281

```
278 Захват лямбды — []
280 Возвращает Child->IsVisibleCheckState() == ECheckBoxState::Checked
```

<a id="sym-481602"></a>

## FIdentityOutlinerTreeNode::OnActiveStateChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 297 · function

```
void FIdentityOutlinerTreeNode::OnActiveStateChanged(ECheckBoxState InNewState)
```

AST · строки 297–308

```
299 Если (EnableFaceRefinementWorkflowDelegate.IsBound() && EnableFaceRefinementWorkflowDelegate.Execute())
301   Вызывает ActiveStateChangedRecursive(InNewState)
303   Если (PromotedFrame->CurveDataController->TriggerContourUpdate().IsBound())
305     Вызывает PromotedFrame->CurveDataController->TriggerContourUpdate().Broadcast()
```

<a id="sym-481603"></a>

## FIdentityOutlinerTreeNode::ActiveStateChangedRecursive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 310 · function

```
void FIdentityOutlinerTreeNode::ActiveStateChangedRecursive(ECheckBoxState InNewState)
```

AST · строки 310–357

```
312 Если (IsGroupNode())
314   Объявляет — const FScopedTransaction Transaction(IdentityOutlinerTransactionContext, LOCTEXT("GroupActiveChangedTransaction", "Edit Group Is Active"), PromotedFrame.Get());
315   Вызывает PromotedFrame->Modify()
317   Перебор — for (const TSharedRef<FIdentityOutlinerTreeNode>& Child : Children)
319     Вызывает Child->ActiveStateChangedRecursive(InNewState)
323 Если (IsCurveNode() && PromotedFrame.IsValid())
325   Объявляет — const FScopedTransaction Transaction(IdentityOutlinerTransactionContext, LOCTEXT("CurveActiveChangedTransaction", "Edit Curve Is Active"), PromotedFrame.Get());
326   Вызывает PromotedFrame->Modify()
328   Объявляет — TMap<FString, FTrackingContour>& Contours = PromotedFrame->ContourData->FrameTrackingContourData.TrackingContours;
329   Объявляет — const bool bIsActive = (InNewState == ECheckBoxState::Checked);
331   Объявляет — const FString& CurveStartPoint = Contours[InternalCurveName].StartPointName;
332   Объявляет — const FString& CurveEndPointName = Contours[InternalCurveName].EndPointName;
334   Записывает в Contours[InternalCurveName].State.bActive значение bIsActive
336   Если (!CurveStartPoint.IsEmpty())
338     Записывает в Contours[CurveStartPoint].State.bActive значение IsKeypointActiveForAnyCurve(CurveStartPoint)
341   Если (!CurveEndPointName.IsEmpty())
343     Записывает в Contours[CurveEndPointName].State.bActive значение IsKeypointActiveForAnyCurve(CurveEndPointName)
347 Если (IsFrameNode())
349   Объявляет — const FScopedTransaction Transaction(IdentityOutlinerTransactionContext, LOCTEXT("FrameActiveChangedTransaction", "Edit PromotedFrame Is Active"), PromotedFrame.Get());
350   Вызывает PromotedFrame->Modify()
352   Перебор — for (const TSharedRef<FIdentityOutlinerTreeNode>& Child : Children)
354     Вызывает Child->ActiveStateChangedRecursive(InNewState)
```

<a id="sym-481604"></a>

## FIdentityOutlinerTreeNode::IsKeypointActiveForAnyCurve

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 359 · function

```
bool FIdentityOutlinerTreeNode::IsKeypointActiveForAnyCurve(const FString & InKeypointName)
```

AST · строки 359–373

```
361 Объявляет — const TMap<FString, FTrackingContour>& Contours = PromotedFrame->ContourData->FrameTrackingContourData.TrackingContours;
362 Объявляет — bool bActive = false;
364 Перебор — for(const TPair<FString, FTrackingContour>& Contour : Contours)
366   Если (Contour.Value.StartPointName == InKeypointName || Contour.Value.EndPointName == InKeypointName)
368     Обновляет bActive операцией |= с Contour.Value.State.bActive
372 Возвращает bActive
```

<a id="sym-481605"></a>

## FIdentityOutlinerTreeNode::IsActiveCheckState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 375 · function

```
ECheckBoxState FIdentityOutlinerTreeNode::IsActiveCheckState() const
```

AST · строки 375–408

```
377 Если (IsCurveNode() && PromotedFrame.IsValid())
379   Если (PromotedFrame->GetFrameTrackingContourData()->TrackingContours[InternalCurveName].State.bActive)
381     Возвращает ECheckBoxState::Checked
383   Иначе
385     Возвращает ECheckBoxState::Unchecked
389 Если (IsGroupNode() || IsFrameNode())
391   Объявляет — const int32 NumActiveChildren = Algo::CountIf(Children, [](const TSharedRef<FIdentityOutlinerTreeNode>& Child) { return Child->IsActiveCheckState() == ECheckBoxState::Checked; });
396   Если (NumActiveChildren == Children.Num())
398     Возвращает ECheckBoxState::Checked
401   Если (NumActiveChildren == 0)
403     Возвращает ECheckBoxState::Unchecked
407 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-481606"></a>

## FIdentityOutlinerTreeNode::IsActiveCheckState::__anon9d3e55260202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 392 · function

```
FIdentityOutlinerTreeNode::IsActiveCheckState::__anon9d3e55260202(const TSharedRef<FIdentityOutlinerTreeNode>& Child)
```

Лямбда AST · строки 392–394

```
391 Захват лямбды — []
393 Возвращает Child->IsActiveCheckState() == ECheckBoxState::Checked
```

<a id="sym-481607"></a>

## FIdentityOutlinerTreeNode::IsSelected

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 410 · function

```
bool FIdentityOutlinerTreeNode::IsSelected(bool bInRecursive) const
```

AST · строки 410–428

```
412 Если (IsCurveNode() && PromotedFrame.IsValid())
414   Возвращает PromotedFrame->GetFrameTrackingContourData()->TrackingContours[InternalCurveName].State.bSelected
417 Если (bInRecursive && (IsGroupNode() || IsFrameNode()))
419   Объявляет — const int32 NumChildrenSelected = Algo::CountIf(Children, [](const TSharedRef<FIdentityOutlinerTreeNode>& Child) { return Child->IsSelected(); });
424   Возвращает NumChildrenSelected == Children.Num()
427 Возвращает false
```

<a id="sym-481608"></a>

## FIdentityOutlinerTreeNode::IsSelected::__anon9d3e55260302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 420 · function

```
FIdentityOutlinerTreeNode::IsSelected::__anon9d3e55260302(const TSharedRef<FIdentityOutlinerTreeNode>& Child)
```

Лямбда AST · строки 420–422

```
419 Захват лямбды — []
421 Возвращает Child->IsSelected()
```

<a id="sym-481609"></a>

## SOutlinerTreeRow::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 437 · function

```
SOutlinerTreeRow::SLATE_BEGIN_ARGS(SOutlinerTreeRow)
```

AST · строки 437–437

```
437 Пустое тело функции.
```

<a id="sym-481610"></a>

## SOutlinerTreeRow::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 438 · function

```
SOutlinerTreeRow::SLATE_ARGUMENT(TSharedPtr<FIdentityOutlinerTreeNode>,Item)
```

Границы Ctags · строки 438–448

```
444 Записывает в Item значение InArgs._Item
445 Записывает в Item->EnableFaceRefinementWorkflowDelegate значение InArgs._EnableFaceRefinementWorkflow
447 Вызывает SMultiColumnTableRow<TSharedRef<FIdentityOutlinerTreeNode>>::Construct(FSuperRowType::FArguments(), InOwnerTableBase)
```

<a id="sym-481611"></a>

## SOutlinerTreeRow::GenerateWidgetForColumn

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 450 · function

```
TSharedRef<SWidget> SOutlinerTreeRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 450–577

```
452 Если (InColumnName == OutlinerTree_ColumnName_Frame)
454   Объявляет — const FString TooltipStyleName = FString::Printf(TEXT("Identity.Outliner.%s"), *Item->InternalCurveName);
455   Объявляет — const FSlateBrush* ThumbnailBrush = Item->InternalCurveName.IsEmpty() ? FStyleDefaults::GetNoBrush() : FMetaHumanIdentityStyle::Get().GetBrush(*TooltipStyleName);
457   Объявляет — const float ThumbnailSize = 256.0f;
459   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(16) .ShouldDrawWires(true) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(Item->GetCurveOrGroupIcon()) //these are never changing so we don't need a delegate .ToolTipText(Item->GetCurveOrGroupIconTooltip()) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(STextBlock) .Margin(4) .Text(Item.ToSharedRef(), &FIdentityOutlinerTreeNode::GetLabel) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(8.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.Help")) .Visibility_Lambda([this] { if (Item && !Item->InternalCurveName.IsEmpty() && IsHovered()) { return EVisibility::Visible; } else { return EVisibility::Collapsed; } }) .ToolTip( SNew(SToolTip) [ SNew(SBox) .HeightOverride(ThumbnailSize) .WidthOverride(ThumbnailSize) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(ThumbnailBrush) ] ] ) ]
522 Если (InColumnName == OutlinerTree_ColumnName_Visible)
524   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SCheckBox) .IsChecked(Item.ToSharedRef(), &FIdentityOutlinerTreeNode::IsVisibleCheckState) .OnCheckStateChanged(Item.ToSharedRef(), &FIdentityOutlinerTreeNode::OnVisibleStateChanged) .IsEnabled(Item.ToSharedRef(), &FIdentityOutlinerTreeNode::IsEnabled) .BackgroundImage(FStyleDefaults::GetNoBrush()) .BackgroundHoveredImage(FStyleDefaults::GetNoBrush()) .BackgroundPressedImage(FStyleDefaults::GetNoBrush()) .CheckedImage(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.Visible")) .CheckedHoveredImage(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.Visible")) .CheckedPressedImage(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.Visible")) .UncheckedImage(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.Hidden")) .UncheckedHoveredImage(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.Hidden")) .UncheckedPressedImage(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.Hidden")) .UndeterminedImage(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.Mixed")) .UndeterminedHoveredImage(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.Mixed")) .UndeterminedPressedImage(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.Mixed")) .ToolTipText(Item.ToSharedRef(), &FIdentityOutlinerTreeNode::GetTooltipForVisibilityCheckBox) ]
549 Если (InColumnName == OutlinerTree_ColumnName_Active)
551   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SCheckBox) .IsChecked(Item.ToSharedRef(), &FIdentityOutlinerTreeNode::IsActiveCheckState) .OnCheckStateChanged(Item.ToSharedRef(), &FIdentityOutlinerTreeNode::OnActiveStateChanged) .IsEnabled(Item.ToSharedRef(), &FIdentityOutlinerTreeNode::IsEnabled) .BackgroundImage(FStyleDefaults::GetNoBrush()) .BackgroundHoveredImage(FStyleDefaults::GetNoBrush()) .BackgroundPressedImage(FStyleDefaults::GetNoBrush()) .CheckedImage(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.UsedToSolveFull")) .CheckedHoveredImage(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.UsedToSolveFull")) .CheckedPressedImage(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.UsedToSolveFull")) .UncheckedImage(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.UsedToSolveEmpty")) .UncheckedHoveredImage(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.UsedToSolveEmpty")) .UncheckedPressedImage(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.UsedToSolveEmpty")) .UndeterminedImage(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.Mixed")) .UndeterminedHoveredImage(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.Mixed")) .UndeterminedPressedImage(FMetaHumanIdentityStyle::Get().GetBrush("Identity.Outliner.Mixed")) .ToolTipText(Item.ToSharedRef(), &FIdentityOutlinerTreeNode::GetTooltipForUsedToSolveCheckBox) ]
576 Возвращает SNullWidget::NullWidget
```

<a id="sym-481612"></a>

## SOutlinerTreeRow::GenerateWidgetForColumn::__anon9d3e55260402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 496 · function

```
SOutlinerTreeRow::GenerateWidgetForColumn::__anon9d3e55260402
```

Лямбда AST · строки 496–505

```
495 Захват лямбды — [this]
497 Если (Item && !Item->InternalCurveName.IsEmpty() && IsHovered())
499   Возвращает EVisibility::Visible
501 Иначе
503   Возвращает EVisibility::Collapsed
```

<a id="sym-481613"></a>

## SMetaHumanIdentityOutliner::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 586 · function

```
void SMetaHumanIdentityOutliner::Construct(const FArguments & InArgs)
```

AST · строки 586–615

```
588 Записывает в LandmarkConfigHelper значение InArgs._LandmarkConfigHelper
589 Записывает в bFaceIsConformed значение InArgs._FaceIsConformed
591 Записывает в ViewportClient значение InArgs._ViewportClient
592 Вызывает EnableFaceRefinementWorkflowDelegate.BindSP(this, &SMetaHumanIdentityOutliner::IsFaceRefinementWorkflowEnabled)
594 Вызывает check(LandmarkConfigHelper.IsValid())
596 Вызывает CreateCurveNameMappingFromFile()
598 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SAssignNew(OutlinerTreeWidget, STreeView<TSharedRef<FIdentityOutlinerTreeNode>>) .SelectionMode(ESelectionMode::Multi) .TreeItemsSource(&RootNodes) .AllowInvisibleItemSelection(true) .HighlightParentNodesForSelection(true) .HeaderRow(MakeHeaderRow()) .OnGenerateRow(this, &SMetaHumanIdentityOutliner::HandleGenerateOutlinerTreeRow) .OnGetChildren(this, &SMetaHumanIdentityOutliner::HandleOutlinerTreeGetChildren) .OnSetExpansionRecursive(this, &SMetaHumanIdentityOutliner::HandleOutlinerTreeSetExpansionRecursive) .OnSelectionChanged(this, &SMetaHumanIdentityOutliner::HandleOutlinerTreeSelectionChanged) ] ]
```

<a id="sym-481614"></a>

## SMetaHumanIdentityOutliner::SetPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 617 · function

```
void SMetaHumanIdentityOutliner::SetPromotedFrame(UMetaHumanIdentityPromotedFrame * InPromotedFrame,int32 InFrameIndex,const EIdentityPoseType & InSelectedPose)
```

AST · строки 617–638

```
619 Если (PromotedFrame.IsValid())
621   Вызывает PromotedFrame->GetCurveDataController()->GetCurvesSelectedDelegate().RemoveAll(this)
624 Записывает в PromotedFrame значение InPromotedFrame
625 Если (PromotedFrame.IsValid())
627   Записывает в RootNodes значение { MakeOutlinerTreeNodeForPromotedFrame(PromotedFrame.Get(), InFrameIndex, InSelectedPose) }
628   Вызывает OutlinerTreeWidget->SetItemExpansion(RootNodes[0], true)
629   Вызывает InPromotedFrame->GetCurveDataController()->GetCurvesSelectedDelegate().AddSP(this, &SMetaHumanIdentityOutliner::RefreshTreeSelectionFromContourData)
631 Иначе
633   Вызывает RootNodes.Empty()
636 Вызывает RefreshTreeSelectionFromContourData()
637 Вызывает OutlinerTreeWidget->RequestTreeRefresh()
```

<a id="sym-481615"></a>

## SMetaHumanIdentityOutliner::MakeHeaderRow

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 640 · function

```
TSharedRef<SHeaderRow> SMetaHumanIdentityOutliner::MakeHeaderRow() const
```

AST · строки 640–656

```
642 Возвращает SNew(SHeaderRow) .Visibility(EVisibility::All) + SHeaderRow::Column(OutlinerTree_ColumnName_Frame) .DefaultLabel(LOCTEXT("OutlineColumnLabel_Frame", "Frame")) .FillWidth(0.6f) +SHeaderRow::Column(OutlinerTree_ColumnName_Visible) .DefaultLabel(FText()) //we don't need column label as it takes space, and all the info is in the icons and the tooltips .FillWidth(0.05f) + SHeaderRow::Column(OutlinerTree_ColumnName_Active) .DefaultLabel(FText()) //same as above .FillWidth(0.05f)
```

<a id="sym-481616"></a>

## SMetaHumanIdentityOutliner::HandleGenerateOutlinerTreeRow

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 658 · function

```
TSharedRef<ITableRow> SMetaHumanIdentityOutliner::HandleGenerateOutlinerTreeRow(TSharedRef<FIdentityOutlinerTreeNode> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 658–663

```
660 Возвращает SNew(SOutlinerTreeRow, InOwnerTable) .Item(InItem) .EnableFaceRefinementWorkflow(EnableFaceRefinementWorkflowDelegate)
```

<a id="sym-481617"></a>

## SMetaHumanIdentityOutliner::HandleOutlinerTreeGetChildren

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 665 · function

```
void SMetaHumanIdentityOutliner::HandleOutlinerTreeGetChildren(TSharedRef<FIdentityOutlinerTreeNode> InItem,TArray<TSharedRef<FIdentityOutlinerTreeNode>> & OutChildren)
```

AST · строки 665–674

```
667 Перебор — for (const TSharedRef<FIdentityOutlinerTreeNode>& Child : InItem->Children)
669   Если (Child->bIsNodeVisible)
671     Вызывает OutChildren.Add(Child)
```

<a id="sym-481618"></a>

## SMetaHumanIdentityOutliner::HandleOutlinerTreeSelectionChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 676 · function

```
void SMetaHumanIdentityOutliner::HandleOutlinerTreeSelectionChanged(TSharedPtr<FIdentityOutlinerTreeNode> InItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 676–683

```
678 Если (PromotedFrame.IsValid() && PromotedFrame->GetCurveDataController().IsValid())
680   Объявляет — TSet<FString> SelectedCurveNames = FindSelectedCurveNamesFromNodeSelection();
681   Вызывает PromotedFrame->GetCurveDataController()->SetCurveSelection(SelectedCurveNames, true)
```

<a id="sym-481619"></a>

## SMetaHumanIdentityOutliner::HandleOutlinerTreeSetExpansionRecursive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 685 · function

```
void SMetaHumanIdentityOutliner::HandleOutlinerTreeSetExpansionRecursive(TSharedRef<FIdentityOutlinerTreeNode> InItem,bool bInShouldExpand)
```

AST · строки 685–696

```
687 Если (OutlinerTreeWidget != nullptr)
689   Вызывает OutlinerTreeWidget->SetItemExpansion(InItem, bInShouldExpand)
691   Перебор — for (const TSharedRef<FIdentityOutlinerTreeNode>& Child : InItem->Children)
693     Вызывает HandleOutlinerTreeSetExpansionRecursive(Child, bInShouldExpand)
```

<a id="sym-481620"></a>

## SMetaHumanIdentityOutliner::MakeOutlinerTreeNodeForPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 698 · function

```
TSharedRef<FIdentityOutlinerTreeNode> SMetaHumanIdentityOutliner::MakeOutlinerTreeNodeForPromotedFrame(class UMetaHumanIdentityPromotedFrame * InPromotedFrame,int32 InFrameIndex,const EIdentityPoseType & InSelectedPose)
```

AST · строки 698–769

```
700 Объявляет — TSharedRef<FIdentityOutlinerTreeNode> FrameNode = MakeShared<FIdentityOutlinerTreeNode>();
701 Записывает в FrameNode->PromotedFrame значение InPromotedFrame
702 Записывает в FrameNode->FrameIndex значение InFrameIndex
704 Объявляет — TSet<FString> CurveSet;
705 Объявляет — TSharedPtr<FMarkerDefs> AllConfigData = LandmarkConfigHelper->GetMarkerDefs();
706 Перебор — for (const FMarkerCurveDef& CurveDef : AllConfigData->CurveDefs)
708   Если (InPromotedFrame->GetFrameTrackingContourData()->TrackingContours.Contains(CurveDef.Name))
710     Вызывает CurveSet.Add(CurveDef.Name)
714 Объявляет — ECurvePresetType CurvePreset = LandmarkConfigHelper->GetCurvePresetFromIdentityPose(InSelectedPose);
715 Объявляет — TArray<FString> GroupNames = LandmarkConfigHelper->GetGroupListForSelectedPreset(CurvePreset);
717 Перебор — for (const FString& GroupName : GroupNames)
719   Объявляет — TSharedRef<FIdentityOutlinerTreeNode> GroupNode = MakeShared<FIdentityOutlinerTreeNode>();
720   Записывает в GroupNode->PromotedFrame значение InPromotedFrame
721   Записывает в GroupNode->Parent значение FrameNode
722   Записывает в GroupNode->InternalGroupName значение GroupName
723   Записывает в GroupNode->OutlinerGroupName значение InternalToOutlinerNamingMap.Contains(GroupName) ? InternalToOutlinerNamingMap[GroupName] : FText::FromString(GroupName)
725   Перебор — for (const FMarkerCurveDef& CurveDef : AllConfigData->CurveDefs)
727     Если (CurveDef.GroupTagIDs.Contains(GroupName) && CurveSet.Contains(CurveDef.Name))
729       Объявляет — TSharedRef<FIdentityOutlinerTreeNode> CurveNode = MakeShared<FIdentityOutlinerTreeNode>();
730       Записывает в CurveNode->PromotedFrame значение InPromotedFrame
731       Записывает в CurveNode->Parent значение GroupNode
733       Объявляет — FText OutlinerCurveName = InternalToOutlinerNamingMap.Contains(CurveDef.Name) ? InternalToOutlinerNamingMap[CurveDef.Name] : FText::FromString(CurveDef.Name);
734       Записывает в CurveNode->OutlinerCurveName значение OutlinerCurveName
735       Записывает в CurveNode->InternalCurveName значение CurveDef.Name
737       Вызывает GroupNode->Children.Add(CurveNode)
738       Вызывает CurveSet.Remove(CurveDef.Name)
742   Вызывает FrameNode->Children.Add(GroupNode)
745 Если (!CurveSet.IsEmpty())
747   Объявляет — TSharedRef<FIdentityOutlinerTreeNode> OtherGroupNode = MakeShared<FIdentityOutlinerTreeNode>();
748   Записывает в OtherGroupNode->PromotedFrame значение InPromotedFrame
749   Записывает в OtherGroupNode->Parent значение FrameNode
750   Записывает в OtherGroupNode->InternalGroupName значение TEXT("Other")
751   Записывает в OtherGroupNode->OutlinerGroupName значение LOCTEXT("GrpOther", "Other")
754   Перебор — for (const FString& OtherCurve : CurveSet)
756     Объявляет — TSharedRef<FIdentityOutlinerTreeNode> OtherCurveNode = MakeShared<FIdentityOutlinerTreeNode>();
757     Записывает в OtherCurveNode->PromotedFrame значение InPromotedFrame
758     Записывает в OtherCurveNode->Parent значение OtherGroupNode
759     Объявляет — FText OutlinerCurveName = InternalToOutlinerNamingMap.Contains(OtherCurve) ? InternalToOutlinerNamingMap[OtherCurve] : FText::FromString(OtherCurve);
760     Записывает в OtherCurveNode->OutlinerCurveName значение OutlinerCurveName
761     Записывает в OtherCurveNode->InternalCurveName значение OtherCurve
762     Вызывает OtherGroupNode->Children.Add(OtherCurveNode)
765   Вызывает FrameNode->Children.Add(OtherGroupNode)
768 Возвращает FrameNode
```

<a id="sym-481621"></a>

## SMetaHumanIdentityOutliner::RefreshSelectedNodeExpansion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 771 · function

```
void SMetaHumanIdentityOutliner::RefreshSelectedNodeExpansion(const TArray<TSharedRef<FIdentityOutlinerTreeNode>> & InSelectedNodes)
```

AST · строки 771–788

```
773 Перебор — for (const TSharedRef<FIdentityOutlinerTreeNode>& SelectedNode : InSelectedNodes)
775   Вызывает OutlinerTreeWidget->SetItemExpansion(SelectedNode, true)
777   Если (SelectedNode->IsCurveNode())
779     Объявляет — TWeakPtr<FIdentityOutlinerTreeNode> CurrentNode = SelectedNode->Parent;
780     Цикл с условием — while (CurrentNode.IsValid())
782       Вызывает OutlinerTreeWidget->SetItemExpansion(CurrentNode.Pin().ToSharedRef(), true)
784       Записывает в CurrentNode значение CurrentNode.Pin()->Parent
```

<a id="sym-481622"></a>

## SMetaHumanIdentityOutliner::RefreshTreeSelectionFromContourData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 790 · function

```
void SMetaHumanIdentityOutliner::RefreshTreeSelectionFromContourData(bool bClearPoints)
```

AST · строки 790–807

```
792 Объявляет — TArray<TSharedRef<FIdentityOutlinerTreeNode>> SelectedNodes;
793 Вызывает OutlinerTreeWidget->Private_ClearSelection()
795 Перебор — for (const TSharedRef<FIdentityOutlinerTreeNode>& FrameNode : RootNodes)
797   Вызывает FindSelectionFromContourDataRecursive(FrameNode, SelectedNodes)
800 Перебор — for (const TSharedRef<FIdentityOutlinerTreeNode>& Item : SelectedNodes)
802   Вызывает OutlinerTreeWidget->Private_SetItemSelection(Item, true)
805 Вызывает RefreshSelectedNodeExpansion(SelectedNodes)
806 Вызывает OutlinerTreeWidget->RequestTreeRefresh()
```

<a id="sym-481623"></a>

## SMetaHumanIdentityOutliner::FindSelectedItemsRecursive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 809 · function

```
void SMetaHumanIdentityOutliner::FindSelectedItemsRecursive(TSharedRef<FIdentityOutlinerTreeNode> InItem,TArray<TSharedRef<FIdentityOutlinerTreeNode>> & OutSelectedItems) const
```

AST · строки 809–821

```
811 Объявляет — const bool bSearchRecursive = false;
812 Если (InItem->IsSelected(bSearchRecursive))
814   Вызывает OutSelectedItems.Add(InItem)
817 Перебор — for (const TSharedRef<FIdentityOutlinerTreeNode>& Child : InItem->Children)
819   Вызывает FindSelectedItemsRecursive(Child, OutSelectedItems)
```

<a id="sym-481624"></a>

## SMetaHumanIdentityOutliner::FindSelectionFromContourDataRecursive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 823 · function

```
void SMetaHumanIdentityOutliner::FindSelectionFromContourDataRecursive(TSharedRef<FIdentityOutlinerTreeNode> InItem,TArray<TSharedRef<FIdentityOutlinerTreeNode>> & OutSelectedItems) const
```

AST · строки 823–843

```
825 Если (PromotedFrame.IsValid())
827   Если (InItem->IsCurveNode())
829     Объявляет — const TMap<FString, FTrackingContour>& ContourData = PromotedFrame->GetFrameTrackingContourData()->TrackingContours;
830     Объявляет — FString ContourName = InItem->InternalCurveName;
832     Если (ContourData[ContourName].State.bSelected)
834       Вызывает OutSelectedItems.Add(InItem)
838   Перебор — for (const TSharedRef<FIdentityOutlinerTreeNode>& Child : InItem->Children)
840     Вызывает FindSelectionFromContourDataRecursive(Child, OutSelectedItems)
```

<a id="sym-481625"></a>

## SMetaHumanIdentityOutliner::FindItemsWithCurveNamesRecursive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 845 · function

```
void SMetaHumanIdentityOutliner::FindItemsWithCurveNamesRecursive(TSharedRef<FIdentityOutlinerTreeNode> InItem,const TSet<FString> & InNames,TArray<TSharedRef<FIdentityOutlinerTreeNode>> & OutItems) const
```

AST · строки 845–856

```
847 Если (InNames.Contains(InItem->InternalCurveName))
849   Вызывает OutItems.Add(InItem)
852 Перебор — for (const TSharedRef<FIdentityOutlinerTreeNode>& Child : InItem->Children)
854   Вызывает FindItemsWithCurveNamesRecursive(Child, InNames, OutItems)
```

<a id="sym-481626"></a>

## SMetaHumanIdentityOutliner::FindAllCurveNodesRecursive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 858 · function

```
void SMetaHumanIdentityOutliner::FindAllCurveNodesRecursive(TSharedRef<FIdentityOutlinerTreeNode> InItem,TArray<TSharedRef<FIdentityOutlinerTreeNode>> & OutItems) const
```

AST · строки 858–869

```
860 Если (InItem->IsCurveNode())
862   Вызывает OutItems.Add(InItem)
865 Перебор — for (const TSharedRef<FIdentityOutlinerTreeNode>& Child : InItem->Children)
867   Вызывает FindAllCurveNodesRecursive(Child, OutItems)
```

<a id="sym-481627"></a>

## SMetaHumanIdentityOutliner::FindSelectedCurveNamesFromContourData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 871 · function

```
TSet<FString> SMetaHumanIdentityOutliner::FindSelectedCurveNamesFromContourData() const
```

AST · строки 871–889

```
873 Объявляет — TArray<TSharedRef<FIdentityOutlinerTreeNode>> SelectedNodes;
874 Перебор — for (const TSharedRef<FIdentityOutlinerTreeNode>& FrameNode : RootNodes)
876   Вызывает FindSelectedItemsRecursive(FrameNode, SelectedNodes)
879 Объявляет — TSet<FString> CurveNodes;
880 Перебор — for (const TSharedRef<FIdentityOutlinerTreeNode>& SelectedNode : SelectedNodes)
882   Если (SelectedNode->IsCurveNode())
884     Вызывает CurveNodes.Add(SelectedNode->InternalCurveName)
888 Возвращает CurveNodes
```

<a id="sym-481628"></a>

## SMetaHumanIdentityOutliner::FindSelectedCurveNamesFromNodeSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 891 · function

```
TSet<FString> SMetaHumanIdentityOutliner::FindSelectedCurveNamesFromNodeSelection() const
```

AST · строки 891–909

```
893 Объявляет — TSet<FString> SelectedCurves;
894 Объявляет — TArray<TSharedRef<FIdentityOutlinerTreeNode>> NodeItems;
895 Объявляет — const TArray<TSharedRef<FIdentityOutlinerTreeNode>> SelectedItems = OutlinerTreeWidget->GetSelectedItems();
898 Перебор — for (const TSharedRef<FIdentityOutlinerTreeNode>& Item : SelectedItems)
900   Вызывает FindAllCurveNodesRecursive(Item, NodeItems)
903 Перебор — for (const TSharedRef<FIdentityOutlinerTreeNode>& CurveNode : NodeItems)
905   Вызывает SelectedCurves.Add(CurveNode->InternalCurveName)
908 Возвращает SelectedCurves
```

<a id="sym-481629"></a>

## SMetaHumanIdentityOutliner::IsFaceRefinementWorkflowEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 911 · function

```
bool SMetaHumanIdentityOutliner::IsFaceRefinementWorkflowEnabled()
```

AST · строки 911–923

```
913 Объявляет — bool bConformedCameraFrame = PromotedFrame->IsA(UMetaHumanIdentityCameraFrame::StaticClass()) && bFaceIsConformed.Get();
914 Объявляет — bool bHasCorrectAlignment = bConformedCameraFrame || PromotedFrame->bIsHeadAlignmentSet;
917 Если (!bHasCorrectAlignment && !bManualCurveInteraction)
919   Записывает в bManualCurveInteraction значение EnableCurveEditingForUnconformedFaceDialog()
922 Возвращает bHasCorrectAlignment || bManualCurveInteraction
```

<a id="sym-481630"></a>

## SMetaHumanIdentityOutliner::EnableCurveEditingForUnconformedFaceDialog

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 925 · function

```
bool SMetaHumanIdentityOutliner::EnableCurveEditingForUnconformedFaceDialog() const
```

AST · строки 925–939

```
927 Объявляет — FSuppressableWarningDialog::FSetupInfo Info( LOCTEXT("ShouldEnableCurves", "The Template Mesh associated with this Promoted Frame has not been aligned. \n" "It is advised to complete the solve workflow using the default curve set before adding additional curves. Would you still like to continue ?"), LOCTEXT("ShouldEnableCurvesTitle", "Use refinement workflow curves"), TEXT("UseRefinementCurves"));
932 Записывает в Info.ConfirmText значение LOCTEXT("ShouldEnableCurves_ConfirmText", "Yes")
933 Записывает в Info.CancelText значение LOCTEXT("ShouldEnableCurves_CancelText", "Cancel")
935 Объявляет — FSuppressableWarningDialog ShouldRecordDialog(Info);
936 Объявляет — FSuppressableWarningDialog::EResult UserInput = ShouldRecordDialog.ShowModal();
938 Возвращает UserInput == FSuppressableWarningDialog::EResult::Cancel ? false : true
```

<a id="sym-481631"></a>

## SMetaHumanIdentityOutliner::CreateCurveNameMappingFromFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.cpp, строка 941 · function

```
void SMetaHumanIdentityOutliner::CreateCurveNameMappingFromFile()
```

AST · строки 941–1018

```
943 Записывает в InternalToOutlinerNamingMap значение { // Curves { TEXT("crv_lip_upper_outer_l"), LOCTEXT("CrvLipOuterUpperL", "Lip Outer Upper (L)") }, { TEXT("crv_lip_upper_outer_r"), LOCTEXT("CrvLipOuterUpperR", "Lip Outer Upper (R)") }, { TEXT("crv_lip_lower_outer_l"), LOCTEXT("CrvLipOuterLowerL", "Lip Outer Lower (L)") }, { TEXT("crv_lip_lower_outer_r"), LOCTEXT("CrvLipOuterLowerR", "Lip Outer Lower (R)") }, { TEXT("crv_lip_lower_inner_l"), LOCTEXT("CrvLipInnerLowerL", "Lip Inner Lower (L)") }, { TEXT("crv_lip_lower_inner_r"), LOCTEXT("CrvLipInnerLowerR", "Lip Inner Lower (R)") }, { TEXT("crv_lip_upper_inner_l"), LOCTEXT("CrvLipInnerUpperL", "Lip Inner Upper (L)") }, { TEXT("crv_lip_upper_inner_r"), LOCTEXT("CrvLipInnerUpperR", "Lip Inner Upper (R)") }, { TEXT("crv_lip_philtrum_l"), LOCTEXT("CrvLipPhiltrumL", "Lip Philtrum (L)") }, { TEXT("crv_lip_philtrum_r"), LOCTEXT("CrvLipPhiltrumR", "Lip Philtrum (R)") }, { TEXT("crv_nasolabial_l"), LOCTEXT("CrvNasolabialL", "Nasolabial (L)") }, { TEXT("crv_nasolabial_r"), LOCTEXT("CrvNasolabialR", "Nasolabial (R)") }, { TEXT("crv_nostril_l"), LOCTEXT("CrvNostrilL", "Nostril (L)") }, { TEXT("crv_nostril_r"), LOCTEXT("CrvNostrilR", "Nostril (R)") }, { TEXT("crv_ear_outer_helix_l"), LOCTEXT("CrvEarHelixOuterL", "Ear Helix Outer (L)") }, { TEXT("ear_outer_helix_r"), LOCTEXT("CrvEarHelixOuterR", "Ear Helix Outer (R)") }, { TEXT("crv_ear_inner_helix_l"), LOCTEXT("CrvEarHelixInnerL", "Ear Helix Inner (L)") }, { TEXT("crv_ear_inner_helix_r"), LOCTEXT("CrvEarHelixInnerR", "Ear Helix Inner (R)") }, { TEXT("crv_ear_central_lower_l"), LOCTEXT("EarCentralLowerL", "Ear Central Lower (L)") }, { TEXT("crv_ear_central_lower_r"), LOCTEXT("EarCentralLowerR", "Ear Central Lower (R)") }, { TEXT("crv_ear_central_upper_l"), LOCTEXT("EarCentralUpperL", "Ear Central Upper (L)") }, { TEXT("crv_ear_central_upper_r"), LOCTEXT("EarCentralUpperR", "Ear Central Upper (R)") }, { TEXT("crv_brow_upper_l"), LOCTEXT("CrvBrowUpperL", "Brow Upper (L)") }, { TEXT("brow_middle_line_l"), LOCTEXT("CrvBrowMiddleL", "Brow Middle (L)") }, { TEXT("crv_brow_lower_l"), LOCTEXT("CrvBrowLowerL", "Brow Lower (L)") }, { TEXT("crv_brow_intermediate_l"), LOCTEXT("CrvBrowIntermediateL", "Brow Intermediate (L)") }, { TEXT("crv_brow_upper_r"), LOCTEXT("CrvBrowUpperR", "Brow Upper (R)") }, { TEXT("brow_middle_line_r"), LOCTEXT("CrvBrowMiddleR", "Brow Middle (R)") }, { TEXT("crv_brow_lower_r"), LOCTEXT("CrvBrowLowerR", "Brow Lower (R)") }, { TEXT("crv_brow_intermediate_r"), LOCTEXT("CrvBrowIntermediateR", "Brow Intermediate (R)") }, { TEXT("crv_mentolabial_fold"), LOCTEXT("CrvMentolabialFoldC", "Mentolabial Fold (C)") }, { TEXT("crv_eyecrease_l"), LOCTEXT("CrvEyeCreaseL", "Eye Crease (L)") }, { TEXT("crv_eyecrease_r"), LOCTEXT("CrvEyeCreaseR", "Eye Crease (R)") }, { TEXT("crv_eyelid_lower_l"), LOCTEXT("CrvEyelidLowerL", "Eyelid Lower (L)") }, { TEXT("crv_eyelid_lower_r"), LOCTEXT("CrvEyelidLowerR", "Eyelid Lower (R)") }, { TEXT("crv_eyelid_upper_l"), LOCTEXT("CrvEyelidUpperL", "Eyelid Upper (L)") }, { TEXT("crv_eyelid_upper_r"), LOCTEXT("CrvEyelidUpperR", "Eyelid Upper (R)") }, { TEXT("eye_plica_semilunaris_l"), LOCTEXT("CrvPlicaSmilunarisL", "Plica Semilunaris (L)") }, { TEXT("eye_plica_semilunaris_r"), LOCTEXT("CrvPlicaSmilunarisR", "Plica Semilunaris (R)") }, { TEXT("crv_outer_eyelid_edge_left_lower"), LOCTEXT("CrvEyelidOuterLowerL", "Eyelid Outer Lower (L)") }, { TEXT("crv_outer_eyelid_edge_right_lower"), LOCTEXT("CrvEyelidOuterLowerR", "Eyelid Outer Lower (R)") }, { TEXT("crv_outer_eyelid_edge_left_upper"), LOCTEXT("CrvEyelidOuterUpperL", "Eyelid Outer Upper (L)") }, { TEXT("crv_outer_eyelid_edge_right_upper"), LOCTEXT("CrvEyelidOuterUpperR", "Eyelid Outer Upper (R)") }, { TEXT("pt_frankfurt_fl"), LOCTEXT("CrvFrankfurtFrontL", "Frankfurt Front (L)") }, { TEXT("pt_frankfurt_fr"), LOCTEXT("CrvFrankfurtFrontR", "Frankfurt Front (R)") }, { TEXT("pt_frankfurt_rl"), LOCTEXT("CrvFrankfurtRearL", "Frankfurt Rear (L)") }, { TEXT("pt_frankfurt_rr"), LOCTEXT("CrvFrankfurtRearR", "Frankfurt Rear (R)") }, { TEXT("crv_iris_r"), LOCTEXT("CrvIrisTopR", "Iris Top (R)") }, { TEXT("crv_iris_l"), LOCTEXT("CrvIrisTopL", "Iris Top (L)") }, { TEXT("pt_tooth_upper"), LOCTEXT("CrvToothUpper", "Tooth Upper") }, { TEXT("pt_tooth_lower"), LOCTEXT("CrvToothLower", "Tooth Lower") }, { TEXT("pt_tooth_upper_2"), LOCTEXT("CrvToothUpper2", "Tooth Upper 2") }, { TEXT("pt_tooth_lower_2"), LOCTEXT("CrvToothLower2", "Tooth Lower 2") }, { TEXT("pt_left_contact"), LOCTEXT("CrvLeftContact", "Lip Contact Point (L)") }, { TEXT("pt_right_contact"), LOCTEXT("CrvRightContact", "Lip Contact Point (R)") }, // Groups { TEXT("brow_l"), LOCTEXT("GrpBrowL", "Brow (L)") }, { TEXT("brow_r"), LOCTEXT("GrpBrowR", "Brow (R)") }, { TEXT("eye_l"), LOCTEXT("GrpEyeL", "Eye (L)") }, { TEXT("eye_r"), LOCTEXT("GrpEyeR", "Eye (R)") }, { TEXT("lip_upper"), LOCTEXT("GrpLipUpper", "Lip Upper") }, { TEXT("lip_lower"), LOCTEXT("GrpLipLower", "Lip Lower") }, { TEXT("nose_l"), LOCTEXT("GrpNoseL", "Nose (L)") }, { TEXT("nose_r"), LOCTEXT("GrpNoseR", "Nose (R)") }, { TEXT("cheeks_l"), LOCTEXT("GrpCheeksL", "Cheeks (L)") }, { TEXT("cheeks_r"), LOCTEXT("GrpCheeksR", "Cheeks (R)") }, { TEXT("ear_l"), LOCTEXT("GrpEarL", "Ear (L)") }, { TEXT("ear_r"), LOCTEXT("GrpEarR", "Ear (R)") }, { TEXT("teeth"), LOCTEXT("GrpTeeth", "Teeth") }, { TEXT("lip_contacts"), LOCTEXT("GrpLipContacts", "Lip Contacts") } }
```

<a id="sym-481632"></a>

## FIdentityOutlinerTreeNode::IsFrameNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 43 · prototype

```
bool FIdentityOutlinerTreeNode::IsFrameNode() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481588)

<a id="sym-481633"></a>

## FIdentityOutlinerTreeNode::IsGroupNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 45 · prototype

```
bool FIdentityOutlinerTreeNode::IsGroupNode() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481586)

<a id="sym-481634"></a>

## FIdentityOutlinerTreeNode::IsCurveNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 47 · prototype

```
bool FIdentityOutlinerTreeNode::IsCurveNode() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481587)

<a id="sym-481635"></a>

## FIdentityOutlinerTreeNode::GetCurveOrGroupIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 49 · prototype

```
const FSlateBrush * FIdentityOutlinerTreeNode::GetCurveOrGroupIcon()
```

[Разбор связанной реализации](symbols-0482.md#sym-481591)

<a id="sym-481636"></a>

## FIdentityOutlinerTreeNode::GetCurveOrGroupIconTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 51 · prototype

```
const FText FIdentityOutlinerTreeNode::GetCurveOrGroupIconTooltip()
```

[Разбор связанной реализации](symbols-0482.md#sym-481592)

<a id="sym-481637"></a>

## FIdentityOutlinerTreeNode::GetLabel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 53 · prototype

```
FText FIdentityOutlinerTreeNode::GetLabel() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481589)

<a id="sym-481638"></a>

## FIdentityOutlinerTreeNode::GetCurveNamesRecursive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 55 · prototype

```
void FIdentityOutlinerTreeNode::GetCurveNamesRecursive(TArray<FString> & OutCurveNames)
```

[Разбор связанной реализации](symbols-0482.md#sym-481590)

<a id="sym-481639"></a>

## FIdentityOutlinerTreeNode::OnVisibleStateChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 57 · prototype

```
void FIdentityOutlinerTreeNode::OnVisibleStateChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0482.md#sym-481597)

<a id="sym-481640"></a>

## FIdentityOutlinerTreeNode::VisibleStateChangedRecursive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 59 · prototype

```
void FIdentityOutlinerTreeNode::VisibleStateChangedRecursive(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0482.md#sym-481598)

<a id="sym-481641"></a>

## FIdentityOutlinerTreeNode::IsKeypointVisibleForAnyCurve

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 61 · prototype

```
bool FIdentityOutlinerTreeNode::IsKeypointVisibleForAnyCurve(const FString & InKeypointName)
```

[Разбор связанной реализации](symbols-0482.md#sym-481599)

<a id="sym-481642"></a>

## FIdentityOutlinerTreeNode::IsVisibleCheckState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 63 · prototype

```
ECheckBoxState FIdentityOutlinerTreeNode::IsVisibleCheckState() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481600)

<a id="sym-481643"></a>

## FIdentityOutlinerTreeNode::OnActiveStateChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 65 · prototype

```
void FIdentityOutlinerTreeNode::OnActiveStateChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0482.md#sym-481602)

<a id="sym-481644"></a>

## FIdentityOutlinerTreeNode::ActiveStateChangedRecursive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 67 · prototype

```
void FIdentityOutlinerTreeNode::ActiveStateChangedRecursive(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0482.md#sym-481603)

<a id="sym-481645"></a>

## FIdentityOutlinerTreeNode::IsKeypointActiveForAnyCurve

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 69 · prototype

```
bool FIdentityOutlinerTreeNode::IsKeypointActiveForAnyCurve(const FString & InKeypointName)
```

[Разбор связанной реализации](symbols-0482.md#sym-481604)

<a id="sym-481646"></a>

## FIdentityOutlinerTreeNode::IsActiveCheckState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 71 · prototype

```
ECheckBoxState FIdentityOutlinerTreeNode::IsActiveCheckState() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481605)

<a id="sym-481647"></a>

## FIdentityOutlinerTreeNode::IsSelected

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 73 · prototype

```
bool FIdentityOutlinerTreeNode::IsSelected(bool bInRecursive=true) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481607)

<a id="sym-481648"></a>

## FIdentityOutlinerTreeNode::GetTooltipForVisibilityCheckBox

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 77 · prototype

```
FText FIdentityOutlinerTreeNode::GetTooltipForVisibilityCheckBox() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481593)

<a id="sym-481649"></a>

## FIdentityOutlinerTreeNode::GetTooltipForUsedToSolveCheckBox

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 78 · prototype

```
FText FIdentityOutlinerTreeNode::GetTooltipForUsedToSolveCheckBox() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481594)

<a id="sym-481650"></a>

## FIdentityOutlinerTreeNode::GetNodeTypeName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 79 · prototype

```
FText FIdentityOutlinerTreeNode::GetNodeTypeName() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481595)

<a id="sym-481651"></a>

## FIdentityOutlinerTreeNode::IsEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 81 · prototype

```
bool FIdentityOutlinerTreeNode::IsEnabled() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481596)

<a id="sym-481652"></a>

## SMetaHumanIdentityOutliner::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 95 · function

```
SMetaHumanIdentityOutliner::SLATE_BEGIN_ARGS(SMetaHumanIdentityOutliner)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-481653"></a>

## SMetaHumanIdentityOutliner::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 97 · prototype

```
SMetaHumanIdentityOutliner::SLATE_ARGUMENT(TSharedPtr<class FLandmarkConfigIdentityHelper>,LandmarkConfigHelper)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-481654"></a>

## SMetaHumanIdentityOutliner::SetPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 112 · prototype

```
void SMetaHumanIdentityOutliner::SetPromotedFrame(class UMetaHumanIdentityPromotedFrame * InPromotedFrame,int32 InFrameIndex,const EIdentityPoseType & InSelectedPose)
```

[Разбор связанной реализации](symbols-0482.md#sym-481614)

<a id="sym-481655"></a>

## SMetaHumanIdentityOutliner::MakeHeaderRow

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 117 · prototype

```
TSharedRef<SHeaderRow> SMetaHumanIdentityOutliner::MakeHeaderRow() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481615)

Комментарий исходника

```
Create the Header Row for the outliner tree view
```

<a id="sym-481656"></a>

## SMetaHumanIdentityOutliner::HandleGenerateOutlinerTreeRow

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 120 · prototype

```
TSharedRef<ITableRow> SMetaHumanIdentityOutliner::HandleGenerateOutlinerTreeRow(TSharedRef<FIdentityOutlinerTreeNode> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0482.md#sym-481616)

<a id="sym-481657"></a>

## SMetaHumanIdentityOutliner::HandleOutlinerTreeGetChildren

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 123 · prototype

```
void SMetaHumanIdentityOutliner::HandleOutlinerTreeGetChildren(TSharedRef<FIdentityOutlinerTreeNode> InItem,TArray<TSharedRef<FIdentityOutlinerTreeNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-0482.md#sym-481617)

<a id="sym-481658"></a>

## SMetaHumanIdentityOutliner::HandleOutlinerTreeSelectionChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 126 · prototype

```
void SMetaHumanIdentityOutliner::HandleOutlinerTreeSelectionChanged(TSharedPtr<FIdentityOutlinerTreeNode> InItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0482.md#sym-481618)

<a id="sym-481659"></a>

## SMetaHumanIdentityOutliner::HandleOutlinerTreeSetExpansionRecursive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 129 · prototype

```
void SMetaHumanIdentityOutliner::HandleOutlinerTreeSetExpansionRecursive(TSharedRef<FIdentityOutlinerTreeNode> InItem,bool bInShouldExpand)
```

[Разбор связанной реализации](symbols-0482.md#sym-481619)

Комментарий исходника

```
Enable recursive expansion using Shift + click to expand a node
```

<a id="sym-481660"></a>

## SMetaHumanIdentityOutliner::CreateCurveNameMappingFromFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 132 · prototype

```
void SMetaHumanIdentityOutliner::CreateCurveNameMappingFromFile()
```

[Разбор связанной реализации](symbols-0482.md#sym-481631)

Комментарий исходника

```
Populate the name mapping from specified config path. Returns true if parsing was successful
```

<a id="sym-481661"></a>

## SMetaHumanIdentityOutliner::RefreshSelectedNodeExpansion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 135 · prototype

```
void SMetaHumanIdentityOutliner::RefreshSelectedNodeExpansion(const TArray<TSharedRef<FIdentityOutlinerTreeNode>> & InSelectedNodes)
```

[Разбор связанной реализации](symbols-0482.md#sym-481621)

Комментарий исходника

```
Update the node expansion for selected nodes
```

<a id="sym-481662"></a>

## SMetaHumanIdentityOutliner::RefreshTreeSelectionFromContourData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 138 · prototype

```
void SMetaHumanIdentityOutliner::RefreshTreeSelectionFromContourData(bool bClearPointSelection=false)
```

[Разбор связанной реализации](symbols-0482.md#sym-481622)

Комментарий исходника

```
Checks selection from contour data and updates selection for tree
```

<a id="sym-481663"></a>

## SMetaHumanIdentityOutliner::MakeOutlinerTreeNodeForPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 141 · prototype

```
TSharedRef<FIdentityOutlinerTreeNode> SMetaHumanIdentityOutliner::MakeOutlinerTreeNodeForPromotedFrame(class UMetaHumanIdentityPromotedFrame * InPromotedFrame,int32 InFrameIndex,const EIdentityPoseType & InSelectedPose)
```

[Разбор связанной реализации](symbols-0482.md#sym-481620)

<a id="sym-481664"></a>

## SMetaHumanIdentityOutliner::FindSelectedItemsRecursive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 144 · prototype

```
void SMetaHumanIdentityOutliner::FindSelectedItemsRecursive(TSharedRef<FIdentityOutlinerTreeNode> InItem,TArray<TSharedRef<FIdentityOutlinerTreeNode>> & OutSelectedItems) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481623)

<a id="sym-481665"></a>

## SMetaHumanIdentityOutliner::FindSelectionFromContourDataRecursive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 147 · prototype

```
void SMetaHumanIdentityOutliner::FindSelectionFromContourDataRecursive(TSharedRef<FIdentityOutlinerTreeNode> InItem,TArray<TSharedRef<FIdentityOutlinerTreeNode>> & OutSelectedItems) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481624)

Комментарий исходника

```
Looks up Contour Data to determine which curves are selected
```

<a id="sym-481666"></a>

## SMetaHumanIdentityOutliner::FindItemsWithCurveNamesRecursive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 150 · prototype

```
void SMetaHumanIdentityOutliner::FindItemsWithCurveNamesRecursive(TSharedRef<FIdentityOutlinerTreeNode> InItem,const TSet<FString> & InNames,TArray<TSharedRef<FIdentityOutlinerTreeNode>> & OutItems) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481625)

Комментарий исходника

```
populates a list of tree nodes that have a matching curve name
```

<a id="sym-481667"></a>

## SMetaHumanIdentityOutliner::FindAllCurveNodesRecursive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 153 · prototype

```
void SMetaHumanIdentityOutliner::FindAllCurveNodesRecursive(TSharedRef<FIdentityOutlinerTreeNode> InItem,TArray<TSharedRef<FIdentityOutlinerTreeNode>> & OutItems) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481626)

Комментарий исходника

```
populates the list of curve nodes from the input node node recursively
```

<a id="sym-481668"></a>

## SMetaHumanIdentityOutliner::FindSelectedCurveNamesFromContourData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 156 · prototype

```
TSet<FString> SMetaHumanIdentityOutliner::FindSelectedCurveNamesFromContourData() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481627)

Комментарий исходника

```
Returns a list of curves that have been selected from contour data state
```

<a id="sym-481669"></a>

## SMetaHumanIdentityOutliner::FindSelectedCurveNamesFromNodeSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 159 · prototype

```
TSet<FString> SMetaHumanIdentityOutliner::FindSelectedCurveNamesFromNodeSelection() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481628)

Комментарий исходника

```
Returns a list of curves that have been selected from contour data state
```

<a id="sym-481670"></a>

## SMetaHumanIdentityOutliner::IsFaceRefinementWorkflowEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 162 · prototype

```
bool SMetaHumanIdentityOutliner::IsFaceRefinementWorkflowEnabled()
```

[Разбор связанной реализации](symbols-0482.md#sym-481629)

Комментарий исходника

```
Returns true if face has been conformed or user manually sets it
```

<a id="sym-481671"></a>

## SMetaHumanIdentityOutliner::EnableCurveEditingForUnconformedFaceDialog

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityOutliner.h, строка 165 · prototype

```
bool SMetaHumanIdentityOutliner::EnableCurveEditingForUnconformedFaceDialog() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481630)

Комментарий исходника

```
Creates suppressible dialog checking if the user wants to manually place curves
```

<a id="sym-481672"></a>

## SMetaHumanIdentityPartsClassCombo::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.cpp, строка 16 · function

```
void SMetaHumanIdentityPartsClassCombo::Construct(const FArguments & InArgs)
```

AST · строки 16–30

```
18 Записывает в Identity значение InArgs._Identity
19 Записывает в OnIdentityPartClassSelectedDelegate значение InArgs._OnIdentityPartClassSelected
20 Записывает в OnIdentityPoseClassSelectedDelegate значение InArgs._OnIdentityPoseClassSelected
21 Записывает в OnIsIdentityPartClassEnabledDelegate значение InArgs._OnIsIdentityPartClassEnabled
22 Записывает в OnIsIdentityPoseClassEnabledDelegate значение InArgs._OnIsIdentityPoseClassEnabled
24 Операция — ChildSlot [ SNew(SPositiveActionButton) .Text(LOCTEXT("AddLabel", "Add")) .OnGetMenuContent(this, &SMetaHumanIdentityPartsClassCombo::MakeAddPartMenuWidget) ]
```

<a id="sym-481673"></a>

## SMetaHumanIdentityPartsClassCombo::MakeAddPartMenuWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.cpp, строка 32 · function

```
TSharedRef<SWidget> SMetaHumanIdentityPartsClassCombo::MakeAddPartMenuWidget() const
```

AST · строки 32–55

```
34 Объявляет — const bool bShouldCloseAfterMenuSelection = true;
35 Объявляет — FMenuBuilder MenuBuilder{ bShouldCloseAfterMenuSelection, MakeShared<FUICommandList>() };
37 Вызывает MenuBuilder.BeginSection(TEXT("AddNewPart"), LOCTEXT("AddNewPartMenuSection", "Create"))
39 Вызывает MenuBuilder.AddSubMenu(LOCTEXT("AddPart", "Add Part"), LOCTEXT("AddPartTooltip", "Add a new part to this MetaHuman Identity"), FNewMenuDelegate::CreateSP(this, &SMetaHumanIdentityPartsClassCombo::MakeAddPartSubMenu))
43 Вызывает MenuBuilder.AddSubMenu(LOCTEXT("AddPose", "Add Pose"), LOCTEXT("AddPoseTooltip", "Add a new pose for this MetaHuman Identity"), FNewMenuDelegate::CreateSP(this, &SMetaHumanIdentityPartsClassCombo::MakeAddPoseSubMenu))
52 Вызывает MenuBuilder.EndSection()
54 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-481674"></a>

## SMetaHumanIdentityPartsClassCombo::MakeAddPartSubMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.cpp, строка 57 · function

```
void SMetaHumanIdentityPartsClassCombo::MakeAddPartSubMenu(FMenuBuilder & InMenuBuilder) const
```

AST · строки 57–100

```
59 Вызывает InMenuBuilder.BeginSection(TEXT("AddNewPart"), LOCTEXT("AddNewPartSubmenuSection", "Create Part"))
62 Объявляет — TArray<UClass*> IdentityPartClasses;
63 Вызывает GetDerivedClasses(UMetaHumanIdentityPart::StaticClass(), IdentityPartClasses)
66 Объявляет — static const TArray<UClass*> AllowedPartClasses = { UMetaHumanIdentityFace::StaticClass() };
68 Перебор — for (UClass* IdentityPartClass : IdentityPartClasses)
70   Если (!AllowedPartClasses.Contains(IdentityPartClass))
72     Переходит к следующей итерации — continue;
76   Объявляет — const UMetaHumanIdentityPart* IdentityPartCDO = GetDefault<UMetaHumanIdentityPart>(IdentityPartClass);
78   Объявляет — const FString EntryLabel = FString::Printf(TEXT("Add %s"), *IdentityPartCDO->GetPartName().ToString());
80   Вызывает InMenuBuilder.AddMenuEntry(FText::FromString(EntryLabel), TAttribute<FText>::CreateSP(this, &SMetaHumanIdentityPartsClassCombo::GetAddPartTooltip, IdentityPartClass), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, IdentityPartClass] { OnIdentityPartClassSelectedDelegate.ExecuteIfBound(IdentityPartClass); }), FCanExecuteAction::CreateLambda([this, IdentityPartClass] { if (OnIsIdentityPartClassEnabledDelegate.IsBound()) { return OnIsIdentityPartClassEnabledDelegate.Execute(IdentityPartClass); } return false; })) )
99 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-481675"></a>

## SMetaHumanIdentityPartsClassCombo::MakeAddPartSubMenu::__anona41553640102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.cpp, строка 84 · function

```
SMetaHumanIdentityPartsClassCombo::MakeAddPartSubMenu::__anona41553640102
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [this, IdentityPartClass]
85 Вызывает OnIdentityPartClassSelectedDelegate.ExecuteIfBound(IdentityPartClass)
```

<a id="sym-481676"></a>

## SMetaHumanIdentityPartsClassCombo::MakeAddPartSubMenu::__anona41553640202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.cpp, строка 88 · function

```
SMetaHumanIdentityPartsClassCombo::MakeAddPartSubMenu::__anona41553640202
```

Лямбда AST · строки 88–95

```
87 Захват лямбды — [this, IdentityPartClass]
89 Если (OnIsIdentityPartClassEnabledDelegate.IsBound())
91   Возвращает OnIsIdentityPartClassEnabledDelegate.Execute(IdentityPartClass)
94 Возвращает false
```

<a id="sym-481677"></a>

## SMetaHumanIdentityPartsClassCombo::MakeAddPoseSubMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.cpp, строка 102 · function

```
void SMetaHumanIdentityPartsClassCombo::MakeAddPoseSubMenu(FMenuBuilder & InMenuBuilder) const
```

AST · строки 102–144

```
104 Вызывает InMenuBuilder.BeginSection(TEXT("AddNewPose"), LOCTEXT("CreateNewPose", "Create Pose"))
107 Вызывает InMenuBuilder.AddMenuEntry(LOCTEXT("AddNeutralLabel", "Add Neutral"), TAttribute<FText>::CreateSP(this, &SMetaHumanIdentityPartsClassCombo::GetAddNeutralTooltip), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this] { OnIdentityPoseClassSelectedDelegate.ExecuteIfBound(UMetaHumanIdentityPose::StaticClass(), EIdentityPoseType::Neutral); }), FCanExecuteAction::CreateLambda([this] { if (OnIsIdentityPoseClassEnabledDelegate.IsBound()) { return OnIsIdentityPoseClassEnabledDelegate.Execute(UMetaHumanIdentityPose::StaticClass(), EIdentityPoseType::Neutral); } return false; })) )
125 Вызывает InMenuBuilder.AddMenuEntry(LOCTEXT("AddTeethLabel", "Add Teeth"), TAttribute<FText>::CreateSP(this, &SMetaHumanIdentityPartsClassCombo::GetAddTeethTooltip), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this] { OnIdentityPoseClassSelectedDelegate.ExecuteIfBound(UMetaHumanIdentityPose::StaticClass(), EIdentityPoseType::Teeth); }), FCanExecuteAction::CreateLambda([this] { if (OnIsIdentityPoseClassEnabledDelegate.IsBound()) { return OnIsIdentityPoseClassEnabledDelegate.Execute(UMetaHumanIdentityPose::StaticClass(), EIdentityPoseType::Teeth); } return false; })) )
143 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-481678"></a>

## SMetaHumanIdentityPartsClassCombo::MakeAddPoseSubMenu::__anona41553640302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.cpp, строка 111 · function

```
SMetaHumanIdentityPartsClassCombo::MakeAddPoseSubMenu::__anona41553640302
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [this]
112 Вызывает OnIdentityPoseClassSelectedDelegate.ExecuteIfBound(UMetaHumanIdentityPose::StaticClass(), EIdentityPoseType::Neutral)
```

<a id="sym-481679"></a>

## SMetaHumanIdentityPartsClassCombo::MakeAddPoseSubMenu::__anona41553640402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.cpp, строка 115 · function

```
SMetaHumanIdentityPartsClassCombo::MakeAddPoseSubMenu::__anona41553640402
```

Лямбда AST · строки 115–122

```
114 Захват лямбды — [this]
116 Если (OnIsIdentityPoseClassEnabledDelegate.IsBound())
118   Возвращает OnIsIdentityPoseClassEnabledDelegate.Execute(UMetaHumanIdentityPose::StaticClass(), EIdentityPoseType::Neutral)
121 Возвращает false
```

<a id="sym-481680"></a>

## SMetaHumanIdentityPartsClassCombo::MakeAddPoseSubMenu::__anona41553640502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.cpp, строка 129 · function

```
SMetaHumanIdentityPartsClassCombo::MakeAddPoseSubMenu::__anona41553640502
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [this]
130 Вызывает OnIdentityPoseClassSelectedDelegate.ExecuteIfBound(UMetaHumanIdentityPose::StaticClass(), EIdentityPoseType::Teeth)
```

<a id="sym-481681"></a>

## SMetaHumanIdentityPartsClassCombo::MakeAddPoseSubMenu::__anona41553640602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.cpp, строка 133 · function

```
SMetaHumanIdentityPartsClassCombo::MakeAddPoseSubMenu::__anona41553640602
```

Лямбда AST · строки 133–140

```
132 Захват лямбды — [this]
134 Если (OnIsIdentityPoseClassEnabledDelegate.IsBound())
136   Возвращает OnIsIdentityPoseClassEnabledDelegate.Execute(UMetaHumanIdentityPose::StaticClass(), EIdentityPoseType::Teeth)
139 Возвращает false
```

<a id="sym-481682"></a>

## SMetaHumanIdentityPartsClassCombo::GetAddPartTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.cpp, строка 146 · function

```
FText SMetaHumanIdentityPartsClassCombo::GetAddPartTooltip(TSubclassOf<UMetaHumanIdentityPart> InPart) const
```

AST · строки 146–164

```
149 Объявляет — const UMetaHumanIdentityPart* IdentityPartCDO = GetDefault<UMetaHumanIdentityPart>(InPart);
150 Объявляет — FText PartTooltipText = IdentityPartCDO->GetPartDescription();
152 Если (OnIsIdentityPartClassEnabledDelegate.IsBound())
154   Если (OnIsIdentityPartClassEnabledDelegate.Execute(InPart))
156     Возвращает PartTooltipText
158   Иначе
160     Возвращает FText::Format(LOCTEXT("AddPartDeletionNeededTooltip", "{0}\n\nDelete current {1} Part to enable this option."), PartTooltipText, IdentityPartCDO->GetPartName())
163 Возвращает FText()
```

<a id="sym-481683"></a>

## SMetaHumanIdentityPartsClassCombo::GetAddNeutralTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.cpp, строка 166 · function

```
FText SMetaHumanIdentityPartsClassCombo::GetAddNeutralTooltip() const
```

AST · строки 166–189

```
168 Объявляет — FText TooltipText = LOCTEXT("IdentityPartsAddNeutralDescription", "Add a Pose with Neutral facial expression to the MetaHuman Identity");
170 Если (Identity.IsValid())
172   Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
174     Если (!Face->FindPoseByType(EIdentityPoseType::Neutral))
176       Возвращает TooltipText
178     Иначе
180       Возвращает FText::Format(LOCTEXT("IdentityPartsAddNeutralTooltipDisabled", "{0}\n\nTo enable this option, delete the existing Neutral Pose"), TooltipText)
183   Иначе
185     Возвращает FText::Format(LOCTEXT("IdentityPartsAddTeethFaceMissing", "{0}\n\nTo enable this option, first add Face Part to MetaHuman Identity by using\n+Add->Add Part->Add Face in MetaHuman Identity Parts Tree View,\nor Create Components button on the Toolbar"), TooltipText)
188 Возвращает FText()
```

<a id="sym-481684"></a>

## SMetaHumanIdentityPartsClassCombo::GetAddTeethTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.cpp, строка 191 · function

```
FText SMetaHumanIdentityPartsClassCombo::GetAddTeethTooltip() const
```

AST · строки 191–244

```
193 Объявляет — FText TooltipText = LOCTEXT("AddTeethDescription", "Add a Pose with Show Teeth facial expression to the MetaHuman Identity\n\nUsed by Fit Teeth command after obtaining a Skeletal Mesh with MetaHuman\nDNA through Mesh to MetaHuman command");
195 Если (Identity.IsValid())
197   Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
200     Если (UMetaHumanIdentityPose* NeutralPose = Face->FindPoseByType(EIdentityPoseType::Neutral))
202       Если (Face->bIsConformed)
204         Если (Face->bIsAutoRigged)
206           Если (!Face->FindPoseByType(EIdentityPoseType::Teeth))
208             Возвращает TooltipText
210           Иначе
212             Возвращает FText::Format(LOCTEXT("IdentityPartsAddTeethTooltipDisabled", "{0}\n\nTo enable this option, delete the existing Teeth Pose"), TooltipText)
215         Иначе
217           Возвращает FText::Format(LOCTEXT("IdentityPartsAddFaceNotConformed", "{0}\n\nTo enable this option, first use Mesh To MetaHuman command\non the toolbar with Neutral Pose data for the face"), TooltipText)
220       Иначе
222         Возвращает FText::Format(LOCTEXT("IdentityPartsAddDNANotObtained", "{0}\n\nTo enable this option, first conform a Template Mesh to Capture Data\nusing MetaHuman Identity Solve command on the toolbar"), TooltipText)
225     Иначе
227       Если (Face->FindPoseByType(EIdentityPoseType::Teeth))
229         Возвращает FText::Format(LOCTEXT("IdentityPartsTeethExistNeutralMissing", "{0}\n\nTo enable this option, delete the existing Teeth Pose"), TooltipText)
231       Иначе
233         Возвращает FText::Format(LOCTEXT("IdentityPartsNeutralPoseMissing", "{0}\n\nTo enable this option, first add Neutral Pose to MetaHuman Identity Parts Tree and process it\nusing Mesh to MetaHuman command on the toolbar"), TooltipText)
237   Иначе
239     Возвращает FText::Format(LOCTEXT("IdentityPartsAddTeethFaceMissing", "{0}\n\nTo enable this option, first add Face Part to MetaHuman Identity by using\n+Add->Add Part->Add Face in MetaHuman Identity Parts Tree View,\nor Create Components button on the Toolbar"), TooltipText)
243 Возвращает FText()
```

<a id="sym-481685"></a>

## SMetaHumanIdentityPartsClassCombo::MakeAddPoseGroupSubMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.cpp, строка 248 · function

```
void SMetaHumanIdentityPartsClassCombo::MakeAddPoseGroupSubMenu(FMenuBuilder & InMenuBuilder) const
```

AST · строки 248–255

```
250 Вызывает InMenuBuilder.BeginSection(TEXT("AddNewPoseGroup"), LOCTEXT("CreateNewPoseGroup", "CreatePoseGroup"))
254 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-481686"></a>

## SMetaHumanIdentityPartsClassCombo::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.h, строка 21 · function

```
SMetaHumanIdentityPartsClassCombo::SLATE_BEGIN_ARGS(SMetaHumanIdentityPartsClassCombo)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-481687"></a>

## SMetaHumanIdentityPartsClassCombo::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.h, строка 22 · prototype

```
SMetaHumanIdentityPartsClassCombo::SLATE_ARGUMENT(TWeakObjectPtr<class UMetaHumanIdentity>,Identity)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-481688"></a>

## SMetaHumanIdentityPartsClassCombo::MakeAddPartMenuWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.h, строка 33 · prototype

```
TSharedRef<SWidget> SMetaHumanIdentityPartsClassCombo::MakeAddPartMenuWidget() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481673)

Комментарий исходника

```
Creates the widget that will be displayed as the combo menu
```

<a id="sym-481689"></a>

## SMetaHumanIdentityPartsClassCombo::MakeAddPartSubMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.h, строка 35 · prototype

```
void SMetaHumanIdentityPartsClassCombo::MakeAddPartSubMenu(class FMenuBuilder & InMenuBuilder) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481674)

<a id="sym-481690"></a>

## SMetaHumanIdentityPartsClassCombo::MakeAddPoseSubMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.h, строка 36 · prototype

```
void SMetaHumanIdentityPartsClassCombo::MakeAddPoseSubMenu(class FMenuBuilder & InMenuBuilder) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481677)

<a id="sym-481691"></a>

## SMetaHumanIdentityPartsClassCombo::MakeAddPoseGroupSubMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.h, строка 37 · prototype

```
void SMetaHumanIdentityPartsClassCombo::MakeAddPoseGroupSubMenu(class FMenuBuilder & InMenuBuilder) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481685)

<a id="sym-481692"></a>

## SMetaHumanIdentityPartsClassCombo::GetAddPartTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.h, строка 39 · prototype

```
FText SMetaHumanIdentityPartsClassCombo::GetAddPartTooltip(TSubclassOf<class UMetaHumanIdentityPart> InPart) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481682)

<a id="sym-481693"></a>

## SMetaHumanIdentityPartsClassCombo::GetAddNeutralTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.h, строка 40 · prototype

```
FText SMetaHumanIdentityPartsClassCombo::GetAddNeutralTooltip() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481683)

<a id="sym-481694"></a>

## SMetaHumanIdentityPartsClassCombo::GetAddTeethTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsClassCombo.h, строка 41 · prototype

```
FText SMetaHumanIdentityPartsClassCombo::GetAddTeethTooltip() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481684)

<a id="sym-481695"></a>

## FIdentityTreeNode::FIdentityTreeNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 42 · function

```
FIdentityTreeNode::FIdentityTreeNode(class UMetaHumanIdentityPart * InIdentityPart,AActor * InIdentityActor,FName InPropertyName,UPrimitiveComponent * InPreviewComponent,EIdentityTreeNodeIdentifier InComponentIdentifier)
```

AST · строки 42–117

```
43 Инициализирует — : IdentityPart{ InIdentityPart } , PreviewSceneComponent{ InPreviewComponent } , TreeNodeIdentifier{ InComponentIdentifier }
47 Если (!InPropertyName.IsNone())
50   Записывает в IdentityPartPropertyName значение InPropertyName
52   Вызывает SetupPreviewSceneComponentInstance(InIdentityActor)
54 Иначе
56   Записывает в TreeNodeIdentifier значение GetTreeNodeIdentifierForPart(InIdentityPart)
59   Если (UMetaHumanIdentityFace* Face = Cast<UMetaHumanIdentityFace>(InIdentityPart))
61     Вызывает Children.Reserve(3)
64     Объявляет — TSharedRef<FIdentityTreeNode> PosesListNode = MakeShared<FIdentityTreeNode>(EIdentityTreeNodeIdentifier::FacePoseList);
67     Перебор — for (UMetaHumanIdentityPose* Pose : Face->GetPoses())
69       Вызывает PosesListNode->Children.Add(MakeShared<FIdentityTreeNode>(Pose, InIdentityActor))
72     Записывает в PosesListNode->bVisible значение !PosesListNode->Children.IsEmpty()
73     Вызывает Children.Add(PosesListNode)
76     Если (Face->TemplateMeshComponent != nullptr)
78       Объявляет — TSharedRef<FIdentityTreeNode> TemplateMeshNode = MakeShared<FIdentityTreeNode>(Face, InIdentityActor, GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityFace, TemplateMeshComponent), Face->TemplateMeshComponent, EIdentityTreeNodeIdentifier::TemplateMesh);
80       Если (UMetaHumanTemplateMeshComponent* TemplateMeshComponentInstance = Cast<UMetaHumanTemplateMeshComponent>(TemplateMeshNode->PreviewSceneComponentInstance))
82         Объявляет — auto UpdateTemplateMeshInstance = [Face, TemplateMeshComponentInstance] { check(Face); check(Face->TemplateMeshComponent); check(TemplateMeshComponentInstance); // TODO: Is there a better way of handling this instances? // Updates the dynamic meshes of the instance component with the meshes that are currently being set in the template mesh component stored in the face part TemplateMeshComponentInstance->HeadMeshComponent->GetDynamicMesh()->SetMesh(*Face->TemplateMeshComponent->HeadMeshComponent->GetMesh()); TemplateMeshComponentInstance->TeethMeshComponent->GetDynamicMesh()->SetMesh(*Face->TemplateMeshComponent->TeethMeshComponent->GetMesh()); TemplateMeshComponentInstance->LeftEyeComponent->GetDynamicMesh()->SetMesh(*Face->TemplateMeshComponent->LeftEyeComponent->GetMesh()); TemplateMeshComponentInstance->RightEyeComponent->GetDynamicMesh()->SetMesh(*Face->TemplateMeshComponent->RightEyeComponent->GetMesh()); TemplateMeshComponentInstance->SetEyeMeshesVisibility(Face->TemplateMeshComponent->bShowEyes); TemplateMeshComponentInstance->SetTeethMeshVisibility(Face->TemplateMeshComponent->bShowTeethMesh); TemplateMeshComponentInstance->UpdateBounds(); };
100         Вызывает UpdateTemplateMeshInstance()
104         Вызывает Face->TemplateMeshComponent->OnTemplateMeshChanged.AddWeakLambda(TemplateMeshComponentInstance, UpdateTemplateMeshInstance)
107       Вызывает Children.Add(TemplateMeshNode)
111     Если (Face->RigComponent != nullptr && Face->RigComponent->GetSkeletalMeshAsset() != nullptr && Face->RigComponent->GetSkeletalMeshAsset()->GetSkeleton() != nullptr)
113       Вызывает Children.Add(MakeShared<FIdentityTreeNode>(Face, InIdentityActor, GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityFace, RigComponent), Face->RigComponent, EIdentityTreeNodeIdentifier::SkeletalMesh))
```

<a id="sym-481696"></a>

## FIdentityTreeNode::FIdentityTreeNode::__anon8bdbf2450102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 83 · function

```
FIdentityTreeNode::FIdentityTreeNode::__anon8bdbf2450102
```

Лямбда AST · строки 83–98

```
82 Захват лямбды — [Face, TemplateMeshComponentInstance]
84 Вызывает check(Face)
85 Вызывает check(Face->TemplateMeshComponent)
86 Вызывает check(TemplateMeshComponentInstance)
90 Вызывает TemplateMeshComponentInstance->HeadMeshComponent->GetDynamicMesh()->SetMesh(*Face->TemplateMeshComponent->HeadMeshComponent->GetMesh())
91 Вызывает TemplateMeshComponentInstance->TeethMeshComponent->GetDynamicMesh()->SetMesh(*Face->TemplateMeshComponent->TeethMeshComponent->GetMesh())
92 Вызывает TemplateMeshComponentInstance->LeftEyeComponent->GetDynamicMesh()->SetMesh(*Face->TemplateMeshComponent->LeftEyeComponent->GetMesh())
93 Вызывает TemplateMeshComponentInstance->RightEyeComponent->GetDynamicMesh()->SetMesh(*Face->TemplateMeshComponent->RightEyeComponent->GetMesh())
94 Вызывает TemplateMeshComponentInstance->SetEyeMeshesVisibility(Face->TemplateMeshComponent->bShowEyes)
95 Вызывает TemplateMeshComponentInstance->SetTeethMeshVisibility(Face->TemplateMeshComponent->bShowTeethMesh)
97 Вызывает TemplateMeshComponentInstance->UpdateBounds()
```

<a id="sym-481697"></a>

## FIdentityTreeNode::FIdentityTreeNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 119 · function

```
FIdentityTreeNode::FIdentityTreeNode(UMetaHumanIdentityPose * InIdentityPose,AActor * InIdentityActor)
```

AST · строки 119–125

```
120 Инициализирует — : IdentityPose{ InIdentityPose } , PreviewSceneComponent{ Cast<UPrimitiveComponent>(InIdentityPose->CaptureDataSceneComponent) } // TODO: Evaluate the impact of changing the type of the component stored in the pose , TreeNodeIdentifier{ GetTreeNodeIdentifierForPose(InIdentityPose->PoseType) }
124 Вызывает SetupPreviewSceneComponentInstance(InIdentityActor)
```

<a id="sym-481698"></a>

## FIdentityTreeNode::FIdentityTreeNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 127 · function

```
FIdentityTreeNode::FIdentityTreeNode(UMetaHumanIdentity * InIdentity,AActor * InIdentityActor)
```

AST · строки 127–138

```
128 Инициализирует — : Identity{ InIdentity } , TreeNodeIdentifier{ EIdentityTreeNodeIdentifier::IdentityRoot }
131 Вызывает Children.Reserve(InIdentity->Parts.Num())
134 Перебор — for (UMetaHumanIdentityPart* Part : InIdentity->Parts)
136   Вызывает Children.Add(MakeShared<FIdentityTreeNode>(Part, InIdentityActor))
```

<a id="sym-481699"></a>

## FIdentityTreeNode::FIdentityTreeNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 140 · function

```
FIdentityTreeNode::FIdentityTreeNode(EIdentityTreeNodeIdentifier InIdentifier)
```

AST · строки 140–143

```
141 Инициализирует — : TreeNodeIdentifier{ InIdentifier }
142 Пустое тело функции.
```

<a id="sym-481700"></a>

## FIdentityTreeNode::GetTreeNodeIdentifierForPart

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 145 · function

```
EIdentityTreeNodeIdentifier FIdentityTreeNode::GetTreeNodeIdentifierForPart(UMetaHumanIdentityPart * InIdentityPart)
```

AST · строки 145–161

```
147 Если (InIdentityPart != nullptr)
149   Если (InIdentityPart->IsA<UMetaHumanIdentityFace>())
151     Возвращает EIdentityTreeNodeIdentifier::FaceNode
154   Если (InIdentityPart->IsA<UMetaHumanIdentityBody>())
156     Возвращает EIdentityTreeNodeIdentifier::BodyNode
160 Возвращает EIdentityTreeNodeIdentifier::None
```

<a id="sym-481701"></a>

## FIdentityTreeNode::GetTreeNodeIdentifierForPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 163 · function

```
EIdentityTreeNodeIdentifier FIdentityTreeNode::GetTreeNodeIdentifierForPose(const EIdentityPoseType InPoseType)
```

AST · строки 163–180

```
165 Объявляет — EIdentityTreeNodeIdentifier NodeIdentifier = EIdentityTreeNodeIdentifier::None;
167 Выбор ветви — switch (InPoseType)
169   Ветка EIdentityPoseType::Neutral
170     Записывает в NodeIdentifier значение EIdentityTreeNodeIdentifier::FaceNeutralPose
171     Выходит из ближайшего цикла или switch — break;
172   Ветка EIdentityPoseType::Teeth
173     Записывает в NodeIdentifier значение EIdentityTreeNodeIdentifier::FaceTeethPose
174     Выходит из ближайшего цикла или switch — break;
175   Ветка default
176     Записывает в NodeIdentifier значение EIdentityTreeNodeIdentifier::None
179 Возвращает NodeIdentifier
```

<a id="sym-481702"></a>

## FIdentityTreeNode::SetupPreviewSceneComponentInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 182 · function

```
void FIdentityTreeNode::SetupPreviewSceneComponentInstance(AActor * InIdentityActor)
```

AST · строки 182–209

```
184 Если (PreviewSceneComponent.IsValid())
188   Записывает в PreviewSceneComponentInstance значение DuplicateObject<UPrimitiveComponent>(PreviewSceneComponent.Get(), InIdentityActor)
189   Вызывает check(PreviewSceneComponentInstance.IsValid())
190   Вызывает PreviewSceneComponentInstance->SetFlags(RF_Transient)
195   Вызывает PreviewSceneComponentInstance->UpdateComponentToWorld()
197   Вызывает InIdentityActor->AddOwnedComponent(PreviewSceneComponentInstance.Get())
201   Вызывает PreviewSceneComponent->TransformUpdated.AddLambda([this](USceneComponent* InRootComponent, EUpdateTransformFlags, ETeleportType) { if (PreviewSceneComponent.IsValid() && PreviewSceneComponentInstance.IsValid() && PreviewSceneComponent == InRootComponent) { PreviewSceneComponentInstance->SetWorldTransform(PreviewSceneComponent->GetComponentTransform()); } })
```

<a id="sym-481703"></a>

## FIdentityTreeNode::SetupPreviewSceneComponentInstance::__anon8bdbf2450202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 202 · function

```
FIdentityTreeNode::SetupPreviewSceneComponentInstance::__anon8bdbf2450202(USceneComponent* InRootComponent, EUpdateTransformFlags, ETeleportType)
```

Лямбда AST · строки 202–207

```
201 Захват лямбды — [this]
203 Если (PreviewSceneComponent.IsValid() && PreviewSceneComponentInstance.IsValid() && PreviewSceneComponent == InRootComponent)
205   Вызывает PreviewSceneComponentInstance->SetWorldTransform(PreviewSceneComponent->GetComponentTransform())
```

<a id="sym-481704"></a>

## FIdentityTreeNode::UpdateSceneComponentInstanceProperty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 211 · function

```
void FIdentityTreeNode::UpdateSceneComponentInstanceProperty(FProperty * InProperty)
```

AST · строки 211–241

```
213 Если (InProperty != nullptr && PreviewSceneComponent.IsValid() && PreviewSceneComponentInstance.IsValid())
215   Если (PreviewSceneComponentInstance->GetClass()->HasProperty(InProperty) && PreviewSceneComponent->GetClass()->HasProperty(InProperty))
217     Вызывает InProperty->CopyCompleteValue_InContainer(PreviewSceneComponentInstance.Get(), PreviewSceneComponent.Get())
220     Объявляет — FPropertyChangedEvent PropertyChangeEvent{ InProperty };
221     Вызывает PreviewSceneComponentInstance->PostEditChangeProperty(PropertyChangeEvent)
225     Вызывает PreviewSceneComponentInstance->ReregisterComponent()
230     Вызывает PreviewSceneComponent->UpdateComponentToWorld()
231     Вызывает PreviewSceneComponentInstance->UpdateComponentToWorld()
234     Вызывает PreviewSceneComponentInstance->MarkRenderStateDirty()
236   Иначе
238     Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "UpdateSceneComponentInstanceProperty called with a property named '%ls' that doesn't exist in class %ls", *InProperty->GetFName().ToString(), *PreviewSceneComponent->GetClass()->GetName())
```

<a id="sym-481705"></a>

## FIdentityTreeNode::CanDelete

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 243 · function

```
bool FIdentityTreeNode::CanDelete() const
```

AST · строки 243–267

```
246 Если (Identity.IsValid())
248   Возвращает false
251 Если (IdentityPart.IsValid())
254   Если (IdentityPartPropertyName.IsNone())
256     Возвращает true
261 Если (IdentityPose.IsValid())
263   Возвращает true
266 Возвращает false
```

<a id="sym-481706"></a>

## FIdentityTreeNode::GetDisplayText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 269 · function

```
FText FIdentityTreeNode::GetDisplayText() const
```

AST · строки 269–299

```
271 Если (Identity.IsValid())
273   Возвращает FText::FromString(Identity->GetName())
276 Иначе
276   Если (IdentityPart.IsValid())
278     Если (!IdentityPartPropertyName.IsNone())
280       Возвращает GetObjectProperty()->GetDisplayNameText()
282     Иначе
284       Возвращает IdentityPart->GetPartName()
288   Иначе
288     Если (IdentityPose.IsValid())
290       Возвращает IdentityPose->PoseName
293     Иначе
293       Если (TreeNodeIdentifier == EIdentityTreeNodeIdentifier::FacePoseList)
295         Возвращает FText::FromString("Poses")
298 Возвращает LOCTEXT("InvalidNodeName", "<Invalid Node>")
```

<a id="sym-481707"></a>

## FIdentityTreeNode::GetDisplayIconBrush

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 301 · function

```
const FSlateBrush * FIdentityTreeNode::GetDisplayIconBrush() const
```

AST · строки 301–325

```
303 Объявляет — FMetaHumanIdentityStyle& Style = FMetaHumanIdentityStyle::Get();
305 Если (Identity.IsValid())
307   Возвращает Style.GetBrush("Identity.Root")
310 Если (IdentityPart.IsValid())
312   Возвращает IdentityPart->GetPartIcon(IdentityPartPropertyName).GetIcon()
315 Если (IdentityPose.IsValid())
317   Возвращает IdentityPose->GetPoseIcon().GetIcon()
319 Иначе
319   Если (TreeNodeIdentifier == EIdentityTreeNodeIdentifier::FacePoseList)
321     Возвращает Style.GetBrush("Identity.Face.Poses")
324 Возвращает nullptr
```

<a id="sym-481708"></a>

## FIdentityTreeNode::GetTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 327 · function

```
FText FIdentityTreeNode::GetTooltip() const
```

AST · строки 327–357

```
329 Если (Identity.IsValid())
331   Возвращает LOCTEXT("IdentityTreeRootTooltip", "Identity\nHolds all the parts needed for creating a MetaHuman Identity from Capture Data.")
334 Если (IdentityPart.IsValid())
336   Возвращает IdentityPart->GetPartTooltip(IdentityPartPropertyName)
339 Если (IdentityPose.IsValid())
341   Если (!IdentityPose->IsCaptureDataValid())
343     Возвращает FText::Format(LOCTEXT("IdentityTreePoseNoCapturedata", "{0}\n\nUse Details panel to set Capture Data for the pose"), IdentityPose->GetPoseTooltip())
345   Иначе
347     Возвращает IdentityPose->GetPoseTooltip()
351 Иначе
351   Если (TreeNodeIdentifier == EIdentityTreeNodeIdentifier::FacePoseList)
353     Возвращает LOCTEXT("IdentityTreePosesTooltip", "Poses\nContains Poses with Capture Data for individual facial expressions\nneeded to create a Template Mesh resembling a person\nrepresented in the data.")
356 Возвращает LOCTEXT("IdentityGenericNodeTooltip", "Identity Node")
```

<a id="sym-481709"></a>

## FIdentityTreeNode::GetObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 359 · function

```
UObject * FIdentityTreeNode::GetObject() const
```

AST · строки 359–392

```
361 Если (Identity.IsValid())
363   Возвращает Identity.Get()
366 Если (IdentityPart.IsValid())
368   Если (!IdentityPartPropertyName.IsNone())
370     Если (PreviewSceneComponent.IsValid())
372       Возвращает PreviewSceneComponent.Get()
374     Иначе
377       Возвращает GetObjectProperty()->GetObjectPropertyValue_InContainer(IdentityPart.Get())
380   Иначе
382     Возвращает IdentityPart.Get()
386 Если (IdentityPose.IsValid())
388   Возвращает IdentityPose.Get()
391 Возвращает nullptr
```

<a id="sym-481710"></a>

## FIdentityTreeNode::GetObjectProperty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 394 · function

```
FObjectProperty * FIdentityTreeNode::GetObjectProperty() const
```

AST · строки 394–402

```
396 Если (IdentityPart.IsValid() && !IdentityPartPropertyName.IsNone())
398   Возвращает FindFProperty<FObjectProperty>(IdentityPart->GetClass(), *IdentityPartPropertyName.ToString())
401 Возвращает nullptr
```

<a id="sym-481711"></a>

## SMetaHumanIdentityPartsEditor::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 407 · function

```
void SMetaHumanIdentityPartsEditor::Construct(const FArguments & InArgs)
```

AST · строки 407–482

```
409 Вызывает check(InArgs._Identity)
410 Вызывает check(InArgs._ViewportClient)
412 Записывает в OnIdentityPartAddedDelegate значение InArgs._OnIdentityPartAdded
413 Записывает в OnIdentityPartRemovedDelegate значение InArgs._OnIdentityPartRemoved
414 Записывает в OnIdentityPoseAddedDelegate значение InArgs._OnIdentityPoseAdded
415 Записывает в OnIdentityPoseRemovedDelegate значение InArgs._OnIdentityPoseRemoved
416 Записывает в OnIdentityTreeSelectionChangedDelegate значение InArgs._OnIdentityTreeSelectionChanged
417 Записывает в OnCaptureSourceSelectionChangedDelegate значение InArgs._OnCaptureSourceSelectionChanged
419 Записывает в IdentityPtr значение InArgs._Identity
420 Записывает в ViewportClient значение InArgs._ViewportClient
422 Вызывает ViewportClient->OnGetAllPrimitiveComponentsDelegate.BindSP(this, &SMetaHumanIdentityPartsEditor::GetAllPrimitiveComponents)
423 Вызывает ViewportClient->OnGetPrimitiveComponentInstanceDelegate.BindSP(this, &SMetaHumanIdentityPartsEditor::GetPrimitiveComponent, true)
424 Вызывает ViewportClient->OnGetSelectedPrimitivesComponentsDelegate.BindSP(this, &SMetaHumanIdentityPartsEditor::GetSelectedComponents)
425 Вызывает ViewportClient->OnPrimitiveComponentClickedDelegate.BindSP(this, &SMetaHumanIdentityPartsEditor::HandleSceneComponentClicked)
426 Вызывает ViewportClient->OnGetSelectedPoseTypeDelegate.BindSP(this, &SMetaHumanIdentityPartsEditor::GetSelectedPoseType)
428 Записывает в IdentityPreviewActorInstance значение InArgs._PreviewActor
429 Вызывает check(IdentityPreviewActorInstance.IsValid())
431 Вызывает BindCommands()
433 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() [ SNew(SMetaHumanIdentityPartsClassCombo) .Identity(IdentityPtr) .OnIdentityPartClassSelected(this, &SMetaHumanIdentityPartsEditor::HandleAddIdentityPartOfClass) .OnIdentityPoseClassSelected(this, &SMetaHumanIdentityPartsEditor::HandleAddIdentityPoseOfClass) .OnIsIdentityPartClassEnabled(this, &SMetaHumanIdentityPartsEditor::CanAddIdentityPartOfClass) .OnIsIdentityPoseClassEnabled(this, &SMetaHumanIdentityPartsEditor::CanAddIdentityPoseOfClass) ] + SHorizontalBox::Slot() .Padding(6.0f) [ SNew(SSearchBox) .OnTextChanged(this, &SMetaHumanIdentityPartsEditor::HandleIdentityFilterTextChanged) ] ] + SVerticalBox::Slot() [ SAssignNew(IdentityTreeWidget, STreeView<TSharedRef<FIdentityTreeNode>>) .SelectionMode(ESelectionMode::Single) .TreeItemsSource(&RootNodes) .AllowInvisibleItemSelection(false) .OnGenerateRow(this, &SMetaHumanIdentityPartsEditor::HandleIdentityTreeGenerateRow) .OnGetChildren(this, &SMetaHumanIdentityPartsEditor::HandleIdentityTreeGetChildren) .OnSelectionChanged(this, &SMetaHumanIdentityPartsEditor::HandleIdentityTreeSelectionChanged) .OnSetExpansionRecursive(this, &SMetaHumanIdentityPartsEditor::HandleIdentityTreeExpansionRecursive) .OnContextMenuOpening(this, &SMetaHumanIdentityPartsEditor::HandleIdentityTreeContextMenu) .HighlightParentNodesForSelection(true) ] ]
475 Записывает в CurrentPoseForViewport значение EIdentityPoseType::Neutral
478 Вызывает RefreshIdentityTree()
481 Вызывает AddAllPreviewSceneComponentInstances(GetIdentityRootNode())
```

<a id="sym-481712"></a>

## SMetaHumanIdentityPartsEditor::~SMetaHumanIdentityPartsEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 484 · prototype

```
SMetaHumanIdentityPartsEditor::~SMetaHumanIdentityPartsEditor()
```

Явное объявление · строки 484–484

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-481713"></a>

## SMetaHumanIdentityPartsEditor::AddPartsFromAsset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 486 · function

```
void SMetaHumanIdentityPartsEditor::AddPartsFromAsset(UObject * InAsset,bool bInIsInputConformed)
```

AST · строки 486–612

```
488 Если (InAsset != nullptr)
491   Если (bInIsInputConformed)
493     Объявляет — ETargetTemplateCompatibility Compatibility = UMetaHumanIdentityFace::CheckTargetTemplateMesh(InAsset);
494     Если (ETargetTemplateCompatibility::PotentialDegenerateTriangles == Compatibility)
496       Объявляет — FSuppressableWarningDialog::FSetupInfo Info( LOCTEXT("DegenerateTrianglesHintMessage", "The mesh contains potential degenerate (zero-area) triangles which may cause autorig to fail."), LOCTEXT("DegenerateTrianglesHintTitle", "Add Components From Conformed Mesh Warning"), TEXT("SuppressDegenerateTrianglesHint"));
500       Записывает в Info.ConfirmText значение FDialogButtonTexts::Get().Ok
502       Объявляет — FSuppressableWarningDialog DegenerateTrianglesDialog{ Info };
503       Вызывает DegenerateTrianglesDialog.ShowModal()
505     Иначе
505       Если (ETargetTemplateCompatibility::Valid != Compatibility)
507         Объявляет — const FText Title = LOCTEXT("FailedToConformMessageTitle", "Add Components From Conformed Mesh Error");
508         Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("FailedToConformMessage", "Failed to add already conformed mesh. The mesh must be compatible with MetaHuman topology for this operation. Reason: {0}"), FText::FromString(UMetaHumanIdentityFace::TargetTemplateCompatibilityAsString(Compatibility))), Title)
512         Завершает вызов без значения
516   Объявляет — UCaptureData* CaptureData = nullptr;
517   Если (InAsset->IsA<UStaticMesh>() || InAsset->IsA<USkeletalMesh>())
519     Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools")).Get();
521     Объявляет — const FString NewCaptureDataOuterPackagePath = FPackageName::GetLongPackagePath(GetIdentity()->GetOutermost()->GetName());
522     Объявляет — const FString NewCaptureDataProposedPath = NewCaptureDataOuterPackagePath + TEXT("/") + InAsset->GetName();
523     Объявляет — FString NewCaptureUniqueAssetName;
524     Объявляет — FString Ignored;
525     Вызывает AssetTools.CreateUniqueAssetName(NewCaptureDataProposedPath, TEXT("_CaptureData"), Ignored, NewCaptureUniqueAssetName)
527     Если (UMeshCaptureData* MeshCaptureData = Cast<UMeshCaptureData>(AssetTools.CreateAsset(NewCaptureUniqueAssetName, NewCaptureDataOuterPackagePath, UMeshCaptureData::StaticClass(), nullptr)))
529       Вызывает MeshCaptureData->Modify()
530       Записывает в MeshCaptureData->TargetMesh значение InAsset
532       Записывает в CaptureData значение MeshCaptureData
534     Иначе
536       Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Unable to create a CaptureData from mesh of type '%ls'. It should be either a Static or Skeletal mesh", *InAsset->GetClass()->GetName())
539   Иначе
539     Если (InAsset->IsA<UFootageCaptureData>())
541       Объявляет — UFootageCaptureData* FootageCaptureData = CastChecked<UFootageCaptureData>(InAsset);
542       Объявляет — UFootageCaptureData::FVerifyResult VerifyResult = FootageCaptureData->VerifyData(ECaptureDataInitializedCheck::Full);
544       Если (VerifyResult.HasValue())
546         Записывает в CaptureData значение FootageCaptureData
548       Иначе
550         Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Unable to create a Face component from an asset '%ls'. Reason: %ls", *InAsset->GetPathName(), *VerifyResult.GetError())
551         Завершает вызов без значения
555   Если (CaptureData)
557     Объявляет — FScopedTransaction Transaction(LOCTEXT("AddFaceFromStaticMesh", "Add MetaHuman Identity Face from Static Mesh"));
559     Вызывает HandleAddIdentityPartOfClass(UMetaHumanIdentityFace::StaticClass())
560     Объявляет — UMetaHumanIdentityFace* FacePart = GetIdentity()->FindPartOfClass<UMetaHumanIdentityFace>();
562     Вызывает HandleAddIdentityPoseOfClass(UMetaHumanIdentityPose::StaticClass(), EIdentityPoseType::Neutral)
563     Объявляет — UMetaHumanIdentityPose* NeutralPose = FacePart->FindPoseByType(EIdentityPoseType::Neutral);
564     Вызывает NeutralPose->SetCaptureData(CaptureData)
567     Записывает в NeutralPose->bFitEyes значение CaptureData->IsA<UFootageCaptureData>()
569     Если (bInIsInputConformed)
571       Объявляет — UMetaHumanIdentity* Identity = GetIdentity();
572       Вызывает Identity->Modify()
574       Объявляет — const EIdentityErrorCode Conformed = FacePart->Conform(EConformType::Copy);
575       Если (Conformed != EIdentityErrorCode::None)
577         Объявляет — const bool bIsError = UMetaHumanIdentity::HandleError(Conformed);
578         Если (bIsError)
580           Завершает вызов без значения
584       Если (FacePart->bIsConformed)
586         Если (TSharedPtr<FIdentityTreeNode> FoundNode = FindIdentityNodeByComponentId(EIdentityTreeNodeIdentifier::TemplateMesh, GetIdentityRootNode()))
588           Если (UDynamicMeshComponent* TemplateMeshComponent = Cast<UDynamicMeshComponent>(FoundNode->PreviewSceneComponent))
591             Вызывает TemplateMeshComponent->NotifyMeshUpdated()
597     Объявляет — TSharedPtr<FIdentityTreeNode> FaceNeutralPoseNode = FindIdentityNodeByComponentId(EIdentityTreeNodeIdentifier::FaceNeutralPose, GetIdentityRootNode());
599     Вызывает UpdateSceneComponentVisiblity()
600     Вызывает SelectAndExpandIdentityTreeNode(FaceNeutralPoseNode.ToSharedRef())
601     Вызывает HandleFocusToSelection()
603   Иначе
605     Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Unable to create a Face from asset of type '%ls'. It should be either a Static, Skeletal mesh or a Footage Capture Data", *InAsset->GetClass()->GetName())
608 Иначе
610   Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Error creating Components from asset. Asset is not valid")
```

<a id="sym-481714"></a>

## SMetaHumanIdentityPartsEditor::GetSceneComponentOfType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 614 · function

```
UPrimitiveComponent * SMetaHumanIdentityPartsEditor::GetSceneComponentOfType(EIdentityTreeNodeIdentifier InComponentIdentifier,bool bInInstance) const
```

AST · строки 614–622

```
616 Если (TSharedPtr<FIdentityTreeNode> FoundNode = FindIdentityNodeByComponentId(InComponentIdentifier, GetIdentityRootNode()))
618   Возвращает bInInstance ? FoundNode->PreviewSceneComponentInstance.Get() : FoundNode->PreviewSceneComponent.Get()
621 Возвращает nullptr
```

<a id="sym-481715"></a>

## SMetaHumanIdentityPartsEditor::GetPrimitiveComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 624 · function

```
UPrimitiveComponent * SMetaHumanIdentityPartsEditor::GetPrimitiveComponent(UPrimitiveComponent * InComponent,bool bInInstance) const
```

AST · строки 624–632

```
626 Если (TSharedPtr<FIdentityTreeNode> FoundNode = FindIdentityTreeNode(InComponent, GetIdentityRootNode()))
628   Возвращает bInInstance ? FoundNode->PreviewSceneComponentInstance.Get() : FoundNode->PreviewSceneComponent.Get()
631 Возвращает nullptr
```

<a id="sym-481716"></a>

## SMetaHumanIdentityPartsEditor::GetAllPrimitiveComponents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 634 · function

```
TArray<UPrimitiveComponent * > SMetaHumanIdentityPartsEditor::GetAllPrimitiveComponents() const
```

AST · строки 634–643

```
636 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
637 Объявляет — constexpr bool bOnlyVisible = false;
638 Объявляет — constexpr bool bInstance = false;
640 Вызывает FindAllPreviewSceneComponents(GetIdentityRootNode(), PrimitiveComponents, bInstance, bOnlyVisible)
642 Возвращает PrimitiveComponents
```

<a id="sym-481717"></a>

## SMetaHumanIdentityPartsEditor::GetSelectedComponents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 645 · function

```
TArray<UPrimitiveComponent * > SMetaHumanIdentityPartsEditor::GetSelectedComponents() const
```

AST · строки 645–659

```
647 Объявляет — TArray<UPrimitiveComponent*> Components;
649 Объявляет — const TArray<TSharedRef<FIdentityTreeNode>> SelectedTreeItems = IdentityTreeWidget->GetSelectedItems();
651 Если (!SelectedTreeItems.IsEmpty())
653   Объявляет — const bool bInstances = false;
654   Объявляет — const bool bOnlyVisible = false;
655   Вызывает FindAllPreviewSceneComponents(SelectedTreeItems[0], Components, bInstances, bOnlyVisible)
658 Возвращает Components
```

<a id="sym-481718"></a>

## SMetaHumanIdentityPartsEditor::GetSelectedPoseType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 661 · function

```
EIdentityPoseType SMetaHumanIdentityPartsEditor::GetSelectedPoseType() const
```

AST · строки 661–664

```
663 Возвращает CurrentPoseForViewport
```

<a id="sym-481719"></a>

## SMetaHumanIdentityPartsEditor::SelectNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 666 · function

```
void SMetaHumanIdentityPartsEditor::SelectNode(EIdentityTreeNodeIdentifier InNodeIdentifier)
```

AST · строки 666–676

```
668 Если (TSharedPtr<FIdentityTreeNode> Node = FindIdentityNodeByComponentId(InNodeIdentifier, GetIdentityRootNode()))
670   Вызывает SelectAndExpandIdentityTreeNode(Node.ToSharedRef())
672 Иначе
674   Вызывает SelectAndExpandIdentityTreeNode(GetIdentityRootNode())
```

<a id="sym-481720"></a>

## SMetaHumanIdentityPartsEditor::UpdateCurrentPoseForViewportSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 678 · function

```
void SMetaHumanIdentityPartsEditor::UpdateCurrentPoseForViewportSelection()
```

AST · строки 678–696

```
680 Объявляет — const TArray<TSharedRef<FIdentityTreeNode>> SelectedTreeItems = IdentityTreeWidget->GetSelectedItems();
682 Если (!SelectedTreeItems.IsEmpty())
684   Объявляет — const TSharedRef<FIdentityTreeNode> SelectedNode = SelectedTreeItems[0];
685   Объявляет — EIdentityTreeNodeIdentifier NodeIdentifier = SelectedNode->TreeNodeIdentifier;
687   Если (NodeIdentifier == EIdentityTreeNodeIdentifier::FaceNeutralPose)
689     Записывает в CurrentPoseForViewport значение EIdentityPoseType::Neutral
691   Иначе
691     Если (NodeIdentifier == EIdentityTreeNodeIdentifier::FaceTeethPose)
693       Записывает в CurrentPoseForViewport значение EIdentityPoseType::Teeth
```

<a id="sym-481721"></a>

## SMetaHumanIdentityPartsEditor::UpdateViewportSelectionOutlines

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 698 · function

```
void SMetaHumanIdentityPartsEditor::UpdateViewportSelectionOutlines(bool bShowSelectionOutlines)
```

AST · строки 698–736

```
700 Объявляет — TArray<UPrimitiveComponent*> SelectedComponentInstances;
701 Объявляет — bool bDeselectAll = true;
703 Объявляет — const TArray<TSharedRef<FIdentityTreeNode>> SelectedTreeItems = IdentityTreeWidget->GetSelectedItems();
705 Если (!SelectedTreeItems.IsEmpty())
707   Объявляет — const TSharedRef<FIdentityTreeNode> SelectedNode = SelectedTreeItems[0];
709   Объявляет — const bool bInstances = true;
710   Объявляет — const bool bOnlyVisible = true;
711   Вызывает FindAllPreviewSceneComponents(SelectedNode, SelectedComponentInstances, bInstances, bOnlyVisible)
713   Записывает в bDeselectAll значение SelectedComponentInstances.IsEmpty() || !bShowSelectionOutlines
716 Если (ViewportClient.IsValid())
718   Вызывает ViewportClient->Invalidate()
721 Если (IdentityPreviewActorInstance != nullptr)
723   Объявляет — TArray<UActorComponent*> AllComponents;
724   Вызывает IdentityPreviewActorInstance->GetComponents(UPrimitiveComponent::StaticClass(), AllComponents)
726   Перебор — for (UActorComponent* PreviewComponent : AllComponents)
728     Если (UPrimitiveComponent* PrimitivePreviewComponent = Cast<UPrimitiveComponent>(PreviewComponent))
730       Объявляет — const bool bSelect = !bDeselectAll && SelectedComponentInstances.Contains(PrimitivePreviewComponent);
731       Вызывает PrimitivePreviewComponent->SelectionOverrideDelegate.BindLambda([bSelect](const UPrimitiveComponent*) { return bSelect; })
732       Вызывает PrimitivePreviewComponent->PushSelectionToProxy()
```

<a id="sym-481722"></a>

## SMetaHumanIdentityPartsEditor::UpdateViewportSelectionOutlines::__anon8bdbf2450302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 731 · function

```
SMetaHumanIdentityPartsEditor::UpdateViewportSelectionOutlines::__anon8bdbf2450302(const UPrimitiveComponent*)
```

Лямбда AST · строки 731–731

```
731 Захват лямбды — [bSelect]
731 Возвращает bSelect
```

<a id="sym-481723"></a>

## SMetaHumanIdentityPartsEditor::NotifyPostChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 738 · function

```
void SMetaHumanIdentityPartsEditor::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 738–762

```
740 Если (InPropertyThatChanged != nullptr)
742   Объявляет — const TArray<TSharedRef<FIdentityTreeNode>> SelectedTreeItems = IdentityTreeWidget->GetSelectedItems();
743   Если (SelectedTreeItems.Num() == 1)
745     Объявляет — TSharedRef<FIdentityTreeNode> SelectedItem = SelectedTreeItems[0];
746     Если (SelectedItem->PreviewSceneComponent.IsValid() && SelectedItem->PreviewSceneComponentInstance.IsValid())
748       Если (InPropertyChangedEvent.MemberProperty != nullptr && SelectedItem->PreviewSceneComponent->GetClass()->HasProperty(InPropertyChangedEvent.MemberProperty) && SelectedItem->PreviewSceneComponentInstance->GetClass()->HasProperty(InPropertyChangedEvent.MemberProperty))
752         Вызывает SelectedItem->UpdateSceneComponentInstanceProperty(InPropertyChangedEvent.MemberProperty)
754       Иначе
754         Если (SelectedItem->PreviewSceneComponent->GetClass()->HasProperty(InPropertyThatChanged) && SelectedItem->PreviewSceneComponentInstance->GetClass()->HasProperty(InPropertyThatChanged))
757           Вызывает SelectedItem->UpdateSceneComponentInstanceProperty(InPropertyThatChanged)
```

<a id="sym-481724"></a>

## SMetaHumanIdentityPartsEditor::OnKeyDown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 764 · function

```
FReply SMetaHumanIdentityPartsEditor::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 764–773

```
767 Если (CommandList->ProcessCommandBindings(InKeyEvent))
769   Возвращает FReply::Handled()
772 Возвращает FReply::Unhandled()
```

<a id="sym-481725"></a>

## SMetaHumanIdentityPartsEditor::BindCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 775 · function

```
void SMetaHumanIdentityPartsEditor::BindCommands()
```

AST · строки 775–786

```
777 Записывает в CommandList значение MakeShared<FUICommandList>()
779 Вызывает CommandList->MapAction(FGenericCommands::Get().Delete, FUIAction(FExecuteAction::CreateSP(this, &SMetaHumanIdentityPartsEditor::HandleIdentityTreeDeleteSelectedNode), FCanExecuteAction::CreateSP(this, &SMetaHumanIdentityPartsEditor::CanDeleteSelectedIdentityTreeNode)))
783 Вызывает CommandList->MapAction(FEditorViewportCommands::Get().FocusViewportToSelection, FUIAction(FExecuteAction::CreateSP(this, &SMetaHumanIdentityPartsEditor::HandleFocusToSelection), FCanExecuteAction::CreateSP(this, &SMetaHumanIdentityPartsEditor::CanFocusToSelection)))
```

<a id="sym-481726"></a>

## SMetaHumanIdentityPartsEditor::FindAllPreviewSceneComponents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 788 · function

```
void SMetaHumanIdentityPartsEditor::FindAllPreviewSceneComponents(const TSharedRef<FIdentityTreeNode> & InNode,TArray<UPrimitiveComponent * > & OutPreviewComponents,bool bInInstances,bool bInOnlyVisible) const
```

AST · строки 788–809

```
790 Если ((InNode->PreviewSceneComponent.IsValid() && !bInInstances) || (InNode->PreviewSceneComponentInstance.IsValid() && bInInstances))
793   Объявляет — UPrimitiveComponent* Component = bInInstances ? InNode->PreviewSceneComponentInstance.Get() : InNode->PreviewSceneComponent.Get();
795   Если (bInOnlyVisible && Component->IsVisible())
797     Вызывает OutPreviewComponents.Add(Component)
799   Иначе
799     Если (!bInOnlyVisible)
801       Вызывает OutPreviewComponents.Add(Component)
805 Перебор — for (const TSharedRef<FIdentityTreeNode>& ChildNode : InNode->Children)
807   Вызывает FindAllPreviewSceneComponents(ChildNode, OutPreviewComponents, bInInstances, bInOnlyVisible)
```

<a id="sym-481727"></a>

## SMetaHumanIdentityPartsEditor::AddAllPreviewSceneComponentInstances

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 811 · function

```
void SMetaHumanIdentityPartsEditor::AddAllPreviewSceneComponentInstances(const TSharedRef<FIdentityTreeNode> & InNode)
```

AST · строки 811–830

```
813 Объявляет — const bool bInstances = true;
814 Объявляет — const bool bOnlyVisible = false;
815 Объявляет — TArray<UPrimitiveComponent*> SceneComponents;
816 Вызывает FindAllPreviewSceneComponents(InNode, SceneComponents, bInstances, bOnlyVisible)
818 Перебор — for (UPrimitiveComponent* SceneComponent : SceneComponents)
820   Вызывает SceneComponent->RegisterComponent()
822   Если (UMetaHumanFootageComponent* FootageSceneComponent = Cast<UMetaHumanFootageComponent>(SceneComponent))
824     Перебор — for (UPrimitiveComponent* FootagePlaneComponent : FootageSceneComponent->GetFootagePlaneComponents())
826       Вызывает FootagePlaneComponent->RegisterComponent()
```

<a id="sym-481728"></a>

## SMetaHumanIdentityPartsEditor::RemoveAllPreviewSceneComponents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 832 · function

```
void SMetaHumanIdentityPartsEditor::RemoveAllPreviewSceneComponents(const TSharedRef<FIdentityTreeNode> & InNode)
```

AST · строки 832–851

```
834 Объявляет — const bool bInstances = true;
835 Объявляет — const bool bOnlyVisible = false;
836 Объявляет — TArray<UPrimitiveComponent*> SceneComponents;
837 Вызывает FindAllPreviewSceneComponents(InNode, SceneComponents, bInstances, bOnlyVisible)
839 Перебор — for (UPrimitiveComponent* SceneComponent : SceneComponents)
841   Вызывает SceneComponent->UnregisterComponent()
843   Если (UMetaHumanFootageComponent* FootageComponent = Cast<UMetaHumanFootageComponent>(SceneComponent))
845     Перебор — for (UStaticMeshComponent* FootagePlane : FootageComponent->GetFootagePlaneComponents())
847       Вызывает FootagePlane->UnregisterComponent()
```

<a id="sym-481729"></a>

## SMetaHumanIdentityPartsEditor::RefreshWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 853 · function

```
void SMetaHumanIdentityPartsEditor::RefreshWidget()
```

AST · строки 853–870

```
855 Если (IsIdentityTreeValid())
857   Вызывает RemoveAllPreviewSceneComponents(GetIdentityRootNode())
861 Вызывает RefreshIdentityTree()
864 Вызывает AddAllPreviewSceneComponentInstances(GetIdentityRootNode())
866 Если (IdentityPreviewActorInstance != nullptr)
868   Вызывает IdentityPreviewActorInstance->MarkComponentsRenderStateDirty()
```

<a id="sym-481730"></a>

## SMetaHumanIdentityPartsEditor::RefreshIdentityTree

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 872 · function

```
void SMetaHumanIdentityPartsEditor::RefreshIdentityTree()
```

AST · строки 872–893

```
874 Объявляет — UMetaHumanIdentity* Identity = GetIdentity();
877 Если (UMetaHumanIdentityFace* FacePart = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
879   Перебор — for (UMetaHumanIdentityPose* Pose : FacePart->GetPoses())
882     Вызывает Pose->UpdateCaptureDataSceneComponent()
884     Вызывает Pose->OnCaptureDataChanged().AddSP(this, &SMetaHumanIdentityPartsEditor::HandleIdentityPoseCaptureDataChanged, Pose)
889 Записывает в RootNodes значение { MakeShared<FIdentityTreeNode>(Identity, IdentityPreviewActorInstance.Get()) }
892 Вызывает HandleIdentityTreeExpansionRecursive(GetIdentityRootNode(), true)
```

<a id="sym-481731"></a>

## SMetaHumanIdentityPartsEditor::HandleAddIdentityPartOfClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 895 · function

```
void SMetaHumanIdentityPartsEditor::HandleAddIdentityPartOfClass(TSubclassOf<UMetaHumanIdentityPart> InIdentityPartClass)
```

AST · строки 895–924

```
897 Объявляет — UMetaHumanIdentity* Identity = GetIdentity();
899 Объявляет — const FScopedTransaction Transaction(UMetaHumanIdentity::IdentityTransactionContext, LOCTEXT("AddIdentityPart", "Add Part to the MetaHuman Identity"), Identity);
901 Вызывает Identity->Modify()
903 Если (UMetaHumanIdentityPart* NewIdentityPart = Identity->GetOrCreatePartOfClass(InIdentityPartClass))
906   Объявляет — TSharedRef<FIdentityTreeNode> NewPartNode = MakeShared<FIdentityTreeNode>(NewIdentityPart, IdentityPreviewActorInstance.Get(), NAME_None, nullptr);
908   Вызывает GetIdentityRootNode()->Children.Add(NewPartNode)
910   Вызывает AddAllPreviewSceneComponentInstances(NewPartNode)
912   Вызывает SelectAndExpandIdentityTreeNode(NewPartNode)
915   Вызывает UpdateSceneComponentVisiblity()
918   Вызывает OnIdentityPartAddedDelegate.ExecuteIfBound(NewIdentityPart)
920 Иначе
922   Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Trying to add a Part that the MetaHuman Identity already has: '%ls'", *InIdentityPartClass->GetName())
```

<a id="sym-481732"></a>

## SMetaHumanIdentityPartsEditor::HandleAddIdentityPoseOfClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 926 · function

```
void SMetaHumanIdentityPartsEditor::HandleAddIdentityPoseOfClass(TSubclassOf<UMetaHumanIdentityPose> InIdentityPose,EIdentityPoseType InPoseType)
```

AST · строки 926–980

```
928 Объявляет — UMetaHumanIdentity* Identity = GetIdentity();
930 Если (Identity->CanAddPoseOfClass(InIdentityPose, InPoseType))
932   Если (UMetaHumanIdentityFace* FacePart = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
938     Если (TSharedPtr<FIdentityTreeNode> FacePartNode = FindIdentityTreeNode(FacePart, GetIdentityRootNode()))
940       Объявляет — const FScopedTransaction Transaction(UMetaHumanIdentity::IdentityTransactionContext, LOCTEXT("AddIdentityPose", "Add Pose to the MetaHuman Identity"), Identity);
942       Вызывает FacePart->Modify()
944       Объявляет — UMetaHumanIdentityPose* NewIdentityPose = NewObject<UMetaHumanIdentityPose>(FacePart, InIdentityPose, NAME_None, RF_Transactional);
946       Вызывает FacePart->AddPoseOfType(InPoseType, NewIdentityPose)
948       Вызывает NewIdentityPose->OnCaptureDataChanged().AddSP(this, &SMetaHumanIdentityPartsEditor::HandleIdentityPoseCaptureDataChanged, NewIdentityPose)
951       Объявляет — TSharedRef<FIdentityTreeNode> NewPoseNode = MakeShared<FIdentityTreeNode>(NewIdentityPose, IdentityPreviewActorInstance.Get());
953       Объявляет — TSharedPtr<FIdentityTreeNode> FacePoseList = FindIdentityNodeByComponentId(EIdentityTreeNodeIdentifier::FacePoseList, FacePartNode.ToSharedRef());
954       Записывает в FacePoseList->bVisible значение true
955       Вызывает FacePoseList->Children.Add(NewPoseNode)
957       Вызывает AddAllPreviewSceneComponentInstances(NewPoseNode)
960       Вызывает SelectAndExpandIdentityTreeNode(FacePoseList.ToSharedRef())
961       Вызывает IdentityTreeWidget->SetSelection(NewPoseNode)
962       Вызывает IdentityTreeWidget->RequestTreeRefresh()
965       Вызывает OnIdentityPoseAddedDelegate.ExecuteIfBound(NewIdentityPose, FacePartNode->IdentityPart.Get())
968       Вызывает UpdateSceneComponentVisiblity()
970     Иначе
972       Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Failed to find the Face node to add the new Pose to.")
975   Иначе
977     Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Trying to add a Pose that the MetaHuman Identity already has: '%ls' of type '%ls'", *InIdentityPose->GetName(), *UMetaHumanIdentityPose::PoseTypeAsString(InPoseType))
```

<a id="sym-481733"></a>

## SMetaHumanIdentityPartsEditor::HandleIdentityTreeGenerateRow

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 982 · function

```
TSharedRef<ITableRow> SMetaHumanIdentityPartsEditor::HandleIdentityTreeGenerateRow(TSharedRef<FIdentityTreeNode> InNode,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 982–1005

```
984 Возвращает SNew(STableRow<TSharedRef<FIdentityTreeNode>>, InOwnerTable) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(InNode, &FIdentityTreeNode::GetDisplayIconBrush) .ToolTipText(InNode, &FIdentityTreeNode::GetTooltip) ] + SHorizontalBox::Slot() [ SNew(STextBlock) .Margin(4) .Text(InNode, &FIdentityTreeNode::GetDisplayText) .ToolTipText(InNode, &FIdentityTreeNode::GetTooltip) ] ]
```

<a id="sym-481734"></a>

## SMetaHumanIdentityPartsEditor::HandleIdentityTreeGetChildren

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1007 · function

```
void SMetaHumanIdentityPartsEditor::HandleIdentityTreeGetChildren(TSharedRef<FIdentityTreeNode> InItem,TArray<TSharedRef<FIdentityTreeNode>> & OutChildren)
```

AST · строки 1007–1016

```
1009 Перебор — for (const TSharedRef<FIdentityTreeNode>& Child : InItem->Children)
1011   Если (Child->bVisible)
1013     Вызывает OutChildren.Add(Child)
```

<a id="sym-481735"></a>

## SMetaHumanIdentityPartsEditor::HandleIdentityTreeSelectionChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1018 · function

```
void SMetaHumanIdentityPartsEditor::HandleIdentityTreeSelectionChanged(TSharedPtr<FIdentityTreeNode> InItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 1018–1042

```
1020 Вызывает UpdateCurrentPoseForViewportSelection()
1022 Если (InItem.IsValid())
1024   Вызывает OnIdentityTreeSelectionChangedDelegate.ExecuteIfBound(InItem->GetObject(), InItem->TreeNodeIdentifier)
1026 Иначе
1028   Вызывает OnIdentityTreeSelectionChangedDelegate.ExecuteIfBound(nullptr, EIdentityTreeNodeIdentifier::None)
1031 Если (IdentityPtr.IsValid())
1033   Объявляет — const EIdentityTreeNodeIdentifier SelectedNodeIdentifier = InItem.IsValid() ? InItem->TreeNodeIdentifier : EIdentityTreeNodeIdentifier::None;
1034   Если (IdentityPtr->ViewportSettings->SelectedTreeNode != SelectedNodeIdentifier)
1037     Записывает в IdentityPtr->ViewportSettings->SelectedTreeNode значение SelectedNodeIdentifier
1041 Вызывает UpdateViewportSelectionOutlines()
```

<a id="sym-481736"></a>

## SMetaHumanIdentityPartsEditor::HandleIdentityTreeExpansionRecursive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1044 · function

```
void SMetaHumanIdentityPartsEditor::HandleIdentityTreeExpansionRecursive(TSharedRef<FIdentityTreeNode> InItem,bool bInShouldExpand)
```

AST · строки 1044–1055

```
1046 Если (IdentityTreeWidget != nullptr)
1048   Вызывает IdentityTreeWidget->SetItemExpansion(InItem, bInShouldExpand)
1050   Перебор — for (const TSharedRef<FIdentityTreeNode>& Child : InItem->Children)
1052     Вызывает HandleIdentityTreeExpansionRecursive(Child, bInShouldExpand)
```

<a id="sym-481737"></a>

## SMetaHumanIdentityPartsEditor::HandleIdentityTreeDeleteSelectedNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1057 · function

```
void SMetaHumanIdentityPartsEditor::HandleIdentityTreeDeleteSelectedNode()
```

AST с фрагментами · строки 1057–1122

```
1059 Объявляет — const TArray<TSharedRef<FIdentityTreeNode>> SelectedItems = IdentityTreeWidget->GetSelectedItems();
1061 Если (SelectedItems.Num() == 1)
1063   Объявляет — UMetaHumanIdentity* Identity = GetIdentity();
1064   Объявляет — TSharedRef<FIdentityTreeNode> IdentityNode = GetIdentityRootNode();
1066   Объявляет — const TSharedRef<FIdentityTreeNode>& Node = SelectedItems[0];
1067   Если (Node->IdentityPart.IsValid())
1069     Объявляет — UMetaHumanIdentityPart* IdentityPart = Node->IdentityPart.Get();
1071     Объявляет — const FScopedTransaction Transaction(UMetaHumanIdentity::IdentityTransactionContext, LOCTEXT("RemoveIdentityPart", "Remove Part from MetaHuman Identity"), Identity);
1072     Вызывает Identity->Modify()
1075     Если (Identity->Parts.Remove(IdentityPart))
1077       Вызывает IdentityNode->Children.Remove(Node)
1080       Вызывает RemoveAllPreviewSceneComponents(Node)
1082       Вызывает OnIdentityPartRemovedDelegate.ExecuteIfBound(IdentityPart)
1084     Иначе
1086       Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Failed to remove MetaHuman Identity Part '%ls'", *IdentityPart->GetPartName().ToString())
1089   Иначе
1089     Если (Node->IdentityPose.IsValid())
1091       Если (TSharedPtr<FIdentityTreeNode> FaceNode = FindIdentityPartNodeByClass(UMetaHumanIdentityFace::StaticClass(), GetIdentityRootNode()))
1093         Если (UMetaHumanIdentityFace* FacePart = Cast<UMetaHumanIdentityFace>(FaceNode->IdentityPart.Get()))
1095           Объявляет — const FScopedTransaction Transaction(UMetaHumanIdentity::IdentityTransactionContext, LOCTEXT("RemoveIdentityPose", "Remove Pose from MetaHuman Identity"), Identity);
1096           Вызывает FacePart->Modify()
1098           Объявляет — UMetaHumanIdentityPose* Pose = Node->IdentityPose.Get();
1099           Объявляет — TSharedPtr<FIdentityTreeNode> FacePoseListNode = FindIdentityNodeByComponentId(EIdentityTreeNodeIdentifier::FacePoseList, FaceNode.ToSharedRef());
1102           Если (FacePart->RemovePose(Pose))
1104             Вызывает FacePoseListNode->Children.Remove(Node)
1105             Записывает в FacePoseListNode->bVisible значение !FacePoseListNode->Children.IsEmpty()
1108             Вызывает RemoveAllPreviewSceneComponents(Node)
1110             Вызывает OnIdentityPoseRemovedDelegate.ExecuteIfBound(Pose, FacePart)
1112           Иначе
1114             Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Failed to remove MetaHuman Identity Pose '%ls'", *Pose->PoseName.ToString())
1120   Вызывает IdentityTreeWidget->RequestTreeRefresh()
```

<a id="sym-481738"></a>

## SMetaHumanIdentityPartsEditor::HandleIdentityTreeContextMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1124 · function

```
TSharedPtr<SWidget> SMetaHumanIdentityPartsEditor::HandleIdentityTreeContextMenu()
```

AST · строки 1124–1149

```
1126 Объявляет — const TArray<TSharedRef<FIdentityTreeNode>> SelectedItems = IdentityTreeWidget->GetSelectedItems();
1128 Если (SelectedItems.Num() == 1)
1130   Объявляет — const bool bShouldCloseAfterMenuSelection = true;
1131   Объявляет — FMenuBuilder MenuBuilder{ bShouldCloseAfterMenuSelection, CommandList };
1133   Вызывает MenuBuilder.BeginSection(TEXT("PartCommandsParts"), LOCTEXT("PartsCommandPartsSectionLabel", "Part Options"))
1135   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
1137   Вызывает MenuBuilder.EndSection()
1139   Вызывает MenuBuilder.BeginSection(TEXT("PartCommandsView"), LOCTEXT("PartCommandsViewSectionLabel", "View Options"))
1141   Вызывает MenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().FocusViewportToSelection)
1143   Вызывает MenuBuilder.EndSection()
1145   Возвращает MenuBuilder.MakeWidget()
1148 Возвращает TSharedPtr<SWidget>{}
```

<a id="sym-481739"></a>

## SMetaHumanIdentityPartsEditor::HandleUndoOrRedoTransaction

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1151 · function

```
bool SMetaHumanIdentityPartsEditor::HandleUndoOrRedoTransaction(const FTransaction * InTransaction)
```

AST · строки 1151–1213

```
1153 Объявляет — bool bEditorModified = false;
1155 Если (InTransaction != nullptr)
1157   Если (InTransaction->GetPrimaryObject() == IdentityPtr)
1160     Вызывает RefreshWidget()
1161     Записывает в bEditorModified значение true
1163   Иначе
1169     Объявляет — TArray<UObject*> AffectedObjects;
1170     Вызывает InTransaction->GetTransactionObjects(AffectedObjects)
1172     Объявляет — const FTransactionDiff Diff = InTransaction->GenerateDiff();
1173     Перебор — for (const TPair<FName, TSharedPtr<FTransactionObjectEvent>>& DiffMapPair : Diff.DiffMap)
1175       Объявляет — const FName& ObjectName = DiffMapPair.Key;
1176       Объявляет — const TSharedPtr<FTransactionObjectEvent>& TransactionObjectEvent = DiffMapPair.Value;
1178       Если (TransactionObjectEvent->HasPropertyChanges())
1180         Объявляет — const int32 ObjectIndex = AffectedObjects.IndexOfByPredicate([ObjectName](const UObject* InObject) { return InObject != nullptr && InObject->GetPathName() == ObjectName.ToString(); });
1185         Если (ObjectIndex != INDEX_NONE)
1187           Объявляет — UObject* AffectedObject = AffectedObjects[ObjectIndex];
1190           Если (TSharedPtr<FIdentityTreeNode> Node = FindIdentityTreeNode(AffectedObject, GetIdentityRootNode()))
1193             Если (Node->PreviewSceneComponent.IsValid() && Node->PreviewSceneComponentInstance.IsValid() && Node->PreviewSceneComponent == AffectedObject)
1198               Перебор — for (const FName& PropertyNameThatChanged : TransactionObjectEvent->GetChangedProperties())
1200                 Объявляет — FProperty* PropertyThatChanged = FindFProperty<FProperty>(AffectedObject->GetClass(), PropertyNameThatChanged);
1201                 Вызывает Node->UpdateSceneComponentInstanceProperty(PropertyThatChanged)
1202                 Записывает в bEditorModified значение true
1212 Возвращает bEditorModified
```

<a id="sym-481740"></a>

## SMetaHumanIdentityPartsEditor::HandleUndoOrRedoTransaction::__anon8bdbf2450402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1181 · function

```
SMetaHumanIdentityPartsEditor::HandleUndoOrRedoTransaction::__anon8bdbf2450402(const UObject* InObject)
```

Лямбда AST · строки 1181–1183

```
1180 Захват лямбды — [ObjectName]
1182 Возвращает InObject != nullptr && InObject->GetPathName() == ObjectName.ToString()
```

<a id="sym-481741"></a>

## SMetaHumanIdentityPartsEditor::HandleSceneComponentClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1215 · function

```
void SMetaHumanIdentityPartsEditor::HandleSceneComponentClicked(const UPrimitiveComponent * InSceneComponent)
```

AST · строки 1215–1231

```
1217 Если (InSceneComponent != nullptr)
1220   Объявляет — TSharedPtr<FIdentityTreeNode> Node = FindIdentityTreeNode(InSceneComponent, GetIdentityRootNode());
1221   Если (!Node.IsValid())
1223     Записывает в Node значение FindIdentityTreeNode(InSceneComponent->GetAttachParent(), GetIdentityRootNode())
1226   Если (Node.IsValid())
1228     Вызывает SelectAndExpandIdentityTreeNode(Node.ToSharedRef())
```

<a id="sym-481742"></a>

## SMetaHumanIdentityPartsEditor::ClearIdentityTreeFilter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1233 · function

```
void SMetaHumanIdentityPartsEditor::ClearIdentityTreeFilter(TSharedRef<FIdentityTreeNode> InNode)
```

AST · строки 1233–1241

```
1235 Записывает в InNode->bVisible значение true
1237 Перебор — for (TSharedRef<FIdentityTreeNode> Child : InNode->Children)
1239   Вызывает ClearIdentityTreeFilter(Child)
```

<a id="sym-481743"></a>

## SMetaHumanIdentityPartsEditor::FilterIdentityTree

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1243 · function

```
bool SMetaHumanIdentityPartsEditor::FilterIdentityTree(TSharedRef<FIdentityTreeNode> InNode,const FString & InFilterString)
```

AST · строки 1243–1263

```
1246 Если (InNode->GetDisplayText().ToString().Contains(InFilterString))
1248   Записывает в InNode->bVisible значение true
1249   Вызывает SelectAndExpandIdentityTreeNode(InNode)
1251 Иначе
1253   Записывает в InNode->bVisible значение false
1257 Перебор — for (TSharedRef<FIdentityTreeNode> Child : InNode->Children)
1259   Обновляет InNode->bVisible операцией |= с FilterIdentityTree(Child, InFilterString)
1262 Возвращает InNode->bVisible
```

<a id="sym-481744"></a>

## SMetaHumanIdentityPartsEditor::HandleIdentityFilterTextChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1265 · function

```
void SMetaHumanIdentityPartsEditor::HandleIdentityFilterTextChanged(const FText & InFilterText)
```

AST · строки 1265–1281

```
1267 Объявляет — TSharedRef<FIdentityTreeNode> RootNode = GetIdentityRootNode();
1268 Вызывает ClearIdentityTreeFilter(RootNode)
1270 Если (!InFilterText.IsEmpty())
1272   Объявляет — const FString FilterString = FText::TrimPrecedingAndTrailing(InFilterText).ToString();
1274   Перебор — for (TSharedRef<FIdentityTreeNode> Child : RootNode->Children)
1276     Вызывает FilterIdentityTree(Child, FilterString)
1280 Вызывает IdentityTreeWidget->RequestTreeRefresh()
```

<a id="sym-481745"></a>

## SMetaHumanIdentityPartsEditor::SelectAndExpandIdentityTreeNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1283 · function

```
void SMetaHumanIdentityPartsEditor::SelectAndExpandIdentityTreeNode(TSharedRef<FIdentityTreeNode> InNode)
```

AST · строки 1283–1291

```
1286 Вызывает IdentityTreeWidget->SetItemExpansion(GetIdentityRootNode(), true)
1287 Вызывает IdentityTreeWidget->SetItemExpansion(InNode, true)
1290 Вызывает IdentityTreeWidget->SetSelection(InNode)
```

<a id="sym-481746"></a>

## SMetaHumanIdentityPartsEditor::IdentityPartOfClassExists

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1293 · function

```
bool SMetaHumanIdentityPartsEditor::IdentityPartOfClassExists(TSubclassOf<class UMetaHumanIdentityPart> InIdentityPartClass) const
```

AST · строки 1293–1296

```
1295 Возвращает GetIdentity()->FindPartOfClass<UMetaHumanIdentityFace>() != nullptr
```

<a id="sym-481747"></a>

## SMetaHumanIdentityPartsEditor::CanAddIdentityPartOfClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1298 · function

```
bool SMetaHumanIdentityPartsEditor::CanAddIdentityPartOfClass(TSubclassOf<class UMetaHumanIdentityPart> InIdentityPartClass) const
```

AST · строки 1298–1301

```
1300 Возвращает GetIdentity()->CanAddPartOfClass(InIdentityPartClass)
```

<a id="sym-481748"></a>

## SMetaHumanIdentityPartsEditor::CanAddIdentityPoseOfClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1303 · function

```
bool SMetaHumanIdentityPartsEditor::CanAddIdentityPoseOfClass(TSubclassOf<class UMetaHumanIdentityPose> InIdentityPoseClass,EIdentityPoseType InPoseType) const
```

AST · строки 1303–1306

```
1305 Возвращает GetIdentity()->CanAddPoseOfClass(InIdentityPoseClass, InPoseType)
```

<a id="sym-481749"></a>

## SMetaHumanIdentityPartsEditor::CanDeleteSelectedIdentityTreeNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1308 · function

```
bool SMetaHumanIdentityPartsEditor::CanDeleteSelectedIdentityTreeNode() const
```

AST · строки 1308–1319

```
1310 Объявляет — const TArray<TSharedRef<FIdentityTreeNode>> SelectedItems = IdentityTreeWidget->GetSelectedItems();
1312 Если (SelectedItems.Num() == 1)
1314   Объявляет — const TSharedRef<FIdentityTreeNode>& Node = SelectedItems[0];
1315   Возвращает Node->CanDelete()
1318 Возвращает false
```

<a id="sym-481750"></a>

## SMetaHumanIdentityPartsEditor::CanFocusToSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1321 · function

```
bool SMetaHumanIdentityPartsEditor::CanFocusToSelection() const
```

AST · строки 1321–1346

```
1325 Объявляет — const TArray<TSharedRef<FIdentityTreeNode>> SelectedItems = IdentityTreeWidget->GetSelectedItems();
1327 Если (SelectedItems.Num() == 1 && ViewportClient.IsValid())
1329   Объявляет — const bool bInstances = true;
1330   Объявляет — const bool bOnlyVisible = true;
1331   Объявляет — TArray<UPrimitiveComponent*> VisibleComponents;
1332   Вызывает FindAllPreviewSceneComponents(SelectedItems[0], VisibleComponents, bInstances, bOnlyVisible)
1334   Если (!VisibleComponents.IsEmpty())
1336     Объявляет — const bool bIsWorldValidForAllVisibleComponents = Algo::AllOf(VisibleComponents, [](UPrimitiveComponent* Component) { return Component->GetWorld() != nullptr; });
1341     Возвращает bIsWorldValidForAllVisibleComponents
1345 Возвращает false
```

<a id="sym-481751"></a>

## SMetaHumanIdentityPartsEditor::CanFocusToSelection::__anon8bdbf2450502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1337 · function

```
SMetaHumanIdentityPartsEditor::CanFocusToSelection::__anon8bdbf2450502(UPrimitiveComponent* Component)
```

Лямбда AST · строки 1337–1339

```
1336 Захват лямбды — []
1338 Возвращает Component->GetWorld() != nullptr
```

<a id="sym-481752"></a>

## SMetaHumanIdentityPartsEditor::IsIdentityTreeValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1348 · function

```
bool SMetaHumanIdentityPartsEditor::IsIdentityTreeValid() const
```

AST · строки 1348–1351

```
1350 Возвращает !RootNodes.IsEmpty()
```

<a id="sym-481753"></a>

## SMetaHumanIdentityPartsEditor::HandleIdentityPoseCaptureDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1353 · function

```
void SMetaHumanIdentityPartsEditor::HandleIdentityPoseCaptureDataChanged(bool bInResetRanges,UMetaHumanIdentityPose * InIdentityPose)
```

AST · строки 1353–1390

```
1355 Если (TSharedPtr<FIdentityTreeNode> PoseNode = FindIdentityTreeNode(InIdentityPose, GetIdentityRootNode()))
1357   Объявляет — FPreviewScene* PreviewScene = GetPreviewScene();
1359   Если (PoseNode->PreviewSceneComponentInstance.IsValid())
1361     Вызывает RemoveAllPreviewSceneComponents(PoseNode.ToSharedRef())
1363     Записывает в PoseNode->PreviewSceneComponentInstance значение nullptr
1364     Записывает в PoseNode->PreviewSceneComponent значение nullptr
1367   Если (UPrimitiveComponent* NewPreviewComponent = Cast<UPrimitiveComponent>(InIdentityPose->CaptureDataSceneComponent))
1370     Записывает в PoseNode->TreeNodeIdentifier значение PoseNode->IdentityPose->PoseType == EIdentityPoseType::Neutral ? EIdentityTreeNodeIdentifier::FaceNeutralPose : EIdentityTreeNodeIdentifier::FaceTeethPose
1371     Записывает в PoseNode->PreviewSceneComponent значение NewPreviewComponent
1372     Вызывает PoseNode->SetupPreviewSceneComponentInstance(IdentityPreviewActorInstance.Get())
1374     Вызывает check(PoseNode->PreviewSceneComponentInstance.IsValid())
1377     Вызывает AddAllPreviewSceneComponentInstances(PoseNode.ToSharedRef())
1380     Вызывает UpdateSceneComponentVisiblity()
1382     Если (IdentityTreeWidget->IsItemSelected(PoseNode.ToSharedRef()) && ViewportClient.IsValid())
1384       Вызывает HandleFocusToSelection()
1388   Вызывает OnCaptureSourceSelectionChangedDelegate.ExecuteIfBound(InIdentityPose->GetCaptureData(), InIdentityPose->TimecodeAlignment, InIdentityPose->Camera, bInResetRanges)
```

<a id="sym-481754"></a>

## SMetaHumanIdentityPartsEditor::HandleFocusToSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1392 · function

```
void SMetaHumanIdentityPartsEditor::HandleFocusToSelection()
```

AST · строки 1392–1398

```
1394 Если (ViewportClient.IsValid())
1396   Вызывает ViewportClient->FocusViewportOnSelection()
```

<a id="sym-481755"></a>

## SMetaHumanIdentityPartsEditor::GetIdentityRootNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1400 · function

```
TSharedRef<FIdentityTreeNode> SMetaHumanIdentityPartsEditor::GetIdentityRootNode() const
```

AST · строки 1400–1404

```
1402 Вызывает check(IsIdentityTreeValid())
1403 Возвращает RootNodes[0]
```

<a id="sym-481756"></a>

## SMetaHumanIdentityPartsEditor::GetIdentity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1406 · function

```
UMetaHumanIdentity * SMetaHumanIdentityPartsEditor::GetIdentity() const
```

AST · строки 1406–1410

```
1408 Вызывает check(IdentityPtr.IsValid())
1409 Возвращает IdentityPtr.Get()
```

<a id="sym-481757"></a>

## SMetaHumanIdentityPartsEditor::GetPreviewScene

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1412 · function

```
FPreviewScene * SMetaHumanIdentityPartsEditor::GetPreviewScene() const
```

AST · строки 1412–1416

```
1414 Вызывает check(ViewportClient.IsValid())
1415 Возвращает ViewportClient->GetPreviewScene()
```

<a id="sym-481758"></a>

## SMetaHumanIdentityPartsEditor::FindIdentityPartNodeByClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1418 · function

```
TSharedPtr<FIdentityTreeNode> SMetaHumanIdentityPartsEditor::FindIdentityPartNodeByClass(TSubclassOf<UMetaHumanIdentityPart> InIdentityPart,const TSharedRef<FIdentityTreeNode> & InNode) const
```

AST · строки 1418–1437

```
1420 Если (InNode->IdentityPart.IsValid() && InNode->IdentityPart->IsA(InIdentityPart))
1422   Возвращает InNode
1424 Иначе
1427   Перебор — for (const TSharedRef<FIdentityTreeNode>& ChildNode : InNode->Children)
1429     Если (TSharedPtr<FIdentityTreeNode> FoundNode = FindIdentityPartNodeByClass(InIdentityPart, ChildNode))
1431       Возвращает FoundNode
1436 Возвращает nullptr
```

<a id="sym-481759"></a>

## SMetaHumanIdentityPartsEditor::FindIdentityTreeNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1439 · function

```
TSharedPtr<FIdentityTreeNode> SMetaHumanIdentityPartsEditor::FindIdentityTreeNode(const UObject * InObject,const TSharedRef<FIdentityTreeNode> & InNode) const
```

AST · строки 1439–1458

```
1441 Если (InNode->GetObject() == InObject || InNode->PreviewSceneComponentInstance == InObject || InNode->PreviewSceneComponent == InObject)
1443   Возвращает InNode
1445 Иначе
1448   Перебор — for (const TSharedRef<FIdentityTreeNode>& ChildNode : InNode->Children)
1450     Если (TSharedPtr<FIdentityTreeNode> FoundNode = FindIdentityTreeNode(InObject, ChildNode))
1452       Возвращает FoundNode
1457 Возвращает nullptr
```

<a id="sym-481760"></a>

## SMetaHumanIdentityPartsEditor::FindIdentityNodeByComponentId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1460 · function

```
TSharedPtr<FIdentityTreeNode> SMetaHumanIdentityPartsEditor::FindIdentityNodeByComponentId(EIdentityTreeNodeIdentifier InComponentIdentifier,const TSharedRef<FIdentityTreeNode> & InNode) const
```

AST · строки 1460–1478

```
1462 Если (InNode->TreeNodeIdentifier == InComponentIdentifier)
1464   Возвращает InNode
1466 Иначе
1468   Перебор — for (const TSharedRef<FIdentityTreeNode>& ChildNode : InNode->Children)
1470     Если (TSharedPtr<FIdentityTreeNode> FoundNode = FindIdentityNodeByComponentId(InComponentIdentifier, ChildNode))
1472       Возвращает FoundNode
1477 Возвращает nullptr
```

<a id="sym-481761"></a>

## SMetaHumanIdentityPartsEditor::UpdateSceneComponentVisiblity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.cpp, строка 1480 · function

```
void SMetaHumanIdentityPartsEditor::UpdateSceneComponentVisiblity()
```

AST · строки 1480–1486

```
1482 Если (ViewportClient.IsValid())
1484   Вызывает ViewportClient->UpdateABVisibility()
```

<a id="sym-481762"></a>

## FIdentityTreeNode::FIdentityTreeNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 20 · prototype

```
FIdentityTreeNode::FIdentityTreeNode(class UMetaHumanIdentityPart * InIdentityPart,class AActor * InIdentityActor,FName InPropertyName=NAME_None,class UPrimitiveComponent * InPreviewComponent=nullptr,EIdentityTreeNodeIdentifier InIdentifier=EIdentityTreeNodeIdentifier::None)
```

[Разбор связанной реализации](symbols-0482.md#sym-481695)

Комментарий исходника

```
Builds a node from a Part
```

<a id="sym-481763"></a>

## FIdentityTreeNode::FIdentityTreeNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 23 · prototype

```
FIdentityTreeNode::FIdentityTreeNode(class UMetaHumanIdentityPose * InIdentityPose,class AActor * InIdentityActor)
```

[Разбор связанной реализации](symbols-0482.md#sym-481697)

Комментарий исходника

```
Builds a node from a Pose
```

<a id="sym-481764"></a>

## FIdentityTreeNode::FIdentityTreeNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 26 · prototype

```
FIdentityTreeNode::FIdentityTreeNode(class UMetaHumanIdentity * InIdentity,class AActor * InIdentityActor)
```

[Разбор связанной реализации](symbols-0482.md#sym-481698)

Комментарий исходника

```
Builds the node hierarchy for a given Identity
```

<a id="sym-481765"></a>

## FIdentityTreeNode::FIdentityTreeNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 29 · prototype

```
FIdentityTreeNode::FIdentityTreeNode(EIdentityTreeNodeIdentifier InIdentifier)
```

[Разбор связанной реализации](symbols-0482.md#sym-481699)

Комментарий исходника

```
Builds an empty node that can act as container for child nodes
```

<a id="sym-481766"></a>

## FIdentityTreeNode::GetTreeNodeIdentifierForPart

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 32 · prototype

```
EIdentityTreeNodeIdentifier FIdentityTreeNode::GetTreeNodeIdentifierForPart(class UMetaHumanIdentityPart * InIdentityPart)
```

[Разбор связанной реализации](symbols-0482.md#sym-481700)

Комментарий исходника

```
Return the Tree Node Identifier for a given part type
```

<a id="sym-481767"></a>

## FIdentityTreeNode::GetTreeNodeIdentifierForPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 35 · prototype

```
EIdentityTreeNodeIdentifier FIdentityTreeNode::GetTreeNodeIdentifierForPose(const EIdentityPoseType InPoseType)
```

[Разбор связанной реализации](symbols-0482.md#sym-481701)

Комментарий исходника

```
Return Tree Node Identifier for a given pose type
```

<a id="sym-481768"></a>

## FIdentityTreeNode::SetupPreviewSceneComponentInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 38 · prototype

```
void FIdentityTreeNode::SetupPreviewSceneComponentInstance(class AActor * InIdentityActor)
```

[Разбор связанной реализации](symbols-0482.md#sym-481702)

Комментарий исходника

```
Creates the PreviewSceneComponentInstance which will be displayed in the viewport
```

<a id="sym-481769"></a>

## FIdentityTreeNode::UpdateSceneComponentInstanceProperty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 41 · prototype

```
void FIdentityTreeNode::UpdateSceneComponentInstanceProperty(class FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0482.md#sym-481704)

Комментарий исходника

```
Updates the value of the given property in the PreviewSceneComponentInstance
```

<a id="sym-481770"></a>

## FIdentityTreeNode::CanDelete

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 44 · prototype

```
bool FIdentityTreeNode::CanDelete() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481705)

Комментарий исходника

```
Returns true if this node can be deleted from the tree
```

<a id="sym-481771"></a>

## FIdentityTreeNode::GetDisplayText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 47 · prototype

```
FText FIdentityTreeNode::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481706)

Комментарий исходника

```
Returns the display text for this node based on the data it is holding
```

<a id="sym-481772"></a>

## FIdentityTreeNode::GetDisplayIconBrush

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 50 · prototype

```
const FSlateBrush * FIdentityTreeNode::GetDisplayIconBrush() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481707)

Комментарий исходника

```
Returns the display icon for this node based on the data it is holding
```

<a id="sym-481773"></a>

## FIdentityTreeNode::GetTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 53 · prototype

```
FText FIdentityTreeNode::GetTooltip() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481708)

Комментарий исходника

```
Returns the tooltip for this node based on the data it is holding
```

<a id="sym-481774"></a>

## FIdentityTreeNode::GetObject

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 56 · prototype

```
UObject * FIdentityTreeNode::GetObject() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481709)

Комментарий исходника

```
Returns a pointer to the valid object associated with this node. It can return nullptr if not directly associated with one
```

<a id="sym-481775"></a>

## FIdentityTreeNode::GetObjectProperty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 59 · prototype

```
class:FObjectProperty * FIdentityTreeNode::GetObjectProperty() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481710)

Комментарий исходника

```
Returns the FObjectProperty associated with this node. Only valid if this node points to a property of a Part, i.e, IdentityPartPropertyName is not none
```

<a id="sym-481776"></a>

## SMetaHumanIdentityPartsEditor::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 107 · function

```
SMetaHumanIdentityPartsEditor::SLATE_BEGIN_ARGS(SMetaHumanIdentityPartsEditor)
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-481777"></a>

## SMetaHumanIdentityPartsEditor::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 110 · prototype

```
SMetaHumanIdentityPartsEditor::SLATE_ARGUMENT(class UMetaHumanIdentity *,Identity)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The Identity we are editing
```

<a id="sym-481778"></a>

## SMetaHumanIdentityPartsEditor::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 116 · prototype

```
SMetaHumanIdentityPartsEditor::SLATE_ARGUMENT(TSharedPtr<class FMetaHumanIdentityViewportClient>,ViewportClient)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
A reference to the viewport client where scene components can be displayed
```

<a id="sym-481779"></a>

## SMetaHumanIdentityPartsEditor::~SMetaHumanIdentityPartsEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 140 · prototype

```
SMetaHumanIdentityPartsEditor::~SMetaHumanIdentityPartsEditor()
```

[Разбор связанной реализации](symbols-0482.md#sym-481712)

<a id="sym-481780"></a>

## SMetaHumanIdentityPartsEditor::AddPartsFromAsset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 147 · prototype

```
void SMetaHumanIdentityPartsEditor::AddPartsFromAsset(class UObject * InAsset,bool bInIsInputConformed=false)
```

[Разбор связанной реализации](symbols-0482.md#sym-481713)

Комментарий исходника

```
Create all the components from a given asset.
If the asset is a Static Or Skeletal Mesh it creates a CaptureData, Face and Neutral pose directly from the given mesh.
If the asset is a Footage Capture Data is creates a Face and Neutral Pose with the footage attached to it.
```

<a id="sym-481781"></a>

## SMetaHumanIdentityPartsEditor::GetSceneComponentOfType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 150 · prototype

```
class:UPrimitiveComponent * SMetaHumanIdentityPartsEditor::GetSceneComponentOfType(EIdentityTreeNodeIdentifier InComponentIdentifier,bool bInInstance) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481714)

Комментарий исходника

```
Returns the scene component of the given identifier or nullptr if there isn't one
```

<a id="sym-481782"></a>

## SMetaHumanIdentityPartsEditor::GetPrimitiveComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 153 · prototype

```
class:UPrimitiveComponent * SMetaHumanIdentityPartsEditor::GetPrimitiveComponent(class UPrimitiveComponent * InComponent,bool bInInstance) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481715)

<a id="sym-481783"></a>

## SMetaHumanIdentityPartsEditor::GetAllPrimitiveComponents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 156 · prototype

```
TArray<class UPrimitiveComponent * > SMetaHumanIdentityPartsEditor::GetAllPrimitiveComponents() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481716)

<a id="sym-481784"></a>

## SMetaHumanIdentityPartsEditor::GetSelectedComponents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 159 · prototype

```
TArray<class UPrimitiveComponent * > SMetaHumanIdentityPartsEditor::GetSelectedComponents() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481717)

<a id="sym-481785"></a>

## SMetaHumanIdentityPartsEditor::GetSelectedPoseType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 162 · prototype

```
EIdentityPoseType SMetaHumanIdentityPartsEditor::GetSelectedPoseType() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481718)

Комментарий исходника

```
Returns the pose type that has been selected in the tree view. Invalid if no pose is selected
```

<a id="sym-481786"></a>

## SMetaHumanIdentityPartsEditor::SelectNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 165 · prototype

```
void SMetaHumanIdentityPartsEditor::SelectNode(EIdentityTreeNodeIdentifier InNodeIdentifier)
```

[Разбор связанной реализации](symbols-0482.md#sym-481719)

<a id="sym-481787"></a>

## SMetaHumanIdentityPartsEditor::UpdateCurrentPoseForViewportSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 168 · prototype

```
void SMetaHumanIdentityPartsEditor::UpdateCurrentPoseForViewportSelection()
```

[Разбор связанной реализации](symbols-0482.md#sym-481720)

Комментарий исходника

```
Update the current pose for viewport if pose is selected in tree view
```

<a id="sym-481788"></a>

## SMetaHumanIdentityPartsEditor::UpdateViewportSelectionOutlines

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 171 · prototype

```
void SMetaHumanIdentityPartsEditor::UpdateViewportSelectionOutlines(bool bShowSelectionOutlines=true)
```

[Разбор связанной реализации](symbols-0482.md#sym-481721)

Комментарий исходника

```
Update the selection highlights in the viewport.
```

<a id="sym-481789"></a>

## SMetaHumanIdentityPartsEditor::NotifyPostChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 174 · prototype

```
void SMetaHumanIdentityPartsEditor::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0482.md#sym-481723)

Комментарий исходника

```
Called whenever a property is edited in the details panel
```

<a id="sym-481790"></a>

## SMetaHumanIdentityPartsEditor::HandleUndoOrRedoTransaction

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 177 · prototype

```
bool SMetaHumanIdentityPartsEditor::HandleUndoOrRedoTransaction(const class FTransaction * InTransaction)
```

[Разбор связанной реализации](symbols-0482.md#sym-481739)

Комментарий исходника

```
Handles an undo/redo transaction. Returns true if the editor was modified as a result.
```

<a id="sym-481791"></a>

## SMetaHumanIdentityPartsEditor::OnKeyDown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 181 · prototype

```
FReply SMetaHumanIdentityPartsEditor::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0482.md#sym-481724)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-481792"></a>

## SMetaHumanIdentityPartsEditor::BindCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 185 · prototype

```
void SMetaHumanIdentityPartsEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0482.md#sym-481725)

Комментарий исходника

```
Creates and binds the list of commands used in this widget
```

<a id="sym-481793"></a>

## SMetaHumanIdentityPartsEditor::FindAllPreviewSceneComponents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 195 · prototype

```
void SMetaHumanIdentityPartsEditor::FindAllPreviewSceneComponents(const TSharedRef<FIdentityTreeNode> & InNode,TArray<UPrimitiveComponent * > & OutPreviewComponents,bool bInInstances,bool bInOnlyVisible) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481726)

Комментарий исходника

```
Recursively gets all preview scene components currently store in a node and its descendants with the option to only returns the ones that are visible

@param InNode The node to start the search from
@param OutPreviewComponents The list of components matching the search criteria
@param bInInstances Return the instances of the the scene components that are actually displayed in the viewport
@param bInOnlyVisible Return only the components that are currently set to be visible
```

<a id="sym-481794"></a>

## SMetaHumanIdentityPartsEditor::AddAllPreviewSceneComponentInstances

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 198 · prototype

```
void SMetaHumanIdentityPartsEditor::AddAllPreviewSceneComponentInstances(const TSharedRef<FIdentityTreeNode> & InNode)
```

[Разбор связанной реализации](symbols-0482.md#sym-481727)

Комментарий исходника

```
Adds all preview scene components from the given node and all its children
```

<a id="sym-481795"></a>

## SMetaHumanIdentityPartsEditor::RemoveAllPreviewSceneComponents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 201 · prototype

```
void SMetaHumanIdentityPartsEditor::RemoveAllPreviewSceneComponents(const TSharedRef<FIdentityTreeNode> & InNode)
```

[Разбор связанной реализации](symbols-0482.md#sym-481728)

Комментарий исходника

```
Removes all preview scene components from the viewport
```

<a id="sym-481796"></a>

## SMetaHumanIdentityPartsEditor::RefreshWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 204 · prototype

```
void SMetaHumanIdentityPartsEditor::RefreshWidget()
```

[Разбор связанной реализации](symbols-0482.md#sym-481729)

Комментарий исходника

```
Rebuilds the tree view and updates the viewport accordingly
```

<a id="sym-481797"></a>

## SMetaHumanIdentityPartsEditor::RefreshIdentityTree

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 207 · prototype

```
void SMetaHumanIdentityPartsEditor::RefreshIdentityTree()
```

[Разбор связанной реализации](symbols-0482.md#sym-481730)

Комментарий исходника

```
Recreates the Identity hierarchy tree, useful when handling undo operations
```

<a id="sym-481798"></a>

## SMetaHumanIdentityPartsEditor::HandleAddIdentityPartOfClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 210 · prototype

```
void SMetaHumanIdentityPartsEditor::HandleAddIdentityPartOfClass(TSubclassOf<class UMetaHumanIdentityPart> InIdentityPartClass)
```

[Разбор связанной реализации](symbols-0482.md#sym-481731)

Комментарий исходника

```
Handles the addition of a new Identity Part of the specified class
```

<a id="sym-481799"></a>

## SMetaHumanIdentityPartsEditor::HandleAddIdentityPoseOfClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 213 · prototype

```
void SMetaHumanIdentityPartsEditor::HandleAddIdentityPoseOfClass(TSubclassOf<class UMetaHumanIdentityPose> InIdentityPoseClass,EIdentityPoseType InPoseType)
```

[Разбор связанной реализации](symbols-0482.md#sym-481732)

Комментарий исходника

```
Handles the addition of a new Identity Pose of the specified class
```

<a id="sym-481800"></a>

## SMetaHumanIdentityPartsEditor::HandleIdentityTreeGenerateRow

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 216 · prototype

```
TSharedRef<class ITableRow> SMetaHumanIdentityPartsEditor::HandleIdentityTreeGenerateRow(TSharedRef<FIdentityTreeNode> InNode,const TSharedRef<class STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0482.md#sym-481733)

Комментарий исходника

```
Handles the generation of a row in the tree view
```

<a id="sym-481801"></a>

## SMetaHumanIdentityPartsEditor::HandleIdentityTreeGetChildren

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 219 · prototype

```
void SMetaHumanIdentityPartsEditor::HandleIdentityTreeGetChildren(TSharedRef<FIdentityTreeNode> InItem,TArray<TSharedRef<FIdentityTreeNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-0482.md#sym-481734)

Комментарий исходника

```
Returns the children of a given node in the three
```

<a id="sym-481802"></a>

## SMetaHumanIdentityPartsEditor::HandleIdentityTreeSelectionChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 222 · prototype

```
void SMetaHumanIdentityPartsEditor::HandleIdentityTreeSelectionChanged(TSharedPtr<FIdentityTreeNode> InItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0482.md#sym-481735)

Комментарий исходника

```
Handles selection events in the tree view
```

<a id="sym-481803"></a>

## SMetaHumanIdentityPartsEditor::HandleIdentityTreeExpansionRecursive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 225 · prototype

```
void SMetaHumanIdentityPartsEditor::HandleIdentityTreeExpansionRecursive(TSharedRef<FIdentityTreeNode> InItem,bool bInShouldExpand)
```

[Разбор связанной реализации](symbols-0482.md#sym-481736)

Комментарий исходника

```
Handles recursive expansion on the tree widget when Shift + Click in a node
```

<a id="sym-481804"></a>

## SMetaHumanIdentityPartsEditor::HandleIdentityFilterTextChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 228 · prototype

```
void SMetaHumanIdentityPartsEditor::HandleIdentityFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0482.md#sym-481744)

Комментарий исходника

```
Handles a change in the text used to filter the tree view
```

<a id="sym-481805"></a>

## SMetaHumanIdentityPartsEditor::HandleIdentityTreeDeleteSelectedNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 231 · prototype

```
void SMetaHumanIdentityPartsEditor::HandleIdentityTreeDeleteSelectedNode()
```

[Разбор связанной реализации](symbols-0482.md#sym-481737)

Комментарий исходника

```
Handles deleting the selected node in the Identity tree view
```

<a id="sym-481806"></a>

## SMetaHumanIdentityPartsEditor::HandleIdentityPoseCaptureDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 234 · prototype

```
void SMetaHumanIdentityPartsEditor::HandleIdentityPoseCaptureDataChanged(bool bInResetRanges,class UMetaHumanIdentityPose * InIdentityPose)
```

[Разбор связанной реализации](symbols-0482.md#sym-481753)

Комментарий исходника

```
Handles a change in the capture data used for the given pose
```

<a id="sym-481807"></a>

## SMetaHumanIdentityPartsEditor::HandleFocusToSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 237 · prototype

```
void SMetaHumanIdentityPartsEditor::HandleFocusToSelection()
```

[Разбор связанной реализации](symbols-0482.md#sym-481754)

Комментарий исходника

```
Handles focusing on the current selected item in the tree view
```

<a id="sym-481808"></a>

## SMetaHumanIdentityPartsEditor::HandleIdentityTreeContextMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 240 · prototype

```
TSharedPtr<SWidget> SMetaHumanIdentityPartsEditor::HandleIdentityTreeContextMenu()
```

[Разбор связанной реализации](symbols-0482.md#sym-481738)

Комментарий исходника

```
Creates the context menu for a node in the Identity tree view
```

<a id="sym-481809"></a>

## SMetaHumanIdentityPartsEditor::HandleSceneComponentClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 243 · prototype

```
void SMetaHumanIdentityPartsEditor::HandleSceneComponentClicked(const class UPrimitiveComponent * InSceneComponent)
```

[Разбор связанной реализации](symbols-0482.md#sym-481741)

Комментарий исходника

```
Handles a click in a scene component in the viewport
```

<a id="sym-481810"></a>

## SMetaHumanIdentityPartsEditor::ClearIdentityTreeFilter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 246 · prototype

```
void SMetaHumanIdentityPartsEditor::ClearIdentityTreeFilter(TSharedRef<FIdentityTreeNode> InNode)
```

[Разбор связанной реализации](symbols-0482.md#sym-481742)

Комментарий исходника

```
Recursively set all nodes to be visible in the tree view.
```

<a id="sym-481811"></a>

## SMetaHumanIdentityPartsEditor::FilterIdentityTree

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 249 · prototype

```
bool SMetaHumanIdentityPartsEditor::FilterIdentityTree(TSharedRef<FIdentityTreeNode> InNode,const FString & InFilterString)
```

[Разбор связанной реализации](symbols-0482.md#sym-481743)

Комментарий исходника

```
Recursively filter nodes from the tree view based on the given filter string
```

<a id="sym-481812"></a>

## SMetaHumanIdentityPartsEditor::SelectAndExpandIdentityTreeNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 252 · prototype

```
void SMetaHumanIdentityPartsEditor::SelectAndExpandIdentityTreeNode(TSharedRef<FIdentityTreeNode> InNode)
```

[Разбор связанной реализации](symbols-0482.md#sym-481745)

Комментарий исходника

```
Select and expand to the given node in the tree view
```

<a id="sym-481813"></a>

## SMetaHumanIdentityPartsEditor::IdentityPartOfClassExists

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 255 · prototype

```
bool SMetaHumanIdentityPartsEditor::IdentityPartOfClassExists(TSubclassOf<class UMetaHumanIdentityPart> InIdentityPartClass) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481746)

Комментарий исходника

```
Returns true if a part of the given class exists in the treeview
```

<a id="sym-481814"></a>

## SMetaHumanIdentityPartsEditor::CanAddIdentityPartOfClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 258 · prototype

```
bool SMetaHumanIdentityPartsEditor::CanAddIdentityPartOfClass(TSubclassOf<class UMetaHumanIdentityPart> InIdentityPartClass) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481747)

Комментарий исходника

```
Returns true if a part of the given class can be added to the Identity being edited
```

<a id="sym-481815"></a>

## SMetaHumanIdentityPartsEditor::CanAddIdentityPoseOfClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 261 · prototype

```
bool SMetaHumanIdentityPartsEditor::CanAddIdentityPoseOfClass(TSubclassOf<class UMetaHumanIdentityPose> InIdentityPoseClass,EIdentityPoseType InPoseType) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481748)

Комментарий исходника

```
Returns true if a pose of the given class and type can be added to the Identity being edited
```

<a id="sym-481816"></a>

## SMetaHumanIdentityPartsEditor::CanDeleteSelectedIdentityTreeNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 264 · prototype

```
bool SMetaHumanIdentityPartsEditor::CanDeleteSelectedIdentityTreeNode() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481749)

Комментарий исходника

```
Returns true if the selected node in the Identity tree view can be deleted
```

<a id="sym-481817"></a>

## SMetaHumanIdentityPartsEditor::CanFocusToSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 267 · prototype

```
bool SMetaHumanIdentityPartsEditor::CanFocusToSelection() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481750)

Комментарий исходника

```
Returns true if the current selected node in the tree view can focus on the viewport, i.e., if it has a scene component
```

<a id="sym-481818"></a>

## SMetaHumanIdentityPartsEditor::IsIdentityTreeValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 270 · prototype

```
bool SMetaHumanIdentityPartsEditor::IsIdentityTreeValid() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481752)

Комментарий исходника

```
Returns true if the Identity tree has its root node created
```

<a id="sym-481819"></a>

## SMetaHumanIdentityPartsEditor::GetIdentityRootNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 273 · prototype

```
TSharedRef<FIdentityTreeNode> SMetaHumanIdentityPartsEditor::GetIdentityRootNode() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481755)

Комментарий исходника

```
Returns the root node of in the tree view
```

<a id="sym-481820"></a>

## SMetaHumanIdentityPartsEditor::GetIdentity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 276 · prototype

```
class:UMetaHumanIdentity * SMetaHumanIdentityPartsEditor::GetIdentity() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481756)

Комментарий исходника

```
Returns a pointer to the Identity we are editing which is stored in the root node of the tree
```

<a id="sym-481821"></a>

## SMetaHumanIdentityPartsEditor::GetPreviewScene

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 279 · prototype

```
class:FPreviewScene * SMetaHumanIdentityPartsEditor::GetPreviewScene() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481757)

Комментарий исходника

```
Returns a pointer to the preview scene where scene components are being displayed
```

<a id="sym-481822"></a>

## SMetaHumanIdentityPartsEditor::FindIdentityPartNodeByClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 282 · prototype

```
TSharedPtr<FIdentityTreeNode> SMetaHumanIdentityPartsEditor::FindIdentityPartNodeByClass(TSubclassOf<class UMetaHumanIdentityPart> InIdentityPart,const TSharedRef<FIdentityTreeNode> & InNode) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481758)

Комментарий исходника

```
Recursively looks for a Identity Part of the given class
```

<a id="sym-481823"></a>

## SMetaHumanIdentityPartsEditor::FindIdentityTreeNode

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 285 · prototype

```
TSharedPtr<FIdentityTreeNode> SMetaHumanIdentityPartsEditor::FindIdentityTreeNode(const UObject * InObject,const TSharedRef<FIdentityTreeNode> & InNode) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481759)

Комментарий исходника

```
Recursively looks for a node that holds the given UObject
```

<a id="sym-481824"></a>

## SMetaHumanIdentityPartsEditor::FindIdentityNodeByComponentId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 288 · prototype

```
TSharedPtr<FIdentityTreeNode> SMetaHumanIdentityPartsEditor::FindIdentityNodeByComponentId(EIdentityTreeNodeIdentifier InComponenetIdentifier,const TSharedRef<FIdentityTreeNode> & InNode) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481760)

Комментарий исходника

```
Recursively looks for a node holding the given component identifier
```

<a id="sym-481825"></a>

## SMetaHumanIdentityPartsEditor::UpdateSceneComponentVisiblity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPartsEditor.h, строка 291 · prototype

```
void SMetaHumanIdentityPartsEditor::UpdateSceneComponentVisiblity()
```

[Разбор связанной реализации](symbols-0482.md#sym-481761)

Комментарий исходника

```
Update the scene component visibility for identity. Triggers an update on the viewport client
```

<a id="sym-481826"></a>

## SMetaHumanIdentityPromotedFramesEditor::PromotedFramesTimelineBackgroundBrush

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 34 · prototype

```
const FSlateColorBrush SMetaHumanIdentityPromotedFramesEditor::PromotedFramesTimelineBackgroundBrush(FStyleColors::Panel)
```

Реализация для этой записи пока не установлена.

<a id="sym-481827"></a>

## SPromotedFrameButton::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 53 · function

```
SPromotedFrameButton::SLATE_BEGIN_ARGS(SPromotedFrameButton)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-481828"></a>

## SPromotedFrameButton::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 56 · function

```
SPromotedFrameButton::SLATE_ARGUMENT(UMetaHumanIdentityPromotedFrame *,PromotedFrame)
```

Границы Ctags · строки 56–163

```
77 Записывает в PromotedFrame значение InArgs._PromotedFrame
78 Записывает в PromotedFrameIndex значение InArgs._Index
80 Записывает в OnIdentityPromotedFrameGetSelectedIndexDelegate значение InArgs._OnIdentityPromotedFrameGetSelectedIndex
81 Записывает в OnIdentityPromotedFrameCheckStateChangedDelegate значение InArgs._OnIdentityPromotedFrameCheckStateChanged
82 Записывает в OnIdentityPromotedFrameGetContextMenuDelegate значение InArgs._OnIdentityPromotedFrameGetContentMenu
83 Записывает в OnIdentityPromotedFrameFrontViewSelectedDelegate значение InArgs._OnIdentityPromotedFrameFrontViewToggled
85 Вызывает check(PromotedFrame.IsValid())
86 Вызывает check(PromotedFrameIndex != INDEX_NONE)
87 Вызывает check(OnIdentityPromotedFrameGetSelectedIndexDelegate.IsBound())
88 Вызывает check(OnIdentityPromotedFrameCheckStateChangedDelegate.IsBound())
93 Записывает в ToggleButtonStyle значение FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckBox")
96 Объявляет — FButtonStyle NameAreaButtonStyle = FAppStyle::GetWidgetStyle<FButtonStyle>("DetailsView.NameAreaButton");
97 Объявляет — FSlateBrush UncheckedBrush = NameAreaButtonStyle.Normal;
98 Объявляет — FSlateBrush HoverBrush = NameAreaButtonStyle.Hovered;
99 Вызывает ToggleButtonStyle.SetUncheckedImage(UncheckedBrush)
100 Вызывает ToggleButtonStyle.SetUncheckedHoveredImage(HoverBrush)
103 Вызывает SCheckBox::Construct( SCheckBox::FArguments() .Style(&ToggleButtonStyle) .HAlign(HAlign_Fill) .IsChecked_Lambda([this]() { return IsSelected() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ) .OnCheckStateChanged(this, &SPromotedFrameButton::HandlePromotedFrameCheckStateChanged) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(this, &SPromotedFrameButton::GetButtonLockIcon) .ToolTipText(TAttribute<FText>::CreateSP(this, &SPromotedFrameButton::GetLockIconTooltip)) //separate tooltip for the lock icon, to explain the locked states .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .Padding(0.5f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FMetaHumanIdentityStyle::Get().GetBrush("Identity.PromotedFrames.Front")) .ToolTipText(LOCTEXT("PromotedFrameButtonFrontIconTooltip", "This frame is marked as Front Frame")) .Visibility_Lambda([this]() { return GetPromotedFrameIsFrontView() ? EVisibility::Visible : EVisibility::Hidden; }) ] + SHorizontalBox::Slot() .Padding(0.5f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(PromotedFrameLabel, SInlineEditableTextBlock) .Text(this, &SPromotedFrameButton::GetPromotedFrameLabel) .OnTextCommitted(this, &SPromotedFrameButton::HandlePromotedFrameLabelCommitted) ] + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .ToolTipText(this, &SPromotedFrameButton::GetTrackingTooltipText) .Image(this, &SPromotedFrameButton::GetTrackingIcon) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] )
```

<a id="sym-481829"></a>

## SPromotedFrameButton::SLATE_ARGUMENT::__anon237bce830102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 108 · function

```
SPromotedFrameButton::SLATE_ARGUMENT::__anon237bce830102()
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [this]
109 Возвращает IsSelected() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-481830"></a>

## SPromotedFrameButton::SLATE_ARGUMENT::__anon237bce830202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 137 · function

```
SPromotedFrameButton::SLATE_ARGUMENT::__anon237bce830202()
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [this]
138 Возвращает GetPromotedFrameIsFrontView() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-481831"></a>

## SPromotedFrameButton::OnMouseButtonDoubleClick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 165 · function

```
FReply SPromotedFrameButton::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 165–175

```
167 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
169   Вызывает RenamePromotedFrame()
171   Возвращает FReply::Handled()
174 Возвращает SCheckBox::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
```

<a id="sym-481832"></a>

## SPromotedFrameButton::OnMouseButtonUp

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 177 · function

```
FReply SPromotedFrameButton::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 177–191

```
179 Если (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
181   Если (OnIdentityPromotedFrameGetContextMenuDelegate.IsBound())
183     Объявляет — TSharedRef<SWidget> ContextMenuContents = OnIdentityPromotedFrameGetContextMenuDelegate.Execute(PromotedFrameIndex);
184     Объявляет — FWidgetPath WidgetPath = InMouseEvent.GetEventPath() != nullptr ? *InMouseEvent.GetEventPath() : FWidgetPath{};
185     Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, ContextMenuContents, InMouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
186     Возвращает FReply::Handled()
190 Возвращает SCheckBox::OnMouseButtonUp(InMyGeometry, InMouseEvent)
```

<a id="sym-481833"></a>

## SPromotedFrameButton::SetPromotedFrameIndex

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 193 · function

```
void SPromotedFrameButton::SetPromotedFrameIndex(int32 InNewIndex)
```

AST · строки 193–199

```
195 Если (PromotedFrameIndex != InNewIndex)
197   Записывает в PromotedFrameIndex значение InNewIndex
```

<a id="sym-481834"></a>

## SPromotedFrameButton::GetPromotedFrameLabel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 201 · function

```
FText SPromotedFrameButton::GetPromotedFrameLabel() const
```

AST · строки 201–212

```
203 Если (PromotedFrame.IsValid())
205   Если (!PromotedFrame->FrameName.IsEmptyOrWhitespace())
207     Возвращает PromotedFrame->FrameName
211 Возвращает FText::Format(LOCTEXT("PromotedFrameLabel", "Frame {0}"), { PromotedFrameIndex })
```

<a id="sym-481835"></a>

## SPromotedFrameButton::GetPromotedFrameTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 214 · function

```
FText SPromotedFrameButton::GetPromotedFrameTooltip() const
```

AST · строки 214–247

```
216 Объявляет — FText PromotedFrameTitleTooltip = LOCTEXT("PromotedFrameButtonTitleTooltip", "Promoted Frame");
217 Если (PromotedFrame->bIsFrontView)
219   Записывает в PromotedFrameTitleTooltip значение FText::Format(LOCTEXT("PromotedFrameButtonFrontViewSufix", "{0} (Front View)"), PromotedFrameTitleTooltip)
222 Объявляет — FText PromotedFrameDescriptionTooltip;
223 Объявляет — FText PromotedFrameDescriptionMoreOptions = LOCTEXT("PromotedFrameButtonTooltipMoreOptions", "Right-click to see more options in the context-menu.");
224 Если (!IsSelected())
226   Записывает в PromotedFrameDescriptionTooltip значение LOCTEXT("PromotedFrameButtonNonActiveDescriptionTooltip", "Click to make this Promoted Frame active and show it in the viewport.")
228 Иначе
230   Записывает в PromotedFrameDescriptionTooltip значение LOCTEXT("PromotedFrameButtonActiveDescriptionTooltip", "This Promoted Frame is currently active.")
231   Если (PromotedFrame->IsA<UMetaHumanIdentityCameraFrame>())
233     Если (PromotedFrame->bIsNavigationLocked)
235       Записывает в PromotedFrameDescriptionTooltip значение LOCTEXT("PromotedFrameButtonActiveNavigationLockedTooltip", "This Promoted Frame is currently active and navigation is locked to 2D,\nso if the frame is tracked, Marker curves can be edited.")
237     Иначе
239       Записывает в PromotedFrameDescriptionMoreOptions значение FText::Format(LOCTEXT("PromotedFrameButtonActiveDescriptionMoreOptions", "{0}\nLock Camera in that menu locks the navigation to 2D mode\nand enables Marker curve editing."), PromotedFrameDescriptionMoreOptions)
242   Иначе
243     Записывает в PromotedFrameDescriptionTooltip значение LOCTEXT("PromotedFrameButtonActiveLockedTooltip", "This Promoted Frame is currently active.")
246 Возвращает FText::Format(LOCTEXT("PromotedFrameButtonTooltipFormatting", "{0}\n\n{1}"), PromotedFrameTitleTooltip, PromotedFrameDescriptionTooltip)
```

<a id="sym-481836"></a>

## SPromotedFrameButton::GetPromotedFrameIsFrontView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 249 · function

```
bool SPromotedFrameButton::GetPromotedFrameIsFrontView() const
```

AST · строки 249–256

```
251 Если (PromotedFrame.IsValid())
253   Возвращает PromotedFrame->bIsFrontView
255 Возвращает false
```

<a id="sym-481837"></a>

## SPromotedFrameButton::RenamePromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 258 · function

```
void SPromotedFrameButton::RenamePromotedFrame()
```

AST · строки 258–264

```
260 Если (PromotedFrameLabel.IsValid())
262   Вызывает PromotedFrameLabel->EnterEditingMode()
```

<a id="sym-481838"></a>

## SPromotedFrameButton::TogglePromotedFrameAsFront

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 266 · function

```
void SPromotedFrameButton::TogglePromotedFrameAsFront()
```

AST · строки 266–272

```
268 Если (PromotedFrame.IsValid())
270   Вызывает OnIdentityPromotedFrameFrontViewSelectedDelegate.ExecuteIfBound(PromotedFrame.Get())
```

<a id="sym-481839"></a>

## SPromotedFrameButton::GetPromotedFrameIndex

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 274 · function

```
int32 SPromotedFrameButton::GetPromotedFrameIndex()
```

AST · строки 274–277

```
276 Возвращает PromotedFrameIndex
```

<a id="sym-481840"></a>

## SPromotedFrameButton::GetPromotedFrameNumber

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 279 · function

```
int32 SPromotedFrameButton::GetPromotedFrameNumber()
```

AST · строки 279–288

```
281 Объявляет — int32 Number = INDEX_NONE;
282 Если (UMetaHumanIdentityFootageFrame* FootageFrame = Cast<UMetaHumanIdentityFootageFrame>(PromotedFrame))
284   Записывает в Number значение FootageFrame->FrameNumber
287 Возвращает Number
```

<a id="sym-481841"></a>

## SPromotedFrameButton::IsSelected

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 292 · function

```
bool SPromotedFrameButton::IsSelected() const
```

AST · строки 292–296

```
294 Объявляет — const int32 SelectedIndex = OnIdentityPromotedFrameGetSelectedIndexDelegate.Execute();
295 Возвращает SelectedIndex != INDEX_NONE && SelectedIndex == PromotedFrameIndex
```

<a id="sym-481842"></a>

## SPromotedFrameButton::GetButtonLockIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 298 · function

```
const FSlateBrush * SPromotedFrameButton::GetButtonLockIcon() const
```

AST · строки 298–327

```
300 Если (PromotedFrame.IsValid())
302   Если (PromotedFrame->IsA<UMetaHumanIdentityCameraFrame>())
304     Если (PromotedFrame->IsNavigationLocked())
306       Возвращает FMetaHumanIdentityStyle::Get().GetBrush("Identity.PromotedFrames.CameraLocked")
308     Иначе
310       Возвращает FMetaHumanIdentityStyle::Get().GetBrush("Identity.PromotedFrames.Camera")
313   Иначе
315     Если (PromotedFrame->IsNavigationLocked())
317       Возвращает FMetaHumanIdentityStyle::Get().GetBrush("Identity.PromotedFrames.FrameLocked")
319     Иначе
321       Возвращает FAppStyle::Get().GetBrush("Icons.Unlock")
326 Возвращает FAppStyle::GetNoBrush()
```

<a id="sym-481843"></a>

## SPromotedFrameButton::GetTrackingIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 329 · function

```
const FSlateBrush * SPromotedFrameButton::GetTrackingIcon() const
```

AST · строки 329–343

```
331 Если (PromotedFrame.IsValid())
333   Если (PromotedFrame->IsTrackingManually())
335     Возвращает FAppStyle::GetNoBrush()
337   Иначе
339     Возвращает FMetaHumanIdentityStyle::Get().GetBrush("Identity.PromotedFrames.Autotracked")
342 Возвращает FAppStyle::GetNoBrush()
```

<a id="sym-481844"></a>

## SPromotedFrameButton::GetTrackingTooltipText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 345 · function

```
FText SPromotedFrameButton::GetTrackingTooltipText() const
```

AST · строки 345–355

```
347 Если (PromotedFrame.IsValid())
349   Если (!PromotedFrame->IsTrackingManually())
351     Возвращает LOCTEXT("PromotedFrameNavigationTrackingIconTooltip", "This frame is auto-tracked\n\nUse right-click context menu to turn auto-tracking off")
354 Возвращает FText()
```

<a id="sym-481845"></a>

## SPromotedFrameButton::GetLockIconTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 357 · function

```
FText SPromotedFrameButton::GetLockIconTooltip() const
```

AST · строки 357–387

```
359 Если (PromotedFrame.IsValid())
361   Если (PromotedFrame->IsA<UMetaHumanIdentityCameraFrame>())
363     Если (PromotedFrame->IsNavigationLocked())
365       Возвращает LOCTEXT("PromotedFrameNavigationIconCameraLockedTooltip", "Navigation for this frame is in 2D mode and locked to the promoted camera view,\nso if the frame is tracked, the Marker Curves can be edited.")
367     Иначе
369       Объявляет — FText NavigationTooltip = LOCTEXT("PromotedFrameNavigationIconCameraUnlockedTooltip", "Navigation for this frame is in 3D mode.");
370       Объявляет — FText EnableEditing = LOCTEXT("PromotedFrameNavigationIconCameraUnlockedEditCurvesTooltip", "To enable editing of Marker Curves, lock the navigation to 2D mode by selecting a Promoted Frame,\nand then choose Lock Camera option in the right-click context menu of the selected frame.");
371       Объявляет — FText ShowCurvesTooltip = LOCTEXT("PromotedFrameNavigationIconCameraUnlockedShowCurvesTooltip", "NOTE: The Marker Curves are only shown when in Single View Mix Mode of AB Viewport,\nfor frames that have been tracked.");
372       Если (IsSelected())
374         Записывает в EnableEditing значение LOCTEXT("PromotedFrameNavigationIconCameraUnlockedAlreadySelectedTooltip", "To enable editing of Marker Curves in this Promoted Frame, lock the navigation to 2D mode\nby using Lock Camera option in the right-click context menu.")
377       Возвращает FText::Format(LOCTEXT("PromotedFrameNavigationFormattingTooltip", "{0}\n{1}\n{2}"), NavigationTooltip, EnableEditing, ShowCurvesTooltip)
380   Иначе
382     Возвращает LOCTEXT("PromotedFrameNavigationIconFrameLockedTooltip", "Footage Capture Data automaticaly tracks the active frame and locks the navigation for the frame to 2D mode\nThe Marker Curves are shown and can be edited in Single View Mix Mode of AB Viewport.")
386 Возвращает FText()
```

<a id="sym-481846"></a>

## SPromotedFrameButton::HandlePromotedFrameCheckStateChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 389 · function

```
void SPromotedFrameButton::HandlePromotedFrameCheckStateChanged(ECheckBoxState InCheckedState)
```

AST · строки 389–395

```
391 Если (PromotedFrame.IsValid())
393   Вызывает OnIdentityPromotedFrameCheckStateChangedDelegate.ExecuteIfBound(PromotedFrame.Get(), PromotedFrameIndex)
```

<a id="sym-481847"></a>

## SPromotedFrameButton::HandlePromotedFrameLabelCommitted

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 397 · function

```
void SPromotedFrameButton::HandlePromotedFrameLabelCommitted(const FText & InNewText,ETextCommit::Type)
```

AST · строки 397–405

```
399 Если (PromotedFrame.IsValid())
401   Объявляет — const FScopedTransaction Transaction(LOCTEXT("EditFrameNameTransactionLabel", "Edit Frame Name"));
402   Вызывает PromotedFrame->Modify()
403   Записывает в PromotedFrame->FrameName значение InNewText
```

<a id="sym-481848"></a>

## SMetaHumanIdentityPromotedFramesEditor::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 441 · function

```
void SMetaHumanIdentityPromotedFramesEditor::Construct(const FArguments & InArgs)
```

AST · строки 441–603

```
443 Записывает в Identity значение InArgs._Identity
444 Записывает в ViewportClient значение InArgs._ViewportClient
445 Записывает в CommandList значение InArgs._CommandList
446 Записывает в FrameRange значение InArgs._FrameRange
447 Записывает в IsCurrentFrameValid значение InArgs._IsCurrentFrameValid
448 Записывает в IsTrackingCurrentFrame значение InArgs._IsTrackingCurrentFrame
449 Записывает в OnPromotedFrameSelectionChangedDelegate значение InArgs._OnPromotedFrameSelectionChanged
450 Записывает в OnPromotedFrameAddedDelegate значение InArgs._OnPromotedFrameAdded
451 Записывает в OnPromotedFrameRemovedDelegate значение InArgs._OnPromotedFrameRemoved
452 Записывает в OnPromotedFrameNavigationLockedChangedDelegate значение InArgs._OnPromotedFrameNavigationLockedChanged
453 Записывает в OnPromotedFrameTrackingModeChangedDelegate значение InArgs._OnPromotedFrameTrackingModeChanged
455 Вызывает check(ViewportClient)
456 Вызывает check(CommandList)
458 Вызывает BindCommands()
460 Записывает в IndexHolder значение NewObject<USelectedPromotedFrameIndexHolder>(GetTransientPackage(), NAME_None, RF_Transient | RF_Transactional)
461 Вызывает IndexHolder->AddToRoot()
463 Объявляет — const FButtonStyle RoundButtonStyle = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton");
465 Операция — ChildSlot [ SNew(SHorizontalBox) //Promote Frame + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 1.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "DetailsView.NameAreaButton") .OnClicked_Lambda([this] { CommandList->TryExecuteAction(FMetaHumanIdentityEditorCommands::Get().PromoteFrame.ToSharedRef()); return FReply::Handled(); }) .IsEnabled(this, &SMetaHumanIdentityPromotedFramesEditor::CanAddPromotedFrame) [ SNew(SImage) .Image(FMetaHumanIdentityStyle::Get().GetBrush("Identity.PromotedFrames.PromoteFrameOnTimeline")) .ColorAndOpacity(FSlateColor::UseForeground()) ] .ToolTipText(this, &SMetaHumanIdentityPromotedFramesEditor::GetPromoteFrameButtonTooltip) ] //Demote Frame + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 1.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "DetailsView.NameAreaButton") .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([this] { CommandList->TryExecuteAction(FMetaHumanIdentityEditorCommands::Get().DemoteFrame.ToSharedRef()); return FReply::Handled(); }) .IsEnabled(this, &SMetaHumanIdentityPromotedFramesEditor::IsSelectionValid) [ SNew(SImage) .Image(FMetaHumanIdentityStyle::Get().GetBrush("Identity.PromotedFrames.DemoteFrameOnTimeline")) ] .ToolTipText(this, &SMetaHumanIdentityPromotedFramesEditor::GetDemoteFrameButtonTooltip) ] //Free Roaming Camera + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(1.0f, 1.5f) //using 1.5 vertically because toggle button when pressed enlarges a bit [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .WidthOverride(64.0f) [ SNew(SCheckBox) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckBox")) .IsChecked(this, &SMetaHumanIdentityPromotedFramesEditor::IsFreeRoamingCameraButtonCheckedHandler) .OnCheckStateChanged(this, &SMetaHumanIdentityPromotedFramesEditor::OnFreeRoamingCameraCheckStateChangedHandler) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(64.0f) .HeightOverride(32.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FMetaHumanIdentityStyle::Get().GetBrush("Identity.PromotedFrames.CameraFreeRoam")) ] ] .ToolTipText_Lambda([this]()->FText { FText CameraFreeRoamingMode = LOCTEXT("CameraFreeRoamingModeTooltip", "Free Roaming Camera Mode"); if (this->IsSelectionValid()) { return FText::Format(LOCTEXT("FreeRoamInactiveTooltip", "{0} (Inactive)\nClick to switch camera to Free Roaming mode"), CameraFreeRoamingMode); } else { FText CameraFreeRoamingModeActive = LOCTEXT("CameraInFreeRoamingModeActiveTooltip", "(Active)"); if (PromotedFramesContainer->NumSlots() > 0) { return FText::Format(LOCTEXT("FreeRoamSomePromotedFramesTooltip", "{0} {1}\nClick on any Promoted Frame on the right to set the Viewport camera to it"), CameraFreeRoamingMode, CameraFreeRoamingModeActive); } else { return FText::Format(LOCTEXT("FreeRoamNoPromotedFramesTooltip", "{0} {1}\nUse the '+' button on the left to add Promoted Frames to the Promoted Frames Timeline\nand then click on any Promoted Frame button that appears on the left to leave Free Roaming mode"), CameraFreeRoamingMode, CameraFreeRoamingModeActive); } } }) ] ] //Promoted Frames Timeline + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .Padding(1.0f, 1.5f) //using 1.5 vertically because toggle button when pressed enlarges a bit [ //need an overlay so we can show the tooltip on hover above the empty timeline SNew(SOverlay) +SOverlay::Slot() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SImage) .Image(&PromotedFramesTimelineBackgroundBrush) .ToolTipText_Lambda([this]()->FText { if (this->PromotedFramesContainer->NumSlots() == 0) { return LOCTEXT("PromotedFramesPanelEmptyTooltip", "Promoted Frames Timeline\n\nUse '+' button on the left to create a new Promoted Frame from the current camera view."); } else { return LOCTEXT("PromotedFramesPanelNonEmptyTooltip", "This is the Promoted Frames Timeline"); } }) ] + SOverlay::Slot() .HAlign(EHorizontalAlignment::HAlign_Fill) [ // TODO: A simple HorizontalBox might not be the best container for a large number of Promoted Frame. Look for a better solution SAssignNew(PromotedFramesContainer, SHorizontalBox) ] ] ]
598 Вызывает ViewportClient->OnCameraMovedDelegate.AddSP(this, &SMetaHumanIdentityPromotedFramesEditor::HandleViewportCameraMoved)
599 Вызывает ViewportClient->OnCameraStoppedDelegate.AddSP(this, &SMetaHumanIdentityPromotedFramesEditor::HandleViewportCameraStopped)
600 Вызывает ViewportClient->OnShouldUnlockNavigationDelegate.BindSP(this, &SMetaHumanIdentityPromotedFramesEditor::HandleShouldUnlockNavigation)
601 Вызывает ViewportClient->OnGetSelectedPromotedFrameDelegate.BindSP(this, &SMetaHumanIdentityPromotedFramesEditor::GetSelectedPromotedFrame)
602 Вызывает Identity->ViewportSettings->OnSettingsChangedDelegate.AddSP(this, &SMetaHumanIdentityPromotedFramesEditor::HandleViewportSettingsChanged)
```

<a id="sym-481849"></a>

## SMetaHumanIdentityPromotedFramesEditor::Construct::__anon237bce830302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 478 · function

```
SMetaHumanIdentityPromotedFramesEditor::Construct::__anon237bce830302
```

Лямбда AST · строки 478–481

```
477 Захват лямбды — [this]
479 Вызывает CommandList->TryExecuteAction(FMetaHumanIdentityEditorCommands::Get().PromoteFrame.ToSharedRef())
480 Возвращает FReply::Handled()
```

<a id="sym-481850"></a>

## SMetaHumanIdentityPromotedFramesEditor::Construct::__anon237bce830402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 502 · function

```
SMetaHumanIdentityPromotedFramesEditor::Construct::__anon237bce830402
```

Лямбда AST · строки 502–505

```
501 Захват лямбды — [this]
503 Вызывает CommandList->TryExecuteAction(FMetaHumanIdentityEditorCommands::Get().DemoteFrame.ToSharedRef())
504 Возвращает FReply::Handled()
```

<a id="sym-481851"></a>

## SMetaHumanIdentityPromotedFramesEditor::Construct::__anon237bce830502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 542 · function

```
FText SMetaHumanIdentityPromotedFramesEditor::Construct::__anon237bce830502()
```

Лямбда AST · строки 542–560

```
541 Захват лямбды — [this]
543 Объявляет — FText CameraFreeRoamingMode = LOCTEXT("CameraFreeRoamingModeTooltip", "Free Roaming Camera Mode");
544 Если (this->IsSelectionValid())
546   Возвращает FText::Format(LOCTEXT("FreeRoamInactiveTooltip", "{0} (Inactive)\nClick to switch camera to Free Roaming mode"), CameraFreeRoamingMode)
548 Иначе
550   Объявляет — FText CameraFreeRoamingModeActive = LOCTEXT("CameraInFreeRoamingModeActiveTooltip", "(Active)");
551   Если (PromotedFramesContainer->NumSlots() > 0)
553     Возвращает FText::Format(LOCTEXT("FreeRoamSomePromotedFramesTooltip", "{0} {1}\nClick on any Promoted Frame on the right to set the Viewport camera to it"), CameraFreeRoamingMode, CameraFreeRoamingModeActive)
555   Иначе
557     Возвращает FText::Format(LOCTEXT("FreeRoamNoPromotedFramesTooltip", "{0} {1}\nUse the '+' button on the left to add Promoted Frames to the Promoted Frames Timeline\nand then click on any Promoted Frame button that appears on the left to leave Free Roaming mode"), CameraFreeRoamingMode, CameraFreeRoamingModeActive)
```

<a id="sym-481852"></a>

## SMetaHumanIdentityPromotedFramesEditor::Construct::__anon237bce830602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 577 · function

```
FText SMetaHumanIdentityPromotedFramesEditor::Construct::__anon237bce830602()
```

Лямбда AST · строки 577–586

```
576 Захват лямбды — [this]
578 Если (this->PromotedFramesContainer->NumSlots() == 0)
580   Возвращает LOCTEXT("PromotedFramesPanelEmptyTooltip", "Promoted Frames Timeline\n\nUse '+' button on the left to create a new Promoted Frame from the current camera view.")
582 Иначе
584   Возвращает LOCTEXT("PromotedFramesPanelNonEmptyTooltip", "This is the Promoted Frames Timeline")
```

<a id="sym-481853"></a>

## SMetaHumanIdentityPromotedFramesEditor::~SMetaHumanIdentityPromotedFramesEditor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 605 · function

```
SMetaHumanIdentityPromotedFramesEditor::~SMetaHumanIdentityPromotedFramesEditor()
```

Передаёт управление IndexHolder->RemoveFromRoot без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 605–609

```
608 Вызывает IndexHolder->RemoveFromRoot()
```

<a id="sym-481854"></a>

## SMetaHumanIdentityPromotedFramesEditor::IsFreeRoamingCameraButtonCheckedHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 611 · function

```
ECheckBoxState SMetaHumanIdentityPromotedFramesEditor::IsFreeRoamingCameraButtonCheckedHandler() const
```

AST · строки 611–616

```
615 Возвращает IsSelectionValid() ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-481855"></a>

## SMetaHumanIdentityPromotedFramesEditor::OnFreeRoamingCameraCheckStateChangedHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 618 · function

```
void SMetaHumanIdentityPromotedFramesEditor::OnFreeRoamingCameraCheckStateChangedHandler(ECheckBoxState InCheckState)
```

AST · строки 618–623

```
620 Если (InCheckState == ECheckBoxState::Checked)
621   Вызывает ClearSelection()
```

<a id="sym-481856"></a>

## SMetaHumanIdentityPromotedFramesEditor::OnCheckStateChangedHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 625 · function

```
void SMetaHumanIdentityPromotedFramesEditor::OnCheckStateChangedHandler(ECheckBoxState InCheckState)
```

AST · строки 625–630

```
627 Если (InCheckState == ECheckBoxState::Checked)
628   Вызывает ClearSelection()
```

<a id="sym-481857"></a>

## SMetaHumanIdentityPromotedFramesEditor::SetIdentityPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 632 · function

```
void SMetaHumanIdentityPromotedFramesEditor::SetIdentityPose(UMetaHumanIdentityPose * InPose)
```

AST · строки 632–669

```
634 Если (IdentityPose != InPose)
636   Вызывает RemoveAllPromotedFrameButtons()
638   Если (IdentityPose != nullptr)
641     Вызывает IdentityPose->OnCaptureDataChanged().RemoveAll(this)
645   Записывает в IdentityPose значение InPose
647   Если (IdentityPose != nullptr)
649     Вызывает IdentityPose->OnCaptureDataChanged().AddSP(this, &SMetaHumanIdentityPromotedFramesEditor::HandleIdentityPoseCaptureDataChanged)
651     Перебор — for (UMetaHumanIdentityPromotedFrame* PromotedFrame : IdentityPose->PromotedFrames)
653       Вызывает RegisterPromotedFrameCameraTransformChange(PromotedFrame)
657   Вызывает AddAllPromotedFrameButtons()
660   Если (Identity.IsValid() && IdentityPose.IsValid())
662     Вызывает SetSelection(Identity->ViewportSettings->GetSelectedPromotedFrame(IdentityPose->PoseType), true)
664   Иначе
666     Вызывает ClearSelection()
```

<a id="sym-481858"></a>

## SMetaHumanIdentityPromotedFramesEditor::GetIdentityPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 671 · function

```
UMetaHumanIdentityPose * SMetaHumanIdentityPromotedFramesEditor::GetIdentityPose() const
```

AST · строки 671–679

```
673 Если (IdentityPose.IsValid())
675   Возвращает IdentityPose.Get()
678 Возвращает nullptr
```

<a id="sym-481859"></a>

## SMetaHumanIdentityPromotedFramesEditor::GetSelectedPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 681 · function

```
UMetaHumanIdentityPromotedFrame * SMetaHumanIdentityPromotedFramesEditor::GetSelectedPromotedFrame() const
```

AST · строки 681–689

```
683 Если (IsSelectionValid() && IdentityPose.Get() && IndexHolder && !IdentityPose->PromotedFrames.IsEmpty())
685   Возвращает IdentityPose->PromotedFrames[IndexHolder->PromotedFrameIndex]
688 Возвращает nullptr
```

<a id="sym-481860"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandleUndoOrRedoTransaction

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 691 · function

```
void SMetaHumanIdentityPromotedFramesEditor::HandleUndoOrRedoTransaction(const FTransaction * InTransaction)
```

AST · строки 691–713

```
694 Объявляет — UMetaHumanIdentityPromotedFrame* SelectedPromotedFrame = GetSelectedPromotedFrame();
697 Объявляет — const bool bRecreateButtons = IdentityPose.IsValid() && PromotedFramesContainer->NumSlots() != IdentityPose->PromotedFrames.Num();
700 Объявляет — const bool bRevertedControlVertexOnly = UndoControlVertexManipulation(InTransaction, SelectedPromotedFrame, false);
702 Если (!bRevertedControlVertexOnly && bRecreateButtons)
704   Вызывает RecreatePromotedFrameButtonsForUndoRedo(SelectedPromotedFrame)
707 Если (SelectedPromotedFrame != nullptr && !bRevertedControlVertexOnly)
710   Объявляет — constexpr bool bForceNotify = true;
711   Вызывает SetSelection(IndexHolder->PromotedFrameIndex, bForceNotify)
```

<a id="sym-481861"></a>

## SMetaHumanIdentityPromotedFramesEditor::RecreatePromotedFrameButtonsForUndoRedo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 715 · function

```
void SMetaHumanIdentityPromotedFramesEditor::RecreatePromotedFrameButtonsForUndoRedo(const UMetaHumanIdentityPromotedFrame * InSelectedPromotedFrame)
```

AST · строки 715–726

```
717 Объявляет — int32 PreviousFrameIndex = IndexHolder->PromotedFrameIndex;
719 Если (IdentityPose.IsValid())
721   Вызывает RemoveAllPromotedFrameButtons()
722   Вызывает AddAllPromotedFrameButtons()
724   Вызывает SetSelection(PreviousFrameIndex)
```

<a id="sym-481862"></a>

## SMetaHumanIdentityPromotedFramesEditor::NotifyPostChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 728 · function

```
void SMetaHumanIdentityPromotedFramesEditor::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 728–740

```
730 Если (InPropertyChangedEvent.GetNumObjectsBeingEdited() > 0)
732   Если (const UMetaHumanIdentityPromotedFrame* PromotedFrame = Cast<UMetaHumanIdentityPromotedFrame>(InPropertyChangedEvent.GetObjectBeingEdited(0)))
734     Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityPromotedFrame, bIsNavigationLocked))
736       Вызывает ViewportClient->SetNavigationLocked(PromotedFrame->IsNavigationLocked())
```

<a id="sym-481863"></a>

## SMetaHumanIdentityPromotedFramesEditor::BindCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 742 · function

```
void SMetaHumanIdentityPromotedFramesEditor::BindCommands()
```

AST · строки 742–752

```
744 Объявляет — const FMetaHumanIdentityEditorCommands& Commands = FMetaHumanIdentityEditorCommands::Get();
746 Вызывает CommandList->MapAction(Commands.PromoteFrame, FUIAction(FExecuteAction::CreateSP(this, &SMetaHumanIdentityPromotedFramesEditor::HandleOnAddPromotedFrameClicked), FCanExecuteAction::CreateSP(this, &SMetaHumanIdentityPromotedFramesEditor::CanAddPromotedFrame)))
749 Вызывает CommandList->MapAction(Commands.DemoteFrame, FUIAction(FExecuteAction::CreateSP(this, &SMetaHumanIdentityPromotedFramesEditor::HandleOnRemovePromotedFrameClicked, static_cast<int32>(INDEX_NONE), true), FCanExecuteAction::CreateSP(this, &SMetaHumanIdentityPromotedFramesEditor::IsSelectionValid)))
```

<a id="sym-481864"></a>

## SMetaHumanIdentityPromotedFramesEditor::IsSelectionValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 754 · function

```
bool SMetaHumanIdentityPromotedFramesEditor::IsSelectionValid() const
```

AST · строки 754–757

```
756 Возвращает (IndexHolder->PromotedFrameIndex != INDEX_NONE) && (IndexHolder->PromotedFrameIndex < PromotedFramesContainer->NumSlots())
```

<a id="sym-481865"></a>

## SMetaHumanIdentityPromotedFramesEditor::AddPromotedFrameButton

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 759 · function

```
void SMetaHumanIdentityPromotedFramesEditor::AddPromotedFrameButton(UMetaHumanIdentityPromotedFrame * InPromotedFrame,int32 InIndex)
```

AST · строки 759–778

```
761 Объявляет — const int32 InsertIndex = (InIndex < PromotedFramesContainer->NumSlots()) ? InIndex : INDEX_NONE;
762 Объявляет — TSharedRef<SPromotedFrameButton> PromotedFrameButton = SNew(SPromotedFrameButton) .PromotedFrame(InPromotedFrame) .Index(InIndex) .OnIdentityPromotedFrameCheckStateChanged(this, &SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameButtonClicked) .OnIdentityPromotedFrameGetSelectedIndex_Lambda([this] { return IndexHolder->PromotedFrameIndex; }) .OnIdentityPromotedFrameGetContentMenu(this, &SMetaHumanIdentityPromotedFramesEditor::GetPromotedFrameContextMenu) .OnIdentityPromotedFrameFrontViewToggled(this, &SMetaHumanIdentityPromotedFramesEditor::HandleFrontViewToggled);
771 Вызывает PromotedFrameButton->SetToolTipText(TAttribute<FText>(PromotedFrameButton, &SPromotedFrameButton::GetPromotedFrameTooltip))
773 Операция — PromotedFramesContainer->InsertSlot(InsertIndex) .Padding(1.0f, 0.0f) [ PromotedFrameButton ]
```

<a id="sym-481866"></a>

## SMetaHumanIdentityPromotedFramesEditor::AddPromotedFrameButton::__anon237bce830702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 767 · function

```
SMetaHumanIdentityPromotedFramesEditor::AddPromotedFrameButton::__anon237bce830702
```

Лямбда AST · строки 767–767

```
767 Захват лямбды — [this]
767 Возвращает IndexHolder->PromotedFrameIndex
```

<a id="sym-481867"></a>

## SMetaHumanIdentityPromotedFramesEditor::RemovePromotedFrameButton

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 780 · function

```
void SMetaHumanIdentityPromotedFramesEditor::RemovePromotedFrameButton(int32 InIndex)
```

AST · строки 780–793

```
782 Если ((InIndex != INDEX_NONE) && (InIndex < PromotedFramesContainer->NumSlots()))
784   Вызывает PromotedFramesContainer->RemoveSlot(GetPromotedFrameButton(InIndex))
787   Цикл — for (int32 SlotIndex = InIndex; SlotIndex < PromotedFramesContainer->NumSlots(); ++SlotIndex)
790     Вызывает GetPromotedFrameButton(SlotIndex)->SetPromotedFrameIndex(SlotIndex)
```

<a id="sym-481868"></a>

## SMetaHumanIdentityPromotedFramesEditor::AddAllPromotedFrameButtons

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 795 · function

```
void SMetaHumanIdentityPromotedFramesEditor::AddAllPromotedFrameButtons()
```

AST · строки 795–825

```
797 Если (IdentityPose.IsValid() && IdentityPose->GetCaptureData() != nullptr)
799   Если (IdentityPose->GetCaptureData()->IsA(UFootageCaptureData::StaticClass()))
801     Объявляет — TArray<UMetaHumanIdentityPromotedFrame*> FramesWithinRange;
802     Объявляет — TRange<int32> PlaybackRange = FrameRange.Get();
803     Перебор — for (UMetaHumanIdentityPromotedFrame* Frame : IdentityPose->PromotedFrames)
805       Если (UMetaHumanIdentityFootageFrame* FootageFrame = Cast<UMetaHumanIdentityFootageFrame>(Frame))
807         Если (PlaybackRange.Contains(FootageFrame->FrameNumber))
809           Вызывает FramesWithinRange.Add(FootageFrame)
814     Вызывает AddButtonsForPromotedFrames(FramesWithinRange)
816   Иначе
818     Вызывает AddButtonsForPromotedFrames(IdentityPose->PromotedFrames)
821 Иначе
823   Вызывает ClearSelection()
```

<a id="sym-481869"></a>

## SMetaHumanIdentityPromotedFramesEditor::AddButtonsForPromotedFrames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 827 · function

```
void SMetaHumanIdentityPromotedFramesEditor::AddButtonsForPromotedFrames(const TArray<UMetaHumanIdentityPromotedFrame * > & InPromotedFrames)
```

AST · строки 827–847

```
829 Если (InPromotedFrames.IsEmpty())
831   Вызывает ClearSelection()
833 Иначе
835   Цикл — for (int32 PromotedFrameIndex = 0; PromotedFrameIndex < InPromotedFrames.Num(); ++PromotedFrameIndex)
837     Если (UMetaHumanIdentityPromotedFrame* PromotedFrame = InPromotedFrames[PromotedFrameIndex])
839       Вызывает AddPromotedFrameButton(PromotedFrame, PromotedFrameIndex)
841     Иначе
843       Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Trying to add invalid Promoted Frame of index %d for Pose '%ls'", PromotedFrameIndex, *IdentityPose->GetName())
```

<a id="sym-481870"></a>

## SMetaHumanIdentityPromotedFramesEditor::SetSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 849 · function

```
void SMetaHumanIdentityPromotedFramesEditor::SetSelection(int32 InIndex,bool bForceNotify)
```

AST · строки 849–880

```
851 Объявляет — const bool bSelectionChanged = IndexHolder->PromotedFrameIndex != InIndex;
853 Вызывает IndexHolder->Modify()
854 Записывает в IndexHolder->PromotedFrameIndex значение InIndex
856 Если (IsSelectionValid())
858   Объявляет — UMetaHumanIdentityPromotedFrame* PromotedFrame = GetSelectedPromotedFrame();
860   Вызывает LoadRenderingState(PromotedFrame)
862   Вызывает ViewportClient->SetNavigationLocked(PromotedFrame->bIsNavigationLocked)
863   Вызывает ViewportClient->SetCurveDataController(PromotedFrame->GetCurveDataController())
865 Иначе
867   Вызывает ViewportClient->SetNavigationLocked(false)
868   Вызывает ViewportClient->SetCurveDataController(nullptr)
871 Если (Identity.IsValid() && IdentityPose.IsValid() && Identity->ViewportSettings->GetSelectedPromotedFrame(IdentityPose->PoseType) != InIndex)
873   Вызывает Identity->ViewportSettings->SetSelectedPromotedFrame(IdentityPose->PoseType, IsSelectionValid() ? InIndex : INDEX_NONE)
876 Если (bSelectionChanged || bForceNotify)
878   Вызывает OnPromotedFrameSelectionChangedDelegate.ExecuteIfBound(GetSelectedPromotedFrame(), bForceNotify)
```

<a id="sym-481871"></a>

## SMetaHumanIdentityPromotedFramesEditor::RecreateAllPromotedFramesButtons

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 882 · function

```
void SMetaHumanIdentityPromotedFramesEditor::RecreateAllPromotedFramesButtons()
```

AST · строки 882–886

```
884 Вызывает RemoveAllPromotedFrameButtons()
885 Вызывает AddAllPromotedFrameButtons()
```

<a id="sym-481872"></a>

## SMetaHumanIdentityPromotedFramesEditor::RemoveAllPromotedFrameButtons

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 888 · function

```
void SMetaHumanIdentityPromotedFramesEditor::RemoveAllPromotedFrameButtons()
```

Передаёт управление PromotedFramesContainer->ClearChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 888–892

```
891 Вызывает PromotedFramesContainer->ClearChildren()
```

<a id="sym-481873"></a>

## SMetaHumanIdentityPromotedFramesEditor::ClearSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 894 · function

```
void SMetaHumanIdentityPromotedFramesEditor::ClearSelection()
```

Передаёт управление SetSelection с аргументами INDEX_NONE. Сам вызов записан как отдельная инструкция.

AST · строки 894–897

```
896 Вызывает SetSelection(INDEX_NONE)
```

<a id="sym-481874"></a>

## SMetaHumanIdentityPromotedFramesEditor::IsPoseValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 899 · function

```
bool SMetaHumanIdentityPromotedFramesEditor::IsPoseValid() const
```

AST · строки 899–902

```
901 Возвращает IdentityPose.IsValid() && (IdentityPose->PromotedFrameClass != nullptr)
```

<a id="sym-481875"></a>

## SMetaHumanIdentityPromotedFramesEditor::IsPromotedFrameNumberBelowLimit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 904 · function

```
bool SMetaHumanIdentityPromotedFramesEditor::IsPromotedFrameNumberBelowLimit() const
```

AST · строки 904–922

```
906 Объявляет — bool bLimitReached = true;
908 Если (IdentityPose.IsValid())
910   Объявляет — EIdentityPoseType PoseType = IdentityPose->PoseType;
911   Если (PoseType == EIdentityPoseType::Neutral)
913     Возвращает IdentityPose->PromotedFrames.Num() < SMetaHumanIdentityPromotedFramesEditor::NeutralPoseFrameLimit
915   Иначе
915     Если (PoseType == EIdentityPoseType::Teeth)
917       Возвращает IdentityPose->PromotedFrames.Num() < SMetaHumanIdentityPromotedFramesEditor::TeethPoseFrameLimit
921 Возвращает bLimitReached
```

<a id="sym-481876"></a>

## SMetaHumanIdentityPromotedFramesEditor::CanAddPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 924 · function

```
bool SMetaHumanIdentityPromotedFramesEditor::CanAddPromotedFrame() const
```

AST · строки 924–927

```
926 Возвращает IsPoseValid() && IdentityPose->IsCaptureDataValid() && IsCurrentFrameValid.Get() == UMetaHumanIdentityPose::ECurrentFrameValid::Valid && IsPromotedFrameNumberBelowLimit() && !IsTrackingCurrentFrame.Get()
```

<a id="sym-481877"></a>

## SMetaHumanIdentityPromotedFramesEditor::CanSetViewAsFront

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 929 · function

```
bool SMetaHumanIdentityPromotedFramesEditor::CanSetViewAsFront() const
```

Возвращает результат IdentityPose->IsCaptureDataValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 929–932

```
931 Возвращает IdentityPose->IsCaptureDataValid()
```

<a id="sym-481878"></a>

## SMetaHumanIdentityPromotedFramesEditor::UndoControlVertexManipulation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 934 · function

```
bool SMetaHumanIdentityPromotedFramesEditor::UndoControlVertexManipulation(const FTransaction * InTransaction,const UMetaHumanIdentityPromotedFrame * InSelectedPromotedFrame,bool InIsRedo) const
```

AST · строки 934–961

```
936 Объявляет — bool bUndoMarkerManipulation = false;
938 Если (InSelectedPromotedFrame)
940   Объявляет — const FTransactionDiff Diff = InTransaction->GenerateDiff();
942   Перебор — for (const TPair<FName, TSharedPtr<FTransactionObjectEvent>>& DiffMapPair : Diff.DiffMap)
944     Объявляет — const TSharedPtr<FTransactionObjectEvent>& TransactionObjectEvent = DiffMapPair.Value;
945     Если (TransactionObjectEvent->HasPropertyChanges())
947       Объявляет — const TArray<FName>& ChangedPropertyNames = TransactionObjectEvent->GetChangedProperties();
948       Записывает в bUndoMarkerManipulation значение ChangedPropertyNames.Contains(GET_MEMBER_NAME_CHECKED(UMetaHumanContourData, ReducedContourData)) || ChangedPropertyNames.Contains(GET_MEMBER_NAME_CHECKED(UMetaHumanContourData, ManuallyModifiedCurves)) || ChangedPropertyNames.Contains(GET_MEMBER_NAME_CHECKED(UMetaHumanContourData, FrameTrackingContourData))
954   Если (bUndoMarkerManipulation)
956     Вызывает InSelectedPromotedFrame->GetCurveDataController()->HandleUndoOperation()
960 Возвращает bUndoMarkerManipulation
```

<a id="sym-481879"></a>

## SMetaHumanIdentityPromotedFramesEditor::SetFrontFrameFromDialog

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 963 · function

```
bool SMetaHumanIdentityPromotedFramesEditor::SetFrontFrameFromDialog()
```

AST · строки 963–976

```
965 Объявляет — FSuppressableWarningDialog::FSetupInfo Info( LOCTEXT("ShouldSetFrontView", "Current promoted frame will be set as front view"), LOCTEXT("ShouldRecordTitle", "Setting the front view"), TEXT("FrontViewPromotedFrame") );
969 Записывает в Info.ConfirmText значение LOCTEXT("ShouldRecord_ConfirmText", "Ok")
970 Записывает в Info.CancelText значение LOCTEXT("ShouldRecord_CancelText", "Cancel")
972 Объявляет — FSuppressableWarningDialog ShouldRecordDialog( Info );
973 Объявляет — FSuppressableWarningDialog::EResult UserInput = ShouldRecordDialog.ShowModal();
975 Возвращает UserInput == FSuppressableWarningDialog::EResult::Cancel ? false : true
```

<a id="sym-481880"></a>

## SMetaHumanIdentityPromotedFramesEditor::GetPromotedFrameButton

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 978 · function

```
TSharedRef<SPromotedFrameButton> SMetaHumanIdentityPromotedFramesEditor::GetPromotedFrameButton(int32 InIndex) const
```

AST · строки 978–984

```
980 Объявляет — const int32 NumSlots = PromotedFramesContainer->NumSlots();
981 Вызывает check(0 <= InIndex && InIndex < NumSlots)
982 Объявляет — const SHorizontalBox::FSlot& Slot = PromotedFramesContainer->GetSlot(InIndex);
983 Возвращает StaticCastSharedRef<SPromotedFrameButton>(Slot.GetWidget())
```

<a id="sym-481881"></a>

## SMetaHumanIdentityPromotedFramesEditor::GetPromotedFrameContextMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 986 · function

```
TSharedRef<SWidget> SMetaHumanIdentityPromotedFramesEditor::GetPromotedFrameContextMenu(int32 InPromotedFrameIndex)
```

AST · строки 986–1086

```
988 Объявляет — const FName PromotedFrameContextMenuName = TEXT("PromotedFrameContextMenu");
989 Если (!UToolMenus::Get()->IsMenuRegistered(PromotedFrameContextMenuName))
991   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(PromotedFrameContextMenuName);
995   Вызывает Menu->AddDynamicSection(TEXT("PromotedFrameCommands"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { const FMetaHumanIdentityEditorCommands& Commands = FMetaHumanIdentityEditorCommands::Get(); if (USelectedPromotedFrameIndexHolder* Context = InMenu->FindContext<USelectedPromotedFrameIndexHolder>()) { TSharedPtr<SMetaHumanIdentityPromotedFramesEditor> PromotedFramesEditor = Context->PromotedFramesEditor.Pin(); // Sanity checks, this should never fail check(PromotedFramesEditor.IsValid()); check(PromotedFramesEditor->IdentityPose.IsValid() && Context->PromotedFrameIndex < PromotedFramesEditor->IdentityPose->PromotedFrames.Num()); TSharedRef<SPromotedFrameButton> PromotedFrameButton = PromotedFramesEditor->GetPromotedFrameButton(Context->PromotedFrameIndex); UMetaHumanIdentityPromotedFrame* PromotedFrame = PromotedFramesEditor->IdentityPose->PromotedFrames[Context->PromotedFrameIndex]; if(PromotedFrame->IsA<UMetaHumanIdentityCameraFrame>()) { FToolMenuSection& TrackingSection = InMenu->AddSection(TEXT("PromotedFrameTrackingMode"), LOCTEXT("PromotedFrameTrackingModeMenuSection", "Tracking Mode")); { if (Context->PromotedFrameIndex == PromotedFramesEditor->IndexHolder->PromotedFrameIndex) { TrackingSection.AddMenuEntry(TEXT("AutoTrackingOnMenuEntry"), LOCTEXT("TrackOnChangeLabel", "Autotracking On"), LOCTEXT("TrackOnChangeTooltip", "Run face tracker when the camera stops moving"), FSlateIcon{}, FUIAction(FExecuteAction::CreateSP(PromotedFramesEditor.ToSharedRef(), &SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameTrackingModeChanged, PromotedFrame, true), FCanExecuteAction::CreateLambda([PromotedFrame] { return !PromotedFrame->IsNavigationLocked(); }), FIsActionChecked::CreateUObject(PromotedFrame, &UMetaHumanIdentityPromotedFrame::IsTrackingOnChange)), EUserInterfaceActionType::RadioButton); TrackingSection.AddMenuEntry(TEXT("AutoTrackingOffMenuEntry"), LOCTEXT("TrackManuallyLabel", "Autotracking Off"), LOCTEXT("TrackManuallyTooltip", "Run the face tracker manually"), FSlateIcon{}, FUIAction(FExecuteAction::CreateSP(PromotedFramesEditor.ToSharedRef(), &SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameTrackingModeChanged, PromotedFrame, false), FCanExecuteAction::CreateLambda([PromotedFrame] { return !PromotedFrame->IsNavigationLocked(); }), FIsActionChecked::CreateUObject(PromotedFrame, &UMetaHumanIdentityPromotedFrame::IsTrackingManually)), EUserInterfaceActionType::RadioButton); TrackingSection.AddMenuEntry(TEXT("LockCameraMenuEntry"), LOCTEXT("LockNavigationLabel", "Lock Camera"), LOCTEXT("LockNavigationTooltip", "Locks the camera navigation for this frame and switches to 2D navigation mode"), FSlateIcon{}, FUIAction(FExecuteAction::CreateSP(PromotedFramesEditor.ToSharedRef(), &SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameToggleNavigationLocked, PromotedFrame), FCanExecuteAction{}, FIsActionChecked::CreateUObject(PromotedFrame, &UMetaHumanIdentityPromotedFrame::IsNavigationLocked)), EUserInterfaceActionType::ToggleButton); } } } FToolMenuSection& CommandsSection = InMenu->AddSection(TEXT("PromotedFrameCommands"), LOCTEXT("PromotedFrameCommandsMenuSection", "Commands")); { if (Context->PromotedFrameIndex == PromotedFramesEditor->IndexHolder->PromotedFrameIndex) { // Only show TrackCurrent if this is the current selected frame CommandsSection.AddMenuEntry(Commands.TrackCurrent); } CommandsSection.AddMenuEntry(TEXT("RenamePromotedFrameMenuEntry"), FText::Format(LOCTEXT("RenamePromotedFrameContextMenuEntry", "Rename {0}"), { PromotedFrameButton->GetPromotedFrameLabel() }), LOCTEXT("RenamePromotedFrameTooltip", "Rename the Promoted Frame"), FSlateIcon{}, FUIAction(FExecuteAction::CreateSP(PromotedFrameButton, &SPromotedFrameButton::RenamePromotedFrame))); if(PromotedFramesEditor->CanSetViewAsFront()) { CommandsSection.AddMenuEntry(TEXT("TogglePromotedFrameAsFrontView"), PromotedFrame->bIsFrontView ? LOCTEXT("RemoveFrontViewLabel", "Remove Front View") : LOCTEXT("SetFrontViewLabel", "Set Front View"), LOCTEXT("SetFrontViewTooltip", "Select which promoted frame is front view"), FSlateIcon{}, FUIAction(FExecuteAction::CreateSP(PromotedFrameButton, &SPromotedFrameButton::TogglePromotedFrameAsFront))); } CommandsSection.AddMenuEntry(Commands.DemoteFrame->GetCommandName(), FText::Format(LOCTEXT("DemotePromotedFrameContextMenuEntry", "Demote {0}"), { PromotedFrameButton->GetPromotedFrameLabel() }), Commands.DemoteFrame->GetDescription(), Commands.DemoteFrame->GetIcon(), FUIAction(FExecuteAction::CreateSP(PromotedFramesEditor.ToSharedRef(), &SMetaHumanIdentityPromotedFramesEditor::HandleOnRemovePromotedFrameClicked, Context->PromotedFrameIndex, true))); } } }))
1080 Объявляет — USelectedPromotedFrameIndexHolder* ContextObject = NewObject<USelectedPromotedFrameIndexHolder>();
1081 Записывает в ContextObject->PromotedFrameIndex значение InPromotedFrameIndex
1082 Записывает в ContextObject->PromotedFramesEditor значение SharedThis(this)
1084 Объявляет — FToolMenuContext MenuContext(CommandList, TSharedPtr<FExtender>(), ContextObject);
1085 Возвращает UToolMenus::Get()->GenerateWidget(PromotedFrameContextMenuName, MenuContext)
```

<a id="sym-481882"></a>

## SMetaHumanIdentityPromotedFramesEditor::GetPromotedFrameContextMenu::__anon237bce830802

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 996 · function

```
SMetaHumanIdentityPromotedFramesEditor::GetPromotedFrameContextMenu::__anon237bce830802(UToolMenu* InMenu)
```

Лямбда AST · строки 996–1076

```
995 Захват лямбды — []
997 Объявляет — const FMetaHumanIdentityEditorCommands& Commands = FMetaHumanIdentityEditorCommands::Get();
999 Если (USelectedPromotedFrameIndexHolder* Context = InMenu->FindContext<USelectedPromotedFrameIndexHolder>())
1001   Объявляет — TSharedPtr<SMetaHumanIdentityPromotedFramesEditor> PromotedFramesEditor = Context->PromotedFramesEditor.Pin();
1004   Вызывает check(PromotedFramesEditor.IsValid())
1005   Вызывает check(PromotedFramesEditor->IdentityPose.IsValid() && Context->PromotedFrameIndex < PromotedFramesEditor->IdentityPose->PromotedFrames.Num())
1007   Объявляет — TSharedRef<SPromotedFrameButton> PromotedFrameButton = PromotedFramesEditor->GetPromotedFrameButton(Context->PromotedFrameIndex);
1008   Объявляет — UMetaHumanIdentityPromotedFrame* PromotedFrame = PromotedFramesEditor->IdentityPose->PromotedFrames[Context->PromotedFrameIndex];
1010   Если (PromotedFrame->IsA<UMetaHumanIdentityCameraFrame>())
1012     Объявляет — FToolMenuSection& TrackingSection = InMenu->AddSection(TEXT("PromotedFrameTrackingMode"), LOCTEXT("PromotedFrameTrackingModeMenuSection", "Tracking Mode"));
1014     Если (Context->PromotedFrameIndex == PromotedFramesEditor->IndexHolder->PromotedFrameIndex)
1016       Вызывает TrackingSection.AddMenuEntry(TEXT("AutoTrackingOnMenuEntry"), LOCTEXT("TrackOnChangeLabel", "Autotracking On"), LOCTEXT("TrackOnChangeTooltip", "Run face tracker when the camera stops moving"), FSlateIcon{}, FUIAction(FExecuteAction::CreateSP(PromotedFramesEditor.ToSharedRef(), &SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameTrackingModeChanged, PromotedFrame, true), FCanExecuteAction::CreateLambda([PromotedFrame] { return !PromotedFrame->IsNavigationLocked(); }), FIsActionChecked::CreateUObject(PromotedFrame, &UMetaHumanIdentityPromotedFrame::IsTrackingOnChange)), EUserInterfaceActionType::RadioButton)
1025       Вызывает TrackingSection.AddMenuEntry(TEXT("AutoTrackingOffMenuEntry"), LOCTEXT("TrackManuallyLabel", "Autotracking Off"), LOCTEXT("TrackManuallyTooltip", "Run the face tracker manually"), FSlateIcon{}, FUIAction(FExecuteAction::CreateSP(PromotedFramesEditor.ToSharedRef(), &SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameTrackingModeChanged, PromotedFrame, false), FCanExecuteAction::CreateLambda([PromotedFrame] { return !PromotedFrame->IsNavigationLocked(); }), FIsActionChecked::CreateUObject(PromotedFrame, &UMetaHumanIdentityPromotedFrame::IsTrackingManually)), EUserInterfaceActionType::RadioButton)
1034       Вызывает TrackingSection.AddMenuEntry(TEXT("LockCameraMenuEntry"), LOCTEXT("LockNavigationLabel", "Lock Camera"), LOCTEXT("LockNavigationTooltip", "Locks the camera navigation for this frame and switches to 2D navigation mode"), FSlateIcon{}, FUIAction(FExecuteAction::CreateSP(PromotedFramesEditor.ToSharedRef(), &SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameToggleNavigationLocked, PromotedFrame), FCanExecuteAction{}, FIsActionChecked::CreateUObject(PromotedFrame, &UMetaHumanIdentityPromotedFrame::IsNavigationLocked)), EUserInterfaceActionType::ToggleButton)
1046   Объявляет — FToolMenuSection& CommandsSection = InMenu->AddSection(TEXT("PromotedFrameCommands"), LOCTEXT("PromotedFrameCommandsMenuSection", "Commands"));
1048   Если (Context->PromotedFrameIndex == PromotedFramesEditor->IndexHolder->PromotedFrameIndex)
1051     Вызывает CommandsSection.AddMenuEntry(Commands.TrackCurrent)
1054   Вызывает CommandsSection.AddMenuEntry(TEXT("RenamePromotedFrameMenuEntry"), FText::Format(LOCTEXT("RenamePromotedFrameContextMenuEntry", "Rename {0}"), { PromotedFrameButton->GetPromotedFrameLabel() }), LOCTEXT("RenamePromotedFrameTooltip", "Rename the Promoted Frame"), FSlateIcon{}, FUIAction(FExecuteAction::CreateSP(PromotedFrameButton, &SPromotedFrameButton::RenamePromotedFrame)))
1060   Если (PromotedFramesEditor->CanSetViewAsFront())
1062     Вызывает CommandsSection.AddMenuEntry(TEXT("TogglePromotedFrameAsFrontView"), PromotedFrame->bIsFrontView ? LOCTEXT("RemoveFrontViewLabel", "Remove Front View") : LOCTEXT("SetFrontViewLabel", "Set Front View"), LOCTEXT("SetFrontViewTooltip", "Select which promoted frame is front view"), FSlateIcon{}, FUIAction(FExecuteAction::CreateSP(PromotedFrameButton, &SPromotedFrameButton::TogglePromotedFrameAsFront)))
1069   Вызывает CommandsSection.AddMenuEntry(Commands.DemoteFrame->GetCommandName(), FText::Format(LOCTEXT("DemotePromotedFrameContextMenuEntry", "Demote {0}"), { PromotedFrameButton->GetPromotedFrameLabel() }), Commands.DemoteFrame->GetDescription(), Commands.DemoteFrame->GetIcon(), FUIAction(FExecuteAction::CreateSP(PromotedFramesEditor.ToSharedRef(), &SMetaHumanIdentityPromotedFramesEditor::HandleOnRemovePromotedFrameClicked, Context->PromotedFrameIndex, true)))
```

<a id="sym-481883"></a>

## SMetaHumanIdentityPromotedFramesEditor::GetPromotedFrameContextMenu::__anon237bce830802::__anon237bce830902

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1021 · function

```
SMetaHumanIdentityPromotedFramesEditor::GetPromotedFrameContextMenu::__anon237bce830802::__anon237bce830902
```

Лямбда AST · строки 1021–1021

```
1021 Захват лямбды — [PromotedFrame]
1021 Возвращает !PromotedFrame->IsNavigationLocked()
```

<a id="sym-481884"></a>

## SMetaHumanIdentityPromotedFramesEditor::GetPromotedFrameContextMenu::__anon237bce830802::__anon237bce830a02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1030 · function

```
SMetaHumanIdentityPromotedFramesEditor::GetPromotedFrameContextMenu::__anon237bce830802::__anon237bce830a02
```

Лямбда AST · строки 1030–1030

```
1030 Захват лямбды — [PromotedFrame]
1030 Возвращает !PromotedFrame->IsNavigationLocked()
```

<a id="sym-481885"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandleOnAddPromotedFrameClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1088 · function

```
void SMetaHumanIdentityPromotedFramesEditor::HandleOnAddPromotedFrameClicked()
```

AST · строки 1088–1122

```
1090 Если (CanAddPromotedFrame())
1092   Объявляет — const FScopedTransaction Transaction(PromotedFramesTransactionContext, LOCTEXT("AddPromotedFrame", "Promote Frame"), IdentityPose.Get());
1094   Вызывает IdentityPose->Modify()
1096   Объявляет — int32 PromotedFrameIndex = INDEX_NONE;
1097   Если (UMetaHumanIdentityPromotedFrame* PromotedFrame = IdentityPose->AddNewPromotedFrame(PromotedFrameIndex))
1099     Вызывает StoreRenderingState(PromotedFrame)
1101     Вызывает RegisterPromotedFrameCameraTransformChange(PromotedFrame)
1103     Вызывает AddPromotedFrameButton(PromotedFrame, PromotedFrameIndex)
1106     Вызывает OnPromotedFrameAddedDelegate.ExecuteIfBound(PromotedFrame)
1109     Вызывает SetSelection(PromotedFrameIndex)
1112     Если (PromotedFrameIndex == 0)
1114       Записывает в PromotedFrame->bIsFrontView значение SetFrontFrameFromDialog()
1117   Иначе
1119     Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Error creating new Promoted Frame for Pose '%ls'", *IdentityPose->GetName())
```

<a id="sym-481886"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandleOnRemovePromotedFrameClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1124 · function

```
void SMetaHumanIdentityPromotedFramesEditor::HandleOnRemovePromotedFrameClicked(int32 InPromotedFrameIndex,bool bInBroadcast)
```

AST · строки 1124–1173

```
1126 Объявляет — const int32 PromotedFrameIndexToRemove = InPromotedFrameIndex != INDEX_NONE ? InPromotedFrameIndex : IndexHolder->PromotedFrameIndex;
1128 Если (IsPoseValid() && PromotedFrameIndexToRemove < IdentityPose->PromotedFrames.Num())
1130   Объявляет — const FScopedTransaction Transaction(PromotedFramesTransactionContext, LOCTEXT("RemotePromotedFrame", "Remove Promoted Frame"), IdentityPose.Get());
1132   Вызывает IdentityPose->Modify()
1134   Вызывает RemovePromotedFrameButton(PromotedFrameIndexToRemove)
1136   Объявляет — UMetaHumanIdentityPromotedFrame* PromotedFrame = IdentityPose->PromotedFrames[PromotedFrameIndexToRemove];
1138   Вызывает IdentityPose->RemovePromotedFrame(PromotedFrame)
1141   Если (bInBroadcast)
1143     Вызывает OnPromotedFrameRemovedDelegate.ExecuteIfBound(PromotedFrame)
1146   Объявляет — const int32 NumPromotedFrames = IdentityPose->PromotedFrames.Num();
1148   Если (PromotedFrameIndexToRemove < IndexHolder->PromotedFrameIndex)
1150     Вызывает SetSelection(IndexHolder->PromotedFrameIndex - 1)
1152   Иначе
1152     Если (PromotedFrameIndexToRemove == IndexHolder->PromotedFrameIndex)
1154       Если (NumPromotedFrames > 0)
1157         Если (PromotedFrameIndexToRemove >= NumPromotedFrames)
1159           Вызывает SetSelection(NumPromotedFrames - 1)
1161         Иначе
1163           Объявляет — const bool bForceNotify = true;
1164           Вызывает SetSelection(PromotedFrameIndexToRemove, bForceNotify)
1167       Иначе
1169         Вызывает ClearSelection()
```

<a id="sym-481887"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameRemovedFromSequencer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1175 · function

```
void SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameRemovedFromSequencer(int32 InFrameNumber)
```

AST · строки 1175–1199

```
1177 Объявляет — FChildren* Children = PromotedFramesContainer->GetChildren();
1179 Объявляет — TArray<int32> FrameIndices;
1181 Вызывает Children->ForEachWidget([InFrameNumber, &FrameIndices](SWidget& InWidget) { if(SPromotedFrameButton* Button = static_cast<SPromotedFrameButton*>(&InWidget)) { bool Remove = Button->GetPromotedFrameNumber() == InFrameNumber; if(Remove) { FrameIndices.Add(Button->GetPromotedFrameIndex()); } } })
1194 Вызывает FrameIndices.Sort([](int32 a, int32 b) { return a > b; })
1195 Перебор — for(int32 Index : FrameIndices)
1197   Вызывает HandleOnRemovePromotedFrameClicked(Index, false)
```

<a id="sym-481888"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameRemovedFromSequencer::__anon237bce830b02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1182 · function

```
SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameRemovedFromSequencer::__anon237bce830b02(SWidget& InWidget)
```

Лямбда AST · строки 1182–1191

```
1181 Захват лямбды — [InFrameNumber, &FrameIndices]
1183 Если (SPromotedFrameButton* Button = static_cast<SPromotedFrameButton*>(&InWidget))
1185   Объявляет — bool Remove = Button->GetPromotedFrameNumber() == InFrameNumber;
1186   Если (Remove)
1188     Вызывает FrameIndices.Add(Button->GetPromotedFrameIndex())
```

<a id="sym-481889"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameRemovedFromSequencer::__anon237bce830c02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1194 · function

```
SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameRemovedFromSequencer::__anon237bce830c02(int32 a, int32 b)
```

Лямбда AST · строки 1194–1194

```
1194 Захват лямбды — []
1194 Возвращает a > b
```

<a id="sym-481890"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameButtonClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1201 · function

```
void SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameButtonClicked(UMetaHumanIdentityPromotedFrame * InPromotedFrame,int32 InIndex)
```

AST · строки 1201–1208

```
1203 Если (IndexHolder->PromotedFrameIndex != InIndex)
1205   Объявляет — const FScopedTransaction Transaction(LOCTEXT("PromotedFrameSelectedTransaction", "Promoted Frame Selected"));
1206   Вызывает SetSelection(InIndex, true)
```

<a id="sym-481891"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandleIdentityPoseCaptureDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1210 · function

```
void SMetaHumanIdentityPromotedFramesEditor::HandleIdentityPoseCaptureDataChanged(bool bInResetRanges)
```

Передаёт управление RecreateAllPromotedFramesButtons без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1210–1213

```
1212 Вызывает RecreateAllPromotedFramesButtons()
```

<a id="sym-481892"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandleViewportCameraMoved

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1215 · function

```
void SMetaHumanIdentityPromotedFramesEditor::HandleViewportCameraMoved()
```

AST · строки 1215–1233

```
1217 Если (IsSelectionValid())
1219   Объявляет — UMetaHumanIdentityPromotedFrame* PromotedFrame = GetSelectedPromotedFrame();
1221   Если (!ScopedTransaction.IsValid())
1223     Записывает в ScopedTransaction значение MakeUnique<FScopedTransaction>(PromotedFramesTransactionContext, LOCTEXT("CameraMovedTransactionLabel", "Camera Moved"), PromotedFrame)
1226   Вызывает PromotedFrame->Modify()
1228   Если (!PromotedFrame->IsNavigationLocked())
1230     Вызывает StoreRenderingState(PromotedFrame)
```

<a id="sym-481893"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandleViewportCameraStopped

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1235 · function

```
void SMetaHumanIdentityPromotedFramesEditor::HandleViewportCameraStopped()
```

AST · строки 1235–1241

```
1237 Если (ScopedTransaction.IsValid())
1239   Вызывает ScopedTransaction.Reset()
```

<a id="sym-481894"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandleViewportSettingsChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1243 · function

```
void SMetaHumanIdentityPromotedFramesEditor::HandleViewportSettingsChanged()
```

AST · строки 1243–1252

```
1245 Если (UMetaHumanIdentityPromotedFrame* PromotedFrame = GetSelectedPromotedFrame())
1247   Если (!PromotedFrame->IsNavigationLocked())
1249     Вызывает StoreRenderingState(PromotedFrame)
```

<a id="sym-481895"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandleShouldUnlockNavigation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1254 · function

```
bool SMetaHumanIdentityPromotedFramesEditor::HandleShouldUnlockNavigation() const
```

AST · строки 1254–1262

```
1256 Если (UMetaHumanIdentityPromotedFrame* SelectedFrame = GetSelectedPromotedFrame())
1258   Возвращает !SelectedFrame->IsNavigationLocked()
1261 Возвращает true
```

<a id="sym-481896"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameTrackingModeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1264 · function

```
void SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameTrackingModeChanged(class UMetaHumanIdentityPromotedFrame * InPromotedFrame,bool bInTrackOnChange) const
```

AST · строки 1264–1277

```
1266 Если (InPromotedFrame != nullptr && InPromotedFrame->bTrackOnChange != bInTrackOnChange)
1268   Объявляет — const FScopedTransaction Transaction(PromotedFramesTransactionContext, LOCTEXT("EditTrackOnChangePromotedFrameTransaction", "Edit Track On Change"), IdentityPose.Get());
1270   Объявляет — const bool bMarkDirty = false;
1271   Вызывает InPromotedFrame->Modify(bMarkDirty)
1273   Записывает в InPromotedFrame->bTrackOnChange значение bInTrackOnChange
1275   Вызывает OnPromotedFrameTrackingModeChangedDelegate.ExecuteIfBound(InPromotedFrame)
```

<a id="sym-481897"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameCameraTransformChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1279 · function

```
void SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameCameraTransformChanged(UMetaHumanIdentityPromotedFrame * InPromotedFrame) const
```

AST · строки 1279–1285

```
1281 Если (InPromotedFrame != nullptr && InPromotedFrame == GetSelectedPromotedFrame())
1283   Вызывает LoadRenderingState(InPromotedFrame)
```

<a id="sym-481898"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameToggleNavigationLocked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1287 · function

```
void SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameToggleNavigationLocked(UMetaHumanIdentityPromotedFrame * InPromotedFrame) const
```

AST · строки 1287–1304

```
1289 Если (InPromotedFrame != nullptr)
1291   Объявляет — const FScopedTransaction Transaction(PromotedFramesTransactionContext, LOCTEXT("EditNavigationIsLockedTransaction", "Edit Is Navigation Locked"), IdentityPose.Get());
1293   Вызывает InPromotedFrame->Modify()
1295   Вызывает InPromotedFrame->ToggleNavigationLocked()
1297   Если (InPromotedFrame == GetSelectedPromotedFrame())
1299     Вызывает ViewportClient->SetNavigationLocked(InPromotedFrame->IsNavigationLocked())
1302   Вызывает OnPromotedFrameNavigationLockedChangedDelegate.ExecuteIfBound(InPromotedFrame)
```

<a id="sym-481899"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandleFrontViewToggled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1306 · function

```
void SMetaHumanIdentityPromotedFramesEditor::HandleFrontViewToggled(UMetaHumanIdentityPromotedFrame * InPromotedFrame)
```

AST · строки 1306–1323

```
1308 Объявляет — bool bRemovingFrontViewFlag = false;
1310 Перебор — for (UMetaHumanIdentityPromotedFrame* PromotedFrame : IdentityPose->PromotedFrames)
1312   Если (InPromotedFrame == PromotedFrame)
1314     Записывает в bRemovingFrontViewFlag значение PromotedFrame->bIsFrontView
1316   Записывает в PromotedFrame->bIsFrontView значение false
1319 Если (!bRemovingFrontViewFlag)
1321   Записывает в InPromotedFrame->bIsFrontView значение true
```

<a id="sym-481900"></a>

## SMetaHumanIdentityPromotedFramesEditor::RegisterPromotedFrameCameraTransformChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1325 · function

```
void SMetaHumanIdentityPromotedFramesEditor::RegisterPromotedFrameCameraTransformChange(UMetaHumanIdentityPromotedFrame * InPromotedFrame) const
```

AST · строки 1325–1334

```
1327 Если (InPromotedFrame != nullptr)
1329   Если (UMetaHumanIdentityCameraFrame* CameraFrame = Cast<UMetaHumanIdentityCameraFrame>(InPromotedFrame))
1331     Вызывает CameraFrame->OnCameraTransformChanged().BindSP(this, &SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameCameraTransformChanged, InPromotedFrame)
```

<a id="sym-481901"></a>

## SMetaHumanIdentityPromotedFramesEditor::StoreRenderingState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1336 · function

```
void SMetaHumanIdentityPromotedFramesEditor::StoreRenderingState(class UMetaHumanIdentityPromotedFrame * InPromotedFrame) const
```

AST · строки 1336–1350

```
1338 Если (UMetaHumanIdentityCameraFrame* CameraFrame = Cast<UMetaHumanIdentityCameraFrame>(InPromotedFrame))
1341   Вызывает ViewportClient->ToggleOrbitCamera(false)
1343   Записывает в CameraFrame->ViewLocation значение ViewportClient->GetViewLocation()
1344   Записывает в CameraFrame->ViewRotation значение ViewportClient->GetViewRotation()
1345   Записывает в CameraFrame->LookAtLocation значение ViewportClient->GetLookAtLocation()
1346   Записывает в CameraFrame->CameraViewFOV значение ViewportClient->ViewFOV
1347   Записывает в CameraFrame->ViewMode значение ViewportClient->GetViewMode()
1348   Записывает в CameraFrame->FixedEV100 значение ViewportClient->GetEV100(EABImageViewMode::Current)
```

<a id="sym-481902"></a>

## SMetaHumanIdentityPromotedFramesEditor::LoadRenderingState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1352 · function

```
void SMetaHumanIdentityPromotedFramesEditor::LoadRenderingState(class UMetaHumanIdentityPromotedFrame * InPromotedFrame) const
```

AST · строки 1352–1367

```
1354 Если (UMetaHumanIdentityCameraFrame* CameraFrame = Cast<UMetaHumanIdentityCameraFrame>(InPromotedFrame))
1356   Объявляет — bool bNotifyChanged = false;
1357   Вызывает ViewportClient->SetLookAtLocation(CameraFrame->LookAtLocation)
1358   Вызывает ViewportClient->SetViewLocation(CameraFrame->ViewLocation)
1359   Вызывает ViewportClient->SetViewRotation(CameraFrame->ViewRotation)
1360   Записывает в ViewportClient->ViewFOV значение CameraFrame->CameraViewFOV
1361   Вызывает ViewportClient->SetViewModeIndex(EABImageViewMode::Current, CameraFrame->ViewMode, bNotifyChanged)
1362   Вызывает ViewportClient->SetEV100(CameraFrame->FixedEV100, EABImageViewMode::Current, bNotifyChanged)
1365   Вызывает ViewportClient->StoreCameraStateInViewportSettings()
```

<a id="sym-481903"></a>

## SMetaHumanIdentityPromotedFramesEditor::GetPromotedFramesContainerTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1369 · function

```
FText SMetaHumanIdentityPromotedFramesEditor::GetPromotedFramesContainerTooltip() const
```

AST · строки 1369–1387

```
1371 Объявляет — FText PromotedFramesTimelineTooltipTitle = LOCTEXT("PromotedFramesTimelineTooltipTitle", "Promoted Frames Timeline");
1372 Если (IdentityPose.IsValid())
1374   Если (IdentityPose->GetCaptureData() != nullptr)
1376     Возвращает FText::Format(LOCTEXT("PromotedFramesPanelNoFramesTooltip", "{0}\nUse Promote Frame command to create a new Promoted Frame from the current camera view."), PromotedFramesTimelineTooltipTitle)
1378   Иначе
1380     Возвращает FText::Format(LOCTEXT("PromotedFramesPanelNoCaptureDataTooltip", "{0}\n\nTo enable this panel, set Capture Data property in the Details panel of the selected Pose."), PromotedFramesTimelineTooltipTitle)
1383 Иначе
1385   Возвращает FText::Format(LOCTEXT("PromotedFramesPanelFramesTooltip", "{0}\n\nTo enable this panel, select a Pose in MetaHuman Identity Parts Tree View."), PromotedFramesTimelineTooltipTitle)
```

<a id="sym-481904"></a>

## SMetaHumanIdentityPromotedFramesEditor::GetPromoteFrameButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1389 · function

```
FText SMetaHumanIdentityPromotedFramesEditor::GetPromoteFrameButtonTooltip() const
```

AST · строки 1389–1452

```
1391 Объявляет — FText PromoteFrameDefaultTooltipText = LOCTEXT("PromoteFrameToolbarButtonDefaultTooltip", "Promote a frame for Tracking");
1393 Если (UMetaHumanIdentityFace* Face = Identity->FindPartOfClass<UMetaHumanIdentityFace>())
1395   Если (UMetaHumanIdentityPose* NeutralPose = Face->FindPoseByType(EIdentityPoseType::Neutral))
1398     Если (NeutralPose->GetCaptureData() != nullptr)
1401       Если (IdentityPose != nullptr)
1404         Если (IsPromotedFrameNumberBelowLimit())
1406           Если (IdentityPose->GetCaptureData() != nullptr)
1409             Объявляет — UMetaHumanIdentityPose::ECurrentFrameValid CurrentFrameValid = IsCurrentFrameValid.Get();
1410             Если (CurrentFrameValid == UMetaHumanIdentityPose::ECurrentFrameValid::Valid)
1412               Возвращает PromoteFrameDefaultTooltipText
1414             Иначе
1414               Если (CurrentFrameValid == UMetaHumanIdentityPose::ECurrentFrameValid::Invalid_Excluded)
1416                 Возвращает FText::Format(LOCTEXT("PromoteFrameToolbarButtonExcludedFrameTooltip", "{0}\n\nTo enable this option, make sure current frame is not excluded"), PromoteFrameDefaultTooltipText)
1418               Иначе
1420                 Возвращает FText::Format(LOCTEXT("PromoteFrameToolbarButtonNeedImageAndDepthDataTooltip", "{0}\n\nTo enable this option, make sure current frame has both image and depth data"), PromoteFrameDefaultTooltipText)
1423           Иначе
1425             Возвращает FText::Format(LOCTEXT("PromoteFrameToolbarButtonNoSelectedPoseCaptureDataTooltip", "{0}\n\nTo enable this option, set Capture Data in the Details panel of the selected Pose in MetaHuman Identity Parts Tree View"), PromoteFrameDefaultTooltipText)
1428         Иначе
1430           Возвращает FText::Format(LOCTEXT("PromoteFrameToolbarButtonMaxFramesReachedTooltip", "{0}\n\nMaximum number of promoted frames for this pose has been reached"), PromoteFrameDefaultTooltipText)
1433       Иначе
1435         Возвращает FText::Format(LOCTEXT("PromoteFrameToolbarButtonNoSelectPoseTooltip", "{0}\n\nTo enable this option, select a Pose in the MetaHuman Identity Parts Tree View"), PromoteFrameDefaultTooltipText)
1438     Иначе
1440       Возвращает FText::Format(LOCTEXT("PromoteFrameToolbarButtonNoNeutralCaptureDataTooltip", "{0}\n\nTo enable this option, set Capture Data in the Details panel of\nthe Neutral Pose in MetaHuman Identity Parts Tree View"), PromoteFrameDefaultTooltipText)
1443   Иначе
1445     Возвращает FText::Format(LOCTEXT("PromoteFrameToolbarButtonNoNeutralTooltip", "{0}\n\nTo enable this option, add Neutral Pose to Face Part of Identity by using\n+Add->Add Pose->Add Neutral in the MetaHuman Identity Parts Tree View"), PromoteFrameDefaultTooltipText)
1448 Иначе
1450   Возвращает FText::Format(LOCTEXT("PromoteFrameToolbarButtonNoFaceTooltip", "{0}\nTo enable this option, first add Face Part to MetaHuman Identity by using\n+Add->Add Part->Add Face in MetaHuman Identity Parts Tree View,\nor Create Components button on the Toolbar"), PromoteFrameDefaultTooltipText)
```

<a id="sym-481905"></a>

## SMetaHumanIdentityPromotedFramesEditor::GetDemoteFrameButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.cpp, строка 1454 · function

```
FText SMetaHumanIdentityPromotedFramesEditor::GetDemoteFrameButtonTooltip() const
```

AST · строки 1454–1464

```
1456 Если (IsSelectionValid())
1458   Возвращает LOCTEXT("DemoteFrameButtonEnabledTooltip", "Demote a frame")
1460 Иначе
1462   Возвращает LOCTEXT("DemoteFrameButtonDisabledTooltip", "Demote a frame\n\nTo enable this option, use Promote Frame button on the Promoted Frames Timeline")
```

<a id="sym-481906"></a>

## SMetaHumanIdentityPromotedFramesEditor::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 48 · function

```
SMetaHumanIdentityPromotedFramesEditor::SLATE_BEGIN_ARGS(SMetaHumanIdentityPromotedFramesEditor)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-481907"></a>

## SMetaHumanIdentityPromotedFramesEditor::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 51 · prototype

```
SMetaHumanIdentityPromotedFramesEditor::SLATE_ARGUMENT(TSharedPtr<class FMetaHumanIdentityViewportClient>,ViewportClient)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
A reference to the viewport client used to read the camera transform for a given promoted frame
```

<a id="sym-481908"></a>

## SMetaHumanIdentityPromotedFramesEditor::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 87 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0482.md#sym-481848)

<a id="sym-481909"></a>

## SMetaHumanIdentityPromotedFramesEditor::SetIdentityPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 90 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::SetIdentityPose(class UMetaHumanIdentityPose * InPose)
```

[Разбор связанной реализации](symbols-0482.md#sym-481857)

Комментарий исходника

```
Sets a Identity Pose to be edited by this widget
```

<a id="sym-481910"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameRemovedFromSequencer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 93 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameRemovedFromSequencer(int32 InFrameNumber)
```

[Разбор связанной реализации](symbols-0482.md#sym-481887)

Комментарий исходника

```
Called when removing the keys from sequencer
```

<a id="sym-481911"></a>

## SMetaHumanIdentityPromotedFramesEditor::GetIdentityPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 96 · prototype

```
class:UMetaHumanIdentityPose * SMetaHumanIdentityPromotedFramesEditor::GetIdentityPose() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481858)

Комментарий исходника

```
Returns the current pose being edited
```

<a id="sym-481912"></a>

## SMetaHumanIdentityPromotedFramesEditor::GetSelectedPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 99 · prototype

```
class:UMetaHumanIdentityPromotedFrame * SMetaHumanIdentityPromotedFramesEditor::GetSelectedPromotedFrame() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481859)

Комментарий исходника

```
Returns the current selected Promoted Frame or nullptr if there isn't one selected
```

<a id="sym-481913"></a>

## SMetaHumanIdentityPromotedFramesEditor::SetSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 103 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::SetSelection(int32 InIndex,bool bInForceNotify=false)
```

[Разбор связанной реализации](symbols-0482.md#sym-481870)

Комментарий исходника

```
Set the current selection to the the one pointed by the InIndex
called by Outliner when selecting a frame in the Outliner's Frames Panel
```

<a id="sym-481914"></a>

## SMetaHumanIdentityPromotedFramesEditor::RecreateAllPromotedFramesButtons

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 106 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::RecreateAllPromotedFramesButtons()
```

[Разбор связанной реализации](symbols-0482.md#sym-481871)

Комментарий исходника

```
Removes and creates all promoted frames buttons
```

<a id="sym-481915"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandleUndoOrRedoTransaction

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 111 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::HandleUndoOrRedoTransaction(const class FTransaction * InTransaction)
```

[Разбор связанной реализации](symbols-0482.md#sym-481860)

Комментарий исходника

```
Handles an undo/redo transaction
```

<a id="sym-481916"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandleOnAddPromotedFrameClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 114 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::HandleOnAddPromotedFrameClicked()
```

[Разбор связанной реализации](symbols-0482.md#sym-481885)

Комментарий исходника

```
Called when the promote button is clicked
```

<a id="sym-481917"></a>

## SMetaHumanIdentityPromotedFramesEditor::CanAddPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 117 · prototype

```
bool SMetaHumanIdentityPromotedFramesEditor::CanAddPromotedFrame() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481876)

Комментарий исходника

```
Returns true if a new Promoted Frame can be added for the Pose being edited
```

<a id="sym-481918"></a>

## SMetaHumanIdentityPromotedFramesEditor::CanSetViewAsFront

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 120 · prototype

```
bool SMetaHumanIdentityPromotedFramesEditor::CanSetViewAsFront() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481877)

Комментарий исходника

```
Returns true if the option to select front frame should be visible
```

<a id="sym-481919"></a>

## SMetaHumanIdentityPromotedFramesEditor::RecreatePromotedFrameButtonsForUndoRedo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 122 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::RecreatePromotedFrameButtonsForUndoRedo(const UMetaHumanIdentityPromotedFrame * InSelectedPromotedFrame)
```

[Разбор связанной реализации](symbols-0482.md#sym-481861)

<a id="sym-481920"></a>

## SMetaHumanIdentityPromotedFramesEditor::NotifyPostChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 125 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0482.md#sym-481862)

Комментарий исходника

```
Called whenever a property is edited in the details panel
```

<a id="sym-481921"></a>

## SMetaHumanIdentityPromotedFramesEditor::GetPromotedFramesContainerTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 128 · prototype

```
FText SMetaHumanIdentityPromotedFramesEditor::GetPromotedFramesContainerTooltip() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481903)

Комментарий исходника

```
Returns a dynamic tooltip for Promoted Frames Container depending on whether a Pose is selected
```

<a id="sym-481922"></a>

## SMetaHumanIdentityPromotedFramesEditor::GetPromoteFrameButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 131 · prototype

```
FText SMetaHumanIdentityPromotedFramesEditor::GetPromoteFrameButtonTooltip() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481904)

Комментарий исходника

```
Returns a dynamic tooltip for Promote a Frame button
```

<a id="sym-481923"></a>

## SMetaHumanIdentityPromotedFramesEditor::GetDemoteFrameButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 134 · prototype

```
FText SMetaHumanIdentityPromotedFramesEditor::GetDemoteFrameButtonTooltip() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481905)

Комментарий исходника

```
Returns a dynamic tooltip for Demote a Frame button
```

<a id="sym-481924"></a>

## SMetaHumanIdentityPromotedFramesEditor::BindCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 138 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0482.md#sym-481863)

Комментарий исходника

```
Bind commands to actions that are specific for handling promoted frames
```

<a id="sym-481925"></a>

## SMetaHumanIdentityPromotedFramesEditor::IsSelectionValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 141 · prototype

```
bool SMetaHumanIdentityPromotedFramesEditor::IsSelectionValid() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481864)

Комментарий исходника

```
Returns true if the current selection is a valid index
```

<a id="sym-481926"></a>

## SMetaHumanIdentityPromotedFramesEditor::AddPromotedFrameButton

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 144 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::AddPromotedFrameButton(class UMetaHumanIdentityPromotedFrame * InPromotedFrame,int32 InIndex)
```

[Разбор связанной реализации](symbols-0482.md#sym-481865)

Комментарий исходника

```
Adds a Promoted Frame button at the given index
```

<a id="sym-481927"></a>

## SMetaHumanIdentityPromotedFramesEditor::RemovePromotedFrameButton

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 147 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::RemovePromotedFrameButton(int32 InIndex)
```

[Разбор связанной реализации](symbols-0482.md#sym-481867)

Комментарий исходника

```
Removes an Promoted Frame button at the given index. Does nothing if the index is not in valid
```

<a id="sym-481928"></a>

## SMetaHumanIdentityPromotedFramesEditor::AddAllPromotedFrameButtons

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 150 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::AddAllPromotedFrameButtons()
```

[Разбор связанной реализации](symbols-0482.md#sym-481868)

Комментарий исходника

```
Adds Promoted Frame buttons to the UI with playback restriction added where applicable
```

<a id="sym-481929"></a>

## SMetaHumanIdentityPromotedFramesEditor::AddButtonsForPromotedFrames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 153 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::AddButtonsForPromotedFrames(const TArray<UMetaHumanIdentityPromotedFrame * > & InPromotedFrames)
```

[Разбор связанной реализации](symbols-0482.md#sym-481869)

Комментарий исходника

```
Adds Promoted Frame buttons for the list provided
```

<a id="sym-481930"></a>

## SMetaHumanIdentityPromotedFramesEditor::RemoveAllPromotedFrameButtons

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 156 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::RemoveAllPromotedFrameButtons()
```

[Разбор связанной реализации](symbols-0482.md#sym-481872)

Комментарий исходника

```
Remove all Promoted Frame buttons from the UI. This will also clear the current selection, if there is one
```

<a id="sym-481931"></a>

## SMetaHumanIdentityPromotedFramesEditor::ClearSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 159 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::ClearSelection()
```

[Разбор связанной реализации](symbols-0482.md#sym-481873)

Комментарий исходника

```
Clears the selection
```

<a id="sym-481932"></a>

## SMetaHumanIdentityPromotedFramesEditor::IsPoseValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 162 · prototype

```
bool SMetaHumanIdentityPromotedFramesEditor::IsPoseValid() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481874)

Комментарий исходника

```
Returns true if we are currently editing a valid Identity Pose with a valid Promoted Frame Class that can be instantiated
```

<a id="sym-481933"></a>

## SMetaHumanIdentityPromotedFramesEditor::IsPromotedFrameNumberBelowLimit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 165 · prototype

```
bool SMetaHumanIdentityPromotedFramesEditor::IsPromotedFrameNumberBelowLimit() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481875)

Комментарий исходника

```
Returns true if maximum number of promoted frames
```

<a id="sym-481934"></a>

## SMetaHumanIdentityPromotedFramesEditor::UndoControlVertexManipulation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 168 · prototype

```
bool SMetaHumanIdentityPromotedFramesEditor::UndoControlVertexManipulation(const class FTransaction * InTransaction,const UMetaHumanIdentityPromotedFrame * InSelectedPromotedFrame,bool InIsRedo) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481878)

Комментарий исходника

```
Returns true if undo operation involved reverting control vertex manipulation only
```

<a id="sym-481935"></a>

## SMetaHumanIdentityPromotedFramesEditor::SetFrontFrameFromDialog

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 171 · prototype

```
bool SMetaHumanIdentityPromotedFramesEditor::SetFrontFrameFromDialog()
```

[Разбор связанной реализации](symbols-0482.md#sym-481879)

Комментарий исходника

```
Creates a dialog prompting user to set first promoted frame as front
```

<a id="sym-481936"></a>

## SMetaHumanIdentityPromotedFramesEditor::GetPromotedFrameButton

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 174 · prototype

```
TSharedRef<class SPromotedFrameButton> SMetaHumanIdentityPromotedFramesEditor::GetPromotedFrameButton(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481880)

Комментарий исходника

```
Returns a reference to the Promoted Frame button at the given index
```

<a id="sym-481937"></a>

## SMetaHumanIdentityPromotedFramesEditor::GetPromotedFrameContextMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 177 · prototype

```
TSharedRef<SWidget> SMetaHumanIdentityPromotedFramesEditor::GetPromotedFrameContextMenu(int32 InPromotedFrameIndex)
```

[Разбор связанной реализации](symbols-0482.md#sym-481881)

Комментарий исходника

```
Creates the context menu for the promoted frame of the given index
```

<a id="sym-481938"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandleOnRemovePromotedFrameClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 180 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::HandleOnRemovePromotedFrameClicked(int32 InPromotedFrameIndex=INDEX_NONE,bool bInBroadcast=true)
```

[Разбор связанной реализации](symbols-0482.md#sym-481886)

Комментарий исходника

```
Called when the unpromote button is clicked
```

<a id="sym-481939"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameButtonClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 183 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameButtonClicked(class UMetaHumanIdentityPromotedFrame * InPromotedFrame,int32 InIndex)
```

[Разбор связанной реализации](symbols-0482.md#sym-481890)

Комментарий исходника

```
Called when one Promoted Frame button is clicked in the UI
```

<a id="sym-481940"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandleIdentityPoseCaptureDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 186 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::HandleIdentityPoseCaptureDataChanged(bool bInResetRanges)
```

[Разбор связанной реализации](symbols-0482.md#sym-481891)

Комментарий исходника

```
Called when the capture source of the pose changes externally
```

<a id="sym-481941"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandleViewportCameraMoved

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 189 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::HandleViewportCameraMoved()
```

[Разбор связанной реализации](symbols-0482.md#sym-481892)

Комментарий исходника

```
Called when the camera in the viewport moves. Used to update the camera transform of the selected promoted frame
```

<a id="sym-481942"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandleViewportCameraStopped

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 192 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::HandleViewportCameraStopped()
```

[Разбор связанной реализации](symbols-0482.md#sym-481893)

Комментарий исходника

```
Called when the camera in the viewport stops moving. Used to commit the transaction holding camera transformation changes
```

<a id="sym-481943"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandleViewportSettingsChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 195 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::HandleViewportSettingsChanged()
```

[Разбор связанной реализации](symbols-0482.md#sym-481894)

Комментарий исходника

```
Called when the viewport settings has changed. Used to store any relevant changes into the select promoted frame
```

<a id="sym-481944"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandleShouldUnlockNavigation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 198 · prototype

```
bool SMetaHumanIdentityPromotedFramesEditor::HandleShouldUnlockNavigation() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481895)

<a id="sym-481945"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameTrackingModeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 201 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameTrackingModeChanged(class UMetaHumanIdentityPromotedFrame * InPromotedFrame,bool bInTrackOnChange) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481896)

Комментарий исходника

```
Handles a change in the tracking mode of a Promoted Frame
```

<a id="sym-481946"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameCameraTransformChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 204 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameCameraTransformChanged(class UMetaHumanIdentityPromotedFrame * InPromotedFrame) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481897)

Комментарий исходника

```
Updates the viewport camera when the Promoted Frame camera transform changes and this is the currently selected Promoted Frame
```

<a id="sym-481947"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameToggleNavigationLocked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 207 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::HandlePromotedFrameToggleNavigationLocked(class UMetaHumanIdentityPromotedFrame * InPromotedFrame) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481898)

Комментарий исходника

```
Handles changes in the navigation locked state of the given Promoted Frame
```

<a id="sym-481948"></a>

## SMetaHumanIdentityPromotedFramesEditor::HandleFrontViewToggled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 210 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::HandleFrontViewToggled(UMetaHumanIdentityPromotedFrame * InPromotedFrame)
```

[Разбор связанной реализации](symbols-0482.md#sym-481899)

Комментарий исходника

```
Handles changes in the front view selection for promoted frames. Only 1 promoted frame can be labeled as front
```

<a id="sym-481949"></a>

## SMetaHumanIdentityPromotedFramesEditor::RegisterPromotedFrameCameraTransformChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 213 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::RegisterPromotedFrameCameraTransformChange(class UMetaHumanIdentityPromotedFrame * InPromotedFrame) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481900)

Комментарий исходника

```
Registers the HandlePromotedFrameCameraTransformChanged as a delegate called when the camera transform changes in the Promoted Frame
```

<a id="sym-481950"></a>

## SMetaHumanIdentityPromotedFramesEditor::StoreRenderingState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 216 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::StoreRenderingState(class UMetaHumanIdentityPromotedFrame * InPromotedFrame) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481901)

Комментарий исходника

```
Stores the current rendering state in the given Promoted Frame
```

<a id="sym-481951"></a>

## SMetaHumanIdentityPromotedFramesEditor::LoadRenderingState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 219 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::LoadRenderingState(class UMetaHumanIdentityPromotedFrame * InPromotedFrame) const
```

[Разбор связанной реализации](symbols-0482.md#sym-481902)

Комментарий исходника

```
Loads the rendering state stored in the Promoted Frame and sets it in the viewport
```

<a id="sym-481952"></a>

## SMetaHumanIdentityPromotedFramesEditor::IsFreeRoamingCameraButtonCheckedHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 271 · prototype

```
ECheckBoxState SMetaHumanIdentityPromotedFramesEditor::IsFreeRoamingCameraButtonCheckedHandler() const
```

[Разбор связанной реализации](symbols-0482.md#sym-481854)

Комментарий исходника

```
A delegate that returns the checked state of the Free Roam camera mode button
```

<a id="sym-481953"></a>

## SMetaHumanIdentityPromotedFramesEditor::OnFreeRoamingCameraCheckStateChangedHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 274 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::OnFreeRoamingCameraCheckStateChangedHandler(ECheckBoxState InCheckState)
```

[Разбор связанной реализации](symbols-0482.md#sym-481855)

Комментарий исходника

```
A delegate to call when the check state of Free Roaming camera toggle is changed
```

<a id="sym-481954"></a>

## SMetaHumanIdentityPromotedFramesEditor::OnCheckStateChangedHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentityEditor/Private/UI/SMetaHumanIdentityPromotedFramesEditor.h, строка 277 · prototype

```
void SMetaHumanIdentityPromotedFramesEditor::OnCheckStateChangedHandler(enum ECheckBoxState InCheckState)
```

[Разбор связанной реализации](symbols-0482.md#sym-481856)

Комментарий исходника

```
A delegate to call when the check state of any button in the Promoted Frames Timeline is checked (clears out the selection)
```

<a id="sym-481955"></a>

## STrackerImageViewerTest::SplineDensePoints

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CurveEditingTests.cpp, строка 12 · function

```
const TMap<FString,TArray<FVector2D>> & STrackerImageViewerTest::SplineDensePoints()
```

Границы Ctags · строки 12–12

```
12 Возвращает STrackerImageViewer::ViewState.SplineDensePoints
```

<a id="sym-481956"></a>

## STrackerImageViewerTest::ControlVerticesOnAllSplines

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CurveEditingTests.cpp, строка 13 · function

```
const TArray<FControlVertex> & STrackerImageViewerTest::ControlVerticesOnAllSplines()
```

Границы Ctags · строки 13–13

```
13 Возвращает STrackerImageViewer::ViewState.ControlVerticesForDraw
```

<a id="sym-481957"></a>

## STrackerImageViewerTest::SplineDensePointsImageSpace

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CurveEditingTests.cpp, строка 14 · function

```
const TMap<FString,TArray<FVector2D>> & STrackerImageViewerTest::SplineDensePointsImageSpace()
```

Границы Ctags · строки 14–14

```
14 Возвращает STrackerImageViewer::ViewState.SplineDensePointsImageSpace
```

<a id="sym-481958"></a>

## STrackerImageViewerTest::GetHighlightCurveName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CurveEditingTests.cpp, строка 15 · function

```
const FString & STrackerImageViewerTest::GetHighlightCurveName()
```

Границы Ctags · строки 15–15

```
15 Возвращает STrackerImageViewer::ViewState.HighlightedCurveName
```

<a id="sym-481959"></a>

## STrackerImageViewerTest::GetHighlightPointID

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CurveEditingTests.cpp, строка 16 · function

```
const int32 & STrackerImageViewerTest::GetHighlightPointID()
```

Границы Ctags · строки 16–16

```
16 Возвращает STrackerImageViewer::ViewState.HighlightedPointID
```

<a id="sym-481960"></a>

## STrackerImageViewerTest::GetSelectedPointIds

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CurveEditingTests.cpp, строка 17 · function

```
const TSet<int32> & STrackerImageViewerTest::GetSelectedPointIds()
```

Границы Ctags · строки 17–17

```
17 Возвращает STrackerImageViewer::ViewState.SelectedPointIds
```

<a id="sym-481961"></a>

## STrackerImageViewerTest::GetSelectedCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CurveEditingTests.cpp, строка 18 · function

```
const TSet<FString> & STrackerImageViewerTest::GetSelectedCurves()
```

Границы Ctags · строки 18–18

```
18 Возвращает STrackerImageViewer::ViewState.SelectedCurveNames
```

<a id="sym-481962"></a>

## STrackerImageViewerTest::SetUVRegion

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CurveEditingTests.cpp, строка 20 · function

```
void STrackerImageViewerTest::SetUVRegion(FBox2d InUV)
```

AST · строки 20–25

```
22 Объявляет — FSlateBrush* CurrentSlateBrush = const_cast<FSlateBrush*>(STrackerImageViewer::GetImageAttribute().Get());
23 Вызывает CurrentSlateBrush->SetUVRegion(InUV)
24 Вызывает UpdateDisplayedDataForWidget()
```

<a id="sym-481963"></a>

## STrackerImageViewerTest::ResolveHighlightingForTesting

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CurveEditingTests.cpp, строка 27 · function

```
void STrackerImageViewerTest::ResolveHighlightingForTesting(const FVector2D & InMousePosition)
```

Передаёт управление STrackerImageViewer::ResolveHighlightingForMouseMove с аргументами InMousePosition. Сам вызов записан как отдельная инструкция.

AST · строки 27–27

```
27 Вызывает STrackerImageViewer::ResolveHighlightingForMouseMove(InMousePosition)
```

<a id="sym-481964"></a>

## STrackerImageViewerTest::ResolveSelectionForTesting

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CurveEditingTests.cpp, строка 28 · function

```
void STrackerImageViewerTest::ResolveSelectionForTesting(const FVector2D & InMousePosition)
```

AST · строки 28–28

```
28 Вызывает STrackerImageViewer::ResolveSelectionForMouseClick(FPointerEvent(), InMousePosition)
```

<a id="sym-481965"></a>

## STrackerImageViewerTest::PopulateSelectionForTesting

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CurveEditingTests.cpp, строка 29 · function

```
void STrackerImageViewerTest::PopulateSelectionForTesting()
```

Передаёт управление STrackerImageViewer::PopulateSelectionListForMouseClick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–29

```
29 Вызывает STrackerImageViewer::PopulateSelectionListForMouseClick()
```

<a id="sym-481966"></a>

## STrackerImageViewerTest::ResolveAddRemoveForTesting

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CurveEditingTests.cpp, строка 30 · function

```
void STrackerImageViewerTest::ResolveAddRemoveForTesting(const FVector2D & InMousePos,bool bAdd)
```

Передаёт управление STrackerImageViewer::AddRemoveKey с аргументами InMousePos, bAdd. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает STrackerImageViewer::AddRemoveKey(InMousePos, bAdd)
```

<a id="sym-481967"></a>

## STrackerImageViewerTest::GetSyntheticContourData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CurveEditingTests.cpp, строка 32 · prototype

```
FFrameTrackingContourData STrackerImageViewerTest::GetSyntheticContourData()
```

[Разбор связанной реализации](symbols-0482.md#sym-481969)

<a id="sym-481968"></a>

## FMetaHumanCurveEditingTest::GetTests

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CurveEditingTests.cpp, строка 39 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FMetaHumanCurveEditingTest,"MetaHuman.CurveEditing",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void FMetaHumanCurveEditingTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 39–45

```
41 Объявляет — FString RandomTestName = "All";
43 Вызывает OutBeautifiedNames.Add(RandomTestName)
44 Вызывает OutTestCommands.Add(RandomTestName)
```

<a id="sym-481969"></a>

## STrackerImageViewerTest::GetSyntheticContourData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CurveEditingTests.cpp, строка 47 · function

```
FFrameTrackingContourData STrackerImageViewerTest::GetSyntheticContourData()
```

AST · строки 47–105

```
49 Объявляет — FFrameTrackingContourData SyntheticData;
51 Объявляет — FTrackingContour ContourBrowLowerR;
52 Записывает в ContourBrowLowerR.DensePoints значение { FVector2d(329.67004394531250, 577.97338867187500), FVector2d(324.19082641601562, 578.32299804687500), FVector2d(318.83956909179688, 577.81451416015625), FVector2d(313.38049316406250, 576.94763183593750), FVector2d(307.87203979492188, 575.93103027343750), FVector2d(302.47512817382812, 574.88092041015625), FVector2d(297.30847167968750, 573.66888427734375), FVector2d(292.17279052734375, 572.57336425781250), FVector2d(286.92861938476562, 571.71990966796875), FVector2d(281.54962158203125, 570.99481201171875), FVector2d(276.11950683593750, 570.47888183593750), FVector2d(270.63470458984375, 570.16876220703125), FVector2d(265.09732055664062, 570.20324707031250), FVector2d(259.65829467773438, 570.44165039062500), FVector2d(254.24856567382812, 571.12921142578125), FVector2d(248.93045043945312, 572.35034179687500), FVector2d(243.73986816406250, 573.93267822265625), FVector2d(238.54272460937500, 575.85516357421875), FVector2d(233.34692382812500, 577.90850830078125), FVector2d(228.20697021484375, 579.21087646484375) }
60 Записывает в ContourBrowLowerR.StartPointName значение "pt_brow_intermediate_r"
61 Записывает в ContourBrowLowerR.EndPointName значение "pt_brow_outer_r"
62 Записывает в ContourBrowLowerR.State.bVisible значение true
64 Объявляет — FTrackingContour ContourBrowIntermidiateR;
65 Записывает в ContourBrowIntermidiateR.DensePoints значение { FVector2D(333.50833129882812, 559.82629394531250), FVector2D(333.59500122070312, 563.65576171875000), FVector2D(333.68914794921875, 567.53808593750000), FVector2D(333.40612792968750, 571.44451904296875), FVector2D(332.32318115234375, 575.10467529296875), FVector2D(329.67004394531250, 577.97338867187500) }
68 Записывает в ContourBrowIntermidiateR.StartPointName значение "pt_brow_inner_r"
69 Записывает в ContourBrowIntermidiateR.EndPointName значение "pt_brow_intermediate_r"
70 Записывает в ContourBrowIntermidiateR.State.bVisible значение true
72 Объявляет — FTrackingContour ContourBrowUpperR;
73 Записывает в ContourBrowUpperR.DensePoints значение { FVector2D(333.50833129882812, 559.82629394531250), FVector2D(328.96749877929688, 558.45086669921875), FVector2D(324.16778564453125, 557.11322021484375), FVector2D(319.37722778320312, 555.85107421875000), FVector2D(314.59271240234375, 554.65625000000000), FVector2D(309.71328735351562, 553.53363037109375), FVector2D(304.74124145507812, 552.43603515625000), FVector2D(299.80822753906250, 551.30389404296875), FVector2D(294.87979125976562, 550.08843994140625), FVector2D(289.95217895507812, 548.88195800781250), FVector2D(284.99456787109375, 547.79992675781250), FVector2D(280.04357910156250, 546.89660644531250), FVector2D(275.09033203125000, 546.28887939453125), FVector2D(270.14712524414062, 546.13323974609375), FVector2D(265.25827026367188, 546.42706298828125), FVector2D(260.40686035156250, 547.25274658203125), FVector2D(255.74819946289062, 548.57653808593750), FVector2D(251.33450317382812, 550.45654296875000), FVector2D(247.16979980468750, 552.93878173828125), FVector2D(243.20419311523438, 555.89953613281250), FVector2D(239.44708251953125, 559.25854492187500), FVector2D(235.88970947265625, 563.16815185546875), FVector2D(232.77966308593750, 567.84234619140625), FVector2D(230.30749511718750, 573.46575927734375), FVector2D(228.20697021484375, 579.21087646484375) }
83 Записывает в ContourBrowUpperR.StartPointName значение "pt_brow_inner_r"
84 Записывает в ContourBrowUpperR.EndPointName значение "pt_brow_outer_r"
85 Записывает в ContourBrowUpperR.State.bVisible значение true
87 Объявляет — FTrackingContour PtInnerR;
88 Записывает в PtInnerR.DensePoints значение { FVector2D(333.50833129882812, 559.82629394531250) }
89 Записывает в PtInnerR.State.bVisible значение true
90 Объявляет — FTrackingContour PtIntermediateR;
91 Записывает в PtIntermediateR.DensePoints значение { FVector2D(329.67004394531250, 577.97338867187500) }
92 Записывает в PtIntermediateR.State.bVisible значение true
93 Объявляет — FTrackingContour PtOuterR;
94 Записывает в PtOuterR.DensePoints значение { FVector2D(228.20697021484375, 579.21087646484375) }
95 Записывает в PtOuterR.State.bVisible значение true
97 Вызывает SyntheticData.TrackingContours.Add("crv_brow_lower_r", ContourBrowLowerR)
98 Вызывает SyntheticData.TrackingContours.Add("crv_brow_intermediate_r", ContourBrowIntermidiateR)
99 Вызывает SyntheticData.TrackingContours.Add("crv_brow_upper_r", ContourBrowUpperR)
100 Вызывает SyntheticData.TrackingContours.Add("pt_brow_outer_r", PtOuterR)
101 Вызывает SyntheticData.TrackingContours.Add("pt_brow_intermediate_r", PtIntermediateR)
102 Вызывает SyntheticData.TrackingContours.Add("pt_brow_inner_r", PtInnerR)
104 Возвращает SyntheticData
```

<a id="sym-481970"></a>

## FMetaHumanCurveEditingTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CurveEditingTests.cpp, строка 107 · function

```
bool FMetaHumanCurveEditingTest::RunTest(const FString & Parameters)
```

AST · строки 107–323

```
109 Объявляет — TSharedPtr<STrackerImageViewerTest> TrackerImageViewer;
110 Вызывает SAssignNew(TrackerImageViewer, STrackerImageViewerTest)
111 Вызывает TrackerImageViewer->Setup(false)
113 Объявляет — FFrameTrackingContourData SyntheticData = TrackerImageViewer->GetSyntheticContourData();
115 Объявляет — TObjectPtr<UMetaHumanContourData> ContourData = NewObject<UMetaHumanContourData>();
116 Объявляет — TSharedPtr<FMetaHumanCurveDataController> ContourDataController = MakeShared<FMetaHumanCurveDataController>(ContourData);
118 Объявляет — const FString ConfigVersion = "0.0";
119 Вызывает ContourDataController->InitializeContoursFromConfig(SyntheticData, ConfigVersion)
121 Объявляет — FBox2D FootageScreenRect;
122 Записывает в FootageScreenRect.Min значение { 290.87261962890625, -0.56385308504104614 }
123 Записывает в FootageScreenRect.Max значение { 595.52435302734375, 540.43609619140625 }
124 Записывает в FootageScreenRect.bIsValid значение true
125 Вызывает TrackerImageViewer->ResetTrackerImageScreenRect(FootageScreenRect)
126 Вызывает TrackerImageViewer->SetTrackerImageSize(FIntPoint(720, 1280))
128 Объявляет — FDeprecateSlateVector2D& SlateGeometrySize = const_cast<FDeprecateSlateVector2D&>(TrackerImageViewer->GetPersistentState().AllottedGeometry.Size);
129 Записывает в SlateGeometrySize значение FVector2f{ 888.58856201171875, 541.96215820312500 }
130 Вызывает TrackerImageViewer->SetDataControllerForCurrentFrame(ContourDataController)
134 Вызывает TestEqual(TEXT("Widget space point number"), TrackerImageViewer->SplineDensePoints()["crv_brow_lower_r"].Num(), 20)
135 Вызывает TestEqual(TEXT("Widget space point number"), TrackerImageViewer->SplineDensePoints()["crv_brow_intermediate_r"].Num(), 6)
136 Вызывает TestEqual(TEXT("Widget space point number"), TrackerImageViewer->SplineDensePoints()["crv_brow_upper_r"].Num(), 25)
138 Объявляет — TArray<FVector2D> LowerBrowPoints = TrackerImageViewer->SplineDensePoints()["crv_brow_lower_r"];
139 Вызывает TestEqual(TEXT("Widget space point position"), LowerBrowPoints[0], FVector2D(430.36505065318198, 243.69096230603753))
140 Вызывает TestEqual(TEXT("Widget space point position"), LowerBrowPoints[3], FVector2D(423.47249526180741, 243.25693647532412))
141 Вызывает TestEqual(TEXT("Widget space point position"), LowerBrowPoints[14], FVector2D(398.45215608251488, 240.79500333144227))
143 Вызывает TestEqual(TEXT("Image space point number"), TrackerImageViewer->SplineDensePointsImageSpace()["crv_brow_lower_r"].Num(), 20)
144 Вызывает TestEqual(TEXT("Image space point number"), TrackerImageViewer->SplineDensePointsImageSpace()["crv_brow_intermediate_r"].Num(), 6)
145 Вызывает TestEqual(TEXT("Image space point number"), TrackerImageViewer->SplineDensePointsImageSpace()["crv_brow_upper_r"].Num(), 25)
147 Объявляет — TArray<FVector2D> IntermediatePoints = TrackerImageViewer->SplineDensePointsImageSpace()["crv_brow_intermediate_r"];
148 Вызывает TestEqual(TEXT("Image space point position"), IntermediatePoints[0], FVector2D(333.50833129882812, 559.82629394531250))
149 Вызывает TestEqual(TEXT("Image space point position"), IntermediatePoints[4], FVector2D(332.32318115234375, 575.10467529296875))
150 Вызывает TestEqual(TEXT("Image space point position"), IntermediatePoints[5], FVector2D(329.67004394531250, 577.97338867187500))
152 Объявляет — const TArray<FControlVertex>& AllControlPoints = TrackerImageViewer->ControlVerticesOnAllSplines();
153 Вызывает TestEqual(TEXT("Number of control points"), AllControlPoints.Num(), 17)
154 Вызывает TestEqual(TEXT("Control point position"), AllControlPoints[16].PointPosition, FVector2D(431.98913523030672, 236.01242916076961))
155 Вызывает TestEqual(TEXT("Control point position"), AllControlPoints[6].PointPosition, FVector2D(431.48766572132911, 242.47713105116659))
156 Вызывает TestEqual(TEXT("Control point position"), AllControlPoints[12].PointPosition, FVector2D(392.18924288831442, 235.77219898837308))
158 Вызывает TestEqual(TEXT("Control Point Curves"), AllControlPoints[16].CurveNames.Num(), 2)
159 Вызывает TestEqual(TEXT("Control Point Curves"), AllControlPoints[16].CurveNames[0], "crv_brow_intermediate_r")
160 Вызывает TestEqual(TEXT("Control Point Curves"), AllControlPoints[16].CurveNames[1], "crv_brow_upper_r")
164 Объявляет — FBox2d ZoomedImage;
165 Записывает в ZoomedImage.Min значение FVector2D(0.423648, 0.395327)
166 Записывает в ZoomedImage.Max значение FVector2D(0.499926, 0.471605)
167 Вызывает TrackerImageViewer->SetUVRegion(ZoomedImage)
169 Объявляет — TArray<FVector2D> TestHighlightPositions;
170 Вызывает TestHighlightPositions.Add({ 135.0, 349.2 })
171 Вызывает TestHighlightPositions.Add({ 249.0, 279.2 })
172 Вызывает TestHighlightPositions.Add({ 468.0, 194.2 })
173 Вызывает TestHighlightPositions.Add({ 518.0, 233.2 })
174 Вызывает TestHighlightPositions.Add({ 622.0, 278.2 })
175 Вызывает TestHighlightPositions.Add({ 730.0, 268.2 })
176 Вызывает TestHighlightPositions.Add({ 154.0, 380.2 })
178 Перебор — for (const FVector2D& HighlightPos : TestHighlightPositions)
180   Вызывает TrackerImageViewer->ResolveHighlightingForTesting(HighlightPos)
181   Вызывает TestEqual(TEXT("UpperCurveHighlight"), TrackerImageViewer->GetHighlightCurveName(), "crv_brow_upper_r")
182   Вызывает TestEqual(TEXT("UpperCurveHighlight"), TrackerImageViewer->GetHighlightPointID(), 0)
185 Объявляет — FVector2D IntermediateCurveHighlightPos1 = { 720.0, 292.2 };
186 Объявляет — FVector2D NoHighlightPos1 = { 695.0, 306.2 };
187 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(IntermediateCurveHighlightPos1)
188 Вызывает TestEqual(TEXT("UpperCurveHighlight"), TrackerImageViewer->GetHighlightCurveName(), "crv_brow_intermediate_r")
189 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(NoHighlightPos1)
190 Вызывает TestEqual(TEXT("UpperCurveHighlight"), TrackerImageViewer->GetHighlightCurveName(), "")
192 Объявляет — FVector2D IntermediateCurveHighlightPos2 = { 728.0, 328.2 };
193 Объявляет — FVector2D HighlightPointOnCurve = { 727.0, 349.2 };
194 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(IntermediateCurveHighlightPos2)
195 Вызывает TestEqual(TEXT("UpperCurveHighlight"), TrackerImageViewer->GetHighlightCurveName(), "crv_brow_intermediate_r")
196 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(HighlightPointOnCurve)
197 Вызывает TestEqual(TEXT("UpperCurveHighlight"), TrackerImageViewer->GetHighlightCurveName(), "")
199 Объявляет — FVector2D IntermediateCurveHighlightPos3 = { 712.0, 380.2 };
200 Объявляет — FVector2D NoHighlightPos3 = { 616.0, 324.2 };
201 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(IntermediateCurveHighlightPos3)
202 Вызывает TestEqual(TEXT("UpperCurveHighlight"), TrackerImageViewer->GetHighlightCurveName(), "crv_brow_intermediate_r")
203 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(NoHighlightPos3)
204 Вызывает TestEqual(TEXT("UpperCurveHighlight"), TrackerImageViewer->GetHighlightCurveName(), "")
206 Объявляет — FVector2D PointHighlightPos1 = { 144.0, 394.2 };
207 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(PointHighlightPos1)
208 Вызывает TestEqual(TEXT("UpperCurveHighlight"), TrackerImageViewer->GetHighlightPointID(), 15)
209 Объявляет — FVector2D PointHighlightPos2 = { 288.0, 348.2 };
210 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(PointHighlightPos2)
211 Вызывает TestEqual(TEXT("UpperCurveHighlight"), TrackerImageViewer->GetHighlightPointID(), 4)
212 Объявляет — FVector2D PointHighlightPos3 = { 432.0, 214.2 };
213 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(PointHighlightPos3)
214 Вызывает TestEqual(TEXT("UpperCurveHighlight"), TrackerImageViewer->GetHighlightPointID(), 9)
215 Объявляет — FVector2D PointHighlightPos4 = { 731.0, 282.2 };
216 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(PointHighlightPos4)
217 Вызывает TestEqual(TEXT("UpperCurveHighlight"), TrackerImageViewer->GetHighlightPointID(), 17)
218 Вызывает TestEqual(TEXT("UpperCurveHighlight"), TrackerImageViewer->GetHighlightCurveName(), "")
220 Объявляет — FBox2d ZoomedExtreme;
221 Записывает в ZoomedExtreme.Min значение FVector2D(0.460252, 0.437207)
222 Записывает в ZoomedExtreme.Max значение FVector2D(0.480338, 0.457293)
223 Вызывает TrackerImageViewer->SetUVRegion(ZoomedExtreme)
225 Объявляет — FVector2D LowerCurveHighlightPosStart = { 60.0, 191.2 };
226 Объявляет — FVector2D LowerCurveHighlightPosEnd = { 818.0, 330.2 };
227 Объявляет — FVector2D DeltaIncrement = (LowerCurveHighlightPosEnd - LowerCurveHighlightPosStart) / 10.0;
229 Цикл — for (int32 Ctr = 0; Ctr < 10; ++Ctr)
231   Вызывает TrackerImageViewer->ResolveHighlightingForTesting(LowerCurveHighlightPosStart)
232   Вызывает TestEqual(TEXT("UpperCurveHighlight"), TrackerImageViewer->GetHighlightCurveName(), "crv_brow_lower_r")
233   Обновляет LowerCurveHighlightPosStart операцией += с DeltaIncrement
239 Вызывает TrackerImageViewer->ResolveSelectionForTesting({})
240 Вызывает TestEqual(TEXT("Selection"), TrackerImageViewer->GetSelectedCurves().Num(), 1)
241 Вызывает TestTrue(TEXT("Selection"), TrackerImageViewer->GetSelectedCurves().Contains("crv_brow_lower_r"))
242 Вызывает TestEqual(TEXT("Selection"), TrackerImageViewer->GetSelectedPointIds().Num(), 7)
244 Объявляет — FBox2d ZoomOnBrow;
245 Записывает в ZoomOnBrow.Min значение FVector2D(0.432912, 0.406458)
246 Записывает в ZoomOnBrow.Max значение FVector2D(0.49022, 0.463767)
247 Вызывает TrackerImageViewer->SetUVRegion(ZoomOnBrow)
249 Объявляет — FVector2D SelectionMousePos = FVector2D(536.0, 195.2);
250 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(SelectionMousePos)
251 Вызывает TrackerImageViewer->ResolveSelectionForTesting(SelectionMousePos)
253 Вызывает TestEqual(TEXT("Selection"), TrackerImageViewer->GetSelectedCurves().Num(), 1)
254 Вызывает TestTrue(TEXT("Selection"), TrackerImageViewer->GetSelectedCurves().Contains("crv_brow_upper_r"))
255 Вызывает TestEqual(TEXT("Selection"), TrackerImageViewer->GetSelectedPointIds().Num(), 9)
259 Объявляет — FDeprecateSlateVector2D DummyResetPosition;
260 Объявляет — FPointerEvent LeftDown = FPointerEvent(0, 0, DummyResetPosition, DummyResetPosition, 0.0, true);
261 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(FVector2D(100.0, 100.0))
262 Вызывает TrackerImageViewer->OnMouseButtonDown(FGeometry(), LeftDown)
264 Вызывает TestEqual(TEXT("Selection"), TrackerImageViewer->GetSelectedCurves().Num(), 0)
265 Вызывает TestEqual(TEXT("Selection"), TrackerImageViewer->GetSelectedPointIds().Num(), 0)
268 Объявляет — TArray<FVector2D> AllIntermidCurvePositions = { { 796.0, 409.2 } , { 815.0, 385.2 }, { 824.0, 360.2 }, { 826.0, 274.2 } };
269 Перебор — for (const FVector2D& Position : AllIntermidCurvePositions)
271   Вызывает TrackerImageViewer->ResolveHighlightingForTesting(Position)
272   Вызывает TrackerImageViewer->PopulateSelectionForTesting()
275 Вызывает TestTrue(TEXT("Selection"), TrackerImageViewer->GetSelectedCurves().Contains("crv_brow_intermediate_r"))
276 Вызывает TestEqual(TEXT("Selection"), TrackerImageViewer->GetSelectedPointIds().Num(), 4)
279 Вызывает TrackerImageViewer->PopulateSelectionForTesting()
280 Вызывает TestTrue(TEXT("Selection"), TrackerImageViewer->GetSelectedCurves().IsEmpty())
281 Вызывает TestEqual(TEXT("Selection"), TrackerImageViewer->GetSelectedPointIds().Num(), 3)
286 Объявляет — FVector2D PointForIdQuery = { 200.0, 365.2 };
287 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(PointForIdQuery)
288 Вызывает TestEqual(TEXT("AddRemovePoint"), TrackerImageViewer->GetHighlightPointID(), 5)
290 Объявляет — FVector2D AddPointOnCurve1 = { 116.0, 396.2 };
291 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(AddPointOnCurve1)
292 Вызывает TrackerImageViewer->ResolveAddRemoveForTesting(AddPointOnCurve1, true)
293 Вызывает TestEqual(TEXT("Number of control points"), AllControlPoints.Num(), 18)
295 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(PointForIdQuery)
296 Вызывает TestEqual(TEXT("AddRemovePoint"), TrackerImageViewer->GetHighlightPointID(), 5)
298 Объявляет — FVector2D AddPointOnCurve2 = { 759.0, 410.2 };
299 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(AddPointOnCurve2)
300 Вызывает TrackerImageViewer->ResolveAddRemoveForTesting(AddPointOnCurve2, true)
301 Вызывает TestEqual(TEXT("Number of control points"), AllControlPoints.Num(), 19)
303 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(PointForIdQuery)
304 Вызывает TestEqual(TEXT("AddRemovePoint"), TrackerImageViewer->GetHighlightPointID(), 6)
306 Объявляет — FVector2D AddRemovePointUpperBrow = { 572.0, 210.2 };
307 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(AddRemovePointUpperBrow)
308 Вызывает TrackerImageViewer->ResolveAddRemoveForTesting(AddRemovePointUpperBrow, true)
309 Вызывает TestEqual(TEXT("Number of control points"), AllControlPoints.Num(), 20)
310 Вызывает TrackerImageViewer->ResolveAddRemoveForTesting(AddRemovePointUpperBrow, false)
311 Вызывает TestEqual(TEXT("Number of control points"), AllControlPoints.Num(), 19)
313 Объявляет — FVector2D PointTooCloseToExisting = { 677.0, 234.2 };
314 Вызывает TrackerImageViewer->ResolveHighlightingForTesting(PointTooCloseToExisting)
315 Вызывает TrackerImageViewer->ResolveAddRemoveForTesting(PointTooCloseToExisting, true)
316 Вызывает TestEqual(TEXT("Number of control points"), AllControlPoints.Num(), 19)
322 Возвращает true
```

<a id="sym-481971"></a>

## CustomMaterialUtils::SetupExpression

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CustomMaterialUtils.cpp, строка 16 · function

```
void CustomMaterialUtils::SetupExpression(UMaterialExpressionTextureObjectParameter * InExpression,const FName & InName,bool bInUseExternalSampler)
```

AST · строки 16–24

```
18 Записывает в InExpression->ParameterName значение InName
19 Вызывает InExpression->SetDefaultTexture()
20 Если (bInUseExternalSampler)
22   Записывает в InExpression->SamplerType значение EMaterialSamplerType::SAMPLERTYPE_External
```

<a id="sym-481972"></a>

## CustomMaterialUtils::SetupExpression

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CustomMaterialUtils.cpp, строка 26 · function

```
void CustomMaterialUtils::SetupExpression(UMaterialExpressionScalarParameter * InExpression,const FName & InName,bool bInUseExternalSampler)
```

AST · строки 26–30

```
28 Записывает в InExpression->ParameterName значение InName
29 Записывает в InExpression->DefaultValue значение 0.0
```

<a id="sym-481973"></a>

## CustomMaterialUtils::SetupExpression

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CustomMaterialUtils.cpp, строка 32 · function

```
void CustomMaterialUtils::SetupExpression(UMaterialExpressionVectorParameter * InExpression,const FName & InName,bool bInUseExternalSampler)
```

AST · строки 32–36

```
34 Записывает в InExpression->ParameterName значение InName
35 Записывает в InExpression->DefaultValue значение FLinearColor{ ForceInit }
```

<a id="sym-481974"></a>

## CustomMaterialUtils::SetupExpression

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CustomMaterialUtils.cpp, строка 38 · function

```
void CustomMaterialUtils::SetupExpression(UMaterialExpression * InExpression,const FName & InName,bool bInUseExternalSampler)
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-481975"></a>

## CustomMaterialUtils::CreateMovieContourDepthMaterial

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CustomMaterialUtils.cpp, строка 42 · function

```
UMaterialInstanceDynamic * CustomMaterialUtils::CreateMovieContourDepthMaterial(const FName & InName,bool bInUseExternalSampler,int32 InDepthComponent)
```

AST · строки 42–145

```
44 Объявляет — UMaterialFactoryNew* MaterialFactory = NewObject<UMaterialFactoryNew>();
47 Объявляет — UMaterial* ClipMaterial = Cast<UMaterial>(MaterialFactory->FactoryCreateNew(UMaterial::StaticClass(), GetTransientPackage(), InName, RF_Transient, NULL, GWarn));
49 Объявляет — UMaterialExpressionCustom* ClipCustomNode = NewObject<UMaterialExpressionCustom>(ClipMaterial);
51 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionTextureObjectParameter>("Movie", ClipMaterial, ClipCustomNode, bInUseExternalSampler)
52 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionTextureObjectParameter>("Contours", ClipMaterial, ClipCustomNode)
53 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionTextureCoordinate>("TexCoord", ClipMaterial, ClipCustomNode)
54 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("ShowDarken", ClipMaterial, ClipCustomNode)
55 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("ShowContours", ClipMaterial, ClipCustomNode)
56 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("DepthNear", ClipMaterial, ClipCustomNode)
57 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("DepthFar", ClipMaterial, ClipCustomNode)
58 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("DepthComponent", ClipMaterial, ClipCustomNode)
59 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("Undistort", ClipMaterial, ClipCustomNode)
60 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("cx", ClipMaterial, ClipCustomNode)
61 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("cy", ClipMaterial, ClipCustomNode)
62 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("fx", ClipMaterial, ClipCustomNode)
63 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("fy", ClipMaterial, ClipCustomNode)
64 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("k1", ClipMaterial, ClipCustomNode)
65 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("k2", ClipMaterial, ClipCustomNode)
66 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("k3", ClipMaterial, ClipCustomNode)
67 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("p1", ClipMaterial, ClipCustomNode)
68 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("p2", ClipMaterial, ClipCustomNode)
70 Объявляет — const FString ClipCode = R"|(

// UV coords for nearest neightbour sampling - reduces artifacts
float2 Resolution;
Movie.GetDimensions(Resolution.x, Resolution.y);

if (Undistort > 0.5)
{
    const float xf = TexCoord.x * Resolution.x;
    const float yf = TexCoord.y * Resolution.y;

    const float ix = (xf - cx) / fx;
    const float iy = (yf - cy) / fy;
    const float r2 = ix * ix + iy * iy;
    const float r4 = r2 * r2;
    const float r6 = r4 * r2;
    const float radial = 1.0 + k1 * r2 + k2 * r4 + k3 * r6;
	// note that in titan, the MetaShape representation is used which flips p1 and p2 so the code below is not identical to the titan hlsl shader
	// note that also, we are not using p3 and p4 in UE as they are not supported in the LensFile distortion parameters   
	const float xdash = ix * radial + (p2 * (r2 + 2.0 * ix * ix) + 2.0 * p1 * ix * iy) ; 
    const float ydash = iy * radial + (p1 * (r2 + 2.0 * iy * iy) + 2.0 * p2 * ix * iy) ;

    const float px = fx * xdash + cx;
    const float py = fy * ydash + cy;

    TexCoord = float2(px/Resolution.x, py/Resolution.y);
}

float SampleX = int(TexCoord.x * Resolution.x) + 0.5;
float SampleY = int(TexCoord.y * Resolution.y) + 0.5;

float2 UV;
UV.x = SampleX / Resolution.x;
UV.y = SampleY / Resolution.y;

// Sample movie
float4 MovieSample = Movie.SampleLevel(MovieSampler, UV, 0);

if (ShowDarken > 0.5)
{
	MovieSample *= 0.1;
}

if (ShowContours > 0.5)
{
	float4 ContoursSample = Contours.SampleLevel(ContoursSampler, UV, 0);
	if (ContoursSample[3] > 0.5)
	{
		MovieSample[0] = ContoursSample[0];
		MovieSample[1] = ContoursSample[1];
		MovieSample[2] = ContoursSample[2];
	}
}

return MovieSample;

	)|";
128 Записывает в ClipCustomNode->Code значение ClipCode
129 Вызывает ClipMaterial->SetShadingModel(EMaterialShadingModel::MSM_Unlit)
131 Объявляет — UMaterialEditorOnlyData* ClipMaterialEditorOnly = ClipMaterial->GetEditorOnlyData();
132 Вызывает ClipMaterial->GetExpressionCollection().AddExpression(ClipCustomNode)
133 Записывает в ClipMaterialEditorOnly->EmissiveColor.Expression значение ClipCustomNode
135 Записывает в ClipMaterial->MaterialDomain значение EMaterialDomain::MD_Surface
137 Вызывает ClipMaterial->PreEditChange(nullptr)
138 Вызывает ClipMaterial->PostEditChange()
140 Объявляет — UMaterialInstanceDynamic* ClipMaterialInstance = UMaterialInstanceDynamic::Create(ClipMaterial, nullptr);
142 Вызывает ClipMaterialInstance->SetScalarParameterValue(FName("DepthComponent"), InDepthComponent)
144 Возвращает ClipMaterialInstance
```

<a id="sym-481976"></a>

## CustomMaterialUtils::CreateDepthMeshMaterial

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/CustomMaterialUtils.cpp, строка 147 · function

```
UMaterialInstanceDynamic * CustomMaterialUtils::CreateDepthMeshMaterial(const FName & InName)
```

AST · строки 147–331

```
149 Объявляет — UMaterial* DepthMaterial = NewObject<UMaterial>(GetTransientPackage(), InName);
151 Объявляет — UMaterialEditorOnlyData* DepthMaterialEditorOnly = DepthMaterial->GetEditorOnlyData();
153 Объявляет — UMaterialExpressionCustom* DepthCustomNode = NewObject<UMaterialExpressionCustom>(DepthMaterial);
155 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionTextureObjectParameter>("Movie", DepthMaterial, DepthCustomNode)
156 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionTextureCoordinate>("TexCoord", DepthMaterial, DepthCustomNode)
157 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("DepthNear", DepthMaterial, DepthCustomNode)
158 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("DepthFar", DepthMaterial, DepthCustomNode)
159 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("InvFocal", DepthMaterial, DepthCustomNode)
160 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("InvX", DepthMaterial, DepthCustomNode)
161 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("InvY", DepthMaterial, DepthCustomNode)
162 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionScalarParameter>("DepthComponent", DepthMaterial, DepthCustomNode)
163 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionVectorParameter>("InvExtrinsicRow0", DepthMaterial, DepthCustomNode)
164 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionVectorParameter>("InvExtrinsicRow1", DepthMaterial, DepthCustomNode)
165 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionVectorParameter>("InvExtrinsicRow2", DepthMaterial, DepthCustomNode)
166 Вызывает CustomMaterialUtils::AddInput<UMaterialExpressionVectorParameter>("InvExtrinsicRow3", DepthMaterial, DepthCustomNode)
168 Объявляет — const FString DepthCode = R"|(

// UV coords for nearest neightbour sampling - reduces artifacts
float2 Resolution;
Movie.GetDimensions(Resolution.x, Resolution.y);

float SampleX = int(TexCoord.x * Resolution.x) + 0.5;
float SampleY = int(TexCoord.y * Resolution.y) + 0.5;

float2 UV;
UV.x = SampleX / Resolution.x;
UV.y = SampleY / Resolution.y;

// Sample movie
float4 MovieSample = Movie.SampleLevel(MovieSampler, UV, 0);

float4x4 InverseCameraExtrinsic = { InvExtrinsicRow0[0], InvExtrinsicRow0[1], InvExtrinsicRow0[2], InvExtrinsicRow0[3],
									InvExtrinsicRow1[0], InvExtrinsicRow1[1], InvExtrinsicRow1[2], InvExtrinsicRow1[3],
									InvExtrinsicRow2[0], InvExtrinsicRow2[1], InvExtrinsicRow2[2], InvExtrinsicRow2[3],
									InvExtrinsicRow3[0], InvExtrinsicRow3[1], InvExtrinsicRow3[2], InvExtrinsicRow3[3]};
float3x3 InverseCameraIntrinsic = { InvFocal, 0, 0,  0, InvFocal, 0,  InvX, InvY, 1 };

float3 Ray = mul(float3(SampleX, SampleY, 1), InverseCameraIntrinsic); // Vector in camera space of the pixel
float3 PosPlane = DepthNear * Ray; // The 3D position where that ray hits the plane we are offsetting
float3 PosSample; // The 3D position of the pixel

if (MovieSample[DepthComponent] > DepthNear && MovieSample[DepthComponent] < DepthFar)
{
	Opacity_Mask = 1;

	PosSample = MovieSample[DepthComponent] * Ray; // The 3D position of the pixel

	// Calculate the surface normal using the 3D positions of the neighboring pixels to the sample position

	float3 RayXP= mul(float3(SampleX + 1, SampleY, 1), InverseCameraIntrinsic);
	float3 RayXM= mul(float3(SampleX - 1, SampleY, 1), InverseCameraIntrinsic);
	float3 RayYP= mul(float3(SampleX, SampleY + 1, 1), InverseCameraIntrinsic);
	float3 RayYM= mul(float3(SampleX, SampleY - 1, 1), InverseCameraIntrinsic);

	float OnePixelUVStepX = 1.0 / Resolution.x;
	float OnePixelUVStepY = 1.0 / Resolution.y;

	float4 MovieSampleXP = Movie.SampleLevel(MovieSampler, float2(UV.x + OnePixelUVStepX, UV.y), 0);
	float4 MovieSampleXM = Movie.SampleLevel(MovieSampler, float2(UV.x - OnePixelUVStepX, UV.y), 0);
	float4 MovieSampleYP = Movie.SampleLevel(MovieSampler, float2(UV.x, UV.y + OnePixelUVStepY), 0);
	float4 MovieSampleYM = Movie.SampleLevel(MovieSampler, float2(UV.x, UV.y - OnePixelUVStepY), 0);

	float3 PosXP, PosXM, PosYP, PosYM;

	if (MovieSampleXP[DepthComponent] > DepthNear && MovieSampleXP[DepthComponent] < DepthFar)
	{
		PosXP = MovieSampleXP[DepthComponent] * RayXP;
	}

	if (MovieSampleXM[DepthComponent] > DepthNear && MovieSampleXM[DepthComponent] < DepthFar)
	{
		PosXM = MovieSampleXM[DepthComponent] * RayXM;
	}

	if (MovieSampleYP[DepthComponent] > DepthNear && MovieSampleYP[DepthComponent] < DepthFar)
	{
		PosYP = MovieSampleYP[DepthComponent] * RayYP;
	}

	if (MovieSampleYM[DepthComponent] > DepthNear && MovieSampleYM[DepthComponent] < DepthFar)
	{
		PosYM = MovieSampleYM[DepthComponent] * RayYM;
	}

	float3 AccumulatedNormal = float3(0, 0, 0);

	if (MovieSampleXP[DepthComponent] > DepthNear && MovieSampleXP[DepthComponent] < DepthFar && MovieSampleYM[DepthComponent] > DepthNear && MovieSampleYM[DepthComponent] < DepthFar)
	{
		AccumulatedNormal += cross(PosXP - PosSample, PosYM - PosSample);
	}

	if (MovieSampleYM[DepthComponent] > DepthNear && MovieSampleYM[DepthComponent] < DepthFar && MovieSampleXM[DepthComponent] > DepthNear && MovieSampleXM[DepthComponent] < DepthFar)
	{
		AccumulatedNormal += cross(PosYM - PosSample, PosXM - PosSample);
	}

	if (MovieSampleXM[DepthComponent] > DepthNear && MovieSampleXM[DepthComponent] < DepthFar && MovieSampleYP[DepthComponent] > DepthNear && MovieSampleYP[DepthComponent] < DepthFar)
	{
		AccumulatedNormal += cross(PosXM - PosSample, PosYP - PosSample);
	}

	if (MovieSampleYP[DepthComponent] > DepthNear && MovieSampleYP[DepthComponent] < DepthFar && MovieSampleXP[DepthComponent] > DepthNear && MovieSampleXP[DepthComponent] < DepthFar)
	{
		AccumulatedNormal += cross(PosYP - PosSample, PosXP - PosSample);
	}

	if (((AccumulatedNormal.x * AccumulatedNormal.x) + (AccumulatedNormal.y * AccumulatedNormal.y) + (AccumulatedNormal.z * AccumulatedNormal.z)) > 0)
	{
		Normal = normalize(AccumulatedNormal);
		Normal.z = -Normal.z; // Account for handedness difference
	}
	else
	{
		Normal = float3(0, 0, 1);
	}
}
else
{
	Opacity_Mask = 0;

	PosSample = DepthFar * Ray; // The 3D position of the pixel

	Normal = float3(0, 0, 1);
}

float3 Offset = PosSample - PosPlane; // The 3D offset vector

// Apply the inverse of the camera extrinsic matrix to the offset to account for the depth camera transform
Offset = mul(Offset, InverseCameraExtrinsic);

World_Position_Offset.x = Offset.z; // Account for coordinate system differences
World_Position_Offset.y = Offset.x;
World_Position_Offset.z = -Offset.y;
World_Position_Offset.w = 1.0;

return float4(0.1, 0.1, 0.1, 1);

	)|";
292 Записывает в DepthCustomNode->Code значение DepthCode
294 Объявляет — FCustomOutput CustomOutput;
295 Записывает в CustomOutput.OutputName значение "Opacity_Mask"
296 Записывает в CustomOutput.OutputType значение ECustomMaterialOutputType::CMOT_Float1
297 Вызывает DepthCustomNode->AdditionalOutputs.Add(CustomOutput)
299 Записывает в CustomOutput.OutputName значение "World_Position_Offset"
300 Записывает в CustomOutput.OutputType значение ECustomMaterialOutputType::CMOT_Float4
301 Вызывает DepthCustomNode->AdditionalOutputs.Add(CustomOutput)
303 Записывает в CustomOutput.OutputName значение "Normal"
304 Записывает в CustomOutput.OutputType значение ECustomMaterialOutputType::CMOT_Float3
305 Вызывает DepthCustomNode->AdditionalOutputs.Add(CustomOutput)
307 Вызывает DepthMaterial->GetExpressionCollection().AddExpression(DepthCustomNode)
309 Записывает в DepthMaterialEditorOnly->BaseColor.Expression значение DepthCustomNode
310 Записывает в DepthMaterialEditorOnly->BaseColor.OutputIndex значение 0
312 Записывает в DepthMaterialEditorOnly->OpacityMask.Expression значение DepthCustomNode
313 Записывает в DepthMaterialEditorOnly->OpacityMask.OutputIndex значение 1
315 Записывает в DepthMaterialEditorOnly->WorldPositionOffset.Expression значение DepthCustomNode
316 Записывает в DepthMaterialEditorOnly->WorldPositionOffset.OutputIndex значение 2
318 Записывает в DepthMaterialEditorOnly->Normal.Expression значение DepthCustomNode
319 Записывает в DepthMaterialEditorOnly->Normal.OutputIndex значение 3
321 Записывает в DepthMaterial->BlendMode значение EBlendMode::BLEND_Masked
323 Вызывает DepthMaterial->PreEditChange(nullptr)
324 Вызывает DepthMaterial->PostEditChange()
326 Объявляет — UMaterialInstanceDynamic* DepthMaterialInstance = UMaterialInstanceDynamic::Create(DepthMaterial, nullptr);
328 Вызывает DepthMaterialInstance->SetScalarParameterValue(FName("DepthComponent"), 0)
330 Возвращает DepthMaterialInstance
```

<a id="sym-481977"></a>

## FMetaHumanPointDragOperation::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanCurveDragOperations.cpp, строка 10 · function

```
void FMetaHumanPointDragOperation::Initialize(TSharedPtr<class FMetaHumanCurveDataController> InCurveDataController,const TSet<int32> & InSelectedIds)
```

AST · строки 10–14

```
12 Записывает в CurveDataController значение InCurveDataController
13 Записывает в SelectedPointIds значение InSelectedIds
```

<a id="sym-481978"></a>

## FMetaHumanPointDragOperation::OnBeginDrag

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanCurveDragOperations.cpp, строка 16 · function

```
void FMetaHumanPointDragOperation::OnBeginDrag(const FVector2D & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 16–22

```
18 Записывает в Transaction значение MakeUnique<FScopedTransaction>(LOCTEXT("MetaHumanPointDragTransaction", "Move Control Vertices"))
20 Вызывает CurveDataController->GetContourData()->Modify()
21 Записывает в PreviousFramePosition значение InGeometry
```

<a id="sym-481979"></a>

## FMetaHumanPointDragOperation::OnDrag

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanCurveDragOperations.cpp, строка 24 · function

```
void FMetaHumanPointDragOperation::OnDrag(const FVector2D & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 24–52

```
26 Объявляет — double MouseMoveStartTime = FPlatformTime::Seconds();
27 Объявляет — const bool bUseImageUV = true;
28 Если ((MouseMoveStartTime - DragLastTime) >= DragElapsed * 2)
30   Объявляет — const FVector2D ImagePosition = OnGetPostionOnImageDelegate.Execute(InGeometry, bUseImageUV);
31   Если (SelectedPointIds.Num() > 1)
33     Объявляет — const FVector2D StartPosition = OnGetPostionOnImageDelegate.Execute(PreviousFramePosition, bUseImageUV);
34     Объявляет — FVector2D Offset = StartPosition - ImagePosition;
35     Вызывает CurveDataController->OffsetSelectedPoints(SelectedPointIds, Offset)
37   Иначе
37     Если (SelectedPointIds.Num() == 1)
39       Вызывает CurveDataController->MoveSelectedPoint(ImagePosition, *SelectedPointIds.begin())
42   Записывает в PreviousFramePosition значение InGeometry
43   Если (CurveDataController->TriggerContourUpdate().IsBound())
45     Вызывает CurveDataController->TriggerContourUpdate().Broadcast()
49 Объявляет — double Now = FPlatformTime::Seconds();
50 Записывает в DragLastTime значение Now
51 Записывает в DragElapsed значение Now - MouseMoveStartTime
```

<a id="sym-481980"></a>

## FMetaHumanPointDragOperation::OnEndDrag

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanCurveDragOperations.cpp, строка 54 · function

```
void FMetaHumanPointDragOperation::OnEndDrag()
```

Передаёт управление CurveDataController->UpdateDensePointsAfterDragging с аргументами SelectedPointIds. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает CurveDataController->UpdateDensePointsAfterDragging(SelectedPointIds)
```

<a id="sym-481981"></a>

## FMetaHumanPointDragOperation::OnDragOperationPaint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanCurveDragOperations.cpp, строка 59 · function

```
void FMetaHumanPointDragOperation::OnDragOperationPaint(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 InPaintOnLayerId)
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-481982"></a>

## FMetaHumanMarqueSelectOperation::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanCurveDragOperations.cpp, строка 65 · function

```
void FMetaHumanMarqueSelectOperation::Initialize(TSharedPtr<class FMetaHumanCurveDataController> InCurveDataController)
```

Выполняет присваивание CurveDataController из InCurveDataController. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в CurveDataController значение InCurveDataController
```

<a id="sym-481983"></a>

## FMetaHumanMarqueSelectOperation::OnBeginDrag

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanCurveDragOperations.cpp, строка 70 · function

```
void FMetaHumanMarqueSelectOperation::OnBeginDrag(const FVector2D & InCurrentPosition,const FPointerEvent & InMouseEvent)
```

AST · строки 70–80

```
72 Записывает в RealInitialPosition значение InCurrentPosition
74 Записывает в Marquee значение FSlateRect( FMath::Min(RealInitialPosition.X, InCurrentPosition.X), FMath::Min(RealInitialPosition.Y, InCurrentPosition.Y), FMath::Max(RealInitialPosition.X, InCurrentPosition.X), FMath::Max(RealInitialPosition.Y, InCurrentPosition.Y) )
```

<a id="sym-481984"></a>

## FMetaHumanMarqueSelectOperation::OnDrag

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanCurveDragOperations.cpp, строка 82 · function

```
void FMetaHumanMarqueSelectOperation::OnDrag(const FVector2D & InCurrentPosition,const FPointerEvent & InMouseEvent)
```

AST · строки 82–90

```
84 Записывает в Marquee значение FSlateRect( FMath::Min(RealInitialPosition.X, InCurrentPosition.X), FMath::Min(RealInitialPosition.Y, InCurrentPosition.Y), FMath::Max(RealInitialPosition.X, InCurrentPosition.X), FMath::Max(RealInitialPosition.Y, InCurrentPosition.Y) )
```

<a id="sym-481985"></a>

## FMetaHumanMarqueSelectOperation::OnEndDrag

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanCurveDragOperations.cpp, строка 92 · function

```
void FMetaHumanMarqueSelectOperation::OnEndDrag()
```

Передаёт управление ResolveMarqueeSelectionDelegate.Execute с аргументами Marquee. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает ResolveMarqueeSelectionDelegate.Execute(Marquee)
```

<a id="sym-481986"></a>

## FMetaHumanMarqueSelectOperation::OnDragOperationPaint

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanCurveDragOperations.cpp, строка 97 · function

```
void FMetaHumanMarqueSelectOperation::OnDragOperationPaint(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 InPaintOnLayerId)
```

AST · строки 97–105

```
99 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, InPaintOnLayerId, InAllottedGeometry.ToPaintGeometry(Marquee.GetBottomRight() - Marquee.GetTopLeft(), FSlateLayoutTransform(Marquee.GetTopLeft())), FAppStyle::GetBrush(TEXT("MarqueeSelection")) )
```

<a id="sym-481987"></a>

## AddVertex

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanDepthMeshComponent.cpp, строка 12 · function

```
void AddVertex(float InX,float InY,float InWidth,float InHeight,TArray<FVector> & OutVertices,TArray<int32> & OutTriangles,TArray<FVector> & OutNormals,TArray<FVector2D> & OutUV0)
```

AST · строки 12–19

```
15 Вызывает OutTriangles.Push(OutVertices.Num())
16 Вызывает OutVertices.Push(FVector(InX, InY, 0))
17 Вызывает OutNormals.Push(FVector(0, 0, 1))
18 Вызывает OutUV0.Push(FVector2D(InX / InWidth, InY / InHeight))
```

<a id="sym-481988"></a>

## AddQuad

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanDepthMeshComponent.cpp, строка 21 · function

```
void AddQuad(float InX,float InY,float InTriangleSize,float InWidth,float InHeight,TArray<FVector> & OutVertices,TArray<int32> & OutTriangles,TArray<FVector> & OutNormals,TArray<FVector2D> & OutUV0)
```

AST · строки 21–31

```
24 Вызывает AddVertex(InX, InY, InWidth, InHeight, OutVertices, OutTriangles, OutNormals, OutUV0)
25 Вызывает AddVertex(InX, InY + InTriangleSize, InWidth, InHeight, OutVertices, OutTriangles, OutNormals, OutUV0)
26 Вызывает AddVertex(InX + InTriangleSize, InY, InWidth, InHeight, OutVertices, OutTriangles, OutNormals, OutUV0)
28 Вызывает AddVertex(InX, InY + InTriangleSize, InWidth, InHeight, OutVertices, OutTriangles, OutNormals, OutUV0)
29 Вызывает AddVertex(InX + InTriangleSize, InY + InTriangleSize, InWidth, InHeight, OutVertices, OutTriangles, OutNormals, OutUV0)
30 Вызывает AddVertex(InX + InTriangleSize, InY, InWidth, InHeight, OutVertices, OutTriangles, OutNormals, OutUV0)
```

<a id="sym-481989"></a>

## UMetaHumanDepthMeshComponent::UMetaHumanDepthMeshComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanDepthMeshComponent.cpp, строка 33 · function

```
UMetaHumanDepthMeshComponent::UMetaHumanDepthMeshComponent(const FObjectInitializer & InObjectInitializer)
```

AST · строки 33–36

```
34 Инициализирует — : Super{ InObjectInitializer }
35 Пустое тело функции.
```

<a id="sym-481990"></a>

## UMetaHumanDepthMeshComponent::OnRegister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanDepthMeshComponent.cpp, строка 38 · function

```
void UMetaHumanDepthMeshComponent::OnRegister()
```

AST · строки 38–48

```
40 Вызывает Super::OnRegister()
42 Вызывает SetMaterial(0, CustomMaterialUtils::CreateDepthMeshMaterial(TEXT("Depth Mesh Material")))
43 Вызывает SetCastShadow(false)
45 Вызывает UpdateMaterialTexture()
46 Вызывает UpdateMaterialDepth()
47 Вызывает SetCameraCalibration(CameraCalibration.Get())
```

<a id="sym-481991"></a>

## UMetaHumanDepthMeshComponent::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanDepthMeshComponent.cpp, строка 50 · function

```
void UMetaHumanDepthMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 50–63

```
52 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
54 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanDepthMeshComponent, DepthNear) || PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanDepthMeshComponent, DepthFar))
56   Вызывает UpdateMaterialDepth()
57   Вызывает SetDepthPlaneTransform()
59 Иначе
59   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanDepthMeshComponent, DepthTexture))
61     Вызывает UpdateMaterialTexture()
```

<a id="sym-481992"></a>

## UMetaHumanDepthMeshComponent::CalcBounds

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanDepthMeshComponent.cpp, строка 65 · function

```
FBoxSphereBounds UMetaHumanDepthMeshComponent::CalcBounds(const FTransform & InLocalToWorld) const
```

Возвращает результат FSphere с аргументами FVector::ZeroVector, 1'000'000'000'000. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–78

```
77 Возвращает FSphere(FVector::ZeroVector, 1'000'000'000'000)
```

<a id="sym-481993"></a>

## UMetaHumanDepthMeshComponent::SetDepthTexture

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanDepthMeshComponent.cpp, строка 80 · function

```
void UMetaHumanDepthMeshComponent::SetDepthTexture(UTexture * InDepthTexture)
```

AST · строки 80–84

```
82 Записывает в DepthTexture значение InDepthTexture
83 Вызывает UpdateMaterialTexture()
```

<a id="sym-481994"></a>

## UMetaHumanDepthMeshComponent::SetCameraCalibration

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanDepthMeshComponent.cpp, строка 86 · function

```
void UMetaHumanDepthMeshComponent::SetCameraCalibration(UCameraCalibration * InCameraCalibration)
```

AST · строки 86–90

```
88 Записывает в CameraCalibration значение InCameraCalibration
89 Вызывает UpdateMaterialCameraIntrinsics()
```

<a id="sym-481995"></a>

## UMetaHumanDepthMeshComponent::SetDepthRange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanDepthMeshComponent.cpp, строка 92 · function

```
void UMetaHumanDepthMeshComponent::SetDepthRange(float InDepthNear,float InDepthFar)
```

AST · строки 92–99

```
94 Записывает в DepthNear значение InDepthNear
95 Записывает в DepthFar значение InDepthFar
97 Вызывает UpdateMaterialDepth()
98 Вызывает SetDepthPlaneTransform()
```

<a id="sym-481996"></a>

## UMetaHumanDepthMeshComponent::SetSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanDepthMeshComponent.cpp, строка 101 · function

```
void UMetaHumanDepthMeshComponent::SetSize(int32 InWidth,int32 InHeight)
```

AST · строки 101–138

```
103 Если (InWidth != Width || InHeight != Height)
105   Записывает в Width значение InWidth
106   Записывает в Height значение InHeight
108   Вызывает ClearMeshSection(0)
110   Если (Width > 0 && Height > 0)
112     Объявляет — const int32 TriangleSize = 4;
113     Объявляет — const int32 OverestimatedNumberOfVertices = 6 * ((InWidth / TriangleSize) + 1) * ((InHeight / TriangleSize) + 1);
115     Объявляет — TArray<FVector> Vertices;
116     Объявляет — TArray<int32> Triangles;
117     Объявляет — TArray<FVector> Normals;
118     Объявляет — TArray<FVector2D> UV0;
120     Вызывает Vertices.Reserve(OverestimatedNumberOfVertices)
121     Вызывает Triangles.Reserve(OverestimatedNumberOfVertices)
122     Вызывает Normals.Reserve(OverestimatedNumberOfVertices)
123     Вызывает UV0.Reserve(OverestimatedNumberOfVertices)
125     Цикл — for (int32 X = 0; X < InWidth; X += TriangleSize)
127       Цикл — for (int32 Y = 0; Y < InHeight; Y += TriangleSize)
129         Вызывает AddQuad(X, Y, TriangleSize, InWidth, InHeight, Vertices, Triangles, Normals, UV0)
133     Вызывает CreateMeshSection(0, Vertices, Triangles, Normals, UV0, {}, {}, {}, {}, {}, false)
136   Вызывает MarkRenderStateDirty()
```

<a id="sym-481997"></a>

## UMetaHumanDepthMeshComponent::UpdateMaterialDepth

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanDepthMeshComponent.cpp, строка 140 · function

```
void UMetaHumanDepthMeshComponent::UpdateMaterialDepth()
```

AST · строки 140–147

```
142 Если (UMaterialInstanceDynamic* DepthMaterial = Cast<UMaterialInstanceDynamic>(GetMaterial(0)))
144   Вызывает DepthMaterial->SetScalarParameterValue(TEXT("DepthNear"), DepthNear)
145   Вызывает DepthMaterial->SetScalarParameterValue(TEXT("DepthFar"), DepthFar)
```

<a id="sym-481998"></a>

## UMetaHumanDepthMeshComponent::SetDepthPlaneTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanDepthMeshComponent.cpp, строка 149 · function

```
void UMetaHumanDepthMeshComponent::SetDepthPlaneTransform(bool bInNotifyMaterial)
```

AST · строки 149–198

```
151 Если (CameraCalibration)
153   Объявляет — TArray<FCameraCalibration> Calibrations;
154   Объявляет — TArray<TPair<FString, FString>> StereoPairs;
155   Вызывает CameraCalibration->ConvertToTrackerNodeCameraModels(Calibrations, StereoPairs)
157   Объявляет — const FCameraCalibration* DepthCalibrationPtr = Calibrations.FindByPredicate([](const FCameraCalibration& InCalibration) { return InCalibration.CameraType == FCameraCalibration::Depth; });
162   Если (!DepthCalibrationPtr)
164     Завершает вызов без значения
167   Объявляет — const FCameraCalibration& DepthCalibration = *DepthCalibrationPtr;
169   Объявляет — FTransform Transform = FTransform(FVector(-DepthCalibration.PrincipalPoint.X, -DepthCalibration.PrincipalPoint.Y, 0));
170   Объявляет — const float DesiredDistance = DepthNear;
171   Объявляет — const float DistanceScale = DepthCalibration.FocalLength.X / DesiredDistance;
172   Обновляет Transform операцией *= с FTransform(FRotator(0), FVector(0), FVector(1.0 / DistanceScale, 1.0 / DistanceScale, 1))
173   Обновляет Transform операцией *= с FTransform(FRotator(0, 90, 0))
174   Обновляет Transform операцией *= с FTransform(FRotator(90, 0, 0))
175   Обновляет Transform операцией *= с FTransform(FVector(DesiredDistance, 0, 0))
178   Объявляет — const FMatrix InvCamMatrix = DepthCalibration.Transform.Inverse();
179   Объявляет — FTransform InverseCameraExtrinsics{ InvCamMatrix };
180   Вызывает FOpenCVHelperLocal::ConvertOpenCVToUnreal(InverseCameraExtrinsics)
181   Обновляет Transform операцией *= с InverseCameraExtrinsics
183   Если (UMaterialInstanceDynamic* DepthMaterial = Cast<UMaterialInstanceDynamic>(GetMaterial(0)))
185     Вызывает DepthMaterial->SetVectorParameterValue(TEXT("InvExtrinsicRow0"), FVector4{ InvCamMatrix.M[0][0], InvCamMatrix.M[0][1], InvCamMatrix.M[0][2], InvCamMatrix.M[0][3] })
186     Вызывает DepthMaterial->SetVectorParameterValue(TEXT("InvExtrinsicRow1"), FVector4{ InvCamMatrix.M[1][0], InvCamMatrix.M[1][1], InvCamMatrix.M[1][2], InvCamMatrix.M[1][3] })
187     Вызывает DepthMaterial->SetVectorParameterValue(TEXT("InvExtrinsicRow2"), FVector4{ InvCamMatrix.M[2][0], InvCamMatrix.M[2][1], InvCamMatrix.M[2][2], InvCamMatrix.M[2][3] })
188     Вызывает DepthMaterial->SetVectorParameterValue(TEXT("InvExtrinsicRow3"), FVector4{ InvCamMatrix.M[3][0], InvCamMatrix.M[3][1], InvCamMatrix.M[3][2], InvCamMatrix.M[3][3] })
190     Если (bInNotifyMaterial)
192       Вызывает DepthMaterial->GetMaterial()->PostEditChange()
196   Вызывает SetRelativeTransform(Transform)
```

<a id="sym-481999"></a>

## UMetaHumanDepthMeshComponent::SetDepthPlaneTransform::__anon5b4ad3ea0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanDepthMeshComponent.cpp, строка 158 · function

```
UMetaHumanDepthMeshComponent::SetDepthPlaneTransform::__anon5b4ad3ea0102(const FCameraCalibration& InCalibration)
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — []
159 Возвращает InCalibration.CameraType == FCameraCalibration::Depth
```

<a id="sym-482000"></a>

## UMetaHumanDepthMeshComponent::UpdateMaterialTexture

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanImageViewerEditor/Private/MetaHumanDepthMeshComponent.cpp, строка 200 · function

```
void UMetaHumanDepthMeshComponent::UpdateMaterialTexture()
```

AST · строки 200–210

```
202 Если (DepthTexture)
204   Если (UMaterialInstanceDynamic* DepthMaterial = Cast<UMaterialInstanceDynamic>(GetMaterial(0)))
206     Вызывает DepthMaterial->SetTextureParameterValue(TEXT("Movie"), DepthTexture)
207     Вызывает DepthMaterial->GetMaterial()->PostEditChange()
```

