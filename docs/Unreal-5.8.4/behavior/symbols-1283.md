# Записи 1282001–1283000

[По модулям](README.md) · [Предыдущий том](symbols-1282.md) · [Следующий том](symbols-1284.md)

<a id="sym-1282001"></a>

## IAnimationDataController::SetBoneTrackKeys

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 253 · prototype

```
bool IAnimationDataController::SetBoneTrackKeys(FName BoneName,const TArray<FVector> & PositionalKeys,const TArray<FQuat> & RotationalKeys,const TArray<FVector> & ScalingKeys,bool bShouldTransact=true)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282002"></a>

## IAnimationDataController::UpdateBoneTrackKeys

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 268 · prototype

```
bool IAnimationDataController::UpdateBoneTrackKeys(FName BoneName,const FInt32Range & KeyRangeToSet,const TArray<FVector3f> & PositionalKeys,const TArray<FQuat4f> & RotationalKeys,const TArray<FVector3f> & ScalingKeys,bool bShouldTransact=true)
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282003"></a>

## IAnimationDataController::UpdateBoneTrackKeys

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 283 · prototype

```
bool IAnimationDataController::UpdateBoneTrackKeys(FName BoneName,const FInt32Range & KeyRangeToSet,const TArray<FVector> & PositionalKeys,const TArray<FQuat> & RotationalKeys,const TArray<FVector> & ScalingKeys,bool bShouldTransact=true)
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282004"></a>

## IAnimationDataController::AddCurve

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 295 · prototype

```
bool IAnimationDataController::AddCurve(const FAnimationCurveIdentifier & CurveId,int32 CurveFlags=0x00000004,bool bShouldTransact=true)
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282005"></a>

## IAnimationDataController::DuplicateCurve

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 307 · prototype

```
bool IAnimationDataController::DuplicateCurve(const FAnimationCurveIdentifier & CopyCurveId,const FAnimationCurveIdentifier & NewCurveId,bool bShouldTransact=true)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282006"></a>

## IAnimationDataController::RemoveCurve

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 319 · prototype

```
bool IAnimationDataController::RemoveCurve(const FAnimationCurveIdentifier & CurveId,bool bShouldTransact=true)
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282007"></a>

## IAnimationDataController::RemoveAllCurvesOfType

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 328 · prototype

```
void IAnimationDataController::RemoveAllCurvesOfType(ERawCurveTrackTypes SupportedCurveType,bool bShouldTransact=true)
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282008"></a>

## IAnimationDataController::SetCurveFlag

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 341 · prototype

```
bool IAnimationDataController::SetCurveFlag(const FAnimationCurveIdentifier & CurveId,EAnimAssetCurveFlags Flag,bool bState=true,bool bShouldTransact=true)
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282009"></a>

## IAnimationDataController::SetCurveFlags

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 353 · prototype

```
bool IAnimationDataController::SetCurveFlags(const FAnimationCurveIdentifier & CurveId,int32 Flags,bool bShouldTransact=true)
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282010"></a>

## IAnimationDataController::SetTransformCurveKeys

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 366 · prototype

```
bool IAnimationDataController::SetTransformCurveKeys(const FAnimationCurveIdentifier & CurveId,const TArray<FTransform> & TransformValues,const TArray<float> & TimeKeys,bool bShouldTransact=true)
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282011"></a>

## IAnimationDataController::SetTransformCurveKey

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 380 · prototype

```
bool IAnimationDataController::SetTransformCurveKey(const FAnimationCurveIdentifier & CurveId,float Time,const FTransform & Value,bool bShouldTransact=true)
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282012"></a>

## IAnimationDataController::RemoveTransformCurveKey

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 392 · prototype

```
bool IAnimationDataController::RemoveTransformCurveKey(const FAnimationCurveIdentifier & CurveId,float Time,bool bShouldTransact=true)
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282013"></a>

## IAnimationDataController::RenameCurve

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 404 · prototype

```
bool IAnimationDataController::RenameCurve(const FAnimationCurveIdentifier & CurveToRenameId,const FAnimationCurveIdentifier & NewCurveId,bool bShouldTransact=true)
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282014"></a>

## IAnimationDataController::SetCurveColor

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 417 · prototype

```
bool IAnimationDataController::SetCurveColor(const FAnimationCurveIdentifier & CurveId,FLinearColor Color,bool bShouldTransact=true)
```

Явное объявление · строки 417–417

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282015"></a>

## IAnimationDataController::SetCurveComment

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 430 · prototype

```
bool IAnimationDataController::SetCurveComment(const FAnimationCurveIdentifier & CurveId,const FString & Comment,bool bShouldTransact=true)
```

Явное объявление · строки 430–430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282016"></a>

## IAnimationDataController::ScaleCurve

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 443 · prototype

```
bool IAnimationDataController::ScaleCurve(const FAnimationCurveIdentifier & CurveId,float Origin,float Factor,bool bShouldTransact=true)
```

Явное объявление · строки 443–443

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282017"></a>

## IAnimationDataController::SetCurveKey

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 456 · prototype

```
bool IAnimationDataController::SetCurveKey(const FAnimationCurveIdentifier & CurveId,const FRichCurveKey & Key,bool bShouldTransact=true)
```

Явное объявление · строки 456–456

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282018"></a>

## IAnimationDataController::RemoveCurveKey

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 468 · prototype

```
bool IAnimationDataController::RemoveCurveKey(const FAnimationCurveIdentifier & CurveId,float Time,bool bShouldTransact=true)
```

Явное объявление · строки 468–468

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282019"></a>

## IAnimationDataController::SetCurveKeys

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 480 · prototype

```
bool IAnimationDataController::SetCurveKeys(const FAnimationCurveIdentifier & CurveId,const TArray<FRichCurveKey> & CurveKeys,bool bShouldTransact=true)
```

Явное объявление · строки 480–480

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282020"></a>

## IAnimationDataController::SetCurveAttributes

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 491 · prototype

```
bool IAnimationDataController::SetCurveAttributes(const FAnimationCurveIdentifier & CurveId,const FCurveAttributes & Attributes,bool bShouldTransact=true)
```

Явное объявление · строки 491–491

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282021"></a>

## IAnimationDataController::UpdateCurveNamesFromSkeleton

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 502 · function

```
void IAnimationDataController::UpdateCurveNamesFromSkeleton(const USkeleton * Skeleton,ERawCurveTrackTypes SupportedCurveType,bool bShouldTransact=true)
```

AST · строки 502–502

```
502 Пустое тело функции.
```

<a id="sym-1282022"></a>

## IAnimationDataController::FindOrAddCurveNamesOnSkeleton

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 513 · function

```
void IAnimationDataController::FindOrAddCurveNamesOnSkeleton(USkeleton * Skeleton,ERawCurveTrackTypes SupportedCurveType,bool bShouldTransact=true)
```

AST · строки 513–513

```
513 Пустое тело функции.
```

<a id="sym-1282023"></a>

## IAnimationDataController::RemoveBoneTracksMissingFromSkeleton

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 521 · prototype

```
bool IAnimationDataController::RemoveBoneTracksMissingFromSkeleton(const USkeleton * Skeleton,bool bShouldTransact=true)
```

Явное объявление · строки 521–521

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282024"></a>

## IAnimationDataController::UpdateAttributesFromSkeleton

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 530 · prototype

```
void IAnimationDataController::UpdateAttributesFromSkeleton(const USkeleton * Skeleton,bool bShouldTransact=true)
```

Явное объявление · строки 530–530

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282025"></a>

## IAnimationDataController::NotifyPopulated

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 535 · prototype

```
void IAnimationDataController::NotifyPopulated()
```

Явное объявление · строки 535–535

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282026"></a>

## IAnimationDataController::ResetModel

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 546 · prototype

```
void IAnimationDataController::ResetModel(bool bShouldTransact=true)
```

Явное объявление · строки 546–546

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282027"></a>

## IAnimationDataController::AddAttribute

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 557 · prototype

```
bool IAnimationDataController::AddAttribute(const FAnimationAttributeIdentifier & AttributeIdentifier,bool bShouldTransact=true)
```

Явное объявление · строки 557–557

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282028"></a>

## IAnimationDataController::RemoveAttribute

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 568 · prototype

```
bool IAnimationDataController::RemoveAttribute(const FAnimationAttributeIdentifier & AttributeIdentifier,bool bShouldTransact=true)
```

Явное объявление · строки 568–568

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282029"></a>

## IAnimationDataController::RemoveAllAttributesForBone

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 579 · prototype

```
int32 IAnimationDataController::RemoveAllAttributesForBone(const FName & BoneName,bool bShouldTransact=true)
```

Явное объявление · строки 579–579

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282030"></a>

## IAnimationDataController::RemoveAllAttributes

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 589 · prototype

```
int32 IAnimationDataController::RemoveAllAttributes(bool bShouldTransact=true)
```

Явное объявление · строки 589–589

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282031"></a>

## IAnimationDataController::SetTypedAttributeKey

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 603 · function

```
bool IAnimationDataController::SetTypedAttributeKey(const FAnimationAttributeIdentifier & AttributeIdentifier,float Time,const AttributeType & KeyValue,bool bShouldTransact=true)
```

AST · строки 603–606

```
605 Возвращает SetAttributeKey(AttributeIdentifier, Time, static_cast<const void*>(&KeyValue), AttributeType::StaticStruct(), bShouldTransact)
```

<a id="sym-1282032"></a>

## IAnimationDataController::SetAttributeKey

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 620 · prototype

```
bool IAnimationDataController::SetAttributeKey(const FAnimationAttributeIdentifier & AttributeIdentifier,float Time,const void * KeyValue,const UScriptStruct * TypeStruct,bool bShouldTransact=true)
```

Явное объявление · строки 620–620

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282033"></a>

## IAnimationDataController::SetAttributeKeys

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 633 · prototype

```
bool IAnimationDataController::SetAttributeKeys(const FAnimationAttributeIdentifier & AttributeIdentifier,TArrayView<const float> Times,TArrayView<const void * > KeyValues,const UScriptStruct * TypeStruct,bool bShouldTransact=true)
```

Явное объявление · строки 633–633

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282034"></a>

## IAnimationDataController::SetTypedAttributeKeys

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 646 · function

```
bool IAnimationDataController::SetTypedAttributeKeys(const FAnimationAttributeIdentifier & AttributeIdentifier,TArrayView<const float> Times,TArrayView<const AttributeType> KeyValues,bool bShouldTransact=true)
```

AST · строки 646–655

```
648 Объявляет — TArray<const void*> KeyValuePtrs;
649 Вызывает Algo::Transform(KeyValues, KeyValuePtrs, [](const AttributeType& Value) { return static_cast<const void*>(&Value); })
654 Возвращает SetAttributeKeys(AttributeIdentifier, Times, MakeArrayView(KeyValuePtrs), AttributeType::StaticStruct(), bShouldTransact)
```

<a id="sym-1282035"></a>

## IAnimationDataController::SetTypedAttributeKeys::__anon0a9e98940102

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 650 · function

```
IAnimationDataController::SetTypedAttributeKeys::__anon0a9e98940102(const AttributeType& Value)
```

Лямбда AST · строки 650–652

```
649 Захват лямбды — []
651 Возвращает static_cast<const void*>(&Value)
```

<a id="sym-1282036"></a>

## IAnimationDataController::RemoveAttributeKey

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 667 · prototype

```
bool IAnimationDataController::RemoveAttributeKey(const FAnimationAttributeIdentifier & AttributeIdentifier,float Time,bool bShouldTransact=true)
```

Явное объявление · строки 667–667

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282037"></a>

## IAnimationDataController::DuplicateAttribute

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 679 · prototype

```
bool IAnimationDataController::DuplicateAttribute(const FAnimationAttributeIdentifier & AttributeIdentifier,const FAnimationAttributeIdentifier & NewAttributeIdentifier,bool bShouldTransact=true)
```

Явное объявление · строки 679–679

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282038"></a>

## IAnimationDataController::UpdateWithSkeleton

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 687 · prototype

```
void IAnimationDataController::UpdateWithSkeleton(USkeleton * TargetSkeleton,bool bShouldTransact=true)
```

Явное объявление · строки 687–687

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282039"></a>

## IAnimationDataController::PopulateWithExistingModel

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 690 · prototype

```
void IAnimationDataController::PopulateWithExistingModel(TScriptInterface<IAnimationDataModel> InModel)
```

Явное объявление · строки 690–690

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282040"></a>

## IAnimationDataController::InitializeModel

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 693 · prototype

```
void IAnimationDataController::InitializeModel()
```

Явное объявление · строки 693–693

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282041"></a>

## IAnimationDataController::ConvertSecondsToFrameNumber

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 696 · function

```
FFrameNumber IAnimationDataController::ConvertSecondsToFrameNumber(double Seconds) const
```

AST · строки 696–715

```
698 Вызывает ValidateModel()
700 Объявляет — const FFrameRate& ModelFrameRate = GetModel()->GetFrameRate();
702 Объявляет — static const FNumberFormattingOptions DurationFormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(8) .SetMaximumFractionalDigits(8);
706 Объявляет — const FFrameTime FrameTime = ModelFrameRate.AsFrameTime(Seconds);
708 Если (!FMath::IsNearlyZero(FrameTime.GetSubFrame(), UE_KINDA_SMALL_NUMBER) && !FMath::IsNearlyZero(ModelFrameRate.AsSeconds(FFrameTime(0, FrameTime.GetSubFrame())), UE_DOUBLE_KINDA_SMALL_NUMBER))
711   Вызывает ReportWarningf(LOCTEXT("SecondsToFrameNumberPrecisionWarning", "Insufficient precision while converting seconds to frames: {0} seconds {1} frames using {2} (sub-frame in seconds {3})"), FText::AsNumber(Seconds), FText::AsNumber(FrameTime.AsDecimal(), &DurationFormatOptions), ModelFrameRate.ToPrettyText(), FText::AsNumber(ModelFrameRate.AsSeconds(FFrameTime(0, FrameTime.GetSubFrame())), &DurationFormatOptions))
714 Возвращает FrameTime.GetFrame()
```

<a id="sym-1282042"></a>

## IAnimationDataController::NotifyBracketOpen

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 718 · prototype

```
void IAnimationDataController::NotifyBracketOpen()
```

Явное объявление · строки 718–718

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282043"></a>

## IAnimationDataController::NotifyBracketClosed

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 719 · prototype

```
void IAnimationDataController::NotifyBracketClosed()
```

Явное объявление · строки 719–719

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282044"></a>

## IAnimationDataController::ShouldTransact

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 721 · prototype

```
bool IAnimationDataController::ShouldTransact(bool bInLocalShouldTransact) const
```

Явное объявление · строки 721–721

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282045"></a>

## IAnimationDataController::ReportWarningf

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 724 · function

```
void IAnimationDataController::ReportWarningf(const FmtType & Fmt,Types...Args) const
```

AST · строки 724–727

```
726 Вызывает ReportWarning(FText::Format(Fmt, Args...))
```

<a id="sym-1282046"></a>

## IAnimationDataController::ReportErrorf

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 730 · function

```
void IAnimationDataController::ReportErrorf(const FmtType & Fmt,Types...Args) const
```

AST · строки 730–733

```
732 Вызывает ReportError(FText::Format(Fmt, Args...))
```

<a id="sym-1282047"></a>

## IAnimationDataController::Report

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 735 · function

```
void IAnimationDataController::Report(ELogVerbosity::Type Verbosity,const FText & Message) const
```

AST · строки 735–738

```
737 Вызывает ReportMessage(GetModelInterface().GetObject(), Message, Verbosity)
```

<a id="sym-1282048"></a>

## IAnimationDataController::Reportf

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 741 · function

```
void IAnimationDataController::Reportf(ELogVerbosity::Type Verbosity,const FmtType & Fmt,Types...Args) const
```

AST · строки 741–744

```
743 Вызывает ReportMessage(GetModelInterface().GetObject(), FText::Format(Fmt, Args...), Verbosity)
```

<a id="sym-1282049"></a>

## IAnimationDataController::ReportWarning

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 746 · function

```
void IAnimationDataController::ReportWarning(const FText & Message) const
```

AST · строки 746–749

```
748 Вызывает ReportMessage(GetModelInterface().GetObject(), Message, ELogVerbosity::Warning)
```

<a id="sym-1282050"></a>

## IAnimationDataController::ReportError

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 751 · function

```
void IAnimationDataController::ReportError(const FText & Message) const
```

AST · строки 751–754

```
753 Вызывает ReportMessage(GetModelInterface().GetObject(), Message, ELogVerbosity::Error)
```

<a id="sym-1282051"></a>

## IAnimationDataController::IsSupportedCurveType

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 757 · function

```
bool IAnimationDataController::IsSupportedCurveType(ERawCurveTrackTypes CurveType)
```

AST · строки 757–761

```
759 Объявляет — const TArray<ERawCurveTrackTypes> SupportedTypes = { ERawCurveTrackTypes::RCT_Float, ERawCurveTrackTypes::RCT_Transform };
760 Возвращает SupportedTypes.Contains(CurveType)
```

<a id="sym-1282052"></a>

## IAnimationDataController::ValidateModel

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 764 · function

```
void IAnimationDataController::ValidateModel() const
```

AST · строки 764–767

```
766 Вызывает checkf(GetModel() != nullptr, TEXT("Invalid Model"))
```

<a id="sym-1282053"></a>

## IAnimationDataController::CheckOuterClass

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 770 · function

```
bool IAnimationDataController::CheckOuterClass(UClass * InClass) const
```

AST · строки 770–794

```
772 Вызывает ValidateModel()
774 Если (const UObject* ModelOuter = GetModelInterface().GetObject()->GetOuter())
776   Если (const UClass* OuterClass = ModelOuter->GetClass())
778     Если (OuterClass == InClass || OuterClass->IsChildOf(InClass))
780       Возвращает true
782     Иначе
784       Вызывает ReportErrorf(NSLOCTEXT("IAnimationDataController", "NoValidOuterClassError", "Incorrect outer object class found for Animation Data Model {0}, expected {1} actual {2}"), FText::FromString(GetModelInterface().GetObject()->GetName()), FText::FromString(InClass->GetName()), FText::FromString(OuterClass->GetName()))
788 Иначе
790   Вызывает ReportErrorf(NSLOCTEXT("IAnimationDataController", "NoValidOuterObjectFoundError", "No valid outer object found for Animation Data Model {0}"), FText::FromString(GetModelInterface().GetObject()->GetName()))
793 Возвращает false
```

<a id="sym-1282054"></a>

## IAnimationDataController::GetCurveTypeValueName

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 797 · function

```
FString IAnimationDataController::GetCurveTypeValueName(ERawCurveTrackTypes InType)
```

AST · строки 797–806

```
799 Объявляет — FString ValueString;
800 Если (const UEnum* Enum = FindObject<UEnum>(nullptr, TEXT("/Script/Engine.ERawCurveTrackTypes")))
802   Записывает в ValueString значение Enum->GetNameStringByValue(static_cast<int64>(InType))
805 Возвращает ValueString
```

<a id="sym-1282055"></a>

## IAnimationDataController::ReportObjectWarningf

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 812 · function

```
void IAnimationDataController::ReportObjectWarningf(const UObject * ErrorObject,const FmtType & Fmt,Types...Args)
```

AST · строки 812–815

```
814 Вызывает ReportMessage(ErrorObject, FText::Format(Fmt, Args...), ELogVerbosity::Warning)
```

<a id="sym-1282056"></a>

## IAnimationDataController::ReportObjectErrorf

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 818 · function

```
void IAnimationDataController::ReportObjectErrorf(const UObject * ErrorObject,const FmtType & Fmt,Types...Args)
```

AST · строки 818–821

```
820 Вызывает ReportMessage(ErrorObject, FText::Format(Fmt, Args...), ELogVerbosity::Error)
```

<a id="sym-1282057"></a>

## IAnimationDataController::Reportf

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 824 · function

```
void IAnimationDataController::Reportf(ELogVerbosity::Type LogVerbosity,const UObject * ErrorObject,const FmtType & Fmt,Types...Args)
```

AST · строки 824–827

```
826 Вызывает ReportMessage(ErrorObject, FText::Format(Fmt, Args...), ELogVerbosity::Error)
```

<a id="sym-1282058"></a>

## IAnimationDataController::ReportMessage

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataController.h, строка 829 · prototype

```
void IAnimationDataController::ReportMessage(const UObject * ErrorObject,const FText & InMessage,ELogVerbosity::Type LogVerbosity)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313338)

<a id="sym-1282059"></a>

## UE::Anim::DataModel::FEvaluationContext::FEvaluationContext

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 20 · prototype

```
UE::Anim::DataModel::FEvaluationContext::FEvaluationContext()
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1282060"></a>

## UE::Anim::DataModel::FEvaluationContext::FEvaluationContext

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 21 · function

```
UE::Anim::DataModel::FEvaluationContext::FEvaluationContext(double InTime,FFrameRate InSampleRate,FName InRetargetSource,const TArray<FTransform> & InRetargetTransforms,EAnimInterpolationType InInterpolationType=EAnimInterpolationType::Linear)
```

AST · строки 21–24

```
22 Инициализирует — : SampleFrameRate(InSampleRate), SampleTime(InSampleRate.AsFrameTime(InTime)), RetargetSource(InRetargetSource), RetargetTransforms(InRetargetTransforms), InterpolationType(InInterpolationType)
23 Пустое тело функции.
```

<a id="sym-1282061"></a>

## UE::Anim::DataModel::FEvaluationContext::FEvaluationContext

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 26 · function

```
UE::Anim::DataModel::FEvaluationContext::FEvaluationContext(FFrameTime InTime,FFrameRate InSampleRate,FName InRetargetSource,const TArray<FTransform> & InRetargetTransforms,EAnimInterpolationType InInterpolationType=EAnimInterpolationType::Linear)
```

AST · строки 26–29

```
27 Инициализирует — : SampleFrameRate(InSampleRate), SampleTime(InTime), RetargetSource(InRetargetSource), RetargetTransforms(InRetargetTransforms), InterpolationType(InInterpolationType)
28 Пустое тело функции.
```

<a id="sym-1282062"></a>

## UE::Anim::DataModel::IAnimationDataModels::~IAnimationDataModels

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 47 · prototype

```
UE::Anim::DataModel::IAnimationDataModels::~IAnimationDataModels()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282063"></a>

## UE::Anim::DataModel::IAnimationDataModels::GetModularFeatureName

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 49 · function

```
FName UE::Anim::DataModel::IAnimationDataModels::GetModularFeatureName()
```

AST · строки 49–53

```
51 Объявляет — static FName FeatureName = FName("AnimationDataModels");
52 Возвращает FeatureName
```

<a id="sym-1282064"></a>

## UE::Anim::DataModel::IAnimationDataModels::GetModelClass

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 56 · prototype

```
UClass * UE::Anim::DataModel::IAnimationDataModels::GetModelClass(UAnimSequenceBase * OwningAnimationAsset) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282065"></a>

## UE::Anim::DataModel::IAnimationDataModels::FindClassForAnimationAsset

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 58 · prototype

```
UClass * UE::Anim::DataModel::IAnimationDataModels::FindClassForAnimationAsset(UAnimSequenceBase * AnimSequenceBase)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313339)

<a id="sym-1282066"></a>

## IAnimationDataModel::FReimportScope::FReimportScope

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 135 · function

```
IAnimationDataModel::FReimportScope::FReimportScope(IAnimationDataModel * InModel)
```

AST · строки 135–142

```
135 Инициализирует — : bPopulationFlagRef(InModel->GetPopulationFlag())
137 Записывает в bOriginalValue значение bPopulationFlagRef
138 Если (bOriginalValue)
140   Записывает в bPopulationFlagRef значение false
```

<a id="sym-1282067"></a>

## IAnimationDataModel::FReimportScope::~FReimportScope

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 144 · function

```
IAnimationDataModel::FReimportScope::~FReimportScope()
```

AST · строки 144–151

```
147 Если (!bPopulationFlagRef && bOriginalValue)
149   Записывает в bPopulationFlagRef значение bOriginalValue
```

<a id="sym-1282068"></a>

## IAnimationDataModel::GetPlayLength

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 162 · prototype

```
double IAnimationDataModel::GetPlayLength() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282069"></a>

## IAnimationDataModel::GetNumberOfFrames

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 168 · prototype

```
int32 IAnimationDataModel::GetNumberOfFrames() const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282070"></a>

## IAnimationDataModel::GetNumberOfKeys

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 174 · prototype

```
int32 IAnimationDataModel::GetNumberOfKeys() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282071"></a>

## IAnimationDataModel::GetFrameRate

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 180 · prototype

```
FFrameRate IAnimationDataModel::GetFrameRate() const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282072"></a>

## IAnimationDataModel::GetBoneAnimationTracks

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 187 · prototype

```
const TArray<FBoneAnimationTrack> & IAnimationDataModel::GetBoneAnimationTracks() const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282073"></a>

## IAnimationDataModel::EvaluateBoneTrackTransform

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 189 · prototype

```
FTransform IAnimationDataModel::EvaluateBoneTrackTransform(FName TrackName,const FFrameTime & FrameTime,const EAnimInterpolationType & Interpolation) const
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282074"></a>

## IAnimationDataModel::GetBoneTrackTransform

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 190 · prototype

```
FTransform IAnimationDataModel::GetBoneTrackTransform(FName TrackName,const FFrameNumber & FrameNumber) const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282075"></a>

## IAnimationDataModel::GetBoneTrackTransforms

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 191 · prototype

```
void IAnimationDataModel::GetBoneTrackTransforms(FName TrackName,const TArray<FFrameNumber> & FrameNumbers,TArray<FTransform> & OutTransforms) const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282076"></a>

## IAnimationDataModel::GetBoneTrackTransforms

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 192 · prototype

```
void IAnimationDataModel::GetBoneTrackTransforms(FName TrackName,TArray<FTransform> & OutTransforms) const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282077"></a>

## IAnimationDataModel::GetBoneTracksTransform

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 193 · prototype

```
void IAnimationDataModel::GetBoneTracksTransform(const TArray<FName> & TrackNames,const FFrameNumber & FrameNumber,TArray<FTransform> & OutTransforms) const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282078"></a>

## IAnimationDataModel::GetBoneTrackByIndex

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 200 · prototype

```
const FBoneAnimationTrack & IAnimationDataModel::GetBoneTrackByIndex(int32 TrackIndex) const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282079"></a>

## IAnimationDataModel::GetBoneTrackByName

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 207 · prototype

```
const FBoneAnimationTrack & IAnimationDataModel::GetBoneTrackByName(FName TrackName) const
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282080"></a>

## IAnimationDataModel::GetBoneTrackIndex

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 214 · prototype

```
int32 IAnimationDataModel::GetBoneTrackIndex(const FBoneAnimationTrack & Track) const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282081"></a>

## IAnimationDataModel::GetBoneTrackIndexByName

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 221 · prototype

```
int32 IAnimationDataModel::GetBoneTrackIndexByName(FName TrackName) const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282082"></a>

## IAnimationDataModel::IsValidBoneTrackIndex

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 228 · prototype

```
bool IAnimationDataModel::IsValidBoneTrackIndex(int32 TrackIndex) const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282083"></a>

## IAnimationDataModel::IsValidBoneTrackName

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 231 · prototype

```
bool IAnimationDataModel::IsValidBoneTrackName(const FName & TrackName) const
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282084"></a>

## IAnimationDataModel::GetNumBoneTracks

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 237 · prototype

```
int32 IAnimationDataModel::GetNumBoneTracks() const
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282085"></a>

## IAnimationDataModel::GetBoneTrackNames

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 245 · prototype

```
void IAnimationDataModel::GetBoneTrackNames(TArray<FName> & OutNames) const
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282086"></a>

## IAnimationDataModel::GetCurveData

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 248 · prototype

```
const FAnimationCurveData & IAnimationDataModel::GetCurveData() const
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282087"></a>

## IAnimationDataModel::GetNumberOfTransformCurves

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 254 · prototype

```
int32 IAnimationDataModel::GetNumberOfTransformCurves() const
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282088"></a>

## IAnimationDataModel::GetNumberOfFloatCurves

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 260 · prototype

```
int32 IAnimationDataModel::GetNumberOfFloatCurves() const
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282089"></a>

## IAnimationDataModel::GetFloatCurves

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 265 · prototype

```
const TArray<struct FFloatCurve> & IAnimationDataModel::GetFloatCurves() const
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282090"></a>

## IAnimationDataModel::GetTransformCurves

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 270 · prototype

```
const TArray<struct FTransformCurve> & IAnimationDataModel::GetTransformCurves() const
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282091"></a>

## IAnimationDataModel::FindCurve

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 275 · prototype

```
const FAnimCurveBase * IAnimationDataModel::FindCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282092"></a>

## IAnimationDataModel::FindFloatCurve

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 280 · prototype

```
const FFloatCurve * IAnimationDataModel::FindFloatCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282093"></a>

## IAnimationDataModel::FindTransformCurve

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 285 · prototype

```
const FTransformCurve * IAnimationDataModel::FindTransformCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282094"></a>

## IAnimationDataModel::FindRichCurve

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 290 · prototype

```
const FRichCurve * IAnimationDataModel::FindRichCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282095"></a>

## IAnimationDataModel::GetCurve

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 295 · prototype

```
const FAnimCurveBase & IAnimationDataModel::GetCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282096"></a>

## IAnimationDataModel::GetFloatCurve

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 300 · prototype

```
const FFloatCurve & IAnimationDataModel::GetFloatCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282097"></a>

## IAnimationDataModel::GetTransformCurve

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 305 · prototype

```
const FTransformCurve & IAnimationDataModel::GetTransformCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282098"></a>

## IAnimationDataModel::GetRichCurve

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 310 · prototype

```
const FRichCurve & IAnimationDataModel::GetRichCurve(const FAnimationCurveIdentifier & CurveIdentifier) const
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282099"></a>

## IAnimationDataModel::GetAttributes

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 315 · prototype

```
TArrayView<const FAnimatedBoneAttribute> IAnimationDataModel::GetAttributes() const
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282100"></a>

## IAnimationDataModel::GetNumberOfAttributes

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 320 · prototype

```
int32 IAnimationDataModel::GetNumberOfAttributes() const
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282101"></a>

## IAnimationDataModel::GetNumberOfAttributesForBoneIndex

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 325 · prototype

```
int32 IAnimationDataModel::GetNumberOfAttributesForBoneIndex(const int32 BoneIndex) const
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282102"></a>

## IAnimationDataModel::GetAttributesForBone

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 330 · prototype

```
void IAnimationDataModel::GetAttributesForBone(const FName & BoneName,TArray<const FAnimatedBoneAttribute * > & OutBoneAttributes) const
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282103"></a>

## IAnimationDataModel::GetAttribute

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 335 · prototype

```
const FAnimatedBoneAttribute & IAnimationDataModel::GetAttribute(const FAnimationAttributeIdentifier & AttributeIdentifier) const
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282104"></a>

## IAnimationDataModel::FindAttribute

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 340 · prototype

```
const FAnimatedBoneAttribute * IAnimationDataModel::FindAttribute(const FAnimationAttributeIdentifier & AttributeIdentifier) const
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282105"></a>

## IAnimationDataModel::GetAnimationSequence

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 346 · prototype

```
UAnimSequence * IAnimationDataModel::GetAnimationSequence() const
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282106"></a>

## IAnimationDataModel::GetModifiedEvent

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 351 · prototype

```
FAnimDataModelModifiedEvent & IAnimationDataModel::GetModifiedEvent()
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282107"></a>

## IAnimationDataModel::FGuidGenerationSettings::FGuidGenerationSettings

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 355 · function

```
IAnimationDataModel::FGuidGenerationSettings::FGuidGenerationSettings()
```

AST · строки 355–355

```
355 Инициализирует — : bIncludeBoneData(1), bIncludeCurveData(1), bIncludeAttributeData(1), bIncludeTimingData(1)
355 Пустое тело функции.
```

<a id="sym-1282108"></a>

## IAnimationDataModel::GenerateGuid

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 368 · prototype

```
FGuid IAnimationDataModel::GenerateGuid(const FGuidGenerationSettings & InSettings) const
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282109"></a>

## IAnimationDataModel::GenerateGuid

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 373 · function

```
FGuid IAnimationDataModel::GenerateGuid() const
```

AST · строки 373–373

```
373 Возвращает GenerateGuid(FGuidGenerationSettings())
```

<a id="sym-1282110"></a>

## IAnimationDataModel::GenerateDebugStateString

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 379 · function

```
FString IAnimationDataModel::GenerateDebugStateString() const
```

AST · строки 379–382

```
381 Возвращает FString::Printf(TEXT("DebugStateString not implemented. Guid == %s"), *GenerateGuid().ToString())
```

<a id="sym-1282111"></a>

## IAnimationDataModel::GetController

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 388 · prototype

```
TScriptInterface<IAnimationDataController> IAnimationDataModel::GetController()
```

Явное объявление · строки 388–388

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282112"></a>

## IAnimationDataModel::Evaluate

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 397 · prototype

```
void IAnimationDataModel::Evaluate(FAnimationPoseData & InOutPoseData,const UE::Anim::DataModel::FEvaluationContext & EvaluationContext) const
```

Явное объявление · строки 397–397

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282113"></a>

## IAnimationDataModel::HasBeenPopulated

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 400 · prototype

```
bool IAnimationDataModel::HasBeenPopulated() const
```

Явное объявление · строки 400–400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282114"></a>

## IAnimationDataModel::IterateBoneKeys

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 401 · prototype

```
void IAnimationDataModel::IterateBoneKeys(const FName & BoneName,TFunction<bool (const FVector3f & Pos,const FQuat4f &,const FVector3f,const FFrameNumber &)> IterationFunction) const
```

Явное объявление · строки 401–401

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282115"></a>

## IAnimationDataModel::FEvaluationAndModificationLock::FEvaluationAndModificationLock

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 405 · function

```
IAnimationDataModel::FEvaluationAndModificationLock::FEvaluationAndModificationLock(IAnimationDataModel & InModel)
```

AST · строки 405–405

```
405 Инициализирует — : Model(InModel)
405 Вызывает InModel.LockEvaluationAndModification()
405 Записывает в bLocked значение true
```

<a id="sym-1282116"></a>

## IAnimationDataModel::FEvaluationAndModificationLock::FEvaluationAndModificationLock

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 406 · function

```
IAnimationDataModel::FEvaluationAndModificationLock::FEvaluationAndModificationLock(IAnimationDataModel & InModel,const TFunction<bool ()> & SpinFunc)
```

AST · строки 406–416

```
406 Инициализирует — : Model(InModel)
408 Цикл с условием — while(SpinFunc())
410   Записывает в bLocked значение InModel.TryLockEvaluationAndModification()
411   Если (bLocked)
413     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1282117"></a>

## IAnimationDataModel::FEvaluationAndModificationLock::~FEvaluationAndModificationLock

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 417 · function

```
IAnimationDataModel::FEvaluationAndModificationLock::~FEvaluationAndModificationLock()
```

AST · строки 417–417

```
417 Если (bLocked)
417   Вызывает Model.UnlockEvaluationAndModification()
```

<a id="sym-1282118"></a>

## IAnimationDataModel::GetModifiedDynamicEvent

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 423 · prototype

```
FAnimDataModelModifiedDynamicEvent & IAnimationDataModel::GetModifiedDynamicEvent()
```

Явное объявление · строки 423–423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282119"></a>

## IAnimationDataModel::OnNotify

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 424 · prototype

```
void IAnimationDataModel::OnNotify(const EAnimDataModelNotifyType & NotifyType,const FAnimDataModelNotifPayload & Payload)
```

Явное объявление · строки 424–424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282120"></a>

## IAnimationDataModel::LockEvaluationAndModification

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 426 · prototype

```
void IAnimationDataModel::LockEvaluationAndModification() const
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282121"></a>

## IAnimationDataModel::TryLockEvaluationAndModification

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 427 · prototype

```
bool IAnimationDataModel::TryLockEvaluationAndModification() const
```

Явное объявление · строки 427–427

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282122"></a>

## IAnimationDataModel::UnlockEvaluationAndModification

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 428 · prototype

```
void IAnimationDataModel::UnlockEvaluationAndModification() const
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282123"></a>

## IAnimationDataModel::GetPopulationFlag

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 429 · prototype

```
bool & IAnimationDataModel::GetPopulationFlag()
```

Явное объявление · строки 429–429

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282124"></a>

## IAnimationDataModel::GetNotifier

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 432 · prototype

```
IAnimationDataModel::FModelNotifier & IAnimationDataModel::GetNotifier()
```

Явное объявление · строки 432–432

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282125"></a>

## IAnimationDataModel::FModelNotifier::~FModelNotifier

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 436 · prototype

```
IAnimationDataModel::FModelNotifier::~FModelNotifier()
```

Явное объявление · строки 436–436

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282126"></a>

## IAnimationDataModel::FModelNotifier::Notify

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 445 · function

```
void IAnimationDataModel::FModelNotifier::Notify(EAnimDataModelNotifyType NotifyType,const T & PayloadData)
```

AST · строки 445–472

```
447 Объявляет — UScriptStruct* TypeScriptStruct = T::StaticStruct();
449 Объявляет — const FAnimDataModelNotifPayload Payload((int8*)&PayloadData, TypeScriptStruct);
450 Вызывает DataModel->OnNotify(NotifyType, Payload)
452 Вызывает ModifiedEvent.Broadcast(NotifyType, DataModel.GetInterface(), Payload)
454 Если (ModifiedEventDynamic.IsBound())
456   Вызывает ModifiedEventDynamic.Broadcast(NotifyType, DataModel, Payload)
461 Если (NotifyType == EAnimDataModelNotifyType::BracketOpened)
463   Операция — ++BracketCounter
465 Если (NotifyType == EAnimDataModelNotifyType::BracketClosed)
467   Операция — --BracketCounter
470 Вызывает check(BracketCounter >= 0)
```

<a id="sym-1282127"></a>

## IAnimationDataModel::FModelNotifier::Notify

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 479 · function

```
void IAnimationDataModel::FModelNotifier::Notify(EAnimDataModelNotifyType NotifyType)
```

AST · строки 479–483

```
481 Объявляет — const FEmptyPayload EmptyPayload;
482 Вызывает Notify<FEmptyPayload>(NotifyType, EmptyPayload)
```

<a id="sym-1282128"></a>

## IAnimationDataModel::FModelNotifier::FModelNotifier

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 485 · function

```
IAnimationDataModel::FModelNotifier::FModelNotifier(TScriptInterface<IAnimationDataModel> ModelInterface)
```

AST · строки 485–490

```
485 Инициализирует — : DataModel(ModelInterface), ModifiedEvent(ModelInterface->GetModifiedEvent()), ModifiedEventDynamic(ModelInterface->GetModifiedDynamicEvent())
489 Пустое тело функции.
```

<a id="sym-1282129"></a>

## IAnimationDataModel::FModelNotifier::GetBracketDepth

Source/Runtime/Engine/Classes/Animation/AnimData/IAnimationDataModel.h, строка 492 · function

```
int32 IAnimationDataModel::FModelNotifier::GetBracketDepth() const
```

AST · строки 492–495

```
494 Возвращает BracketCounter
```

<a id="sym-1282130"></a>

## FAnimExecutionContext::FData::FData

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 33 · prototype

```
FAnimExecutionContext::FData::FData(const FAnimationBaseContext & InContext)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313455)

<a id="sym-1282131"></a>

## FAnimExecutionContext::FData::FData

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 35 · prototype

```
FAnimExecutionContext::FData::FData(const FAnimationInitializeContext & InContext)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313456)

<a id="sym-1282132"></a>

## FAnimExecutionContext::FData::FData

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 37 · prototype

```
FAnimExecutionContext::FData::FData(const FAnimationUpdateContext & InContext)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313457)

<a id="sym-1282133"></a>

## FAnimExecutionContext::FData::FData

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 39 · prototype

```
FAnimExecutionContext::FData::FData(FPoseContext & InContext)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313458)

<a id="sym-1282134"></a>

## FAnimExecutionContext::FData::FData

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 41 · prototype

```
FAnimExecutionContext::FData::FData(FComponentSpacePoseContext & InContext)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313459)

<a id="sym-1282135"></a>

## FAnimExecutionContext::FAnimExecutionContext

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 67 · prototype

```
FAnimExecutionContext::FAnimExecutionContext()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282136"></a>

## FAnimExecutionContext::FAnimExecutionContext

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 68 · prototype

```
FAnimExecutionContext::FAnimExecutionContext(const FAnimExecutionContext & InOther)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282137"></a>

## FAnimExecutionContext::operator =

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 69 · prototype

```
FAnimExecutionContext & FAnimExecutionContext::operator =(const FAnimExecutionContext & InOther)
```

Явное объявление · строки 69–69

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1282138"></a>

## FAnimExecutionContext::FAnimExecutionContext

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 71 · function

```
FAnimExecutionContext::FAnimExecutionContext(TWeakPtr<FData> InData)
```

AST · строки 71–73

```
72 Инициализирует — : Data(InData)
73 Пустое тело функции.
```

<a id="sym-1282139"></a>

## FAnimExecutionContext::IsValid

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 76 · function

```
bool FAnimExecutionContext::IsValid() const
```

Возвращает результат Data.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает Data.IsValid()
```

<a id="sym-1282140"></a>

## FAnimExecutionContext::ConvertToType

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 83 · function

```
OtherContextType FAnimExecutionContext::ConvertToType(const FAnimExecutionContext & InContext,EAnimExecutionContextConversionResult & OutResult)
```

AST · строки 83–102

```
85 Операция — static_assert(TIsDerivedFrom<OtherContextType, FAnimExecutionContext>::IsDerived, "Argument OtherContextType must derive from FAnimExecutionContext");
87 Если (TSharedPtr<FData> PinnedData = InContext.Data.Pin())
89   Если (OtherContextType::InternalContextTypeId == PinnedData->ContextType)
91     Записывает в OutResult значение EAnimExecutionContextConversionResult::Succeeded
93     Объявляет — OtherContextType Context;
94     Записывает в Context.Data значение InContext.Data
95     Возвращает Context
99 Записывает в OutResult значение EAnimExecutionContextConversionResult::Failed
101 Возвращает OtherContextType()
```

<a id="sym-1282141"></a>

## FAnimExecutionContext::GetBaseContext

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 105 · function

```
FAnimationBaseContext * FAnimExecutionContext::GetBaseContext() const
```

AST · строки 105–113

```
107 Если (TSharedPtr<FData> PinnedData = Data.Pin())
109   Возвращает PinnedData->Context
112 Возвращает nullptr
```

<a id="sym-1282142"></a>

## FAnimExecutionContext::GetInternalContext

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 118 · function

```
InternalContextType * FAnimExecutionContext::GetInternalContext() const
```

AST · строки 118–129

```
120 Если (TSharedPtr<FData> PinnedData = Data.Pin())
122   Если (OtherContextType::InternalContextTypeId == PinnedData->ContextType)
124     Возвращает static_cast<InternalContextType*>(PinnedData->Context)
128 Возвращает nullptr
```

<a id="sym-1282143"></a>

## FAnimInitializationContext::FAnimInitializationContext

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 144 · prototype

```
FAnimInitializationContext::FAnimInitializationContext()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282144"></a>

## FAnimInitializationContext::FAnimInitializationContext

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 146 · function

```
FAnimInitializationContext::FAnimInitializationContext(TWeakPtr<FData> InData)
```

AST · строки 146–151

```
147 Инициализирует — : FAnimExecutionContext(InData)
149 Вызывает check(InData.IsValid())
150 Вызывает check(InData.Pin()->ContextType == InternalContextTypeId)
```

<a id="sym-1282145"></a>

## FAnimInitializationContext::GetContext

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 153 · prototype

```
FAnimationInitializeContext * FAnimInitializationContext::GetContext() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313460)

<a id="sym-1282146"></a>

## FAnimUpdateContext::FAnimUpdateContext

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 164 · prototype

```
FAnimUpdateContext::FAnimUpdateContext()
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282147"></a>

## FAnimUpdateContext::FAnimUpdateContext

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 166 · function

```
FAnimUpdateContext::FAnimUpdateContext(TWeakPtr<FData> InData)
```

AST · строки 166–171

```
167 Инициализирует — : FAnimExecutionContext(InData)
169 Вызывает check(InData.IsValid())
170 Вызывает check(InData.Pin()->ContextType == InternalContextTypeId)
```

<a id="sym-1282148"></a>

## FAnimUpdateContext::GetContext

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 173 · prototype

```
FAnimationUpdateContext * FAnimUpdateContext::GetContext() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313461)

<a id="sym-1282149"></a>

## FAnimPoseContext::FAnimPoseContext

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 184 · prototype

```
FAnimPoseContext::FAnimPoseContext()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282150"></a>

## FAnimPoseContext::FAnimPoseContext

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 186 · function

```
FAnimPoseContext::FAnimPoseContext(TWeakPtr<FData> InData)
```

AST · строки 186–191

```
187 Инициализирует — : FAnimExecutionContext(InData)
189 Вызывает check(InData.IsValid())
190 Вызывает check(InData.Pin()->ContextType == InternalContextTypeId)
```

<a id="sym-1282151"></a>

## FAnimPoseContext::GetContext

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 193 · prototype

```
FPoseContext * FAnimPoseContext::GetContext() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313462)

<a id="sym-1282152"></a>

## FAnimComponentSpacePoseContext::FAnimComponentSpacePoseContext

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 204 · prototype

```
FAnimComponentSpacePoseContext::FAnimComponentSpacePoseContext()
```

Явное объявление · строки 204–204

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282153"></a>

## FAnimComponentSpacePoseContext::FAnimComponentSpacePoseContext

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 206 · function

```
FAnimComponentSpacePoseContext::FAnimComponentSpacePoseContext(TWeakPtr<FData> InData)
```

AST · строки 206–211

```
207 Инициализирует — : FAnimExecutionContext(InData)
209 Вызывает check(InData.IsValid())
210 Вызывает check(InData.Pin()->ContextType == InternalContextTypeId)
```

<a id="sym-1282154"></a>

## FAnimComponentSpacePoseContext::GetContext

Source/Runtime/Engine/Classes/Animation/AnimExecutionContext.h, строка 213 · prototype

```
FComponentSpacePoseContext * FAnimComponentSpacePoseContext::GetContext() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313463)

<a id="sym-1282155"></a>

## FInertializationRequest::FInertializationRequest

Source/Runtime/Engine/Classes/Animation/AnimInertializationRequest.h, строка 18 · prototype

```
FInertializationRequest::FInertializationRequest()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314299)

<a id="sym-1282156"></a>

## FInertializationRequest::FInertializationRequest

Source/Runtime/Engine/Classes/Animation/AnimInertializationRequest.h, строка 19 · prototype

```
FInertializationRequest::FInertializationRequest(float InDuration,const UBlendProfile * InBlendProfile)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314300)

<a id="sym-1282157"></a>

## FInertializationRequest::~FInertializationRequest

Source/Runtime/Engine/Classes/Animation/AnimInertializationRequest.h, строка 23 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FInertializationRequest::~FInertializationRequest()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282158"></a>

## FInertializationRequest::FInertializationRequest

Source/Runtime/Engine/Classes/Animation/AnimInertializationRequest.h, строка 24 · prototype

```
FInertializationRequest::FInertializationRequest(const FInertializationRequest &)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282159"></a>

## FInertializationRequest::FInertializationRequest

Source/Runtime/Engine/Classes/Animation/AnimInertializationRequest.h, строка 25 · prototype

```
FInertializationRequest::FInertializationRequest(FInertializationRequest &&)
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282160"></a>

## FInertializationRequest::operator =

Source/Runtime/Engine/Classes/Animation/AnimInertializationRequest.h, строка 26 · prototype

```
FInertializationRequest & FInertializationRequest::operator =(const FInertializationRequest &)
```

Явное объявление · строки 26–26

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1282161"></a>

## FInertializationRequest::operator =

Source/Runtime/Engine/Classes/Animation/AnimInertializationRequest.h, строка 27 · prototype

```
FInertializationRequest & FInertializationRequest::operator =(FInertializationRequest &&)
```

Явное объявление · строки 27–27

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1282162"></a>

## FInertializationRequest::Clear

Source/Runtime/Engine/Classes/Animation/AnimInertializationRequest.h, строка 30 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FInertializationRequest::Clear()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314301)

<a id="sym-1282163"></a>

## operator ==

Source/Runtime/Engine/Classes/Animation/AnimInertializationRequest.h, строка 35 · function

```
bool operator ==(const FInertializationRequest & A,const FInertializationRequest & B)
```

AST · строки 35–44

```
37 Возвращает (A.Duration == B.Duration) && (A.BlendProfile == B.BlendProfile) && (A.bUseBlendMode == B.bUseBlendMode) && (A.BlendMode == B.BlendMode) && (A.CustomBlendCurve == B.CustomBlendCurve) && (A.Tag == B.Tag)
```

<a id="sym-1282164"></a>

## operator !=

Source/Runtime/Engine/Classes/Animation/AnimInertializationRequest.h, строка 46 · function

```
bool operator !=(const FInertializationRequest & A,const FInertializationRequest & B)
```

AST · строки 46–49

```
48 Возвращает !(A == B)
```

<a id="sym-1282165"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 78 · prototype

```
DECLARE_DELEGATE_OneParam(FOnMontageStarted,UAnimMontage *)
```

Явное объявление · строки 78–78

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMontageStarted,UAnimMontage *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1282166"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 98 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnMontageEndedMCDelegate,UAnimMontage *,Montage,bool,bInterrupted)
```

Явное объявление · строки 98–98

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMontageEndedMCDelegate,UAnimMontage *,Montage,bool,bInterrupted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1282167"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 101 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnAllMontageInstancesEndedMCDelegate)
```

Явное объявление · строки 101–101

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAllMontageInstancesEndedMCDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1282168"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 109 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnMontageBlendingOutStartedMCDelegate,UAnimMontage *,Montage,bool,bInterrupted)
```

Явное объявление · строки 109–109

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMontageBlendingOutStartedMCDelegate,UAnimMontage *,Montage,bool,bInterrupted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1282169"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 112 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnMontageBlendedInEndedMCDelegate,UAnimMontage *,Montage)
```

Явное объявление · строки 112–112

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMontageBlendedInEndedMCDelegate,UAnimMontage *,Montage). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1282170"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 115 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FOnMontageSectionChangedMCDelegate,UAnimMontage *,Montage,FName,SectionName,bool,bLooped)
```

Явное объявление · строки 115–115

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMontageSectionChangedMCDelegate,UAnimMontage *,Montage,FName,SectionName,bool,bLooped). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1282171"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 118 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FCanTakeTransition)
```

Явное объявление · строки 118–118

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanTakeTransition). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1282172"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 121 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnGraphStateChanged,const struct FAnimNode_StateMachine &,int32,int32)
```

Явное объявление · строки 121–121

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGraphStateChanged,const struct FAnimNode_StateMachine &,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1282173"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 124 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAddCustomAnimationCurves,UAnimInstance *)
```

Явное объявление · строки 124–124

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAddCustomAnimationCurves,UAnimInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1282174"></a>

## FA2Pose::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 133 · prototype

```
FA2Pose::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1282175"></a>

## FA2Pose::FA2Pose

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 138 · function

```
FA2Pose::FA2Pose()
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-1282176"></a>

## FA2CSPose::FA2CSPose

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 156 · function

```
FA2CSPose::FA2CSPose()
```

AST · строки 156–159

```
157 Инициализирует — : BoneContainer(NULL)
158 Пустое тело функции.
```

<a id="sym-1282177"></a>

## FA2CSPose::AllocateLocalPoses

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 162 · prototype

```
void FA2CSPose::AllocateLocalPoses(const FBoneContainer & InBoneContainer,const FA2Pose & LocalPose)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315550)

Комментарий исходника

```
Constructor - needs LocalPoses.
```

<a id="sym-1282178"></a>

## FA2CSPose::AllocateLocalPoses

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 165 · prototype

```
void FA2CSPose::AllocateLocalPoses(const FBoneContainer & InBoneContainer,const FTransformArrayA2 & LocalBones)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315551)

Комментарий исходника

```
Constructor - needs LocalPoses.
```

<a id="sym-1282179"></a>

## FA2CSPose::IsValid

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 168 · prototype

```
bool FA2CSPose::IsValid() const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315552)

Комментарий исходника

```
Returns if this struct is valid.
```

<a id="sym-1282180"></a>

## FA2CSPose::GetParentBoneIndex

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 171 · prototype

```
int32 FA2CSPose::GetParentBoneIndex(const int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315553)

Комментарий исходника

```
Get parent bone index for given bone index.
```

<a id="sym-1282181"></a>

## FA2CSPose::GetLocalSpaceTransform

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 174 · prototype

```
FTransform FA2CSPose::GetLocalSpaceTransform(int32 BoneIndex)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315557)

Комментарий исходника

```
Returns local transform for the bone index. *
```

<a id="sym-1282182"></a>

## FA2CSPose::GetComponentSpaceTransform

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 177 · prototype

```
FTransform FA2CSPose::GetComponentSpaceTransform(int32 BoneIndex)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315554)

Комментарий исходника

```
Do not access Bones array directly; use this instead. This will fill up gradually mesh space bases.
```

<a id="sym-1282183"></a>

## FA2CSPose::ConvertToLocalPoses

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 180 · prototype

```
void FA2CSPose::ConvertToLocalPoses(FA2Pose & LocalPoses) const
```

[Разбор связанной реализации](symbols-1316.md#sym-1315560)

Комментарий исходника

```
convert to local poses *
```

<a id="sym-1282184"></a>

## FA2CSPose::CalculateComponentSpaceTransform

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 184 · prototype

```
void FA2CSPose::CalculateComponentSpaceTransform(int32 Index)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315559)

Комментарий исходника

```
Calculate all transform till parent *
```

<a id="sym-1282185"></a>

## FA2CSPose::SetComponentSpaceTransform

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 185 · prototype

```
void FA2CSPose::SetComponentSpaceTransform(int32 Index,const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315555)

<a id="sym-1282186"></a>

## FA2CSPose::ConvertBoneToLocalSpace

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 190 · prototype

```
void FA2CSPose::ConvertBoneToLocalSpace(int32 BoneIndex)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315556)

Комментарий исходника

```
Convert Bone to Local Space.
```

<a id="sym-1282187"></a>

## FA2CSPose::SetLocalSpaceTransform

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 193 · prototype

```
void FA2CSPose::SetLocalSpaceTransform(int32 Index,const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-1316.md#sym-1315558)

<a id="sym-1282188"></a>

## FQueuedMontageBlendingOutEvent::FQueuedMontageBlendingOutEvent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 206 · function

```
FQueuedMontageBlendingOutEvent::FQueuedMontageBlendingOutEvent()
```

AST · строки 206–208

```
207 Инициализирует — : bInterrupted(false)
208 Пустое тело функции.
```

<a id="sym-1282189"></a>

## FQueuedMontageBlendingOutEvent::FQueuedMontageBlendingOutEvent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 210 · function

```
FQueuedMontageBlendingOutEvent::FQueuedMontageBlendingOutEvent(class UAnimMontage * InMontage,bool InbInterrupted,FOnMontageBlendingOutStarted InDelegate)
```

AST · строки 210–214

```
211 Инициализирует — : Montage(InMontage) , bInterrupted(InbInterrupted) , Delegate(InDelegate)
214 Пустое тело функции.
```

<a id="sym-1282190"></a>

## FQueuedMontageBlendedInEvent::FQueuedMontageBlendedInEvent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 222 · function

```
FQueuedMontageBlendedInEvent::FQueuedMontageBlendedInEvent(class UAnimMontage * InMontage,FOnMontageBlendedInEnded InDelegate)
```

AST · строки 222–225

```
223 Инициализирует — : Montage(InMontage) , Delegate(InDelegate)
225 Пустое тело функции.
```

<a id="sym-1282191"></a>

## FQueuedMontageEndedEvent::FQueuedMontageEndedEvent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 236 · function

```
FQueuedMontageEndedEvent::FQueuedMontageEndedEvent()
```

AST · строки 236–239

```
237 Инициализирует — : MontageInstanceID(INDEX_NONE) , bInterrupted(false)
239 Пустое тело функции.
```

<a id="sym-1282192"></a>

## FQueuedMontageEndedEvent::FQueuedMontageEndedEvent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 241 · function

```
FQueuedMontageEndedEvent::FQueuedMontageEndedEvent(class UAnimMontage * InMontage,int32 InInstanceID,bool InbInterrupted,FOnMontageEnded InDelegate)
```

AST · строки 241–246

```
242 Инициализирует — : Montage(InMontage) , MontageInstanceID(InInstanceID) , bInterrupted(InbInterrupted) , Delegate(InDelegate)
246 Пустое тело функции.
```

<a id="sym-1282193"></a>

## FQueuedMontageSectionChangedEvent::FQueuedMontageSectionChangedEvent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 258 · function

```
FQueuedMontageSectionChangedEvent::FQueuedMontageSectionChangedEvent()
```

AST · строки 258–263

```
259 Инициализирует — : Montage(nullptr) , MontageInstanceID(INDEX_NONE) , SectionName(NAME_None) , bLooped(false)
263 Пустое тело функции.
```

<a id="sym-1282194"></a>

## FQueuedMontageSectionChangedEvent::FQueuedMontageSectionChangedEvent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 265 · function

```
FQueuedMontageSectionChangedEvent::FQueuedMontageSectionChangedEvent(class UAnimMontage * InMontage,int32 InInstanceID,FName SectionName,bool InbLooped,FOnMontageSectionChanged InDelegate)
```

AST · строки 265–271

```
266 Инициализирует — : Montage(InMontage) , MontageInstanceID(InInstanceID) , SectionName(SectionName) , bLooped(InbLooped) , Delegate(InDelegate)
271 Пустое тело функции.
```

<a id="sym-1282195"></a>

## FNativeTransitionBinding::FNativeTransitionBinding

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 294 · function

```
FNativeTransitionBinding::FNativeTransitionBinding(const FName & InMachineName,const FName & InPreviousStateName,const FName & InNextStateName,const FCanTakeTransition & InNativeTransitionDelegate,const FName & InTransitionName=NAME_None)
```

AST · строки 294–303

```
295 Инициализирует — : MachineName(InMachineName) , PreviousStateName(InPreviousStateName) , NextStateName(InNextStateName) , NativeTransitionDelegate(InNativeTransitionDelegate) #if WITH_EDITORONLY_DATA , TransitionName(InTransitionName)
302 Пустое тело функции.
```

<a id="sym-1282196"></a>

## FNativeStateBinding::FNativeStateBinding

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 323 · function

```
FNativeStateBinding::FNativeStateBinding(const FName & InMachineName,const FName & InStateName,const FOnGraphStateChanged & InNativeStateDelegate,const FName & InBindingName=NAME_None)
```

AST · строки 323–331

```
324 Инициализирует — : MachineName(InMachineName) , StateName(InStateName) , NativeStateDelegate(InNativeStateDelegate) #if WITH_EDITORONLY_DATA , BindingName(InBindingName)
330 Пустое тело функции.
```

<a id="sym-1282197"></a>

## FMontageActiveSlotTracker::FMontageActiveSlotTracker

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 349 · function

```
FMontageActiveSlotTracker::FMontageActiveSlotTracker()
```

AST · строки 349–354

```
350 Инициализирует — : MontageLocalWeight(0.f) , NodeGlobalWeight(0.f) , bIsRelevantThisTick(false) , bWasRelevantOnPreviousTick(false)
354 Пустое тело функции.
```

<a id="sym-1282198"></a>

## UAnimInstance::~UAnimInstance

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 364 · prototype

```
UAnimInstance::~UAnimInstance()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313503)

<a id="sym-1282199"></a>

## UAnimInstance::MakeMontageTickRecord

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 439 · prototype

```
void UAnimInstance::MakeMontageTickRecord(FAnimTickRecord & TickRecord,class UAnimMontage * Montage,float MoveDelta,float Weight,TArray<FPassedMarker> & MarkersPassedThisTick,FMarkerTickRecord & MarkerTickRecord)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313504)

Комментарий исходника

```
@todo document
```

<a id="sym-1282200"></a>

## UAnimInstance::GetSlotNodeGlobalWeight

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 443 · prototype

```
float UAnimInstance::GetSlotNodeGlobalWeight(const FName & SlotNodeName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313592)

Комментарий исходника

```
Get global weight in AnimGraph for this slot node.
Note: this is the weight of the node, not the weight of any potential montage it is playing.
```

<a id="sym-1282201"></a>

## UAnimInstance::ShouldExtractRootMotion

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 446 · function

```
bool UAnimInstance::ShouldExtractRootMotion() const
```

AST · строки 446–446

```
446 Возвращает RootMotionMode == ERootMotionMode::RootMotionFromEverything || RootMotionMode == ERootMotionMode::IgnoreRootMotion
```

<a id="sym-1282202"></a>

## UAnimInstance::GetSlotMontageGlobalWeight

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 450 · prototype

```
float UAnimInstance::GetSlotMontageGlobalWeight(const FName & SlotNodeName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313593)

Комментарий исходника

```
Get Global weight of any montages this slot node is playing.
If this slot is not currently playing a montage, it will return 0.
```

<a id="sym-1282203"></a>

## UAnimInstance::GetSlotMontageLocalWeight

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 455 · prototype

```
float UAnimInstance::GetSlotMontageLocalWeight(const FName & SlotNodeName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313594)

Комментарий исходника

```
Get local weight of any montages this slot node is playing.
If this slot is not currently playing a montage, it will return 0.
This is double buffered, will return last frame data if called from Update or Evaluate.
```

<a id="sym-1282204"></a>

## UAnimInstance::CalcSlotMontageLocalWeight

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 460 · prototype

```
float UAnimInstance::CalcSlotMontageLocalWeight(const FName & SlotNodeName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313595)

Комментарий исходника

```
Get local weight of any montages this slot is playing.
If this slot is not current playing a montage, it will return 0.
This will return up to date data if called during Update or Evaluate.
```

<a id="sym-1282205"></a>

## UAnimInstance::TryGetPawnOwner

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 465 · prototype

```
APawn * UAnimInstance::TryGetPawnOwner() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313506)

<a id="sym-1282206"></a>

## UAnimInstance::SavePoseSnapshot

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 473 · prototype

```
void UAnimInstance::SavePoseSnapshot(FName SnapshotName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313507)

Комментарий исходника

```
Takes a snapshot of the current skeletal mesh component pose & saves it internally.
This snapshot can then be retrieved by name in the animation blueprint for blending. 
The snapshot is taken at the current LOD, so if for example you took the snapshot at LOD1 and then used it at LOD0 any bones not in LOD1 will use the reference pose
```

<a id="sym-1282207"></a>

## UAnimInstance::AddPoseSnapshot

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 476 · prototype

```
FPoseSnapshot & UAnimInstance::AddPoseSnapshot(FName SnapshotName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313508)

Комментарий исходника

```
Add an empty pose snapshot to the internal snapshot cache (or recycle an existing pose snapshot if the name is already in use)
```

<a id="sym-1282208"></a>

## UAnimInstance::RemovePoseSnapshot

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 480 · prototype

```
void UAnimInstance::RemovePoseSnapshot(FName SnapshotName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313509)

Комментарий исходника

```
Remove a previously saved pose snapshot from the internal snapshot cache
```

<a id="sym-1282209"></a>

## UAnimInstance::GetPoseSnapshot

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 483 · prototype

```
const FPoseSnapshot * UAnimInstance::GetPoseSnapshot(FName SnapshotName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313510)

Комментарий исходника

```
Get a cached pose snapshot by name
```

<a id="sym-1282210"></a>

## UAnimInstance::SnapshotPose

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 491 · prototype

```
void UAnimInstance::SnapshotPose(FPoseSnapshot & Snapshot)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313511)

Комментарий исходника

```
Takes a snapshot of the current skeletal mesh component pose and saves it to the specified snapshot.
The snapshot is taken at the current LOD, so if for example you took the snapshot at LOD1 
and then used it at LOD0 any bones not in LOD1 will use the reference pose
```

<a id="sym-1282211"></a>

## UAnimInstance::GetSyncGroupMapRead

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 494 · prototype

```
const TMap<FName,FAnimGroupInstance> & UAnimInstance::GetSyncGroupMapRead() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313512)

Комментарий исходника

```
Get the sync group we are currently reading from
```

<a id="sym-1282212"></a>

## UAnimInstance::GetUngroupedActivePlayersRead

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 497 · prototype

```
const TArray<FAnimTickRecord> & UAnimInstance::GetUngroupedActivePlayersRead()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313513)

Комментарий исходника

```
Get the ungrouped active player we are currently reading from
```

<a id="sym-1282213"></a>

## UAnimInstance::GetAnimationCurves

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 500 · prototype

```
const TMap<FName,float> & UAnimInstance::GetAnimationCurves(EAnimCurveType InCurveType) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313514)

Комментарий исходника

```
Get the current value of all animation curves *
```

<a id="sym-1282214"></a>

## UAnimInstance::GatherDebugData

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 503 · prototype

```
void UAnimInstance::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313515)

Комментарий исходника

```
Gather debug data from this instance proxy and the blend tree for display
```

<a id="sym-1282215"></a>

## UAnimInstance::CanRunParallelWork

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 506 · function

```
bool UAnimInstance::CanRunParallelWork() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 506–506

```
506 Возвращает true
```

<a id="sym-1282216"></a>

## UAnimInstance::IsRunningParallelEvaluation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 509 · prototype

```
bool UAnimInstance::IsRunningParallelEvaluation() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313777)

Комментарий исходника

```
Are we being evaluated on a worker thread
```

<a id="sym-1282217"></a>

## UAnimInstance::NeedsUpdate

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 512 · prototype

```
bool UAnimInstance::NeedsUpdate() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313536)

Комментарий исходника

```
Can does this anim instance need an update (parallel or not)?
```

<a id="sym-1282218"></a>

## UAnimInstance::IsInitialized

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 515 · prototype

```
bool UAnimInstance::IsInitialized() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313537)

Комментарий исходника

```
Get whether we have initialized our animation instance or not. This will return false if UninitializeAnimation() has been called.
```

<a id="sym-1282219"></a>

## UAnimInstance::GetReceiveNotifiesFromLinkedInstances

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 519 · function

```
bool UAnimInstance::GetReceiveNotifiesFromLinkedInstances() const
```

AST · строки 519–519

```
519 Возвращает bReceiveNotifiesFromLinkedInstances
```

<a id="sym-1282220"></a>

## UAnimInstance::SetReceiveNotifiesFromLinkedInstances

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 523 · function

```
void UAnimInstance::SetReceiveNotifiesFromLinkedInstances(bool bSet)
```

Выполняет присваивание bReceiveNotifiesFromLinkedInstances из bSet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 523–523

```
523 Записывает в bReceiveNotifiesFromLinkedInstances значение bSet
```

<a id="sym-1282221"></a>

## UAnimInstance::GetPropagateNotifiesToLinkedInstances

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 527 · function

```
bool UAnimInstance::GetPropagateNotifiesToLinkedInstances() const
```

AST · строки 527–527

```
527 Возвращает bPropagateNotifiesToLinkedInstances
```

<a id="sym-1282222"></a>

## UAnimInstance::SetPropagateNotifiesToLinkedInstances

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 531 · function

```
void UAnimInstance::SetPropagateNotifiesToLinkedInstances(bool bSet)
```

Выполняет присваивание bPropagateNotifiesToLinkedInstances из bSet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 531–531

```
531 Записывает в bPropagateNotifiesToLinkedInstances значение bSet
```

<a id="sym-1282223"></a>

## UAnimInstance::IsUsingMainInstanceMontageEvaluationData

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 534 · function

```
bool UAnimInstance::IsUsingMainInstanceMontageEvaluationData() const
```

AST · строки 534–534

```
534 Возвращает bUseMainInstanceMontageEvaluationData
```

<a id="sym-1282224"></a>

## UAnimInstance::SetUseMainInstanceMontageEvaluationData

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 537 · function

```
void UAnimInstance::SetUseMainInstanceMontageEvaluationData(bool bSet)
```

Выполняет присваивание bUseMainInstanceMontageEvaluationData из bSet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 537–537

```
537 Записывает в bUseMainInstanceMontageEvaluationData значение bSet
```

<a id="sym-1282225"></a>

## UAnimInstance::NeedsImmediateUpdate

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 541 · prototype

```
bool UAnimInstance::NeedsImmediateUpdate(float DeltaSeconds,bool bNeedsValidRootMotion) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313535)

Комментарий исходника

```
Does this anim instance need immediate update (rather than parallel)?
```

<a id="sym-1282226"></a>

## UAnimInstance::GetOwningActor

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 546 · prototype

```
AActor * UAnimInstance::GetOwningActor() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313505)

Комментарий исходника

```
Returns the owning actor of this AnimInstance
```

<a id="sym-1282227"></a>

## UAnimInstance::GetOwningComponent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 550 · prototype

```
USkeletalMeshComponent * UAnimInstance::GetOwningComponent() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313516)

Комментарий исходника

```
Returns the skeletal mesh component that has created this AnimInstance
```

<a id="sym-1282228"></a>

## UAnimInstance::Blueprint_GetMainAnimInstance

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 554 · prototype

```
UAnimInstance * UAnimInstance::Blueprint_GetMainAnimInstance() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313517)

Комментарий исходника

```
Get the 'main' anim instance, i.e. the one that is hosted on the skeletal mesh component
```

<a id="sym-1282229"></a>

## UAnimInstance::BlueprintInitializeAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 560 · prototype

```
void UAnimInstance::BlueprintInitializeAnimation()
```

Явное объявление · строки 560–560

```
560 Объявляет событие UAnimInstance::BlueprintInitializeAnimation для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1282230"></a>

## UAnimInstance::BlueprintUpdateAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 564 · prototype

```
void UAnimInstance::BlueprintUpdateAnimation(float DeltaTimeX)
```

Явное объявление · строки 564–564

```
564 Объявляет событие UAnimInstance::BlueprintUpdateAnimation для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1282231"></a>

## UAnimInstance::BlueprintPostEvaluateAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 568 · prototype

```
void UAnimInstance::BlueprintPostEvaluateAnimation()
```

Явное объявление · строки 568–568

```
568 Объявляет событие UAnimInstance::BlueprintPostEvaluateAnimation для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1282232"></a>

## UAnimInstance::BlueprintBeginPlay

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 572 · prototype

```
void UAnimInstance::BlueprintBeginPlay()
```

Явное объявление · строки 572–572

```
572 Объявляет событие UAnimInstance::BlueprintBeginPlay для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1282233"></a>

## UAnimInstance::BlueprintLinkedAnimationLayersInitialized

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 576 · prototype

```
void UAnimInstance::BlueprintLinkedAnimationLayersInitialized()
```

Явное объявление · строки 576–576

```
576 Объявляет событие UAnimInstance::BlueprintLinkedAnimationLayersInitialized для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1282234"></a>

## UAnimInstance::BlueprintThreadSafeUpdateAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 580 · prototype

```
void UAnimInstance::BlueprintThreadSafeUpdateAnimation(float DeltaTime)
```

Явное объявление · строки 580–580

```
580 Объявляет событие UAnimInstance::BlueprintThreadSafeUpdateAnimation для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1282235"></a>

## UAnimInstance::CanTransitionSignature

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 582 · prototype

```
bool UAnimInstance::CanTransitionSignature() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313571)

<a id="sym-1282236"></a>

## UAnimInstance::PlaySlotAnimationAsDynamicMontage

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 591 · prototype

```
UAnimMontage * UAnimInstance::PlaySlotAnimationAsDynamicMontage(UAnimSequenceBase * Asset,FName SlotNodeName,float BlendInTime=0.25f,float BlendOutTime=0.25f,float InPlayRate=1.f,int32 LoopCount=1,float BlendOutTriggerTime=-1.f,float InTimeToStartMontageAt=0.f)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313621)

Комментарий исходника

```
Play normal animation asset on the slot node by creating a dynamic UAnimMontage. You can only play one asset (whether montage or animsequence) at a time per SlotGroup.
```

<a id="sym-1282237"></a>

## UAnimInstance::PlaySlotAnimationAsDynamicMontage_WithBlendArgs

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 595 · prototype

```
UAnimMontage * UAnimInstance::PlaySlotAnimationAsDynamicMontage_WithBlendArgs(UAnimSequenceBase * Asset,FName SlotNodeName,const FAlphaBlendArgs & BlendIn,const FAlphaBlendArgs & BlendOut,float InPlayRate=1.f,int32 LoopCount=1,float BlendOutTriggerTime=-1.f,float InTimeToStartMontageAt=0.f)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313622)

Комментарий исходника

```
Play normal animation asset on the slot node by creating a dynamic UAnimMontage with blend in arguments. You can only play one asset (whether montage or animsequence) at a time per SlotGroup.
```

<a id="sym-1282238"></a>

## UAnimInstance::PlaySlotAnimationAsDynamicMontage_WithBlendSettings

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 599 · prototype

```
UAnimMontage * UAnimInstance::PlaySlotAnimationAsDynamicMontage_WithBlendSettings(UAnimSequenceBase * Asset,FName SlotNodeName,const FMontageBlendSettings & BlendInSettings,const FMontageBlendSettings & BlendOutSettings,float InPlayRate=1.f,int32 LoopCount=1,float BlendOutTriggerTime=-1.f,float InTimeToStartMontageAt=0.f)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313623)

Комментарий исходника

```
Play normal animation asset on the slot node by creating a dynamic UAnimMontage with blend in settings. You can only play one asset (whether montage or animsequence) at a time per SlotGroup.
```

<a id="sym-1282239"></a>

## UAnimInstance::StopSlotAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 603 · prototype

```
void UAnimInstance::StopSlotAnimation(float InBlendOutTime=0.25f,FName SlotNodeName=NAME_None)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313624)

Комментарий исходника

```
Stops currently playing slot animation slot or all
```

<a id="sym-1282240"></a>

## UAnimInstance::IsPlayingSlotAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 607 · prototype

```
bool UAnimInstance::IsPlayingSlotAnimation(const UAnimSequenceBase * Asset,FName SlotNodeName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313625)

Комментарий исходника

```
Return true if it's playing the slot animation
```

<a id="sym-1282241"></a>

## UAnimInstance::IsPlayingSlotAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 610 · prototype

```
bool UAnimInstance::IsPlayingSlotAnimation(const UAnimSequenceBase * Asset,FName SlotNodeName,UAnimMontage * & OutMontage) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313626)

Комментарий исходника

```
Return true if this instance playing the slot animation, also returning the montage it is playing on
```

<a id="sym-1282242"></a>

## UAnimInstance::IsSlotActive

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 614 · prototype

```
bool UAnimInstance::IsSlotActive(FName SlotNodeName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313627)

Комментарий исходника

```
Return true if this instance has an active montage in the given slot. A UAnimMontage that is playing in the slot and blending out is not determined to be "active".
```

<a id="sym-1282243"></a>

## UAnimInstance::Blueprint_GetSlotMontageLocalWeight

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 618 · prototype

```
float UAnimInstance::Blueprint_GetSlotMontageLocalWeight(FName SlotNodeName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313628)

Комментарий исходника

```
Get local weight of any montages this slot node is playing. If this slot is not currently playing a montage, it will return 0.
```

<a id="sym-1282244"></a>

## UAnimInstance::Montage_Play

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 626 · prototype

```
float UAnimInstance::Montage_Play(UAnimMontage * MontageToPlay,float InPlayRate=1.f,EMontagePlayReturnType ReturnValueType=EMontagePlayReturnType::MontageLength,float InTimeToStartMontageAt=0.f,bool bStopAllMontages=true)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313630)

Комментарий исходника

```
Plays an animation montage. Returns the length of the animation montage in seconds. Returns 0.f if failed to play.
```

<a id="sym-1282245"></a>

## UAnimInstance::Montage_PlayWithBlendIn

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 630 · prototype

```
float UAnimInstance::Montage_PlayWithBlendIn(UAnimMontage * MontageToPlay,const FAlphaBlendArgs & BlendIn,float InPlayRate=1.f,EMontagePlayReturnType ReturnValueType=EMontagePlayReturnType::MontageLength,float InTimeToStartMontageAt=0.f,bool bStopAllMontages=true)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313631)

Комментарий исходника

```
Plays an animation montage. Same as Montage_Play, but you can specify an AlphaBlend for Blend In settings.
```

<a id="sym-1282246"></a>

## UAnimInstance::Montage_PlayWithBlendSettings

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 634 · prototype

```
float UAnimInstance::Montage_PlayWithBlendSettings(UAnimMontage * MontageToPlay,const FMontageBlendSettings & BlendInSettings,float InPlayRate=1.f,EMontagePlayReturnType ReturnValueType=EMontagePlayReturnType::MontageLength,float InTimeToStartMontageAt=0.f,bool bStopAllMontages=true)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313632)

Комментарий исходника

```
Plays an animation montage. Same as Montage_Play, but you can overwrite all of the montage's default blend in settings.
```

<a id="sym-1282247"></a>

## UAnimInstance::Montage_Stop

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 639 · prototype

```
void UAnimInstance::Montage_Stop(float InBlendOutTime,const UAnimMontage * Montage=NULL)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313634)

Комментарий исходника

```
Stopped montages will blend out using their montage asset's BlendOut, with InBlendOutTime as the BlendTime
```

<a id="sym-1282248"></a>

## UAnimInstance::Montage_StopWithBlendOut

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 643 · prototype

```
void UAnimInstance::Montage_StopWithBlendOut(const FAlphaBlendArgs & BlendOut,const UAnimMontage * Montage=nullptr)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313636)

Комментарий исходника

```
Same as Montage_Stop. Uses values from the AlphaBlendArgs. Other settings come from the montage asset
```

<a id="sym-1282249"></a>

## UAnimInstance::Montage_StopWithBlendSettings

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 647 · prototype

```
void UAnimInstance::Montage_StopWithBlendSettings(const FMontageBlendSettings & BlendOutSettings,const UAnimMontage * Montage=nullptr)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313638)

Комментарий исходника

```
Same as Montage_Stop, but all blend settings are provided instead of using the ones on the montage asset
```

<a id="sym-1282250"></a>

## UAnimInstance::Montage_StopGroupByName

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 651 · prototype

```
void UAnimInstance::Montage_StopGroupByName(float InBlendOutTime,FName GroupName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313640)

Комментарий исходника

```
Stops all active montages belonging to a group.
```

<a id="sym-1282251"></a>

## UAnimInstance::Montage_Pause

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 655 · prototype

```
void UAnimInstance::Montage_Pause(const UAnimMontage * Montage=NULL)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313641)

Комментарий исходника

```
Pauses the animation montage. If reference is NULL, it will pause ALL active montages.
```

<a id="sym-1282252"></a>

## UAnimInstance::Montage_Resume

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 659 · prototype

```
void UAnimInstance::Montage_Resume(const UAnimMontage * Montage)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313642)

Комментарий исходника

```
Resumes a paused animation montage. If reference is NULL, it will resume ALL active montages.
```

<a id="sym-1282253"></a>

## UAnimInstance::Montage_JumpToSection

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 663 · prototype

```
void UAnimInstance::Montage_JumpToSection(FName SectionName,const UAnimMontage * Montage=NULL)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313643)

Комментарий исходника

```
Makes a montage jump to a named section. If Montage reference is NULL, it will do that to all active montages.
```

<a id="sym-1282254"></a>

## UAnimInstance::Montage_JumpToSectionsEnd

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 667 · prototype

```
void UAnimInstance::Montage_JumpToSectionsEnd(FName SectionName,const UAnimMontage * Montage=NULL)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313644)

Комментарий исходника

```
Makes a montage jump to the end of a named section. If Montage reference is NULL, it will do that to all active montages.
```

<a id="sym-1282255"></a>

## UAnimInstance::Montage_SetNextSection

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 679 · prototype

```
void UAnimInstance::Montage_SetNextSection(FName SectionNameToChange,FName NextSection,const UAnimMontage * Montage=NULL)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313645)

Комментарий исходника

```
Relink new next section AFTER SectionNameToChange in run-time
You can link section order the way you like in editor, but in run-time if you'd like to change it dynamically, 
use this function to relink the next section
For example, you can have Start->Loop->Loop->Loop.... but when you want it to end, you can relink
next section of Loop to be End to finish the montage, in which case, it stops looping by Loop->End. 

@param SectionNameToChange : This should be the name of the Montage Section after which you want to insert a new next section
@param NextSection	: new next section
```

<a id="sym-1282256"></a>

## UAnimInstance::Montage_SetPlayRate

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 683 · prototype

```
void UAnimInstance::Montage_SetPlayRate(const UAnimMontage * Montage,float NewPlayRate=1.f)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313646)

Комментарий исходника

```
Change AnimMontage play rate. NewPlayRate = 1.0 is the default playback rate.
```

<a id="sym-1282257"></a>

## UAnimInstance::Montage_IsActive

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 687 · prototype

```
bool UAnimInstance::Montage_IsActive(const UAnimMontage * Montage) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313647)

Комментарий исходника

```
Returns true if the animation montage is active. If the Montage reference is NULL, it will return true if any Montage is active.
```

<a id="sym-1282258"></a>

## UAnimInstance::Montage_IsPlaying

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 692 · prototype

```
bool UAnimInstance::Montage_IsPlaying(const UAnimMontage * Montage) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313648)

Комментарий исходника

```
Returns true if the animation montage is currently active and playing. 
If reference is NULL, it will return true is ANY montage is currently active and playing.
```

<a id="sym-1282259"></a>

## UAnimInstance::Montage_GetCurrentSection

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 696 · prototype

```
FName UAnimInstance::Montage_GetCurrentSection(const UAnimMontage * Montage=NULL) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313649)

Комментарий исходника

```
Returns the name of the current animation montage section.
```

<a id="sym-1282260"></a>

## UAnimInstance::Montage_GetPosition

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 700 · prototype

```
float UAnimInstance::Montage_GetPosition(const UAnimMontage * Montage) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313659)

Комментарий исходника

```
Get Current Montage Position
```

<a id="sym-1282261"></a>

## UAnimInstance::Montage_SetPosition

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 704 · prototype

```
void UAnimInstance::Montage_SetPosition(const UAnimMontage * Montage,float NewPosition)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313658)

Комментарий исходника

```
Set position.
```

<a id="sym-1282262"></a>

## UAnimInstance::Montage_GetIsStopped

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 708 · prototype

```
bool UAnimInstance::Montage_GetIsStopped(const UAnimMontage * Montage) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313660)

Комментарий исходника

```
return true if Montage is not currently active. (not valid or blending out)
```

<a id="sym-1282263"></a>

## UAnimInstance::Montage_GetBlendTime

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 713 · prototype

```
float UAnimInstance::Montage_GetBlendTime(const UAnimMontage * Montage) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313661)

Комментарий исходника

```
Get the current blend time of the Montage.
If Montage reference is NULL, it will return the current blend time on the first active Montage found.
```

<a id="sym-1282264"></a>

## UAnimInstance::Montage_GetPlayRate

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 719 · prototype

```
float UAnimInstance::Montage_GetPlayRate(const UAnimMontage * Montage) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313662)

Комментарий исходника

```
Get PlayRate for Montage. This does not account for RateScale, so it may not reflect the actual play rate seen in game (see Montage_GetEffectivePlayRate).
If Montage reference is NULL, PlayRate for any Active Montage will be returned.
If Montage is not playing, 0 is returned.
```

<a id="sym-1282265"></a>

## UAnimInstance::Montage_GetEffectivePlayRate

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 725 · prototype

```
float UAnimInstance::Montage_GetEffectivePlayRate(const UAnimMontage * Montage) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313663)

Комментарий исходника

```
Get scaled PlayRate for Montage. This accounts for RateScale, so it will reflect the actual play rate seen in game.
If Montage reference is NULL, scaled PlayRate for any Active Montage will be returned.
If Montage is not playing, 0 is returned.
```

<a id="sym-1282266"></a>

## UAnimInstance::DynamicMontage_IsPlayingFrom

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 729 · prototype

```
bool UAnimInstance::DynamicMontage_IsPlayingFrom(const UAnimSequenceBase * Animation) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313664)

Комментарий исходника

```
Returns true if there is an animation montage is currently active and playing that was created from the provided animation.
```

<a id="sym-1282267"></a>

## UAnimInstance::MontageSync_Follow

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 740 · prototype

```
void UAnimInstance::MontageSync_Follow(const UAnimMontage * MontageFollower,const UAnimInstance * OtherAnimInstance,const UAnimMontage * MontageLeader)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313665)

Комментарий исходника

```
Synchronize a montage to another anim instance's montage. Both montages must be playing already
@param MontageFollower : The montage that will follow the leader in OtherAnimInstance
@param OtherAnimInstance	: The other anim instance we want to synchronize to. Can be set to self
@param MontageLeader	: The montage we want to follow in the other anim instance
```

<a id="sym-1282268"></a>

## UAnimInstance::MontageSync_StopFollowing

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 745 · prototype

```
void UAnimInstance::MontageSync_StopFollowing(const UAnimMontage * MontageFollower)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313666)

Комментарий исходника

```
Stop following the montage's leader in this anim instance
@param MontageFollower : The montage we want to stop synchronizing
```

<a id="sym-1282269"></a>

## UAnimInstance::IsAnyMontagePlaying

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 749 · prototype

```
bool UAnimInstance::IsAnyMontagePlaying() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313668)

Комментарий исходника

```
Returns true if any montage is playing currently. Doesn't mean it's active though, it could be blending out.
```

<a id="sym-1282270"></a>

## UAnimInstance::GetCurrentActiveMontage

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 754 · prototype

```
UAnimMontage * UAnimInstance::GetCurrentActiveMontage() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313669)

Комментарий исходника

```
Get a current Active Montage in this AnimInstance. 
Note that there might be multiple Active at the same time. This will only return the first active one it finds. *
```

<a id="sym-1282271"></a>

## UAnimInstance::Montage_SetEndDelegate

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 784 · prototype

```
void UAnimInstance::Montage_SetEndDelegate(FOnMontageEnded & InOnMontageEnded,UAnimMontage * Montage=NULL)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313650)

<a id="sym-1282272"></a>

## UAnimInstance::Montage_GetEndedDelegate

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 788 · prototype

```
FOnMontageEnded * UAnimInstance::Montage_GetEndedDelegate(UAnimMontage * Montage=nullptr)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313653)

Комментарий исходника

```
Get pointer to Ended delegate for Montage.
If Montage reference is NULL, it will pick the first active montage found.
```

<a id="sym-1282273"></a>

## UAnimInstance::Montage_SetBlendingOutDelegate

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 790 · prototype

```
void UAnimInstance::Montage_SetBlendingOutDelegate(FOnMontageBlendingOutStarted & InOnMontageBlendingOut,UAnimMontage * Montage=NULL)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313651)

<a id="sym-1282274"></a>

## UAnimInstance::Montage_SetBlendedInDelegate

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 792 · prototype

```
void UAnimInstance::Montage_SetBlendedInDelegate(FOnMontageBlendedInEnded & InOnMontageBlendingIn,UAnimMontage * Montage=nullptr)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313652)

<a id="sym-1282275"></a>

## UAnimInstance::Montage_GetBlendingOutDelegate

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 796 · prototype

```
FOnMontageBlendingOutStarted * UAnimInstance::Montage_GetBlendingOutDelegate(UAnimMontage * Montage=NULL)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313654)

Комментарий исходника

```
Get pointer to BlendingOutStarted delegate for Montage.
If Montage reference is NULL, it will pick the first active montage found.
```

<a id="sym-1282276"></a>

## UAnimInstance::Montage_GetComputeFrameDeltaTimeDelegate

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 800 · prototype

```
UAnimInstance::Montage_GetComputeFrameDeltaTimeDelegate(const UAnimMontage * Montage=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1282277"></a>

## UAnimInstance::Montage_SetSectionChangedDelegate

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 802 · prototype

```
void UAnimInstance::Montage_SetSectionChangedDelegate(FOnMontageSectionChanged & InOnMontageSectionChanged,UAnimMontage * Montage=NULL)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313656)

<a id="sym-1282278"></a>

## UAnimInstance::Montage_GetSectionChangedDelegate

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 806 · prototype

```
FOnMontageSectionChanged * UAnimInstance::Montage_GetSectionChangedDelegate(UAnimMontage * Montage=NULL)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313657)

Комментарий исходника

```
Get pointer to SectionChanged delegate for Montage.
If Montage reference is NULL, it will pick the first active montage found.
```

<a id="sym-1282279"></a>

## UAnimInstance::Montage_GetNextSectionID

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 809 · prototype

```
int32 UAnimInstance::Montage_GetNextSectionID(const UAnimMontage * Montage,int32 const & CurrentSectionID) const
```

Комментарий исходника

```
Get next sectionID for given section ID
```

<a id="sym-1282280"></a>

## UAnimInstance::GetActiveMontageInstance

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 813 · prototype

```
FAnimMontageInstance * UAnimInstance::GetActiveMontageInstance() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313670)

Комментарий исходника

```
Get Currently active montage instance.
Note that there might be multiple Active at the same time. This will only return the first active one it finds. *
```

<a id="sym-1282281"></a>

## UAnimInstance::GetActiveInstanceForMontage

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 816 · prototype

```
FAnimMontageInstance * UAnimInstance::GetActiveInstanceForMontage(const UAnimMontage * Montage) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313709)

Комментарий исходника

```
Get Active FAnimMontageInstance for given Montage asset. Will return NULL if Montage is not currently Active.
```

<a id="sym-1282282"></a>

## UAnimInstance::GetInstanceForMontage

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 819 · prototype

```
FAnimMontageInstance * UAnimInstance::GetInstanceForMontage(const UAnimMontage * Montage) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313710)

Комментарий исходника

```
Get FAnimMontageInstance for given Montage asset (even when blending out). Will return NULL if Montage is not currently playing.
```

<a id="sym-1282283"></a>

## UAnimInstance::GetMontageInstanceForID

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 822 · prototype

```
FAnimMontageInstance * UAnimInstance::GetMontageInstanceForID(int32 MontageInstanceID)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313711)

Комментарий исходника

```
Get the FAnimMontageInstance currently running that matches this ID.  Will return NULL if no instance is found.
```

<a id="sym-1282284"></a>

## UAnimInstance::StopAllMontages

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 825 · prototype

```
void UAnimInstance::StopAllMontages(float BlendOut)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313671)

Комментарий исходника

```
Stop all montages that are active *
```

<a id="sym-1282285"></a>

## UAnimInstance::OnMontageInstanceStopped

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 832 · prototype

```
void UAnimInstance::OnMontageInstanceStopped(FAnimMontageInstance & StoppedMontageInstance)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313673)

<a id="sym-1282286"></a>

## UAnimInstance::ClearMontageInstanceReferences

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 833 · prototype

```
void UAnimInstance::ClearMontageInstanceReferences(FAnimMontageInstance & InMontageInstance)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313674)

<a id="sym-1282287"></a>

## UAnimInstance::GetSubInputNode

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 836 · function

```
FAnimNode_LinkedInputPose * UAnimInstance::GetSubInputNode(FName InSubInput=NAME_None,FName InGraph=NAME_None)
```

Возвращает результат GetLinkedInputPoseNode с аргументами InSubInput, InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 836–836

```
836 Возвращает GetLinkedInputPoseNode(InSubInput, InGraph)
```

<a id="sym-1282288"></a>

## UAnimInstance::GetLinkedInputPoseNode

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 843 · prototype

```
FAnimNode_LinkedInputPose * UAnimInstance::GetLinkedInputPoseNode(FName InSubInput=NAME_None,FName InGraph=NAME_None)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313675)

Комментарий исходника

```
Get a linked input pose node by name, given a named graph.
@param	InSubInput	The name of the linked input pose. If this is NAME_None, then we assume that the desired input is FAnimNode_LinkedInputPose::DefaultInputPoseName.
@param	InGraph		The name of the graph in which to find the linked input. If this is NAME_None, then we assume that the desired graph is "AnimGraph", the default.
```

<a id="sym-1282289"></a>

## UAnimInstance::GetSubInstanceByTag

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 846 · function

```
UAnimInstance * UAnimInstance::GetSubInstanceByTag(FName InTag) const
```

Возвращает результат GetLinkedAnimGraphInstanceByTag с аргументами InTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 846–846

```
846 Возвращает GetLinkedAnimGraphInstanceByTag(InTag)
```

<a id="sym-1282290"></a>

## UAnimInstance::GetLinkedAnimGraphInstanceByTag

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 850 · prototype

```
UAnimInstance * UAnimInstance::GetLinkedAnimGraphInstanceByTag(FName InTag) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313676)

Комментарий исходника

```
Runs through all nodes, attempting to find the first linked instance by name/tag
```

<a id="sym-1282291"></a>

## UAnimInstance::GetSubInstancesByTag

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 853 · prototype

```
void UAnimInstance::GetSubInstancesByTag(FName InTag,TArray<UAnimInstance * > & OutSubInstances) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1282292"></a>

## UAnimInstance::GetLinkedAnimGraphInstancesByTag

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 858 · prototype

```
void UAnimInstance::GetLinkedAnimGraphInstancesByTag(FName InTag,TArray<UAnimInstance * > & OutLinkedInstances) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313677)

Комментарий исходника

```
Runs through all nodes, attempting to find all linked instances that match the name/tag
```

<a id="sym-1282293"></a>

## UAnimInstance::SetSubInstanceClassByTag

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 861 · function

```
void UAnimInstance::SetSubInstanceClassByTag(FName InTag,TSubclassOf<UAnimInstance> InClass)
```

Передаёт управление LinkAnimGraphByTag с аргументами InTag, InClass. Сам вызов записан как отдельная инструкция.

AST · строки 861–861

```
861 Вызывает LinkAnimGraphByTag(InTag, InClass)
```

<a id="sym-1282294"></a>

## UAnimInstance::LinkAnimGraphByTag

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 865 · prototype

```
void UAnimInstance::LinkAnimGraphByTag(FName InTag,TSubclassOf<UAnimInstance> InClass)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313678)

Комментарий исходника

```
Runs through all nodes, attempting to find a linked instance by name/tag, then sets the class of each node if the tag matches
```

<a id="sym-1282295"></a>

## UAnimInstance::SetLayerOverlay

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 868 · function

```
void UAnimInstance::SetLayerOverlay(TSubclassOf<UAnimInstance> InClass)
```

Передаёт управление LinkAnimClassLayers с аргументами InClass. Сам вызов записан как отдельная инструкция.

AST · строки 868–868

```
868 Вызывает LinkAnimClassLayers(InClass)
```

<a id="sym-1282296"></a>

## UAnimInstance::LinkAnimClassLayers

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 877 · prototype

```
void UAnimInstance::LinkAnimClassLayers(TSubclassOf<UAnimInstance> InClass)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313684)

Комментарий исходника

```
Runs through all layer nodes, attempting to find layer nodes that are implemented by the specified class, then sets up a linked instance of the class for each.
Allocates one linked instance to run each of the groups specified in the class, so state is shared. If a layer is not grouped (ie. NAME_None), then state is not shared
and a separate linked instance is allocated for each layer node.
If InClass is null, then all layers are reset to their defaults.
```

<a id="sym-1282297"></a>

## UAnimInstance::ClearLayerOverlay

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 880 · function

```
void UAnimInstance::ClearLayerOverlay(TSubclassOf<UAnimInstance> InClass)
```

Передаёт управление UnlinkAnimClassLayers с аргументами InClass. Сам вызов записан как отдельная инструкция.

AST · строки 880–880

```
880 Вызывает UnlinkAnimClassLayers(InClass)
```

<a id="sym-1282298"></a>

## UAnimInstance::UnlinkAnimClassLayers

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 888 · prototype

```
void UAnimInstance::UnlinkAnimClassLayers(TSubclassOf<UAnimInstance> InClass)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313686)

Комментарий исходника

```
Runs through all layer nodes, attempting to find layer nodes that are currently running the specified class, then resets each to its default value.
State sharing rules are as with SetLayerOverlay.
If InClass is null, does nothing.
```

<a id="sym-1282299"></a>

## UAnimInstance::GetLayerSubInstanceByGroup

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 891 · function

```
UAnimInstance * UAnimInstance::GetLayerSubInstanceByGroup(FName InGroup) const
```

Возвращает результат GetLinkedAnimLayerInstanceByGroup с аргументами InGroup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 891–891

```
891 Возвращает GetLinkedAnimLayerInstanceByGroup(InGroup)
```

<a id="sym-1282300"></a>

## UAnimInstance::GetLinkedAnimLayerInstanceByGroup

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 895 · prototype

```
UAnimInstance * UAnimInstance::GetLinkedAnimLayerInstanceByGroup(FName InGroup) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313705)

Комментарий исходника

```
Gets the layer linked instance corresponding to the specified group
```

<a id="sym-1282301"></a>

## UAnimInstance::GetLinkedAnimLayerInstancesByGroup

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 899 · prototype

```
void UAnimInstance::GetLinkedAnimLayerInstancesByGroup(FName InGroup,TArray<UAnimInstance * > & OutLinkedInstances) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313706)

Комментарий исходника

```
Runs through all nodes, attempting to find all distinct layer linked instances in the group
```

<a id="sym-1282302"></a>

## UAnimInstance::GetLinkedAnimLayerInstanceByGroupAndClass

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 903 · prototype

```
UAnimInstance * UAnimInstance::GetLinkedAnimLayerInstanceByGroupAndClass(FName InGroup,TSubclassOf<UAnimInstance> InClass) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313707)

Комментарий исходника

```
Gets layer linked instance that matches group and class
```

<a id="sym-1282303"></a>

## UAnimInstance::GetLayerSubInstanceByClass

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 906 · function

```
UAnimInstance * UAnimInstance::GetLayerSubInstanceByClass(TSubclassOf<UAnimInstance> InClass) const
```

Возвращает результат GetLinkedAnimLayerInstanceByClass с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 906–906

```
906 Возвращает GetLinkedAnimLayerInstanceByClass(InClass)
```

<a id="sym-1282304"></a>

## UAnimInstance::GetLinkedAnimLayerInstanceByClass

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 910 · prototype

```
UAnimInstance * UAnimInstance::GetLinkedAnimLayerInstanceByClass(TSubclassOf<UAnimInstance> InClass,bool bCheckForChildClass=false) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313708)

Комментарий исходника

```
Gets the first layer linked instance corresponding to the specified class, optionally if bCheckForChildClass is true, it will check IsChildOf on InClass.
```

<a id="sym-1282305"></a>

## UAnimInstance::InitializeGroupedLayers

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 913 · prototype

```
void UAnimInstance::InitializeGroupedLayers(bool bInDeferSubGraphInitialization)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313688)

Комментарий исходника

```
Sets up initial layer groupings
```

<a id="sym-1282306"></a>

## UAnimInstance::AddExternalNotifyHandler

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 916 · prototype

```
void UAnimInstance::AddExternalNotifyHandler(UObject * ExternalHandlerObject,FName NotifyEventName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313690)

Комментарий исходника

```
Allows other UObjects to bind custom event notifies similarly to the AnimBP
```

<a id="sym-1282307"></a>

## UAnimInstance::RemoveExternalNotifyHandler

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 918 · prototype

```
void UAnimInstance::RemoveExternalNotifyHandler(UObject * ExternalHandlerObject,FName NotifyEventName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313691)

Комментарий исходника

```
Other UObjects should call this to remove themselves from the callbacks
```

<a id="sym-1282308"></a>

## UAnimInstance::FindSubsystem

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 922 · prototype

```
FAnimSubsystemInstance * UAnimInstance::FindSubsystem(UScriptStruct * InSubsystemType)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313692)

Комментарий исходника

```
Find a subsystem's instance-resident data. If no subsystem of the type exists this will return nullptr.
@param	InSubsystemType	The subsystem's type
```

<a id="sym-1282309"></a>

## UAnimInstance::FindSubsystem

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 926 · function

```
SubsystemType * UAnimInstance::FindSubsystem()
```

AST · строки 926–930

```
928 Объявляет — FAnimSubsystemInstance* Subsystem = FindSubsystem(SubsystemType::StaticStruct());
929 Возвращает static_cast<SubsystemType*>(Subsystem)
```

<a id="sym-1282310"></a>

## UAnimInstance::GetSubsystem

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 934 · function

```
SubsystemType & UAnimInstance::GetSubsystem()
```

Границы Ctags · строки 934–939

```
936 Объявляет — FAnimSubsystemInstance* Subsystem = FindSubsystem(SubsystemType::StaticStruct());
937 Вызывает check(Subsystem)
938 Возвращает static_cast<SubsystemType&>(*Subsystem)
```

<a id="sym-1282311"></a>

## UAnimInstance::AnimDrawDebugOnScreenMessage

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 944 · prototype

```
void UAnimInstance::AnimDrawDebugOnScreenMessage(const FString & DebugMessage,const FColor & Color,const FVector2D & TextScale=FVector2D::UnitVector,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313694)

<a id="sym-1282312"></a>

## UAnimInstance::AnimDrawDebugInWorldMessage

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 945 · prototype

```
void UAnimInstance::AnimDrawDebugInWorldMessage(const FString & DebugMessage,const FVector & TextLocation,const FColor & Color,float TextScale)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313695)

<a id="sym-1282313"></a>

## UAnimInstance::AnimDrawDebugLine

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 946 · prototype

```
void UAnimInstance::AnimDrawDebugLine(const FVector & StartLoc,const FVector & EndLoc,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313696)

<a id="sym-1282314"></a>

## UAnimInstance::AnimDrawDebugDirectionalArrow

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 947 · prototype

```
void UAnimInstance::AnimDrawDebugDirectionalArrow(const FVector & LineStart,const FVector & LineEnd,float ArrowSize,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313697)

<a id="sym-1282315"></a>

## UAnimInstance::AnimDrawDebugSphere

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 948 · prototype

```
void UAnimInstance::AnimDrawDebugSphere(const FVector & Center,float Radius,int32 Segments,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313698)

<a id="sym-1282316"></a>

## UAnimInstance::AnimDrawDebugCoordinateSystem

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 949 · prototype

```
void UAnimInstance::AnimDrawDebugCoordinateSystem(FVector const & AxisLoc,FRotator const & AxisRot,float Scale=1.f,bool bPersistentLines=false,float LifeTime=-1.f,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313699)

<a id="sym-1282317"></a>

## UAnimInstance::AnimDrawDebugPlane

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 950 · prototype

```
void UAnimInstance::AnimDrawDebugPlane(const FTransform & BaseTransform,float Radii,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313700)

<a id="sym-1282318"></a>

## UAnimInstance::AnimDrawDebugPoint

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 951 · prototype

```
void UAnimInstance::AnimDrawDebugPoint(const FVector & Loc,float Size,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313701)

<a id="sym-1282319"></a>

## UAnimInstance::AnimDrawDebugCircle

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 952 · prototype

```
void UAnimInstance::AnimDrawDebugCircle(const FVector & Center,float Radius,int32 Segments,const FColor & Color,const FVector & UpVector=FVector::UpVector,bool bPersistentLines=false,float LifeTime=-1.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313702)

<a id="sym-1282320"></a>

## UAnimInstance::AnimDrawDebugCone

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 953 · prototype

```
void UAnimInstance::AnimDrawDebugCone(const FVector & Center,float Radius,const FVector & Direction,float AngleWidth,float AngleHeight,int32 Segments,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313703)

<a id="sym-1282321"></a>

## UAnimInstance::AnimDrawDebugCapsule

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 954 · prototype

```
void UAnimInstance::AnimDrawDebugCapsule(const FVector & Center,float HalfHeight,float Radius,const FRotator & Rotation,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,float Thickness=0.f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313704)

<a id="sym-1282322"></a>

## UAnimInstance::PerformLinkedLayerOverlayOperation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 971 · prototype

```
void UAnimInstance::PerformLinkedLayerOverlayOperation(TSubclassOf<UAnimInstance> InClass,TFunctionRef<UClass * (UClass *,FAnimNode_LinkedAnimLayer *)> InClassSelectorFunction,bool bInDeferSubGraphInitialization=false)
```

Комментарий исходника

```
Helper function to perform layer overlay actions (set, clear)
```

<a id="sym-1282323"></a>

## UAnimInstance::StopAllMontagesByGroupName

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 982 · prototype

```
void UAnimInstance::StopAllMontagesByGroupName(FName InGroupName,const FMontageBlendSettings & BlendOutSettings)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313672)

Комментарий исходника

```
Stop all active montages belonging to 'InGroupName'
```

<a id="sym-1282324"></a>

## UAnimInstance::Montage_UpdateWeight

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 985 · prototype

```
void UAnimInstance::Montage_UpdateWeight(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313604)

Комментарий исходника

```
Update weight of montages  *
```

<a id="sym-1282325"></a>

## UAnimInstance::Montage_Advance

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 987 · prototype

```
void UAnimInstance::Montage_Advance(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313605)

Комментарий исходника

```
Advance montages *
```

<a id="sym-1282326"></a>

## UAnimInstance::Montage_StopInternal

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 989 · prototype

```
void UAnimInstance::Montage_StopInternal(TFunctionRef<FMontageBlendSettings (const FAnimMontageInstance *)> AlphaBlendSelectorFunction,const UAnimMontage * Montage=nullptr)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313633)

<a id="sym-1282327"></a>

## UAnimInstance::Montage_PlayInternal

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 990 · prototype

```
float UAnimInstance::Montage_PlayInternal(UAnimMontage * MontageToPlay,const FMontageBlendSettings & BlendInSettings,float InPlayRate=1.f,EMontagePlayReturnType ReturnValueType=EMontagePlayReturnType::MontageLength,float InTimeToStartMontageAt=0.f,bool bStopAllMontages=true)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313629)

<a id="sym-1282328"></a>

## UAnimInstance::ConditionalFlushCompletedMontages

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 996 · prototype

```
void UAnimInstance::ConditionalFlushCompletedMontages()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313609)

Комментарий исходника

```
Flush completed montages when animation tick is paused. 
This can be used to prevent montages from infinitely stacking up when not ticking.
```

<a id="sym-1282329"></a>

## UAnimInstance::RequestMontageInertialization

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 999 · prototype

```
void UAnimInstance::RequestMontageInertialization(const UAnimMontage * Montage,float Duration,const UBlendProfile * BlendProfile=nullptr)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313611)

Комментарий исходника

```
Builds an inertialization request from the montage's group, provided duration and optional blend profile
```

<a id="sym-1282330"></a>

## UAnimInstance::RequestMontageInertialization

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1002 · prototype

```
void UAnimInstance::RequestMontageInertialization(const UAnimMontage * Montage,const FInertializationRequest & Request)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313610)

Комментарий исходника

```
Makes an inertialization request from the montage's group.
```

<a id="sym-1282331"></a>

## UAnimInstance::RequestSlotGroupInertialization

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1006 · prototype

```
void UAnimInstance::RequestSlotGroupInertialization(FName InSlotGroupName,float Duration,const UBlendProfile * BlendProfile=nullptr)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313606)

Комментарий исходника

```
Requests an inertial blend during the next anim graph update. Requires your anim graph to have a slot node belonging to the specified group name
```

<a id="sym-1282332"></a>

## UAnimInstance::GetActiveInertializationRequests

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1009 · prototype

```
const TMap<FName,FInertializationRequest> & UAnimInstance::GetActiveInertializationRequests() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313607)

Комментарий исходника

```
Returns active inertialization requests on the anim instance (does not forward the call to the proxy), used for legacy montage support in UAF
```

<a id="sym-1282333"></a>

## UAnimInstance::ClearActiveInertializationRequests

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1012 · prototype

```
void UAnimInstance::ClearActiveInertializationRequests()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313608)

Комментарий исходника

```
Clears all active inertialization requests on the anim instance (does not forward the call to the proxy), used for legacy montage support in UAF
```

<a id="sym-1282334"></a>

## UAnimInstance::QueueMontageBlendingOutEvent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1015 · prototype

```
void UAnimInstance::QueueMontageBlendingOutEvent(const FQueuedMontageBlendingOutEvent & MontageBlendingOutEvent)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313612)

Комментарий исходника

```
Queue a Montage BlendingOut Event to be triggered.
```

<a id="sym-1282335"></a>

## UAnimInstance::QueueMontageBlendedInEvent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1018 · prototype

```
void UAnimInstance::QueueMontageBlendedInEvent(const FQueuedMontageBlendedInEvent & MontageBlendedInEvent)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313613)

Комментарий исходника

```
Queue a Montage BlendedIn Event to be triggered.
```

<a id="sym-1282336"></a>

## UAnimInstance::QueueMontageEndedEvent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1021 · prototype

```
void UAnimInstance::QueueMontageEndedEvent(const FQueuedMontageEndedEvent & MontageEndedEvent)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313616)

Комментарий исходника

```
Queue a Montage Ended Event to be triggered.
```

<a id="sym-1282337"></a>

## UAnimInstance::QueueMontageSectionChangedEvent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1024 · prototype

```
void UAnimInstance::QueueMontageSectionChangedEvent(const FQueuedMontageSectionChangedEvent & MontageSectionChangedEvent)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313617)

Комментарий исходника

```
Queue a Montage Section Changed Event to be triggered.
```

<a id="sym-1282338"></a>

## UAnimInstance::TriggerQueuedMontageEvents

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1028 · prototype

```
void UAnimInstance::TriggerQueuedMontageEvents()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313620)

Комментарий исходника

```
Trigger queued Montage events.
```

<a id="sym-1282339"></a>

## UAnimInstance::TriggerMontageBlendingOutEvent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1043 · prototype

```
void UAnimInstance::TriggerMontageBlendingOutEvent(const FQueuedMontageBlendingOutEvent & MontageBlendingOutEvent)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313614)

Комментарий исходника

```
Trigger a Montage BlendingOut event
```

<a id="sym-1282340"></a>

## UAnimInstance::TriggerMontageBlendedInEvent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1046 · prototype

```
void UAnimInstance::TriggerMontageBlendedInEvent(const FQueuedMontageBlendedInEvent & MontageBlendedInEvent)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313615)

Комментарий исходника

```
Trigger a Montage BlendingIn event
```

<a id="sym-1282341"></a>

## UAnimInstance::TriggerMontageEndedEvent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1049 · prototype

```
void UAnimInstance::TriggerMontageEndedEvent(const FQueuedMontageEndedEvent & MontageEndedEvent)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313618)

Комментарий исходника

```
Trigger a Montage Ended event
```

<a id="sym-1282342"></a>

## UAnimInstance::TriggerMontageSectionChangedEvent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1052 · prototype

```
void UAnimInstance::TriggerMontageSectionChangedEvent(const FQueuedMontageSectionChangedEvent & MontageSectionChangedEvent)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313619)

Комментарий исходника

```
Trigger a Montage Ended event
```

<a id="sym-1282343"></a>

## UAnimInstance::IsPostUpdatingAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1058 · function

```
bool UAnimInstance::IsPostUpdatingAnimation() const
```

AST · строки 1058–1058

```
1058 Возвращает static_cast<bool>(bPostUpdatingAnimation)
```

<a id="sym-1282344"></a>

## UAnimInstance::IsUpdatingAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1061 · function

```
bool UAnimInstance::IsUpdatingAnimation() const
```

AST · строки 1061–1061

```
1061 Возвращает static_cast<bool>(bUpdatingAnimation)
```

<a id="sym-1282345"></a>

## UAnimInstance::SetRootMotionMode

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1066 · prototype

```
void UAnimInstance::SetRootMotionMode(TEnumAsByte<ERootMotionMode::Type> Value)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313602)

Комментарий исходника

```
Set RootMotionMode
```

<a id="sym-1282346"></a>

## UAnimInstance::GetInstanceAssetPlayerLength

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1092 · prototype

```
float UAnimInstance::GetInstanceAssetPlayerLength(int32 AssetPlayerIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313726)

Комментарий исходника

```
Gets the length in seconds of the asset referenced in an asset player node
```

<a id="sym-1282347"></a>

## UAnimInstance::GetInstanceAssetPlayerTime

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1096 · prototype

```
float UAnimInstance::GetInstanceAssetPlayerTime(int32 AssetPlayerIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313727)

Комментарий исходника

```
Get the current accumulated time in seconds for an asset player node
```

<a id="sym-1282348"></a>

## UAnimInstance::GetInstanceAssetPlayerTimeFraction

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1100 · prototype

```
float UAnimInstance::GetInstanceAssetPlayerTimeFraction(int32 AssetPlayerIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313728)

Комментарий исходника

```
Get the current accumulated time as a fraction for an asset player node
```

<a id="sym-1282349"></a>

## UAnimInstance::GetInstanceAssetPlayerTimeFromEnd

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1104 · prototype

```
float UAnimInstance::GetInstanceAssetPlayerTimeFromEnd(int32 AssetPlayerIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313730)

Комментарий исходника

```
Get the time in seconds from the end of an animation in an asset player node
```

<a id="sym-1282350"></a>

## UAnimInstance::GetInstanceAssetPlayerTimeFromEndFraction

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1108 · prototype

```
float UAnimInstance::GetInstanceAssetPlayerTimeFromEndFraction(int32 AssetPlayerIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313729)

Комментарий исходника

```
Get the time as a fraction of the asset length of an animation in an asset player node
```

<a id="sym-1282351"></a>

## UAnimInstance::GetInstanceMachineWeight

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1112 · prototype

```
float UAnimInstance::GetInstanceMachineWeight(int32 MachineIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313731)

Комментарий исходника

```
Get the blend weight of a specified state machine
```

<a id="sym-1282352"></a>

## UAnimInstance::GetInstanceStateWeight

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1116 · prototype

```
float UAnimInstance::GetInstanceStateWeight(int32 MachineIndex,int32 StateIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313732)

Комментарий исходника

```
Get the blend weight of a specified state
```

<a id="sym-1282353"></a>

## UAnimInstance::GetInstanceCurrentStateElapsedTime

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1120 · prototype

```
float UAnimInstance::GetInstanceCurrentStateElapsedTime(int32 MachineIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313733)

Комментарий исходника

```
Get the current elapsed time of a state within the specified state machine
```

<a id="sym-1282354"></a>

## UAnimInstance::GetInstanceTransitionCrossfadeDuration

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1124 · prototype

```
float UAnimInstance::GetInstanceTransitionCrossfadeDuration(int32 MachineIndex,int32 TransitionIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313734)

Комментарий исходника

```
Get the crossfade duration of a specified transition
```

<a id="sym-1282355"></a>

## UAnimInstance::GetInstanceTransitionTimeElapsed

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1128 · prototype

```
float UAnimInstance::GetInstanceTransitionTimeElapsed(int32 MachineIndex,int32 TransitionIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313735)

Комментарий исходника

```
Get the elapsed time in seconds of a specified transition
```

<a id="sym-1282356"></a>

## UAnimInstance::GetInstanceTransitionTimeElapsedFraction

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1132 · prototype

```
float UAnimInstance::GetInstanceTransitionTimeElapsedFraction(int32 MachineIndex,int32 TransitionIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313736)

Комментарий исходника

```
Get the elapsed time as a fraction of the crossfade duration of a specified transition
```

<a id="sym-1282357"></a>

## UAnimInstance::GetRelevantAnimTimeRemaining

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1136 · prototype

```
float UAnimInstance::GetRelevantAnimTimeRemaining(int32 MachineIndex,int32 StateIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313737)

Комментарий исходника

```
Get the time remaining in seconds for the most relevant animation in the source state
```

<a id="sym-1282358"></a>

## UAnimInstance::GetRelevantAnimTimeRemainingFraction

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1140 · prototype

```
float UAnimInstance::GetRelevantAnimTimeRemainingFraction(int32 MachineIndex,int32 StateIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313738)

Комментарий исходника

```
Get the time remaining as a fraction of the duration for the most relevant animation in the source state
```

<a id="sym-1282359"></a>

## UAnimInstance::GetRelevantAnimLength

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1144 · prototype

```
float UAnimInstance::GetRelevantAnimLength(int32 MachineIndex,int32 StateIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313739)

Комментарий исходника

```
Get the length in seconds of the most relevant animation in the source state
```

<a id="sym-1282360"></a>

## UAnimInstance::GetRelevantAnimTime

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1148 · prototype

```
float UAnimInstance::GetRelevantAnimTime(int32 MachineIndex,int32 StateIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313740)

Комментарий исходника

```
Get the current accumulated time in seconds for the most relevant animation in the source state
```

<a id="sym-1282361"></a>

## UAnimInstance::GetRelevantAnimTimeFraction

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1152 · prototype

```
float UAnimInstance::GetRelevantAnimTimeFraction(int32 MachineIndex,int32 StateIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313741)

Комментарий исходника

```
Get the current accumulated time as a fraction of the length of the most relevant animation in the source state
```

<a id="sym-1282362"></a>

## UAnimInstance::WasAnimNotifyStateActiveInAnyState

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1156 · prototype

```
bool UAnimInstance::WasAnimNotifyStateActiveInAnyState(TSubclassOf<UAnimNotifyState> AnimNotifyStateType)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313744)

Комментарий исходника

```
Get whether a particular notify state was active in any state machine last tick.
```

<a id="sym-1282363"></a>

## UAnimInstance::WasAnimNotifyStateActiveInStateMachine

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1160 · prototype

```
bool UAnimInstance::WasAnimNotifyStateActiveInStateMachine(int32 MachineIndex,TSubclassOf<UAnimNotifyState> AnimNotifyStateType)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313746)

Комментарий исходника

```
Get whether a particular notify state is active in a specific state machine last tick.
```

<a id="sym-1282364"></a>

## UAnimInstance::WasAnimNotifyStateActiveInSourceState

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1164 · prototype

```
bool UAnimInstance::WasAnimNotifyStateActiveInSourceState(int32 MachineIndex,int32 StateIndex,TSubclassOf<UAnimNotifyState> AnimNotifyStateType)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313748)

Комментарий исходника

```
Get whether a particular notify state is active in a specific state last tick.
```

<a id="sym-1282365"></a>

## UAnimInstance::WasAnimNotifyTriggeredInSourceState

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1168 · prototype

```
bool UAnimInstance::WasAnimNotifyTriggeredInSourceState(int32 MachineIndex,int32 StateIndex,TSubclassOf<UAnimNotify> AnimNotifyType)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313750)

Комментарий исходника

```
Get whether the most relevant animation was in a particular notify state last tick.
```

<a id="sym-1282366"></a>

## UAnimInstance::WasAnimNotifyNameTriggeredInSourceState

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1172 · prototype

```
bool UAnimInstance::WasAnimNotifyNameTriggeredInSourceState(int32 MachineIndex,int32 StateIndex,FName NotifyName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313752)

Комментарий исходника

```
Get whether the most relevant animation triggered the animation notify with the specified name last tick..
```

<a id="sym-1282367"></a>

## UAnimInstance::WasAnimNotifyTriggeredInStateMachine

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1176 · prototype

```
bool UAnimInstance::WasAnimNotifyTriggeredInStateMachine(int32 MachineIndex,TSubclassOf<UAnimNotify> AnimNotifyType)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313754)

Комментарий исходника

```
Get whether a particular notify type was active in a specific state machine last tick.
```

<a id="sym-1282368"></a>

## UAnimInstance::WasAnimNotifyNameTriggeredInStateMachine

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1180 · prototype

```
bool UAnimInstance::WasAnimNotifyNameTriggeredInStateMachine(int32 MachineIndex,FName NotifyName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313756)

Комментарий исходника

```
Get whether the given state machine triggered the animation notify with the specified name last tick.
```

<a id="sym-1282369"></a>

## UAnimInstance::WasAnimNotifyTriggeredInAnyState

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1184 · prototype

```
bool UAnimInstance::WasAnimNotifyTriggeredInAnyState(TSubclassOf<UAnimNotify> AnimNotifyType)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313758)

Комментарий исходника

```
Get whether an animation notify of a given type was triggered last tick.
```

<a id="sym-1282370"></a>

## UAnimInstance::WasAnimNotifyNameTriggeredInAnyState

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1188 · prototype

```
bool UAnimInstance::WasAnimNotifyNameTriggeredInAnyState(FName NotifyName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313760)

Комментарий исходника

```
Get whether the animation notify with the specified name triggered last tick.
```

<a id="sym-1282371"></a>

## UAnimInstance::GetStateMachineInstanceFromName

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1191 · prototype

```
const FAnimNode_StateMachine * UAnimInstance::GetStateMachineInstanceFromName(FName MachineName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313763)

Комментарий исходника

```
Gets the runtime instance of the specified state machine by Name
```

<a id="sym-1282372"></a>

## UAnimInstance::GetMachineDescription

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1194 · prototype

```
const FBakedAnimationStateMachine * UAnimInstance::GetMachineDescription(IAnimClassInterface * AnimBlueprintClass,FAnimNode_StateMachine * MachineInstance)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313769)

Комментарий исходника

```
Get the machine description for the specified instance. Does not rely on PRIVATE_MachineDescription being initialized
```

<a id="sym-1282373"></a>

## UAnimInstance::GetStateMachineIndexAndDescription

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1196 · prototype

```
void UAnimInstance::GetStateMachineIndexAndDescription(FName InMachineName,int32 & OutMachineIndex,const FBakedAnimationStateMachine ** OutMachineDescription)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313768)

<a id="sym-1282374"></a>

## UAnimInstance::GetSyncGroupIndexFromName

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1199 · prototype

```
int32 UAnimInstance::GetSyncGroupIndexFromName(FName SyncGroupName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313775)

Комментарий исходника

```
Returns the baked sync group index from the compile step
```

<a id="sym-1282375"></a>

## UAnimInstance::GetStateMachineIndex

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1202 · prototype

```
int32 UAnimInstance::GetStateMachineIndex(FName MachineName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313767)

Комментарий исходника

```
Gets the index of the state machine matching MachineName
```

<a id="sym-1282376"></a>

## UAnimInstance::GetStateMachineInstance

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1205 · prototype

```
const FAnimNode_StateMachine * UAnimInstance::GetStateMachineInstance(int32 MachineIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313762)

Комментарий исходника

```
Gets the runtime instance of the specified state machine
```

<a id="sym-1282377"></a>

## UAnimInstance::GetInstanceAssetPlayerIndex

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1211 · prototype

```
int32 UAnimInstance::GetInstanceAssetPlayerIndex(FName MachineName,FName StateName,FName InstanceName=NAME_None) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313770)

Комментарий исходника

```
Get the index of the specified instance asset player. Useful to pass to GetInstanceAssetPlayerLength (etc.).
Passing NAME_None to InstanceName will return the first (assumed only) player instance index found.
```

<a id="sym-1282378"></a>

## UAnimInstance::GetInstanceAssetPlayers

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1214 · prototype

```
TArray<const FAnimNode_AssetPlayerBase * > UAnimInstance::GetInstanceAssetPlayers(const FName & GraphName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313771)

Комментарий исходника

```
Returns all Animation Nodes of FAnimNode_AssetPlayerBase class within the specified (named) Animation Graph
```

<a id="sym-1282379"></a>

## UAnimInstance::GetMutableInstanceAssetPlayers

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1217 · prototype

```
TArray<FAnimNode_AssetPlayerBase * > UAnimInstance::GetMutableInstanceAssetPlayers(const FName & GraphName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313772)

Комментарий исходника

```
Returns all Animation Nodes of FAnimNode_AssetPlayerBase class within the specified (named) Animation Graph
```

<a id="sym-1282380"></a>

## UAnimInstance::GetInstanceRelevantAssetPlayers

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1220 · prototype

```
TArray<const FAnimNode_AssetPlayerRelevancyBase * > UAnimInstance::GetInstanceRelevantAssetPlayers(const FName & GraphName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313773)

Комментарий исходника

```
Returns all Animation Nodes implementing FAnimNode_AssetPlayerRelevancyBase within the specified (named) Animation Graph
```

<a id="sym-1282381"></a>

## UAnimInstance::GetMutableInstanceRelevantAssetPlayers

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1223 · prototype

```
TArray<FAnimNode_AssetPlayerRelevancyBase * > UAnimInstance::GetMutableInstanceRelevantAssetPlayers(const FName & GraphName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313774)

Комментарий исходника

```
Returns all Animation Nodes of FAnimNode_AssetPlayerRelevancyBase class within the specified (named) Animation Graph
```

<a id="sym-1282382"></a>

## UAnimInstance::GetStateMachineInstanceDesc

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1226 · prototype

```
const FBakedAnimationStateMachine * UAnimInstance::GetStateMachineInstanceDesc(FName MachineName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313764)

Комментарий исходника

```
Gets the runtime instance desc of the state machine specified by name
```

<a id="sym-1282383"></a>

## UAnimInstance::GetRelevantAssetPlayerInterfaceFromState

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1229 · prototype

```
const FAnimNode_AssetPlayerRelevancyBase * UAnimInstance::GetRelevantAssetPlayerInterfaceFromState(int32 MachineIndex,int32 StateIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313765)

Комментарий исходника

```
Gets the most relevant asset player in a specified state
```

<a id="sym-1282384"></a>

## UAnimInstance::GetBlendProfileByName

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1237 · prototype

```
const UBlendProfile * UAnimInstance::GetBlendProfileByName(FName InBlendProfileName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313766)

Комментарий исходника

```
Returns a blend profile by name from our current skeleton. Null if not found.
```

<a id="sym-1282385"></a>

## UAnimInstance::GetCurveValue

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1241 · prototype

```
float UAnimInstance::GetCurveValue(FName CurveName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313596)

Комментарий исходника

```
Returns the value of a named curve.
```

<a id="sym-1282386"></a>

## UAnimInstance::GetCurveValueWithDefault

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1251 · prototype

```
bool UAnimInstance::GetCurveValueWithDefault(FName CurveName,float DefaultValue,float & OutValue) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313598)

Комментарий исходника

```
Returns whether a named curve was found, its value, and a default value when it's not found.
@param	AnimInstance	The anim instance to find this curve value for.
@param	CurveName		The name of the curve.
@param	DefaultValue	Value to use when the curve is not found.
@param	OutValue		The curve's value.
```

<a id="sym-1282387"></a>

## UAnimInstance::GetActiveCurveNames

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1255 · prototype

```
void UAnimInstance::GetActiveCurveNames(EAnimCurveType CurveType,TArray<FName> & OutNames) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313599)

Комментарий исходника

```
This returns last up-to-date list of active curve names
```

<a id="sym-1282388"></a>

## UAnimInstance::GetAllCurveNames

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1259 · prototype

```
void UAnimInstance::GetAllCurveNames(TArray<FName> & OutNames) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313600)

Комментарий исходника

```
This returns all curve names. This is the same as calling GetActiveCurveNames with CurveType == AttributeCurve
```

<a id="sym-1282389"></a>

## UAnimInstance::GetCurveValue

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1262 · prototype

```
bool UAnimInstance::GetCurveValue(FName CurveName,float & OutValue) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313597)

Комментарий исходника

```
Returns value of named curved in OutValue, returns whether the curve was actually found or not.
```

<a id="sym-1282390"></a>

## UAnimInstance::OverrideCurveValue

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1265 · prototype

```
void UAnimInstance::OverrideCurveValue(FName CurveName,float Value)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313601)

Комментарий исходника

```
Overrides the value of a named curve. Will be reset next evaluation
```

<a id="sym-1282391"></a>

## UAnimInstance::GetCurrentStateName

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1269 · prototype

```
FName UAnimInstance::GetCurrentStateName(int32 MachineIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313603)

Комментарий исходника

```
Returns the name of a currently active state in a state machine.
```

<a id="sym-1282392"></a>

## UAnimInstance::SetMorphTarget

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1273 · prototype

```
void UAnimInstance::SetMorphTarget(FName MorphTargetName,float Value)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313714)

Комментарий исходника

```
Sets a morph target to a certain weight.
```

<a id="sym-1282393"></a>

## UAnimInstance::ClearMorphTargets

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1277 · prototype

```
void UAnimInstance::ClearMorphTargets()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313715)

Комментарий исходника

```
Clears the current morph targets.
```

<a id="sym-1282394"></a>

## UAnimInstance::CalculateDirection

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1281 · prototype

```
float UAnimInstance::CalculateDirection(const FVector & Velocity,const FRotator & BaseRotation) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313716)

<a id="sym-1282395"></a>

## UAnimInstance::LockAIResources

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1287 · prototype

```
void UAnimInstance::LockAIResources(bool bLockMovement,bool LockAILogic)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313718)

Комментарий исходника

```
locks indicated AI resources of animated pawn
DEPRECATED. Use LockAIResourcesWithAnimation instead
```

<a id="sym-1282396"></a>

## UAnimInstance::UnlockAIResources

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1292 · prototype

```
void UAnimInstance::UnlockAIResources(bool bUnlockMovement,bool UnlockAILogic)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313719)

Комментарий исходника

```
unlocks indicated AI resources of animated pawn. Will unlock only animation-locked resources.
DEPRECATED. Use UnlockAIResourcesWithAnimation instead
```

<a id="sym-1282397"></a>

## UAnimInstance::ResetSync

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1296 · prototype

```
void UAnimInstance::ResetSync()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313720)

<a id="sym-1282398"></a>

## UAnimInstance::GetTimeToClosestMarker

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1299 · prototype

```
bool UAnimInstance::GetTimeToClosestMarker(FName SyncGroup,FName MarkerName,float & OutMarkerTime) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313721)

<a id="sym-1282399"></a>

## UAnimInstance::HasMarkerBeenHitThisFrame

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1302 · prototype

```
bool UAnimInstance::HasMarkerBeenHitThisFrame(FName SyncGroup,FName MarkerName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313722)

<a id="sym-1282400"></a>

## UAnimInstance::IsSyncGroupBetweenMarkers

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1305 · prototype

```
bool UAnimInstance::IsSyncGroupBetweenMarkers(FName InSyncGroupName,FName PreviousMarker,FName NextMarker,bool bRespectMarkerOrder=true) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313723)

<a id="sym-1282401"></a>

## UAnimInstance::GetSyncGroupPosition

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1308 · prototype

```
FMarkerSyncAnimPosition UAnimInstance::GetSyncGroupPosition(FName InSyncGroupName) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313724)

<a id="sym-1282402"></a>

## UAnimInstance::RequestTransitionEvent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1312 · prototype

```
bool UAnimInstance::RequestTransitionEvent(const FName EventName,const double RequestTimeout,const ETransitionRequestQueueMode QueueMode,const ETransitionRequestOverwriteMode OverwriteMode)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313791)

Комментарий исходника

```
Attempts to queue a transition request, returns true if the request was successful
```

<a id="sym-1282403"></a>

## UAnimInstance::ClearTransitionEvents

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1316 · prototype

```
void UAnimInstance::ClearTransitionEvents(const FName EventName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313792)

Комментарий исходника

```
Removes all queued transition requests with the given event name
```

<a id="sym-1282404"></a>

## UAnimInstance::ClearAllTransitionEvents

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1320 · prototype

```
void UAnimInstance::ClearAllTransitionEvents()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313793)

Комментарий исходника

```
Removes all queued transition requests
```

<a id="sym-1282405"></a>

## UAnimInstance::QueryTransitionEvent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1324 · prototype

```
bool UAnimInstance::QueryTransitionEvent(int32 MachineIndex,int32 TransitionIndex,FName EventName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313794)

Комментарий исходника

```
Returns whether or not the given event transition request has been queued
```

<a id="sym-1282406"></a>

## UAnimInstance::QueryAndMarkTransitionEvent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1328 · prototype

```
bool UAnimInstance::QueryAndMarkTransitionEvent(int32 MachineIndex,int32 TransitionIndex,FName EventName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313795)

Комментарий исходника

```
Behaves like QueryTransitionEvent but additionally marks the event for consumption
```

<a id="sym-1282407"></a>

## UAnimInstance::Serialize

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1332 · prototype

```
void UAnimInstance::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313570)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1282408"></a>

## UAnimInstance::BeginDestroy

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1333 · prototype

```
void UAnimInstance::BeginDestroy()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313572)

<a id="sym-1282409"></a>

## UAnimInstance::PostInitProperties

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1334 · prototype

```
void UAnimInstance::PostInitProperties()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313573)

<a id="sym-1282410"></a>

## UAnimInstance::AddReferencedObjects

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1335 · prototype

```
void UAnimInstance::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313717)

<a id="sym-1282411"></a>

## UAnimInstance::PCV_ShouldWarnAboutNodesNotUsingFastPath

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1345 · function

```
bool UAnimInstance::PCV_ShouldWarnAboutNodesNotUsingFastPath() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1345–1345

```
1345 Возвращает false
```

<a id="sym-1282412"></a>

## UAnimInstance::PCV_ShouldNotifyAboutNodesNotUsingFastPath

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1346 · function

```
bool UAnimInstance::PCV_ShouldNotifyAboutNodesNotUsingFastPath() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1346–1346

```
1346 Возвращает false
```

<a id="sym-1282413"></a>

## UAnimInstance::ApplyAnimOverridesToCDO

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1349 · function

```
void UAnimInstance::ApplyAnimOverridesToCDO(FCompilerResultsLog & MessageLog)
```

AST · строки 1349–1349

```
1349 Пустое тело функции.
```

<a id="sym-1282414"></a>

## UAnimInstance::OnUROSkipTickAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1353 · function

```
void UAnimInstance::OnUROSkipTickAnimation()
```

AST · строки 1353–1353

```
1353 Пустое тело функции.
```

<a id="sym-1282415"></a>

## UAnimInstance::OnUROPreInterpolation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1356 · function

```
void UAnimInstance::OnUROPreInterpolation()
```

AST · строки 1356–1356

```
1356 Пустое тело функции.
```

<a id="sym-1282416"></a>

## UAnimInstance::OnUROPreInterpolation_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1362 · function

```
void UAnimInstance::OnUROPreInterpolation_AnyThread(FAnimationEvaluationContext & InOutContext)
```

AST · строки 1362–1362

```
1362 Пустое тело функции.
```

<a id="sym-1282417"></a>

## UAnimInstance::InitializeAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1400 · prototype

```
void UAnimInstance::InitializeAnimation(bool bInDeferRootNodeInitialization=false)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313520)

Комментарий исходника

```
Animation phase trigger
start with initialize
update happens in every tick. Can happen in parallel with others if conditions are right.
evaluate happens when condition is met - i.e. depending on your skeletalmeshcomponent update flag
post eval happens after evaluation is done
uninitialize happens when owner is unregistered
@param	bInDeferRootNodeInitialization	When set to true, defer init of the blend tree until the first Update() call
```

<a id="sym-1282418"></a>

## UAnimInstance::InitializeMontageOnly

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1402 · prototype

```
void UAnimInstance::InitializeMontageOnly()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313519)

<a id="sym-1282419"></a>

## UAnimInstance::PreUpdateLinkedInstances

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1405 · function

```
void UAnimInstance::PreUpdateLinkedInstances(float DeltaSeconds)
```

AST · строки 1405–1405

```
1405 Пустое тело функции.
```

<a id="sym-1282420"></a>

## UAnimInstance::UpdateAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1408 · prototype

```
void UAnimInstance::UpdateAnimation(float DeltaSeconds,bool bNeedsValidRootMotion,EUpdateAnimationFlag UpdateFlag=EUpdateAnimationFlag::Default)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313527)

Комментарий исходника

```
Update Animation code-paths, updates and advances animation state, returns whether or not the actual update should have been called immediately
```

<a id="sym-1282421"></a>

## UAnimInstance::ParallelUpdateAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1411 · prototype

```
void UAnimInstance::ParallelUpdateAnimation()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313534)

Комментарий исходника

```
Run update animation work on a worker thread
```

<a id="sym-1282422"></a>

## UAnimInstance::PostUpdateAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1414 · prototype

```
void UAnimInstance::PostUpdateAnimation()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313531)

Комментарий исходника

```
Called after updates are completed, dispatches notifies etc.
```

<a id="sym-1282423"></a>

## UAnimInstance::PreEvaluateAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1417 · prototype

```
void UAnimInstance::PreEvaluateAnimation()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313538)

Комментарий исходника

```
Called on the game thread pre-evaluation.
```

<a id="sym-1282424"></a>

## UAnimInstance::ParallelCanEvaluate

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1420 · prototype

```
bool UAnimInstance::ParallelCanEvaluate(const USkeletalMesh * InSkeletalMesh) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313539)

Комментарий исходника

```
Check whether evaluation can be performed on the supplied skeletal mesh. Can be called from worker threads.
```

<a id="sym-1282425"></a>

## UAnimInstance::ParallelEvaluateAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1423 · prototype

```
void UAnimInstance::ParallelEvaluateAnimation(bool bForceRefPose,const USkeletalMesh * InSkeletalMesh,FParallelEvaluationData & OutAnimationPoseData)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313541)

Комментарий исходника

```
Perform evaluation. Can be called from worker threads.
```

<a id="sym-1282426"></a>

## UAnimInstance::ParallelEvaluateAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1426 · prototype

```
void UAnimInstance::ParallelEvaluateAnimation(bool bForceRefPose,const USkeletalMesh * InSkeletalMesh,FBlendedHeapCurve & OutCurve,FCompactPose & OutPose)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313540)

<a id="sym-1282427"></a>

## UAnimInstance::PostEvaluateAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1429 · prototype

```
void UAnimInstance::PostEvaluateAnimation()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313542)

Комментарий исходника

```
Called post evaluation if an evaluation took place
```

<a id="sym-1282428"></a>

## UAnimInstance::FinalizeAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1431 · prototype

```
void UAnimInstance::FinalizeAnimation(bool bWasEvaluated)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313543)

Комментарий исходника

```
Called after PostEvaluateAnimation, whether or not an evaluation took place
```

<a id="sym-1282429"></a>

## UAnimInstance::UninitializeAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1432 · prototype

```
void UAnimInstance::UninitializeAnimation()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313522)

<a id="sym-1282430"></a>

## UAnimInstance::NativeInitializeAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1436 · prototype

```
void UAnimInstance::NativeInitializeAnimation()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313544)

Комментарий исходника

```
the below functions are the native overrides for each phase
Native initialization override point
```

<a id="sym-1282431"></a>

## UAnimInstance::NativeUpdateAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1439 · prototype

```
void UAnimInstance::NativeUpdateAnimation(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313546)

Комментарий исходника

```
Native update override point. It is usually a good idea to simply gather data in this step and
for the bulk of the work to be done in NativeThreadSafeUpdateAnimation.
```

<a id="sym-1282432"></a>

## UAnimInstance::NativeThreadSafeUpdateAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1442 · prototype

```
void UAnimInstance::NativeThreadSafeUpdateAnimation(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313547)

Комментарий исходника

```
Native thread safe update override point. Executed on a worker thread just prior to graph update
for linked anim instances, only called when the hosting node(s) are relevant
```

<a id="sym-1282433"></a>

## UAnimInstance::NativePostEvaluateAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1444 · prototype

```
void UAnimInstance::NativePostEvaluateAnimation()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313548)

Комментарий исходника

```
Native Post Evaluate override point
```

<a id="sym-1282434"></a>

## UAnimInstance::NativeFinalizeAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1446 · prototype

```
void UAnimInstance::NativeFinalizeAnimation(bool bWasEvaluated)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313549)

Комментарий исходника

```
Native Finalize override point
```

<a id="sym-1282435"></a>

## UAnimInstance::NativeUninitializeAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1448 · prototype

```
void UAnimInstance::NativeUninitializeAnimation()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313550)

Комментарий исходника

```
Native Uninitialize override point
```

<a id="sym-1282436"></a>

## UAnimInstance::NativeLinkedAnimationLayersInitialized

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1450 · prototype

```
void UAnimInstance::NativeLinkedAnimationLayersInitialized()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313545)

Комментарий исходника

```
Native override point executed when all Linked Animation Layers are initialized
```

<a id="sym-1282437"></a>

## UAnimInstance::EnableUpdateAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1453 · function

```
void UAnimInstance::EnableUpdateAnimation(bool bEnable)
```

Выполняет присваивание bUpdateAnimationEnabled из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1453–1453

```
1453 Записывает в bUpdateAnimationEnabled значение bEnable
```

<a id="sym-1282438"></a>

## UAnimInstance::IsUpdateAnimationEnabled

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1454 · function

```
bool UAnimInstance::IsUpdateAnimationEnabled() const
```

Результат определяет оператор != для левого операнда bUpdateAnimationEnabled и правого операнда 0.

AST · строки 1454–1454

```
1454 Возвращает bUpdateAnimationEnabled != 0
```

<a id="sym-1282439"></a>

## UAnimInstance::NativeBeginPlay

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1457 · prototype

```
void UAnimInstance::NativeBeginPlay()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313551)

Комментарий исходника

```
Executed when begin play is called on the owning component
```

<a id="sym-1282440"></a>

## UAnimInstance::AddNativeTransitionBinding

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1461 · prototype

```
void UAnimInstance::AddNativeTransitionBinding(const FName & MachineName,const FName & PrevStateName,const FName & NextStateName,const FCanTakeTransition & NativeTransitionDelegate,const FName & TransitionName=NAME_None)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313552)

Комментарий исходника

```
Sets up a native transition delegate between states with PrevStateName and NextStateName, in the state machine with name MachineName.
Note that a transition already has to exist for this to succeed
```

<a id="sym-1282441"></a>

## UAnimInstance::HasNativeTransitionBinding

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1464 · prototype

```
bool UAnimInstance::HasNativeTransitionBinding(const FName & MachineName,const FName & PrevStateName,const FName & NextStateName,FName & OutBindingName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313553)

Комментарий исходника

```
Check for whether a native rule is bound to the specified transition
```

<a id="sym-1282442"></a>

## UAnimInstance::AddNativeStateEntryBinding

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1467 · prototype

```
void UAnimInstance::AddNativeStateEntryBinding(const FName & MachineName,const FName & StateName,const FOnGraphStateChanged & NativeEnteredDelegate)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313554)

Комментарий исходника

```
Sets up a native state entry delegate from state with StateName, in the state machine with name MachineName.
```

<a id="sym-1282443"></a>

## UAnimInstance::HasNativeStateEntryBinding

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1470 · prototype

```
bool UAnimInstance::HasNativeStateEntryBinding(const FName & MachineName,const FName & StateName,FName & OutBindingName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313555)

Комментарий исходника

```
Check for whether a native entry delegate is bound to the specified state
```

<a id="sym-1282444"></a>

## UAnimInstance::AddNativeStateExitBinding

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1473 · prototype

```
void UAnimInstance::AddNativeStateExitBinding(const FName & MachineName,const FName & StateName,const FOnGraphStateChanged & NativeExitedDelegate)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313556)

Комментарий исходника

```
Sets up a native state exit delegate from state with StateName, in the state machine with name MachineName.
```

<a id="sym-1282445"></a>

## UAnimInstance::HasNativeStateExitBinding

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1476 · prototype

```
bool UAnimInstance::HasNativeStateExitBinding(const FName & MachineName,const FName & StateName,FName & OutBindingName)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313557)

Комментарий исходника

```
Check for whether a native exit delegate is bound to the specified state
```

<a id="sym-1282446"></a>

## UAnimInstance::DisplayDebug

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1479 · prototype

```
void UAnimInstance::DisplayDebug(UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313562)

Комментарий исходника

```
Debug output for this anim instance. Info for SyncGroups, Graph, Montages, etc.
```

<a id="sym-1282447"></a>

## UAnimInstance::DisplayDebugInstance

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1482 · prototype

```
void UAnimInstance::DisplayDebugInstance(FDisplayDebugManager & DisplayDebugManager,float & Indent)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313561)

Комментарий исходника

```
Display debug info about AnimInstance. Can be overridden to add custom info from child classes.
```

<a id="sym-1282448"></a>

## UAnimInstance::ResetDynamics

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1486 · prototype

```
void UAnimInstance::ResetDynamics(ETeleportType InTeleportType)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313563)

Комментарий исходника

```
Reset any dynamics running simulation-style updates (e.g. on teleport, time skip etc.)
```

<a id="sym-1282449"></a>

## UAnimInstance::ResetDynamics

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1489 · prototype

```
void UAnimInstance::ResetDynamics()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313564)

<a id="sym-1282450"></a>

## UAnimInstance::GetLODLevel

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1497 · prototype

```
int32 UAnimInstance::GetLODLevel() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313565)

Комментарий исходника

```
Get the 'animation' LOD level, which by default is the PredictedLODLevel of this anim instance's skeletal mesh component.
This function is used by the anim graph to determine the LOD level at which to run.
@return the current LOD level
```

<a id="sym-1282451"></a>

## UAnimInstance::GetUpdateCounter

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1501 · prototype

```
const FGraphTraversalCounter & UAnimInstance::GetUpdateCounter() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313785)

Комментарий исходника

```
Access a read only version of the Updater Counter from the AnimInstanceProxy on the GameThread.
```

<a id="sym-1282452"></a>

## UAnimInstance::GetRequiredBones

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1504 · prototype

```
FBoneContainer & UAnimInstance::GetRequiredBones()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313786)

Комментарий исходника

```
Access the required bones array
```

<a id="sym-1282453"></a>

## UAnimInstance::GetRequiredBones

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1505 · prototype

```
const FBoneContainer & UAnimInstance::GetRequiredBones() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313787)

<a id="sym-1282454"></a>

## UAnimInstance::GetRequiredBonesOnAnyThread

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1506 · prototype

```
const FBoneContainer & UAnimInstance::GetRequiredBonesOnAnyThread() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313788)

<a id="sym-1282455"></a>

## UAnimInstance::ResetAnimationCurves

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1529 · prototype

```
void UAnimInstance::ResetAnimationCurves()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313580)

Комментарий исходника

```
Reset Animation Curves
```

<a id="sym-1282456"></a>

## UAnimInstance::UpdateCurvesToEvaluationContext

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1533 · prototype

```
void UAnimInstance::UpdateCurvesToEvaluationContext(const FAnimationEvaluationContext & InOutContext)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313582)

Комментарий исходника

```
Pushes blended heap curve to output curves in the proxy using required bones cached data
```

<a id="sym-1282457"></a>

## UAnimInstance::UpdateCurvesPostEvaluation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1536 · prototype

```
void UAnimInstance::UpdateCurvesPostEvaluation()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313583)

Комментарий исходника

```
Update curves once evaluation has taken place. Mostly pushes curves to materials/morphs
```

<a id="sym-1282458"></a>

## UAnimInstance::SwapCurveWithEvaluationContext

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1539 · prototype

```
void UAnimInstance::SwapCurveWithEvaluationContext(FAnimationEvaluationContext & InOutContext)
```

Комментарий исходника

```
Swap curves out for evaluation
```

<a id="sym-1282459"></a>

## UAnimInstance::UpdateCurves

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1542 · prototype

```
void UAnimInstance::UpdateCurves(const FBlendedHeapCurve & InCurves)
```

Комментарий исходника

```
Update all internal curves from Blended Curve
```

<a id="sym-1282460"></a>

## UAnimInstance::CopyCurveValues

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1545 · prototype

```
void UAnimInstance::CopyCurveValues(const UAnimInstance & InSourceInstance)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313581)

Комментарий исходника

```
Copy curves from external source
```

<a id="sym-1282461"></a>

## UAnimInstance::RefreshCurves

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1548 · prototype

```
void UAnimInstance::RefreshCurves(USkeletalMeshComponent * Component)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313579)

Комментарий исходника

```
Refresh currently existing curves
```

<a id="sym-1282462"></a>

## UAnimInstance::HasMorphTargetCurves

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1551 · prototype

```
bool UAnimInstance::HasMorphTargetCurves() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313584)

Комментарий исходника

```
Check whether we have active morph target curves
```

<a id="sym-1282463"></a>

## UAnimInstance::HasActiveCurves

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1554 · prototype

```
bool UAnimInstance::HasActiveCurves() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313585)

Комментарий исходника

```
Check whether we have any active curves
```

<a id="sym-1282464"></a>

## UAnimInstance::GetDeltaSeconds

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1558 · prototype

```
float UAnimInstance::GetDeltaSeconds() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313586)

Комментарий исходника

```
Get the current delta time
```

<a id="sym-1282465"></a>

## UAnimInstance::AppendAnimationCurveList

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1563 · prototype

```
void UAnimInstance::AppendAnimationCurveList(EAnimCurveType Type,TMap<FName,float> & InOutCurveList) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313576)

Комментарий исходника

```
Append the type of curve to the OutCurveList specified by Curve Flags
```

<a id="sym-1282466"></a>

## UAnimInstance::GetAnimationCurveList

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1567 · prototype

```
void UAnimInstance::GetAnimationCurveList(EAnimCurveType Type,TMap<FName,float> & InOutCurveList) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313577)

<a id="sym-1282467"></a>

## UAnimInstance::GetAnimationCurveList

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1571 · prototype

```
const TMap<FName,float> & UAnimInstance::GetAnimationCurveList(EAnimCurveType Type) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313578)

Комментарий исходника

```
Return the list of curves that are specified by type
```

<a id="sym-1282468"></a>

## UAnimInstance::CheckOnInstanceAndMainInstance

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1592 · prototype

```
bool UAnimInstance::CheckOnInstanceAndMainInstance(TFunctionRef<bool (FAnimInstanceProxy *)> ProxyLambdaFunc)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313742)

<a id="sym-1282469"></a>

## UAnimInstance::GetLastMontageFlushFrame

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1597 · prototype

```
uint32 UAnimInstance::GetLastMontageFlushFrame() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313743)

Комментарий исходника

```
Gets the last frame any completed montages where flushed. Only important if a.Montage.FlushCompletedMontagesOnPlay is enabled.
```

<a id="sym-1282470"></a>

## UAnimInstance::RecalcRequiredBones

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1603 · prototype

```
void UAnimInstance::RecalcRequiredBones()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313566)

Комментарий исходника

```
Recalculate Required Bones [RequiredBones]
Is called when bRequiredBonesUpToDate = false
```

<a id="sym-1282471"></a>

## UAnimInstance::RecalcRequiredCurves

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1608 · prototype

```
void UAnimInstance::RecalcRequiredCurves(const UE::Anim::FCurveFilterSettings & CurveFilterSettings)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313567)

Комментарий исходника

```
Recalculate Required Curves based on Required Bones [RequiredBones]
```

<a id="sym-1282472"></a>

## UAnimInstance::GetSkelMeshComponent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1611 · function

```
USkeletalMeshComponent * UAnimInstance::GetSkelMeshComponent() const
```

Возвращает результат GetSkelMeshComponentChecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1611–1614

```
1613 Возвращает GetSkelMeshComponentChecked()
```

<a id="sym-1282473"></a>

## UAnimInstance::GetWorld

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1616 · prototype

```
UWorld * UAnimInstance::GetWorld() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313518)

<a id="sym-1282474"></a>

## UAnimInstance::TriggerAnimNotifies

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1619 · prototype

```
void UAnimInstance::TriggerAnimNotifies(float DeltaSeconds,ENotifyTriggerMode Mode=ENotifyTriggerMode::Default)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313587)

Комментарий исходника

```
Trigger AnimNotifies *
```

<a id="sym-1282475"></a>

## UAnimInstance::TriggerSingleAnimNotify

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1622 · prototype

```
void UAnimInstance::TriggerSingleAnimNotify(const FAnimNotifyEvent * AnimNotifyEvent)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313588)

Комментарий исходника

```
Trigger an AnimNotify.  Note that this version does not provide any context for the event *
```

<a id="sym-1282476"></a>

## UAnimInstance::TriggerSingleAnimNotify

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1625 · prototype

```
void UAnimInstance::TriggerSingleAnimNotify(FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313589)

Комментарий исходника

```
Trigger an AnimNotify using an EventReference that provide context used in derived notify events*
```

<a id="sym-1282477"></a>

## UAnimInstance::EndNotifyStates

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1628 · prototype

```
void UAnimInstance::EndNotifyStates()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313591)

Комментарий исходника

```
Triggers end on active notify states and clears the array
```

<a id="sym-1282478"></a>

## UAnimInstance::RecordMachineWeight

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1631 · prototype

```
void UAnimInstance::RecordMachineWeight(const int32 InMachineClassIndex,const float InMachineWeight)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313783)

Комментарий исходника

```
Given a machine index, record a state machine weight for this frame
```

<a id="sym-1282479"></a>

## UAnimInstance::AddCurveValue

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1636 · prototype

```
void UAnimInstance::AddCurveValue(const FName & CurveName,float Value,bool bMorphtarget=false,bool bMaterial=false)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313574)

Комментарий исходника

```
Add curve float data, using a curve name.
```

<a id="sym-1282480"></a>

## UAnimInstance::RecordStateWeight

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1639 · prototype

```
void UAnimInstance::RecordStateWeight(const int32 InMachineClassIndex,const int32 InStateIndex,const float InStateWeight,const float InElapsedTime)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313784)

Комментарий исходника

```
Given a machine and state index, record a state weight for this frame
```

<a id="sym-1282481"></a>

## UAnimInstance::UpdateSnapshotAndSkipRemainingUpdate

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1644 · prototype

```
bool UAnimInstance::UpdateSnapshotAndSkipRemainingUpdate()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313523)

Комментарий исходника

```
Returns true if a snapshot is being played back and the remainder of Update should be skipped.
```

<a id="sym-1282482"></a>

## UAnimInstance::HandleNotify

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1648 · prototype

```
bool UAnimInstance::HandleNotify(const FAnimNotifyEvent & AnimNotifyEvent)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313776)

Комментарий исходника

```
Implementable custom function to handle notifies
```

<a id="sym-1282483"></a>

## UAnimInstance::GetSkelMeshComponentChecked

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1651 · prototype

```
USkeletalMeshComponent * UAnimInstance::GetSkelMeshComponentChecked() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313568)

Комментарий исходника

```
Returns the associated skeletal mesh component. Will assert if invalid.
```

<a id="sym-1282484"></a>

## UAnimInstance::GetSkelMeshComponentUnchecked

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1654 · prototype

```
USkeletalMeshComponent * UAnimInstance::GetSkelMeshComponentUnchecked() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313569)

Комментарий исходника

```
Returns the associated skeletal mesh component, or NULL if invalid/unset.
```

<a id="sym-1282485"></a>

## UAnimInstance::GetRootMotionMontageInstance

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1659 · prototype

```
FAnimMontageInstance * UAnimInstance::GetRootMotionMontageInstance() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313712)

Комментарий исходника

```
Get current RootMotion FAnimMontageInstance if any. NULL otherwise.
```

<a id="sym-1282486"></a>

## UAnimInstance::ConsumeExtractedRootMotion

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1662 · prototype

```
FRootMotionMovementParams UAnimInstance::ConsumeExtractedRootMotion(float Alpha)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313713)

Комментарий исходника

```
Get current accumulated root motion, removing it from the AnimInstance in the process
```

<a id="sym-1282487"></a>

## UAnimInstance::QueueRootMotionBlend

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1668 · prototype

```
void UAnimInstance::QueueRootMotionBlend(const FTransform & RootTransform,const FName & SlotName,float Weight)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313789)

Комментарий исходника

```
Queue blended root motion. This is used to blend in root motion transforms according to 
the correctly-updated slot weight (after the animation graph has been updated).
```

<a id="sym-1282488"></a>

## UAnimInstance::FQueuedRootMotionBlend::FQueuedRootMotionBlend

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1677 · function

```
UAnimInstance::FQueuedRootMotionBlend::FQueuedRootMotionBlend(const FTransform & InTransform,const FName & InSlotName,float InWeight)
```

AST · строки 1677–1681

```
1678 Инициализирует — : Transform(InTransform) , SlotName(InSlotName) , Weight(InWeight)
1681 Пустое тело функции.
```

<a id="sym-1282489"></a>

## UAnimInstance::UpdateMontage

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1699 · prototype

```
void UAnimInstance::UpdateMontage(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313524)

Комментарий исходника

```
update montage
```

<a id="sym-1282490"></a>

## UAnimInstance::UpdateMontageSyncGroup

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1700 · prototype

```
void UAnimInstance::UpdateMontageSyncGroup()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313525)

<a id="sym-1282491"></a>

## UAnimInstance::TickMontageOnly

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1703 · prototype

```
void UAnimInstance::TickMontageOnly(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313526)

<a id="sym-1282492"></a>

## UAnimInstance::UpdateMontageEvaluationData

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1707 · prototype

```
void UAnimInstance::UpdateMontageEvaluationData()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313725)

Комментарий исходника

```
Updates the montage data used for evaluation based on the current playing montages
```

<a id="sym-1282493"></a>

## UAnimInstance::PreUpdateAnimation

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1710 · prototype

```
void UAnimInstance::PreUpdateAnimation(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313530)

Комментарий исходника

```
Called to setup for updates
```

<a id="sym-1282494"></a>

## UAnimInstance::UpdateCurvesToComponents

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1713 · prototype

```
void UAnimInstance::UpdateCurvesToComponents(USkeletalMeshComponent * Component)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313575)

Комментарий исходника

```
update animation curves to component
```

<a id="sym-1282495"></a>

## UAnimInstance::CreateAnimInstanceProxy

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1716 · prototype

```
FAnimInstanceProxy * UAnimInstance::CreateAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313778)

Комментарий исходника

```
Override point for derived classes to create their own proxy objects (allows custom allocation)
```

<a id="sym-1282496"></a>

## UAnimInstance::DestroyAnimInstanceProxy

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1719 · prototype

```
void UAnimInstance::DestroyAnimInstanceProxy(FAnimInstanceProxy * InProxy)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313779)

Комментарий исходника

```
Override point for derived classes to destroy their own proxy objects (allows custom allocation)
```

<a id="sym-1282497"></a>

## UAnimInstance::GetProxyOnGameThreadStatic

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1725 · function

```
T * UAnimInstance::GetProxyOnGameThreadStatic(UAnimInstance * InAnimInstance)
```

AST · строки 1725–1743

```
1727 Если (InAnimInstance)
1729   Вызывает check(IsInGameThread())
1730   Объявляет — UObject* OuterObj = InAnimInstance->GetOuter();
1731   Если (IsSkeletalMeshComponent(OuterObj))
1733     Вызывает HandleExistingParallelEvaluationTask(InAnimInstance->GetSkelMeshComponent())
1735   Если (InAnimInstance->AnimInstanceProxy == nullptr)
1737     Записывает в InAnimInstance->AnimInstanceProxy значение InAnimInstance->CreateAnimInstanceProxy()
1739   Возвращает static_cast<T*>(InAnimInstance->AnimInstanceProxy)
1742 Возвращает nullptr
```

<a id="sym-1282498"></a>

## UAnimInstance::GetProxyOnGameThread

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1746 · function

```
T & UAnimInstance::GetProxyOnGameThread()
```

Границы Ctags · строки 1746–1749

```
1748 Возвращает *GetProxyOnGameThreadStatic<T>(this)
```

<a id="sym-1282499"></a>

## UAnimInstance::GetProxyOnGameThread

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1753 · function

```
const T & UAnimInstance::GetProxyOnGameThread() const
```

Границы Ctags · строки 1753–1765

```
1755 Вызывает check(IsInGameThread())
1756 Если (IsSkeletalMeshComponent(GetOuter()))
1758   Вызывает HandleExistingParallelEvaluationTask(GetSkelMeshComponent())
1760 Если (AnimInstanceProxy == nullptr)
1762   Записывает в AnimInstanceProxy значение const_cast<UAnimInstance*>(this)->CreateAnimInstanceProxy()
1764 Возвращает *static_cast<const T*>(AnimInstanceProxy)
```

<a id="sym-1282500"></a>

## UAnimInstance::GetProxyOnAnyThread

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1769 · function

```
T & UAnimInstance::GetProxyOnAnyThread()
```

Границы Ctags · строки 1769–1783

```
1771 Если (IsSkeletalMeshComponent(GetOuter()))
1773   Если (IsInGameThread())
1775     Вызывает HandleExistingParallelEvaluationTask(GetSkelMeshComponent())
1778 Если (AnimInstanceProxy == nullptr)
1780   Записывает в AnimInstanceProxy значение CreateAnimInstanceProxy()
1782 Возвращает *static_cast<T*>(AnimInstanceProxy)
```

<a id="sym-1282501"></a>

## UAnimInstance::GetProxyOnAnyThread

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1787 · function

```
const T & UAnimInstance::GetProxyOnAnyThread() const
```

Границы Ctags · строки 1787–1801

```
1789 Если (IsSkeletalMeshComponent(GetOuter()))
1791   Если (IsInGameThread())
1793     Вызывает HandleExistingParallelEvaluationTask(GetSkelMeshComponent())
1796 Если (AnimInstanceProxy == nullptr)
1798   Записывает в AnimInstanceProxy значение const_cast<UAnimInstance*>(this)->CreateAnimInstanceProxy()
1800 Возвращает *static_cast<const T*>(AnimInstanceProxy)
```

<a id="sym-1282502"></a>

## UAnimInstance::ShouldTriggerAnimNotifyState

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1809 · prototype

```
bool UAnimInstance::ShouldTriggerAnimNotifyState(const UAnimNotifyState * AnimNotifyState) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313780)

Комментарий исходника

```
Return whether this AnimNotifyState should be triggered
```

<a id="sym-1282503"></a>

## UAnimInstance::IsSkeletalMeshComponent

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1812 · prototype

```
bool UAnimInstance::IsSkeletalMeshComponent(const UObject * Object)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313781)

<a id="sym-1282504"></a>

## UAnimInstance::HandleExistingParallelEvaluationTask

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1813 · prototype

```
void UAnimInstance::HandleExistingParallelEvaluationTask(USkeletalMeshComponent * Component)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313782)

<a id="sym-1282505"></a>

## UAnimInstance::DispatchQueuedAnimEvents

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1827 · prototype

```
void UAnimInstance::DispatchQueuedAnimEvents()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313532)

Комментарий исходника

```
Dispatch AnimEvents (AnimNotifies, Montage Events) queued during UpdateAnimation()
```

<a id="sym-1282506"></a>

## UAnimInstance::ClearQueuedAnimEvents

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1830 · prototype

```
void UAnimInstance::ClearQueuedAnimEvents(bool bShouldUpdateActiveAnimNotifiesSinceLastTick)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313533)

Комментарий исходника

```
Clear AnimEvents (AnimNotifies, Montage Events) queued. Note this is mainly needed for very specific scenarios where our notify queue is populated more than once per tick, avoid calling it if not needed.
```

<a id="sym-1282507"></a>

## UAnimInstance::HandleObjectsReinstanced

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1834 · prototype

```
void UAnimInstance::HandleObjectsReinstanced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313790)

Комментарий исходника

```
Helper function to handle reinstancing in editor
```

<a id="sym-1282508"></a>

## UAnimInstance::IsBeingDebugged

Source/Runtime/Engine/Classes/Animation/AnimInstance.h, строка 1837 · prototype

```
bool UAnimInstance::IsBeingDebugged() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313796)

Комментарий исходника

```
Returns true if this anim instance is actively being debugged, false otherwise
```

<a id="sym-1282509"></a>

## FAnimLinkableElement::FAnimLinkableElement

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 43 · function

```
GENERATED_USTRUCT_BODY () FAnimLinkableElement::FAnimLinkableElement()
```

AST · строки 43–54

```
44 Инициализирует — : LinkedMontage(nullptr) , SlotIndex(0) , SegmentIndex(INDEX_NONE) , LinkMethod(EAnimLinkMethod::Absolute) , CachedLinkMethod(LinkMethod) , SegmentBeginTime(0.f) , SegmentLength(0.f) , LinkValue(0.f) , LinkedSequence(nullptr)
53 Пустое тело функции.
```

<a id="sym-1282510"></a>

## FAnimLinkableElement::~FAnimLinkableElement

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 56 · prototype

```
FAnimLinkableElement::~FAnimLinkableElement()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282511"></a>

## FAnimLinkableElement::Update

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 59 · prototype

```
void FAnimLinkableElement::Update()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314001)

Комментарий исходника

```
Update the timing information for this element. Will not search for a new segment unless this element does not have one
```

<a id="sym-1282512"></a>

## FAnimLinkableElement::Link

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 66 · prototype

```
void FAnimLinkableElement::Link(UAnimSequenceBase * AnimSequenceBase,float AbsTime,int32 InSlotIndex=0)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314016)

Комментарий исходника

```
Link this element to an animation object (Sequence or Montage)
@param AnimSequenceBase The object to link to
@param AbsTime The absolute time to place this element
@param InSlotIndex Slot index for montages (ignored otherwise)
```

<a id="sym-1282513"></a>

## FAnimLinkableElement::Clear

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 69 · prototype

```
void FAnimLinkableElement::Clear()
```

[Разбор связанной реализации](symbols-1314.md#sym-1314000)

Комментарий исходника

```
Clear the linking information from this element, leaves montage link intact
```

<a id="sym-1282514"></a>

## FAnimLinkableElement::OnChanged

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 72 · prototype

```
void FAnimLinkableElement::OnChanged(float NewMontageTime)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314002)

Комментарий исходника

```
Called when the properties of this element are changed
```

<a id="sym-1282515"></a>

## FAnimLinkableElement::GetTime

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 77 · prototype

```
float FAnimLinkableElement::GetTime(EAnimLinkMethod::Type ReferenceFrame=EAnimLinkMethod::Absolute) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314004)

Комментарий исходника

```
Gets the current time for this element 
@param ReferenceFrame What kind of time to return
```

<a id="sym-1282516"></a>

## FAnimLinkableElement::SetTime

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 83 · prototype

```
void FAnimLinkableElement::SetTime(float NewTime,EAnimLinkMethod::Type ReferenceFrame=EAnimLinkMethod::Absolute)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314005)

Комментарий исходника

```
Sets the time of this element
@param NewTime The time to set this element to
@param ReferenceFrame The kind of time being passed to this method
```

<a id="sym-1282517"></a>

## FAnimLinkableElement::GetLinkedSequence

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 86 · function

```
const UAnimSequenceBase * FAnimLinkableElement::GetLinkedSequence() const
```

AST · строки 86–86

```
86 Возвращает LinkedSequence
```

<a id="sym-1282518"></a>

## FAnimLinkableElement::GetLinkedMontage

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 89 · function

```
const UAnimMontage * FAnimLinkableElement::GetLinkedMontage() const
```

AST · строки 89–89

```
89 Возвращает LinkedMontage
```

<a id="sym-1282519"></a>

## FAnimLinkableElement::ChangeLinkMethod

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 94 · prototype

```
void FAnimLinkableElement::ChangeLinkMethod(EAnimLinkMethod::Type NewLinkMethod)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314012)

Комментарий исходника

```
Changes the way this element is linked to its segment
@param NewLinkMethod The new linking method to use
```

<a id="sym-1282520"></a>

## FAnimLinkableElement::ChangeSlotIndex

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 99 · prototype

```
void FAnimLinkableElement::ChangeSlotIndex(int32 NewSlotIndex)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314013)

Комментарий исходника

```
Change the montage slot that this element is linked to
@param NewSlotIndex The new slot to link to
```

<a id="sym-1282521"></a>

## FAnimLinkableElement::GetLinkMethod

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 102 · function

```
EAnimLinkMethod::Type FAnimLinkableElement::GetLinkMethod() const
```

AST · строки 102–102

```
102 Возвращает LinkMethod
```

<a id="sym-1282522"></a>

## FAnimLinkableElement::GetSlotIndex

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 105 · function

```
int32 FAnimLinkableElement::GetSlotIndex() const
```

AST · строки 105–105

```
105 Возвращает SlotIndex
```

<a id="sym-1282523"></a>

## FAnimLinkableElement::GetSegmentIndex

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 108 · function

```
int32 FAnimLinkableElement::GetSegmentIndex() const
```

AST · строки 108–108

```
108 Возвращает SegmentIndex
```

<a id="sym-1282524"></a>

## FAnimLinkableElement::SetSegmentIndex

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 113 · function

```
void FAnimLinkableElement::SetSegmentIndex(int32 NewSegmentIndex)
```

Выполняет присваивание SegmentIndex из NewSegmentIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–113

```
113 Записывает в SegmentIndex значение NewSegmentIndex
```

<a id="sym-1282525"></a>

## FAnimLinkableElement::ConditionalRelink

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 116 · prototype

```
bool FAnimLinkableElement::ConditionalRelink()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314015)

Комментарий исходника

```
Relinks this element if internal state requires relinking
```

<a id="sym-1282526"></a>

## FAnimLinkableElement::RefreshSegmentOnLoad

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 121 · prototype

```
void FAnimLinkableElement::RefreshSegmentOnLoad()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314017)

Комментарий исходника

```
Refreshes the current segment data (Begin time, length etc.) and validate the link time
 Intended to update the internal state when segment lengths/times could have changed
```

<a id="sym-1282527"></a>

## FAnimLinkableElement::GetSegmentAtCurrentTime

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 126 · prototype

```
FAnimSegment * FAnimLinkableElement::GetSegmentAtCurrentTime()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314003)

Комментарий исходника

```
Gets the segment in the current montage in the current slot that is at the time of this element
```

<a id="sym-1282528"></a>

## FAnimLinkableElement::GetTimeFromAbsolute

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 172 · prototype

```
float FAnimLinkableElement::GetTimeFromAbsolute(EAnimLinkMethod::Type ReferenceFrame) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314006)

Комментарий исходника

```
Gets a time from an absolute LinkValue
@param NewLinkMethod The type of time to return
```

<a id="sym-1282529"></a>

## FAnimLinkableElement::GetTimeFromRelative

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 177 · prototype

```
float FAnimLinkableElement::GetTimeFromRelative(EAnimLinkMethod::Type ReferenceFrame) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314007)

Комментарий исходника

```
Gets a time from a relative LinkValue
@param NewLinkMethod The type of time to return
```

<a id="sym-1282530"></a>

## FAnimLinkableElement::GetTimeFromProportional

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 182 · prototype

```
float FAnimLinkableElement::GetTimeFromProportional(EAnimLinkMethod::Type ReferenceFrame) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314008)

Комментарий исходника

```
Gets a time from a proportional LinkValue
@param NewLinkMethod The type of time to return
```

<a id="sym-1282531"></a>

## FAnimLinkableElement::SetTimeFromAbsolute

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 188 · prototype

```
void FAnimLinkableElement::SetTimeFromAbsolute(float NewTime,EAnimLinkMethod::Type ReferenceFrame)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314009)

Комментарий исходника

```
Set the LinkValue to a converted absolute time
@param NewTime The new time to set
@param NewLinkMethod The type of time passed to this method
```

<a id="sym-1282532"></a>

## FAnimLinkableElement::SetTimeFromRelative

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 194 · prototype

```
void FAnimLinkableElement::SetTimeFromRelative(float NewTime,EAnimLinkMethod::Type ReferenceFrame)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314010)

Комментарий исходника

```
Set the LinkValue to a converted relative time
@param NewTime The new time to set
@param NewLinkMethod The type of time passed to this method
```

<a id="sym-1282533"></a>

## FAnimLinkableElement::SetTimeFromProportional

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 200 · prototype

```
void FAnimLinkableElement::SetTimeFromProportional(float NewTime,EAnimLinkMethod::Type ReferenceFrame)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314011)

Комментарий исходника

```
Set the LinkValue to a converted proportional time
@param NewTime The new time to set
@param NewLinkMethod The type of time passed to this method
```

<a id="sym-1282534"></a>

## FAnimLinkableElement::SetTime_Internal

Source/Runtime/Engine/Classes/Animation/AnimLinkableElement.h, строка 206 · prototype

```
void FAnimLinkableElement::SetTime_Internal(float NewTime,EAnimLinkMethod::Type ReferenceFrame=EAnimLinkMethod::Absolute)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314014)

Комментарий исходника

```
Sets the LinkValue based on NewTime. Internal version to ensure overridden behavior isn't used when transforming a time
@param NewTime New time to set
@param ReferenceFrame The kind of time passed in to this method
```

<a id="sym-1282535"></a>

## FCompositeSection::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 39 · prototype

```
FCompositeSection::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1282536"></a>

## FCompositeSection::FCompositeSection

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 63 · function

```
FCompositeSection::FCompositeSection()
```

AST · строки 63–71

```
64 Инициализирует — : FAnimLinkableElement() , SectionName(NAME_None) #if WITH_EDITORONLY_DATA , StartTime_DEPRECATED(0.0f) #endif , NextSectionName(NAME_None)
70 Пустое тело функции.
```

<a id="sym-1282537"></a>

## FCompositeSection::GetMetaData

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 75 · function

```
const TArray<class UAnimMetaData * > & FCompositeSection::GetMetaData() const
```

Границы Ctags · строки 75–75

```
75 Возвращает MetaData
```

<a id="sym-1282538"></a>

## FSlotAnimationTrack::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 85 · prototype

```
FSlotAnimationTrack::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1282539"></a>

## FSlotAnimationTrack::FSlotAnimationTrack

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 93 · prototype

```
FSlotAnimationTrack::FSlotAnimationTrack()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314114)

<a id="sym-1282540"></a>

## FBranchingPoint::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 102 · prototype

```
FBranchingPoint::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1282541"></a>

## FBranchingPoint::GetTriggerTime

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 117 · function

```
float FBranchingPoint::GetTriggerTime() const
```

AST · строки 117–117

```
117 Возвращает GetTime() + TriggerTimeOffset
```

<a id="sym-1282542"></a>

## FBranchingPointMarker::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 147 · prototype

```
FBranchingPointMarker::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1282543"></a>

## FBranchingPointMarker::FBranchingPointMarker

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 158 · function

```
FBranchingPointMarker::FBranchingPointMarker()
```

AST · строки 158–163

```
159 Инициализирует — : NotifyIndex(INDEX_NONE) , TriggerTime(0.f) , NotifyEventType(EAnimNotifyEventType::Begin)
162 Пустое тело функции.
```

<a id="sym-1282544"></a>

## FBranchingPointMarker::FBranchingPointMarker

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 165 · function

```
FBranchingPointMarker::FBranchingPointMarker(int32 InNotifyIndex,float InTriggerTime,EAnimNotifyEventType::Type InNotifyEventType)
```

AST · строки 165–170

```
166 Инициализирует — : NotifyIndex(InNotifyIndex) , TriggerTime(InTriggerTime) , NotifyEventType(InNotifyEventType)
169 Пустое тело функции.
```

<a id="sym-1282545"></a>

## FMontageSubStepper::FMontageSubStepper

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 248 · function

```
FMontageSubStepper::FMontageSubStepper()
```

AST · строки 248–264

```
249 Инициализирует — : MontageInstance(nullptr) , Montage(nullptr) , TimeRemaining(0.f) , Cached_CombinedPlayRate(0.f) , PlayRate(0.f) , DeltaMove(0.f) , bPlayingForward(true) , CurrentSectionIndex(INDEX_NONE) , CurrentSectionStartTime(0.f) , CurrentSectionLength(0.f) , bReachedEndOfSection(false) , bHasValidTimeStretchCurveData(false) , TimeStretchMarkerIndex(INDEX_NONE) , Cached_P_Target(FLT_MAX) , Cached_P_Original(FLT_MAX)
264 Пустое тело функции.
```

<a id="sym-1282546"></a>

## FMontageSubStepper::Initialize

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 266 · prototype

```
void FMontageSubStepper::Initialize(const struct FAnimMontageInstance & InAnimInstance)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314115)

<a id="sym-1282547"></a>

## FMontageSubStepper::AddEvaluationTime

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 268 · function

```
void FMontageSubStepper::AddEvaluationTime(float InDeltaTime)
```

AST · строки 268–268

```
268 Обновляет TimeRemaining операцией += с InDeltaTime
```

<a id="sym-1282548"></a>

## FMontageSubStepper::HasTimeRemaining

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 269 · function

```
bool FMontageSubStepper::HasTimeRemaining() const
```

AST · строки 269–269

```
269 Возвращает (TimeRemaining > UE_SMALL_NUMBER)
```

<a id="sym-1282549"></a>

## FMontageSubStepper::GetRemainingTime

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 270 · function

```
float FMontageSubStepper::GetRemainingTime() const
```

AST · строки 270–270

```
270 Возвращает TimeRemaining
```

<a id="sym-1282550"></a>

## FMontageSubStepper::Advance

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 271 · prototype

```
EMontageSubStepResult FMontageSubStepper::Advance(float & InOut_P_Original,const FBranchingPointMarker ** OutBranchingPointMarkerPtr)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314116)

<a id="sym-1282551"></a>

## FMontageSubStepper::HasReachedEndOfSection

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 272 · function

```
bool FMontageSubStepper::HasReachedEndOfSection() const
```

AST · строки 272–272

```
272 Возвращает bReachedEndOfSection
```

<a id="sym-1282552"></a>

## FMontageSubStepper::GetRemainingPlayTimeToSectionEnd

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 273 · prototype

```
float FMontageSubStepper::GetRemainingPlayTimeToSectionEnd(const float In_P_Original)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314122)

<a id="sym-1282553"></a>

## FMontageSubStepper::GetbPlayingForward

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 275 · function

```
bool FMontageSubStepper::GetbPlayingForward() const
```

AST · строки 275–275

```
275 Возвращает bPlayingForward
```

<a id="sym-1282554"></a>

## FMontageSubStepper::GetDeltaMove

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 276 · function

```
float FMontageSubStepper::GetDeltaMove() const
```

AST · строки 276–276

```
276 Возвращает DeltaMove
```

<a id="sym-1282555"></a>

## FMontageSubStepper::GetCurrentSectionIndex

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 277 · function

```
int32 FMontageSubStepper::GetCurrentSectionIndex() const
```

AST · строки 277–277

```
277 Возвращает CurrentSectionIndex
```

<a id="sym-1282556"></a>

## FMontageSubStepper::ClearCachedData

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 280 · function

```
void FMontageSubStepper::ClearCachedData()
```

Выполняет присваивание Cached_CombinedPlayRate из FLT_MAX. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 280–280

```
280 Записывает в Cached_CombinedPlayRate значение FLT_MAX
```

<a id="sym-1282557"></a>

## FMontageSubStepper::ConditionallyUpdateTimeStretchCurveCachedData

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 287 · prototype

```
void FMontageSubStepper::ConditionallyUpdateTimeStretchCurveCachedData()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314117)

Комментарий исходника

```
Updates markers P_Marker_Original and P_Marker_Target
only* if T_Target has changed.
```

<a id="sym-1282558"></a>

## FMontageSubStepper::FindMontagePosition_Target

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 294 · prototype

```
float FMontageSubStepper::FindMontagePosition_Target(float In_P_Original)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314118)

Комментарий исходника

```
Finds montage position in 'target' space, given current position in 'original' space.
This means given a montage position, we find its playback time.
This should only be used for montage position, as we cache results and lazily update it for performance.
```

<a id="sym-1282559"></a>

## FMontageSubStepper::FindMontagePosition_Original

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 301 · prototype

```
float FMontageSubStepper::FindMontagePosition_Original(float In_P_Target)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314119)

Комментарий исходника

```
Finds montage position in 'original' space, given current position in 'target' space.
This means given a montage playback time, we find its actual position.
This should only be used for montage position, as we cache results and lazily update it for performance.
```

<a id="sym-1282560"></a>

## FMontageSubStepper::GetCurrSectionEndPosition_Target

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 307 · prototype

```
float FMontageSubStepper::GetCurrSectionEndPosition_Target() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314121)

Комментарий исходника

```
Gets current section end position in target space. 
this is lazily cached, as it can be called every frame to test when to blend out.
```

<a id="sym-1282561"></a>

## FMontageSubStepper::GetCurrSectionStartPosition_Target

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 313 · prototype

```
float FMontageSubStepper::GetCurrSectionStartPosition_Target() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314120)

Комментарий исходника

```
Gets current section start position in target space.
this is lazily cached, as it can be called every frame to test when to blend out.
```

<a id="sym-1282562"></a>

## FMontageBlendSettings::FMontageBlendSettings

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 324 · prototype

```
FMontageBlendSettings::FMontageBlendSettings()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314139)

<a id="sym-1282563"></a>

## FMontageBlendSettings::FMontageBlendSettings

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 325 · prototype

```
FMontageBlendSettings::FMontageBlendSettings(float BlendTime)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314140)

<a id="sym-1282564"></a>

## FMontageBlendSettings::FMontageBlendSettings

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 326 · prototype

```
FMontageBlendSettings::FMontageBlendSettings(const FAlphaBlendArgs & BlendArgs)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314141)

<a id="sym-1282565"></a>

## FAnimMontageInstance::MontageSync_Follow

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 458 · prototype

```
void FAnimMontageInstance::MontageSync_Follow(struct FAnimMontageInstance * NewLeaderMontageInstance)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314104)

Комментарий исходника

```
Montage to Montage Synchronization.

A montage can only have a single leader. A leader can have multiple followers.
Loops cause no harm.
If Follower gets ticked before Leader, then synchronization will be performed with a frame of lag.
	Essentially correcting the previous frame. Which is enough for simple cases (i.e. no timeline jumps from notifies).
If Follower gets ticked after Leader, then synchronization will be exact and support more complex cases (i.e. timeline jumps).
	This can be enforced by setting up tick pre-requisites if desired.
```

<a id="sym-1282566"></a>

## FAnimMontageInstance::MontageSync_StopLeading

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 460 · prototype

```
void FAnimMontageInstance::MontageSync_StopLeading()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314105)

Комментарий исходника

```
Stop leading, release all followers.
```

<a id="sym-1282567"></a>

## FAnimMontageInstance::MontageSync_StopFollowing

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 462 · prototype

```
void FAnimMontageInstance::MontageSync_StopFollowing()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314106)

Комментарий исходника

```
Stop following our leader
```

<a id="sym-1282568"></a>

## FAnimMontageInstance::MontageSync_PreUpdate

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 464 · prototype

```
void FAnimMontageInstance::MontageSync_PreUpdate()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314109)

Комментарий исходника

```
PreUpdate - Sync if updated before Leader.
```

<a id="sym-1282569"></a>

## FAnimMontageInstance::MontageSync_PostUpdate

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 466 · prototype

```
void FAnimMontageInstance::MontageSync_PostUpdate()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314110)

Комментарий исходника

```
PostUpdate - Sync if updated after Leader.
```

<a id="sym-1282570"></a>

## FAnimMontageInstance::GetWeight

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 469 · function

```
float FAnimMontageInstance::GetWeight() const
```

Возвращает результат Blend.GetBlendedValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–469

```
469 Возвращает Blend.GetBlendedValue()
```

<a id="sym-1282571"></a>

## FAnimMontageInstance::GetDesiredWeight

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 470 · function

```
float FAnimMontageInstance::GetDesiredWeight() const
```

Возвращает результат Blend.GetDesiredValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–470

```
470 Возвращает Blend.GetDesiredValue()
```

<a id="sym-1282572"></a>

## FAnimMontageInstance::GetBlendTime

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 471 · function

```
float FAnimMontageInstance::GetBlendTime() const
```

Возвращает результат Blend.GetBlendTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–471

```
471 Возвращает Blend.GetBlendTime()
```

<a id="sym-1282573"></a>

## FAnimMontageInstance::GetSyncGroupIndex

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 473 · function

```
int32 FAnimMontageInstance::GetSyncGroupIndex() const
```

AST · строки 473–473

```
473 Возвращает INDEX_NONE
```

<a id="sym-1282574"></a>

## FAnimMontageInstance::GetSyncGroupName

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 474 · function

```
FName FAnimMontageInstance::GetSyncGroupName() const
```

AST · строки 474–474

```
474 Возвращает SyncGroupName
```

<a id="sym-1282575"></a>

## FAnimMontageInstance::SetWeight

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 477 · function

```
void FAnimMontageInstance::SetWeight(float InValue)
```

Передаёт управление Blend.SetAlpha с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 477–477

```
477 Вызывает Blend.SetAlpha(InValue)
```

<a id="sym-1282576"></a>

## FAnimMontageInstance::SetDesiredWeight

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 479 · function

```
void FAnimMontageInstance::SetDesiredWeight(float InValue)
```

Передаёт управление Blend.SetDesiredValue с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 479–479

```
479 Вызывает Blend.SetDesiredValue(InValue)
```

<a id="sym-1282577"></a>

## FAnimMontageInstance::GetBlend

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 482 · function

```
const FAlphaBlend & FAnimMontageInstance::GetBlend() const
```

Границы Ctags · строки 482–482

```
482 Возвращает Blend
```

<a id="sym-1282578"></a>

## FAnimMontageInstance::MontageSync_HasBeenUpdatedThisFrame

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 493 · prototype

```
bool FAnimMontageInstance::MontageSync_HasBeenUpdatedThisFrame() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314108)

Комментарий исходника

```
true if montage has been updated this frame
```

<a id="sym-1282579"></a>

## FAnimMontageInstance::MontageSync_GetFrameCounter

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 495 · prototype

```
uint32 FAnimMontageInstance::MontageSync_GetFrameCounter() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314107)

Комментарий исходника

```
This frame's counter, to track which Montages have been updated
```

<a id="sym-1282580"></a>

## FAnimMontageInstance::MontageSync_PerformSyncToLeader

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 497 · prototype

```
void FAnimMontageInstance::MontageSync_PerformSyncToLeader()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314111)

Комментарий исходника

```
Synchronize ourselves to our leader
```

<a id="sym-1282581"></a>

## FAnimMontageInstance::InitializeBlend

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 500 · prototype

```
void FAnimMontageInstance::InitializeBlend(const FAlphaBlend & InAlphaBlend)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314088)

Комментарий исходника

```
Initialize Blend Setup from Montage
```

<a id="sym-1282582"></a>

## FAnimMontageInstance::ValidateInstanceAfterNotifyState

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 503 · prototype

```
bool FAnimMontageInstance::ValidateInstanceAfterNotifyState(const TWeakObjectPtr<UAnimInstance> & InAnimInstance,const UAnimNotifyState * InNotifyStateClass)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314063)

Комментарий исходника

```
Notify may invalidate current montage instance. Inputs should be memory not belonging to calling FAnimMontageInstance.
```

<a id="sym-1282583"></a>

## FAnimMontageInstance::FAnimMontageInstance

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 506 · prototype

```
FAnimMontageInstance::FAnimMontageInstance()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314084)

<a id="sym-1282584"></a>

## FAnimMontageInstance::FAnimMontageInstance

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 508 · prototype

```
FAnimMontageInstance::FAnimMontageInstance(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314085)

<a id="sym-1282585"></a>

## FAnimMontageInstance::Play

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 513 · prototype

```
void FAnimMontageInstance::Play(float InPlayRate=1.f)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314086)

Комментарий исходника

```
Blend in with the supplied play rate. Other blend settings will come from the Montage asset.
```

<a id="sym-1282586"></a>

## FAnimMontageInstance::Play

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 515 · prototype

```
void FAnimMontageInstance::Play(float InPlayRate,const FMontageBlendSettings & BlendInSettings)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314087)

Комментарий исходника

```
Blend in with the supplied blend settings
```

<a id="sym-1282587"></a>

## FAnimMontageInstance::Stop

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 518 · prototype

```
void FAnimMontageInstance::Stop(const FAlphaBlend & InBlendOut,bool bInterrupt=true)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314090)

Комментарий исходника

```
Blend out with the supplied FAlphaBlend. Other blend settings will come from the Montage asset.
```

<a id="sym-1282588"></a>

## FAnimMontageInstance::Stop

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 520 · prototype

```
void FAnimMontageInstance::Stop(const FMontageBlendSettings & InBlendOutSettings,bool bInterrupt=true)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314089)

Комментарий исходника

```
Blend out with the supplied blend settings
```

<a id="sym-1282589"></a>

## FAnimMontageInstance::Pause

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 522 · prototype

```
void FAnimMontageInstance::Pause()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314091)

<a id="sym-1282590"></a>

## FAnimMontageInstance::Initialize

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 523 · prototype

```
void FAnimMontageInstance::Initialize(class UAnimMontage * InMontage)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314092)

<a id="sym-1282591"></a>

## FAnimMontageInstance::JumpToSectionName

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 525 · prototype

```
bool FAnimMontageInstance::JumpToSectionName(FName const & SectionName,bool bEndOfSection=false)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314096)

<a id="sym-1282592"></a>

## FAnimMontageInstance::SetNextSectionName

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 526 · prototype

```
bool FAnimMontageInstance::SetNextSectionName(FName const & SectionName,FName const & NewNextSectionName)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314097)

<a id="sym-1282593"></a>

## FAnimMontageInstance::SetNextSectionID

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 527 · prototype

```
bool FAnimMontageInstance::SetNextSectionID(int32 const & SectionID,int32 const & NewNextSectionID)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314098)

<a id="sym-1282594"></a>

## FAnimMontageInstance::IsValid

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 529 · function

```
bool FAnimMontageInstance::IsValid() const
```

AST · строки 529–529

```
529 Возвращает (Montage!=nullptr)
```

<a id="sym-1282595"></a>

## FAnimMontageInstance::IsPlaying

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 530 · function

```
bool FAnimMontageInstance::IsPlaying() const
```

AST · строки 530–530

```
530 Возвращает IsValid() && bPlaying
```

<a id="sym-1282596"></a>

## FAnimMontageInstance::SetPlaying

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 531 · function

```
void FAnimMontageInstance::SetPlaying(bool bInPlaying)
```

Выполняет присваивание bPlaying из bInPlaying. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 531–531

```
531 Записывает в bPlaying значение bInPlaying
```

<a id="sym-1282597"></a>

## FAnimMontageInstance::IsStopped

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 532 · function

```
bool FAnimMontageInstance::IsStopped() const
```

AST · строки 532–532

```
532 Возвращает Blend.GetDesiredValue() == 0.f
```

<a id="sym-1282598"></a>

## FAnimMontageInstance::IsActive

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 535 · function

```
bool FAnimMontageInstance::IsActive() const
```

AST · строки 535–535

```
535 Возвращает (IsValid() && !IsStopped())
```

<a id="sym-1282599"></a>

## FAnimMontageInstance::Terminate

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 537 · prototype

```
void FAnimMontageInstance::Terminate()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314095)

<a id="sym-1282600"></a>

## FAnimMontageInstance::CanUseMarkerSync

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 540 · prototype

```
bool FAnimMontageInstance::CanUseMarkerSync() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314135)

Комментарий исходника

```
return true if it can use marker sync
```

<a id="sym-1282601"></a>

## FAnimMontageInstance::GetInstanceID

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 545 · function

```
int32 FAnimMontageInstance::GetInstanceID() const
```

AST · строки 545–545

```
545 Возвращает InstanceID
```

<a id="sym-1282602"></a>

## FAnimMontageInstance::GetPosition

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 546 · function

```
float FAnimMontageInstance::GetPosition() const
```

AST · строки 546–546

```
546 Возвращает Position
```

<a id="sym-1282603"></a>

## FAnimMontageInstance::GetPlayRate

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 547 · function

```
float FAnimMontageInstance::GetPlayRate() const
```

AST · строки 547–547

```
547 Возвращает PlayRate
```

<a id="sym-1282604"></a>

## FAnimMontageInstance::GetDeltaMoved

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 548 · function

```
float FAnimMontageInstance::GetDeltaMoved() const
```

AST · строки 548–548

```
548 Возвращает DeltaTimeRecord.Delta
```

<a id="sym-1282605"></a>

## FAnimMontageInstance::GetPreviousPosition

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 549 · function

```
float FAnimMontageInstance::GetPreviousPosition() const
```

Возвращает результат DeltaTimeRecord.GetPrevious без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–549

```
549 Возвращает DeltaTimeRecord.GetPrevious()
```

<a id="sym-1282606"></a>

## FAnimMontageInstance::GetBlendStartAlpha

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 550 · function

```
float FAnimMontageInstance::GetBlendStartAlpha() const
```

AST · строки 550–550

```
550 Возвращает BlendStartAlpha
```

<a id="sym-1282607"></a>

## FAnimMontageInstance::GetMontageSyncLeader

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 551 · function

```
const FAnimMontageInstance * FAnimMontageInstance::GetMontageSyncLeader() const
```

AST · строки 551–551

```
551 Возвращает MontageSyncLeader
```

<a id="sym-1282608"></a>

## FAnimMontageInstance::GetActiveBlendProfile

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 552 · function

```
const UBlendProfile * FAnimMontageInstance::GetActiveBlendProfile() const
```

AST · строки 552–552

```
552 Возвращает ActiveBlendProfile
```

<a id="sym-1282609"></a>

## FAnimMontageInstance::GetActiveBlendProfileMode

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 553 · function

```
const EBlendProfileMode FAnimMontageInstance::GetActiveBlendProfileMode() const
```

AST · строки 553–553

```
553 Возвращает ActiveBlendProfileMode
```

<a id="sym-1282610"></a>

## FAnimMontageInstance::SetPosition

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 558 · function

```
void FAnimMontageInstance::SetPosition(float const & InPosition)
```

AST · строки 558–558

```
558 Записывает в Position значение InPosition
558 Вызывает MarkerTickRecord.Reset()
```

<a id="sym-1282611"></a>

## FAnimMontageInstance::SetPlayRate

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 559 · function

```
void FAnimMontageInstance::SetPlayRate(float const & InPlayRate)
```

Выполняет присваивание PlayRate из InPlayRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 559–559

```
559 Записывает в PlayRate значение InPlayRate
```

<a id="sym-1282612"></a>

## FAnimMontageInstance::PushDisableRootMotion

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 562 · function

```
void FAnimMontageInstance::PushDisableRootMotion()
```

AST · строки 562–562

```
562 Операция — DisableRootMotionCount++
```

<a id="sym-1282613"></a>

## FAnimMontageInstance::PopDisableRootMotion

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 563 · function

```
void FAnimMontageInstance::PopDisableRootMotion()
```

AST · строки 563–563

```
563 Операция — DisableRootMotionCount--
```

<a id="sym-1282614"></a>

## FAnimMontageInstance::IsRootMotionDisabled

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 564 · function

```
bool FAnimMontageInstance::IsRootMotionDisabled() const
```

Результат определяет оператор > для левого операнда DisableRootMotionCount и правого операнда 0.

AST · строки 564–564

```
564 Возвращает DisableRootMotionCount > 0
```

<a id="sym-1282615"></a>

## FAnimMontageInstance::SetNextPositionWithEvents

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 567 · function

```
void FAnimMontageInstance::SetNextPositionWithEvents(float InPosition)
```

AST · строки 567–567

```
567 Вызывает ForcedNextFromPosition.Reset()
567 Записывает в ForcedNextToPosition значение InPosition
```

<a id="sym-1282616"></a>

## FAnimMontageInstance::SetNextPositionWithEvents

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 569 · function

```
void FAnimMontageInstance::SetNextPositionWithEvents(float InFromPosition,float InToPosition)
```

AST · строки 569–569

```
569 Записывает в ForcedNextFromPosition значение InFromPosition
569 Записывает в ForcedNextToPosition значение InToPosition
```

<a id="sym-1282617"></a>

## FAnimMontageInstance::UpdateWeight

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 581 · prototype

```
void FAnimMontageInstance::UpdateWeight(float DeltaTime)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314112)

Комментарий исходника

```
Montage Tick happens in 2 phases

first is to update weight of current montage only
this will make sure that all nodes will get up-to-date weight information
when update comes in for them

second is normal tick. This tick has to happen later when all node ticks
to accumulate and update curve data/notifies/branching points
```

<a id="sym-1282618"></a>

## FAnimMontageInstance::EditorOnly_PreAdvance

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 584 · prototype

```
void FAnimMontageInstance::EditorOnly_PreAdvance()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314123)

<a id="sym-1282619"></a>

## FAnimMontageInstance::SimulateAdvance

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 588 · prototype

```
bool FAnimMontageInstance::SimulateAdvance(float DeltaTime,float & InOutPosition,struct FRootMotionMovementParams & OutRootMotionParams) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314113)

Комментарий исходника

```
Simulate is same as Advance, but without calling any events or touching any of the instance data. So it performs a simulation of advancing the timeline.
```

<a id="sym-1282620"></a>

## FAnimMontageInstance::Advance

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 589 · prototype

```
void FAnimMontageInstance::Advance(float DeltaTime,struct FRootMotionMovementParams * OutRootMotionParams,bool bBlendRootMotion)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314124)

<a id="sym-1282621"></a>

## FAnimMontageInstance::GetCurrentSection

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 591 · prototype

```
FName FAnimMontageInstance::GetCurrentSection() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314100)

<a id="sym-1282622"></a>

## FAnimMontageInstance::GetNextSection

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 592 · prototype

```
FName FAnimMontageInstance::GetNextSection() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314101)

<a id="sym-1282623"></a>

## FAnimMontageInstance::GetNextSectionID

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 593 · prototype

```
int32 FAnimMontageInstance::GetNextSectionID(int32 const & CurrentSectionID) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314102)

<a id="sym-1282624"></a>

## FAnimMontageInstance::GetSectionNameFromID

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 594 · prototype

```
FName FAnimMontageInstance::GetSectionNameFromID(int32 const & SectionID) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314103)

<a id="sym-1282625"></a>

## FAnimMontageInstance::AddReferencedObjects

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 597 · prototype

```
void FAnimMontageInstance::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314094)

Комментарий исходника

```
reference has to be managed manually
```

<a id="sym-1282626"></a>

## FAnimMontageInstance::HandleEvents

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 601 · prototype

```
void FAnimMontageInstance::HandleEvents(float PreviousTrackPos,float CurrentTrackPos,const FBranchingPointMarker * BranchingPointMarker)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314125)

Комментарий исходника

```
Delegate function handlers
```

<a id="sym-1282627"></a>

## FAnimMontageInstance::OnMontagePositionChanged

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 605 · prototype

```
void FAnimMontageInstance::OnMontagePositionChanged(FName const & ToSectionName)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314099)

Комментарий исходника

```
Called by blueprint functions that modify the montages current position.
```

<a id="sym-1282628"></a>

## FAnimMontageInstance::UpdateActiveStateBranchingPoints

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 609 · prototype

```
bool FAnimMontageInstance::UpdateActiveStateBranchingPoints(float CurrentTrackPosition)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314126)

Комментарий исходника

```
Returns false if montage instance was destroyed during branching point update
```

<a id="sym-1282629"></a>

## FAnimMontageInstance::BranchingPointEventHandler

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 612 · prototype

```
void FAnimMontageInstance::BranchingPointEventHandler(const FBranchingPointMarker * BranchingPointMarker)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314127)

Комментарий исходника

```
Trigger associated events when Montage ticking reaches given FBranchingPointMarker
```

<a id="sym-1282630"></a>

## FAnimMontageInstance::RefreshNextPrevSections

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 613 · prototype

```
void FAnimMontageInstance::RefreshNextPrevSections()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314093)

<a id="sym-1282631"></a>

## FAnimMontageInstance::GetRemainingPlayTimeToSectionEnd

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 615 · prototype

```
float FAnimMontageInstance::GetRemainingPlayTimeToSectionEnd(const FMontageSubStepper & MontageSubStepper) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1282632"></a>

## FAnimMontageInstance::SetSequencerMontagePosition

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 619 · prototype

```
UAnimMontage * FAnimMontageInstance::SetSequencerMontagePosition(FName SlotName,USkeletalMeshComponent * SkeletalMeshComponent,int32 & InOutInstanceId,UAnimSequenceBase * InAnimSequence,float InFromPosition,float InToPosition,float Weight,bool bLooping,bool bPlaying)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314129)

Комментарий исходника

```
static functions that are used by sequencer montage support
```

<a id="sym-1282633"></a>

## FAnimMontageInstance::PreviewSequencerMontagePosition

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 620 · prototype

```
UAnimMontage * FAnimMontageInstance::PreviewSequencerMontagePosition(FName SlotName,USkeletalMeshComponent * SkeletalMeshComponent,int32 & InOutInstanceId,UAnimSequenceBase * InAnimSequence,float InFromPosition,float InToPosition,float Weight,bool bLooping,bool bFireNotifies,bool bPlaying)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314128)

<a id="sym-1282634"></a>

## FAnimMontageInstance::SetSequencerMontagePosition

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 621 · prototype

```
UAnimMontage * FAnimMontageInstance::SetSequencerMontagePosition(FName SlotName,UAnimInstance * AnimInstance,int32 & InOutInstanceId,UAnimSequenceBase * InAnimSequence,float InFromPosition,float InToPosition,float Weight,bool bLooping,bool bPlaying)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314130)

<a id="sym-1282635"></a>

## FAnimMontageInstance::PreviewSequencerMontagePosition

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 622 · prototype

```
UAnimMontage * FAnimMontageInstance::PreviewSequencerMontagePosition(FName SlotName,USkeletalMeshComponent * SkeletalMeshComponent,UAnimInstance * AnimInstance,int32 & InOutInstanceId,UAnimSequenceBase * InAnimSequence,float InFromPosition,float InToPosition,float Weight,bool bLooping,bool bFireNotifies,bool bPlaying)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314131)

<a id="sym-1282636"></a>

## UAnimMontage::GetBlendInArgs

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 673 · function

```
FAlphaBlendArgs UAnimMontage::GetBlendInArgs() const
```

Возвращает результат FAlphaBlendArgs с аргументами BlendIn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 673–673

```
673 Возвращает FAlphaBlendArgs(BlendIn)
```

<a id="sym-1282637"></a>

## UAnimMontage::GetBlendOutArgs

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 676 · function

```
FAlphaBlendArgs UAnimMontage::GetBlendOutArgs() const
```

Возвращает результат FAlphaBlendArgs с аргументами BlendOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–676

```
676 Возвращает FAlphaBlendArgs(BlendOut)
```

<a id="sym-1282638"></a>

## UAnimMontage::GetDefaultBlendInTime

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 679 · function

```
float UAnimMontage::GetDefaultBlendInTime() const
```

Возвращает результат BlendIn.GetBlendTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–679

```
679 Возвращает BlendIn.GetBlendTime()
```

<a id="sym-1282639"></a>

## UAnimMontage::GetDefaultBlendOutTime

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 682 · function

```
float UAnimMontage::GetDefaultBlendOutTime() const
```

Возвращает результат BlendOut.GetBlendTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–682

```
682 Возвращает BlendOut.GetBlendTime()
```

<a id="sym-1282640"></a>

## UAnimMontage::AddSlot

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 740 · prototype

```
FSlotAnimationTrack & UAnimMontage::AddSlot(FName SlotName)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314021)

Комментарий исходника

```
Add new slot track to this montage
```

<a id="sym-1282641"></a>

## UAnimMontage::IsValidSlot

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 743 · prototype

```
bool UAnimMontage::IsValidSlot(FName InSlotName) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314022)

Комментарий исходника

```
return true if valid slot
```

<a id="sym-1282642"></a>

## UAnimMontage::IsDynamicMontage

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 746 · prototype

```
bool UAnimMontage::IsDynamicMontage() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314023)

<a id="sym-1282643"></a>

## UAnimMontage::GetFirstAnimReference

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 749 · prototype

```
UAnimSequenceBase * UAnimMontage::GetFirstAnimReference() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314024)

<a id="sym-1282644"></a>

## UAnimMontage::Serialize

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 754 · prototype

```
void UAnimMontage::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314025)

<a id="sym-1282645"></a>

## UAnimMontage::PostLoad

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 756 · prototype

```
void UAnimMontage::PostLoad()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314048)

<a id="sym-1282646"></a>

## UAnimMontage::PreSave

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 757 · prototype

```
void UAnimMontage::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314046)

<a id="sym-1282647"></a>

## UAnimMontage::GetSamplingFrameRate

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 759 · prototype

```
FFrameRate UAnimMontage::GetSamplingFrameRate() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314047)

<a id="sym-1282648"></a>

## UAnimMontage::CalculateSequenceLength

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 762 · prototype

```
float UAnimMontage::CalculateSequenceLength()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314069)

Комментарий исходника

```
Gets the sequence length of the montage by calculating it from the lengths of the segments in the montage
```

<a id="sym-1282649"></a>

## UAnimMontage::PostEditChangeProperty

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 765 · prototype

```
void UAnimMontage::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314057)

<a id="sym-1282650"></a>

## UAnimMontage::GetResourceSizeEx

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 767 · prototype

```
void UAnimMontage::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314059)

<a id="sym-1282651"></a>

## UAnimMontage::IsValidAdditive

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 771 · prototype

```
bool UAnimMontage::IsValidAdditive() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314060)

Комментарий исходника

```
~ Begin AnimSequenceBase Interface
```

<a id="sym-1282652"></a>

## UAnimMontage::CalculateOffsetForNotify

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 773 · prototype

```
EAnimEventTriggerOffsets::Type UAnimMontage::CalculateOffsetForNotify(float NotifyDisplayTime) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314064)

<a id="sym-1282653"></a>

## UAnimMontage::GetMarkerIndicesForTime

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 775 · prototype

```
void UAnimMontage::GetMarkerIndicesForTime(float CurrentTime,bool bLooping,const TArray<FName> & ValidMarkerNames,FMarkerPair & OutPrevMarker,FMarkerPair & OutNextMarker) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314079)

<a id="sym-1282654"></a>

## UAnimMontage::GetMarkerSyncPositionFromMarkerIndicies

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 776 · prototype

```
FMarkerSyncAnimPosition UAnimMontage::GetMarkerSyncPositionFromMarkerIndicies(int32 PrevMarker,int32 NextMarker,float CurrentTime,const UMirrorDataTable * MirrorTable) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314080)

<a id="sym-1282655"></a>

## UAnimMontage::TickAssetPlayer

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 777 · prototype

```
void UAnimMontage::TickAssetPlayer(FAnimTickRecord & Instance,struct FAnimNotifyQueue & NotifyQueue,FAnimAssetTickContext & Context) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314077)

<a id="sym-1282656"></a>

## UAnimMontage::GetUniqueMarkerNames

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 778 · function

```
TArray<FName> * UAnimMontage::GetUniqueMarkerNames()
```

Применяет унарный оператор & к MarkerData.UniqueMarkerNames и возвращает результат.

AST · строки 778–778

```
778 Возвращает &MarkerData.UniqueMarkerNames
```

<a id="sym-1282657"></a>

## UAnimMontage::RefreshCacheData

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 779 · prototype

```
void UAnimMontage::RefreshCacheData()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314052)

<a id="sym-1282658"></a>

## UAnimMontage::CanBeUsedInComposition

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 780 · function

```
bool UAnimMontage::CanBeUsedInComposition() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 780–780

```
780 Возвращает false
```

<a id="sym-1282659"></a>

## UAnimMontage::GetAnimationPose

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 781 · function

```
void UAnimMontage::GetAnimationPose(FAnimationPoseData & OutPoseData,const FAnimExtractContext & ExtractionContext) const
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 781–781

```
781 Вызывает check(false)
```

<a id="sym-1282660"></a>

## UAnimMontage::GetAllAnimationSequencesReferred

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 786 · prototype

```
bool UAnimMontage::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314071)

Комментарий исходника

```
~ Begin UAnimationAsset Interface
```

<a id="sym-1282661"></a>

## UAnimMontage::ReplaceReferredAnimations

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 787 · prototype

```
void UAnimMontage::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314072)

<a id="sym-1282662"></a>

## UAnimMontage::UpdateLinkableElements

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 791 · prototype

```
void UAnimMontage::UpdateLinkableElements()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314073)

Комментарий исходника

```
Update all linkable elements contained in the montage
```

<a id="sym-1282663"></a>

## UAnimMontage::UpdateLinkableElements

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 798 · prototype

```
void UAnimMontage::UpdateLinkableElements(int32 SlotIdx,int32 SegmentIdx)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314074)

Комментарий исходника

```
Update linkable elements that rely on a specific segment. This will update linkable elements for the segment specified
and elements linked to segments after the segment specified
@param SlotIdx The slot that the segment is contained in
@param SegmentIdx The index of the segment within the specified slot
```

<a id="sym-1282664"></a>

## UAnimMontage::IsValidAdditiveSlot

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 805 · prototype

```
bool UAnimMontage::IsValidAdditiveSlot(const FName & SlotNodeName) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314061)

Комментарий исходника

```
Check if this slot has a valid additive animation for the specified slot.
The slot name should not include the group name.
i.e. for "DefaultGroup.DefaultSlot", the slot name is "DefaultSlot".
```

<a id="sym-1282665"></a>

## UAnimMontage::GetAnimCompositeSection

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 808 · prototype

```
FCompositeSection & UAnimMontage::GetAnimCompositeSection(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314033)

Комментарий исходника

```
Get FCompositeSection with InSectionName
```

<a id="sym-1282666"></a>

## UAnimMontage::GetAnimCompositeSection

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 809 · prototype

```
const FCompositeSection & UAnimMontage::GetAnimCompositeSection(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314032)

<a id="sym-1282667"></a>

## UAnimMontage::GetSectionStartAndEndTime

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 812 · prototype

```
void UAnimMontage::GetSectionStartAndEndTime(int32 SectionIndex,float & OutStartTime,float & OutEndTime) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314038)

Комментарий исходника

```
@todo document
```

<a id="sym-1282668"></a>

## UAnimMontage::GetSectionLength

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 815 · prototype

```
float UAnimMontage::GetSectionLength(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314039)

Комментарий исходника

```
@todo document
```

<a id="sym-1282669"></a>

## UAnimMontage::GetSectionIndex

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 819 · prototype

```
int32 UAnimMontage::GetSectionIndex(FName InSectionName) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314034)

Комментарий исходника

```
Get SectionIndex from SectionName. Returns INDEX_None if not found
```

<a id="sym-1282670"></a>

## UAnimMontage::GetSectionName

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 823 · prototype

```
FName UAnimMontage::GetSectionName(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314035)

Комментарий исходника

```
Get SectionName from SectionIndex. Returns NAME_None if not found
```

<a id="sym-1282671"></a>

## UAnimMontage::GetNumSections

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 827 · function

```
int32 UAnimMontage::GetNumSections() const
```

Возвращает результат CompositeSections.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 827–827

```
827 Возвращает CompositeSections.Num()
```

<a id="sym-1282672"></a>

## UAnimMontage::IsValidSectionName

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 831 · prototype

```
bool UAnimMontage::IsValidSectionName(FName InSectionName) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314036)

Комментарий исходника

```
@return true if valid section
```

<a id="sym-1282673"></a>

## UAnimMontage::IsValidSectionIndex

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 834 · prototype

```
bool UAnimMontage::IsValidSectionIndex(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314037)

Комментарий исходника

```
@todo document
```

<a id="sym-1282674"></a>

## UAnimMontage::GetSectionIndexFromPosition

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 837 · prototype

```
int32 UAnimMontage::GetSectionIndexFromPosition(float Position) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314029)

Комментарий исходника

```
Return Section Index from Position
```

<a id="sym-1282675"></a>

## UAnimMontage::GetSectionMetaData

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 852 · prototype

```
const TArray<class UAnimMetaData * > UAnimMontage::GetSectionMetaData(FName SectionName,bool bIncludeSequence=true,FName SlotName=NAME_None)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314070)

<a id="sym-1282676"></a>

## UAnimMontage::GetAnimCompositeSectionIndexFromPos

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 855 · prototype

```
int32 UAnimMontage::GetAnimCompositeSectionIndexFromPos(float CurrentTime,float & PosWithinCompositeSection) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314030)

Комментарий исходника

```
Get Section Index from CurrentTime with PosWithinCompositeSection
```

<a id="sym-1282677"></a>

## UAnimMontage::GetSectionTimeLeftFromPos

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 858 · prototype

```
float UAnimMontage::GetSectionTimeLeftFromPos(float Position)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314031)

Комментарий исходника

```
Return time left to end of section from given position. -1.f if not a valid position
```

<a id="sym-1282678"></a>

## UAnimMontage::CalculatePos

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 861 · prototype

```
float UAnimMontage::CalculatePos(FCompositeSection & Section,float PosWithinCompositeSection) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314028)

Комментарий исходника

```
Utility function to calculate Animation Pos from Section, PosWithinCompositeSection
```

<a id="sym-1282679"></a>

## UAnimMontage::GetAnimationData

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 864 · prototype

```
const FAnimTrack * UAnimMontage::GetAnimationData(FName SlotName) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314026)

Комментарий исходника

```
Prototype function to get animation data - this will need rework
```

<a id="sym-1282680"></a>

## UAnimMontage::HasRootMotion

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 867 · prototype

```
bool UAnimMontage::HasRootMotion() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314065)

Комментарий исходника

```
Returns whether the anim sequences this montage have root motion enabled
```

<a id="sym-1282681"></a>

## UAnimMontage::ExtractRootMotionFromTrackRange

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 879 · prototype

```
FTransform UAnimMontage::ExtractRootMotionFromTrackRange(float StartTrackPosition,float EndTrackPosition,const FAnimExtractContext & Context) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314066)

Комментарий исходника

```
Extract RootMotion Transform from a contiguous Track position range.
*CONTIGUOUS* means that if playing forward StartTractPosition < EndTrackPosition.
No wrapping over if looping. No jumping across different sections.
So the AnimMontage has to break the update into contiguous pieces to handle those cases.

This does handle Montage playing backwards (StartTrackPosition > EndTrackPosition).

It will break down the range into steps if needed to handle looping animations, or different animations.
These steps will be processed sequentially, and output the RootMotion transform in component space.
```

<a id="sym-1282682"></a>

## UAnimMontage::GetGroupName

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 883 · prototype

```
FName UAnimMontage::GetGroupName() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314067)

Комментарий исходника

```
Get the Montage's Group Name. This is the group from the first slot.
```

<a id="sym-1282683"></a>

## UAnimMontage::HasValidSlotSetup

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 886 · prototype

```
bool UAnimMontage::HasValidSlotSetup() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314068)

Комментарий исходника

```
true if valid, false otherwise. Will log warning if not valid.
```

<a id="sym-1282684"></a>

## UAnimMontage::IsWithinPos

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 893 · prototype

```
bool UAnimMontage::IsWithinPos(int32 FirstIndex,int32 SecondIndex,float CurrentTime) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314027)

Комментарий исходника

```
Utility function to check if CurrentTime is between FirstIndex and SecondIndex of CompositeSections
return true if it is
```

<a id="sym-1282685"></a>

## UAnimMontage::CalculateOffsetFromSections

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 896 · prototype

```
EAnimEventTriggerOffsets::Type UAnimMontage::CalculateOffsetFromSections(float Time) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314062)

Комментарий исходника

```
Calculates a trigger offset based on the supplied time taking into account only the montages sections
```

<a id="sym-1282686"></a>

## UAnimMontage::AddAnimCompositeSection

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 906 · prototype

```
int32 UAnimMontage::AddAnimCompositeSection(FName InSectionName,float StartPos)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314040)

Комментарий исходника

```
Add Composite section with InSectionName
returns index of added item 
returns INDEX_NONE if failed. - i.e. InSectionName is not unique
```

<a id="sym-1282687"></a>

## UAnimMontage::DeleteAnimCompositeSection

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 912 · prototype

```
bool UAnimMontage::DeleteAnimCompositeSection(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314041)

Комментарий исходника

```
Delete Composite section with InSectionName
return true if success, false otherwise
```

<a id="sym-1282688"></a>

## UAnimMontage::SortAnimCompositeSectionByPos

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 916 · prototype

```
void UAnimMontage::SortAnimCompositeSectionByPos()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314042)

Комментарий исходника

```
Sort CompositeSections in the order of StartPos
```

<a id="sym-1282689"></a>

## UAnimMontage::RefreshParentAssetData

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 919 · prototype

```
void UAnimMontage::RefreshParentAssetData()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314075)

Комментарий исходника

```
Refresh Parent Asset Data to the child
```

<a id="sym-1282690"></a>

## UAnimMontage::PropagateChanges

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 922 · prototype

```
void UAnimMontage::PropagateChanges()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314058)

Комментарий исходника

```
Propagate the changes to children
```

<a id="sym-1282691"></a>

## UAnimMontage::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 925 · prototype

```
UAnimMontage::DECLARE_MULTICAST_DELEGATE(FOnMontageChangedMulticaster)
```

Явное объявление · строки 925–925

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMontageChangedMulticaster). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1282692"></a>

## UAnimMontage::RegisterOnMontageChanged

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 932 · prototype

```
void UAnimMontage::RegisterOnMontageChanged(const FOnMontageChanged & Delegate)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314044)

Комментарий исходника

```
Registers a delegate to be called after notification has changed
```

<a id="sym-1282693"></a>

## UAnimMontage::UnregisterOnMontageChanged

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 933 · prototype

```
void UAnimMontage::UnregisterOnMontageChanged(FDelegateUserObject Unregister)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314045)

<a id="sym-1282694"></a>

## UAnimMontage::ConvertBranchingPointsToAnimNotifies

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 939 · prototype

```
void UAnimMontage::ConvertBranchingPointsToAnimNotifies()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314049)

Комментарий исходника

```
Convert all branching points to AnimNotifies
```

<a id="sym-1282695"></a>

## UAnimMontage::RefreshBranchingPointMarkers

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 941 · prototype

```
void UAnimMontage::RefreshBranchingPointMarkers()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314050)

Комментарий исходника

```
Recreate BranchingPoint markers from AnimNotifies marked 'BranchingPoints'
```

<a id="sym-1282696"></a>

## UAnimMontage::AddBranchingPointMarker

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 942 · prototype

```
void UAnimMontage::AddBranchingPointMarker(FBranchingPointMarker Marker,TMap<float,FAnimNotifyEvent * > & TriggerTimes)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314053)

<a id="sym-1282697"></a>

## UAnimMontage::FindFirstBranchingPointMarker

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 954 · prototype

```
const FBranchingPointMarker * UAnimMontage::FindFirstBranchingPointMarker(float StartTrackPos,float EndTrackPos) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314054)

Комментарий исходника

```
Find first branching point marker between track positions
```

<a id="sym-1282698"></a>

## UAnimMontage::FilterOutNotifyBranchingPoints

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 958 · prototype

```
void UAnimMontage::FilterOutNotifyBranchingPoints(TArray<const FAnimNotifyEvent * > & InAnimNotifies)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314055)

Комментарий исходника

```
Filter out notifies from array that are marked as 'BranchingPoints'
```

<a id="sym-1282699"></a>

## UAnimMontage::FilterOutNotifyBranchingPoints

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 961 · prototype

```
void UAnimMontage::FilterOutNotifyBranchingPoints(TArray<FAnimNotifyEventReference> & InAnimNotifies)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314056)

Комментарий исходника

```
Filter out notifies from array that are marked as 'BranchingPoints'
```

<a id="sym-1282700"></a>

## UAnimMontage::CanUseMarkerSync

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 963 · function

```
bool UAnimMontage::CanUseMarkerSync() const
```

AST · строки 963–963

```
963 Возвращает MarkerData.AuthoredSyncMarkers.Num() > 0
```

<a id="sym-1282701"></a>

## UAnimMontage::CollectMarkers

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 966 · prototype

```
void UAnimMontage::CollectMarkers()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314078)

Комментарий исходника

```
update markers
```

<a id="sym-1282702"></a>

## UAnimMontage::InvalidateRecursiveAsset

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 969 · prototype

```
void UAnimMontage::InvalidateRecursiveAsset()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314081)

Комментарий исходника

```
~Begin UAnimCompositeBase Interface
```

<a id="sym-1282703"></a>

## UAnimMontage::ContainRecursive

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 970 · prototype

```
bool UAnimMontage::ContainRecursive(TArray<UAnimCompositeBase * > & CurrentAccumulatedList)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314082)

<a id="sym-1282704"></a>

## UAnimMontage::SetCompositeLength

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 971 · prototype

```
void UAnimMontage::SetCompositeLength(float InLength)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314083)

<a id="sym-1282705"></a>

## UAnimMontage::PopulateWithExistingModel

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 973 · prototype

```
void UAnimMontage::PopulateWithExistingModel(TScriptInterface<IAnimationDataModel> ExistingDataModel)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314137)

<a id="sym-1282706"></a>

## UAnimMontage::CreateSlotAnimationAsDynamicMontage

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 978 · prototype

```
UAnimMontage * UAnimMontage::CreateSlotAnimationAsDynamicMontage(UAnimSequenceBase * Asset,FName SlotNodeName,float BlendInTime=0.25f,float BlendOutTime=0.25f,float InPlayRate=1.f,int32 LoopCount=1,float BlendOutTriggerTime=-1.f,float InTimeToStartMontageAt=0.f)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314132)

Комментарий исходника

```
Utility function to create dynamic montage from AnimSequence
```

<a id="sym-1282707"></a>

## UAnimMontage::CreateSlotAnimationAsDynamicMontage_WithBlendSettings

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 982 · prototype

```
UAnimMontage * UAnimMontage::CreateSlotAnimationAsDynamicMontage_WithBlendSettings(UAnimSequenceBase * Asset,FName SlotNodeName,const FMontageBlendSettings & BlendInSettings,const FMontageBlendSettings & BlendOutSettings,float InPlayRate=1.f,int32 LoopCount=1,float InBlendOutTriggerTime=-1.f)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314134)

Комментарий исходника

```
Utility function to create dynamic montage from AnimSequence with blend in settings
```

<a id="sym-1282708"></a>

## UAnimMontage::CreateSlotAnimationAsDynamicMontage_WithFractionalLoops

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 985 · prototype

```
UAnimMontage * UAnimMontage::CreateSlotAnimationAsDynamicMontage_WithFractionalLoops(UAnimSequenceBase * Asset,FName SlotNodeName,float BlendInTime=0.25f,float BlendOutTime=0.25f,float LoopCount=1.0f,float BlendOutTriggerTime=-1.f)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314133)

Комментарий исходника

```
Utility function to create dynamic montage from AnimSequence
```

<a id="sym-1282709"></a>

## UAnimMontage::BakeTimeStretchCurve

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 1000 · prototype

```
void UAnimMontage::BakeTimeStretchCurve()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314136)

<a id="sym-1282710"></a>

## UAnimMontage::UpdateCommonTargetFrameRate

Source/Runtime/Engine/Classes/Animation/AnimMontage.h, строка 1002 · prototype

```
void UAnimMontage::UpdateCommonTargetFrameRate()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314138)

Комментарий исходника

```
~End Time Stretch Curve
```

<a id="sym-1282711"></a>

## FMontageEvaluationState::FMontageEvaluationState

Source/Runtime/Engine/Classes/Animation/AnimMontageEvaluationState.h, строка 9 · function

```
FMontageEvaluationState::FMontageEvaluationState(UAnimMontage * InMontage,float InPosition,FDeltaTimeRecord InDeltaTimeRecord,bool bInIsPlaying,bool bInIsActive,const FAlphaBlend & InBlendInfo,const UBlendProfile * InActiveBlendProfile,float InBlendStartAlpha)
```

AST · строки 9–19

```
10 Инициализирует — : Montage(InMontage) , BlendInfo(InBlendInfo) , ActiveBlendProfile(InActiveBlendProfile) , MontagePosition(InPosition) , DeltaTimeRecord(InDeltaTimeRecord) , BlendStartAlpha(InBlendStartAlpha) , bIsPlaying(bInIsPlaying) , bIsActive(bInIsActive)
18 Пустое тело функции.
```

<a id="sym-1282712"></a>

## FAnimNodeAlphaOptions::Update

Source/Runtime/Engine/Classes/Animation/AnimNodeAlphaOptions.h, строка 17 · function

```
bool FAnimNodeAlphaOptions::Update(AnimNodeType & InAnimNode,const FAnimationUpdateContext & InContext)
```

AST · строки 17–40

```
20 Выбор ветви — switch (InAnimNode.AlphaInputType)
22   Ветка EAnimAlphaInputType::Float
23     Записывает в InAnimNode.ActualAlpha значение InAnimNode.AlphaScaleBias.ApplyTo(InAnimNode.AlphaScaleBiasClamp.ApplyTo(InAnimNode.Alpha, InContext.GetDeltaTime()))
24     Выходит из ближайшего цикла или switch — break;
25   Ветка EAnimAlphaInputType::Bool
26     Записывает в InAnimNode.ActualAlpha значение InAnimNode.AlphaBoolBlend.ApplyTo(InAnimNode.bAlphaBoolEnabled, InContext.GetDeltaTime())
27     Выходит из ближайшего цикла или switch — break;
28   Ветка EAnimAlphaInputType::Curve
29     Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(InContext.AnimInstanceProxy->GetAnimInstanceObject()))
31       Записывает в InAnimNode.ActualAlpha значение InAnimNode.AlphaScaleBiasClamp.ApplyTo(AnimInstance->GetCurveValue(InAnimNode.AlphaCurveName), InContext.GetDeltaTime())
33     Выходит из ближайшего цикла или switch — break;
34 Операция — ;
37 Записывает в InAnimNode.ActualAlpha значение FMath::Clamp<float>(InAnimNode.ActualAlpha, 0.f, 1.f)
39 Возвращает FAnimWeight::IsRelevant(InAnimNode.ActualAlpha)
```

<a id="sym-1282713"></a>

## FAnimationUpdateSharedContext::FAnimationUpdateSharedContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 37 · prototype

```
FAnimationUpdateSharedContext::FAnimationUpdateSharedContext()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282714"></a>

## FAnimationUpdateSharedContext::FAnimationUpdateSharedContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 40 · prototype

```
FAnimationUpdateSharedContext::FAnimationUpdateSharedContext(FAnimationUpdateSharedContext &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1282715"></a>

## FAnimationUpdateSharedContext::operator =

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 41 · prototype

```
FAnimationUpdateSharedContext & FAnimationUpdateSharedContext::operator =(const FAnimationUpdateSharedContext &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1282716"></a>

## FAnimationUpdateSharedContext::CopyForCachedUpdate

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 46 · function

```
void FAnimationUpdateSharedContext::CopyForCachedUpdate(FAnimationUpdateSharedContext & Source)
```

Передаёт управление MessageStack.CopyForCachedUpdate с аргументами Source.MessageStack. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает MessageStack.CopyForCachedUpdate(Source.MessageStack)
```

<a id="sym-1282717"></a>

## FAnimationBaseContext::FAnimationBaseContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 60 · prototype

```
FAnimationBaseContext::FAnimationBaseContext()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314143)

<a id="sym-1282718"></a>

## FAnimationBaseContext::FAnimationBaseContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 64 · prototype

```
FAnimationBaseContext::FAnimationBaseContext(UAnimInstance * InAnimInstance)
```

Комментарий исходника

```
DEPRECATED - Please use constructor that uses an FAnimInstanceProxy*
```

<a id="sym-1282719"></a>

## FAnimationBaseContext::FAnimationBaseContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 66 · prototype

```
FAnimationBaseContext::FAnimationBaseContext(FAnimInstanceProxy * InAnimInstanceProxy,FAnimationUpdateSharedContext * InSharedContext=nullptr)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314144)

<a id="sym-1282720"></a>

## FAnimationBaseContext::FAnimationBaseContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 70 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAnimationBaseContext::FAnimationBaseContext(FAnimationBaseContext &&)
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282721"></a>

## FAnimationBaseContext::FAnimationBaseContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 71 · prototype

```
FAnimationBaseContext::FAnimationBaseContext(const FAnimationBaseContext &)
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282722"></a>

## FAnimationBaseContext::operator =

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 72 · prototype

```
FAnimationBaseContext & FAnimationBaseContext::operator =(FAnimationBaseContext &&)
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1282723"></a>

## FAnimationBaseContext::operator =

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 73 · prototype

```
FAnimationBaseContext & FAnimationBaseContext::operator =(const FAnimationBaseContext &)
```

Явное объявление · строки 73–73

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1282724"></a>

## FAnimationBaseContext::GetAnimClass

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 79 · prototype

```
IAnimClassInterface * FAnimationBaseContext::GetAnimClass() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314145)

Комментарий исходника

```
Get the Blueprint IAnimClassInterface associated with this context, if there is one.
Note: This can return NULL, so check the result.
```

<a id="sym-1282725"></a>

## FAnimationBaseContext::GetAnimInstanceObject

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 82 · prototype

```
UObject * FAnimationBaseContext::GetAnimInstanceObject() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314146)

Комментарий исходника

```
Get the anim instance associated with the current proxy
```

<a id="sym-1282726"></a>

## FAnimationBaseContext::GetAnimBlueprint

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 87 · prototype

```
UAnimBlueprint * FAnimationBaseContext::GetAnimBlueprint() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314147)

Комментарий исходника

```
Get the AnimBlueprint associated with this context, if there is one.
Note: This can return NULL, so check the result.
```

<a id="sym-1282727"></a>

## FAnimationBaseContext::GetMessage

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 92 · function

```
TGraphMessageType * FAnimationBaseContext::GetMessage() const
```

AST · строки 92–107

```
94 Если (ensure(SharedContext != nullptr))
96   Объявляет — TGraphMessageType* Message = nullptr;
98   Вызывает SharedContext->MessageStack.TopMessage<TGraphMessageType>([&Message](TGraphMessageType& InMessage) { Message = &InMessage; })
103   Возвращает Message
106 Возвращает nullptr
```

<a id="sym-1282728"></a>

## FAnimationBaseContext::GetMessage::__anon0a19f5e50102

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 99 · function

```
FAnimationBaseContext::GetMessage::__anon0a19f5e50102(TGraphMessageType& InMessage)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [&Message]
100 Записывает в Message значение &InMessage
```

<a id="sym-1282729"></a>

## FAnimationBaseContext::FindMessage

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 111 · function

```
TGraphMessageType * FAnimationBaseContext::FindMessage(TFunctionRef<bool (TGraphMessageType &)> InFunction) const
```

AST · строки 111–130

```
113 Если (ensure(SharedContext != nullptr))
115   Объявляет — TGraphMessageType* Message = nullptr;
116   Вызывает SharedContext->MessageStack.ForEachMessage<TGraphMessageType>([&Message, &InFunction](TGraphMessageType& InMessage) { if (InFunction(InMessage)) { Message = &InMessage; return UE::Anim::FMessageStack::EEnumerate::Stop; } return UE::Anim::FMessageStack::EEnumerate::Continue; })
126   Возвращает Message
129 Возвращает nullptr
```

<a id="sym-1282730"></a>

## FAnimationBaseContext::FindMessage::__anon0a19f5e50202

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 117 · function

```
FAnimationBaseContext::FindMessage::__anon0a19f5e50202(TGraphMessageType& InMessage)
```

Лямбда AST · строки 117–124

```
116 Захват лямбды — [&Message, &InFunction]
118 Если (InFunction(InMessage))
120   Записывает в Message значение &InMessage
121   Возвращает UE::Anim::FMessageStack::EEnumerate::Stop
123 Возвращает UE::Anim::FMessageStack::EEnumerate::Continue
```

<a id="sym-1282731"></a>

## FAnimationBaseContext::GetMessageChecked

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 134 · function

```
TGraphMessageType & FAnimationBaseContext::GetMessageChecked() const
```

Границы Ctags · строки 134–148

```
136 Вызывает check(SharedContext != nullptr)
138 Объявляет — TGraphMessageType* Message = nullptr;
140 Вызывает SharedContext->MessageStack.TopMessage<TGraphMessageType>([&Message](TGraphMessageType& InMessage) { Message = &InMessage; })
145 Вызывает check(Message != nullptr)
147 Возвращает *Message
```

<a id="sym-1282732"></a>

## FAnimationBaseContext::GetMessageChecked::__anon0a19f5e50302

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 141 · function

```
FAnimationBaseContext::GetMessageChecked::__anon0a19f5e50302(TGraphMessageType& InMessage)
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — [&Message]
142 Записывает в Message значение &InMessage
```

<a id="sym-1282733"></a>

## FAnimationBaseContext::SetNodeId

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 150 · function

```
void FAnimationBaseContext::SetNodeId(int32 InNodeId)
```

AST · строки 150–154

```
152 Записывает в PreviousNodeId значение CurrentNodeId
153 Записывает в CurrentNodeId значение InNodeId
```

<a id="sym-1282734"></a>

## FAnimationBaseContext::SetNodeIds

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 156 · function

```
void FAnimationBaseContext::SetNodeIds(const FAnimationBaseContext & InContext)
```

AST · строки 156–160

```
158 Записывает в CurrentNodeId значение InContext.CurrentNodeId
159 Записывает в PreviousNodeId значение InContext.PreviousNodeId
```

<a id="sym-1282735"></a>

## FAnimationBaseContext::GetCurrentNodeId

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 163 · function

```
int32 FAnimationBaseContext::GetCurrentNodeId() const
```

AST · строки 163–163

```
163 Возвращает CurrentNodeId
```

<a id="sym-1282736"></a>

## FAnimationBaseContext::GetPreviousNodeId

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 166 · function

```
int32 FAnimationBaseContext::GetPreviousNodeId() const
```

AST · строки 166–166

```
166 Возвращает PreviousNodeId
```

<a id="sym-1282737"></a>

## FAnimationBaseContext::IsActive

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 169 · function

```
bool FAnimationBaseContext::IsActive() const
```

AST · строки 169–169

```
169 Возвращает bIsActive
```

<a id="sym-1282738"></a>

## FAnimationBaseContext::LogMessageInternal

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 185 · prototype

```
void FAnimationBaseContext::LogMessageInternal(FName InLogType,const TSharedRef<FTokenizedMessage> & InMessage) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314148)

Комментарий исходника

```
Interface for node contexts to register log messages with the proxy
```

<a id="sym-1282739"></a>

## FAnimationInitializeContext::FAnimationInitializeContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 193 · function

```
FAnimationInitializeContext::FAnimationInitializeContext(FAnimInstanceProxy * InAnimInstanceProxy,FAnimationUpdateSharedContext * InSharedContext=nullptr)
```

AST · строки 193–196

```
194 Инициализирует — : FAnimationBaseContext(InAnimInstanceProxy, InSharedContext)
195 Пустое тело функции.
```

<a id="sym-1282740"></a>

## FAnimationCacheBonesContext::FAnimationCacheBonesContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 206 · function

```
FAnimationCacheBonesContext::FAnimationCacheBonesContext(FAnimInstanceProxy * InAnimInstanceProxy)
```

AST · строки 206–209

```
207 Инициализирует — : FAnimationBaseContext(InAnimInstanceProxy)
208 Пустое тело функции.
```

<a id="sym-1282741"></a>

## FAnimationCacheBonesContext::WithNodeId

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 211 · function

```
FAnimationCacheBonesContext FAnimationCacheBonesContext::WithNodeId(int32 InNodeId) const
```

AST · строки 211–216

```
213 Объявляет — FAnimationCacheBonesContext Result(*this);
214 Вызывает Result.SetNodeId(InNodeId)
215 Возвращает Result
```

<a id="sym-1282742"></a>

## FAnimationUpdateContext::FAnimationUpdateContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 229 · function

```
FAnimationUpdateContext::FAnimationUpdateContext(FAnimInstanceProxy * InAnimInstanceProxy=nullptr)
```

AST · строки 229–235

```
230 Инициализирует — : FAnimationBaseContext(InAnimInstanceProxy) , CurrentWeight(1.0f) , RootMotionWeightModifier(1.0f) , DeltaTime(0.0f)
234 Пустое тело функции.
```

<a id="sym-1282743"></a>

## FAnimationUpdateContext::FAnimationUpdateContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 237 · function

```
FAnimationUpdateContext::FAnimationUpdateContext(FAnimInstanceProxy * InAnimInstanceProxy,float InDeltaTime,FAnimationUpdateSharedContext * InSharedContext=nullptr)
```

AST · строки 237–243

```
238 Инициализирует — : FAnimationBaseContext(InAnimInstanceProxy, InSharedContext) , CurrentWeight(1.0f) , RootMotionWeightModifier(1.0f) , DeltaTime(InDeltaTime)
242 Пустое тело функции.
```

<a id="sym-1282744"></a>

## FAnimationUpdateContext::FAnimationUpdateContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 246 · function

```
FAnimationUpdateContext::FAnimationUpdateContext(const FAnimationUpdateContext & Copy,FAnimInstanceProxy * InAnimInstanceProxy)
```

AST · строки 246–254

```
247 Инициализирует — : FAnimationBaseContext(InAnimInstanceProxy, Copy.SharedContext) , CurrentWeight(Copy.CurrentWeight) , RootMotionWeightModifier(Copy.RootMotionWeightModifier) , DeltaTime(Copy.DeltaTime)
252 Записывает в CurrentNodeId значение Copy.CurrentNodeId
253 Записывает в PreviousNodeId значение Copy.PreviousNodeId
```

<a id="sym-1282745"></a>

## FAnimationUpdateContext::WithOtherProxy

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 257 · function

```
FAnimationUpdateContext FAnimationUpdateContext::WithOtherProxy(FAnimInstanceProxy * InAnimInstanceProxy) const
```

Возвращает результат FAnimationUpdateContext с аргументами *this, InAnimInstanceProxy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает FAnimationUpdateContext(*this, InAnimInstanceProxy)
```

<a id="sym-1282746"></a>

## FAnimationUpdateContext::WithOtherSharedContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 262 · function

```
FAnimationUpdateContext FAnimationUpdateContext::WithOtherSharedContext(FAnimationUpdateSharedContext * InSharedContext) const
```

AST · строки 262–271

```
264 Объявляет — FAnimationUpdateContext Result(*this);
265 Записывает в Result.SharedContext значение InSharedContext
270 Возвращает Result
```

<a id="sym-1282747"></a>

## FAnimationUpdateContext::AsInactive

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 273 · function

```
FAnimationUpdateContext FAnimationUpdateContext::AsInactive() const
```

AST · строки 273–279

```
275 Объявляет — FAnimationUpdateContext Result(*this);
276 Записывает в Result.bIsActive значение false
278 Возвращает Result
```

<a id="sym-1282748"></a>

## FAnimationUpdateContext::FractionalWeight

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 281 · function

```
FAnimationUpdateContext FAnimationUpdateContext::FractionalWeight(float WeightMultiplier) const
```

AST · строки 281–287

```
283 Объявляет — FAnimationUpdateContext Result(*this);
284 Записывает в Result.CurrentWeight значение CurrentWeight * WeightMultiplier
286 Возвращает Result
```

<a id="sym-1282749"></a>

## FAnimationUpdateContext::FractionalWeightAndRootMotion

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 289 · function

```
FAnimationUpdateContext FAnimationUpdateContext::FractionalWeightAndRootMotion(float WeightMultiplier,float RootMotionMultiplier) const
```

AST · строки 289–296

```
291 Объявляет — FAnimationUpdateContext Result(*this);
292 Записывает в Result.CurrentWeight значение CurrentWeight * WeightMultiplier
293 Записывает в Result.RootMotionWeightModifier значение RootMotionWeightModifier * RootMotionMultiplier
295 Возвращает Result
```

<a id="sym-1282750"></a>

## FAnimationUpdateContext::FractionalWeightAndTime

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 298 · function

```
FAnimationUpdateContext FAnimationUpdateContext::FractionalWeightAndTime(float WeightMultiplier,float TimeMultiplier) const
```

AST · строки 298–304

```
300 Объявляет — FAnimationUpdateContext Result(*this);
301 Записывает в Result.DeltaTime значение DeltaTime * TimeMultiplier
302 Записывает в Result.CurrentWeight значение CurrentWeight * WeightMultiplier
303 Возвращает Result
```

<a id="sym-1282751"></a>

## FAnimationUpdateContext::FractionalWeightTimeAndRootMotion

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 306 · function

```
FAnimationUpdateContext FAnimationUpdateContext::FractionalWeightTimeAndRootMotion(float WeightMultiplier,float TimeMultiplier,float RootMotionMultiplier) const
```

AST · строки 306–314

```
308 Объявляет — FAnimationUpdateContext Result(*this);
309 Записывает в Result.DeltaTime значение DeltaTime * TimeMultiplier
310 Записывает в Result.CurrentWeight значение CurrentWeight * WeightMultiplier
311 Записывает в Result.RootMotionWeightModifier значение RootMotionWeightModifier * RootMotionMultiplier
313 Возвращает Result
```

<a id="sym-1282752"></a>

## FAnimationUpdateContext::WithNodeId

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 316 · function

```
FAnimationUpdateContext FAnimationUpdateContext::WithNodeId(int32 InNodeId) const
```

AST · строки 316–321

```
318 Объявляет — FAnimationUpdateContext Result(*this);
319 Вызывает Result.SetNodeId(InNodeId)
320 Возвращает Result
```

<a id="sym-1282753"></a>

## FAnimationUpdateContext::GetSharedContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 324 · function

```
FAnimationUpdateSharedContext * FAnimationUpdateContext::GetSharedContext() const
```

AST · строки 324–327

```
326 Возвращает SharedContext
```

<a id="sym-1282754"></a>

## FAnimationUpdateContext::GetFinalBlendWeight

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 330 · function

```
float FAnimationUpdateContext::GetFinalBlendWeight() const
```

AST · строки 330–330

```
330 Возвращает CurrentWeight
```

<a id="sym-1282755"></a>

## FAnimationUpdateContext::GetRootMotionWeightModifier

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 333 · function

```
float FAnimationUpdateContext::GetRootMotionWeightModifier() const
```

AST · строки 333–333

```
333 Возвращает RootMotionWeightModifier
```

<a id="sym-1282756"></a>

## FAnimationUpdateContext::GetDeltaTime

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 336 · function

```
float FAnimationUpdateContext::GetDeltaTime() const
```

AST · строки 336–336

```
336 Возвращает DeltaTime
```

<a id="sym-1282757"></a>

## FAnimationUpdateContext::LogMessage

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 339 · function

```
void FAnimationUpdateContext::LogMessage(const TSharedRef<FTokenizedMessage> & InMessage) const
```

Передаёт управление LogMessageInternal с аргументами "Update", InMessage. Сам вызов записан как отдельная инструкция.

AST · строки 339–339

```
339 Вызывает LogMessageInternal("Update", InMessage)
```

<a id="sym-1282758"></a>

## FAnimationUpdateContext::LogMessage

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 340 · function

```
void FAnimationUpdateContext::LogMessage(EMessageSeverity::Type InSeverity,FText InMessage) const
```

AST · строки 340–340

```
340 Вызывает LogMessage(FTokenizedMessage::Create(InSeverity, InMessage))
```

<a id="sym-1282759"></a>

## FPoseContext::FPoseContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 357 · function

```
FPoseContext::FPoseContext(FAnimInstanceProxy * InAnimInstanceProxy,bool bInExpectsAdditivePose=false)
```

AST · строки 357–362

```
358 Инициализирует — : FAnimationBaseContext(InAnimInstanceProxy) , bExpectsAdditivePose(bInExpectsAdditivePose)
361 Вызывает InitializeImpl(InAnimInstanceProxy)
```

<a id="sym-1282760"></a>

## FPoseContext::FPoseContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 365 · function

```
FPoseContext::FPoseContext(const FPoseContext & SourceContext,bool bInOverrideExpectsAdditivePose=false)
```

AST · строки 365–373

```
366 Инициализирует — : FAnimationBaseContext(SourceContext.AnimInstanceProxy) , bExpectsAdditivePose(SourceContext.bExpectsAdditivePose || bInOverrideExpectsAdditivePose)
369 Вызывает InitializeImpl(SourceContext.AnimInstanceProxy)
371 Записывает в CurrentNodeId значение SourceContext.CurrentNodeId
372 Записывает в PreviousNodeId значение SourceContext.PreviousNodeId
```

<a id="sym-1282761"></a>

## FPoseContext::FPoseContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 376 · function

```
FPoseContext::FPoseContext(const FBoneContainer & InRequiredBones,bool bInExpectsAdditivePose=false)
```

AST · строки 376–383

```
377 Инициализирует — : FAnimationBaseContext() , bExpectsAdditivePose(bInExpectsAdditivePose)
380 Вызывает checkSlow(InRequiredBones.IsValid())
381 Вызывает Pose.SetBoneContainer(&InRequiredBones)
382 Вызывает Curve.InitFrom(InRequiredBones)
```

<a id="sym-1282762"></a>

## FPoseContext::LogMessage

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 386 · function

```
void FPoseContext::LogMessage(const TSharedRef<FTokenizedMessage> & InMessage) const
```

Передаёт управление LogMessageInternal с аргументами "Evaluate", InMessage. Сам вызов записан как отдельная инструкция.

AST · строки 386–386

```
386 Вызывает LogMessageInternal("Evaluate", InMessage)
```

<a id="sym-1282763"></a>

## FPoseContext::LogMessage

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 387 · function

```
void FPoseContext::LogMessage(EMessageSeverity::Type InSeverity,FText InMessage) const
```

AST · строки 387–387

```
387 Вызывает LogMessage(FTokenizedMessage::Create(InSeverity, InMessage))
```

<a id="sym-1282764"></a>

## FPoseContext::ResetToRefPose

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 389 · function

```
void FPoseContext::ResetToRefPose()
```

AST · строки 389–399

```
391 Если (bExpectsAdditivePose)
393   Вызывает Pose.ResetToAdditiveIdentity()
395 Иначе
397   Вызывает Pose.ResetToRefPose()
```

<a id="sym-1282765"></a>

## FPoseContext::ResetToAdditiveIdentity

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 401 · function

```
void FPoseContext::ResetToAdditiveIdentity()
```

Передаёт управление Pose.ResetToAdditiveIdentity без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 401–404

```
403 Вызывает Pose.ResetToAdditiveIdentity()
```

<a id="sym-1282766"></a>

## FPoseContext::ContainsNaN

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 406 · function

```
bool FPoseContext::ContainsNaN() const
```

Возвращает результат Pose.ContainsNaN без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает Pose.ContainsNaN()
```

<a id="sym-1282767"></a>

## FPoseContext::IsNormalized

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 411 · function

```
bool FPoseContext::IsNormalized() const
```

Возвращает результат Pose.IsNormalized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–414

```
413 Возвращает Pose.IsNormalized()
```

<a id="sym-1282768"></a>

## FPoseContext::operator =

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 416 · function

```
FPoseContext & FPoseContext::operator =(const FPoseContext & Other)
```

Границы Ctags · строки 416–428

```
418 Если (AnimInstanceProxy != Other.AnimInstanceProxy)
420   Вызывает InitializeImpl(AnimInstanceProxy)
423 Записывает в Pose значение Other.Pose
424 Записывает в Curve значение Other.Curve
425 Записывает в CustomAttributes значение Other.CustomAttributes
426 Записывает в bExpectsAdditivePose значение Other.bExpectsAdditivePose
427 Возвращает *this
```

<a id="sym-1282769"></a>

## FPoseContext::ExpectsAdditivePose

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 431 · function

```
bool FPoseContext::ExpectsAdditivePose() const
```

AST · строки 431–431

```
431 Возвращает bExpectsAdditivePose
```

<a id="sym-1282770"></a>

## FPoseContext::InitializeImpl

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 434 · prototype

```
void FPoseContext::InitializeImpl(FAnimInstanceProxy * InAnimInstanceProxy)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314149)

<a id="sym-1282771"></a>

## FScopedExpectsAdditiveOverride::FScopedExpectsAdditiveOverride

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 444 · function

```
FScopedExpectsAdditiveOverride::FScopedExpectsAdditiveOverride(FPoseContext & InContext,bool bInExpectsAdditive)
```

AST · строки 444–449

```
445 Инициализирует — : Context(InContext)
447 Записывает в bPreviousValue значение Context.ExpectsAdditivePose()
448 Записывает в Context.bExpectsAdditivePose значение bInExpectsAdditive
```

<a id="sym-1282772"></a>

## FScopedExpectsAdditiveOverride::~FScopedExpectsAdditiveOverride

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 451 · function

```
FScopedExpectsAdditiveOverride::~FScopedExpectsAdditiveOverride()
```

Выполняет присваивание Context.bExpectsAdditivePose из bPreviousValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 451–454

```
453 Записывает в Context.bExpectsAdditivePose значение bPreviousValue
```

<a id="sym-1282773"></a>

## FComponentSpacePoseContext::FComponentSpacePoseContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 472 · function

```
FComponentSpacePoseContext::FComponentSpacePoseContext(FAnimInstanceProxy * InAnimInstanceProxy)
```

AST · строки 472–476

```
473 Инициализирует — : FAnimationBaseContext(InAnimInstanceProxy)
474 Пустое тело функции.
```

<a id="sym-1282774"></a>

## FComponentSpacePoseContext::FComponentSpacePoseContext

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 479 · function

```
FComponentSpacePoseContext::FComponentSpacePoseContext(const FComponentSpacePoseContext & SourceContext)
```

AST · строки 479–486

```
480 Инициализирует — : FAnimationBaseContext(SourceContext.AnimInstanceProxy)
484 Записывает в CurrentNodeId значение SourceContext.CurrentNodeId
485 Записывает в PreviousNodeId значение SourceContext.PreviousNodeId
```

<a id="sym-1282775"></a>

## FComponentSpacePoseContext::operator =

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 489 · prototype

```
FComponentSpacePoseContext & FComponentSpacePoseContext::operator =(const FComponentSpacePoseContext &)
```

Явное объявление · строки 489–489

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1282776"></a>

## FComponentSpacePoseContext::LogMessage

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 492 · function

```
void FComponentSpacePoseContext::LogMessage(const TSharedRef<FTokenizedMessage> & InMessage) const
```

Передаёт управление LogMessageInternal с аргументами "Evaluate", InMessage. Сам вызов записан как отдельная инструкция.

AST · строки 492–492

```
492 Вызывает LogMessageInternal("Evaluate", InMessage)
```

<a id="sym-1282777"></a>

## FComponentSpacePoseContext::LogMessage

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 493 · function

```
void FComponentSpacePoseContext::LogMessage(EMessageSeverity::Type InSeverity,FText InMessage) const
```

AST · строки 493–493

```
493 Вызывает LogMessage(FTokenizedMessage::Create(InSeverity, InMessage))
```

<a id="sym-1282778"></a>

## FComponentSpacePoseContext::ResetToRefPose

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 495 · prototype

```
void FComponentSpacePoseContext::ResetToRefPose()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314150)

<a id="sym-1282779"></a>

## FComponentSpacePoseContext::ContainsNaN

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 497 · prototype

```
bool FComponentSpacePoseContext::ContainsNaN() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314173)

<a id="sym-1282780"></a>

## FComponentSpacePoseContext::IsNormalized

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 498 · prototype

```
bool FComponentSpacePoseContext::IsNormalized() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314174)

<a id="sym-1282781"></a>

## FNodeDebugData::DebugItem::DebugItem

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 514 · function

```
FNodeDebugData::DebugItem::DebugItem(FString Data,bool bInPoseSource)
```

AST · строки 514–514

```
514 Инициализирует — : DebugData(Data), bPoseSource(bInPoseSource)
514 Пустое тело функции.
```

<a id="sym-1282782"></a>

## FNodeDebugData::FFlattenedDebugData::FFlattenedDebugData

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 544 · function

```
FNodeDebugData::FFlattenedDebugData::FFlattenedDebugData(FString Line,float AbsWeight,int32 InIndent,int32 InChainID,bool bInPoseSource)
```

AST · строки 544–544

```
544 Инициализирует — : DebugLine(Line), AbsoluteWeight(AbsWeight), Indent(InIndent), ChainID(InChainID), bPoseSource(bInPoseSource)
544 Пустое тело функции.
```

<a id="sym-1282783"></a>

## FNodeDebugData::FFlattenedDebugData::IsOnActiveBranch

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 551 · function

```
bool FNodeDebugData::FFlattenedDebugData::IsOnActiveBranch()
```

Возвращает результат FAnimWeight::IsRelevant с аргументами AbsoluteWeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–551

```
551 Возвращает FAnimWeight::IsRelevant(AbsoluteWeight)
```

<a id="sym-1282784"></a>

## FNodeDebugData::FNodeDebugData

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 554 · function

```
FNodeDebugData::FNodeDebugData(const class UAnimInstance * InAnimInstance)
```

AST · строки 554–558

```
555 Инициализирует — : AbsoluteWeight(1.f), RootNodePtr(this), AnimInstance(InAnimInstance)
557 Вызывает SaveCachePoseNodes.Reserve(ANIM_NODE_DEBUG_MAX_CACHEPOSE)
```

<a id="sym-1282785"></a>

## FNodeDebugData::FNodeDebugData

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 560 · function

```
FNodeDebugData::FNodeDebugData(const class UAnimInstance * InAnimInstance,const float AbsWeight,FString InNodeDescription,FNodeDebugData * InRootNodePtr)
```

AST · строки 560–565

```
561 Инициализирует — : AbsoluteWeight(AbsWeight) , NodeDescription(InNodeDescription) , RootNodePtr(InRootNodePtr) , AnimInstance(InAnimInstance)
565 Пустое тело функции.
```

<a id="sym-1282786"></a>

## FNodeDebugData::AddDebugItem

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 567 · prototype

```
void FNodeDebugData::AddDebugItem(FString DebugData,bool bPoseSource=false)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314175)

<a id="sym-1282787"></a>

## FNodeDebugData::BranchFlow

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 568 · prototype

```
FNodeDebugData & FNodeDebugData::BranchFlow(float BranchWeight,FString InNodeDescription=FString ())
```

[Разбор связанной реализации](symbols-1315.md#sym-1314176)

<a id="sym-1282788"></a>

## FNodeDebugData::GetCachePoseDebugData

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 569 · prototype

```
FNodeDebugData * FNodeDebugData::GetCachePoseDebugData(float GlobalWeight)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314177)

<a id="sym-1282789"></a>

## FNodeDebugData::GetNodeName

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 572 · function

```
FString FNodeDebugData::GetNodeName(Type * Node)
```

AST · строки 572–577

```
574 Объявляет — FString FinalString = FString::Printf(TEXT("%s<W:%.1f%%> %s"), *Node->StaticStruct()->GetName(), AbsoluteWeight*100.f, *NodeDescription);
575 Вызывает NodeDescription.Empty()
576 Возвращает FinalString
```

<a id="sym-1282790"></a>

## FNodeDebugData::GetFlattenedDebugData

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 579 · prototype

```
void FNodeDebugData::GetFlattenedDebugData(TArray<FFlattenedDebugData> & FlattenedDebugData,int32 Indent,int32 & ChainID)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314178)

<a id="sym-1282791"></a>

## FNodeDebugData::GetFlattenedDebugData

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 581 · function

```
TArray<FFlattenedDebugData> FNodeDebugData::GetFlattenedDebugData()
```

AST · строки 581–587

```
583 Объявляет — TArray<FFlattenedDebugData> Data;
584 Объявляет — int32 ChainID = 0;
585 Вызывает GetFlattenedDebugData(Data, 0, ChainID)
586 Возвращает Data
```

<a id="sym-1282792"></a>

## FPoseLinkBase::FPoseLinkBase

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 650 · function

```
FPoseLinkBase::FPoseLinkBase()
```

AST · строки 650–660

```
651 Инициализирует — : LinkedNode(nullptr) , LinkID(INDEX_NONE) #if WITH_EDITORONLY_DATA , SourceLinkID(INDEX_NONE) #endif #if DO_CHECK , bProcessed(false)
659 Пустое тело функции.
```

<a id="sym-1282793"></a>

## FPoseLinkBase::Initialize

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 664 · prototype

```
void FPoseLinkBase::Initialize(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314163)

<a id="sym-1282794"></a>

## FPoseLinkBase::CacheBones

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 665 · prototype

```
void FPoseLinkBase::CacheBones(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314168)

<a id="sym-1282795"></a>

## FPoseLinkBase::Update

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 666 · prototype

```
void FPoseLinkBase::Update(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314169)

<a id="sym-1282796"></a>

## FPoseLinkBase::GatherDebugData

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 667 · prototype

```
void FPoseLinkBase::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314170)

<a id="sym-1282797"></a>

## FPoseLinkBase::AttemptRelink

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 670 · prototype

```
void FPoseLinkBase::AttemptRelink(const FAnimationBaseContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314162)

Комментарий исходника

```
Try to re-establish the linked node pointer.
```

<a id="sym-1282798"></a>

## FPoseLinkBase::SetLinkNode

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 673 · prototype

```
void FPoseLinkBase::SetLinkNode(FAnimNode_Base * NewLinkNode)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314164)

Комментарий исходника

```
This only used by custom handlers, and it is advanced feature.
```

<a id="sym-1282799"></a>

## FPoseLinkBase::SetDynamicLinkNode

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 676 · prototype

```
void FPoseLinkBase::SetDynamicLinkNode(struct FPoseLinkBase * InPoseLink)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314165)

Комментарий исходника

```
This only used when dynamic linking other graphs to this one.
```

<a id="sym-1282800"></a>

## FPoseLinkBase::GetLinkNode

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 679 · prototype

```
FAnimNode_Base * FPoseLinkBase::GetLinkNode()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314166)

Комментарий исходника

```
This only used by custom handlers, and it is advanced feature.
```

<a id="sym-1282801"></a>

## FPoseLink::Evaluate

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 692 · prototype

```
void FPoseLink::Evaluate(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314171)

Комментарий исходника

```
Interface
```

<a id="sym-1282802"></a>

## FComponentSpacePoseLink::EvaluateComponentSpace

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 709 · prototype

```
void FComponentSpacePoseLink::EvaluateComponentSpace(FComponentSpacePoseContext & Output)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314172)

Комментарий исходника

```
Interface
```

<a id="sym-1282803"></a>

## FAnimNode_Base::Initialize_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 729 · prototype

```
void FAnimNode_Base::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314151)

Комментарий исходника

```
Called when the node first runs. If the node is inside a state machine or cached pose branch then this can be called multiple times. 
This can be called on any thread.
@param	Context		Context structure providing access to relevant data
```

<a id="sym-1282804"></a>

## FAnimNode_Base::CacheBones_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 737 · prototype

```
void FAnimNode_Base::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314152)

Комментарий исходника

```
Called to cache any bones that this node needs to track (e.g. in a FBoneReference). 
This is usually called at startup when LOD switches occur.
This can be called on any thread.
@param	Context		Context structure providing access to relevant data
```

<a id="sym-1282805"></a>

## FAnimNode_Base::Update_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 746 · prototype

```
void FAnimNode_Base::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314153)

Комментарий исходника

```
Called to update the state of the graph relative to this node.
Generally this should configure any weights (etc.) that could affect the poses that
will need to be evaluated. This function is what usually executes EvaluateGraphExposedInputs.
This can be called on any thread.
@param	Context		Context structure providing access to relevant data
```

<a id="sym-1282806"></a>

## FAnimNode_Base::Evaluate_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 754 · prototype

```
void FAnimNode_Base::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314154)

Комментарий исходника

```
Called to evaluate local-space bones transforms according to the weights set up in Update().
You should implement either Evaluate or EvaluateComponentSpace, but not both of these.
This can be called on any thread.
@param	Output		Output structure to write pose or curve data to. Also provides access to relevant data as a context.
```

<a id="sym-1282807"></a>

## FAnimNode_Base::EvaluateComponentSpace_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 762 · prototype

```
void FAnimNode_Base::EvaluateComponentSpace_AnyThread(FComponentSpacePoseContext & Output)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314155)

Комментарий исходника

```
Called to evaluate component-space bone transforms according to the weights set up in Update().
You should implement either Evaluate or EvaluateComponentSpace, but not both of these.
This can be called on any thread.
@param	Output		Output structure to write pose or curve data to. Also provides access to relevant data as a context.
```

<a id="sym-1282808"></a>

## FAnimNode_Base::GatherDebugData

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 769 · function

```
void FAnimNode_Base::GatherDebugData(FNodeDebugData & DebugData)
```

AST · строки 769–772

```
771 Вызывает DebugData.AddDebugItem(FString::Printf(TEXT("Non Overriden GatherDebugData! (%s)"), *DebugData.GetNodeName(this)))
```

<a id="sym-1282809"></a>

## FAnimNode_Base::CanUpdateInWorkerThread

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 779 · function

```
bool FAnimNode_Base::CanUpdateInWorkerThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 779–779

```
779 Возвращает true
```

<a id="sym-1282810"></a>

## FAnimNode_Base::HasPreUpdate

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 787 · function

```
bool FAnimNode_Base::HasPreUpdate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 787–787

```
787 Возвращает false
```

<a id="sym-1282811"></a>

## FAnimNode_Base::PreUpdate

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 790 · function

```
void FAnimNode_Base::PreUpdate(const UAnimInstance * InAnimInstance)
```

AST · строки 790–790

```
790 Пустое тело функции.
```

<a id="sym-1282812"></a>

## FAnimNode_Base::NeedsDynamicReset

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 798 · function

```
bool FAnimNode_Base::NeedsDynamicReset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 798–798

```
798 Возвращает false
```

<a id="sym-1282813"></a>

## FAnimNode_Base::ResetDynamics

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 801 · prototype

```
void FAnimNode_Base::ResetDynamics(ETeleportType InTeleportType)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314158)

Комментарий исходника

```
Called to help dynamics-based updates to recover correctly from large movements/teleports
```

<a id="sym-1282814"></a>

## FAnimNode_Base::PostCompile

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 804 · function

```
void FAnimNode_Base::PostCompile(const class USkeleton * InSkeleton)
```

AST · строки 804–804

```
804 Пустое тело функции.
```

<a id="sym-1282815"></a>

## FAnimNode_Base::NeedsOnInitializeAnimInstance

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 811 · function

```
bool FAnimNode_Base::NeedsOnInitializeAnimInstance() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 811–811

```
811 Возвращает false
```

<a id="sym-1282816"></a>

## FAnimNode_Base::~FAnimNode_Base

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 813 · prototype

```
FAnimNode_Base::~FAnimNode_Base()
```

Явное объявление · строки 813–813

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282817"></a>

## FAnimNode_Base::ResetDynamics

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 817 · function

```
void FAnimNode_Base::ResetDynamics()
```

AST · строки 817–817

```
817 Пустое тело функции.
```

<a id="sym-1282818"></a>

## FAnimNode_Base::GetEvaluateGraphExposedInputs

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 820 · prototype

```
const FExposedValueHandler & FAnimNode_Base::GetEvaluateGraphExposedInputs() const
```

Комментарий исходника

```
The default handler for graph-exposed inputs:
```

<a id="sym-1282819"></a>

## FAnimNode_Base::GetNodeIndex

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 823 · function

```
int32 FAnimNode_Base::GetNodeIndex() const
```

AST · строки 823–827

```
825 Вызывает check(NodeData)
826 Возвращает NodeData->GetNodeIndex()
```

<a id="sym-1282820"></a>

## FAnimNode_Base::GetAnimClassInterface

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 830 · function

```
const IAnimClassInterface * FAnimNode_Base::GetAnimClassInterface() const
```

AST · строки 830–834

```
832 Вызывает check(NodeData)
833 Возвращает &NodeData->GetAnimClassInterface()
```

<a id="sym-1282821"></a>

## FAnimNode_Base::GetData

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 839 · function

```
const DataType & FAnimNode_Base::GetData(UE::Anim::FNodeDataId InId,const UObject * InObject=nullptr) const
```

Границы Ctags · строки 839–854

```
841 Ветка препроцессора — #if WITH_EDITORONLY_DATA
842   Если (NodeData)
844     Возвращает *static_cast<const DataType*>(NodeData->GetData(InId, this, InObject))
846   Иначе
848     Возвращает *InId.GetProperty()->ContainerPtrToValuePtr<const DataType>(this)
850   Ветка препроцессора — #else
851     Вызывает check(NodeData)
852     Возвращает *static_cast<const DataType*>(NodeData->GetData(InId, this, InObject))
```

<a id="sym-1282822"></a>

## FAnimNode_Base::GetMutableData

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 861 · function

```
DataType & FAnimNode_Base::GetMutableData(UE::Anim::FNodeDataId InId,UObject * InObject=nullptr)
```

Границы Ctags · строки 861–871

```
863 Если (NodeData)
865   Возвращает *static_cast<DataType*>(NodeData->GetMutableData(InId, this, InObject))
867 Иначе
869   Возвращает *InId.GetProperty()->ContainerPtrToValuePtr<DataType>(this)
```

<a id="sym-1282823"></a>

## FAnimNode_Base::GetInstanceDataPtr

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 877 · function

```
DataType * FAnimNode_Base::GetInstanceDataPtr(UE::Anim::FNodeDataId InId,UObject * InObject=nullptr)
```

AST · строки 877–892

```
879 Ветка препроцессора — #if WITH_EDITORONLY_DATA
880   Если (NodeData)
882     Возвращает static_cast<DataType*>(NodeData->GetInstanceData(InId, this, InObject))
884   Иначе
886     Возвращает InId.GetProperty()->ContainerPtrToValuePtr<DataType>(this)
888   Ветка препроцессора — #else
889     Вызывает check(NodeData)
890     Возвращает static_cast<DataType*>(NodeData->GetInstanceData(InId, this, InObject))
```

<a id="sym-1282824"></a>

## FAnimNode_Base::IsLODEnabled

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 896 · prototype

```
bool FAnimNode_Base::IsLODEnabled(FAnimInstanceProxy * AnimInstanceProxy)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314156)

Комментарий исходника

```
return true if enabled, otherwise, return false. This is utility function that can be used per node level
```

<a id="sym-1282825"></a>

## FAnimNode_Base::GetLODThreshold

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 899 · function

```
int32 FAnimNode_Base::GetLODThreshold() const
```

AST · строки 899–899

```
899 Возвращает INDEX_NONE
```

<a id="sym-1282826"></a>

## FAnimNode_Base::OnInitializeAnimInstance

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 902 · prototype

```
void FAnimNode_Base::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314157)

Комментарий исходника

```
Called once, from game thread as the parent anim instance is created
```

<a id="sym-1282827"></a>

## FAnimNode_Base::GetInitialUpdateFunction

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 908 · prototype

```
const FAnimNodeFunctionRef & FAnimNode_Base::GetInitialUpdateFunction() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314159)

Комментарий исходника

```
Access functions
```

<a id="sym-1282828"></a>

## FAnimNode_Base::GetBecomeRelevantFunction

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 909 · prototype

```
const FAnimNodeFunctionRef & FAnimNode_Base::GetBecomeRelevantFunction() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314160)

<a id="sym-1282829"></a>

## FAnimNode_Base::GetUpdateFunction

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 910 · prototype

```
const FAnimNodeFunctionRef & FAnimNode_Base::GetUpdateFunction() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314161)

<a id="sym-1282830"></a>

## FAnimNode_Base::SetNodeData

Source/Runtime/Engine/Classes/Animation/AnimNodeBase.h, строка 921 · function

```
void FAnimNode_Base::SetNodeData(const FAnimNodeData & InNodeData)
```

AST · строки 921–921

```
921 Записывает в NodeData значение &InNodeData
```

<a id="sym-1282831"></a>

## FAnimNodeFunctionRef::Initialize

Source/Runtime/Engine/Classes/Animation/AnimNodeFunctionRef.h, строка 30 · prototype

```
void FAnimNodeFunctionRef::Initialize(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314189)

Комментарий исходника

```
Cache the function ptr from the name
```

<a id="sym-1282832"></a>

## FAnimNodeFunctionRef::Call

Source/Runtime/Engine/Classes/Animation/AnimNodeFunctionRef.h, строка 33 · prototype

```
void FAnimNodeFunctionRef::Call(UObject * InObject,void * InParameters=nullptr) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314190)

Комментарий исходника

```
Call the function
```

<a id="sym-1282833"></a>

## FAnimNodeFunctionRef::SetFromFunctionName

Source/Runtime/Engine/Classes/Animation/AnimNodeFunctionRef.h, строка 36 · function

```
void FAnimNodeFunctionRef::SetFromFunctionName(FName InName)
```

AST · строки 36–36

```
36 Записывает в FunctionName значение InName
36 Записывает в ClassName значение NAME_None
```

<a id="sym-1282834"></a>

## FAnimNodeFunctionRef::SetFromFunction

Source/Runtime/Engine/Classes/Animation/AnimNodeFunctionRef.h, строка 39 · prototype

```
void FAnimNodeFunctionRef::SetFromFunction(UFunction * InFunction)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314188)

Комментарий исходника

```
Set the function via a function
```

<a id="sym-1282835"></a>

## FAnimNodeFunctionRef::GetFunctionName

Source/Runtime/Engine/Classes/Animation/AnimNodeFunctionRef.h, строка 42 · function

```
FName FAnimNodeFunctionRef::GetFunctionName() const
```

AST · строки 42–42

```
42 Возвращает FunctionName
```

<a id="sym-1282836"></a>

## FAnimNodeFunctionRef::GetFunction

Source/Runtime/Engine/Classes/Animation/AnimNodeFunctionRef.h, строка 45 · function

```
UFunction * FAnimNodeFunctionRef::GetFunction() const
```

AST · строки 45–45

```
45 Возвращает Function
```

<a id="sym-1282837"></a>

## FAnimNodeFunctionRef::IsValid

Source/Runtime/Engine/Classes/Animation/AnimNodeFunctionRef.h, строка 48 · function

```
bool FAnimNodeFunctionRef::IsValid() const
```

Результат определяет оператор != для левого операнда Function и правого операнда nullptr.

AST · строки 48–48

```
48 Возвращает Function != nullptr
```

<a id="sym-1282838"></a>

## FAnimNodeFunctionRef::operator ==

Source/Runtime/Engine/Classes/Animation/AnimNodeFunctionRef.h, строка 51 · function

```
bool FAnimNodeFunctionRef::operator ==(const FAnimNodeFunctionRef & InOther) const
```

AST · строки 51–54

```
53 Возвращает ClassName == InOther.ClassName && FunctionName == InOther.FunctionName
```

<a id="sym-1282839"></a>

## UE::Anim::FNodeFunctionCaller::InitialUpdate

Source/Runtime/Engine/Classes/Animation/AnimNodeFunctionRef.h, строка 96 · prototype

```
void UE::Anim::FNodeFunctionCaller::InitialUpdate(const FAnimationUpdateContext & InContext,FAnimNode_Base & InNode)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314192)

Комментарий исходника

```
Call the InitialUpdate function of this node
```

<a id="sym-1282840"></a>

## UE::Anim::FNodeFunctionCaller::BecomeRelevant

Source/Runtime/Engine/Classes/Animation/AnimNodeFunctionRef.h, строка 99 · prototype

```
void UE::Anim::FNodeFunctionCaller::BecomeRelevant(const FAnimationUpdateContext & InContext,FAnimNode_Base & InNode)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314193)

Комментарий исходника

```
Call the BecomeRelevant function of this node
```

<a id="sym-1282841"></a>

## UE::Anim::FNodeFunctionCaller::Update

Source/Runtime/Engine/Classes/Animation/AnimNodeFunctionRef.h, строка 102 · prototype

```
void UE::Anim::FNodeFunctionCaller::Update(const FAnimationUpdateContext & InContext,FAnimNode_Base & InNode)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314194)

Комментарий исходника

```
Call the Update function of this node
```

<a id="sym-1282842"></a>

## UE::Anim::FNodeFunctionCaller::CallFunction

Source/Runtime/Engine/Classes/Animation/AnimNodeFunctionRef.h, строка 106 · prototype

```
void UE::Anim::FNodeFunctionCaller::CallFunction(const FAnimNodeFunctionRef & InFunction,const FAnimationBaseContext & InContext,FAnimNode_Base & InNode)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314195)

Комментарий исходника

```
Call a generic function for this node
```

<a id="sym-1282843"></a>

## FAnimNodeReference::FAnimNodeReference

Source/Runtime/Engine/Classes/Animation/AnimNodeReference.h, строка 30 · prototype

```
FAnimNodeReference::FAnimNodeReference()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282844"></a>

## FAnimNodeReference::FAnimNodeReference

Source/Runtime/Engine/Classes/Animation/AnimNodeReference.h, строка 32 · prototype

```
FAnimNodeReference::FAnimNodeReference(UAnimInstance * InAnimInstance,FAnimNode_Base & InNode)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314213)

<a id="sym-1282845"></a>

## FAnimNodeReference::FAnimNodeReference

Source/Runtime/Engine/Classes/Animation/AnimNodeReference.h, строка 34 · prototype

```
FAnimNodeReference::FAnimNodeReference(UAnimInstance * InAnimInstance,int32 InIndex)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314214)

<a id="sym-1282846"></a>

## FAnimNodeReference::GetAnimNodePtr

Source/Runtime/Engine/Classes/Animation/AnimNodeReference.h, строка 38 · function

```
NodeType * FAnimNodeReference::GetAnimNodePtr() const
```

AST · строки 38–46

```
40 Если (AnimNode && AnimNodeStruct && AnimNodeStruct->IsChildOf(NodeType::StaticStruct()))
42   Возвращает static_cast<NodeType*>(AnimNode)
45 Возвращает nullptr
```

<a id="sym-1282847"></a>

## FAnimNodeReference::GetAnimNode

Source/Runtime/Engine/Classes/Animation/AnimNodeReference.h, строка 50 · function

```
NodeType & FAnimNodeReference::GetAnimNode() const
```

Границы Ctags · строки 50–56

```
52 Вызывает check(AnimNodeStruct)
53 Вызывает check(AnimNode)
54 Вызывает check(AnimNodeStruct->IsChildOf(NodeType::StaticStruct()))
55 Возвращает *static_cast<NodeType*>(AnimNode)
```

<a id="sym-1282848"></a>

## FAnimNodeReference::CallAnimNodeFunction

Source/Runtime/Engine/Classes/Animation/AnimNodeReference.h, строка 60 · function

```
void FAnimNodeReference::CallAnimNodeFunction(const TCHAR * InFunctionNameForErrorReporting,TFunctionRef<void (NodeType &)> InFunction) const
```

AST · строки 60–70

```
62 Если (NodeType* NodePtr = GetAnimNodePtr<NodeType>())
64   Вызывает InFunction(*NodePtr)
66 Иначе
68   Вызывает UE_LOGF(LogAnimation, Warning, "%ls called on an invalid context or with an invalid type", InFunctionNameForErrorReporting)
```

<a id="sym-1282849"></a>

## FAnimNodeReference::ConvertToType

Source/Runtime/Engine/Classes/Animation/AnimNodeReference.h, строка 74 · function

```
OtherContextType FAnimNodeReference::ConvertToType(const FAnimNodeReference & InReference,EAnimNodeReferenceConversionResult & OutResult)
```

AST · строки 74–91

```
76 Операция — static_assert(TIsDerivedFrom<OtherContextType, FAnimNodeReference>::IsDerived, "Argument ContextType must derive from FAnimNodeReference");
78 Если (InReference.AnimNodeStruct && InReference.AnimNodeStruct->IsChildOf(OtherContextType::FInternalNodeType::StaticStruct()))
80   Записывает в OutResult значение EAnimNodeReferenceConversionResult::Succeeded
82   Объявляет — OtherContextType Context;
83   Записывает в Context.AnimNode значение InReference.AnimNode
84   Записывает в Context.AnimNodeStruct значение InReference.AnimNodeStruct
85   Возвращает Context
88 Записывает в OutResult значение EAnimNodeReferenceConversionResult::Failed
90 Возвращает OtherContextType()
```

<a id="sym-1282850"></a>

## FAnimNode_ConvertComponentToLocalSpace::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimNodeSpaceConversions.h, строка 13 · prototype

```
FAnimNode_ConvertComponentToLocalSpace::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1282851"></a>

## FAnimNode_ConvertComponentToLocalSpace::FAnimNode_ConvertComponentToLocalSpace

Source/Runtime/Engine/Classes/Animation/AnimNodeSpaceConversions.h, строка 20 · prototype

```
FAnimNode_ConvertComponentToLocalSpace::FAnimNode_ConvertComponentToLocalSpace()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314215)

<a id="sym-1282852"></a>

## FAnimNode_ConvertComponentToLocalSpace::Initialize_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNodeSpaceConversions.h, строка 23 · prototype

```
void FAnimNode_ConvertComponentToLocalSpace::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314216)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1282853"></a>

## FAnimNode_ConvertComponentToLocalSpace::CacheBones_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNodeSpaceConversions.h, строка 24 · prototype

```
void FAnimNode_ConvertComponentToLocalSpace::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314217)

<a id="sym-1282854"></a>

## FAnimNode_ConvertComponentToLocalSpace::Update_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNodeSpaceConversions.h, строка 25 · prototype

```
void FAnimNode_ConvertComponentToLocalSpace::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314218)

<a id="sym-1282855"></a>

## FAnimNode_ConvertComponentToLocalSpace::Evaluate_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNodeSpaceConversions.h, строка 26 · prototype

```
void FAnimNode_ConvertComponentToLocalSpace::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314219)

<a id="sym-1282856"></a>

## FAnimNode_ConvertComponentToLocalSpace::GatherDebugData

Source/Runtime/Engine/Classes/Animation/AnimNodeSpaceConversions.h, строка 27 · prototype

```
void FAnimNode_ConvertComponentToLocalSpace::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314220)

<a id="sym-1282857"></a>

## FAnimNode_ConvertLocalToComponentSpace::FAnimNode_ConvertLocalToComponentSpace

Source/Runtime/Engine/Classes/Animation/AnimNodeSpaceConversions.h, строка 42 · prototype

```
FAnimNode_ConvertLocalToComponentSpace::FAnimNode_ConvertLocalToComponentSpace()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314221)

<a id="sym-1282858"></a>

## FAnimNode_ConvertLocalToComponentSpace::Initialize_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNodeSpaceConversions.h, строка 45 · prototype

```
void FAnimNode_ConvertLocalToComponentSpace::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314222)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1282859"></a>

## FAnimNode_ConvertLocalToComponentSpace::CacheBones_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNodeSpaceConversions.h, строка 46 · prototype

```
void FAnimNode_ConvertLocalToComponentSpace::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314223)

<a id="sym-1282860"></a>

## FAnimNode_ConvertLocalToComponentSpace::Update_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNodeSpaceConversions.h, строка 47 · prototype

```
void FAnimNode_ConvertLocalToComponentSpace::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314224)

<a id="sym-1282861"></a>

## FAnimNode_ConvertLocalToComponentSpace::GatherDebugData

Source/Runtime/Engine/Classes/Animation/AnimNodeSpaceConversions.h, строка 48 · prototype

```
void FAnimNode_ConvertLocalToComponentSpace::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314225)

<a id="sym-1282862"></a>

## FAnimNode_ConvertLocalToComponentSpace::EvaluateComponentSpace_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNodeSpaceConversions.h, строка 49 · prototype

```
void FAnimNode_ConvertLocalToComponentSpace::EvaluateComponentSpace_AnyThread(FComponentSpacePoseContext & Output)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314226)

<a id="sym-1282863"></a>

## FAnimNode_ApplyMeshSpaceAdditive::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Animation/AnimNode_ApplyMeshSpaceAdditive.h, строка 14 · prototype

```
FAnimNode_ApplyMeshSpaceAdditive::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1282864"></a>

## FAnimNode_ApplyMeshSpaceAdditive::FAnimNode_ApplyMeshSpaceAdditive

Source/Runtime/Engine/Classes/Animation/AnimNode_ApplyMeshSpaceAdditive.h, строка 63 · prototype

```
FAnimNode_ApplyMeshSpaceAdditive::FAnimNode_ApplyMeshSpaceAdditive()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314231)

<a id="sym-1282865"></a>

## FAnimNode_ApplyMeshSpaceAdditive::Initialize_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_ApplyMeshSpaceAdditive.h, строка 66 · prototype

```
void FAnimNode_ApplyMeshSpaceAdditive::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314227)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1282866"></a>

## FAnimNode_ApplyMeshSpaceAdditive::CacheBones_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_ApplyMeshSpaceAdditive.h, строка 67 · prototype

```
void FAnimNode_ApplyMeshSpaceAdditive::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314228)

<a id="sym-1282867"></a>

## FAnimNode_ApplyMeshSpaceAdditive::Update_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_ApplyMeshSpaceAdditive.h, строка 68 · prototype

```
void FAnimNode_ApplyMeshSpaceAdditive::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314229)

<a id="sym-1282868"></a>

## FAnimNode_ApplyMeshSpaceAdditive::Evaluate_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_ApplyMeshSpaceAdditive.h, строка 69 · prototype

```
void FAnimNode_ApplyMeshSpaceAdditive::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314230)

<a id="sym-1282869"></a>

## FAnimNode_ApplyMeshSpaceAdditive::GatherDebugData

Source/Runtime/Engine/Classes/Animation/AnimNode_ApplyMeshSpaceAdditive.h, строка 70 · prototype

```
void FAnimNode_ApplyMeshSpaceAdditive::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314232)

<a id="sym-1282870"></a>

## FAnimNode_ApplyMeshSpaceAdditive::GetLODThreshold

Source/Runtime/Engine/Classes/Animation/AnimNode_ApplyMeshSpaceAdditive.h, строка 71 · function

```
int32 FAnimNode_ApplyMeshSpaceAdditive::GetLODThreshold() const
```

AST · строки 71–71

```
71 Возвращает LODThreshold
```

<a id="sym-1282871"></a>

## FAnimNode_AssetPlayerBase::FAnimNode_AssetPlayerBase

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 20 · prototype

```
FAnimNode_AssetPlayerBase::FAnimNode_AssetPlayerBase()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282872"></a>

## FAnimNode_AssetPlayerBase::Initialize_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 23 · prototype

```
void FAnimNode_AssetPlayerBase::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314233)

Комментарий исходника

```
Initialize function for setup purposes
```

<a id="sym-1282873"></a>

## FAnimNode_AssetPlayerBase::Update_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 28 · prototype

```
void FAnimNode_AssetPlayerBase::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314234)

Комментарий исходника

```
Update the node, marked final so we can always handle blendweight caching.
 Derived classes should implement UpdateAssetPlayer
```

<a id="sym-1282874"></a>

## FAnimNode_AssetPlayerBase::UpdateAssetPlayer

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 31 · function

```
void FAnimNode_AssetPlayerBase::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

Границы Ctags · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1282875"></a>

## FAnimNode_AssetPlayerBase::CreateTickRecordForNode

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 34 · prototype

```
void FAnimNode_AssetPlayerBase::CreateTickRecordForNode(const FAnimationUpdateContext & Context,UAnimSequenceBase * Sequence,bool bLooping,float PlayRate,bool bIsEvaluator)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314235)

Комментарий исходника

```
Create a tick record for this node
```

<a id="sym-1282876"></a>

## FAnimNode_AssetPlayerBase::GetGroupName

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 37 · function

```
FName FAnimNode_AssetPlayerBase::GetGroupName() const
```

AST · строки 37–37

```
37 Возвращает NAME_None
```

<a id="sym-1282877"></a>

## FAnimNode_AssetPlayerBase::GetGroupRole

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 40 · function

```
EAnimGroupRole::Type FAnimNode_AssetPlayerBase::GetGroupRole() const
```

AST · строки 40–40

```
40 Возвращает EAnimGroupRole::CanBeLeader
```

<a id="sym-1282878"></a>

## FAnimNode_AssetPlayerBase::GetGroupMethod

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 43 · function

```
EAnimSyncMethod FAnimNode_AssetPlayerBase::GetGroupMethod() const
```

AST · строки 43–43

```
43 Возвращает EAnimSyncMethod::DoNotSync
```

<a id="sym-1282879"></a>

## FAnimNode_AssetPlayerBase::GetOverridePositionWhenJoiningSyncGroupAsLeader

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 46 · function

```
bool FAnimNode_AssetPlayerBase::GetOverridePositionWhenJoiningSyncGroupAsLeader() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-1282880"></a>

## FAnimNode_AssetPlayerBase::SetGroupName

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 49 · function

```
bool FAnimNode_AssetPlayerBase::SetGroupName(FName InGroupName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-1282881"></a>

## FAnimNode_AssetPlayerBase::SetGroupRole

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 52 · function

```
bool FAnimNode_AssetPlayerBase::SetGroupRole(EAnimGroupRole::Type InRole)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-1282882"></a>

## FAnimNode_AssetPlayerBase::SetGroupMethod

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 55 · function

```
bool FAnimNode_AssetPlayerBase::SetGroupMethod(EAnimSyncMethod InMethod)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-1282883"></a>

## FAnimNode_AssetPlayerBase::SetOverridePositionWhenJoiningSyncGroupAsLeader

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 58 · function

```
bool FAnimNode_AssetPlayerBase::SetOverridePositionWhenJoiningSyncGroupAsLeader(bool InOverridePositionWhenJoiningSyncGroupAsLeader)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-1282884"></a>

## FAnimNode_AssetPlayerBase::GetAccumulatedTime

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 61 · prototype

```
float FAnimNode_AssetPlayerBase::GetAccumulatedTime() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314236)

Комментарий исходника

```
--- FAnimNode_RelevantAssetPlayerBase ---
```

<a id="sym-1282885"></a>

## FAnimNode_AssetPlayerBase::SetAccumulatedTime

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 62 · prototype

```
void FAnimNode_AssetPlayerBase::SetAccumulatedTime(float NewTime)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314237)

<a id="sym-1282886"></a>

## FAnimNode_AssetPlayerBase::GetCachedBlendWeight

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 63 · prototype

```
float FAnimNode_AssetPlayerBase::GetCachedBlendWeight() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314238)

<a id="sym-1282887"></a>

## FAnimNode_AssetPlayerBase::ClearCachedBlendWeight

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 64 · prototype

```
void FAnimNode_AssetPlayerBase::ClearCachedBlendWeight()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314239)

<a id="sym-1282888"></a>

## FAnimNode_AssetPlayerBase::GetCurrentAssetTimePlayRateAdjusted

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 65 · prototype

```
float FAnimNode_AssetPlayerBase::GetCurrentAssetTimePlayRateAdjusted() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314240)

<a id="sym-1282889"></a>

## FAnimNode_AssetPlayerBase::GetDeltaTimeRecord

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 66 · prototype

```
const FDeltaTimeRecord * FAnimNode_AssetPlayerBase::GetDeltaTimeRecord() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314241)

<a id="sym-1282890"></a>

## FAnimNode_AssetPlayerBase::GetSyncParams

Source/Runtime/Engine/Classes/Animation/AnimNode_AssetPlayerBase.h, строка 103 · prototype

```
UE::Anim::FAnimSyncParams FAnimNode_AssetPlayerBase::GetSyncParams(bool bRequestedInertialization) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314242)

Комментарий исходника

```
Get sync parameters for the tick record produced by this asset player
```

<a id="sym-1282891"></a>

## FAnimNode_CustomProperty::FAnimNode_CustomProperty

Source/Runtime/Engine/Classes/Animation/AnimNode_CustomProperty.h, строка 32 · prototype

```
FAnimNode_CustomProperty::FAnimNode_CustomProperty()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314243)

<a id="sym-1282892"></a>

## FAnimNode_CustomProperty::FAnimNode_CustomProperty

Source/Runtime/Engine/Classes/Animation/AnimNode_CustomProperty.h, строка 33 · prototype

```
FAnimNode_CustomProperty::FAnimNode_CustomProperty(const FAnimNode_CustomProperty &)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314244)

<a id="sym-1282893"></a>

## FAnimNode_CustomProperty::~FAnimNode_CustomProperty

Source/Runtime/Engine/Classes/Animation/AnimNode_CustomProperty.h, строка 34 · prototype

```
FAnimNode_CustomProperty::~FAnimNode_CustomProperty()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314245)

<a id="sym-1282894"></a>

## FAnimNode_CustomProperty::SetTargetInstance

Source/Runtime/Engine/Classes/Animation/AnimNode_CustomProperty.h, строка 37 · prototype

```
void FAnimNode_CustomProperty::SetTargetInstance(UObject * InInstance)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314246)

Комментарий исходника

```
Set Target Instance
```

<a id="sym-1282895"></a>

## FAnimNode_CustomProperty::GetTargetInstance

Source/Runtime/Engine/Classes/Animation/AnimNode_CustomProperty.h, строка 41 · function

```
T * FAnimNode_CustomProperty::GetTargetInstance() const
```

AST · строки 41–49

```
43 Если (IsValid(TargetInstance))
45   Возвращает Cast<T>(TargetInstance)
48 Возвращает nullptr
```

<a id="sym-1282896"></a>

## FAnimNode_CustomProperty::OnInitializeAnimInstance

Source/Runtime/Engine/Classes/Animation/AnimNode_CustomProperty.h, строка 55 · prototype

```
void FAnimNode_CustomProperty::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314249)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1282897"></a>

## FAnimNode_CustomProperty::NeedsOnInitializeAnimInstance

Source/Runtime/Engine/Classes/Animation/AnimNode_CustomProperty.h, строка 56 · function

```
bool FAnimNode_CustomProperty::NeedsOnInitializeAnimInstance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-1282898"></a>

## FAnimNode_CustomProperty::HandleObjectsReinstanced

Source/Runtime/Engine/Classes/Animation/AnimNode_CustomProperty.h, строка 59 · prototype

```
void FAnimNode_CustomProperty::HandleObjectsReinstanced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314251)

Комментарий исходника

```
Handle object reinstancing in editor
```

<a id="sym-1282899"></a>

## FAnimNode_CustomProperty::InitializeProperties

Source/Runtime/Engine/Classes/Animation/AnimNode_CustomProperty.h, строка 83 · prototype

```
void FAnimNode_CustomProperty::InitializeProperties(const UObject * InSourceInstance,UClass * InTargetClass)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314248)

Комментарий исходника

```
Initialize property links from the source instance, in this case AnimInstance 
Compiler creates those properties during compile time
```

<a id="sym-1282900"></a>

## FAnimNode_CustomProperty::PropagateInputProperties

Source/Runtime/Engine/Classes/Animation/AnimNode_CustomProperty.h, строка 86 · prototype

```
void FAnimNode_CustomProperty::PropagateInputProperties(const UObject * InSourceInstance)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314247)

Комментарий исходника

```
Propagate the Source Instances' properties to Target Instance
```

<a id="sym-1282901"></a>

## FAnimNode_CustomProperty::GetTargetClass

Source/Runtime/Engine/Classes/Animation/AnimNode_CustomProperty.h, строка 89 · prototype

```
UClass * FAnimNode_CustomProperty::GetTargetClass() const
```

Явное объявление · строки 89–89

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1282902"></a>

## FAnimNode_CustomProperty::HandleObjectsReinstanced_Impl

Source/Runtime/Engine/Classes/Animation/AnimNode_CustomProperty.h, строка 98 · prototype

```
void FAnimNode_CustomProperty::HandleObjectsReinstanced_Impl(UObject * InSourceObject,UObject * InTargetObject,const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314250)

Комментарий исходника

```
Handle object reinstancing override point.
When objects are replaced in editor, the FCoreUObjectDelegates::OnObjectsReplaced is called before reference
replacement, so we cannot handle replacement until later. This call is made on the first PreUpdate after object
replacement.
```

<a id="sym-1282903"></a>

## FAnimNode_CustomProperty::InitializeStatID

Source/Runtime/Engine/Classes/Animation/AnimNode_CustomProperty.h, строка 112 · function

```
void FAnimNode_CustomProperty::InitializeStatID()
```

AST · строки 112–112

```
112 Записывает в StatID значение FDynamicStats::CreateStatId<FStatGroup_STATGROUP_Anim>(FString("Unknown"))
```

<a id="sym-1282904"></a>

## FAnimNode_DeadBlending::SetTag

Source/Runtime/Engine/Classes/Animation/AnimNode_DeadBlending.h, строка 44 · function

```
void FAnimNode_DeadBlending::SetTag(FName InTag)
```

Выполняет присваивание Tag из InTag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в Tag значение InTag
```

<a id="sym-1282905"></a>

## FAnimNode_DeadBlending::GetTag

Source/Runtime/Engine/Classes/Animation/AnimNode_DeadBlending.h, строка 46 · function

```
FName FAnimNode_DeadBlending::GetTag()
```

AST · строки 46–46

```
46 Возвращает Tag
```

<a id="sym-1282906"></a>

## FAnimNode_DeadBlending::FAnimNode_DeadBlending

Source/Runtime/Engine/Classes/Animation/AnimNode_DeadBlending.h, строка 178 · prototype

```
FAnimNode_DeadBlending::FAnimNode_DeadBlending()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314280)

<a id="sym-1282907"></a>

## FAnimNode_DeadBlending::RequestInertialization

Source/Runtime/Engine/Classes/Animation/AnimNode_DeadBlending.h, строка 184 · prototype

```
void FAnimNode_DeadBlending::RequestInertialization(const FInertializationRequest & Request)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314281)

Комментарий исходника

```
Request to activate inertialization. If multiple requests are made on the same inertialization node, the request 
with the minimum blend time will be used.
```

<a id="sym-1282908"></a>

## FAnimNode_DeadBlending::Initialize_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_DeadBlending.h, строка 188 · prototype

```
void FAnimNode_DeadBlending::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314282)

<a id="sym-1282909"></a>

## FAnimNode_DeadBlending::CacheBones_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_DeadBlending.h, строка 189 · prototype

```
void FAnimNode_DeadBlending::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314283)

<a id="sym-1282910"></a>

## FAnimNode_DeadBlending::Update_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_DeadBlending.h, строка 190 · prototype

```
void FAnimNode_DeadBlending::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314284)

<a id="sym-1282911"></a>

## FAnimNode_DeadBlending::Evaluate_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_DeadBlending.h, строка 191 · prototype

```
void FAnimNode_DeadBlending::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314287)

<a id="sym-1282912"></a>

## FAnimNode_DeadBlending::GatherDebugData

Source/Runtime/Engine/Classes/Animation/AnimNode_DeadBlending.h, строка 192 · prototype

```
void FAnimNode_DeadBlending::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314288)

<a id="sym-1282913"></a>

## FAnimNode_DeadBlending::NeedsDynamicReset

Source/Runtime/Engine/Classes/Animation/AnimNode_DeadBlending.h, строка 193 · prototype

```
bool FAnimNode_DeadBlending::NeedsDynamicReset() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314289)

<a id="sym-1282914"></a>

## FAnimNode_DeadBlending::Deactivate

Source/Runtime/Engine/Classes/Animation/AnimNode_DeadBlending.h, строка 200 · prototype

```
void FAnimNode_DeadBlending::Deactivate()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314272)

Комментарий исходника

```
Deactivates the inertialization and frees any temporary memory.
```

<a id="sym-1282915"></a>

## FAnimNode_DeadBlending::InitFrom

Source/Runtime/Engine/Classes/Animation/AnimNode_DeadBlending.h, строка 211 · prototype

```
void FAnimNode_DeadBlending::InitFrom(const FCompactPose & InPose,const FBlendedCurve & InCurves,const UE::Anim::FStackAttributeContainer & Attributes,const FInertializationSparsePose & SrcPosePrev,const FInertializationSparsePose & SrcPoseCurr)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314273)

Комментарий исходника

```
Records the pose and velocity of the animation being transitioned from, and computes the extrapolation half-lives.

@param InPose		The current pose for the animation being transitioned to.
@param InCurves		The current curves for the animation being transitioned to.
@param InAttributes	The current attributes for the animation being transitioned to.
@param SrcPosePrev	The pose recorded as output of the inertializer two frames ago.
@param SrcPoseCurr	The pose recorded as output of the inertializer on the previous frame.
```

<a id="sym-1282916"></a>

## FAnimNode_DeadBlending::ApplyTo

Source/Runtime/Engine/Classes/Animation/AnimNode_DeadBlending.h, строка 225 · prototype

```
void FAnimNode_DeadBlending::ApplyTo(FCompactPose & InOutPose,FBlendedCurve & InOutCurves,UE::Anim::FStackAttributeContainer & InOutAttributes)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314277)

Комментарий исходника

```
Computes the extrapolated pose and blends it with the input pose.

@param InOutPose			The current pose to blend with the extrapolated pose.
@param InOutCurves		The current curves to blend with the extrapolated curves.
@param InOutAttributes	The current attributes to blend with the extrapolated attributes.
```

<a id="sym-1282917"></a>

## FAnimNode_DeadBlending::GetSkeleton

Source/Runtime/Engine/Classes/Animation/AnimNode_DeadBlending.h, строка 228 · prototype

```
class:USkeleton * FAnimNode_DeadBlending::GetSkeleton(bool & bInvalidSkeletonIsError,const IPropertyHandle * PropertyHandle)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314279)

<a id="sym-1282918"></a>

## FAnimNode_DeadBlending::FDeadBlendingCurveElement::FDeadBlendingCurveElement

Source/Runtime/Engine/Classes/Animation/AnimNode_DeadBlending.h, строка 282 · prototype

```
FAnimNode_DeadBlending::FDeadBlendingCurveElement::FDeadBlendingCurveElement()
```

Явное объявление · строки 282–282

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282919"></a>

## UE::Anim::IInertializationRequester::RequestInertialization

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 37 · prototype

```
void UE::Anim::IInertializationRequester::RequestInertialization(float InRequestedDuration,const UBlendProfile * InBlendProfile=nullptr)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282920"></a>

## UE::Anim::IInertializationRequester::RequestInertialization

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 41 · prototype

```
void UE::Anim::IInertializationRequester::RequestInertialization(const FInertializationRequest & InInertializationRequest)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314291)

Комментарий исходника

```
Request to activate inertialization.
If multiple requests are made on the same inertialization node, the minimum requested time will be used.
```

<a id="sym-1282921"></a>

## UE::Anim::IInertializationRequester::AddDebugRecord

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 44 · prototype

```
void UE::Anim::IInertializationRequester::AddDebugRecord(const FAnimInstanceProxy & InSourceProxy,int32 InSourceNodeId)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282922"></a>

## UE::Anim::IInertializationRequester::GetTag

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 46 · prototype

```
FName UE::Anim::IInertializationRequester::GetTag() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1282923"></a>

## FInertializationCurve::FInertializationCurve

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 80 · prototype

```
FInertializationCurve::FInertializationCurve()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282924"></a>

## FInertializationCurve::FInertializationCurve

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 82 · function

```
FInertializationCurve::FInertializationCurve(const FInertializationCurve & Other)
```

AST · строки 82–85

```
84 Записывает в *this значение Other
```

<a id="sym-1282925"></a>

## FInertializationCurve::FInertializationCurve

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 87 · function

```
FInertializationCurve::FInertializationCurve(FInertializationCurve && Other)
```

AST · строки 87–90

```
89 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1282926"></a>

## FInertializationCurve::operator =

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 92 · function

```
FInertializationCurve & FInertializationCurve::operator =(const FInertializationCurve & Other)
```

Границы Ctags · строки 92–96

```
94 Вызывает BlendedCurve.CopyFrom(Other.BlendedCurve)
95 Возвращает *this
```

<a id="sym-1282927"></a>

## FInertializationCurve::operator =

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 98 · function

```
FInertializationCurve & FInertializationCurve::operator =(FInertializationCurve && Other)
```

Границы Ctags · строки 98–102

```
100 Вызывает BlendedCurve.MoveFrom(Other.BlendedCurve)
101 Возвращает *this
```

<a id="sym-1282928"></a>

## FInertializationCurve::InitFrom

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 105 · function

```
void FInertializationCurve::InitFrom(const TBaseBlendedCurve<OtherAllocator> & Other)
```

Передаёт управление BlendedCurve.CopyFrom с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает BlendedCurve.CopyFrom(Other)
```

<a id="sym-1282929"></a>

## FInertializationPose::FInertializationPose

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 125 · function

```
FInertializationPose::FInertializationPose()
```

AST · строки 125–130

```
126 Инициализирует — : ComponentTransform(FTransform::Identity) , AttachParentName(NAME_None) , DeltaTime(0.0f)
129 Пустое тело функции.
```

<a id="sym-1282930"></a>

## FInertializationPose::FInertializationPose

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 133 · prototype

```
FInertializationPose::FInertializationPose(const FInertializationPose &)
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282931"></a>

## FInertializationPose::FInertializationPose

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 134 · prototype

```
FInertializationPose::FInertializationPose(FInertializationPose &&)
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282932"></a>

## FInertializationPose::operator =

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 135 · prototype

```
FInertializationPose & FInertializationPose::operator =(const FInertializationPose &)
```

Явное объявление · строки 135–135

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1282933"></a>

## FInertializationPose::operator =

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 136 · prototype

```
FInertializationPose & FInertializationPose::operator =(FInertializationPose &&)
```

Явное объявление · строки 136–136

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1282934"></a>

## FInertializationPose::InitFrom

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 138 · prototype

```
void FInertializationPose::InitFrom(const FCompactPose & Pose,const FBlendedCurve & InCurves,const FTransform & InComponentTransform,const FName & InAttachParentName,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314323)

<a id="sym-1282935"></a>

## FInertializationSparsePose::InitFrom

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 188 · prototype

```
void FInertializationSparsePose::InitFrom(const FCompactPose & Pose,const FBlendedCurve & InCurves,const UE::Anim::FStackAttributeContainer & Attributes,const FTransform & InComponentTransform,const FName InAttachParentName,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314324)

<a id="sym-1282936"></a>

## FInertializationSparsePose::IsEmpty

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 196 · prototype

```
bool FInertializationSparsePose::IsEmpty() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314325)

<a id="sym-1282937"></a>

## FInertializationSparsePose::Empty

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 197 · prototype

```
void FInertializationSparsePose::Empty()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314326)

<a id="sym-1282938"></a>

## FInertializationBoneDiff::FInertializationBoneDiff

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 218 · function

```
FInertializationBoneDiff::FInertializationBoneDiff()
```

AST · строки 218–229

```
219 Инициализирует — : TranslationDirection(FVector::ZeroVector) , RotationAxis(FVector::ZeroVector) , ScaleAxis(FVector::ZeroVector) , TranslationMagnitude(0.0f) , TranslationSpeed(0.0f) , RotationAngle(0.0f) , RotationSpeed(0.0f) , ScaleMagnitude(0.0f) , ScaleSpeed(0.0f)
228 Пустое тело функции.
```

<a id="sym-1282939"></a>

## FInertializationBoneDiff::Clear

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 231 · function

```
void FInertializationBoneDiff::Clear()
```

AST · строки 231–242

```
233 Записывает в TranslationDirection значение FVector::ZeroVector
234 Записывает в RotationAxis значение FVector::ZeroVector
235 Записывает в ScaleAxis значение FVector::ZeroVector
236 Записывает в TranslationMagnitude значение 0.0f
237 Записывает в TranslationSpeed значение 0.0f
238 Записывает в RotationAngle значение 0.0f
239 Записывает в RotationSpeed значение 0.0f
240 Записывает в ScaleMagnitude значение 0.0f
241 Записывает в ScaleSpeed значение 0.0f
```

<a id="sym-1282940"></a>

## FInertializationCurveDiffElement::FInertializationCurveDiffElement

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 250 · prototype

```
FInertializationCurveDiffElement::FInertializationCurveDiffElement()
```

Явное объявление · строки 250–250

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282941"></a>

## FInertializationCurveDiffElement::Clear

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 252 · function

```
void FInertializationCurveDiffElement::Clear()
```

AST · строки 252–257

```
254 Записывает в Value значение 0.0f
255 Записывает в Delta значение 0.0f
256 Записывает в Derivative значение 0.0f
```

<a id="sym-1282942"></a>

## FInertializationPoseDiff::FInertializationPoseDiff

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 265 · function

```
FInertializationPoseDiff::FInertializationPoseDiff()
```

AST · строки 265–268

```
266 Инициализирует — : InertializationSpace(EInertializationSpace::Default)
267 Пустое тело функции.
```

<a id="sym-1282943"></a>

## FInertializationPoseDiff::Reset

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 270 · function

```
void FInertializationPoseDiff::Reset(uint32 NumBonesSlack=0)
```

AST · строки 270–275

```
272 Вызывает BoneDiffs.Empty(NumBonesSlack)
273 Вызывает CurveDiffs.Empty()
274 Записывает в InertializationSpace значение EInertializationSpace::Default
```

<a id="sym-1282944"></a>

## FInertializationPoseDiff::InitFrom

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 279 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FInertializationPoseDiff::InitFrom(const FCompactPose & Pose,const FBlendedCurve & Curves,const FTransform & ComponentTransform,const FName & AttachParentName,const FInertializationPose & Prev1,const FInertializationPose & Prev2,const UE::Anim::FCurveFilter & CurveFilter)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314327)

<a id="sym-1282945"></a>

## FInertializationPoseDiff::ApplyTo

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 280 · prototype

```
void FInertializationPoseDiff::ApplyTo(FCompactPose & Pose,FBlendedCurve & Curves,float InertializationElapsedTime,float InertializationDuration,TArrayView<const float> InertializationDurationPerBone) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314330)

<a id="sym-1282946"></a>

## FInertializationPoseDiff::GetInertializationSpace

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 282 · function

```
EInertializationSpace FInertializationPoseDiff::GetInertializationSpace() const
```

AST · строки 282–285

```
284 Возвращает InertializationSpace
```

<a id="sym-1282947"></a>

## FAnimNode_Inertialization::SetTag

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 308 · function

```
void FAnimNode_Inertialization::SetTag(FName InTag)
```

Выполняет присваивание Tag из InTag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 308–308

```
308 Записывает в Tag значение InTag
```

<a id="sym-1282948"></a>

## FAnimNode_Inertialization::GetTag

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 310 · function

```
FName FAnimNode_Inertialization::GetTag()
```

AST · строки 310–310

```
310 Возвращает Tag
```

<a id="sym-1282949"></a>

## FAnimNode_Inertialization::FAnimNode_Inertialization

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 354 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAnimNode_Inertialization::FAnimNode_Inertialization()
```

Явное объявление · строки 354–354

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282950"></a>

## FAnimNode_Inertialization::~FAnimNode_Inertialization

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 355 · prototype

```
FAnimNode_Inertialization::~FAnimNode_Inertialization()
```

Явное объявление · строки 355–355

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282951"></a>

## FAnimNode_Inertialization::FAnimNode_Inertialization

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 356 · prototype

```
FAnimNode_Inertialization::FAnimNode_Inertialization(const FAnimNode_Inertialization &)
```

Явное объявление · строки 356–356

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282952"></a>

## FAnimNode_Inertialization::FAnimNode_Inertialization

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 357 · prototype

```
FAnimNode_Inertialization::FAnimNode_Inertialization(FAnimNode_Inertialization &&)
```

Явное объявление · строки 357–357

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1282953"></a>

## FAnimNode_Inertialization::operator =

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 358 · prototype

```
FAnimNode_Inertialization & FAnimNode_Inertialization::operator =(const FAnimNode_Inertialization &)
```

Явное объявление · строки 358–358

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1282954"></a>

## FAnimNode_Inertialization::operator =

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 359 · prototype

```
FAnimNode_Inertialization & FAnimNode_Inertialization::operator =(FAnimNode_Inertialization &&)
```

Явное объявление · строки 359–359

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1282955"></a>

## FAnimNode_Inertialization::RequestInertialization

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 365 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FAnimNode_Inertialization::RequestInertialization(float Duration,const UBlendProfile * BlendProfile)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314303)

Комментарий исходника

```
Request to activate inertialization for a duration.
If multiple requests are made on the same inertialization node, the minimum requested time will be used.
```

<a id="sym-1282956"></a>

## FAnimNode_Inertialization::RequestInertialization

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 370 · prototype

```
void FAnimNode_Inertialization::RequestInertialization(const FInertializationRequest & InertializationRequest)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314304)

Комментарий исходника

```
Request to activate inertialization.
If multiple requests are made on the same inertialization node, the minimum requested time will be used.
```

<a id="sym-1282957"></a>

## FAnimNode_Inertialization::LogRequestError

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 374 · prototype

```
void FAnimNode_Inertialization::LogRequestError(const FAnimationUpdateContext & Context,const int32 NodePropertyIndex)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314305)

Комментарий исходника

```
Log an error when a node wants to inertialize but no inertialization ancestor node exists
```

<a id="sym-1282958"></a>

## FAnimNode_Inertialization::LogRequestError

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 375 · prototype

```
void FAnimNode_Inertialization::LogRequestError(const FAnimationUpdateContext & Context,const FPoseLinkBase & RequesterPoseLink)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314306)

<a id="sym-1282959"></a>

## FAnimNode_Inertialization::Initialize_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 379 · prototype

```
void FAnimNode_Inertialization::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314307)

<a id="sym-1282960"></a>

## FAnimNode_Inertialization::CacheBones_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 380 · prototype

```
void FAnimNode_Inertialization::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314308)

<a id="sym-1282961"></a>

## FAnimNode_Inertialization::Update_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 381 · prototype

```
void FAnimNode_Inertialization::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314309)

<a id="sym-1282962"></a>

## FAnimNode_Inertialization::Evaluate_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 382 · prototype

```
void FAnimNode_Inertialization::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314312)

<a id="sym-1282963"></a>

## FAnimNode_Inertialization::GatherDebugData

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 383 · prototype

```
void FAnimNode_Inertialization::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314314)

<a id="sym-1282964"></a>

## FAnimNode_Inertialization::NeedsDynamicReset

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 385 · prototype

```
bool FAnimNode_Inertialization::NeedsDynamicReset() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314315)

<a id="sym-1282965"></a>

## FAnimNode_Inertialization::ResetDynamics

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 386 · prototype

```
void FAnimNode_Inertialization::ResetDynamics(ETeleportType InTeleportType)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314316)

<a id="sym-1282966"></a>

## FAnimNode_Inertialization::Deactivate

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 393 · prototype

```
void FAnimNode_Inertialization::Deactivate()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314322)

Комментарий исходника

```
Deactivates the inertialization and frees any temporary memory.
```

<a id="sym-1282967"></a>

## FAnimNode_Inertialization::InitFrom

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 406 · prototype

```
void FAnimNode_Inertialization::InitFrom(const FCompactPose & InPose,const FBlendedCurve & InCurves,const UE::Anim::FStackAttributeContainer & InAttributes,const FTransform & ComponentTransform,const FName AttachParentName,const FInertializationSparsePose & PreviousPose1,const FInertializationSparsePose & PreviousPose2)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314317)

Комментарий исходника

```
Computes the inertialization pose difference between the current pose and the previous pose and computes the velocity of this difference.

@param InPose				The current pose for the animation being transitioned to.
@param InCurves				The current curves for the animation being transitioned to.
@param InAttributes			The current attributes for the animation being transitioned to.
@param ComponentTransform	The component transform of the current pose
@param AttachParentName		The name of the attached parent object
@param PreviousPose1			The pose recorded as output of the inertializer on the previous frame.
@param PreviousPose2			The pose recorded as output of the inertializer two frames ago.
```

<a id="sym-1282968"></a>

## FAnimNode_Inertialization::ApplyTo

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 422 · prototype

```
void FAnimNode_Inertialization::ApplyTo(FCompactPose & InOutPose,FBlendedCurve & InOutCurves,UE::Anim::FStackAttributeContainer & InOutAttributes)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314320)

Комментарий исходника

```
Applies the inertialization difference to the given pose (decaying to zero as ElapsedTime approaches Duration)

@param InOutPose		    The current pose to blend with the extrapolated pose.
@param InOutCurves	    The current curves to blend with the extrapolated curves.
@param InOutAttributes	The current attributes to blend with the extrapolated attributes.
```

<a id="sym-1282969"></a>

## FAnimNode_Inertialization::GetSkeleton

Source/Runtime/Engine/Classes/Animation/AnimNode_Inertialization.h, строка 481 · prototype

```
class:USkeleton * FAnimNode_Inertialization::GetSkeleton(bool & bInvalidSkeletonIsError,const IPropertyHandle * PropertyHandle)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314302)

<a id="sym-1282970"></a>

## FAnimNode_LinkedAnimGraph::FAnimNode_LinkedAnimGraph

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 27 · prototype

```
FAnimNode_LinkedAnimGraph::FAnimNode_LinkedAnimGraph()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314332)

<a id="sym-1282971"></a>

## FAnimNode_LinkedAnimGraph::SetAnimClass

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 83 · prototype

```
void FAnimNode_LinkedAnimGraph::SetAnimClass(TSubclassOf<UAnimInstance> InClass,const UAnimInstance * InOwningAnimInstance)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314343)

Комментарий исходника

```
Dynamically set the anim class of this linked instance
```

<a id="sym-1282972"></a>

## FAnimNode_LinkedAnimGraph::GetDynamicLinkFunctionName

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 86 · prototype

```
FName FAnimNode_LinkedAnimGraph::GetDynamicLinkFunctionName() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314344)

Комментарий исходника

```
Get the function name we should be linking with when we call DynamicLink/Unlink
```

<a id="sym-1282973"></a>

## FAnimNode_LinkedAnimGraph::GetDynamicLinkTarget

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 89 · prototype

```
UAnimInstance * FAnimNode_LinkedAnimGraph::GetDynamicLinkTarget(UAnimInstance * InOwningAnimInstance) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314345)

Комментарий исходника

```
Get the dynamic link target
```

<a id="sym-1282974"></a>

## FAnimNode_LinkedAnimGraph::Initialize_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 92 · prototype

```
void FAnimNode_LinkedAnimGraph::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314334)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1282975"></a>

## FAnimNode_LinkedAnimGraph::CacheBones_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 93 · prototype

```
void FAnimNode_LinkedAnimGraph::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314336)

<a id="sym-1282976"></a>

## FAnimNode_LinkedAnimGraph::Update_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 94 · prototype

```
void FAnimNode_LinkedAnimGraph::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314337)

<a id="sym-1282977"></a>

## FAnimNode_LinkedAnimGraph::Evaluate_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 95 · prototype

```
void FAnimNode_LinkedAnimGraph::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314338)

<a id="sym-1282978"></a>

## FAnimNode_LinkedAnimGraph::GatherDebugData

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 96 · prototype

```
void FAnimNode_LinkedAnimGraph::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314339)

<a id="sym-1282979"></a>

## FAnimNode_LinkedAnimGraph::InitializeSubGraph_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 99 · prototype

```
void FAnimNode_LinkedAnimGraph::InitializeSubGraph_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314333)

Комментарий исходника

```
Initializes only the sub-graph that this node is linked to
```

<a id="sym-1282980"></a>

## FAnimNode_LinkedAnimGraph::CacheBonesSubGraph_AnyThread

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 102 · prototype

```
void FAnimNode_LinkedAnimGraph::CacheBonesSubGraph_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314335)

Комментарий исходника

```
Caches bones only for the sub graph that this node is linked to
```

<a id="sym-1282981"></a>

## FAnimNode_LinkedAnimGraph::OnInitializeAnimInstance

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 106 · prototype

```
void FAnimNode_LinkedAnimGraph::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314340)

<a id="sym-1282982"></a>

## FAnimNode_LinkedAnimGraph::NeedsOnInitializeAnimInstance

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 107 · function

```
bool FAnimNode_LinkedAnimGraph::NeedsOnInitializeAnimInstance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–107

```
107 Возвращает true
```

<a id="sym-1282983"></a>

## FAnimNode_LinkedAnimGraph::ReinitializeLinkedAnimInstance

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 111 · prototype

```
void FAnimNode_LinkedAnimGraph::ReinitializeLinkedAnimInstance(const UAnimInstance * InOwningAnimInstance,UAnimInstance * InNewAnimInstance=nullptr)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314342)

Комментарий исходника

```
Re-create the linked instances for this node
```

<a id="sym-1282984"></a>

## FAnimNode_LinkedAnimGraph::TeardownInstance

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 114 · prototype

```
void FAnimNode_LinkedAnimGraph::TeardownInstance(const UAnimInstance * InOwningAnimInstance)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314341)

Комментарий исходника

```
Shutdown the currently running instance
```

<a id="sym-1282985"></a>

## FAnimNode_LinkedAnimGraph::CanTeardownLinkedInstance

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 117 · function

```
bool FAnimNode_LinkedAnimGraph::CanTeardownLinkedInstance(const UAnimInstance * LinkedInstance) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 117–117

```
117 Возвращает true
```

<a id="sym-1282986"></a>

## FAnimNode_LinkedAnimGraph::GetTargetClass

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 120 · function

```
UClass * FAnimNode_LinkedAnimGraph::GetTargetClass() const
```

AST · строки 120–123

```
122 Возвращает *InstanceClass
```

<a id="sym-1282987"></a>

## FAnimNode_LinkedAnimGraph::HandleObjectsReinstanced_Impl

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 126 · prototype

```
void FAnimNode_LinkedAnimGraph::HandleObjectsReinstanced_Impl(UObject * InSourceObject,UObject * InTargetObject,const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314350)

<a id="sym-1282988"></a>

## FAnimNode_LinkedAnimGraph::DynamicLink

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 130 · prototype

```
void FAnimNode_LinkedAnimGraph::DynamicLink(UAnimInstance * InOwningAnimInstance)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314346)

Комментарий исходника

```
Link up pose links dynamically with linked instance
```

<a id="sym-1282989"></a>

## FAnimNode_LinkedAnimGraph::DynamicUnlink

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 133 · prototype

```
void FAnimNode_LinkedAnimGraph::DynamicUnlink(UAnimInstance * InOwningAnimInstance)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314347)

Комментарий исходника

```
Break any pose links dynamically with linked instance
```

<a id="sym-1282990"></a>

## FAnimNode_LinkedAnimGraph::FindFunctionInputIndex

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 136 · prototype

```
int32 FAnimNode_LinkedAnimGraph::FindFunctionInputIndex(const FAnimBlueprintFunction & AnimBlueprintFunction,const FName & InInputName)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314348)

Комментарий исходника

```
Helper function for finding function inputs when linking/unlinking
```

<a id="sym-1282991"></a>

## FAnimNode_LinkedAnimGraph::RequestBlend

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 139 · prototype

```
void FAnimNode_LinkedAnimGraph::RequestBlend(const IAnimClassInterface * PriorAnimBPClass,const IAnimClassInterface * NewAnimBPClass)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314349)

Комментарий исходника

```
Request a blend when the active instance changes
```

<a id="sym-1282992"></a>

## FAnimNode_LinkedAnimGraph::InitializeStatID

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimGraph.h, строка 145 · prototype

```
void FAnimNode_LinkedAnimGraph::InitializeStatID()
```

[Разбор связанной реализации](symbols-1315.md#sym-1314351)

<a id="sym-1282993"></a>

## FAnimNode_LinkedAnimLayer::SetLinkedLayerInstance

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimLayer.h, строка 38 · prototype

```
void FAnimNode_LinkedAnimLayer::SetLinkedLayerInstance(const UAnimInstance * InOwningAnimInstance,UAnimInstance * InNewLinkedInstance)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314358)

Комментарий исходника

```
Set the layer's 'overlay' externally managed linked instance.
```

<a id="sym-1282994"></a>

## FAnimNode_LinkedAnimLayer::OnInitializeAnimInstance

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimLayer.h, строка 41 · prototype

```
void FAnimNode_LinkedAnimLayer::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314355)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-1282995"></a>

## FAnimNode_LinkedAnimLayer::NeedsOnInitializeAnimInstance

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimLayer.h, строка 42 · function

```
bool FAnimNode_LinkedAnimLayer::NeedsOnInitializeAnimInstance() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-1282996"></a>

## FAnimNode_LinkedAnimLayer::OnUninitializeAnimInstance

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimLayer.h, строка 43 · prototype

```
void FAnimNode_LinkedAnimLayer::OnUninitializeAnimInstance(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314356)

<a id="sym-1282997"></a>

## FAnimNode_LinkedAnimLayer::InitializeProperties

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimLayer.h, строка 46 · prototype

```
void FAnimNode_LinkedAnimLayer::InitializeProperties(const UObject * InSourceInstance,UClass * InTargetClass)
```

[Разбор связанной реализации](symbols-1315.md#sym-1314359)

Комментарий исходника

```
FAnimNode_CustomProperty interface
```

<a id="sym-1282998"></a>

## FAnimNode_LinkedAnimLayer::GetDynamicLinkFunctionName

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimLayer.h, строка 49 · prototype

```
FName FAnimNode_LinkedAnimLayer::GetDynamicLinkFunctionName() const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314352)

Комментарий исходника

```
FAnimNode_LinkedAnimGraph interface
```

<a id="sym-1282999"></a>

## FAnimNode_LinkedAnimLayer::GetDynamicLinkTarget

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimLayer.h, строка 50 · prototype

```
UAnimInstance * FAnimNode_LinkedAnimLayer::GetDynamicLinkTarget(UAnimInstance * InOwningAnimInstance) const
```

[Разбор связанной реализации](symbols-1315.md#sym-1314353)

<a id="sym-1283000"></a>

## FAnimNode_LinkedAnimLayer::GetTargetClass

Source/Runtime/Engine/Classes/Animation/AnimNode_LinkedAnimLayer.h, строка 51 · function

```
UClass * FAnimNode_LinkedAnimLayer::GetTargetClass() const
```

AST · строки 51–54

```
53 Возвращает *Interface
```

