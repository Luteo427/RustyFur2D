# Записи 211001–212000

[По модулям](README.md) · [Предыдущий том](symbols-0211.md) · [Следующий том](symbols-0213.md)

<a id="sym-211001"></a>

## UAnimGenControls::GetPoseControlToArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 788 · prototype

```
UE_API bool UAnimGenControls::GetPoseControlToArrayViews(TArrayView<FVector> OutLocations,TArrayView<FVector> OutLinearVelocities,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("PoseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210554)

<a id="sym-211002"></a>

## UAnimGenControls::GetTrajectoryControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 792 · prototype

```
UE_API bool UAnimGenControls::GetTrajectoryControlNum(int32 & OutLocationNum,int32 & OutDirectionNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("TrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210555)

<a id="sym-211003"></a>

## UAnimGenControls::GetTrajectoryControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 795 · prototype

```
UE_API bool UAnimGenControls::GetTrajectoryControl(TArray<FVector> & OutLocations,TArray<FVector> & OutDirections,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("TrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210556)

<a id="sym-211004"></a>

## UAnimGenControls::GetTrajectoryControlToArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 796 · prototype

```
UE_API bool UAnimGenControls::GetTrajectoryControlToArrayViews(TArrayView<FVector> OutLocations,TArrayView<FVector> OutDirections,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("TrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210557)

<a id="sym-211005"></a>

## UAnimGenControls::GetLocationTrajectoryControlNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 800 · prototype

```
UE_API bool UAnimGenControls::GetLocationTrajectoryControlNum(int32 & OutLocationNum,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("LocationTrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210558)

<a id="sym-211006"></a>

## UAnimGenControls::GetLocationTrajectoryControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 803 · prototype

```
UE_API bool UAnimGenControls::GetLocationTrajectoryControl(TArray<FVector> & OutLocations,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("LocationTrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210559)

<a id="sym-211007"></a>

## UAnimGenControls::GetLocationTrajectoryControlToArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 804 · prototype

```
UE_API bool UAnimGenControls::GetLocationTrajectoryControlToArrayViews(TArrayView<FVector> OutLocations,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FName Tag=TEXT ("LocationTrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210560)

<a id="sym-211008"></a>

## UAnimGenControls::GetEventControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 808 · prototype

```
UE_API bool UAnimGenControls::GetEventControl(bool & bOutTimeUntilEventKnown,float & OutTimeUntilEvent,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Tag=TEXT ("EventControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210561)

<a id="sym-211009"></a>

## UAnimGenControls::FrameAttributeLocationDistanceFromControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 813 · prototype

```
UE_API bool UAnimGenControls::FrameAttributeLocationDistanceFromControl(FAnimDatabaseFrameAttribute & OutFrameAttribute,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FAnimDatabaseFrameAttribute & LocationFrameAttribute,const float Scale=100.0f,const float Weight=1.0f,const FName Tag=TEXT ("LocationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210562)

<a id="sym-211010"></a>

## UAnimGenControls::FrameAttributeVelocityDistanceFromControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 816 · prototype

```
UE_API bool UAnimGenControls::FrameAttributeVelocityDistanceFromControl(FAnimDatabaseFrameAttribute & OutFrameAttribute,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FAnimDatabaseFrameAttribute & VelocityFrameAttribute,const float Scale=200.0f,const float Weight=1.0f,const FName Tag=TEXT ("LinearVelocityControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210563)

<a id="sym-211011"></a>

## UAnimGenControls::FrameAttributeDirectionDistanceFromControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 819 · prototype

```
UE_API bool UAnimGenControls::FrameAttributeDirectionDistanceFromControl(FAnimDatabaseFrameAttribute & OutFrameAttribute,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FAnimDatabaseFrameAttribute & DirectionFrameAttribute,const float Weight=1.0f,const FName Tag=TEXT ("DirectionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210564)

<a id="sym-211012"></a>

## UAnimGenControls::FrameAttributeRotationDistanceFromControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 822 · prototype

```
UE_API bool UAnimGenControls::FrameAttributeRotationDistanceFromControl(FAnimDatabaseFrameAttribute & OutFrameAttribute,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FAnimDatabaseFrameAttribute & RotationFrameAttribute,const float Weight=1.0f,const FName Tag=TEXT ("RotationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210565)

<a id="sym-211013"></a>

## UAnimGenControls::FrameAttributeEventDistanceFromControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 825 · prototype

```
UE_API bool UAnimGenControls::FrameAttributeEventDistanceFromControl(FAnimDatabaseFrameAttribute & OutFrameAttribute,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FAnimDatabaseFrameAttribute & FrameAttribute,const float Weight=1.0f,const FName Tag=TEXT ("EventControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210566)

<a id="sym-211014"></a>

## UAnimGenControls::FrameAttributeTrajectoryDistanceFromControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 828 · prototype

```
UE_API bool UAnimGenControls::FrameAttributeTrajectoryDistanceFromControl(FAnimDatabaseFrameAttribute & OutFrameAttribute,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const TArray<FAnimDatabaseFrameAttribute> & LocationFrameAttributes,const TArray<FAnimDatabaseFrameAttribute> & DirectionFrameAttributes,const float LocationScale=100.0f,const float LocationWeight=1.0f,const float DirectionWeight=1.0f,const FName Tag=TEXT ("TrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210567)

<a id="sym-211015"></a>

## UAnimGenControls::FrameAttributePoseDistanceFromControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 831 · prototype

```
UE_API bool UAnimGenControls::FrameAttributePoseDistanceFromControl(FAnimDatabaseFrameAttribute & OutFrameAttribute,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const TArray<FAnimDatabaseFrameAttribute> & LocationFrameAttributes,const TArray<FAnimDatabaseFrameAttribute> & LinearVelocityFrameAttributes,const float LocationScale=100.0f,const float LinearVelocityScale=100.0f,const float LocationWeight=1.0f,const float LinearVelocityWeight=1.0f,const float BlendTime=0.2f,const FName Tag=TEXT ("PoseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210569)

<a id="sym-211016"></a>

## UAnimGenControls::ControlSetFrameRanges

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 836 · prototype

```
UE_API FAnimDatabaseFrameRanges UAnimGenControls::ControlSetFrameRanges(const FAnimGenControlSet & ControlSet)
```

[Разбор связанной реализации](symbols-0211.md#sym-210571)

<a id="sym-211017"></a>

## UAnimGenControls::MakeEmptyControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 839 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeEmptyControlSet()
```

[Разбор связанной реализации](symbols-0211.md#sym-210572)

<a id="sym-211018"></a>

## UAnimGenControls::MakeNullControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 842 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeNullControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & ControlSetFrameRanges,const FName Tag=TEXT ("NullControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210573)

<a id="sym-211019"></a>

## UAnimGenControls::MakeBoolControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 845 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeBoolControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameAttribute & BoolFrameAttribute,const FName Tag=TEXT ("BoolControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210574)

<a id="sym-211020"></a>

## UAnimGenControls::MakeFloatControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 848 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeFloatControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameAttribute & FloatFrameAttribute,const FName Tag=TEXT ("FloatControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210575)

<a id="sym-211021"></a>

## UAnimGenControls::MakeLocationControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 851 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeLocationControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameAttribute & LocationFrameAttribute,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag=TEXT ("LocationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210576)

<a id="sym-211022"></a>

## UAnimGenControls::MakeRotationControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 854 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeRotationControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameAttribute & RotationFrameAttribute,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag=TEXT ("RotationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210577)

<a id="sym-211023"></a>

## UAnimGenControls::MakeLinearVelocityControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 857 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeLinearVelocityControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameAttribute & LinearVelocityFrameAttribute,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag=TEXT ("LinearVelocityControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210578)

<a id="sym-211024"></a>

## UAnimGenControls::MakeAngularVelocityControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 860 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeAngularVelocityControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameAttribute & AngularVelocityFrameAttribute,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag=TEXT ("AngularVelocityControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210579)

<a id="sym-211025"></a>

## UAnimGenControls::MakeDirectionControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 863 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeDirectionControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameAttribute & DirectionFrameAttribute,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag=TEXT ("DirectionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210580)

<a id="sym-211026"></a>

## UAnimGenControls::MakeTimeControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 866 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeTimeControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameAttribute & TimeFrameAttribute,const FAnimDatabaseFrameAttribute & RelativeTimeFrameAttribute,const FName Tag=TEXT ("TimeControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210581)

<a id="sym-211027"></a>

## UAnimGenControls::MakeExclusiveDiscreteControlSetFromConstant

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 869 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeExclusiveDiscreteControlSetFromConstant(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & ControlSetFrameRanges,const int32 DiscreteIndex,const int32 Size,const FName Tag=TEXT ("ExclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210582)

<a id="sym-211028"></a>

## UAnimGenControls::MakeTrajectoryControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 872 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeTrajectoryControlSet(FAnimGenControlObject & Object,const TArray<FAnimDatabaseFrameAttribute> & LocationFrameAttributes,const TArray<FAnimDatabaseFrameAttribute> & DirectionFrameAttributes,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag=TEXT ("TrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210583)

<a id="sym-211029"></a>

## UAnimGenControls::MakeTrajectoryControlSetFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 873 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeTrajectoryControlSetFromArrayViews(FAnimGenControlObject & Object,const TArrayView<const FAnimDatabaseFrameAttribute> LocationFrameAttributes,const TArrayView<const FAnimDatabaseFrameAttribute> DirectionFrameAttributes,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag=TEXT ("TrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210584)

<a id="sym-211030"></a>

## UAnimGenControls::MakeLocationTrajectoryControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 876 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeLocationTrajectoryControlSet(FAnimGenControlObject & Object,const TArray<FAnimDatabaseFrameAttribute> & LocationFrameAttributes,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag=TEXT ("LocationTrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210585)

<a id="sym-211031"></a>

## UAnimGenControls::MakeLocationTrajectoryControlSetFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 877 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeLocationTrajectoryControlSetFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FAnimDatabaseFrameAttribute> LocationFrameAttributes,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag=TEXT ("LocationTrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210586)

<a id="sym-211032"></a>

## UAnimGenControls::MakePoseControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 880 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakePoseControlSet(FAnimGenControlObject & Object,const TArray<FAnimDatabaseFrameAttribute> & LocationFrameAttributes,const TArray<FAnimDatabaseFrameAttribute> & LinearVelocityFrameAttributes,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag=TEXT ("PoseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210587)

<a id="sym-211033"></a>

## UAnimGenControls::MakePoseControlSetFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 881 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakePoseControlSetFromArrayViews(FAnimGenControlObject & Object,const TArrayView<const FAnimDatabaseFrameAttribute> LocationFrameAttributes,const TArrayView<const FAnimDatabaseFrameAttribute> LinearVelocityFrameAttributes,const FAnimDatabaseFrameAttribute & RelativeTransformFrameAttribute,const FName Tag=TEXT ("PoseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210588)

<a id="sym-211034"></a>

## UAnimGenControls::MakeStructControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 884 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeStructControlSet(FAnimGenControlObject & Object,const TMap<FName,FAnimGenControlSet> & Elements,const FName Tag=TEXT ("StructControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210589)

<a id="sym-211035"></a>

## UAnimGenControls::MakeStructControlSetFromArrays

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 885 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeStructControlSetFromArrays(FAnimGenControlObject & Object,const TArray<FName> & ElementNames,TArray<FAnimGenControlSet> & Elements,const FName Tag=TEXT ("StructControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210590)

<a id="sym-211036"></a>

## UAnimGenControls::MakeStructControlSetFromArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 886 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeStructControlSetFromArrayViews(FAnimGenControlObject & Object,const TArrayView<const FName> ElementNames,TArrayView<const FAnimGenControlSet> Elements,const FName Tag=TEXT ("StructControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210591)

<a id="sym-211037"></a>

## UAnimGenControls::MakeExclusiveUnionControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 889 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeExclusiveUnionControlSet(FAnimGenControlObject & Object,const FName ElementName,const FAnimGenControlSet & Element,const FName Tag=TEXT ("ExclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210592)

<a id="sym-211038"></a>

## UAnimGenControls::MakeEmptyInclusiveUnionControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 892 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeEmptyInclusiveUnionControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & ControlSetFrameRanges,const FName Tag=TEXT ("InclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210593)

<a id="sym-211039"></a>

## UAnimGenControls::MakeInclusiveUnionControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 895 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeInclusiveUnionControlSet(FAnimGenControlObject & Object,const TMap<FName,FAnimGenControlSet> & Elements,const FName Tag=TEXT ("InclusiveUnionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210594)

<a id="sym-211040"></a>

## UAnimGenControls::MakeOptionalControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 898 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeOptionalControlSet(FAnimGenControlObject & Object,const FAnimGenControlSet & InControlSet,const FAnimDatabaseFrameAttribute & ValidFrameAttribute,const FName Tag=TEXT ("OptionalControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210597)

<a id="sym-211041"></a>

## UAnimGenControls::MakeOptionalNullControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 901 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeOptionalNullControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & ControlSetFrameRanges,const FName Tag=TEXT ("OptionalControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210595)

<a id="sym-211042"></a>

## UAnimGenControls::MakeOptionalValidControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 904 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeOptionalValidControlSet(FAnimGenControlObject & Object,const FAnimGenControlSet & InControlSet,const FName Tag=TEXT ("OptionalControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210596)

<a id="sym-211043"></a>

## UAnimGenControls::MakeEnumControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 907 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeEnumControlSet(FAnimGenControlObject & Object,const UEnum * Enum,const uint8 EnumValue,const FAnimDatabaseFrameRanges & ControlSetFrameRanges,const FName Tag=TEXT ("EnumControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210598)

<a id="sym-211044"></a>

## UAnimGenControls::MakeEventControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 910 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeEventControlSet(FAnimGenControlObject & Object,const FAnimDatabaseFrameAttribute & EventFrameAttribute,const FName Tag=TEXT ("EventControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210599)

<a id="sym-211045"></a>

## UAnimGenControls::MakeSetControlSetFromArray

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 913 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeSetControlSetFromArray(FAnimGenControlObject & Object,const TArray<FAnimGenControlSet> & Elements,const TArray<FAnimDatabaseFrameAttribute> & ElementMasks,const FName Tag=TEXT ("SetControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210600)

<a id="sym-211046"></a>

## UAnimGenControls::MakeSetControlSetFromArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 914 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeSetControlSetFromArrayView(FAnimGenControlObject & Object,const TArrayView<const FAnimGenControlSet> Elements,const TArrayView<const FAnimDatabaseFrameAttribute> ElementMasks,const FName Tag=TEXT ("SetControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210601)

<a id="sym-211047"></a>

## UAnimGenControls::MakeEncodingControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 917 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeEncodingControlSet(FAnimGenControlObject & Object,const FAnimGenControlSet & Element,const FName Tag=TEXT ("EncodingControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210602)

<a id="sym-211048"></a>

## UAnimGenControls::MakeNamedInclusiveDiscreteControlSetFromFrameRanges

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 920 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeNamedInclusiveDiscreteControlSetFromFrameRanges(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & FrameRanges,const TMap<FName,FAnimDatabaseFrameRanges> & ElementMap,const FName Tag=TEXT ("NamedInclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210603)

<a id="sym-211049"></a>

## UAnimGenControls::MakeNamedInclusiveDiscreteControlSetFromFrameRangesArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 921 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeNamedInclusiveDiscreteControlSetFromFrameRangesArrayViews(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> ElementNames,const TArrayView<const FAnimDatabaseFrameRanges> ElementFrameRanges,const FName Tag=TEXT ("NamedInclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210604)

<a id="sym-211050"></a>

## UAnimGenControls::MakeNamedInclusiveDiscreteControlSetFromAnimNotifyStates

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 924 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeNamedInclusiveDiscreteControlSetFromAnimNotifyStates(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TMap<FName,TSubclassOf<UAnimNotifyState>> & AnimNotifyStateMap,const FName Tag=TEXT ("NamedInclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210605)

<a id="sym-211051"></a>

## UAnimGenControls::MakeNamedInclusiveDiscreteControlSetFromAnimNotifyStatesArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 925 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeNamedInclusiveDiscreteControlSetFromAnimNotifyStatesArrayViews(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> ElementNames,const TArrayView<const TSubclassOf<UAnimNotifyState>> ElementAnimNotifyStates,const FName Tag=TEXT ("NamedInclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210606)

<a id="sym-211052"></a>

## UAnimGenControls::MakeNamedExclusiveDiscreteControlSetFromFrameRanges

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 928 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeNamedExclusiveDiscreteControlSetFromFrameRanges(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & FrameRanges,const TMap<FName,FAnimDatabaseFrameRanges> & ElementMap,const FName DefaultElementName,const FName Tag=TEXT ("NamedExclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210607)

<a id="sym-211053"></a>

## UAnimGenControls::MakeNamedExclusiveDiscreteControlSetFromFrameRangesArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 929 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeNamedExclusiveDiscreteControlSetFromFrameRangesArrayViews(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> ElementNames,const TArrayView<const FAnimDatabaseFrameRanges> ElementFrameRanges,const FName DefaultElementName,const FName Tag=TEXT ("NamedExclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210608)

<a id="sym-211054"></a>

## UAnimGenControls::MakeNamedExclusiveDiscreteControlSetFromAnimNotifyStates

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 932 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeNamedExclusiveDiscreteControlSetFromAnimNotifyStates(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TMap<FName,TSubclassOf<UAnimNotifyState>> & AnimNotifyStateMap,const FName DefaultElementName,const FName Tag=TEXT ("NamedExclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210609)

<a id="sym-211055"></a>

## UAnimGenControls::MakeNamedExclusiveDiscreteControlSetFromAnimNotifyStatesArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 933 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeNamedExclusiveDiscreteControlSetFromAnimNotifyStatesArrayViews(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> ElementNames,const TArrayView<const TSubclassOf<UAnimNotifyState>> ElementAnimNotifyStates,const FName DefaultElementName,const FName Tag=TEXT ("NamedExclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210610)

<a id="sym-211056"></a>

## UAnimGenControls::MakeNamedSparseControlSetFromFrameRanges

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 936 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeNamedSparseControlSetFromFrameRanges(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & FrameRanges,const TMap<FName,FAnimDatabaseFrameAttribute> & ElementMap,const FName Tag=TEXT ("NamedSparseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210611)

<a id="sym-211057"></a>

## UAnimGenControls::MakeNamedSparseControlSetFromFrameRangesArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 937 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeNamedSparseControlSetFromFrameRangesArrayViews(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const FName> ElementNames,const TArrayView<const FAnimDatabaseFrameAttribute> ElementFrameValues,const FName Tag=TEXT ("NamedSparseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210612)

<a id="sym-211058"></a>

## UAnimGenControls::MakeRootLinearVelocityControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 942 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeRootLinearVelocityControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName Tag=TEXT ("LinearVelocityControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210613)

<a id="sym-211059"></a>

## UAnimGenControls::MakeRootAngularVelocityControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 945 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeRootAngularVelocityControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName Tag=TEXT ("AngularVelocityControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210614)

<a id="sym-211060"></a>

## UAnimGenControls::MakeFutureRootLinearVelocityControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 948 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeFutureRootLinearVelocityControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const float FutureTime=0.25f,const FName Tag=TEXT ("LinearVelocityControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210615)

<a id="sym-211061"></a>

## UAnimGenControls::MakeFutureRootDirectionControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 951 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeFutureRootDirectionControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const float FutureTime=0.25f,const FVector ForwardVector=FVector (0.0f,1.0f,0.0f),const FName Tag=TEXT ("DirectionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210616)

<a id="sym-211062"></a>

## UAnimGenControls::MakeRootLocationAtRangeEndControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 954 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeRootLocationAtRangeEndControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName Tag=TEXT ("LocationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210617)

<a id="sym-211063"></a>

## UAnimGenControls::MakeRootDirectionAtRangeEndControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 957 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeRootDirectionAtRangeEndControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FVector ForwardVector=FVector (0.0,1.0f,0.0f),const FName Tag=TEXT ("DirectionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210618)

<a id="sym-211064"></a>

## UAnimGenControls::MakeTrajectoryControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 960 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeTrajectoryControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 SampleNum=4,const float FutureTime=1.0f,const float PastTime=0.0f,const FVector ForwardVector=FVector (0.0,1.0f,0.0f),const FName Tag=TEXT ("TrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210619)

<a id="sym-211065"></a>

## UAnimGenControls::MakeLookAtTrajectoryControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 963 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeLookAtTrajectoryControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 LookAtBoneIndex,const int32 SampleNum=4,const float FutureTime=1.0f,const float PastTime=0.0f,const FVector LocalDirection=FVector (0.0,1.0f,0.0f),const float DirectionSmoothingAmount=15.0f,const FName Tag=TEXT ("TrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210620)

<a id="sym-211066"></a>

## UAnimGenControls::MakeLocationTrajectoryControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 966 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeLocationTrajectoryControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 SampleNum=4,const float FutureTime=1.0f,const float PastTime=0.0f,const FName Tag=TEXT ("LocationTrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210621)

<a id="sym-211067"></a>

## UAnimGenControls::MakeBoolControlSetFromConstant

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 969 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeBoolControlSetFromConstant(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & FrameRanges,const bool bValue,const FName Tag=TEXT ("BoolControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210622)

<a id="sym-211068"></a>

## UAnimGenControls::MakeBoolControlSetFromMirrored

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 972 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeBoolControlSetFromMirrored(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName Tag=TEXT ("BoolControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210623)

<a id="sym-211069"></a>

## UAnimGenControls::MakeBoolControlSetFromNotMirrored

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 975 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeBoolControlSetFromNotMirrored(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName Tag=TEXT ("BoolControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210624)

<a id="sym-211070"></a>

## UAnimGenControls::MakeBoolControlSetFromActiveRanges

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 978 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeBoolControlSetFromActiveRanges(FAnimGenControlObject & Object,const FAnimDatabaseFrameRanges & Active,const FAnimDatabaseFrameRanges & FrameRanges,const FName Tag=TEXT ("BoolControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210625)

<a id="sym-211071"></a>

## UAnimGenControls::MakeBoolControlSetFromAnimNotifyState

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 981 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeBoolControlSetFromAnimNotifyState(FAnimGenControlObject & Object,const UAnimDatabase * Database,const TSubclassOf<UAnimNotifyState> AnimNotifyState,const FAnimDatabaseFrameRanges & FrameRanges,const FName Tag=TEXT ("BoolControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210626)

<a id="sym-211072"></a>

## UAnimGenControls::MakeBoneGlobalLocationControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 984 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeBoneGlobalLocationControlSet(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const FName Tag=TEXT ("LocationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210627)

<a id="sym-211073"></a>

## UAnimGenControls::MakeBoneGlobalLocationControlSetFromName

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 987 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeBoneGlobalLocationControlSetFromName(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const FName Tag=TEXT ("LocationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210628)

<a id="sym-211074"></a>

## UAnimGenControls::MakeBoneGlobalLocationAtNearestFramesControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 990 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeBoneGlobalLocationAtNearestFramesControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const FAnimDatabaseFrames & Frames,const FName Tag=TEXT ("LocationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210629)

<a id="sym-211075"></a>

## UAnimGenControls::MakeBoneGlobalLocationAtNearestFramesControlSetFromDatabaseBoneName

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 993 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeBoneGlobalLocationAtNearestFramesControlSetFromDatabaseBoneName(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const FAnimDatabaseFrames & Frames,const FName Tag=TEXT ("LocationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210630)

<a id="sym-211076"></a>

## UAnimGenControls::MakeBoneGlobalDirectionAtNearestFramesControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 996 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeBoneGlobalDirectionAtNearestFramesControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const FAnimDatabaseFrames & Frames,const FVector LocalDirection=FVector::ForwardVector,const FName Tag=TEXT ("DirectionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210631)

<a id="sym-211077"></a>

## UAnimGenControls::MakeBoneGlobalDirectionAtNearestFramesControlSetFromDatabaseBoneName

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 999 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeBoneGlobalDirectionAtNearestFramesControlSetFromDatabaseBoneName(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const FAnimDatabaseFrames & Frames,const FVector LocalDirection=FVector::ForwardVector,const FName Tag=TEXT ("DirectionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210632)

<a id="sym-211078"></a>

## UAnimGenControls::MakeBoneGlobalDirectionControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 1002 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeBoneGlobalDirectionControlSet(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const int32 BoneIndex,const FVector ForwardVector=FVector (0.0,1.0f,0.0f),const FName Tag=TEXT ("DirectionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210633)

<a id="sym-211079"></a>

## UAnimGenControls::MakeBoneGlobalDirectionControlSetFromName

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 1005 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeBoneGlobalDirectionControlSetFromName(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const FName BoneName,const FVector ForwardVector=FVector (0.0,1.0f,0.0f),const FName Tag=TEXT ("DirectionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210634)

<a id="sym-211080"></a>

## UAnimGenControls::MakePoseControlSetFromDatabase

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 1008 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakePoseControlSetFromDatabase(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArray<int32> & BoneIndices,const FName Tag=TEXT ("PoseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210635)

<a id="sym-211081"></a>

## UAnimGenControls::MakePoseControlSetFromDatabaseArrayView

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 1009 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakePoseControlSetFromDatabaseArrayView(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,const TArrayView<const int32> BoneIndices,const FName Tag=TEXT ("PoseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210636)

<a id="sym-211082"></a>

## UAnimGenControls::MakeTimeUntilNearestAnimNotifyControlSet

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 1012 · prototype

```
UE_API FAnimGenControlSet UAnimGenControls::MakeTimeUntilNearestAnimNotifyControlSet(FAnimGenControlObject & Object,const UAnimDatabase * Database,const FAnimDatabaseFrameRanges & FrameRanges,TSubclassOf<UAnimNotify> AnimNotifyClass,const FName Tag=TEXT ("TimeControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210637)

<a id="sym-211083"></a>

## UAnimGenControls::DrawDebugLocationControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 1018 · prototype

```
UE_API bool UAnimGenControls::DrawDebugLocationControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FLinearColor DrawColor=FLinearColor::Red,const float DrawRadius=10.0f,const float Thickness=0.0f,const int32 SegmentNum=8,const FName Tag=TEXT ("LocationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210638)

<a id="sym-211084"></a>

## UAnimGenControls::DrawDebugRotationControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 1021 · prototype

```
UE_API bool UAnimGenControls::DrawDebugRotationControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FVector DrawLocation=FVector::ZeroVector,const float DrawRadius=10.0f,const float Thickness=0.0f,const FName Tag=TEXT ("RotationControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210639)

<a id="sym-211085"></a>

## UAnimGenControls::DrawDebugLinearVelocityControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 1024 · prototype

```
UE_API bool UAnimGenControls::DrawDebugLinearVelocityControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FVector DrawLocation=FVector::ZeroVector,const FLinearColor DrawColor=FLinearColor::Red,const float DrawVelocityScale=1.0f,const float Thickness=0.0f,const FName Tag=TEXT ("LinearVelocityControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210640)

<a id="sym-211086"></a>

## UAnimGenControls::DrawDebugAngularVelocityControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 1027 · prototype

```
UE_API bool UAnimGenControls::DrawDebugAngularVelocityControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FVector DrawLocation=FVector::ZeroVector,const FLinearColor DrawColor=FLinearColor::Red,const float DrawVelocityScale=1.0f,const float Thickness=0.0f,const FName Tag=TEXT ("AngularVelocityControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210641)

<a id="sym-211087"></a>

## UAnimGenControls::DrawDebugDirectionControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 1030 · prototype

```
UE_API bool UAnimGenControls::DrawDebugDirectionControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FVector DrawLocation=FVector::ZeroVector,const FLinearColor DrawColor=FLinearColor::Red,const float DrawArrowLength=100.0f,const float ArrowHeadScale=1.0f,const float Thickness=0.0f,const FName Tag=TEXT ("DirectionControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210642)

<a id="sym-211088"></a>

## UAnimGenControls::DrawDebugPoseControlFromPoseState

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 1033 · prototype

```
UE_API bool UAnimGenControls::DrawDebugPoseControlFromPoseState(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FAnimDatabasePoseState & PoseState,const TArray<int32> & BoneIndices,const FLinearColor DrawColor=FLinearColor::Red,const float DrawVelocityLineScale=0.1f,const float Thickness=0.0f,const FName Tag=TEXT ("PoseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210644)

<a id="sym-211089"></a>

## UAnimGenControls::DrawDebugPoseControlFromPoseStateArrayViews

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 1034 · prototype

```
UE_API bool UAnimGenControls::DrawDebugPoseControlFromPoseStateArrayViews(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FAnimDatabasePoseState & PoseState,const TArrayView<const int32> BoneIndices,const FLinearColor DrawColor=FLinearColor::Red,const float DrawVelocityLineScale=0.1f,const float Thickness=0.0f,const FName Tag=TEXT ("PoseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210643)

<a id="sym-211090"></a>

## UAnimGenControls::DrawDebugTrajectoryControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 1037 · prototype

```
UE_API bool UAnimGenControls::DrawDebugTrajectoryControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FLinearColor DrawColor=FLinearColor::Red,const float DrawArrowLength=25.0f,const float PointRadius=5.0f,const float ArrowHeadScale=1.0f,const float Thickness=0.0f,const int32 SegmentNum=8,const FName Tag=TEXT ("TrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210645)

<a id="sym-211091"></a>

## UAnimGenControls::DrawDebugLocationTrajectoryControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 1040 · prototype

```
UE_API bool UAnimGenControls::DrawDebugLocationTrajectoryControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FTransform & RelativeTransform=FTransform (),const FLinearColor DrawColor=FLinearColor::Red,const float PointRadius=5.0f,const float Thickness=0.0f,const int32 SegmentNum=8,const FName Tag=TEXT ("LocationTrajectoryControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210646)

<a id="sym-211092"></a>

## UAnimGenControls::DrawDebugNamedExclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 1043 · prototype

```
UE_API bool UAnimGenControls::DrawDebugNamedExclusiveDiscreteControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Label,const FVector & Location,const FRotator & Rotation,const float Scale=10.0f,const FLinearColor DrawColor=FLinearColor::Red,const float Thickness=0.0f,const FName Tag=TEXT ("NamedExclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210647)

<a id="sym-211093"></a>

## UAnimGenControls::DrawDebugNamedInclusiveDiscreteControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 1046 · prototype

```
UE_API bool UAnimGenControls::DrawDebugNamedInclusiveDiscreteControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Label,const FVector & Location,const FRotator & Rotation,const float Scale=10.0f,const FLinearColor DrawColor=FLinearColor::Red,const float Thickness=0.0f,const FName Tag=TEXT ("NamedInclusiveDiscreteControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210648)

<a id="sym-211094"></a>

## UAnimGenControls::DrawDebugNamedSparseControl

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenControl.h, строка 1049 · prototype

```
UE_API bool UAnimGenControls::DrawDebugNamedSparseControl(const FDebugDrawer & Drawer,const FAnimGenControlObject & Object,const FAnimGenControlObjectElement Element,const FName Label,const FVector & Location,const FRotator & Rotation,const float Scale=10.0f,const FLinearColor DrawColor=FLinearColor::Red,const float Thickness=0.0f,const FName Tag=TEXT ("NamedSparseControl"))
```

[Разбор связанной реализации](symbols-0211.md#sym-210649)

<a id="sym-211095"></a>

## UAnimGenControllerTrainingSettings::ForceRefresh

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenController.h, строка 236 · prototype

```
UE_API void UAnimGenControllerTrainingSettings::ForceRefresh()
```

[Разбор связанной реализации](symbols-0211.md#sym-210650)

Комментарий исходника

```
Forces the Update function to refresh the internal state
```

<a id="sym-211096"></a>

## UAnimGenControllerTrainingSettings::LoadDatabaseAsync

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenController.h, строка 239 · prototype

```
UE_API void UAnimGenControllerTrainingSettings::LoadDatabaseAsync()
```

[Разбор связанной реализации](symbols-0211.md#sym-210651)

Комментарий исходника

```
Load the current database.
```

<a id="sym-211097"></a>

## UAnimGenControllerTrainingSettings::LoadAutoEncoderAsync

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenController.h, строка 242 · prototype

```
UE_API void UAnimGenControllerTrainingSettings::LoadAutoEncoderAsync()
```

[Разбор связанной реализации](symbols-0211.md#sym-210653)

Комментарий исходника

```
Load the current auto-encoder.
```

<a id="sym-211098"></a>

## UAnimGenControllerTrainingSettings::PostEditChangeProperty

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenController.h, строка 245 · prototype

```
UE_API void UAnimGenControllerTrainingSettings::PostEditChangeProperty(struct FPropertyChangedEvent & Event)
```

[Разбор связанной реализации](symbols-0211.md#sym-210655)

Комментарий исходника

```
We use this async load changes to Database/AutoEncoder
```

<a id="sym-211099"></a>

## UAnimGenControllerTrainingSettings::Update

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenController.h, строка 313 · prototype

```
UE_API bool UAnimGenControllerTrainingSettings::Update()
```

[Разбор связанной реализации](symbols-0211.md#sym-210657)

Комментарий исходника

```
Checks if ControlSets needs updating, and if so updates it. returns true if ControlSets was updated (and therefore the UI may need updating),
otherwise false.
```

<a id="sym-211100"></a>

## UAnimGenControllerTrainingSettings::UpdateQueryEntries

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenController.h, строка 318 · prototype

```
UE_API void UAnimGenControllerTrainingSettings::UpdateQueryEntries()
```

[Разбор связанной реализации](symbols-0211.md#sym-210656)

Комментарий исходника

```
Internal function for updating the QueryEntries array from an updated QueryRanges
```

<a id="sym-211101"></a>

## UAnimGenController::UAnimGenController

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenController.h, строка 467 · prototype

```
UE_API UAnimGenController::UAnimGenController(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0211.md#sym-210658)

<a id="sym-211102"></a>

## UAnimGenController::IsValid

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenController.h, строка 473 · prototype

```
UE_API bool UAnimGenController::IsValid() const
```

[Разбор связанной реализации](symbols-0211.md#sym-210659)

Комментарий исходника

```
Check if the controller is valid and trained
```

<a id="sym-211103"></a>

## UAnimGenController::Invalidate

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenController.h, строка 477 · prototype

```
UE_API void UAnimGenController::Invalidate()
```

[Разбор связанной реализации](symbols-0211.md#sym-210660)

Комментарий исходника

```
Reset the controller back to an untrained state
```

<a id="sym-211104"></a>

## UAnimGenController::NormalizeEncodedPoseVectors

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenController.h, строка 482 · prototype

```
UE_API void UAnimGenController::NormalizeEncodedPoseVectors(const TLearningArrayView<2,float> OutNormalizedEncodedPoseVectors,const TLearningArrayView<2,const float> InUnnormalizedEncodedPoseVectors) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210661)

Комментарий исходника

```
Normalize encoded pose vectors to make them appropriate for the controller
```

<a id="sym-211105"></a>

## UAnimGenController::NormalizeEncodedPoseVectorsInplace

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenController.h, строка 487 · prototype

```
UE_API void UAnimGenController::NormalizeEncodedPoseVectorsInplace(const TLearningArrayView<2,float> InOutEncodedPoseVectors) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210662)

Комментарий исходника

```
Normalize encoded pose vectors in-place to make them appropriate for the controller
```

<a id="sym-211106"></a>

## UAnimGenController::DenormalizeEncodedPoseVectors

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenController.h, строка 490 · prototype

```
UE_API void UAnimGenController::DenormalizeEncodedPoseVectors(const TLearningArrayView<2,float> OutUnnormalizedEncodedPoseVectors,const TLearningArrayView<2,const float> InNormalizedEncodedPoseVectors) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210663)

Комментарий исходника

```
De-normalize encoded pose vectors produced by the controller
```

<a id="sym-211107"></a>

## UAnimGenController::ClampNormalizedPoseVectorsInplace

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenController.h, строка 495 · prototype

```
UE_API void UAnimGenController::ClampNormalizedPoseVectorsInplace(const TLearningArrayView<2,float> InOutNormalizedEncodedPoseVectors) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210664)

Комментарий исходника

```
Clamp encoded pose vectors produced by the controller to within a valid range
```

<a id="sym-211108"></a>

## UAnimGenController::ScaleSamplingNoiseInplace

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenController.h, строка 498 · prototype

```
UE_API void UAnimGenController::ScaleSamplingNoiseInplace(const TLearningArrayView<2,float> InOutSamplingNoise) const
```

[Разбор связанной реализации](symbols-0211.md#sym-210665)

Комментарий исходника

```
Scale initial sampling noise in place to match normalized encoded pose vectors standard deviation
```

<a id="sym-211109"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimGenLog.h, строка 10 · prototype

```
UE_API DECLARE_LOG_CATEGORY_EXTERN(LogAnimGen,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-211110"></a>

## FAnimNode_AnimGenController::Initialize_AnyThread

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimNode_AnimGenController.h, строка 224 · prototype

```
UE_API void FAnimNode_AnimGenController::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0211.md#sym-210667)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-211111"></a>

## FAnimNode_AnimGenController::Update_AnyThread

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimNode_AnimGenController.h, строка 225 · prototype

```
UE_API void FAnimNode_AnimGenController::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0211.md#sym-210668)

<a id="sym-211112"></a>

## FAnimNode_AnimGenController::Evaluate_AnyThread

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/Public/AnimNode_AnimGenController.h, строка 226 · prototype

```
UE_API void FAnimNode_AnimGenController::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0211.md#sym-210669)

<a id="sym-211113"></a>

## FAnimGenEditorModule::StartupModule

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditor.cpp, строка 15 · function

```
void FAnimGenEditorModule::StartupModule()
```

AST · строки 15–26

```
18 Вызывает FEditorModeRegistry::Get().RegisterMode<UE::AnimGen::Editor::FAutoEncoderMode>(UE::AnimGen::Editor::FAutoEncoderMode::EditorModeId, LOCTEXT("AnimGenEditorAutoEncoderModeName", "AnimGenAutoEncoder"))
19 Вызывает FEditorModeRegistry::Get().RegisterMode<UE::AnimGen::Editor::FControllerMode>(UE::AnimGen::Editor::FControllerMode::EditorModeId, LOCTEXT("AnimGenEditorControllerModeName", "AnimGenController"))
21 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
22 Вызывает PropertyModule.RegisterCustomClassLayout("AnimGenAutoEncoder", FOnGetDetailCustomizationInstance::CreateStatic(&UE::AnimGen::Editor::FAutoEncoderDetails::MakeInstance))
23 Вызывает PropertyModule.RegisterCustomClassLayout("AnimGenController", FOnGetDetailCustomizationInstance::CreateStatic(&UE::AnimGen::Editor::FControllerDetails::MakeInstance))
24 Вызывает PropertyModule.RegisterCustomClassLayout("AnimGenAutoEncoderTrainingSettings", FOnGetDetailCustomizationInstance::CreateStatic(&UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::MakeInstance))
25 Вызывает PropertyModule.RegisterCustomClassLayout("AnimGenControllerTrainingSettings", FOnGetDetailCustomizationInstance::CreateStatic(&UE::AnimGen::Editor::FControllerTrainingSettingsDetails::MakeInstance))
```

<a id="sym-211114"></a>

## FAnimGenEditorModule::ShutdownModule

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditor.cpp, строка 28 · function

```
void FAnimGenEditorModule::ShutdownModule()
```

AST · строки 28–42

```
31 Вызывает FEditorModeRegistry::Get().UnregisterMode(UE::AnimGen::Editor::FAutoEncoderMode::EditorModeId)
32 Вызывает FEditorModeRegistry::Get().UnregisterMode(UE::AnimGen::Editor::FControllerMode::EditorModeId)
34 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
36   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
37   Вызывает PropertyModule.UnregisterCustomClassLayout("AnimGenAutoEncoder")
38   Вызывает PropertyModule.UnregisterCustomClassLayout("AnimGenController")
39   Вызывает PropertyModule.UnregisterCustomClassLayout("AnimGenAutoEncoderTrainingSettings")
40   Вызывает PropertyModule.UnregisterCustomClassLayout("AnimGenControllerTrainingSettings")
```

<a id="sym-211115"></a>

## UE::AnimGen::Editor::AutoEncoder::Private::GetRangeOffset

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderMode.cpp, строка 39 · function

```
FVector UE::AnimGen::Editor::AutoEncoder::Private::GetRangeOffset(const int32 CharacterIdx,const int32 CharacterNum,const float Spacing,const bool bOffsetRanges,const bool bOffsetRangesInGrid)
```

AST · строки 39–57

```
46 Объявляет — const int32 GridRows = FMath::CeilToInt(FMath::Sqrt((float)CharacterNum));
48 Возвращает bOffsetRanges ? bOffsetRangesInGrid ? FVector( Spacing * (CharacterIdx % GridRows) - 0.5f * Spacing * (GridRows - 1), Spacing * (CharacterIdx / GridRows) - 0.5f * Spacing * (GridRows - 1), 0.0f) : FVector( Spacing * CharacterIdx - 0.5f * Spacing * (CharacterNum - 1), 0.0f, 0.0f) : FVector::ZeroVector
```

<a id="sym-211116"></a>

## UE::AnimGen::Editor::AutoEncoder::Private::AdjustTransformRootTransform

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderMode.cpp, строка 59 · function

```
void UE::AnimGen::Editor::AutoEncoder::Private::AdjustTransformRootTransform(FVector & InOutLocation,FQuat4f & InOutRotation,FVector3f & InOutLinearVelocity,FVector3f & InOutAngularVelocity,const FVector Offset,const FTransform RelativeTransform,const bool bDisableRootTranslation,const bool bDisableRootRotation)
```

AST · строки 59–94

```
69 Объявляет — const FTransform RootOffsetTransform = FTransform(FQuat::Identity, Offset, FVector::OneVector);
70 Объявляет — const FTransform RootAdjustmenTransform = RelativeTransform.Inverse() * RootOffsetTransform;
72 Если (bDisableRootTranslation && bDisableRootRotation)
74   Объявляет — const FQuat4f RootRotationOffset = InOutRotation;
75   Записывает в InOutLocation значение RootOffsetTransform.GetLocation()
76   Записывает в InOutRotation значение FQuat4f::Identity
77   Записывает в InOutLinearVelocity значение RootRotationOffset.UnrotateVector(InOutLinearVelocity)
78   Записывает в InOutAngularVelocity значение RootRotationOffset.UnrotateVector(InOutAngularVelocity)
80 Иначе
80   Если (bDisableRootTranslation)
82     Записывает в InOutLocation значение RootOffsetTransform.GetLocation()
83     Записывает в InOutRotation значение ((FQuat4f)RootAdjustmenTransform.GetRotation()) * InOutRotation
84     Записывает в InOutLinearVelocity значение (FVector3f)RootAdjustmenTransform.TransformVectorNoScale((FVector)InOutLinearVelocity)
85     Записывает в InOutAngularVelocity значение (FVector3f)RootAdjustmenTransform.TransformVectorNoScale((FVector)InOutAngularVelocity)
87   Иначе
89     Записывает в InOutLocation значение RootAdjustmenTransform.TransformPosition(InOutLocation)
90     Записывает в InOutRotation значение ((FQuat4f)RootAdjustmenTransform.GetRotation()) * InOutRotation
91     Записывает в InOutLinearVelocity значение (FVector3f)RootAdjustmenTransform.TransformVectorNoScale((FVector)InOutLinearVelocity)
92     Записывает в InOutAngularVelocity значение (FVector3f)RootAdjustmenTransform.TransformVectorNoScale((FVector)InOutAngularVelocity)
```

<a id="sym-211117"></a>

## UE::AnimGen::Editor::FAutoEncoderMode::FAutoEncoderMode

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderMode.cpp, строка 99 · prototype

```
UE::AnimGen::Editor::FAutoEncoderMode::FAutoEncoderMode()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-211118"></a>

## UE::AnimGen::Editor::FAutoEncoderMode::~FAutoEncoderMode

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderMode.cpp, строка 100 · prototype

```
UE::AnimGen::Editor::FAutoEncoderMode::~FAutoEncoderMode()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-211119"></a>

## UE::AnimGen::Editor::FAutoEncoderMode::Tick

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderMode.cpp, строка 102 · function

```
void UE::AnimGen::Editor::FAutoEncoderMode::Tick(FEditorViewportClient * EditorViewportClient,float DeltaTime)
```

AST с фрагментами · строки 102–877

```
104 Вызывает FEdMode::Tick(EditorViewportClient, DeltaTime)
108 Объявляет — AnimDatabase::Editor::FViewportClient* ViewportClient = static_cast<AnimDatabase::Editor::FViewportClient*>(EditorViewportClient);
109 Вызывает check(ViewportClient)
110 Вызывает ViewportClient->ClearWarningMessage()
114 Объявляет — TSharedPtr<FAutoEncoderToolkit> EditorToolKit = StaticCastSharedPtr<FAutoEncoderToolkit>(ViewportClient->GetAssetEditorToolkit().Pin());
115 Если (!EditorToolKit.IsValid())
115   Завершает вызов без значения
117 Записывает в WeakToolkit значение EditorToolKit.ToWeakPtr()
119 Объявляет — TSharedPtr<UE::AnimDatabase::Editor::FPreviewScene> PreviewScene = ViewportClient->GetPreviewScene().Pin();
120 Если (!PreviewScene.IsValid())
120   Завершает вызов без значения
124 Объявляет — UAnimGenAutoEncoder* AutoEncoder = EditorToolKit->AutoEncoder;
125 Вызывает check(AutoEncoder)
129 Записывает в AutoEncoder->TrainingSettings->RangeIndentifierColorSeed значение AutoEncoder->ViewportSettings->RangeIdentifierColorSeed
130 Объявляет — const bool bQueryUpdated = AutoEncoder->TrainingSettings->Update();
132 Если (bQueryUpdated)
134   Вызывает ActiveRanges.Reset()
135   Вызывает EditorToolKit->TrainingSettingsWidget->ForceRefresh()
140 Объявляет — UAnimDatabase* QueryDatabase = AutoEncoder->TrainingSettings->Database.Get();
141 Если (!QueryDatabase)
143   Вызывает ViewportClient->SetWarningMessage( AutoEncoder->TrainingSettings->Database.IsNull() ? LOCTEXT("NoQuery", "Warning: No Training Database Provided.") : LOCTEXT("LoadingDatabase", "Loading Training Database..."))
147   Вызывает ActiveRanges.Reset()
148   Завершает вызов без значения
153 Объявляет — const int32 SettingsContentHash = UAnimDatabaseFrameRangesLibrary::FrameRangesContentHash(QueryDatabase, AutoEncoder->TrainingSettings->QueryRanges);
155 Если (CurrentContentHash != SettingsContentHash)
157   Записывает в CurrentContentHash значение SettingsContentHash
158   Вызывает EditorToolKit->EditingAssetWidget->ForceRefresh()
163 Цикл с условием — while (PreviewScene->GetCharacterNum() < MaxCharacterNum)
165   Объявляет — const int32 CharacterIdx = PreviewScene->AddCharacter();
166   Вызывает PreviewScene->SetCharacterVisibility(CharacterIdx, false)
171 Объявляет — USkinnedAsset* DesiredSkeletalMesh = QueryDatabase->Skeleton ? QueryDatabase->Skeleton->GetPreviewMesh() : nullptr;
172 Записывает в DesiredSkeletalMesh значение AutoEncoder->ViewportSettings->PreviewMesh ? AutoEncoder->ViewportSettings->PreviewMesh.Get() : DesiredSkeletalMesh
174 Цикл — for (int32 CharacterIdx = 0; CharacterIdx < MaxCharacterNum; CharacterIdx++)
176   Объявляет — USkinnedAsset* CurrentSkeletalMesh = PreviewScene->GetPoseableMeshComponent(CharacterIdx)->GetSkinnedAsset();
178   Если (DesiredSkeletalMesh && DesiredSkeletalMesh != CurrentSkeletalMesh)
180     Вызывает PreviewScene->GetPoseableMeshComponent(CharacterIdx)->SetSkinnedAssetAndUpdate(DesiredSkeletalMesh, true)
186 Если (bQueryUpdated || RangeTrajectoryLocations.IsEmpty())
188   Объявляет — const int32 QueryRangeNum = AutoEncoder->TrainingSettings->QueryRanges.IsValid() ? AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetTotalRangeNum() : 0;
191   Вызывает RangeTrajectoryLocations.SetNum(QueryRangeNum)
192   Вызывает RangeTrajectoryRotations.SetNum(QueryRangeNum)
194   Если (AutoEncoder->TrainingSettings->QueryRanges.IsValid())
196     Вызывает QueryDatabase->WaitForCompressionOnAnimSequencesFromArrayView(AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetEntrySequences())
199   Вызывает ParallelFor(QueryRangeNum, [this, QueryDatabase, AutoEncoder](int32 RangeIdx) { int32 RangeEntry = INDEX_NONE, RangeRange = INDEX_NONE; const bool bFound = AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->FindTotalRange(RangeEntry, RangeRange, RangeIdx); check(bFound); const int32 RangeFrameNum = AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetEntryRangeLength(RangeEntry, RangeRange); const int32 RangeSequence = AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetEntrySequence(RangeEntry); const int32 RangeStart = AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetEntryRangeStart(RangeEntry, RangeRange); RangeTrajectoryLocations[RangeIdx].SetNumUninitialized({ RangeFrameNum }); RangeTrajectoryRotations[RangeIdx].SetNumUninitialized({ RangeFrameNum }); QueryDatabase->GetRootLocation(RangeTrajectoryLocations[RangeIdx], RangeSequence, RangeStart); QueryDatabase->GetRootRotation(RangeTrajectoryRotations[RangeIdx], RangeSequence, RangeStart); })
219 Объявляет — const int32 CharacterNum = FMath::Min(AutoEncoder->TrainingSettings->SelectedRanges.Num(), MaxCharacterNum);
221 Цикл — for (int32 CharacterIdx = 0; CharacterIdx < MaxCharacterNum; CharacterIdx++)
223   Вызывает PreviewScene->SetCharacterVisibility(CharacterIdx, CharacterIdx < CharacterNum)
228 Объявляет — bool bSelectedRangesUpdated = false;
230 Если (bQueryUpdated || ActiveRanges != AutoEncoder->TrainingSettings->SelectedRanges)
232   Записывает в bSelectedRangesUpdated значение true
233   Записывает в ActiveRanges значение AutoEncoder->TrainingSettings->SelectedRanges
237   Если (ActiveRanges.Num() > MaxCharacterNum)
239     Вызывает ViewportClient->SetWarningMessage(FText::Format( LOCTEXT("AnimGenTooManyRangesWarning", "Warning: Rendering characters for {0} for {1} selected ranges."), FText::AsNumber(MaxCharacterNum), FText::AsNumber(ActiveRanges.Num())))
247   Если (ActiveRanges.Num() == 0)
249     Вызывает EditorToolKit->TimelineModel->SetTimelineFrameRate(QueryDatabase->GetFrameRate())
250     Вызывает EditorToolKit->TimelineModel->SetTimelinePlaybackRange(TRange<FFrameNumber>(0, 0))
251     Вызывает EditorToolKit->TimelineModel->SetTimelineWorkingRange(TRange<FFrameNumber>(0, 0))
252     Вызывает EditorToolKit->TimelineModel->SetTimelineViewRange(TRange<FFrameNumber>(0, 0))
253     Вызывает EditorToolKit->TimelineModel->SetTimelineFrameTime(FFrameTime::FromDecimal(0))
255   Иначе
255     Если (ActiveRanges.Num() == 1)
257       Объявляет — const int32 RangeStart = AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetAllRangeStarts()[ActiveRanges[0]];
258       Объявляет — const int32 RangeLength = AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetAllRangeLengths()[ActiveRanges[0]];
260       Вызывает EditorToolKit->TimelineModel->SetTimelineFrameRate(QueryDatabase->GetFrameRate())
261       Вызывает EditorToolKit->TimelineModel->SetTimelinePlaybackRange(TRange<FFrameNumber>(RangeStart, RangeStart + RangeLength - 1))
262       Вызывает EditorToolKit->TimelineModel->SetTimelineWorkingRange(TRange<FFrameNumber>(RangeStart, RangeStart + RangeLength - 1))
263       Вызывает EditorToolKit->TimelineModel->SetTimelineViewRange(TRange<FFrameNumber>(RangeStart, RangeStart + RangeLength - 1))
264       Вызывает EditorToolKit->TimelineModel->SetTimelineFrameTime(FFrameTime::FromDecimal(RangeStart))
266     Иначе
268       Объявляет — int32 RangeLength = 1;
269       Перебор — for (const int32 ActiveRangeIdx : ActiveRanges)
271         Записывает в RangeLength значение FMath::Max(AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetAllRangeLengths()[ActiveRangeIdx], RangeLength)
274       Вызывает EditorToolKit->TimelineModel->SetTimelineFrameRate(QueryDatabase->GetFrameRate())
275       Вызывает EditorToolKit->TimelineModel->SetTimelinePlaybackRange(TRange<FFrameNumber>(0, RangeLength - 1))
276       Вызывает EditorToolKit->TimelineModel->SetTimelineWorkingRange(TRange<FFrameNumber>(0, RangeLength - 1))
277       Вызывает EditorToolKit->TimelineModel->SetTimelineViewRange(TRange<FFrameNumber>(0, RangeLength - 1))
278       Вызывает EditorToolKit->TimelineModel->SetTimelineFrameTime(FFrameTime::FromDecimal(0))
284 Вызывает CharacterSequenceIndices.SetNumUninitialized(CharacterNum)
285 Вызывает CharacterRangeTimes.SetNumUninitialized(CharacterNum)
286 Вызывает CharacterRangeStarts.SetNumUninitialized(CharacterNum)
287 Вызывает CharacterRangeLengths.SetNumUninitialized(CharacterNum)
289 Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
291   Объявляет — int32 TestEntryIdx, TestEntryRangeIdx = INDEX_NONE;
292   Объявляет — const bool bFound = AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->FindTotalRange(TestEntryIdx, TestEntryRangeIdx, ActiveRanges[CharacterIdx]);
293   Вызывает check(bFound)
295   Записывает в CharacterSequenceIndices[CharacterIdx] значение AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetEntrySequence(TestEntryIdx)
296   Записывает в CharacterRangeStarts[CharacterIdx] значение AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetAllRangeStarts()[ActiveRanges[CharacterIdx]]
297   Записывает в CharacterRangeLengths[CharacterIdx] значение AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetAllRangeLengths()[ActiveRanges[CharacterIdx]]
299   Записывает в CharacterRangeTimes[CharacterIdx] значение 0.0
300   Если (ActiveRanges.Num() == 1)
302     Записывает в CharacterRangeTimes[CharacterIdx] значение EditorToolKit->TimelineModel->GetTimelineFrameTime().AsDecimal() / QueryDatabase->GetFrameRate().AsDecimal()
304   Иначе
306     Записывает в CharacterRangeTimes[CharacterIdx] значение FMath::Clamp( EditorToolKit->TimelineModel->GetTimelineFrameTime().AsDecimal() + (float)CharacterRangeStarts[CharacterIdx], (float)CharacterRangeStarts[CharacterIdx], (float)(CharacterRangeStarts[CharacterIdx] + CharacterRangeLengths[CharacterIdx] - 1)) / QueryDatabase->GetFrameRate().AsDecimal()
312   Записывает в CharacterRangeTimes[CharacterIdx] значение FMath::Clamp(CharacterRangeTimes[CharacterIdx], 0.0f, FMath::Max(QueryDatabase->GetSequenceDuration(CharacterSequenceIndices[CharacterIdx]), 0.0f))
315   Вызывает check(QueryDatabase->GetAnimSequence(CharacterSequenceIndices[CharacterIdx]))
320 Записывает в bAutoEncoderValid значение AutoEncoder->IsValid()
324 Если (bAutoEncoderValid && (bQueryUpdated || !bFrameAttributesGenerated))
326   Объявляет — const int32 AttributeNum = AutoEncoder->TrainedFrameAttributes.Num();
327   Вызывает FrameAttributeObjects.SetNum(AttributeNum)
328   Вызывает FrameAttributeTypes.SetNum(AttributeNum)
329   Вызывает FrameAttributeNames.SetNum(AttributeNum)
330   Записывает в bFrameAttributesGenerated значение true
332   Если (AttributeNum > 0)
334     Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("RebuildingFrameAttributes", "Rebuilding AutoEncoder Frame Attributes in Database"));
335     Вызывает SlowTask.MakeDialog()
337     Цикл — for (int32 AttributeIdx = 0; AttributeIdx < AttributeNum; AttributeIdx++)
339       Записывает в FrameAttributeObjects[AttributeIdx] значение UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributeFromFunction( QueryDatabase, AutoEncoder->TrainingSettings->QueryRanges, AutoEncoder->TrainedFrameAttributes[AttributeIdx].FrameAttribute)
342       Если (!FrameAttributeObjects[AttributeIdx].IsValid())
344         Записывает в FrameAttributeObjects[AttributeIdx] значение UAnimDatabaseFrameAttributeLibrary::MakeNullFrameAttribute(AutoEncoder->TrainingSettings->QueryRanges)
347       Записывает в FrameAttributeTypes[AttributeIdx] значение FrameAttributeObjects[AttributeIdx].Type
348       Записывает в FrameAttributeNames[AttributeIdx] значение AutoEncoder->TrainedFrameAttributes[AttributeIdx].Name
352 Иначе
352   Если (!bAutoEncoderValid)
354     Вызывает FrameAttributeObjects.Reset()
355     Вызывает FrameAttributeTypes.Reset()
356     Вызывает FrameAttributeNames.Reset()
357     Записывает в bFrameAttributesGenerated значение false
360 Если (bAutoEncoderValid && AutoEncoder->AttributeTypes != FrameAttributeTypes)
362   Вызывает ViewportClient->SetWarningMessage(LOCTEXT("InvalidFrameAttributes", "Warning: Frame Attributes don't match AutoEncoder."))
363   Записывает в bAutoEncoderValid значение false
366 Если (bAutoEncoderValid)
368   Объявляет — const int32 AutoEncoderBoneNum = AutoEncoder->GetBoneNum();
369   Цикл — for (int32 BoneIdx = 0; BoneIdx < AutoEncoderBoneNum; BoneIdx++)
371     Объявляет — const FName BoneName = AutoEncoder->GetBoneName(BoneIdx);
373     Если (QueryDatabase->FindBoneIndex(BoneName) == INDEX_NONE)
375       Вызывает ViewportClient->SetWarningMessage(FText::Format( LOCTEXT("BoneMissing", "Warning: Bone {0} from AutoEncoder no longer in database."), FText::FromName(BoneName)))
379       Записывает в bAutoEncoderValid значение false
380       Выходит из ближайшего цикла или switch — break;
387 Если (bSelectedRangesUpdated)
389   Вызывает EditorToolKit->TracksModel->ResetTracks()
391   Объявляет — TArray<TSubclassOf<UAnimNotify>> TrackAnimNotifies;
392   Объявляет — TArray<TSubclassOf<UAnimNotifyState>> TrackAnimNotifyStates;
393   Объявляет — TArray<FName> TrackAnimCurves;
394   Объявляет — TArray<FName, TInlineAllocator<32>> TrackFrames;
395   Объявляет — TArray<FName, TInlineAllocator<32>> TrackFrameRanges;
396   Объявляет — TArray<FName, TInlineAllocator<32>> TrackFrameAttributes;
397   Объявляет — TArray<FAnimDatabaseFrames, TInlineAllocator<32>> TrackFramesStruct;
398   Объявляет — TArray<FAnimDatabaseFrameRanges, TInlineAllocator<32>> TrackFrameRangesStruct;
399   Объявляет — TArray<FAnimDatabaseFrameAttribute, TInlineAllocator<32>> TrackFrameAttributesStruct;
401   Перебор — for (const int32 ActiveRangeIdx : ActiveRanges)
403     Объявляет — const int32 ViewOffset = ActiveRanges.Num() > 1 ? AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetAllRangeStarts()[ActiveRangeIdx] : 0;
404     Объявляет — int32 EntryIdx = INDEX_NONE, EntryRangeIdx = INDEX_NONE;
405     Вызывает AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->FindTotalRange(EntryIdx, EntryRangeIdx, ActiveRangeIdx)
406     Объявляет — const int32 SequenceIdx = AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetEntrySequence(EntryIdx);
407     Объявляет — const int32 RangeStart = AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetEntryRangeStart(EntryIdx, EntryRangeIdx);
408     Объявляет — const int32 RangeLength = AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetEntryRangeLength(EntryIdx, EntryRangeIdx);
410     Объявляет — const FAnimDatabaseFrameRanges SequenceRanges = ActiveRanges.Num() > 1 ? UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromSequenceRange(QueryDatabase, SequenceIdx, RangeStart, RangeLength) : UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromSequenceIndex(QueryDatabase, SequenceIdx);
417     Вызывает UAnimDatabaseFrameRangesLibrary::FindAnimNotifyClassesInFrameRanges( TrackAnimNotifies, QueryDatabase, SequenceRanges)
422     Объявляет — const int32 AnimNotifyNum = TrackAnimNotifies.Num();
423     Вызывает TrackFrames.Reset()
424     Вызывает TrackFramesStruct.Reset()
425     Цикл — for (int32 AnimNotifyIdx = 0; AnimNotifyIdx < AnimNotifyNum; AnimNotifyIdx++)
427       Объявляет — const FAnimDatabaseFrames NotifyFrames = UAnimDatabaseFramesLibrary::MakeFramesFromAnimNotify(QueryDatabase, SequenceRanges, TrackAnimNotifies[AnimNotifyIdx]);
429       Если (NotifyFrames.IsValid() && !NotifyFrames.FrameSet->IsEmpty())
431         Вызывает TrackFrames.Add(TrackAnimNotifies[AnimNotifyIdx]->GetFName())
432         Вызывает TrackFramesStruct.Add(NotifyFrames)
438     Вызывает UAnimDatabaseFrameRangesLibrary::FindAnimNotifyStateClassesInFrameRanges( TrackAnimNotifyStates, QueryDatabase, SequenceRanges)
443     Объявляет — const int32 AnimNotifyStateNum = TrackAnimNotifyStates.Num();
444     Вызывает TrackFrameRanges.Reset()
445     Вызывает TrackFrameRangesStruct.Reset()
446     Цикл — for (int32 AnimNotifyStateIdx = 0; AnimNotifyStateIdx < AnimNotifyStateNum; AnimNotifyStateIdx++)
448       Объявляет — const FAnimDatabaseFrameRanges NotifyStateFrameRanges = UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromAnimNotifyState(QueryDatabase, SequenceRanges, TrackAnimNotifyStates[AnimNotifyStateIdx]);
450       Если (NotifyStateFrameRanges.IsValid() && !NotifyStateFrameRanges.FrameRangeSet->IsEmpty())
452         Вызывает TrackFrameRanges.Add(TrackAnimNotifyStates[AnimNotifyStateIdx]->GetFName())
453         Вызывает TrackFrameRangesStruct.Add(NotifyStateFrameRanges)
459     Вызывает UAnimDatabaseFrameRangesLibrary::FindCurvesInFrameRanges( TrackAnimCurves, QueryDatabase, SequenceRanges)
464     Объявляет — const int32 CurveNum = TrackAnimCurves.Num();
465     Вызывает TrackFrameAttributes.Reset()
466     Вызывает TrackFrameAttributesStruct.Reset()
467     Цикл — for (int32 CurveIdx = 0; CurveIdx < CurveNum; CurveIdx++)
469       Объявляет — const FAnimDatabaseFrameAttribute CurveAttribute = UAnimDatabaseFrameAttributeLibrary::MakeFloatFrameAttributeFromCurveWhenActive(QueryDatabase, SequenceRanges, TrackAnimCurves[CurveIdx]);
471       Если (CurveAttribute.IsValid() && !CurveAttribute.FrameAttribute->IsEmpty())
473         Вызывает TrackFrameAttributes.Add(TrackAnimCurves[CurveIdx])
474         Вызывает TrackFrameAttributesStruct.Add(CurveAttribute)
478     Объявляет — const int32 FrameAttributeNum = FrameAttributeObjects.Num();
479     Цикл — for (int32 TrainedIdx = 0; TrainedIdx < FrameAttributeNum; TrainedIdx++)
481       Если (FrameAttributeObjects[TrainedIdx].IsValid())
483         Объявляет — const FAnimDatabaseFrameAttribute SequenceTrainedFrameAttribute = UAnimDatabaseFrameAttributeLibrary::FrameAttributeIntersection(FrameAttributeObjects[TrainedIdx], SequenceRanges);
485         Если (SequenceTrainedFrameAttribute.IsValid() && !SequenceTrainedFrameAttribute.FrameAttribute->IsEmpty())
487           Вызывает TrackFrameAttributes.Add(FrameAttributeNames[TrainedIdx])
488           Вызывает TrackFrameAttributesStruct.Add(SequenceTrainedFrameAttribute)
495     Вызывает EditorToolKit->TracksModel->AddTrack( AutoEncoder->TrainingSettings->QueryEntries[ActiveRangeIdx]->Sequence, AutoEncoder->TrainingSettings->QueryEntries[ActiveRangeIdx]->Color, TrackFrames, TrackFrameRanges, TrackFrameAttributes, TrackFramesStruct, TrackFrameRangesStruct, TrackFrameAttributesStruct, ViewOffset)
508   Вызывает EditorToolKit->ReconstructTimelineWidget()
513 Если (!OriginalPoseState.IsValid() || !ReconstructedPoseState.IsValid())
515   Записывает в OriginalPoseState значение UAnimDatabasePoseStateLibrary::MakePoseState()
516   Записывает в ReconstructedPoseState значение UAnimDatabasePoseStateLibrary::MakePoseState()
521 Если (!bAutoEncoderValid)
523   Вызывает QueryDatabase->GetBoneParents(BoneParents)
524   Вызывает OriginalPoseState.CurrPoseData->Resize(CharacterNum, QueryDatabase->GetBoneNum(), {}, {})
525   Вызывает OriginalPoseState.PoseGlobalBoneData->Resize(CharacterNum, QueryDatabase->GetBoneNum())
526   Вызывает ReconstructedPoseState.CurrPoseData->Empty()
527   Вызывает ReconstructedPoseState.PoseGlobalBoneData->Empty()
528   Вызывает OriginalPoseVector.Empty()
529   Вызывает EncodedVector.Empty()
530   Вызывает ReconstructedPoseVector.Empty()
532 Иначе
534   Объявляет — const int32 PoseVectorSize = AutoEncoder->GetPoseVectorSize();
535   Объявляет — const int32 EncodingSize = AutoEncoder->GetEncodingSize();
537   Записывает в BoneParents значение AutoEncoder->GetBoneParents()
538   Вызывает OriginalPoseState.CurrPoseData->Resize(CharacterNum, AutoEncoder->GetBoneNum(), FrameAttributeTypes, FrameAttributeNames)
539   Вызывает OriginalPoseState.PoseGlobalBoneData->Resize(CharacterNum, AutoEncoder->GetBoneNum())
540   Вызывает ReconstructedPoseState.CurrPoseData->Resize(CharacterNum, AutoEncoder->GetBoneNum(), FrameAttributeTypes, FrameAttributeNames)
541   Вызывает ReconstructedPoseState.PoseGlobalBoneData->Resize(CharacterNum, AutoEncoder->GetBoneNum())
542   Вызывает OriginalPoseVector.SetNumUninitialized({ CharacterNum, PoseVectorSize })
543   Вызывает EncodedVector.SetNumUninitialized({ CharacterNum, EncodingSize })
544   Вызывает ReconstructedPoseVector.SetNumUninitialized({ CharacterNum, PoseVectorSize })
549 Если (bAutoEncoderValid && (bQueryUpdated || (PCAEncoder.IsValid() && PCAEncoder->DimensionNum() != AutoEncoder->GetEncodingSize())))
551   Вызывает PCAEncoder.Reset()
552   Вызывает PCAEncodedPoses.Empty()
557 Если (bAutoEncoderValid && AutoEncoder->ViewportSettings->bForceRebuildEncodingVisualization)
559   Записывает в AutoEncoder->ViewportSettings->bForceRebuildEncodingVisualization значение false
561   Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("RebuildingEncoding", "Rebuilding Encoding Visualization"));
562   Вызывает SlowTask.MakeDialog()
564   Объявляет — const int32 QueryTotalFrameNum = AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetTotalFrameNum();
565   Объявляет — const int32 QueryTotalRangeNum = AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetTotalRangeNum();
566   Объявляет — const int32 PoseEncodingSize = AutoEncoder->GetEncodingSize();
567   Объявляет — const int32 PoseVectorSize = AutoEncoder->GetPoseVectorSize();
569   Объявляет — TLearningArray<1, int32> QueryRangeSequenceIndices;
570   Вызывает QueryRangeSequenceIndices.SetNumUninitialized({ QueryTotalRangeNum })
571   Вызывает UE::Learning::FrameRangeSet::AllRangeSequences(QueryRangeSequenceIndices, *AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet)
573   Вызывает QueryDatabase->WaitForCompressionOnAnimSequencesFromArrayView(QueryRangeSequenceIndices)
575   Объявляет — AnimDatabase::FPoseData QueryPoseData;
576   Вызывает QueryPoseData.Resize(QueryTotalFrameNum, AutoEncoder->AutoEncodedRequiredBoneIndices.Num(), FrameAttributeTypes, FrameAttributeNames)
578   Вызывает ParallelFor(QueryTotalRangeNum, [ this, AutoEncoder, QueryDatabase, &QueryRangeSequenceIndices, &QueryPoseData](int32 RangeIdx) { QueryDatabase->GetPoseSubsetData( QueryPoseData.Slice( AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetAllRangeOffsets()[RangeIdx], AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetAllRangeLengths()[RangeIdx]), QueryRangeSequenceIndices[RangeIdx], AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetAllRangeStarts()[RangeIdx], AutoEncoder->AutoEncodedRequiredBoneIndices, FrameAttributeObjects); })
595   Объявляет — TLearningArray<2, float> QueryPoseVectors;
596   Вызывает QueryPoseVectors.SetNumUninitialized({ QueryTotalFrameNum, PoseVectorSize })
598   Вызывает UE::Learning::SlicedParallelFor(QueryTotalFrameNum, 512, [AutoEncoder, &QueryPoseVectors, &QueryPoseData](int32 SliceStart, int32 SliceLength) { AutoEncoder->ToPoseVectors( QueryPoseVectors.Slice(SliceStart, SliceLength), QueryPoseData.ConstSlice(SliceStart, SliceLength), AutoEncoder->AutoEncodedRequiredBoneIndices); AutoEncoder->NormalizePoseVectors(QueryPoseVectors.Slice(SliceStart, SliceLength)); })
608   Вызывает QueryPoseData.Empty()
610   Объявляет — TLearningArray<2, float> QueryEncodedVectors;
611   Вызывает QueryEncodedVectors.SetNumUninitialized({ QueryTotalFrameNum, PoseEncodingSize })
613   Объявляет — TSharedPtr<UE::Learning::FNeuralNetworkInference> BatchInference = AutoEncoder->EncoderNetwork->GetNetwork()->CreateInferenceObject(QueryTotalFrameNum);
614   Вызывает BatchInference->Evaluate(QueryEncodedVectors, QueryPoseVectors)
615   Вызывает BatchInference.Reset()
616   Вызывает QueryPoseVectors.Empty()
620   Объявляет — TLearningArray<1, float> QueryStd;
621   Вызывает QueryStd.SetNumUninitialized({ PoseEncodingSize })
622   Вызывает PCAEncoderMean.SetNumUninitialized({ PoseEncodingSize })
623   Вызывает UE::AnimDatabase::Math::ComputeMeanStd(PCAEncoderMean, QueryStd, QueryEncodedVectors)
624   Вызывает UE::AnimDatabase::Math::ComputeMean(PCAEncoderStd, QueryStd)
626   Цикл — for (int32 FrameIdx = 0; FrameIdx < QueryTotalFrameNum; FrameIdx++)
628     Цикл — for (int32 DimIdx = 0; DimIdx < PoseEncodingSize; DimIdx++)
630       Записывает в QueryEncodedVectors[FrameIdx][DimIdx] значение (QueryEncodedVectors[FrameIdx][DimIdx] - PCAEncoderMean[DimIdx]) / FMath::Max(PCAEncoderStd, UE_SMALL_NUMBER)
634   Объявляет — Learning::FPCASettings PCASettings;
635   Записывает в PCASettings.bStableComputation значение true
636   Записывает в PCASettings.MaximumDimensions значение 3
638   Записывает в PCAEncoder значение MakeShared<Learning::FPCAEncoder>()
639   Вызывает PCAEncoder->Fit(QueryEncodedVectors, PCASettings)
641   Вызывает PCAEncodedPoses.SetNumUninitialized({ QueryTotalFrameNum, 3 })
642   Вызывает PCAEncoder->Transform(PCAEncodedPoses, QueryEncodedVectors)
643   Вызывает QueryEncodedVectors.Empty()
648 Если (bAutoEncoderValid && AutoEncoder->ViewportSettings->bCanDrawEncodingVisualization != PCAEncoder.IsValid())
650   Записывает в AutoEncoder->ViewportSettings->bCanDrawEncodingVisualization значение PCAEncoder.IsValid()
651   Вызывает EditorToolKit->ViewportSettingsWidget->ForceRefresh()
656 Если (!bAutoEncoderValid)
658   Вызывает QueryDatabase->WaitForCompressionOnAnimSequences(CharacterSequenceIndices)
660   Вызывает QueryDatabase->SamplePoseData( OriginalPoseState.CurrPoseData->View(), CharacterSequenceIndices, CharacterRangeTimes)
665 Иначе
667   Вызывает QueryDatabase->WaitForCompressionOnAnimSequences(CharacterSequenceIndices)
669   Объявляет — TArray<int32> AutoEncoderPoseDatabaseIndices;
670   Вызывает AutoEncoderPoseDatabaseIndices.SetNumUninitialized(AutoEncoder->GetBoneNum())
671   Вызывает QueryDatabase->FindBoneIndicesFromArrayViews(AutoEncoderPoseDatabaseIndices, AutoEncoder->GetBoneNames())
673   Вызывает QueryDatabase->SamplePoseSubsetData( OriginalPoseState.CurrPoseData->View(), CharacterSequenceIndices, CharacterRangeTimes, AutoEncoderPoseDatabaseIndices, FrameAttributeObjects)
681 Если (AutoEncoder->ViewportSettings->bRangesStartAtOrigin)
683   Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
685     Объявляет — const FVector RootOffset = AutoEncoder::Private::GetRangeOffset( CharacterIdx, CharacterNum, AutoEncoder->ViewportSettings->RangeOffsetSpacing, AutoEncoder->ViewportSettings->bOffsetRanges, AutoEncoder->ViewportSettings->bOffsetRangesInGrid);
691     Объявляет — FTransform RangeStartRootTransform;
692     Вызывает QueryDatabase->GetRootTransform(TLearningArrayView<1, FTransform>(&RangeStartRootTransform, 1), CharacterSequenceIndices[CharacterIdx], CharacterRangeStarts[CharacterIdx])
695     Вызывает AutoEncoder::Private::AdjustTransformRootTransform( OriginalPoseState.CurrPoseData->RootData.RootLocations[CharacterIdx], OriginalPoseState.CurrPoseData->RootData.RootRotations[CharacterIdx], OriginalPoseState.CurrPoseData->RootData.RootLinearVelocities[CharacterIdx], OriginalPoseState.CurrPoseData->RootData.RootAngularVelocities[CharacterIdx], RootOffset, RangeStartRootTransform, AutoEncoder->ViewportSettings->bDisableRootTranslation, AutoEncoder->ViewportSettings->bDisableRootRotation)
709 Если (bAutoEncoderValid)
711   Вызывает AutoEncoder->ToPoseVectors( OriginalPoseVector, OriginalPoseState.CurrPoseData->ConstView())
715   Вызывает AutoEncoder->ClampPoseVectors(OriginalPoseVector)
716   Вызывает AutoEncoder->NormalizePoseVectors(OriginalPoseVector)
718   Если (EncoderInferenceNetwork != AutoEncoder->EncoderNetwork || DecoderInferenceNetwork != AutoEncoder->DecoderNetwork)
721     Записывает в EncoderInferenceNetwork значение AutoEncoder->EncoderNetwork
722     Записывает в DecoderInferenceNetwork значение AutoEncoder->DecoderNetwork
723     Записывает в EncoderInference значение EncoderInferenceNetwork->GetNetwork()->CreateInferenceObject(MaxCharacterNum)
724     Записывает в DecoderInference значение DecoderInferenceNetwork->GetNetwork()->CreateInferenceObject(MaxCharacterNum)
727   Если (EncodedVector.Num<1>() != EncoderInference->GetOutputSize() || OriginalPoseVector.Num<1>() != EncoderInference->GetInputSize())
730     Вызывает ViewportClient->SetWarningMessage(LOCTEXT("NetworkSizeWarning", "Warning: Network sizes don't match pose size. Is network asset out-of-date?"))
731     Вызывает Learning::Array::Copy(ReconstructedPoseVector, OriginalPoseVector)
733   Иначе
735     Вызывает EncoderPerfCounter.Begin()
736     Вызывает EncoderInference->Evaluate(EncodedVector, OriginalPoseVector)
737     Вызывает EncoderPerfCounter.End()
739     Вызывает DecoderPerfCounter.Begin()
740     Вызывает DecoderInference->Evaluate(ReconstructedPoseVector, EncodedVector)
741     Вызывает DecoderPerfCounter.End()
743     Записывает в AutoEncoder->EncoderInferenceTime значение FMath::RoundToInt(FPlatformTime::ToMilliseconds64(EncoderPerfCounter.GetAverage()) * 1000.0)
744     Записывает в AutoEncoder->DecoderInferenceTime значение FMath::RoundToInt(FPlatformTime::ToMilliseconds64(DecoderPerfCounter.GetAverage()) * 1000.0)
749   Вызывает AutoEncoder->DenormalizePoseVectors(ReconstructedPoseVector)
750   Вызывает AutoEncoder->ClampPoseVectors(ReconstructedPoseVector)
752   Если (AutoEncoder->ViewportSettings->bIntegrateRootOnReconstruction && EditorToolKit->TimelineModel->GetTransportPlaybackMode() == EPlaybackMode::Type::PlayingForward)
754     Записывает в ReconstructedRootLocations значение ReconstructedPoseState.CurrPoseData->RootData.RootLocations
755     Записывает в ReconstructedRootRotations значение ReconstructedPoseState.CurrPoseData->RootData.RootRotations
757     Вызывает AutoEncoder->FromPoseVectors( ReconstructedPoseState.CurrPoseData->View(), ReconstructedPoseVector, ReconstructedRootLocations, ReconstructedRootRotations)
763     Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
765       Объявляет — const float PlaybackDeltaTime = DeltaTime * EditorToolKit->TimelineModel->GetTimelinePlaybackRate();
766       Записывает в ReconstructedPoseState.CurrPoseData->RootData.RootLocations[CharacterIdx] значение PlaybackDeltaTime * (FVector)ReconstructedPoseState.CurrPoseData->RootData.RootLinearVelocities[CharacterIdx] + ReconstructedRootLocations[CharacterIdx]
767       Записывает в ReconstructedPoseState.CurrPoseData->RootData.RootRotations[CharacterIdx] значение FQuat4f::MakeFromRotationVector(PlaybackDeltaTime * ReconstructedPoseState.CurrPoseData->RootData.RootAngularVelocities[CharacterIdx]) * ReconstructedRootRotations[CharacterIdx]
770   Иначе
772     Вызывает AutoEncoder->FromPoseVectors( ReconstructedPoseState.CurrPoseData->View(), ReconstructedPoseVector, OriginalPoseState.CurrPoseData->RootData.RootLocations, OriginalPoseState.CurrPoseData->RootData.RootRotations)
781   Если (AutoEncoder->ViewportSettings->bShowDefaultPose)
783     Вызывает AutoEncoder->SetDefaultPoseData(OriginalPoseState.CurrPoseData->View())
784     Вызывает AutoEncoder->SetDefaultPoseData(ReconstructedPoseState.CurrPoseData->View())
787 Иначе
789   Записывает в ReconstructedPoseState.PoseIdx значение OriginalPoseState.PoseIdx
790   Записывает в ReconstructedPoseState.BoneParents значение OriginalPoseState.BoneParents
791   Записывает в *ReconstructedPoseState.CurrPoseData значение *OriginalPoseState.CurrPoseData
792   Записывает в *ReconstructedPoseState.PoseGlobalBoneData значение *OriginalPoseState.PoseGlobalBoneData
797 Если (!bAutoEncoderValid)
799   Вызывает AnimDatabase::PoseData::ForwardKinematics( OriginalPoseState.PoseGlobalBoneData->View(), OriginalPoseState.CurrPoseData->LocalBoneData.ConstView(), OriginalPoseState.CurrPoseData->RootData.ConstView(), BoneParents)
805 Иначе
807   Вызывает AnimDatabase::PoseData::ForwardKinematics( OriginalPoseState.PoseGlobalBoneData->View(), OriginalPoseState.CurrPoseData->LocalBoneData.ConstView(), OriginalPoseState.CurrPoseData->RootData.ConstView(), BoneParents)
813   Вызывает AnimDatabase::PoseData::ForwardKinematics( ReconstructedPoseState.PoseGlobalBoneData->View(), ReconstructedPoseState.CurrPoseData->LocalBoneData.ConstView(), ReconstructedPoseState.CurrPoseData->RootData.ConstView(), BoneParents)
822 Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
824   Если (PreviewScene->GetPoseableMeshComponent(CharacterIdx)->GetSkinnedAsset())
826     Если (!bAutoEncoderValid)
828       Объявляет — const int32 BoneNum = QueryDatabase->GetBoneNum();
830       Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
832         Объявляет — const FTransform BoneTransform = FTransform( ((FQuat)OriginalPoseState.PoseGlobalBoneData->BoneRotations[CharacterIdx][BoneIdx]).GetNormalized(), (FVector)OriginalPoseState.PoseGlobalBoneData->BoneLocations[CharacterIdx][BoneIdx], (FVector)OriginalPoseState.PoseGlobalBoneData->BoneScales[CharacterIdx][BoneIdx]);
837         Вызывает PreviewScene->GetPoseableMeshComponent(CharacterIdx)->SetBoneTransformByName(QueryDatabase->GetBoneName(BoneIdx), BoneTransform, EBoneSpaces::WorldSpace)
840       Вызывает PreviewScene->GetPoseableMeshComponent(CharacterIdx)->RefreshBoneTransforms()
842     Иначе
845       Объявляет — const int32 BoneNum = AutoEncoder->GetBoneNum();
847       Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
849         Если (AutoEncoder->ViewportSettings->bMeshOnReconstruction)
851           Объявляет — const FTransform BoneTransform = FTransform( ((FQuat)ReconstructedPoseState.PoseGlobalBoneData->BoneRotations[CharacterIdx][BoneIdx]).GetNormalized(), (FVector)ReconstructedPoseState.PoseGlobalBoneData->BoneLocations[CharacterIdx][BoneIdx], (FVector)ReconstructedPoseState.PoseGlobalBoneData->BoneScales[CharacterIdx][BoneIdx]);
856           Вызывает PreviewScene->GetPoseableMeshComponent(CharacterIdx)->SetBoneTransformByName(AutoEncoder->GetBoneName(BoneIdx), BoneTransform, EBoneSpaces::WorldSpace)
858         Иначе
860           Объявляет — const FTransform BoneTransform = FTransform( ((FQuat)OriginalPoseState.PoseGlobalBoneData->BoneRotations[CharacterIdx][BoneIdx]).GetNormalized(), (FVector)OriginalPoseState.PoseGlobalBoneData->BoneLocations[CharacterIdx][BoneIdx], (FVector)OriginalPoseState.PoseGlobalBoneData->BoneScales[CharacterIdx][BoneIdx]);
865           Вызывает PreviewScene->GetPoseableMeshComponent(CharacterIdx)->SetBoneTransformByName(AutoEncoder->GetBoneName(BoneIdx), BoneTransform, EBoneSpaces::WorldSpace)
868         Вызывает PreviewScene->GetPoseableMeshComponent(CharacterIdx)->RefreshBoneTransforms()
876 Вызывает EditorToolKit->TimelineModel->UpdateTimelineFrameTime(DeltaTime * QueryDatabase->GetFrameRate().AsDecimal())
```

<a id="sym-211120"></a>

## UE::AnimGen::Editor::FAutoEncoderMode::Tick::__anonc943b6e40102

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderMode.cpp, строка 200 · function

```
UE::AnimGen::Editor::FAutoEncoderMode::Tick::__anonc943b6e40102(int32 RangeIdx)
```

Лямбда AST · строки 200–214

```
199 Захват лямбды — [this, QueryDatabase, AutoEncoder]
201 Объявляет — int32 RangeEntry = INDEX_NONE, RangeRange = INDEX_NONE;
202 Объявляет — const bool bFound = AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->FindTotalRange(RangeEntry, RangeRange, RangeIdx);
203 Вызывает check(bFound)
205 Объявляет — const int32 RangeFrameNum = AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetEntryRangeLength(RangeEntry, RangeRange);
206 Объявляет — const int32 RangeSequence = AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetEntrySequence(RangeEntry);
207 Объявляет — const int32 RangeStart = AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetEntryRangeStart(RangeEntry, RangeRange);
209 Вызывает RangeTrajectoryLocations[RangeIdx].SetNumUninitialized({ RangeFrameNum })
210 Вызывает RangeTrajectoryRotations[RangeIdx].SetNumUninitialized({ RangeFrameNum })
212 Вызывает QueryDatabase->GetRootLocation(RangeTrajectoryLocations[RangeIdx], RangeSequence, RangeStart)
213 Вызывает QueryDatabase->GetRootRotation(RangeTrajectoryRotations[RangeIdx], RangeSequence, RangeStart)
```

<a id="sym-211121"></a>

## UE::AnimGen::Editor::FAutoEncoderMode::Tick::__anonc943b6e40202

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderMode.cpp, строка 584 · function

```
UE::AnimGen::Editor::FAutoEncoderMode::Tick::__anonc943b6e40202(int32 RangeIdx)
```

Лямбда AST · строки 584–593

```
578 Захват лямбды — [ this, AutoEncoder, QueryDatabase, &QueryRangeSequenceIndices, &QueryPoseData]
585 Вызывает QueryDatabase->GetPoseSubsetData( QueryPoseData.Slice( AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetAllRangeOffsets()[RangeIdx], AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetAllRangeLengths()[RangeIdx]), QueryRangeSequenceIndices[RangeIdx], AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet->GetAllRangeStarts()[RangeIdx], AutoEncoder->AutoEncodedRequiredBoneIndices, FrameAttributeObjects)
```

<a id="sym-211122"></a>

## UE::AnimGen::Editor::FAutoEncoderMode::Tick::__anonc943b6e40302

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderMode.cpp, строка 599 · function

```
UE::AnimGen::Editor::FAutoEncoderMode::Tick::__anonc943b6e40302(int32 SliceStart, int32 SliceLength)
```

Лямбда AST · строки 599–606

```
598 Захват лямбды — [AutoEncoder, &QueryPoseVectors, &QueryPoseData]
600 Вызывает AutoEncoder->ToPoseVectors( QueryPoseVectors.Slice(SliceStart, SliceLength), QueryPoseData.ConstSlice(SliceStart, SliceLength), AutoEncoder->AutoEncodedRequiredBoneIndices)
605 Вызывает AutoEncoder->NormalizePoseVectors(QueryPoseVectors.Slice(SliceStart, SliceLength))
```

<a id="sym-211123"></a>

## UE::AnimGen::Editor::FAutoEncoderMode::Render

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderMode.cpp, строка 879 · function

```
void UE::AnimGen::Editor::FAutoEncoderMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 879–1347

```
881 Если (TSharedPtr<FAutoEncoderToolkit> ToolKit = WeakToolkit.Pin())
883   Объявляет — const int32 CharacterNum = FMath::Min(ActiveRanges.Num(), MaxCharacterNum);
885   Если (!ToolKit->AutoEncoder->TrainingSettings->Database)
885     Завершает вызов без значения
889   Если (ToolKit->AutoEncoder->ViewportSettings->bDrawOriginalSkeleton || ToolKit->AutoEncoder->ViewportSettings->bDrawReconstructedSkeleton)
894     Объявляет — TArray<int32> BoneIndices;
896     Если (bAutoEncoderValid && ToolKit->AutoEncoder->ViewportSettings->bDrawRequiredBonesOnly)
898       Записывает в BoneIndices значение ToolKit->AutoEncoder->AutoEncodedRequiredBoneIndices
900     Иначе
902       Объявляет — const int32 BoneNum = ToolKit->AutoEncoder->TrainingSettings->Database->GetBoneNum();
904       Вызывает BoneIndices.SetNumUninitialized(BoneNum)
905       Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
907         Записывает в BoneIndices[BoneIdx] значение BoneIdx
913     Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
917       Если (ToolKit->AutoEncoder->ViewportSettings->bDrawOriginalSkeleton)
921         Объявляет — FDrawDebugSkeletonSettings SkeletonSettings;
922         Записывает в SkeletonSettings.bDrawSimpleSkeleton значение ToolKit->AutoEncoder->ViewportSettings->bDrawSimpleSkeleton
923         Записывает в SkeletonSettings.BoneRadius значение ToolKit->AutoEncoder->ViewportSettings->DrawSkeletonScale
925         Вызывает UDrawDebugLibrary::DrawDebugSkeletonArrayView( FDebugDrawer::MakeDebugDrawer(PDI), OriginalPoseState.CurrPoseData->RootData.RootLocations[CharacterIdx], OriginalPoseState.CurrPoseData->RootData.RootRotations[CharacterIdx], OriginalPoseState.PoseGlobalBoneData->BoneLocations[CharacterIdx], OriginalPoseState.PoseGlobalBoneData->BoneRotations[CharacterIdx], BoneIndices, BoneParents, ToolKit->AutoEncoder->ViewportSettings->DrawOriginalSkeletonColor, false, SkeletonSettings)
939         Объявляет — FLinearColor VelocityBoneColor = ToolKit->AutoEncoder->ViewportSettings->DrawOriginalSkeletonColor;
940         Записывает в VelocityBoneColor.A значение ToolKit->AutoEncoder->ViewportSettings->DrawLinearVelocitiesOpacity
942         Если (ToolKit->AutoEncoder->ViewportSettings->bDrawLinearVelocities)
944           Вызывает UDrawDebugLibrary::DrawDebugBoneVelocitiesArrayView( FDebugDrawer::MakeDebugDrawer(PDI), OriginalPoseState.PoseGlobalBoneData->BoneLocations[CharacterIdx], OriginalPoseState.PoseGlobalBoneData->BoneLinearVelocities[CharacterIdx], BoneIndices, VelocityBoneColor, ToolKit->AutoEncoder->ViewportSettings->DrawSkeletonScale * 0.5f, false, ToolKit->AutoEncoder->ViewportSettings->DrawLinearVelocitiesScale)
955         Если (ToolKit->AutoEncoder->ViewportSettings->bDrawAngularVelocities)
957           Вызывает UDrawDebugLibrary::DrawDebugBoneVelocitiesArrayView( FDebugDrawer::MakeDebugDrawer(PDI), OriginalPoseState.PoseGlobalBoneData->BoneLocations[CharacterIdx], OriginalPoseState.PoseGlobalBoneData->BoneAngularVelocities[CharacterIdx], BoneIndices, VelocityBoneColor, ToolKit->AutoEncoder->ViewportSettings->DrawSkeletonScale * 0.5f, false, ToolKit->AutoEncoder->ViewportSettings->DrawAngularVelocitiesScale)
970         Если (ToolKit->AutoEncoder->ViewportSettings->bDrawBoneTransforms)
972           Вызывает UDrawDebugLibrary::DrawDebugTransformsArrayView( FDebugDrawer::MakeDebugDrawer(PDI), OriginalPoseState.PoseGlobalBoneData->BoneLocations[CharacterIdx], OriginalPoseState.PoseGlobalBoneData->BoneRotations[CharacterIdx], OriginalPoseState.PoseGlobalBoneData->BoneScales[CharacterIdx], UDrawDebugLibrary::MakeDrawDebugLineStyleFromColor(ToolKit->AutoEncoder->ViewportSettings->DrawOriginalSkeletonColor), false)
984       Если (bAutoEncoderValid && ToolKit->AutoEncoder->ViewportSettings->bDrawReconstructedSkeleton)
988         Объявляет — FDrawDebugSkeletonSettings SkeletonSettings;
989         Записывает в SkeletonSettings.bDrawSimpleSkeleton значение ToolKit->AutoEncoder->ViewportSettings->bDrawSimpleSkeleton
990         Записывает в SkeletonSettings.BoneRadius значение ToolKit->AutoEncoder->ViewportSettings->DrawSkeletonScale
992         Вызывает UDrawDebugLibrary::DrawDebugSkeletonArrayView( FDebugDrawer::MakeDebugDrawer(PDI), ReconstructedPoseState.CurrPoseData->RootData.RootLocations[CharacterIdx], ReconstructedPoseState.CurrPoseData->RootData.RootRotations[CharacterIdx], ReconstructedPoseState.PoseGlobalBoneData->BoneLocations[CharacterIdx], ReconstructedPoseState.PoseGlobalBoneData->BoneRotations[CharacterIdx], BoneIndices, BoneParents, ToolKit->AutoEncoder->ViewportSettings->DrawReconstructedSkeletonColor, false, SkeletonSettings)
1006         Объявляет — FLinearColor VelocityBoneColor = ToolKit->AutoEncoder->ViewportSettings->DrawReconstructedSkeletonColor;
1007         Записывает в VelocityBoneColor.A значение ToolKit->AutoEncoder->ViewportSettings->DrawLinearVelocitiesOpacity
1009         Если (ToolKit->AutoEncoder->ViewportSettings->bDrawLinearVelocities)
1011           Вызывает UDrawDebugLibrary::DrawDebugBoneVelocitiesArrayView( FDebugDrawer::MakeDebugDrawer(PDI), ReconstructedPoseState.PoseGlobalBoneData->BoneLocations[CharacterIdx], ReconstructedPoseState.PoseGlobalBoneData->BoneLinearVelocities[CharacterIdx], BoneIndices, VelocityBoneColor, ToolKit->AutoEncoder->ViewportSettings->DrawSkeletonScale * 0.5f, false, ToolKit->AutoEncoder->ViewportSettings->DrawLinearVelocitiesScale)
1022         Если (ToolKit->AutoEncoder->ViewportSettings->bDrawAngularVelocities)
1024           Вызывает UDrawDebugLibrary::DrawDebugBoneVelocitiesArrayView( FDebugDrawer::MakeDebugDrawer(PDI), ReconstructedPoseState.PoseGlobalBoneData->BoneLocations[CharacterIdx], ReconstructedPoseState.PoseGlobalBoneData->BoneAngularVelocities[CharacterIdx], BoneIndices, VelocityBoneColor, ToolKit->AutoEncoder->ViewportSettings->DrawSkeletonScale * 0.5f, false, ToolKit->AutoEncoder->ViewportSettings->DrawAngularVelocitiesScale)
1037         Если (ToolKit->AutoEncoder->ViewportSettings->bDrawBoneTransforms)
1039           Вызывает UDrawDebugLibrary::DrawDebugTransformsArrayView( FDebugDrawer::MakeDebugDrawer(PDI), ReconstructedPoseState.PoseGlobalBoneData->BoneLocations[CharacterIdx], ReconstructedPoseState.PoseGlobalBoneData->BoneRotations[CharacterIdx], ReconstructedPoseState.PoseGlobalBoneData->BoneScales[CharacterIdx], UDrawDebugLibrary::MakeDrawDebugLineStyleFromColor(ToolKit->AutoEncoder->ViewportSettings->DrawReconstructedSkeletonColor), false, ToolKit->AutoEncoder->ViewportSettings->DrawRootScale)
1054   Если (ToolKit->AutoEncoder->ViewportSettings->bDrawRangeIdentifier)
1056     Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
1058       Объявляет — FLinearColor IdentifierColor = ToolKit->AutoEncoder->ViewportSettings->bOverrideRangeIdentifierColor ? ToolKit->AutoEncoder->ViewportSettings->RangeIdentifierColorOverride : ToolKit->AutoEncoder->TrainingSettings->QueryEntries[ActiveRanges[CharacterIdx]]->Color;
1060       Записывает в IdentifierColor.A значение ToolKit->AutoEncoder->ViewportSettings->DrawRangeIdentifierOpacity
1062       Объявляет — const FVector IdentifierLocation = (FVector)OriginalPoseState.CurrPoseData->RootData.RootLocations[CharacterIdx] + (FVector)OriginalPoseState.CurrPoseData->RootData.RootRotations[CharacterIdx].RotateVector(FVector3f(0.0f, 0.0f, ToolKit->AutoEncoder->ViewportSettings->DrawRangeIdentifierHeight));
1065       Объявляет — FDrawDebugLineStyle LineStyle;
1066       Записывает в LineStyle.Color значение IdentifierColor
1067       Записывает в LineStyle.Thickness значение ToolKit->AutoEncoder->ViewportSettings->DrawRangeIdentifierThickness
1069       Вызывает UDrawDebugLibrary::DrawDebugSimpleSphere( FDebugDrawer::MakeDebugDrawer(PDI), IdentifierLocation, FRotator::ZeroRotator, LineStyle, true, ToolKit->AutoEncoder->ViewportSettings->DrawRangeIdentifierRadius)
1081   Если (ToolKit->AutoEncoder->ViewportSettings->bDrawRoot)
1083     Объявляет — FDrawDebugLineStyle LineStyle;
1084     Записывает в LineStyle.Color значение FLinearColor::White
1085     Записывает в LineStyle.Color.A значение ToolKit->AutoEncoder->ViewportSettings->DrawRootOpacity
1086     Записывает в LineStyle.Thickness значение ToolKit->AutoEncoder->ViewportSettings->DrawSkeletonScale
1088     Вызывает UDrawDebugLibrary::DrawDebugRotationsQuatArrayView( FDebugDrawer::MakeDebugDrawer(PDI), OriginalPoseState.CurrPoseData->RootData.RootLocations, OriginalPoseState.CurrPoseData->RootData.RootRotations, LineStyle, true, ToolKit->AutoEncoder->ViewportSettings->DrawRootScale)
1099   Если (ToolKit->AutoEncoder->ViewportSettings->bDrawOrigin)
1101     Объявляет — FDrawDebugLineStyle LineStyle;
1102     Записывает в LineStyle.Color значение FLinearColor::White
1103     Записывает в LineStyle.Color.A значение ToolKit->AutoEncoder->ViewportSettings->DrawOriginOpacity
1104     Записывает в LineStyle.Thickness значение ToolKit->AutoEncoder->ViewportSettings->DrawOriginLineThickness
1106     Вызывает UDrawDebugLibrary::DrawDebugTransform( FDebugDrawer::MakeDebugDrawer(PDI), FTransform::Identity, LineStyle, true, ToolKit->AutoEncoder->ViewportSettings->DrawOriginScale)
1116   Если (ToolKit->AutoEncoder->ViewportSettings->bDrawTrajectories && (!ToolKit->AutoEncoder->ViewportSettings->bRangesStartAtOrigin || !ToolKit->AutoEncoder->ViewportSettings->bDisableRootTranslation))
1120     Объявляет — FVector ForwardVector = FVector::ForwardVector;
1121     Выбор ветви — switch (ToolKit->AutoEncoder->TrainingSettings->Database->Skeleton->GetPreviewForwardAxis())
1123       Ветка EAxis::X
1123         Записывает в ForwardVector значение FVector::XAxisVector
1123         Выходит из ближайшего цикла или switch — break;
1124       Ветка EAxis::Y
1124         Записывает в ForwardVector значение FVector::YAxisVector
1124         Выходит из ближайшего цикла или switch — break;
1125       Ветка EAxis::Z
1125         Записывает в ForwardVector значение FVector::ZAxisVector
1125         Выходит из ближайшего цикла или switch — break;
1128     Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
1130       Объявляет — const FVector RootOffset = AutoEncoder::Private::GetRangeOffset( CharacterIdx, CharacterNum, ToolKit->AutoEncoder->ViewportSettings->RangeOffsetSpacing, ToolKit->AutoEncoder->ViewportSettings->bOffsetRanges, ToolKit->AutoEncoder->ViewportSettings->bOffsetRangesInGrid);
1136       Вызывает UDrawDebugLibrary::DrawDebugRangeTrajectoryArrayView( FDebugDrawer::MakeDebugDrawer(PDI), RangeTrajectoryLocations[ActiveRanges[CharacterIdx]], RangeTrajectoryRotations[ActiveRanges[CharacterIdx]], true, ForwardVector, ToolKit->AutoEncoder->ViewportSettings->bDrawTrajectoryOrientations, ToolKit->AutoEncoder->ViewportSettings->bRangesStartAtOrigin, RootOffset)
1150   Если (bAutoEncoderValid && ToolKit->AutoEncoder->ViewportSettings->bDrawEncodingVisualization && PCAEncoder.IsValid())
1152     Объявляет — const float Opacity = ToolKit->AutoEncoder->ViewportSettings->DrawEncodingVisualizationOpacity;
1153     Объявляет — const float Thickness = ToolKit->AutoEncoder->ViewportSettings->DrawEncodingVisualizationThickness;
1154     Объявляет — const float SpaceScale = ToolKit->AutoEncoder->ViewportSettings->bDrawSharedEncodingVisualization ? 1.0f * ToolKit->AutoEncoder->ViewportSettings->DrawEncodingVisualizationScale : 0.5f * ToolKit->AutoEncoder->ViewportSettings->DrawEncodingVisualizationScale;
1158     Объявляет — const Learning::FFrameRangeSet& FrameRanges = *ToolKit->AutoEncoder->TrainingSettings->QueryRanges.FrameRangeSet;
1160     Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
1162       Объявляет — FLinearColor IdentifierColor = ToolKit->AutoEncoder->ViewportSettings->bOverrideRangeIdentifierColor ? ToolKit->AutoEncoder->ViewportSettings->RangeIdentifierColorOverride : ToolKit->AutoEncoder->TrainingSettings->QueryEntries[ActiveRanges[CharacterIdx]]->Color;
1164       Записывает в IdentifierColor.A значение Opacity
1166       Объявляет — int32 EntryIdx = INDEX_NONE, RangeIdx = INDEX_NONE;
1167       Вызывает FrameRanges.FindTotalRange(EntryIdx, RangeIdx, ActiveRanges[CharacterIdx])
1169       Объявляет — FVector SpaceOffset = FVector(0.0f, 0.0f, ToolKit->AutoEncoder->ViewportSettings->DrawEncodingVisualizationHeight);
1171       Если (!ToolKit->AutoEncoder->ViewportSettings->bDrawSharedEncodingVisualization)
1173         Записывает в SpaceOffset значение (FVector)OriginalPoseState.CurrPoseData->RootData.RootLocations[CharacterIdx] + (FVector)OriginalPoseState.CurrPoseData->RootData.RootRotations[CharacterIdx].RotateVector((FVector3f)SpaceOffset)
1177       Объявляет — const int32 FrameNum = FrameRanges.GetEntryRangeLength(EntryIdx, RangeIdx);
1179       Объявляет — TArray<TPair<FVector, FVector>> LineSegments;
1180       Вызывает LineSegments.SetNumUninitialized(FMath::Max(FrameNum - 1, 0))
1182       Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum - 1; FrameIdx++)
1184         Объявляет — const int32 Offset = FrameRanges.GetEntryRangeOffset(EntryIdx, RangeIdx) + FrameIdx;
1185         Объявляет — const FVector FinalStart = SpaceScale * FVector(PCAEncodedPoses[Offset + 0][0], PCAEncodedPoses[Offset + 0][1], PCAEncodedPoses[Offset + 0][2]) + SpaceOffset;
1186         Объявляет — const FVector FinalEnd = SpaceScale * FVector(PCAEncodedPoses[Offset + 1][0], PCAEncodedPoses[Offset + 1][1], PCAEncodedPoses[Offset + 1][2]) + SpaceOffset;
1187         Записывает в LineSegments[FrameIdx] значение { FinalStart, FinalEnd }
1190       Объявляет — FDrawDebugLineStyle LineStyle;
1191       Записывает в LineStyle.Color значение IdentifierColor
1192       Записывает в LineStyle.Thickness значение Thickness
1194       Вызывает UDrawDebugLibrary::DrawDebugLinesPairsArrayView(FDebugDrawer::MakeDebugDrawer(PDI), LineSegments, LineStyle)
1197     Если (EncodedVector.Num<1>() == PCAEncoder->DimensionNum())
1199       Объявляет — const int32 EncodedDimNum = EncodedVector.Num<1>();
1201       Вызывает NormalizedEncodedVector.SetNumUninitialized({ CharacterNum, EncodedDimNum })
1202       Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
1204         Цикл — for (int32 DimIdx = 0; DimIdx < EncodedDimNum; DimIdx++)
1206           Записывает в NormalizedEncodedVector[CharacterIdx][DimIdx] значение (EncodedVector[CharacterIdx][DimIdx] - PCAEncoderMean[DimIdx]) / FMath::Max(PCAEncoderStd, UE_SMALL_NUMBER)
1210       Объявляет — TLearningArray<2, float, TInlineAllocator<3>> CurrentEncoding;
1211       Вызывает CurrentEncoding.SetNumUninitialized({ CharacterNum, 3 })
1212       Вызывает PCAEncoder->Transform(CurrentEncoding, NormalizedEncodedVector)
1214       Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
1216         Объявляет — const FLinearColor IdentifierColor = ToolKit->AutoEncoder->ViewportSettings->bOverrideRangeIdentifierColor ? ToolKit->AutoEncoder->ViewportSettings->RangeIdentifierColorOverride : ToolKit->AutoEncoder->TrainingSettings->QueryEntries[ActiveRanges[CharacterIdx]]->Color;
1219         Объявляет — FVector SpaceOffset = FVector(0.0f, 0.0f, ToolKit->AutoEncoder->ViewportSettings->DrawEncodingVisualizationHeight);
1221         Если (!ToolKit->AutoEncoder->ViewportSettings->bDrawSharedEncodingVisualization)
1223           Записывает в SpaceOffset значение (FVector)OriginalPoseState.CurrPoseData->RootData.RootLocations[CharacterIdx] + (FVector)OriginalPoseState.CurrPoseData->RootData.RootRotations[CharacterIdx].RotateVector((FVector3f)SpaceOffset)
1227         Объявляет — const FVector FinalPoint = SpaceScale * FVector(CurrentEncoding[CharacterIdx][0], CurrentEncoding[CharacterIdx][1], CurrentEncoding[CharacterIdx][2]) + SpaceOffset;
1229         Объявляет — FDrawDebugLineStyle LineStyle;
1230         Записывает в LineStyle.Color значение IdentifierColor
1231         Записывает в LineStyle.Thickness значение Thickness
1233         Вызывает UDrawDebugLibrary::DrawDebugSimpleSphere( FDebugDrawer::MakeDebugDrawer(PDI), FinalPoint, FRotator::ZeroRotator, LineStyle, true, 5.0f)
1243     Если (ToolKit->AutoEncoder->ViewportSettings->bDrawSharedEncodingVisualization)
1245       Объявляет — FVector SpaceOffset = FVector(0.0f, 0.0f, ToolKit->AutoEncoder->ViewportSettings->DrawEncodingVisualizationHeight);
1247       Объявляет — FDrawDebugLineStyle LineStyle;
1248       Записывает в LineStyle.Color значение FLinearColor::Black
1249       Записывает в LineStyle.Thickness значение 1.0f
1251       Вызывает UDrawDebugLibrary::DrawDebugLine(FDebugDrawer::MakeDebugDrawer(PDI), SpaceOffset, SpaceOffset + 10.0 * FVector(SpaceScale, 0.0, 0.0), LineStyle)
1252       Вызывает UDrawDebugLibrary::DrawDebugLine(FDebugDrawer::MakeDebugDrawer(PDI), SpaceOffset, SpaceOffset + 10.0 * FVector(0.0, SpaceScale, 0.0), LineStyle)
1253       Вызывает UDrawDebugLibrary::DrawDebugLine(FDebugDrawer::MakeDebugDrawer(PDI), SpaceOffset, SpaceOffset + 10.0 * FVector(0.0, 0.0, SpaceScale), LineStyle)
1255     Иначе
1257       Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
1259         Объявляет — FVector SpaceOffset = FVector(0.0f, 0.0f, ToolKit->AutoEncoder->ViewportSettings->DrawEncodingVisualizationHeight);
1261         Если (!ToolKit->AutoEncoder->ViewportSettings->bDrawSharedEncodingVisualization)
1263           Записывает в SpaceOffset значение (FVector)OriginalPoseState.CurrPoseData->RootData.RootLocations[CharacterIdx] + (FVector)OriginalPoseState.CurrPoseData->RootData.RootRotations[CharacterIdx].RotateVector((FVector3f)SpaceOffset)
1267         Объявляет — FDrawDebugLineStyle LineStyle;
1268         Записывает в LineStyle.Color значение FLinearColor::Black
1269         Записывает в LineStyle.Thickness значение 1.0f
1271         Вызывает UDrawDebugLibrary::DrawDebugLine(FDebugDrawer::MakeDebugDrawer(PDI), SpaceOffset, SpaceOffset + 10.0 * FVector(SpaceScale, 0.0, 0.0), LineStyle)
1272         Вызывает UDrawDebugLibrary::DrawDebugLine(FDebugDrawer::MakeDebugDrawer(PDI), SpaceOffset, SpaceOffset + 10.0 * FVector(0.0, SpaceScale, 0.0), LineStyle)
1273         Вызывает UDrawDebugLibrary::DrawDebugLine(FDebugDrawer::MakeDebugDrawer(PDI), SpaceOffset, SpaceOffset + 10.0 * FVector(0.0, 0.0, SpaceScale), LineStyle)
1280   Если (bAutoEncoderValid && (ToolKit->AutoEncoder->TrainingSettings->DatabaseDebugDrawer || ToolKit->AutoEncoder->TrainingSettings->AutoEncoderDebugDrawer))
1282     Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
1284       Объявляет — FLinearColor IdentifierColor = ToolKit->AutoEncoder->ViewportSettings->bOverrideRangeIdentifierColor ? ToolKit->AutoEncoder->ViewportSettings->RangeIdentifierColorOverride : ToolKit->AutoEncoder->TrainingSettings->QueryEntries[ActiveRanges[CharacterIdx]]->Color;
1286       Записывает в IdentifierColor.A значение ToolKit->AutoEncoder->ViewportSettings->DrawRangeIdentifierOpacity
1288       Объявляет — const FVector RootOffset = AutoEncoder::Private::GetRangeOffset( CharacterIdx, CharacterNum, ToolKit->AutoEncoder->ViewportSettings->RangeOffsetSpacing, ToolKit->AutoEncoder->ViewportSettings->bOffsetRanges, ToolKit->AutoEncoder->ViewportSettings->bOffsetRangesInGrid);
1294       Объявляет — FTransform RangeStartRootTransform = FTransform::Identity;
1295       Вызывает ToolKit->AutoEncoder->TrainingSettings->Database->GetRootTransform(TLearningArrayView<1, FTransform>(&RangeStartRootTransform, 1), CharacterSequenceIndices[CharacterIdx], CharacterRangeStarts[CharacterIdx])
1299       Объявляет — const FTransform RangeViewportTransform = !ToolKit->AutoEncoder->ViewportSettings->bRangesStartAtOrigin ? FTransform::Identity : RangeStartRootTransform.Inverse() * FTransform(FQuat::Identity, RootOffset, FVector::OneVector);
1302       Записывает в OriginalPoseState.PoseIdx значение CharacterIdx
1303       Записывает в ReconstructedPoseState.PoseIdx значение CharacterIdx
1305       Если (ToolKit->AutoEncoder->TrainingSettings->DatabaseDebugDrawer)
1307         Вызывает ToolKit->AutoEncoder->TrainingSettings->DatabaseDebugDrawer->DrawDebug( FDebugDrawer::MakeDebugDrawer(PDI), FDebugDrawer::MakeDebugDrawer(static_cast<AnimDatabase::Editor::FViewportClient*>(Viewport->GetClient())->GetOrMakeDebugDrawBuffer()), OriginalPoseState, ToolKit->AutoEncoder->TrainingSettings->Database.Get(), ToolKit->AutoEncoder->TrainingSettings->QueryRanges, RangeViewportTransform, CharacterIdx, CharacterSequenceIndices[CharacterIdx], CharacterRangeTimes[CharacterIdx], CharacterRangeStarts[CharacterIdx], CharacterRangeLengths[CharacterIdx], IdentifierColor)
1322       Если (ToolKit->AutoEncoder->TrainingSettings->AutoEncoderDebugDrawer)
1324         Вызывает ToolKit->AutoEncoder->TrainingSettings->AutoEncoderDebugDrawer->DrawDebug( FDebugDrawer::MakeDebugDrawer(PDI), FDebugDrawer::MakeDebugDrawer(static_cast<AnimDatabase::Editor::FViewportClient*>(Viewport->GetClient())->GetOrMakeDebugDrawBuffer()), OriginalPoseState, ReconstructedPoseState, ToolKit->AutoEncoder->TrainingSettings->Database.Get(), ToolKit->AutoEncoder->TrainingSettings->QueryRanges, RangeViewportTransform, ToolKit->AutoEncoder, CharacterIdx, CharacterSequenceIndices[CharacterIdx], CharacterRangeTimes[CharacterIdx], CharacterRangeStarts[CharacterIdx], CharacterRangeLengths[CharacterIdx], IdentifierColor, ToolKit->AutoEncoder->ViewportSettings->DrawOriginalSkeletonColor, ToolKit->AutoEncoder->ViewportSettings->DrawReconstructedSkeletonColor)
1346 Вызывает FEdMode::Render(View, Viewport, PDI)
```

<a id="sym-211124"></a>

## UAnimGenEditorAutoEncoderAssetDefinition::GetAssetDisplayName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 74 · function

```
FText UAnimGenEditorAutoEncoderAssetDefinition::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AnimGenEditorAutoEncoderAssetDefinitionName", "Auto-Encoder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает LOCTEXT("AnimGenEditorAutoEncoderAssetDefinitionName", "Auto-Encoder")
```

<a id="sym-211125"></a>

## UAnimGenEditorAutoEncoderAssetDefinition::GetAssetColor

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 79 · function

```
FLinearColor UAnimGenEditorAutoEncoderAssetDefinition::GetAssetColor() const
```

Возвращает результат FColor с аргументами 30, 104, 122. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает FColor(30, 104, 122)
```

<a id="sym-211126"></a>

## UAnimGenEditorAutoEncoderAssetDefinition::GetAssetClass

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 84 · function

```
TSoftClassPtr<UObject> UAnimGenEditorAutoEncoderAssetDefinition::GetAssetClass() const
```

Возвращает результат UAnimGenAutoEncoder::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает UAnimGenAutoEncoder::StaticClass()
```

<a id="sym-211127"></a>

## UAnimGenEditorAutoEncoderAssetDefinition::GetAssetCategories

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 89 · function

```
TConstArrayView<FAssetCategoryPath> UAnimGenEditorAutoEncoderAssetDefinition::GetAssetCategories() const
```

AST · строки 89–93

```
91 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Animation, LOCTEXT("AnimGenAutoEncoderAssetDefinitionMenu", "AnimGen")) };
92 Возвращает Categories
```

<a id="sym-211128"></a>

## UAnimGenEditorAutoEncoderAssetDefinition::OpenAssets

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 95 · function

```
EAssetCommandResult UAnimGenEditorAutoEncoderAssetDefinition::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 95–115

```
97 Вызывает FPythonScriptInitHelper::InitPythonAndPipInstall(FSimpleDelegate::CreateLambda([ OpenArgs = FAssetOpenArgs(OpenArgs), // Taking a copy of OpenArgs.Assets as it's a TArrayView and this callback outlives the view OpenAssetsData = TArray<FAssetData>(OpenArgs.Assets)]() { FAssetArgs WrappedArgs(OpenAssetsData); for (UAnimGenAutoEncoder* Asset : WrappedArgs.LoadObjects<UAnimGenAutoEncoder>()) { TSharedRef<UE::AnimGen::Editor::FAutoEncoderToolkit> NewEditor(new UE::AnimGen::Editor::FAutoEncoderToolkit()); NewEditor->InitAssetEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Asset); } }), FSimpleDelegate::CreateLambda([]() { UE_LOGF(LogAnimGen, Warning, "AnimGen AutoEncoder toolkit may not function properly without Python enabled"); }))
114 Возвращает EAssetCommandResult::Handled
```

<a id="sym-211129"></a>

## UAnimGenEditorAutoEncoderAssetDefinition::OpenAssets::__anoncd20f1250102

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 101 · function

```
UAnimGenEditorAutoEncoderAssetDefinition::OpenAssets::__anoncd20f1250102()
```

Лямбда AST · строки 101–108

```
97 Захват лямбды — [ OpenArgs = FAssetOpenArgs(OpenArgs), // Taking a copy of OpenArgs.Assets as it's a TArrayView and this callback outlives the view OpenAssetsData = TArray<FAssetData>(OpenArgs.Assets)]
102 Объявляет — FAssetArgs WrappedArgs(OpenAssetsData);
103 Перебор — for (UAnimGenAutoEncoder* Asset : WrappedArgs.LoadObjects<UAnimGenAutoEncoder>())
105   Объявляет — TSharedRef<UE::AnimGen::Editor::FAutoEncoderToolkit> NewEditor(new UE::AnimGen::Editor::FAutoEncoderToolkit());
106   Вызывает NewEditor->InitAssetEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Asset)
```

<a id="sym-211130"></a>

## UAnimGenEditorAutoEncoderAssetDefinition::OpenAssets::__anoncd20f1250202

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 110 · function

```
UAnimGenEditorAutoEncoderAssetDefinition::OpenAssets::__anoncd20f1250202()
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — []
111 Вызывает UE_LOGF(LogAnimGen, Warning, "AnimGen AutoEncoder toolkit may not function properly without Python enabled")
```

<a id="sym-211131"></a>

## UAnimGenAutoEncoderEditorFactory::UAnimGenAutoEncoderEditorFactory

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 117 · function

```
UAnimGenAutoEncoderEditorFactory::UAnimGenAutoEncoderEditorFactory()
```

AST · строки 117–122

```
119 Записывает в bCreateNew значение true
120 Записывает в bEditAfterNew значение true
121 Записывает в SupportedClass значение UAnimGenAutoEncoder::StaticClass()
```

<a id="sym-211132"></a>

## UAnimGenAutoEncoderEditorFactory::FactoryCreateNew

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 124 · function

```
UObject * UAnimGenAutoEncoderEditorFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 124–127

```
126 Возвращает NewObject<UAnimGenAutoEncoder>(InParent, Name, Flags | RF_Transactional)
```

<a id="sym-211133"></a>

## UAnimGenAutoEncoderEditorFactory::ShouldShowInNewMenu

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 129 · function

```
bool UAnimGenAutoEncoderEditorFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–132

```
131 Возвращает true
```

<a id="sym-211134"></a>

## UAnimGenAutoEncoderEditorFactory::ConfigureProperties

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 134 · function

```
bool UAnimGenAutoEncoderEditorFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 134–137

```
136 Возвращает true
```

<a id="sym-211135"></a>

## UAnimGenAutoEncoderEditorFactory::GetDisplayName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 139 · function

```
FText UAnimGenAutoEncoderEditorFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AnimGenAutoEncoderEditorAsset_DisplayName", "Auto-Encoder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает LOCTEXT("AnimGenAutoEncoderEditorAsset_DisplayName", "Auto-Encoder")
```

<a id="sym-211136"></a>

## UAnimGenAutoEncoderEditorFactory::GetMenuCategories

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 144 · function

```
uint32 UAnimGenAutoEncoderEditorFactory::GetMenuCategories() const
```

AST · строки 144–147

```
146 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-211137"></a>

## UAnimGenAutoEncoderEditorFactory::GetToolTip

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 149 · function

```
FText UAnimGenAutoEncoderEditorFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "AnimGenAutoEncoderEditorAsset_Tooltip", "Asset for training a model which creates a compressed encoding of animation data suitable for machine learning tasks.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает LOCTEXT("AnimGenAutoEncoderEditorAsset_Tooltip", "Asset for training a model which creates a compressed encoding of animation data suitable for machine learning tasks.")
```

<a id="sym-211138"></a>

## UAnimGenAutoEncoderEditorFactory::GetDefaultNewAssetName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 154 · function

```
FString UAnimGenAutoEncoderEditorFactory::GetDefaultNewAssetName() const
```

AST · строки 154–157

```
156 Возвращает FString(TEXT("AGAE_NewAnimGenAutoEncoder"))
```

<a id="sym-211139"></a>

## UAnimGenAutoEncoderEditorFactory::GetMenuCategorySubMenus

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 159 · function

```
const TArray<FText> & UAnimGenAutoEncoderEditorFactory::GetMenuCategorySubMenus() const
```

Границы Ctags · строки 159–163

```
161 Объявляет — static TArray<FText> SubMenus{ LOCTEXT("SubMenuAnimGen", "AnimGen") };
162 Возвращает SubMenus
```

<a id="sym-211140"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::MakeInstance

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 167 · function

```
TSharedRef<IDetailCustomization> UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::MakeInstance()
```

AST · строки 167–170

```
169 Возвращает MakeShared<FAutoEncoderTrainingSettingsDetails>()
```

<a id="sym-211141"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::CustomizeDetails

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 172 · function

```
void UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 172–278

```
176 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
177 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
178 Если (Objects.Num() != 1)
178   Завершает вызов без значения
180 Объявляет — UAnimGenAutoEncoderTrainingSettings* TrainingSettings = StaticCast<UAnimGenAutoEncoderTrainingSettings*>(Objects[0].Pin().Get());
181 Если (!TrainingSettings)
181   Завершает вызов без значения
185 Вызывает SelectedItems.Reset()
189 Объявляет — IDetailCategoryBuilder& DataCategory = DetailBuilder.EditCategory("Data", LOCTEXT("DataCategory", "Data"), ECategoryPriority::Important);
190 Вызывает DataCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenAutoEncoderTrainingSettings, Database), UAnimGenAutoEncoderTrainingSettings::StaticClass())
191 Вызывает DataCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenAutoEncoderTrainingSettings, FrameRanges), UAnimGenAutoEncoderTrainingSettings::StaticClass())
192 Вызывает DataCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenAutoEncoderTrainingSettings, ExcludedBones), UAnimGenAutoEncoderTrainingSettings::StaticClass())
193 Вызывает DataCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenAutoEncoderTrainingSettings, bExcludeVirtualBones), UAnimGenAutoEncoderTrainingSettings::StaticClass())
194 Вызывает DataCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenAutoEncoderTrainingSettings, RootWeightMultiplier), UAnimGenAutoEncoderTrainingSettings::StaticClass())
195 Вызывает DataCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenAutoEncoderTrainingSettings, AttributeWeightMultiplier), UAnimGenAutoEncoderTrainingSettings::StaticClass())
196 Вызывает DataCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenAutoEncoderTrainingSettings, BaseWeightMultiplier), UAnimGenAutoEncoderTrainingSettings::StaticClass())
197 Вызывает DataCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenAutoEncoderTrainingSettings, FrameAttributes), UAnimGenAutoEncoderTrainingSettings::StaticClass())
201 Объявляет — IDetailCategoryBuilder& RangesCategory = DetailBuilder.EditCategory("Ranges", LOCTEXT("RangesCategory", "Ranges"), ECategoryPriority::Important);
205 Если (TrainingSettings->QueryEntries.Num() > 0)
209   Вызывает SAssignNew(ListView, SListView<TSharedPtr<AnimDatabase::Editor::FQueryEntry>>) .ListItemsSource(&TrainingSettings->QueryEntries) .OnGenerateRow(this, &FAutoEncoderTrainingSettingsDetails::OnGenerateRow) .OnSelectionChanged(this, &FAutoEncoderTrainingSettingsDetails::OnSelectionChanged) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column("Icon") .DefaultLabel(FText::GetEmpty()) .FillWidth(0.05f) + SHeaderRow::Column("Sequence") .DefaultLabel(LOCTEXT("ColumnLabelAnimSequence", "Anim Sequence")) .FillWidth(0.7f) + SHeaderRow::Column("Start") .DefaultLabel(LOCTEXT("ColumnLabelStart", "Start")) .FillWidth(0.1f) + SHeaderRow::Column("Stop") .DefaultLabel(LOCTEXT("ColumnLabelStop", "Stop")) .FillWidth(0.1f) + SHeaderRow::Column("Mirrored") .DefaultLabel(LOCTEXT("ColumnLabelMirrored", "Mirrored")) .FillWidth(0.05f) )
234   Вызывает ListView->SetSelection(TrainingSettings->QueryEntries[0])
238   Операция — RangesCategory.AddCustomRow(LOCTEXT("RangesProperty", "Ranges")) .WholeRowContent() [ SNew(SBox) // We need to set the list view to a fixed maximum height otherwise it will fill the whole details panel. Unfortunately the // scroll bar of the details panel will get messed up if we make this too large and this is a wont-fix right now (UE-40387) // we therefore try to limit the size a bit even if this is annoying for users. .MaxDesiredHeight(500.0f) [ ListView.ToSharedRef() ] ]
253   Объявляет — TArray<TSharedPtr<AnimDatabase::Editor::FQueryEntry>, TInlineAllocator<16>> ResetSelectedItems;
254   Перебор — for (const TSharedPtr<AnimDatabase::Editor::FQueryEntry>& Item : ListView->GetItems())
256     Если (Item->bIsSelected)
258       Вызывает ResetSelectedItems.Add(Item)
261   Вызывает ListView->SetItemSelection(ResetSelectedItems, true)
263 Иначе
267   Операция — RangesCategory.AddCustomRow(LOCTEXT("RangesProperty", "Ranges")) .WholeRowContent() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock).Text( TrainingSettings->Database.IsNull() ? LOCTEXT("NoDatabase", "No Training Database Provided") : !TrainingSettings->Database.Get() ? LOCTEXT("LoadingDatabase", "Loading Training Database...") : LOCTEXT("EmptyRanges", "No ranges returned by Query")) ]
```

<a id="sym-211142"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::OnSelectionChanged

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 280 · function

```
void UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::OnSelectionChanged(TSharedPtr<AnimDatabase::Editor::FQueryEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 280–287

```
282 Вызывает ListView->GetSelectedItems(SelectedItems)
283 Перебор — for (const TSharedPtr<AnimDatabase::Editor::FQueryEntry>& Item : ListView->GetItems())
285   Записывает в Item->bIsSelected значение SelectedItems.Contains(Item)
```

<a id="sym-211143"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::OnGenerateRow

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 289 · function

```
TSharedRef<ITableRow> UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::OnGenerateRow(TSharedPtr<AnimDatabase::Editor::FQueryEntry> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST с фрагментами · строки 289–392

```
291 Операция — class SFilterMultiColumnRow : public SMultiColumnTableRow<TSharedPtr<AnimDatabase::Editor::FQueryEntry>> { public: SLATE_BEGIN_ARGS(SFilterMultiColumnRow) {} SLATE_ARGUMENT(TSharedPtr<AnimDatabase::Editor::FQueryEntry>, Item) SLATE_END_ARGS() void Construct(const FArguments& InArgs, const TSharedRef<STableViewBase>& InOwnerTableView) { Item = InArgs._Item; SMultiColumnTableRow<TSharedPtr<AnimDatabase::Editor::FQueryEntry>>::Construct(FSuperRowType::FArguments(), InOwnerTableView); } virtual TSharedRef<SWidget> GenerateWidgetForColumn(const FName& ColumnName) override { if (ColumnName == "Icon") { // Draw colored circle icon a.k.a "Range Identifier" return SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .MaxDesiredWidth(10.0f) .MaxDesiredHeight(10.0f) .MaxAspectRatio(1.0f) .MinAspectRatio(1.0f) [ SNew(SImage) .ColorAndOpacity(Item->Color) .Image(FCoreStyle::Get().GetBrush("GraphEditor.PinIcon")) ]; } else if (ColumnName == "Sequence") { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ Item->Sequence ? SNew(SHyperlink).Text(FText::FromString(Item->Sequence->GetName())).OnNavigate_Lambda([this]() { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Item->Sequence); }) : SNew(SHyperlink).Text(LOCTEXT("NullSequenceName", "null")) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock).Text(Item->bIsMirrored ? LOCTEXT("MirroredAddition", " (mirrored)") : FText::GetEmpty()) ]; } else if (ColumnName == "Start") { return SNew(SHorizontalBox) + SHorizontalBox::Slot() //.AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock).Text(FText::AsNumber(Item->StartFrame)) ]; } else if (ColumnName == "Stop") { return SNew(SHorizontalBox) + SHorizontalBox::Slot() //.AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock).Text(FText::AsNumber(Item->StopFrame)) ]; } else if (ColumnName == "Mirrored") { return SNew(SHorizontalBox) + SHorizontalBox::Slot() //.AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(SImage).Image(FCoreStyle::Get().GetBrush("GraphEditor.AlignNodesCenter")).RenderOpacity(Item->bIsMirrored ? 1.0f : 0.0f) ]; } return SNullWidget::NullWidget; } private: TSharedPtr<AnimDatabase::Editor::FQueryEntry> Item; }
391 Возвращает SNew(SFilterMultiColumnRow, OwnerTable).Item(Item)
```

<a id="sym-211144"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::OnGenerateRow::SFilterMultiColumnRow::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 294 · function

```
UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::OnGenerateRow::SFilterMultiColumnRow::SLATE_BEGIN_ARGS(SFilterMultiColumnRow)
```

AST · строки 294–294

```
294 Пустое тело функции.
```

<a id="sym-211145"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::OnGenerateRow::SFilterMultiColumnRow::SLATE_ARGUMENT

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 295 · function

```
UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::OnGenerateRow::SFilterMultiColumnRow::SLATE_ARGUMENT(TSharedPtr<AnimDatabase::Editor::FQueryEntry>,Item)
```

Границы Ctags · строки 295–302

```
300 Записывает в Item значение InArgs._Item
301 Вызывает SMultiColumnTableRow<TSharedPtr<AnimDatabase::Editor::FQueryEntry>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-211146"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 304 · function

```
TSharedRef<SWidget> UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 304–385

```
306 Если (ColumnName == "Icon")
309   Возвращает SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .MaxDesiredWidth(10.0f) .MaxDesiredHeight(10.0f) .MaxAspectRatio(1.0f) .MinAspectRatio(1.0f) [ SNew(SImage) .ColorAndOpacity(Item->Color) .Image(FCoreStyle::Get().GetBrush("GraphEditor.PinIcon")) ]
322 Иначе
322   Если (ColumnName == "Sequence")
324     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ Item->Sequence ? SNew(SHyperlink).Text(FText::FromString(Item->Sequence->GetName())).OnNavigate_Lambda([this]() { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Item->Sequence); }) : SNew(SHyperlink).Text(LOCTEXT("NullSequenceName", "null")) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock).Text(Item->bIsMirrored ? LOCTEXT("MirroredAddition", " (mirrored)") : FText::GetEmpty()) ]
347   Иначе
347     Если (ColumnName == "Start")
349       Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() //.AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock).Text(FText::AsNumber(Item->StartFrame)) ]
359     Иначе
359       Если (ColumnName == "Stop")
361         Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() //.AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock).Text(FText::AsNumber(Item->StopFrame)) ]
371       Иначе
371         Если (ColumnName == "Mirrored")
373           Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() //.AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(SImage).Image(FCoreStyle::Get().GetBrush("GraphEditor.AlignNodesCenter")).RenderOpacity(Item->bIsMirrored ? 1.0f : 0.0f) ]
384 Возвращает SNullWidget::NullWidget
```

<a id="sym-211147"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn::__anoncd20f1250302

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 333 · function

```
UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn::__anoncd20f1250302()
```

Лямбда AST · строки 333–335

```
332 Захват лямбды — [this]
334 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Item->Sequence)
```

<a id="sym-211148"></a>

## UE::AnimGen::Editor::FAutoEncoderDetails::MakeInstance

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 394 · function

```
TSharedRef<IDetailCustomization> UE::AnimGen::Editor::FAutoEncoderDetails::MakeInstance()
```

AST · строки 394–397

```
396 Возвращает MakeShared<FAutoEncoderDetails>()
```

<a id="sym-211149"></a>

## UE::AnimGen::Editor::FAutoEncoderDetails::CustomizeDetails

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 399 · function

```
void UE::AnimGen::Editor::FAutoEncoderDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 399–444

```
403 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
404 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
405 Если (Objects.Num() != 1)
405   Завершает вызов без значения
407 Объявляет — UAnimGenAutoEncoder* AutoEncoder = StaticCast<UAnimGenAutoEncoder*>(Objects[0].Pin().Get());
408 Если (!AutoEncoder)
408   Завершает вызов без значения
412 Объявляет — IDetailCategoryBuilder& AutoEncoderCategory = DetailBuilder.EditCategory("AutoEncoder", LOCTEXT("AutoEncoder", "Auto Encoder"), ECategoryPriority::Important);
413 Вызывает AutoEncoderCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenAutoEncoder, TrainedBoneLocations), UAnimGenAutoEncoder::StaticClass())
414 Вызывает AutoEncoderCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenAutoEncoder, TrainedBoneRotations), UAnimGenAutoEncoder::StaticClass())
415 Вызывает AutoEncoderCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenAutoEncoder, TrainedBoneScales), UAnimGenAutoEncoder::StaticClass())
416 Вызывает AutoEncoderCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenAutoEncoder, TrainedFrameAttributes), UAnimGenAutoEncoder::StaticClass())
420 Если (AutoEncoder->IsValid() && AutoEncoder->TrainingSettings->Database.Get() && UAnimDatabaseFrameRangesLibrary::FrameRangesContentHash( AutoEncoder->TrainingSettings->Database.Get(), AutoEncoder->TrainingSettings->QueryRanges) != AutoEncoder->TrainedContentHash)
425   Объявляет — FDetailWidgetRow& NeedsReimportErrorRow = AutoEncoderCategory.AddCustomRow(LOCTEXT("ModifiedWarning", "Warning")) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("ModifiedWarningMessage", "Training Data appears to have changed since AutoEncoder was last trained.")) ] ];
439 Объявляет — IDetailCategoryBuilder& StatisticsCategory = DetailBuilder.EditCategory("Statistics", LOCTEXT("Statistics", "Statistics"), ECategoryPriority::Important);
440 Вызывает StatisticsCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenAutoEncoder, EncoderSize), UAnimGenAutoEncoder::StaticClass())
441 Вызывает StatisticsCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenAutoEncoder, DecoderSize), UAnimGenAutoEncoder::StaticClass())
442 Вызывает StatisticsCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenAutoEncoder, EncoderInferenceTime), UAnimGenAutoEncoder::StaticClass())
443 Вызывает StatisticsCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenAutoEncoder, DecoderInferenceTime), UAnimGenAutoEncoder::StaticClass())
```

<a id="sym-211150"></a>

## UE::AnimGen::Editor::SAutoEncoderViewport::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 453 · function

```
UE::AnimGen::Editor::SAutoEncoderViewport::SLATE_BEGIN_ARGS(SAutoEncoderViewport)
```

AST · строки 453–453

```
453 Пустое тело функции.
```

<a id="sym-211151"></a>

## UE::AnimGen::Editor::SAutoEncoderViewport::SLATE_END_ARGS

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 454 · prototype

```
UE::AnimGen::Editor::SAutoEncoderViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-211152"></a>

## UE::AnimGen::Editor::SAutoEncoderViewport::Construct

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 456 · prototype

```
void UE::AnimGen::Editor::SAutoEncoderViewport::Construct(const FArguments & InArgs,const TSharedRef<FAutoEncoderToolkit> & InAssetEditorToolkit,const TSharedRef<AnimDatabase::Editor::FPreviewScene> & InPreviewScene,const FEditorModeID InModeID)
```

[Разбор связанной реализации](symbols-0212.md#sym-211161)

<a id="sym-211153"></a>

## UE::AnimGen::Editor::SAutoEncoderViewport::GetViewportWidget

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 463 · prototype

```
TSharedRef<SEditorViewport> UE::AnimGen::Editor::SAutoEncoderViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0212.md#sym-211162)

Комментарий исходника

```
~ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-211154"></a>

## UE::AnimGen::Editor::SAutoEncoderViewport::GetExtenders

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 464 · prototype

```
TSharedPtr<FExtender> UE::AnimGen::Editor::SAutoEncoderViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211163)

<a id="sym-211155"></a>

## UE::AnimGen::Editor::SAutoEncoderViewport::OnFloatingButtonClicked

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 465 · function

```
void UE::AnimGen::Editor::SAutoEncoderViewport::OnFloatingButtonClicked()
```

AST · строки 465–465

```
465 Пустое тело функции.
```

<a id="sym-211156"></a>

## UE::AnimGen::Editor::SAutoEncoderViewport::MakeEditorViewportClient

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 471 · prototype

```
TSharedRef<FEditorViewportClient> UE::AnimGen::Editor::SAutoEncoderViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0212.md#sym-211164)

Комментарий исходника

```
~SEditorViewport interface
```

<a id="sym-211157"></a>

## UE::AnimGen::Editor::SAutoEncoderViewport::BuildViewportToolbar

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 472 · prototype

```
TSharedPtr<SWidget> UE::AnimGen::Editor::SAutoEncoderViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0212.md#sym-211165)

<a id="sym-211158"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 492 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::SLATE_BEGIN_ARGS(SAutoEncoderViewportToolBar)
```

AST · строки 492–492

```
492 Пустое тело функции.
```

<a id="sym-211159"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::SLATE_END_ARGS

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 493 · prototype

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-211160"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 496 · prototype

```
TSharedRef<SWidget> UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211167)

<a id="sym-211161"></a>

## UE::AnimGen::Editor::SAutoEncoderViewport::Construct

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 501 · function

```
void UE::AnimGen::Editor::SAutoEncoderViewport::Construct(const FArguments & InArgs,const TSharedRef<FAutoEncoderToolkit> & InAssetEditorToolkit,const TSharedRef<AnimDatabase::Editor::FPreviewScene> & InPreviewScene,const FEditorModeID InModeID)
```

AST · строки 501–516

```
507 Записывает в PreviewScenePtr значение InPreviewScene
508 Записывает в AutoEncoderToolkit значение InAssetEditorToolkit.ToWeakPtr()
509 Записывает в ModeID значение InModeID
511 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments() .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .AddMetaData<FTagMetaData>(TEXT("AnimationTools.Viewport")) )
```

<a id="sym-211162"></a>

## UE::AnimGen::Editor::SAutoEncoderViewport::GetViewportWidget

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 518 · function

```
TSharedRef<SEditorViewport> UE::AnimGen::Editor::SAutoEncoderViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает SharedThis(this)
```

<a id="sym-211163"></a>

## UE::AnimGen::Editor::SAutoEncoderViewport::GetExtenders

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 523 · function

```
TSharedPtr<FExtender> UE::AnimGen::Editor::SAutoEncoderViewport::GetExtenders() const
```

AST · строки 523–527

```
525 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
526 Возвращает Result
```

<a id="sym-211164"></a>

## UE::AnimGen::Editor::SAutoEncoderViewport::MakeEditorViewportClient

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 529 · function

```
TSharedRef<FEditorViewportClient> UE::AnimGen::Editor::SAutoEncoderViewport::MakeEditorViewportClient()
```

AST · строки 529–543

```
531 Записывает в ViewportClient значение MakeShared<AnimDatabase::Editor::FViewportClient>( PreviewScenePtr, SharedThis(this), StaticCastWeakPtr<FAssetEditorToolkit>(AutoEncoderToolkit), ModeID)
537 Записывает в ViewportClient->ViewportType значение LVT_Perspective
538 Записывает в ViewportClient->bSetListenerPosition значение false
539 Вызывает ViewportClient->SetViewLocation(EditorViewportDefs::DefaultPerspectiveViewLocation)
540 Вызывает ViewportClient->SetViewRotation(EditorViewportDefs::DefaultPerspectiveViewRotation)
542 Возвращает ViewportClient.ToSharedRef()
```

<a id="sym-211165"></a>

## UE::AnimGen::Editor::SAutoEncoderViewport::BuildViewportToolbar

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 545 · function

```
TSharedPtr<SWidget> UE::AnimGen::Editor::SAutoEncoderViewport::BuildViewportToolbar()
```

AST · строки 545–548

```
547 Возвращает SNew(SAutoEncoderViewportToolBar, SharedThis(this), AutoEncoderToolkit)
```

<a id="sym-211166"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::Construct

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 550 · function

```
void UE::AnimGen::Editor::SAutoEncoderViewportToolBar::Construct(const FArguments & InArgs,TSharedPtr<SAutoEncoderViewport> InViewport,TWeakPtr<FAutoEncoderToolkit> InAutoEncoderToolkit)
```

AST · строки 550–559

```
552 Вызывает SCommonEditorViewportToolbarBase::Construct( SCommonEditorViewportToolbarBase::FArguments() .AddRealtimeButton(false) .PreviewProfileController(MakeShared<FPreviewProfileController>()), InViewport)
558 Записывает в AutoEncoderToolkit значение InAutoEncoderToolkit
```

<a id="sym-211167"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 561 · function

```
TSharedRef<SWidget> UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu() const
```

AST · строки 561–712

```
563 Вызывает GetInfoProvider().OnFloatingButtonClicked()
565 Объявляет — TSharedRef<SEditorViewport> ViewportRef = GetInfoProvider().GetViewportWidget();
567 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
568 Объявляет — FMenuBuilder ShowMenuBuilder(bInShouldCloseWindowAfterMenuSelection, ViewportRef->GetCommandList());
572 Вызывает ShowMenuBuilder.BeginSection("Skeleton", LOCTEXT("ShowMenu_SkeletonLabel", "Skeleton"))
574 Вызывает ShowMenuBuilder.AddMenuEntry( LOCTEXT("ShowMenu_OriginalSkeletonLabelSkeleton", "Original Skeleton"), LOCTEXT("ShowMenu_OriginalSkeletonLabelSkeletonToolTip", "Draw the original character skeleton"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (AutoEncoderToolkit.IsValid()) { AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawOriginalSkeleton = !AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawOriginalSkeleton; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return AutoEncoderToolkit.IsValid() ? AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawOriginalSkeleton : false; })), NAME_None, EUserInterfaceActionType::ToggleButton)
586 Вызывает ShowMenuBuilder.AddMenuEntry( LOCTEXT("ShowMenu_ReconstructedSkeletonLabelSkeleton", "Reconstructed Skeleton"), LOCTEXT("ShowMenu_ReconstructedSkeletonLabelSkeletonToolTip", "Draw the reconstructed character skeleton"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (AutoEncoderToolkit.IsValid()) { AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawReconstructedSkeleton = !AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawReconstructedSkeleton; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return AutoEncoderToolkit.IsValid() ? AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawReconstructedSkeleton : false; })), NAME_None, EUserInterfaceActionType::ToggleButton)
598 Вызывает ShowMenuBuilder.AddMenuEntry( LOCTEXT("ShowMenu_SkeletonLabelLinearVelocities", "Linear Velocities"), LOCTEXT("ShowMenu_SkeletonLabelLinearVelocitiesToolTip", "Draw linear velocities"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (AutoEncoderToolkit.IsValid()) { AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawLinearVelocities = !AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawLinearVelocities; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return AutoEncoderToolkit.IsValid() ? AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawLinearVelocities : false; })), NAME_None, EUserInterfaceActionType::ToggleButton)
610 Вызывает ShowMenuBuilder.AddMenuEntry( LOCTEXT("ShowMenu_SkeletonLabelAngularVelocities", "Angular Velocities"), LOCTEXT("ShowMenu_SkeletonLabelAngularVelocitiesToolTip", "Draw Angular velocities"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (AutoEncoderToolkit.IsValid()) { AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawAngularVelocities = !AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawAngularVelocities; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return AutoEncoderToolkit.IsValid() ? AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawAngularVelocities : false; })), NAME_None, EUserInterfaceActionType::ToggleButton)
622 Вызывает ShowMenuBuilder.EndSection()
626 Вызывает ShowMenuBuilder.BeginSection("Root", LOCTEXT("ShowMenu_RootLabel", "Root"))
628 Вызывает ShowMenuBuilder.AddMenuEntry( LOCTEXT("ShowMenu_RootLabelRoot", "Root"), LOCTEXT("ShowMenu_RootLabelRootToolTip", "Draw Root"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (AutoEncoderToolkit.IsValid()) { AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawRoot = !AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawRoot; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return AutoEncoderToolkit.IsValid() ? AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawRoot : false; })), NAME_None, EUserInterfaceActionType::ToggleButton)
640 Вызывает ShowMenuBuilder.EndSection()
644 Вызывает ShowMenuBuilder.BeginSection("Trajectories", LOCTEXT("ShowMenu_TrajectoriesLabel", "Trajectories"))
646 Вызывает ShowMenuBuilder.AddMenuEntry( LOCTEXT("ShowMenu_TrajectoriesLabelTrajectories", "Trajectories"), LOCTEXT("ShowMenu_TrajectoriesLabelTrajectoriesToolTip", "Draw Trajectories"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (AutoEncoderToolkit.IsValid()) { AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawTrajectories = !AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawTrajectories; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return AutoEncoderToolkit.IsValid() ? AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawTrajectories : false; })), NAME_None, EUserInterfaceActionType::ToggleButton)
658 Вызывает ShowMenuBuilder.AddMenuEntry( LOCTEXT("ShowMenu_TrajectoriesLabelTrajectoriesOrientations", "Trajectories Orientations"), LOCTEXT("ShowMenu_TrajectoriesLabelTrajectoriesOrientationsToolTip", "Draw Trajectories Orientations"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (AutoEncoderToolkit.IsValid()) { AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawTrajectoryOrientations = !AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawTrajectoryOrientations; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return AutoEncoderToolkit.IsValid() ? AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawTrajectoryOrientations : false; })), NAME_None, EUserInterfaceActionType::ToggleButton)
670 Вызывает ShowMenuBuilder.EndSection()
674 Вызывает ShowMenuBuilder.BeginSection("Ranges", LOCTEXT("ShowMenu_RangesLabel", "Ranges"))
676 Вызывает ShowMenuBuilder.AddMenuEntry( LOCTEXT("ShowMenu_RangesLabelRangeIdentifiers", "Range Identifiers"), LOCTEXT("ShowMenu_RangesLabelRangeIdentifiersToolTip", "Draw Range Identifiers"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (AutoEncoderToolkit.IsValid()) { AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawRangeIdentifier = !AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawRangeIdentifier; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return AutoEncoderToolkit.IsValid() ? AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawRangeIdentifier : false; })), NAME_None, EUserInterfaceActionType::ToggleButton)
688 Вызывает ShowMenuBuilder.EndSection()
692 Вызывает ShowMenuBuilder.BeginSection("Origin", LOCTEXT("ShowMenu_OriginLabel", "Origin"))
694 Вызывает ShowMenuBuilder.AddMenuEntry( LOCTEXT("ShowMenu_OriginLabelOrigin", "Origin"), LOCTEXT("ShowMenu_OriginLabelOriginToolTip", "Draw Origin"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (AutoEncoderToolkit.IsValid()) { AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawOrigin = !AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawOrigin; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return AutoEncoderToolkit.IsValid() ? AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawOrigin : false; })), NAME_None, EUserInterfaceActionType::ToggleButton)
706 Вызывает ShowMenuBuilder.EndSection()
711 Возвращает ShowMenuBuilder.MakeWidget()
```

<a id="sym-211168"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250402

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 578 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250402()
```

Лямбда AST · строки 578–580

```
578 Захват лямбды — [this]
578 Если (AutoEncoderToolkit.IsValid())
579   Записывает в AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawOriginalSkeleton значение !AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawOriginalSkeleton
```

<a id="sym-211169"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250502

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 582 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250502()
```

Лямбда AST · строки 582–582

```
582 Захват лямбды — [this]
582 Возвращает AutoEncoderToolkit.IsValid() ? AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawOriginalSkeleton : false
```

<a id="sym-211170"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250602

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 590 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250602()
```

Лямбда AST · строки 590–592

```
590 Захват лямбды — [this]
590 Если (AutoEncoderToolkit.IsValid())
591   Записывает в AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawReconstructedSkeleton значение !AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawReconstructedSkeleton
```

<a id="sym-211171"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250702

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 594 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250702()
```

Лямбда AST · строки 594–594

```
594 Захват лямбды — [this]
594 Возвращает AutoEncoderToolkit.IsValid() ? AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawReconstructedSkeleton : false
```

<a id="sym-211172"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250802

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 602 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250802()
```

Лямбда AST · строки 602–604

```
602 Захват лямбды — [this]
602 Если (AutoEncoderToolkit.IsValid())
603   Записывает в AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawLinearVelocities значение !AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawLinearVelocities
```

<a id="sym-211173"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250902

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 606 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250902()
```

Лямбда AST · строки 606–606

```
606 Захват лямбды — [this]
606 Возвращает AutoEncoderToolkit.IsValid() ? AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawLinearVelocities : false
```

<a id="sym-211174"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250a02

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 614 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250a02()
```

Лямбда AST · строки 614–616

```
614 Захват лямбды — [this]
614 Если (AutoEncoderToolkit.IsValid())
615   Записывает в AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawAngularVelocities значение !AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawAngularVelocities
```

<a id="sym-211175"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250b02

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 618 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250b02()
```

Лямбда AST · строки 618–618

```
618 Захват лямбды — [this]
618 Возвращает AutoEncoderToolkit.IsValid() ? AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawAngularVelocities : false
```

<a id="sym-211176"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250c02

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 632 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250c02()
```

Лямбда AST · строки 632–634

```
632 Захват лямбды — [this]
632 Если (AutoEncoderToolkit.IsValid())
633   Записывает в AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawRoot значение !AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawRoot
```

<a id="sym-211177"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250d02

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 636 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250d02()
```

Лямбда AST · строки 636–636

```
636 Захват лямбды — [this]
636 Возвращает AutoEncoderToolkit.IsValid() ? AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawRoot : false
```

<a id="sym-211178"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250e02

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 650 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250e02()
```

Лямбда AST · строки 650–652

```
650 Захват лямбды — [this]
650 Если (AutoEncoderToolkit.IsValid())
651   Записывает в AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawTrajectories значение !AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawTrajectories
```

<a id="sym-211179"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250f02

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 654 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1250f02()
```

Лямбда AST · строки 654–654

```
654 Захват лямбды — [this]
654 Возвращает AutoEncoderToolkit.IsValid() ? AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawTrajectories : false
```

<a id="sym-211180"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1251002

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 662 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1251002()
```

Лямбда AST · строки 662–664

```
662 Захват лямбды — [this]
662 Если (AutoEncoderToolkit.IsValid())
663   Записывает в AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawTrajectoryOrientations значение !AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawTrajectoryOrientations
```

<a id="sym-211181"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1251102

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 666 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1251102()
```

Лямбда AST · строки 666–666

```
666 Захват лямбды — [this]
666 Возвращает AutoEncoderToolkit.IsValid() ? AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawTrajectoryOrientations : false
```

<a id="sym-211182"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1251202

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 680 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1251202()
```

Лямбда AST · строки 680–682

```
680 Захват лямбды — [this]
680 Если (AutoEncoderToolkit.IsValid())
681   Записывает в AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawRangeIdentifier значение !AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawRangeIdentifier
```

<a id="sym-211183"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1251302

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 684 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1251302()
```

Лямбда AST · строки 684–684

```
684 Захват лямбды — [this]
684 Возвращает AutoEncoderToolkit.IsValid() ? AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawRangeIdentifier : false
```

<a id="sym-211184"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1251402

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 698 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1251402()
```

Лямбда AST · строки 698–700

```
698 Захват лямбды — [this]
698 Если (AutoEncoderToolkit.IsValid())
699   Записывает в AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawOrigin значение !AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawOrigin
```

<a id="sym-211185"></a>

## UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1251502

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 702 · function

```
UE::AnimGen::Editor::SAutoEncoderViewportToolBar::GenerateShowMenu::__anoncd20f1251502()
```

Лямбда AST · строки 702–702

```
702 Захват лямбды — [this]
702 Возвращает AutoEncoderToolkit.IsValid() ? AutoEncoderToolkit.Pin()->AutoEncoder->ViewportSettings->bDrawOrigin : false
```

<a id="sym-211186"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::FAutoEncoderTrainingModel

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 716 · prototype

```
UE::AnimGen::Editor::FAutoEncoderTrainingModel::FAutoEncoderTrainingModel()
```

Явное объявление · строки 716–716

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-211187"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::FAutoEncoderTrainingModel

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 717 · function

```
UE::AnimGen::Editor::FAutoEncoderTrainingModel::FAutoEncoderTrainingModel(TWeakPtr<FAutoEncoderToolkit> InToolkit)
```

AST · строки 717–717

```
717 Инициализирует — : Toolkit(InToolkit)
717 Пустое тело функции.
```

<a id="sym-211188"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::~FAutoEncoderTrainingModel

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 718 · function

```
UE::AnimGen::Editor::FAutoEncoderTrainingModel::~FAutoEncoderTrainingModel()
```

AST · строки 718–718

```
718 Если (IsTraining())
718   Вызывает StopTraining()
```

<a id="sym-211189"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::IsEmpty

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 720 · function

```
bool UE::AnimGen::Editor::FAutoEncoderTrainingModel::IsEmpty() const
```

AST · строки 720–728

```
722 Если (TSharedPtr<FAutoEncoderToolkit> ToolkitPtr = Toolkit.Pin())
724   Возвращает !ToolkitPtr->AutoEncoder->IsValid()
727 Возвращает false
```

<a id="sym-211190"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::StartTraining

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 730 · function

```
void UE::AnimGen::Editor::FAutoEncoderTrainingModel::StartTraining()
```

AST · строки 730–1260

```
732 Если (IsTraining())
732   Завершает вызов без значения
734 Если (TSharedPtr<FAutoEncoderToolkit> ToolkitPtr = Toolkit.Pin())
738   Записывает в ErrorMessage значение FText()
742   Объявляет — UAnimGenAutoEncoder* AutoEncoder = ToolkitPtr->AutoEncoder;
746   Объявляет — const UAnimDatabase* TrainingDatabase = AutoEncoder->TrainingSettings->Database.LoadSynchronous();
747   Если (!TrainingDatabase)
749     Записывает в ErrorMessage значение LOCTEXT("DatabaseNotProvidedError", "Error: Database not Provided")
750     Завершает вызов без значения
753   Объявляет — const USkeleton* TrainingSkeleton = TrainingDatabase->GetSkeleton();
754   Если (!TrainingSkeleton)
756     Записывает в ErrorMessage значение LOCTEXT("SkeletonNotProvidedError", "Error: Database contains no Skeleton")
757     Завершает вызов без значения
760   Объявляет — const int32 BoneNum = TrainingDatabase->GetBoneNum();
761   Если (BoneNum == 0)
763     Записывает в ErrorMessage значение LOCTEXT("NoBonesError", "Error: Skeleton contains no bones")
764     Завершает вызов без значения
769   Объявляет — const FAnimDatabaseFrameRanges TrainingFrameRanges = AutoEncoder->TrainingSettings->FrameRanges ? UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromFunction(TrainingDatabase, UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromDatabase(TrainingDatabase), AutoEncoder->TrainingSettings->FrameRanges) : UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromDatabase(TrainingDatabase);
773   Объявляет — const int32 TotalRangeNum = TrainingFrameRanges.FrameRangeSet->GetTotalRangeNum();
775   Если (TotalRangeNum == 0)
777     Записывает в ErrorMessage значение LOCTEXT("TrainingFrameEmptyError", "Error: Training Frame Ranges are empty")
778     Завершает вызов без значения
783   Объявляет — TArray<int32> RangeSequenceIndices;
784   Вызывает RangeSequenceIndices.SetNumUninitialized(TotalRangeNum)
785   Вызывает Learning::FrameRangeSet::AllRangeSequences(RangeSequenceIndices, *TrainingFrameRanges.FrameRangeSet)
787   Цикл — for (int32 RangeIdx = 0; RangeIdx < TotalRangeNum; RangeIdx++)
789     Объявляет — const UAnimSequence* AnimSequence = TrainingDatabase->GetAnimSequence(RangeSequenceIndices[RangeIdx]);
791     Если (!AnimSequence)
793       Записывает в ErrorMessage значение LOCTEXT("NullAnimationError", "Error: Training data contains null animations.")
794       Завершает вызов без значения
797     Если (AnimSequence->IsValidAdditive())
799       Записывает в ErrorMessage значение FText::Format(LOCTEXT("AdditiveAnimationError", "Error: Training data contains additive animations: {0}."), FText::FromString(AnimSequence->GetName()))
800       Завершает вызов без значения
806   Записывает в RangeStarts значение Learning::SharedMemory::Allocate<1, int32>({ TotalRangeNum })
807   Записывает в RangeLengths значение Learning::SharedMemory::Allocate<1, int32>({ TotalRangeNum })
809   Объявляет — int32 TotalFrameNum = 0;
810   Цикл — for (int32 RangeIdx = 0; RangeIdx < TotalRangeNum; RangeIdx++)
812     Записывает в RangeStarts.View[RangeIdx] значение TotalFrameNum
813     Записывает в RangeLengths.View[RangeIdx] значение TrainingFrameRanges.FrameRangeSet->GetAllRangeLengths()[RangeIdx]
814     Обновляет TotalFrameNum операцией += с TrainingFrameRanges.FrameRangeSet->GetAllRangeLengths()[RangeIdx]
819   Объявляет — USkeleton* Skeleton = TrainingDatabase->GetSkeleton();
820   Записывает в AutoEncoder->TrainedSkeleton значение Skeleton
822   Объявляет — TArray<FAnimDatabaseFrameAttribute> TrainingDatabaseFrameAttributes;
823   Объявляет — int32 AttributeNum = AutoEncoder->TrainingSettings->FrameAttributes.Num();
825   Вызывает TrainingDatabaseFrameAttributes.SetNum(AttributeNum)
826   Вызывает AutoEncoder->AttributeNames.SetNumUninitialized(AttributeNum)
827   Вызывает AutoEncoder->AttributeTypes.SetNumUninitialized(AttributeNum)
828   Вызывает AutoEncoder->TrainedFrameAttributes.SetNum(AttributeNum)
829   Цикл — for (int32 AttributeIdx = 0; AttributeIdx < AttributeNum; AttributeIdx++)
831     Записывает в AutoEncoder->TrainedFrameAttributes[AttributeIdx].Name значение AutoEncoder->TrainingSettings->FrameAttributes[AttributeIdx].Name
832     Записывает в AutoEncoder->TrainedFrameAttributes[AttributeIdx].FrameAttribute значение DuplicateObject(AutoEncoder->TrainingSettings->FrameAttributes[AttributeIdx].FrameAttribute, AutoEncoder)
834     Записывает в TrainingDatabaseFrameAttributes[AttributeIdx] значение UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributeFromFunction( TrainingDatabase, TrainingFrameRanges, AutoEncoder->TrainedFrameAttributes[AttributeIdx].FrameAttribute)
839     Если (!TrainingDatabaseFrameAttributes[AttributeIdx].IsValid())
841       Записывает в ErrorMessage значение FText::Format(LOCTEXT("InvalidFrameAttribute", "Error: Frame Attribute for {0} is invalid."), FText::FromName(AutoEncoder->TrainedFrameAttributes[AttributeIdx].Name))
842       Вызывает AutoEncoder->AttributeNames.Empty()
843       Вызывает AutoEncoder->AttributeTypes.Empty()
844       Вызывает AutoEncoder->TrainedFrameAttributes.Empty()
845       Завершает вызов без значения
848     Записывает в AutoEncoder->AttributeNames[AttributeIdx] значение AutoEncoder->TrainingSettings->FrameAttributes[AttributeIdx].Name
849     Записывает в AutoEncoder->AttributeTypes[AttributeIdx] значение TrainingDatabaseFrameAttributes[AttributeIdx].Type
852   Записывает в AutoEncoder->TrainedContentHash значение UAnimDatabaseFrameRangesLibrary::FrameRangesContentHash(TrainingDatabase, TrainingFrameRanges)
856   Вызывает TrainingDatabase->WaitForCompressionOnAnimSequencesFromArrayView(RangeSequenceIndices)
858   Объявляет — AnimDatabase::FPoseData PoseData;
859   Вызывает PoseData.Resize(TotalFrameNum, BoneNum, AutoEncoder->GetAttributeTypes(), AutoEncoder->GetAttributeNames())
862   Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("SamplingAnimationData", "Sampling Animation Data"));
863   Вызывает SlowTask.MakeDialog()
865   Вызывает ParallelFor(TotalRangeNum, [this, TrainingDatabase, &TrainingFrameRanges, &TrainingDatabaseFrameAttributes, &RangeSequenceIndices, &PoseData](int32 RangeIdx) { TrainingDatabase->GetPoseData( PoseData.Slice(RangeStarts.View[RangeIdx], RangeLengths.View[RangeIdx]), RangeSequenceIndices[RangeIdx], TrainingFrameRanges.FrameRangeSet->GetAllRangeStarts()[RangeIdx], TrainingDatabaseFrameAttributes); })
875   Объявляет — const int32 TotalAttributeSize = PoseData.AttributeData.AttributeData.Num<1>();
880   Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("ComputingAverages", "Computing Bone Averages"));
881   Вызывает SlowTask.MakeDialog()
885   Объявляет — const int32 ExcludedBoneNum = AutoEncoder->TrainingSettings->ExcludedBones.Num();
886   Объявляет — TArray<int32, TInlineAllocator<64>> ExcludedBones;
887   Вызывает ExcludedBones.Reserve(ExcludedBoneNum)
888   Цикл — for (int32 ExcludedBoneIdx = 0; ExcludedBoneIdx < ExcludedBoneNum; ExcludedBoneIdx++)
890     Объявляет — const int32 BoneIndex = TrainingDatabase->FindBoneIndex(AutoEncoder->TrainingSettings->ExcludedBones[ExcludedBoneIdx].BoneName);
891     Если (BoneIndex != INDEX_NONE)
893       Вызывает ExcludedBones.Add(BoneIndex)
899   Если (AutoEncoder->TrainingSettings->bExcludeVirtualBones)
901     Перебор — for (const FBoneIndexType VirtualBone : Skeleton->GetReferenceSkeleton().GetRequiredVirtualBones())
903       Вызывает ExcludedBones.Add((int32)VirtualBone)
907   Вызывает AutoEncoder->BoneNames.SetNumUninitialized(BoneNum)
908   Вызывает AutoEncoder->BoneParents.SetNumUninitialized(BoneNum)
909   Вызывает AutoEncoder->DefaultBoneLocations.SetNumUninitialized(BoneNum)
910   Вызывает AutoEncoder->DefaultBoneRotations.SetNumUninitialized(BoneNum)
911   Вызывает AutoEncoder->DefaultBoneScales.SetNumUninitialized(BoneNum)
913   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
915     Записывает в AutoEncoder->BoneNames[BoneIdx] значение Skeleton->GetReferenceSkeleton().GetBoneName(BoneIdx)
916     Записывает в AutoEncoder->BoneParents[BoneIdx] значение Skeleton->GetReferenceSkeleton().GetParentIndex(BoneIdx)
919   Вызывает AnimDatabase::PoseData::ComputeDefaultBoneValuesAndIndices( AutoEncoder->DefaultBoneLocations, AutoEncoder->DefaultBoneRotations, AutoEncoder->DefaultBoneScales, AutoEncoder->AutoEncodedBoneLocationIndices, AutoEncoder->AutoEncodedBoneRotationIndices, AutoEncoder->AutoEncodedBoneScaleIndices, PoseData.LocalBoneData.ConstView(), TrainingDatabase->GetSkeleton()->GetReferenceSkeleton().GetRefBonePose(), ExcludedBones)
930   Вызывает AnimDatabase::PoseData::ComputeRequiredBoneIndices( AutoEncoder->AutoEncodedRequiredBoneIndices, AutoEncoder->AutoEncodedBoneLocationIndices, AutoEncoder->AutoEncodedBoneRotationIndices, AutoEncoder->AutoEncodedBoneScaleIndices)
939   Объявляет — const int32 BoneLocationNum = AutoEncoder->AutoEncodedBoneLocationIndices.Num();
940   Объявляет — const int32 BoneRotationNum = AutoEncoder->AutoEncodedBoneRotationIndices.Num();
941   Объявляет — const int32 BoneScaleNum = AutoEncoder->AutoEncodedBoneScaleIndices.Num();
943   Вызывает AutoEncoder->TrainedBoneLocations.SetNumUninitialized(BoneLocationNum)
944   Вызывает AutoEncoder->TrainedBoneRotations.SetNumUninitialized(BoneRotationNum)
945   Вызывает AutoEncoder->TrainedBoneScales.SetNumUninitialized(BoneScaleNum)
947   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneLocationNum; BoneIdx++)
949     Записывает в AutoEncoder->TrainedBoneLocations[BoneIdx] значение TrainingSkeleton->GetReferenceSkeleton().GetBoneName(AutoEncoder->AutoEncodedBoneLocationIndices[BoneIdx])
952   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneRotationNum; BoneIdx++)
954     Записывает в AutoEncoder->TrainedBoneRotations[BoneIdx] значение TrainingSkeleton->GetReferenceSkeleton().GetBoneName(AutoEncoder->AutoEncodedBoneRotationIndices[BoneIdx])
957   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneScaleNum; BoneIdx++)
959     Записывает в AutoEncoder->TrainedBoneScales[BoneIdx] значение TrainingSkeleton->GetReferenceSkeleton().GetBoneName(AutoEncoder->AutoEncodedBoneScaleIndices[BoneIdx])
964   Объявляет — const int32 PoseVectorSize = AutoEncoder->GetPoseVectorSize();
967   Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("ComputingPoseVectors", "Computing Pose Vectors"));
968   Вызывает SlowTask.MakeDialog()
970   Записывает в PoseVectors значение Learning::SharedMemory::Allocate<2, float>({ TotalFrameNum, PoseVectorSize })
972   Вызывает UE::Learning::SlicedParallelFor(TotalFrameNum, 512, [this, AutoEncoder, &PoseData](const int32 Start, const int32 Length) { AutoEncoder->ToPoseVectors(PoseVectors.View.Slice(Start, Length), PoseData.ConstSlice(Start, Length)); })
981   Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("ComputingNormalization", "Computing Normalization"));
982   Вызывает SlowTask.MakeDialog()
984   Вызывает AutoEncoder->PoseVectorOffset.SetNumUninitialized(PoseVectorSize)
985   Вызывает AutoEncoder->PoseVectorScale.SetNumUninitialized(PoseVectorSize)
987   Вызывает AnimDatabase::PoseData::FitPoseVectorNormalization( AutoEncoder->PoseVectorOffset, AutoEncoder->PoseVectorScale, PoseVectors.View, BoneLocationNum, BoneRotationNum, BoneScaleNum, AutoEncoder->AttributeTypes)
996   Вызывает AutoEncoder->PoseVectorMin.SetNumUninitialized(PoseVectorSize)
997   Вызывает AutoEncoder->PoseVectorMax.SetNumUninitialized(PoseVectorSize)
999   Вызывает UE::Learning::SlicedParallelFor(PoseVectorSize, 64, [this, AutoEncoder](const int32 Start, const int32 Length) { AnimDatabase::Math::ComputeMinMax( AutoEncoder->PoseVectorMin, AutoEncoder->PoseVectorMax, PoseVectors.View, Start, Length); })
1013   Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("NormalizingPoseVectors", "Normalizing Pose Vectors"));
1014   Вызывает SlowTask.MakeDialog()
1016   Вызывает UE::Learning::SlicedParallelFor(TotalFrameNum, 512, [this, AutoEncoder](const int32 Start, const int32 Length) { AutoEncoder->NormalizePoseVectors(PoseVectors.View.Slice(Start, Length)); })
1024   Объявляет — TLearningArray<1, float> PoseVectorNormalizedMean, PoseVectorNormalizedStd;
1025   Вызывает PoseVectorNormalizedMean.SetNumUninitialized({ PoseVectorSize })
1026   Вызывает PoseVectorNormalizedStd.SetNumUninitialized({ PoseVectorSize })
1029   Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("ComputingNormalizedMeanStd", "Computing Normalized Mean and Std"));
1030   Вызывает SlowTask.MakeDialog()
1032   Вызывает UE::Learning::SlicedParallelFor(PoseVectorSize, 64, [this, &PoseVectorNormalizedMean, &PoseVectorNormalizedStd](const int32 Start, const int32 Length) { AnimDatabase::Math::ComputeMeanStd( PoseVectorNormalizedMean, PoseVectorNormalizedStd, PoseVectors.View, Start, Length); for (int32 DimIdx = 0; DimIdx < Length; DimIdx++) { PoseVectorNormalizedStd[Start + DimIdx] = PoseVectorNormalizedStd[Start + DimIdx] > UE_SMALL_NUMBER ? FMath::Max(PoseVectorNormalizedStd[Start + DimIdx], UE_KINDA_SMALL_NUMBER) : 0.0f; } })
1053   Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("ComputingWeights", "Computing Pose Vector Weights"));
1054   Вызывает SlowTask.MakeDialog()
1056   Записывает в PoseVectorWeights значение Learning::SharedMemory::Allocate<1, float>({ PoseVectorSize })
1058   Вызывает AnimDatabase::PoseData::ComputePoseVectorWeightsCylinderApprox( PoseVectorWeights.View, TrainingDatabase->GetSkeleton()->GetReferenceSkeleton().GetRefBonePose(), AutoEncoder->GetBoneParents(), AutoEncoder->AutoEncodedRequiredBoneIndices, AutoEncoder->AutoEncodedBoneLocationIndices, AutoEncoder->AutoEncodedBoneRotationIndices, AutoEncoder->AutoEncodedBoneScaleIndices, AutoEncoder->TrainingSettings->RootWeightMultiplier, AutoEncoder->TrainingSettings->BaseWeightMultiplier, AutoEncoder->TrainingSettings->AttributeWeightMultiplier)
1073   Записывает в TrainProcessControls значение Learning::SharedMemory::Allocate<1, volatile int32>({ TrainControlNum })
1074   Вызывает Learning::Array::Zero(TrainProcessControls.View)
1078   Объявляет — const int32 EncodingSize = AutoEncoder->TrainingSettings->EncodingSize;
1080   Объявляет — NNE::RuntimeBasic::FModelBuilder::EActivationFunction BuilderActivationFunction = NNE::RuntimeBasic::FModelBuilder::EActivationFunction::ReLU;
1081   Выбор ветви — switch (AutoEncoder->TrainingSettings->ActivationFunction)
1083     Ветка EAnimGenActivationFunction::ReLU
1083       Записывает в BuilderActivationFunction значение NNE::RuntimeBasic::FModelBuilder::EActivationFunction::ReLU
1083       Выходит из ближайшего цикла или switch — break;
1084     Ветка EAnimGenActivationFunction::ELU
1084       Записывает в BuilderActivationFunction значение NNE::RuntimeBasic::FModelBuilder::EActivationFunction::ELU
1084       Выходит из ближайшего цикла или switch — break;
1085     Ветка EAnimGenActivationFunction::TanH
1085       Записывает в BuilderActivationFunction значение NNE::RuntimeBasic::FModelBuilder::EActivationFunction::TanH
1085       Выходит из ближайшего цикла или switch — break;
1086     Ветка EAnimGenActivationFunction::GELU
1086       Записывает в BuilderActivationFunction значение NNE::RuntimeBasic::FModelBuilder::EActivationFunction::GELU
1086       Выходит из ближайшего цикла или switch — break;
1087     Ветка default
1087       Вызывает checkNoEntry()
1090   Объявляет — NNE::RuntimeBasic::FModelBuilder::FLinearLayerSettings LinearLayerSettings;
1091   Записывает в LinearLayerSettings.Type значение AutoEncoder->TrainingSettings->bUseCompressedLinearLayers ? NNE::RuntimeBasic::FModelBuilder::ELinearLayerType::Compressed : NNE::RuntimeBasic::FModelBuilder::ELinearLayerType::Normal
1095   Выбор ветви — switch (AutoEncoder->TrainingSettings->WeightInit)
1097     Ветка EAnimGenWeightInit::Gaussian
1097       Записывает в LinearLayerSettings.WeightInitializationSettings.Type значение NNE::RuntimeBasic::FModelBuilder::EWeightInitializationType::KaimingGaussian
1097       Выходит из ближайшего цикла или switch — break;
1098     Ветка EAnimGenWeightInit::Uniform
1098       Записывает в LinearLayerSettings.WeightInitializationSettings.Type значение NNE::RuntimeBasic::FModelBuilder::EWeightInitializationType::KaimingUniform
1098       Выходит из ближайшего цикла или switch — break;
1099     Ветка default
1099       Вызывает checkNoEntry()
1104   Объявляет — NNE::RuntimeBasic::FModelBuilder EncoderBuilder(Learning::Random::Int(AutoEncoder->TrainingSettings->RandomSeed ^ 0x133247e3));
1106   Объявляет — int32 EncoderCompatibilityHash = 0;
1107   Объявляет — TArray<uint8> EncoderFileData;
1108   Объявляет — uint32 EncoderInputSize, EncoderOutputSize;
1110   Вызывает EncoderBuilder.WriteFileDataAndReset( EncoderFileData, EncoderInputSize, EncoderOutputSize, EncoderBuilder.MakeSequence({ EncoderBuilder.MakeMLP( PoseVectorSize, EncodingSize, AutoEncoder->TrainingSettings->HiddenUnitNum, AutoEncoder->TrainingSettings->LayerNum, BuilderActivationFunction, false, LinearLayerSettings), EncoderBuilder.MakeTanH(EncodingSize) }))
1124   Объявляет — const FName EncoderName = MakeUniqueObjectName(AutoEncoder, ULearningNeuralNetworkData::StaticClass(), TEXT("Encoder"));
1125   Записывает в AutoEncoder->EncoderNetwork значение NewObject<ULearningNeuralNetworkData>(AutoEncoder, EncoderName)
1126   Вызывает AutoEncoder->EncoderNetwork->Init(EncoderInputSize, EncoderOutputSize, EncoderCompatibilityHash, EncoderFileData)
1127   Вызывает EncoderFileData.Empty()
1131   Объявляет — NNE::RuntimeBasic::FModelBuilder DecoderBuilder(Learning::Random::Int(AutoEncoder->TrainingSettings->RandomSeed ^ 0x26e9bbbc));
1133   Объявляет — int32 DecoderCompatibilityHash = 0;
1134   Объявляет — TArray<uint8> DecoderFileData;
1135   Объявляет — uint32 DecoderInputSize, DecoderOutputSize;
1137   Вызывает DecoderBuilder.WriteFileDataAndReset( DecoderFileData, DecoderInputSize, DecoderOutputSize, DecoderBuilder.MakeSequence({ DecoderBuilder.MakeMLP( EncodingSize, PoseVectorSize, AutoEncoder->TrainingSettings->HiddenUnitNum, AutoEncoder->TrainingSettings->LayerNum, BuilderActivationFunction, false, LinearLayerSettings), DecoderBuilder.MakeDenormalize( PoseVectorSize, PoseVectorNormalizedMean, PoseVectorNormalizedStd) }))
1154   Объявляет — const FName DecoderName = MakeUniqueObjectName(AutoEncoder, ULearningNeuralNetworkData::StaticClass(), TEXT("Decoder"));
1155   Записывает в AutoEncoder->DecoderNetwork значение NewObject<ULearningNeuralNetworkData>(AutoEncoder, DecoderName)
1156   Вызывает AutoEncoder->DecoderNetwork->Init(DecoderInputSize, DecoderOutputSize, DecoderCompatibilityHash, DecoderFileData)
1157   Вызывает DecoderFileData.Empty()
1161   Объявляет — const int32 EncoderByteNum = AutoEncoder->EncoderNetwork->GetSnapshotByteNum();
1162   Записывает в EncoderNetworkData значение Learning::SharedMemory::Allocate<1, uint8>({ EncoderByteNum })
1163   Вызывает AutoEncoder->EncoderNetwork->SaveToSnapshot(MakeArrayView<uint8>(EncoderNetworkData.View.GetData(), EncoderNetworkData.View.Num()))
1164   Записывает в AutoEncoder->EncoderSize значение AutoEncoder->EncoderNetwork->GetSnapshotByteNum() / 1000
1166   Объявляет — const int32 DecoderByteNum = AutoEncoder->DecoderNetwork->GetSnapshotByteNum();
1167   Записывает в DecoderNetworkData значение Learning::SharedMemory::Allocate<1, uint8>({ DecoderByteNum })
1168   Вызывает AutoEncoder->DecoderNetwork->SaveToSnapshot(MakeArrayView<uint8>(DecoderNetworkData.View.GetData(), DecoderNetworkData.View.Num()))
1169   Записывает в AutoEncoder->DecoderSize значение AutoEncoder->DecoderNetwork->GetSnapshotByteNum() / 1000
1173   Вызывает AutoEncoder->TrainingSettings->ForceRefresh()
1174   Вызывает ToolkitPtr->TrainingSettingsWidget->ForceRefresh()
1175   Вызывает ToolkitPtr->EditingAssetWidget->ForceRefresh()
1179   Объявляет — const FString EnginePath = FPaths::EngineDir();
1180   Объявляет — const FString SitePackagesPath = Learning::Trainer::GetSitePackagesPath(EnginePath);
1181   Объявляет — const FString IntermediatePath = FPaths::ProjectIntermediateDir() / TEXT("AnimGen");
1182   Объявляет — const FString TaskName = AutoEncoder->GetName();
1183   Объявляет — const FString TrainerType = TEXT("AutoEncoder");
1185   Объявляет — IFileManager& FileManager = IFileManager::Get();
1186   Объявляет — const FString TimeStamp = FDateTime::Now().ToFormattedString(TEXT("%Y-%m-%d_%H-%M-%S"));
1187   Объявляет — const FString ConfigPath = IntermediatePath / TEXT("Configs") / FString::Printf(TEXT("%s_%s_%s.json"), *TaskName, *TrainerType, *TimeStamp);
1189   Объявляет — TSharedRef<FJsonObject> ConfigObject = MakeShared<FJsonObject>();
1190   Вызывает ConfigObject->SetStringField(TEXT("TaskName"), *TaskName)
1191   Вызывает ConfigObject->SetStringField(TEXT("TrainerType"), TrainerType)
1192   Вызывает ConfigObject->SetStringField(TEXT("TimeStamp"), *TimeStamp)
1194   Вызывает ConfigObject->SetStringField(TEXT("EnginePath"), *FileManager.ConvertToAbsolutePathForExternalAppForRead(*EnginePath))
1195   Вызывает ConfigObject->SetStringField(TEXT("SitePackagesPath"), *FileManager.ConvertToAbsolutePathForExternalAppForRead(*SitePackagesPath))
1196   Вызывает ConfigObject->SetStringField(TEXT("IntermediatePath"), *FileManager.ConvertToAbsolutePathForExternalAppForRead(*IntermediatePath))
1198   Вызывает ConfigObject->SetNumberField(TEXT("RangeNum"), TotalRangeNum)
1199   Вызывает ConfigObject->SetNumberField(TEXT("TotalFrameNum"), TotalFrameNum)
1200   Вызывает ConfigObject->SetNumberField(TEXT("PoseVectorSize"), PoseVectorSize)
1201   Вызывает ConfigObject->SetNumberField(TEXT("EncoderByteNum"), EncoderByteNum)
1202   Вызывает ConfigObject->SetNumberField(TEXT("DecoderByteNum"), DecoderByteNum)
1203   Вызывает ConfigObject->SetNumberField(TEXT("DeltaTime"), 1.0f / TrainingDatabase->GetFrameRate().AsDecimal())
1204   Вызывает ConfigObject->SetNumberField(TEXT("EncodingSize"), EncodingSize)
1206   Вызывает ConfigObject->SetNumberField(TEXT("IterationNum"), AutoEncoder->TrainingSettings->NumberOfIterations)
1207   Вызывает ConfigObject->SetNumberField(TEXT("LearningRate"), AutoEncoder->TrainingSettings->LearningRate)
1208   Вызывает ConfigObject->SetNumberField(TEXT("WarmupIterations"), AutoEncoder->TrainingSettings->WarmupIterations)
1209   Вызывает ConfigObject->SetNumberField(TEXT("BatchSize"), AutoEncoder->TrainingSettings->BatchSize)
1210   Вызывает ConfigObject->SetNumberField(TEXT("Seed"), AutoEncoder->TrainingSettings->RandomSeed)
1211   Вызывает ConfigObject->SetStringField(TEXT("Device"), AutoEncoder->TrainingSettings->Device == EAnimGenTrainingDevice::GPU ? TEXT("GPU") : TEXT("CPU"))
1212   Вызывает ConfigObject->SetBoolField(TEXT("EnableTensorboard"), AutoEncoder->TrainingSettings->bEnableTensorboard)
1214   Вызывает ConfigObject->SetStringField(TEXT("ControlGuid"), *TrainProcessControls.GetPlatformGuidString())
1215   Вызывает ConfigObject->SetStringField(TEXT("EncoderGuid"), *EncoderNetworkData.GetPlatformGuidString())
1216   Вызывает ConfigObject->SetStringField(TEXT("DecoderGuid"), *DecoderNetworkData.GetPlatformGuidString())
1218   Вызывает ConfigObject->SetStringField(TEXT("RangeStartsGuid"), *RangeStarts.GetPlatformGuidString())
1219   Вызывает ConfigObject->SetStringField(TEXT("RangeLengthsGuid"), *RangeLengths.GetPlatformGuidString())
1221   Вызывает ConfigObject->SetStringField(TEXT("PoseVectorsGuid"), *PoseVectors.GetPlatformGuidString())
1222   Вызывает ConfigObject->SetStringField(TEXT("PoseVectorWeightsGuid"), *PoseVectorWeights.GetPlatformGuidString())
1224   Объявляет — FString JsonString;
1225   Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&JsonString, 0);
1226   Вызывает FJsonSerializer::Serialize(ConfigObject, JsonWriter, true)
1228   Вызывает FFileHelper::SaveStringToFile(JsonString, *ConfigPath)
1232   Записывает в MaxIterations значение AutoEncoder->TrainingSettings->NumberOfIterations
1233   Записывает в Iteration значение 0
1234   Записывает в StartTrainingTimeIteration значение -1
1238   Объявляет — const FString PythonScriptPath = FPaths::EngineDir() / TEXT("Plugins/Experimental/Animation/AnimGen/Content/Python/train_autoencoder.py");
1239   Объявляет — const FString PythonExecutablePath = Learning::Trainer::GetPythonExecutablePath(FPaths::ProjectIntermediateDir());
1241   Объявляет — const FString CommandLineArguments = FString::Printf(TEXT("\"%s\" \"%s\""), *FileManager.ConvertToAbsolutePathForExternalAppForRead(*PythonScriptPath), *FileManager.ConvertToAbsolutePathForExternalAppForRead(*ConfigPath));
1245   Объявляет — UE::Learning::ESubprocessFlags SubprocessFlags = UE::Learning::ESubprocessFlags::None;
1246   Если (!AutoEncoder->TrainingSettings->bEnableLogging)
1246     Обновляет SubprocessFlags операцией |= с UE::Learning::ESubprocessFlags::NoRedirectOutput
1248   Вызывает check(!TrainProcess.IsRunning())
1249   Вызывает TrainProcess.Launch( FileManager.ConvertToAbsolutePathForExternalAppForRead(*PythonExecutablePath), CommandLineArguments, SubprocessFlags)
1254   Записывает в ProgressNotification значение FSlateNotificationManager::Get().StartProgressNotification( FText::Format(LOCTEXT("AutoEncoderProgressTrainingMessage", "Training {0}"), FText::FromString(AutoEncoder->GetName())), MaxIterations)
1258   Записывает в bTrainingRunning значение true
```

<a id="sym-211191"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::StartTraining::__anoncd20f1251602

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 866 · function

```
UE::AnimGen::Editor::FAutoEncoderTrainingModel::StartTraining::__anoncd20f1251602(int32 RangeIdx)
```

Лямбда AST · строки 866–872

```
865 Захват лямбды — [this, TrainingDatabase, &TrainingFrameRanges, &TrainingDatabaseFrameAttributes, &RangeSequenceIndices, &PoseData]
867 Вызывает TrainingDatabase->GetPoseData( PoseData.Slice(RangeStarts.View[RangeIdx], RangeLengths.View[RangeIdx]), RangeSequenceIndices[RangeIdx], TrainingFrameRanges.FrameRangeSet->GetAllRangeStarts()[RangeIdx], TrainingDatabaseFrameAttributes)
```

<a id="sym-211192"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::StartTraining::__anoncd20f1251702

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 973 · function

```
UE::AnimGen::Editor::FAutoEncoderTrainingModel::StartTraining::__anoncd20f1251702(const int32 Start, const int32 Length)
```

Лямбда AST · строки 973–975

```
972 Захват лямбды — [this, AutoEncoder, &PoseData]
974 Вызывает AutoEncoder->ToPoseVectors(PoseVectors.View.Slice(Start, Length), PoseData.ConstSlice(Start, Length))
```

<a id="sym-211193"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::StartTraining::__anoncd20f1251802

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1000 · function

```
UE::AnimGen::Editor::FAutoEncoderTrainingModel::StartTraining::__anoncd20f1251802(const int32 Start, const int32 Length)
```

Лямбда AST · строки 1000–1007

```
999 Захват лямбды — [this, AutoEncoder]
1001 Вызывает AnimDatabase::Math::ComputeMinMax( AutoEncoder->PoseVectorMin, AutoEncoder->PoseVectorMax, PoseVectors.View, Start, Length)
```

<a id="sym-211194"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::StartTraining::__anoncd20f1251902

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1017 · function

```
UE::AnimGen::Editor::FAutoEncoderTrainingModel::StartTraining::__anoncd20f1251902(const int32 Start, const int32 Length)
```

Лямбда AST · строки 1017–1019

```
1016 Захват лямбды — [this, AutoEncoder]
1018 Вызывает AutoEncoder->NormalizePoseVectors(PoseVectors.View.Slice(Start, Length))
```

<a id="sym-211195"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::StartTraining::__anoncd20f1251a02

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1033 · function

```
UE::AnimGen::Editor::FAutoEncoderTrainingModel::StartTraining::__anoncd20f1251a02(const int32 Start, const int32 Length)
```

Лямбда AST · строки 1033–1047

```
1032 Захват лямбды — [this, &PoseVectorNormalizedMean, &PoseVectorNormalizedStd]
1034 Вызывает AnimDatabase::Math::ComputeMeanStd( PoseVectorNormalizedMean, PoseVectorNormalizedStd, PoseVectors.View, Start, Length)
1041 Цикл — for (int32 DimIdx = 0; DimIdx < Length; DimIdx++)
1043   Записывает в PoseVectorNormalizedStd[Start + DimIdx] значение PoseVectorNormalizedStd[Start + DimIdx] > UE_SMALL_NUMBER ? FMath::Max(PoseVectorNormalizedStd[Start + DimIdx], UE_KINDA_SMALL_NUMBER) : 0.0f
```

<a id="sym-211196"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::StopTraining

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1262 · function

```
void UE::AnimGen::Editor::FAutoEncoderTrainingModel::StopTraining()
```

AST · строки 1262–1285

```
1264 Если (!IsTraining())
1264   Завершает вызов без значения
1266 Записывает в TrainProcessControls.View[TrainControlExit] значение 1
1268 Объявляет — float Timer = 0.0f;
1269 Объявляет — const float SleepDuration = 0.01f;
1270 Объявляет — const float Timeout = 5.0f;
1272 Цикл с условием — while (TrainProcess.Update())
1274   Если (Timer > Timeout)
1276     Вызывает TrainProcess.Terminate()
1277     Выходит из ближайшего цикла или switch — break;
1280   Обновляет Timer операцией += с SleepDuration
1281   Вызывает FPlatformProcess::Sleep(SleepDuration)
1284 Вызывает DoneTraining()
```

<a id="sym-211197"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::DoneTraining

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1287 · function

```
void UE::AnimGen::Editor::FAutoEncoderTrainingModel::DoneTraining()
```

AST · строки 1287–1307

```
1289 Записывает в bTrainingRunning значение false
1290 Вызывает TrainProcess.Terminate()
1291 Если (ProgressNotification.IsValid())
1291   Вызывает FSlateNotificationManager::Get().CancelProgressNotification(ProgressNotification)
1292 Вызывает ProgressNotification.Reset()
1293 Записывает в MaxIterations значение 0
1294 Записывает в Iteration значение 0
1295 Записывает в StartTrainingTimeIteration значение -1
1297 Вызывает Learning::SharedMemory::Deallocate(TrainProcessControls)
1299 Вызывает Learning::SharedMemory::Deallocate(EncoderNetworkData)
1300 Вызывает Learning::SharedMemory::Deallocate(DecoderNetworkData)
1302 Вызывает Learning::SharedMemory::Deallocate(RangeStarts)
1303 Вызывает Learning::SharedMemory::Deallocate(RangeLengths)
1305 Вызывает Learning::SharedMemory::Deallocate(PoseVectors)
1306 Вызывает Learning::SharedMemory::Deallocate(PoseVectorWeights)
```

<a id="sym-211198"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::IsTraining

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1309 · function

```
bool UE::AnimGen::Editor::FAutoEncoderTrainingModel::IsTraining() const
```

AST · строки 1309–1309

```
1309 Возвращает bTrainingRunning
```

<a id="sym-211199"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::GetProgressBarNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1311 · function

```
int32 UE::AnimGen::Editor::FAutoEncoderTrainingModel::GetProgressBarNum() const
```

AST · строки 1311–1311

```
1311 Возвращает 1
```

<a id="sym-211200"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::GetTrainingStatus

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1313 · function

```
ETrainingStatus UE::AnimGen::Editor::FAutoEncoderTrainingModel::GetTrainingStatus(const int32 ProgressBarIdx) const
```

AST · строки 1313–1331

```
1315 Если (IsTraining() && Iteration == 0)
1317   Возвращает ETrainingStatus::Preparing
1319 Иначе
1319   Если (IsTraining() && Iteration > 0)
1321     Возвращает ETrainingStatus::Training
1323   Иначе
1323     Если (!IsTraining() && Toolkit.IsValid() && Toolkit.Pin()->AutoEncoder->IsValid())
1325       Возвращает ETrainingStatus::Done
1327     Иначе
1329       Возвращает ETrainingStatus::NotStarted
```

<a id="sym-211201"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::GetErrorMessage

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1333 · function

```
FText UE::AnimGen::Editor::FAutoEncoderTrainingModel::GetErrorMessage() const
```

AST · строки 1333–1336

```
1335 Возвращает ErrorMessage
```

<a id="sym-211202"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::GetIterationNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1338 · function

```
int32 UE::AnimGen::Editor::FAutoEncoderTrainingModel::GetIterationNum(const int32 ProgressBarIdx) const
```

AST · строки 1338–1341

```
1340 Возвращает Iteration
```

<a id="sym-211203"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::GetMaxIterationNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1343 · function

```
int32 UE::AnimGen::Editor::FAutoEncoderTrainingModel::GetMaxIterationNum(const int32 ProgressBarIdx) const
```

AST · строки 1343–1346

```
1345 Возвращает MaxIterations
```

<a id="sym-211204"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::GetTrainingLoss

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1348 · function

```
float UE::AnimGen::Editor::FAutoEncoderTrainingModel::GetTrainingLoss(const int32 ProgressBarIdx) const
```

AST · строки 1348–1351

```
1350 Возвращает IsTraining() ? ((float)TrainProcessControls.View[TrainControlLoss]) / 100000.0f : 0.0f
```

<a id="sym-211205"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::GetEstimateTimeRemaining

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1353 · function

```
TOptional<FTimespan> UE::AnimGen::Editor::FAutoEncoderTrainingModel::GetEstimateTimeRemaining(const int32 ProgressBarIdx) const
```

AST · строки 1353–1365

```
1355 Если (StartTrainingTimeIteration != -1 && Iteration > StartTrainingTimeIteration + 250)
1357   Объявляет — const FTimespan ElapsedTime = FDateTime::Now() - StartTrainingTime;
1358   Объявляет — const int32 ElapsedIteration = Iteration - StartTrainingTimeIteration;
1359   Объявляет — const int32 RemainingIteration = MaxIterations - Iteration;
1360   Объявляет — const float IterationRatio = (float)RemainingIteration / (float)ElapsedIteration;
1361   Возвращает IterationRatio * ElapsedTime
1364 Возвращает TOptional<FTimespan>()
```

<a id="sym-211206"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingModel::Update

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1367 · function

```
void UE::AnimGen::Editor::FAutoEncoderTrainingModel::Update()
```

AST · строки 1367–1419

```
1369 Если (TSharedPtr<FAutoEncoderToolkit> ToolkitPtr = Toolkit.Pin())
1371   Объявляет — UAnimGenAutoEncoder* AutoEncoder = ToolkitPtr->AutoEncoder;
1373   Если (!bTrainingRunning)
1373     Завершает вызов без значения
1375   Если (TrainProcess.Update())
1377     Записывает в Iteration значение TrainProcessControls.View[TrainControlIteration]
1381     Если (Iteration > 250 && StartTrainingTimeIteration == -1)
1383       Записывает в StartTrainingTimeIteration значение Iteration
1384       Записывает в StartTrainingTime значение FDateTime::Now()
1389     Если (ProgressNotification.IsValid())
1391       Вызывает FSlateNotificationManager::Get().UpdateProgressNotification(ProgressNotification, Iteration + 1)
1396     Если (AutoEncoder->EncoderNetwork && EncoderNetworkData.View.GetData() && TrainProcessControls.View[TrainControlEncoderNetworkUpdate])
1400       Вызывает AutoEncoder->EncoderNetwork->LoadFromSnapshot(EncoderNetworkData.View)
1401       Вызывает AutoEncoder->Modify()
1402       Записывает в TrainProcessControls.View[TrainControlEncoderNetworkUpdate] значение 0
1405     Если (AutoEncoder->DecoderNetwork && DecoderNetworkData.View.GetData() && TrainProcessControls.View[TrainControlDecoderNetworkUpdate])
1409       Вызывает AutoEncoder->DecoderNetwork->LoadFromSnapshot(DecoderNetworkData.View)
1410       Вызывает AutoEncoder->Modify()
1411       Записывает в TrainProcessControls.View[TrainControlDecoderNetworkUpdate] значение 0
1414   Иначе
1416     Вызывает DoneTraining()
```

<a id="sym-211207"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::InitAssetEditor

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1460 · function

```
void UE::AnimGen::Editor::FAutoEncoderToolkit::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UAnimGenAutoEncoder * InAutoEncoder)
```

AST · строки 1460–1580

```
1462 Записывает в AutoEncoder значение InAutoEncoder
1463 Вызывает AutoEncoder->TrainingSettings->LoadDatabaseAsync()
1466 Записывает в PreviewScene значение MakeShared<AnimDatabase::Editor::FPreviewScene>(AnimDatabase::Editor::FPreviewScene::ConstructionValues().ShouldSimulatePhysics(true).ForceUseMovementComponentInNonGameWorld(true))
1468 Вызывает PreviewScene->GetWorld()->GetWorldSettings()->SetIsTemporarilyHiddenInEditor(false)
1471 Записывает в TimelineModel значение MakeShared<AnimDatabase::Editor::FTimelineModel>()
1474 Записывает в TracksModel значение MakeShared<AnimDatabase::Editor::FTimelineTracksModel>()
1477 Записывает в TrainingModel значение MakeShared<FAutoEncoderTrainingModel>(StaticCastWeakPtr<FAutoEncoderToolkit>(AsWeak()))
1480 Записывает в ViewportWidget значение SNew(SAutoEncoderViewport, StaticCastSharedRef<FAutoEncoderToolkit>(AsShared()), PreviewScene.ToSharedRef(), FAutoEncoderMode::EditorModeId)
1481 Записывает в TimelineWidget значение SNew(AnimDatabase::Editor::STimeline, TimelineModel.ToWeakPtr(), TracksModel)
1483 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
1485 Объявляет — FDetailsViewArgs Args;
1486 Записывает в Args.bHideSelectionTip значение true
1488 Записывает в EditingAssetWidget значение PropertyModule.CreateDetailView(Args)
1489 Вызывает EditingAssetWidget->SetObject(InAutoEncoder)
1491 Записывает в ViewportSettingsWidget значение PropertyModule.CreateDetailView(Args)
1492 Вызывает ViewportSettingsWidget->SetObject(InAutoEncoder->ViewportSettings)
1494 Объявляет — FDetailsViewArgs TrainingSettingsArgs;
1495 Записывает в TrainingSettingsArgs.bHideSelectionTip значение true
1496 Записывает в TrainingSettingsArgs.bAllowSearch значение false
1498 Объявляет — FAdvancedPreviewSceneModule& AdvancedPreviewSceneModule = FModuleManager::LoadModuleChecked<FAdvancedPreviewSceneModule>("AdvancedPreviewScene");
1499 Записывает в PreviewSettingsWidget значение AdvancedPreviewSceneModule.CreateAdvancedPreviewSceneSettingsWidget(PreviewScene.ToSharedRef())
1501 Записывает в TrainingSettingsWidget значение PropertyModule.CreateDetailView(TrainingSettingsArgs)
1502 Вызывает TrainingSettingsWidget->SetObject(InAutoEncoder->TrainingSettings)
1504 Записывает в TrainingWidget значение SNew(STraining, TrainingModel.ToWeakPtr())
1507 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_AnimGenEditorAutoEncoder_Layout_v0.07") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical)->SetSizeCoefficient(0.2f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->AddTab(AutoEncoderTabTrainingSettings, ETabState::OpenedTab) ->SetForegroundTab(AutoEncoderTabTrainingSettings) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(AutoEncoderTabTraining, ETabState::OpenedTab) ->SetForegroundTab(AutoEncoderTabTraining) ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical)->SetSizeCoefficient(0.6f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.9f) ->AddTab(AutoEncoderTabViewport, ETabState::OpenedTab)->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.1f) ->AddTab(AutoEncoderTabTimeline, ETabState::OpenedTab)->SetHideTabWell(true) ) ) ->Split( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical)->SetSizeCoefficient(0.2f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(AutoEncoderTabAssetDetails, ETabState::OpenedTab) ->AddTab(AutoEncoderTabPreviewSettings, ETabState::OpenedTab) ->SetForegroundTab(AutoEncoderTabAssetDetails) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(AutoEncoderTabViewportSettings, ETabState::OpenedTab) ->SetForegroundTab(AutoEncoderTabViewportSettings) ) ) ) );
1569 Объявляет — const bool bCreateDefaultStandaloneMenuParam = true;
1570 Объявляет — const bool bCreateDefaultToolbarParam = true;
1571 Объявляет — const bool bIsToolbarFocusableParam = false;
1572 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, TEXT("AnimGenEditorAutoEncoderApp"), StandaloneDefaultLayout, bCreateDefaultStandaloneMenuParam, bCreateDefaultToolbarParam, InAutoEncoder, bIsToolbarFocusableParam)
```

<a id="sym-211208"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::RegisterTabSpawners

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1582 · function

```
void UE::AnimGen::Editor::FAutoEncoderToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 1582–1630

```
1584 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_AnimGenEditorAutoEncoder", "Animation Generation Auto Encoder Editor"))
1585 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
1587 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
1589 Вызывает InTabManager->RegisterTabSpawner(AutoEncoderTabViewport, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&){ return SNew(SDockTab).Label(LOCTEXT("ViewportTab_Title", "Viewport"))[ ViewportWidget.ToSharedRef() ]; })) .SetDisplayName(LOCTEXT("ViewportTab", "Viewport")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x"))
1595 Вызывает InTabManager->RegisterTabSpawner(AutoEncoderTabAssetDetails, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { return SNew(SDockTab).Label(LOCTEXT("AssetDetailsTab_Title", "Asset Details"))[EditingAssetWidget.ToSharedRef()]; })) .SetDisplayName(LOCTEXT("AssetDetailsTab", "Asset Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
1601 Вызывает InTabManager->RegisterTabSpawner(AutoEncoderTabViewportSettings, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { return SNew(SDockTab).Label(LOCTEXT("ViewportSettingsTab_Title", "Viewport Settings"))[ViewportSettingsWidget.ToSharedRef()]; })) .SetDisplayName(LOCTEXT("ViewportSettingsTab", "Viewport Settings")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
1607 Вызывает InTabManager->RegisterTabSpawner(AutoEncoderTabPreviewSettings, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { return SNew(SDockTab).Label(LOCTEXT("PreviewSettingsTab_Title", "Preview Settings"))[PreviewSettingsWidget.ToSharedRef()]; })) .SetDisplayName(LOCTEXT("PreviewSettingsTab", "Preview Settings")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
1613 Вызывает InTabManager->RegisterTabSpawner(AutoEncoderTabTimeline, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { return SNew(SDockTab).Label(LOCTEXT("TimelineTab_Title", "Timeline"))[TimelineWidget.ToSharedRef()]; })) .SetDisplayName(LOCTEXT("TimelineTab", "Timeline")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
1619 Вызывает InTabManager->RegisterTabSpawner(AutoEncoderTabTrainingSettings, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { return SNew(SDockTab).Label(LOCTEXT("TrainingSettingsTab_Title", "Training Settings"))[TrainingSettingsWidget.ToSharedRef()]; })) .SetDisplayName(LOCTEXT("TrainingSettingsTab", "Training Settings")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
1625 Вызывает InTabManager->RegisterTabSpawner(AutoEncoderTabTraining, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { return SNew(SDockTab).Label(LOCTEXT("TrainingTab_Title", "Training"))[TrainingWidget.ToSharedRef()]; })) .SetDisplayName(LOCTEXT("TrainingTab", "Training")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.StatsViewer"))
```

<a id="sym-211209"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::RegisterTabSpawners::__anoncd20f1251b02

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1589 · function

```
UE::AnimGen::Editor::FAutoEncoderToolkit::RegisterTabSpawners::__anoncd20f1251b02(const FSpawnTabArgs&)
```

Лямбда AST · строки 1589–1590

```
1589 Захват лямбды — [this]
1590 Возвращает SNew(SDockTab).Label(LOCTEXT("ViewportTab_Title", "Viewport"))[ ViewportWidget.ToSharedRef() ]
```

<a id="sym-211210"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::RegisterTabSpawners::__anoncd20f1251c02

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1595 · function

```
UE::AnimGen::Editor::FAutoEncoderToolkit::RegisterTabSpawners::__anoncd20f1251c02(const FSpawnTabArgs&)
```

Лямбда AST · строки 1595–1596

```
1595 Захват лямбды — [this]
1596 Возвращает SNew(SDockTab).Label(LOCTEXT("AssetDetailsTab_Title", "Asset Details"))[EditingAssetWidget.ToSharedRef()]
```

<a id="sym-211211"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::RegisterTabSpawners::__anoncd20f1251d02

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1601 · function

```
UE::AnimGen::Editor::FAutoEncoderToolkit::RegisterTabSpawners::__anoncd20f1251d02(const FSpawnTabArgs&)
```

Лямбда AST · строки 1601–1602

```
1601 Захват лямбды — [this]
1602 Возвращает SNew(SDockTab).Label(LOCTEXT("ViewportSettingsTab_Title", "Viewport Settings"))[ViewportSettingsWidget.ToSharedRef()]
```

<a id="sym-211212"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::RegisterTabSpawners::__anoncd20f1251e02

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1607 · function

```
UE::AnimGen::Editor::FAutoEncoderToolkit::RegisterTabSpawners::__anoncd20f1251e02(const FSpawnTabArgs&)
```

Лямбда AST · строки 1607–1608

```
1607 Захват лямбды — [this]
1608 Возвращает SNew(SDockTab).Label(LOCTEXT("PreviewSettingsTab_Title", "Preview Settings"))[PreviewSettingsWidget.ToSharedRef()]
```

<a id="sym-211213"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::RegisterTabSpawners::__anoncd20f1251f02

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1613 · function

```
UE::AnimGen::Editor::FAutoEncoderToolkit::RegisterTabSpawners::__anoncd20f1251f02(const FSpawnTabArgs&)
```

Лямбда AST · строки 1613–1614

```
1613 Захват лямбды — [this]
1614 Возвращает SNew(SDockTab).Label(LOCTEXT("TimelineTab_Title", "Timeline"))[TimelineWidget.ToSharedRef()]
```

<a id="sym-211214"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::RegisterTabSpawners::__anoncd20f1252002

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1619 · function

```
UE::AnimGen::Editor::FAutoEncoderToolkit::RegisterTabSpawners::__anoncd20f1252002(const FSpawnTabArgs&)
```

Лямбда AST · строки 1619–1620

```
1619 Захват лямбды — [this]
1620 Возвращает SNew(SDockTab).Label(LOCTEXT("TrainingSettingsTab_Title", "Training Settings"))[TrainingSettingsWidget.ToSharedRef()]
```

<a id="sym-211215"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::RegisterTabSpawners::__anoncd20f1252102

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1625 · function

```
UE::AnimGen::Editor::FAutoEncoderToolkit::RegisterTabSpawners::__anoncd20f1252102(const FSpawnTabArgs&)
```

Лямбда AST · строки 1625–1626

```
1625 Захват лямбды — [this]
1626 Возвращает SNew(SDockTab).Label(LOCTEXT("TrainingTab_Title", "Training"))[TrainingWidget.ToSharedRef()]
```

<a id="sym-211216"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::UnregisterTabSpawners

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1632 · function

```
void UE::AnimGen::Editor::FAutoEncoderToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 1632–1643

```
1634 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
1636 Вызывает InTabManager->UnregisterTabSpawner(AutoEncoderTabViewport)
1637 Вызывает InTabManager->UnregisterTabSpawner(AutoEncoderTabAssetDetails)
1638 Вызывает InTabManager->UnregisterTabSpawner(AutoEncoderTabViewportSettings)
1639 Вызывает InTabManager->UnregisterTabSpawner(AutoEncoderTabPreviewSettings)
1640 Вызывает InTabManager->UnregisterTabSpawner(AutoEncoderTabTimeline)
1641 Вызывает InTabManager->UnregisterTabSpawner(AutoEncoderTabTrainingSettings)
1642 Вызывает InTabManager->UnregisterTabSpawner(AutoEncoderTabTraining)
```

<a id="sym-211217"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::GetToolkitFName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1645 · function

```
FName UE::AnimGen::Editor::FAutoEncoderToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "AnimGenEditorAutoEncoder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1645–1648

```
1647 Возвращает FName("AnimGenEditorAutoEncoder")
```

<a id="sym-211218"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::GetBaseToolkitName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1650 · function

```
FText UE::AnimGen::Editor::FAutoEncoderToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AnimGenEditorAutoEncoderAppLabel", "AnimGen Auto-Encoder Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1650–1653

```
1652 Возвращает LOCTEXT("AnimGenEditorAutoEncoderAppLabel", "AnimGen Auto-Encoder Editor")
```

<a id="sym-211219"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::GetToolkitName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1655 · function

```
FText UE::AnimGen::Editor::FAutoEncoderToolkit::GetToolkitName() const
```

AST · строки 1655–1660

```
1657 Объявляет — FFormatNamedArguments Args;
1658 Вызывает Args.Add(TEXT("AssetName"), FText::FromString(AutoEncoder->GetName()))
1659 Возвращает FText::Format(LOCTEXT("AnimGenEditorAutoEncoderToolkitName", "{AssetName}"), Args)
```

<a id="sym-211220"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1662 · function

```
FLinearColor UE::AnimGen::Editor::FAutoEncoderToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 1662–1665

```
1664 Возвращает FLinearColor::White
```

<a id="sym-211221"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1667 · function

```
FString UE::AnimGen::Editor::FAutoEncoderToolkit::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "AnimGenEditorAutoEncoder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1667–1670

```
1669 Возвращает TEXT("AnimGenEditorAutoEncoder")
```

<a id="sym-211222"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::ReconstructTimelineWidget

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1672 · function

```
void UE::AnimGen::Editor::FAutoEncoderToolkit::ReconstructTimelineWidget()
```

AST · строки 1672–1682

```
1675 Записывает в TimelineWidget значение SNew(AnimDatabase::Editor::STimeline, TimelineModel.ToWeakPtr(), TracksModel)
1678 Если (TSharedPtr<SDockTab> Tab = TabManager->FindExistingLiveTab(AutoEncoderTabTimeline))
1680   Вызывает Tab->SetContent(TimelineWidget.ToSharedRef())
```

<a id="sym-211223"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::Tick

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1684 · function

```
void UE::AnimGen::Editor::FAutoEncoderToolkit::Tick(float DeltaTime)
```

Передаёт управление TrainingModel->Update без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1684–1687

```
1686 Вызывает TrainingModel->Update()
```

<a id="sym-211224"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::GetStatId

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorAutoEncoderToolkit.cpp, строка 1689 · function

```
TStatId UE::AnimGen::Editor::FAutoEncoderToolkit::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAnimGenEditorToolkit, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 1689–1692

```
1691 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAnimGenEditorToolkit, STATGROUP_Tickables)
```

<a id="sym-211225"></a>

## UE::AnimGen::Editor::Controller::Private::GetRangeOffset

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerMode.cpp, строка 42 · function

```
FVector UE::AnimGen::Editor::Controller::Private::GetRangeOffset(const int32 CharacterIdx,const int32 CharacterNum,const float Spacing,const bool bOffsetRanges,const bool bOffsetRangesInGrid)
```

AST · строки 42–60

```
49 Объявляет — const int32 GridRows = FMath::CeilToInt(FMath::Sqrt((float)CharacterNum));
51 Возвращает bOffsetRanges ? bOffsetRangesInGrid ? FVector( Spacing * (CharacterIdx % GridRows) - 0.5f * Spacing * (GridRows - 1), Spacing * (CharacterIdx / GridRows) - 0.5f * Spacing * (GridRows - 1), 0.0f) : FVector( Spacing * CharacterIdx - 0.5f * Spacing * (CharacterNum - 1), 0.0f, 0.0f) : FVector::ZeroVector
```

<a id="sym-211226"></a>

## UE::AnimGen::Editor::Controller::Private::AdjustTransformRootTransform

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerMode.cpp, строка 62 · function

```
void UE::AnimGen::Editor::Controller::Private::AdjustTransformRootTransform(FVector & InOutLocation,FQuat4f & InOutRotation,FVector3f & InOutLinearVelocity,FVector3f & InOutAngularVelocity,const FVector Offset,const FTransform RelativeTransform,const bool bDisableRootTranslation,const bool bDisableRootRotation)
```

AST · строки 62–97

```
72 Объявляет — const FTransform RootOffsetTransform = FTransform(FQuat::Identity, Offset, FVector::OneVector);
73 Объявляет — const FTransform RootAdjustmenTransform = RelativeTransform.Inverse() * RootOffsetTransform;
75 Если (bDisableRootTranslation && bDisableRootRotation)
77   Объявляет — const FQuat4f RootRotationOffset = InOutRotation;
78   Записывает в InOutLocation значение RootOffsetTransform.GetLocation()
79   Записывает в InOutRotation значение FQuat4f::Identity
80   Записывает в InOutLinearVelocity значение RootRotationOffset.UnrotateVector(InOutLinearVelocity)
81   Записывает в InOutAngularVelocity значение RootRotationOffset.UnrotateVector(InOutAngularVelocity)
83 Иначе
83   Если (bDisableRootTranslation)
85     Записывает в InOutLocation значение RootOffsetTransform.GetLocation()
86     Записывает в InOutRotation значение ((FQuat4f)RootAdjustmenTransform.GetRotation()) * InOutRotation
87     Записывает в InOutLinearVelocity значение (FVector3f)RootAdjustmenTransform.TransformVectorNoScale((FVector)InOutLinearVelocity)
88     Записывает в InOutAngularVelocity значение (FVector3f)RootAdjustmenTransform.TransformVectorNoScale((FVector)InOutAngularVelocity)
90   Иначе
92     Записывает в InOutLocation значение RootAdjustmenTransform.TransformPosition(InOutLocation)
93     Записывает в InOutRotation значение ((FQuat4f)RootAdjustmenTransform.GetRotation()) * InOutRotation
94     Записывает в InOutLinearVelocity значение (FVector3f)RootAdjustmenTransform.TransformVectorNoScale((FVector)InOutLinearVelocity)
95     Записывает в InOutAngularVelocity значение (FVector3f)RootAdjustmenTransform.TransformVectorNoScale((FVector)InOutAngularVelocity)
```

<a id="sym-211227"></a>

## UE::AnimGen::Editor::Controller::Private::FindControlSetsTotalRange

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerMode.cpp, строка 99 · function

```
bool UE::AnimGen::Editor::Controller::Private::FindControlSetsTotalRange(int32 & OutControlSetIdx,int32 & OutRangeEntry,int32 & OutRangeRange,const TArrayView<const FAnimGenControlSet> ControlSets,const int32 TotalRangeIdx)
```

AST · строки 99–120

```
101 Объявляет — const int32 ControlSetNum = ControlSets.Num();
102 Объявляет — int32 ControlSetRangeOffset = 0;
103 Цикл — for (int32 ControlSetIdx = 0; ControlSetIdx < ControlSetNum; ControlSetIdx++)
105   Объявляет — const int32 ControlSetRangeNum = ControlSets[ControlSetIdx].Data->FrameRangeSet.GetTotalRangeNum();
107   Если (TotalRangeIdx >= ControlSetRangeOffset && TotalRangeIdx < ControlSetRangeOffset + ControlSetRangeNum)
109     Записывает в OutControlSetIdx значение ControlSetIdx
110     Возвращает ControlSets[ControlSetIdx].Data->FrameRangeSet.FindTotalRange(OutRangeEntry, OutRangeRange, TotalRangeIdx - ControlSetRangeOffset)
113   Обновляет ControlSetRangeOffset операцией += с ControlSetRangeNum
116 Записывает в OutControlSetIdx значение INDEX_NONE
117 Записывает в OutRangeEntry значение INDEX_NONE
118 Записывает в OutRangeRange значение INDEX_NONE
119 Возвращает false
```

<a id="sym-211228"></a>

## UE::AnimGen::Editor::Controller::Private::UpdateControlObjectTreeElement

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerMode.cpp, строка 122 · function

```
bool UE::AnimGen::Editor::Controller::Private::UpdateControlObjectTreeElement(TSharedPtr<FControlObjectTreeElement> TreeElement,const Learning::Observation::FObject & ControlObject,const Learning::Observation::FObjectElement & ControlObjectElement)
```

AST · строки 122–420

```
127 Если (!ControlObject.IsValid(ControlObjectElement))
129   Объявляет — const bool bHasChildren = !TreeElement->Children.IsEmpty();
130   Записывает в TreeElement->Type значение EControlObjectTreeElementType::Invalid
131   Вызывает TreeElement->Children.Empty()
132   Записывает в TreeElement->Name значение NAME_None
133   Записывает в TreeElement->Tag значение NAME_None
134   Вызывает TreeElement->ContinuousValues.Empty()
135   Вызывает TreeElement->DiscreteValues.Empty()
136   Вызывает TreeElement->NamedValues.Empty()
137   Возвращает bHasChildren
140 Записывает в TreeElement->Tag значение ControlObject.GetTag(ControlObjectElement)
142 Выбор ветви — switch (ControlObject.GetType(ControlObjectElement))
144   Ветка Learning::Observation::EType::Null
146     Объявляет — const bool bHasChildren = !TreeElement->Children.IsEmpty();
147     Записывает в TreeElement->Type значение EControlObjectTreeElementType::Null
148     Вызывает TreeElement->Children.Empty()
149     Записывает в TreeElement->Name значение NAME_None
150     Вызывает TreeElement->ContinuousValues.Empty()
151     Вызывает TreeElement->DiscreteValues.Empty()
152     Вызывает TreeElement->NamedValues.Empty()
153     Возвращает bHasChildren
156   Ветка Learning::Observation::EType::Continuous
158     Объявляет — const bool bHasChildren = !TreeElement->Children.IsEmpty();
159     Записывает в TreeElement->Type значение EControlObjectTreeElementType::Continuous
160     Вызывает TreeElement->Children.Empty()
161     Записывает в TreeElement->Name значение NAME_None
162     Записывает в TreeElement->ContinuousValues значение ControlObject.GetContinuous(ControlObjectElement).Values
163     Вызывает TreeElement->DiscreteValues.Empty()
164     Вызывает TreeElement->NamedValues.Empty()
165     Возвращает bHasChildren
168   Ветка Learning::Observation::EType::DiscreteExclusive
170     Объявляет — const bool bHasChildren = !TreeElement->Children.IsEmpty();
171     Записывает в TreeElement->Type значение EControlObjectTreeElementType::DiscreteExclusive
172     Вызывает TreeElement->Children.Empty()
173     Записывает в TreeElement->Name значение NAME_None
174     Вызывает TreeElement->ContinuousValues.Empty()
175     Вызывает TreeElement->NamedValues.Empty()
176     Вызывает TreeElement->DiscreteValues.Empty(1)
177     Вызывает TreeElement->DiscreteValues.Add(ControlObject.GetDiscreteExclusive(ControlObjectElement).DiscreteIndex)
178     Возвращает bHasChildren
181   Ветка Learning::Observation::EType::DiscreteInclusive
183     Объявляет — const bool bHasChildren = !TreeElement->Children.IsEmpty();
184     Записывает в TreeElement->Type значение EControlObjectTreeElementType::DiscreteInclusive
185     Вызывает TreeElement->Children.Empty()
186     Записывает в TreeElement->Name значение NAME_None
187     Вызывает TreeElement->ContinuousValues.Empty()
188     Записывает в TreeElement->DiscreteValues значение ControlObject.GetDiscreteInclusive(ControlObjectElement).DiscreteIndices
189     Вызывает TreeElement->NamedValues.Empty()
190     Возвращает bHasChildren
193   Ветка Learning::Observation::EType::NamedDiscreteExclusive
195     Объявляет — const bool bHasChildren = !TreeElement->Children.IsEmpty();
196     Записывает в TreeElement->Type значение EControlObjectTreeElementType::NamedDiscreteExclusive
197     Вызывает TreeElement->Children.Empty()
198     Записывает в TreeElement->Name значение NAME_None
199     Вызывает TreeElement->ContinuousValues.Empty()
200     Вызывает TreeElement->DiscreteValues.Empty()
201     Вызывает TreeElement->NamedValues.Empty(1)
202     Вызывает TreeElement->NamedValues.Add(ControlObject.GetNamedDiscreteExclusive(ControlObjectElement).ElementName)
203     Возвращает bHasChildren
206   Ветка Learning::Observation::EType::NamedDiscreteInclusive
208     Объявляет — const bool bHasChildren = !TreeElement->Children.IsEmpty();
209     Записывает в TreeElement->Type значение EControlObjectTreeElementType::NamedDiscreteInclusive
210     Вызывает TreeElement->Children.Empty()
211     Записывает в TreeElement->Name значение NAME_None
212     Вызывает TreeElement->ContinuousValues.Empty()
213     Вызывает TreeElement->DiscreteValues.Empty()
214     Записывает в TreeElement->NamedValues значение ControlObject.GetNamedDiscreteInclusive(ControlObjectElement).ElementNames
215     Возвращает bHasChildren
218   Ветка Learning::Observation::EType::And
220     Записывает в TreeElement->Type значение EControlObjectTreeElementType::And
221     Записывает в TreeElement->Name значение NAME_None
222     Вызывает TreeElement->ContinuousValues.Empty()
223     Вызывает TreeElement->DiscreteValues.Empty()
224     Вызывает TreeElement->NamedValues.Empty()
226     Объявляет — const TArrayView<const Learning::Observation::FObjectElement> SubElements = ControlObject.GetAnd(ControlObjectElement).Elements;
227     Объявляет — const TArrayView<const FName> SubElementNames = ControlObject.GetAnd(ControlObjectElement).ElementNames;
228     Объявляет — const int32 SubElementNum = SubElements.Num();
230     Объявляет — bool bRefresh = TreeElement->Children.Num() != SubElements.Num();
231     Вызывает TreeElement->Children.SetNum(SubElements.Num())
233     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < SubElementNum; SubElementIdx++)
235       Если (!TreeElement->Children[SubElementIdx].IsValid())
237         Записывает в TreeElement->Children[SubElementIdx] значение MakeShared<FControlObjectTreeElement>()
238         Записывает в bRefresh значение true
241       Обновляет bRefresh операцией |= с UpdateControlObjectTreeElement(TreeElement->Children[SubElementIdx], ControlObject, SubElements[SubElementIdx])
242       Записывает в TreeElement->Children[SubElementIdx]->Name значение SubElementNames[SubElementIdx]
245     Возвращает bRefresh
248   Ветка Learning::Observation::EType::OrExclusive
250     Записывает в TreeElement->Type значение EControlObjectTreeElementType::OrExclusive
251     Записывает в TreeElement->Name значение NAME_None
252     Вызывает TreeElement->ContinuousValues.Empty()
253     Вызывает TreeElement->DiscreteValues.Empty()
254     Вызывает TreeElement->NamedValues.Empty()
256     Объявляет — const Learning::Observation::FObjectElement SubElement = ControlObject.GetOrExclusive(ControlObjectElement).Element;
257     Объявляет — const FName SubElementName = ControlObject.GetOrExclusive(ControlObjectElement).ElementName;
259     Объявляет — bool bRefresh = TreeElement->Children.Num() != 1;
260     Вызывает TreeElement->Children.SetNum(1)
262     Если (!TreeElement->Children[0].IsValid())
264       Записывает в TreeElement->Children[0] значение MakeShared<FControlObjectTreeElement>()
265       Записывает в bRefresh значение true
268     Обновляет bRefresh операцией |= с UpdateControlObjectTreeElement(TreeElement->Children[0], ControlObject, SubElement)
269     Записывает в TreeElement->Children[0]->Name значение SubElementName
271     Возвращает bRefresh
274   Ветка Learning::Observation::EType::OrInclusive
276     Записывает в TreeElement->Type значение EControlObjectTreeElementType::OrInclusive
277     Записывает в TreeElement->Name значение NAME_None
278     Вызывает TreeElement->ContinuousValues.Empty()
279     Вызывает TreeElement->DiscreteValues.Empty()
280     Вызывает TreeElement->NamedValues.Empty()
282     Объявляет — const TArrayView<const Learning::Observation::FObjectElement> SubElements = ControlObject.GetOrInclusive(ControlObjectElement).Elements;
283     Объявляет — const TArrayView<const FName> SubElementNames = ControlObject.GetOrInclusive(ControlObjectElement).ElementNames;
284     Объявляет — const int32 SubElementNum = SubElements.Num();
286     Объявляет — bool bRefresh = TreeElement->Children.Num() != SubElements.Num();
287     Вызывает TreeElement->Children.SetNum(SubElements.Num())
289     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < SubElementNum; SubElementIdx++)
291       Если (!TreeElement->Children[SubElementIdx].IsValid())
293         Записывает в TreeElement->Children[SubElementIdx] значение MakeShared<FControlObjectTreeElement>()
294         Записывает в bRefresh значение true
297       Обновляет bRefresh операцией |= с UpdateControlObjectTreeElement(TreeElement->Children[SubElementIdx], ControlObject, SubElements[SubElementIdx])
298       Записывает в TreeElement->Children[SubElementIdx]->Name значение SubElementNames[SubElementIdx]
301     Возвращает bRefresh
304   Ветка Learning::Observation::EType::Array
306     Записывает в TreeElement->Type значение EControlObjectTreeElementType::Array
307     Записывает в TreeElement->Name значение NAME_None
308     Вызывает TreeElement->ContinuousValues.Empty()
309     Вызывает TreeElement->DiscreteValues.Empty()
310     Вызывает TreeElement->NamedValues.Empty()
312     Объявляет — const TArrayView<const Learning::Observation::FObjectElement> SubElements = ControlObject.GetArray(ControlObjectElement).Elements;
313     Объявляет — const int32 SubElementNum = SubElements.Num();
315     Объявляет — bool bRefresh = TreeElement->Children.Num() != SubElements.Num();
316     Вызывает TreeElement->Children.SetNum(SubElements.Num())
318     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < SubElementNum; SubElementIdx++)
320       Если (!TreeElement->Children[SubElementIdx].IsValid())
322         Записывает в TreeElement->Children[SubElementIdx] значение MakeShared<FControlObjectTreeElement>()
323         Записывает в bRefresh значение true
326       Обновляет bRefresh операцией |= с UpdateControlObjectTreeElement(TreeElement->Children[SubElementIdx], ControlObject, SubElements[SubElementIdx])
329     Возвращает bRefresh
332   Ветка Learning::Observation::EType::Set
334     Записывает в TreeElement->Type значение EControlObjectTreeElementType::Set
335     Записывает в TreeElement->Name значение NAME_None
336     Вызывает TreeElement->ContinuousValues.Empty()
337     Вызывает TreeElement->DiscreteValues.Empty()
338     Вызывает TreeElement->NamedValues.Empty()
340     Объявляет — const TArrayView<const Learning::Observation::FObjectElement> SubElements = ControlObject.GetSet(ControlObjectElement).Elements;
341     Объявляет — const int32 SubElementNum = SubElements.Num();
343     Объявляет — bool bRefresh = TreeElement->Children.Num() != SubElements.Num();
344     Вызывает TreeElement->Children.SetNum(SubElements.Num())
346     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < SubElementNum; SubElementIdx++)
348       Если (!TreeElement->Children[SubElementIdx].IsValid())
350         Записывает в TreeElement->Children[SubElementIdx] значение MakeShared<FControlObjectTreeElement>()
351         Записывает в bRefresh значение true
354       Обновляет bRefresh операцией |= с UpdateControlObjectTreeElement(TreeElement->Children[SubElementIdx], ControlObject, SubElements[SubElementIdx])
357     Возвращает bRefresh
360   Ветка Learning::Observation::EType::Encoding
362     Записывает в TreeElement->Type значение EControlObjectTreeElementType::Encoding
363     Записывает в TreeElement->Name значение NAME_None
364     Вызывает TreeElement->ContinuousValues.Empty()
365     Вызывает TreeElement->DiscreteValues.Empty()
366     Вызывает TreeElement->NamedValues.Empty()
368     Объявляет — const Learning::Observation::FObjectElement SubElement = ControlObject.GetEncoding(ControlObjectElement).Element;
370     Объявляет — bool bRefresh = TreeElement->Children.Num() != 1;
371     Вызывает TreeElement->Children.SetNum(1)
373     Если (!TreeElement->Children[0].IsValid())
375       Записывает в TreeElement->Children[0] значение MakeShared<FControlObjectTreeElement>()
376       Записывает в bRefresh значение true
379     Обновляет bRefresh операцией |= с UpdateControlObjectTreeElement(TreeElement->Children[0], ControlObject, SubElement)
381     Возвращает bRefresh
384   Ветка Learning::Observation::EType::Sparse
386     Объявляет — const bool bHasChildren = !TreeElement->Children.IsEmpty();
387     Записывает в TreeElement->Type значение EControlObjectTreeElementType::Sparse
388     Вызывает TreeElement->Children.Empty()
389     Записывает в TreeElement->Name значение NAME_None
390     Записывает в TreeElement->ContinuousValues значение ControlObject.GetSparse(ControlObjectElement).Values
391     Записывает в TreeElement->DiscreteValues значение ControlObject.GetSparse(ControlObjectElement).DiscreteIndices
392     Вызывает TreeElement->NamedValues.Empty()
393     Возвращает bHasChildren
396   Ветка Learning::Observation::EType::NamedSparse
398     Объявляет — const bool bHasChildren = !TreeElement->Children.IsEmpty();
399     Записывает в TreeElement->Type значение EControlObjectTreeElementType::NamedSparse
400     Вызывает TreeElement->Children.Empty()
401     Записывает в TreeElement->Name значение NAME_None
402     Записывает в TreeElement->ContinuousValues значение ControlObject.GetNamedSparse(ControlObjectElement).Values
403     Вызывает TreeElement->DiscreteValues.Empty()
404     Записывает в TreeElement->NamedValues значение ControlObject.GetNamedSparse(ControlObjectElement).ElementNames
405     Возвращает bHasChildren
408   Ветка default
410     Объявляет — const bool bHasChildren = !TreeElement->Children.IsEmpty();
411     Записывает в TreeElement->Type значение EControlObjectTreeElementType::Invalid
412     Вызывает TreeElement->Children.Empty()
413     Записывает в TreeElement->Name значение NAME_None
414     Вызывает TreeElement->ContinuousValues.Empty()
415     Вызывает TreeElement->DiscreteValues.Empty()
416     Вызывает TreeElement->NamedValues.Empty()
417     Возвращает bHasChildren
```

<a id="sym-211229"></a>

## UE::AnimGen::Editor::FControllerMode::FControllerMode

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerMode.cpp, строка 425 · prototype

```
UE::AnimGen::Editor::FControllerMode::FControllerMode()
```

Явное объявление · строки 425–425

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-211230"></a>

## UE::AnimGen::Editor::FControllerMode::~FControllerMode

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerMode.cpp, строка 426 · prototype

```
UE::AnimGen::Editor::FControllerMode::~FControllerMode()
```

Явное объявление · строки 426–426

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-211231"></a>

## UE::AnimGen::Editor::FControllerMode::Tick

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerMode.cpp, строка 428 · function

```
void UE::AnimGen::Editor::FControllerMode::Tick(FEditorViewportClient * EditorViewportClient,float DeltaTime)
```

AST с фрагментами · строки 428–822

```
430 Вызывает FEdMode::Tick(EditorViewportClient, DeltaTime)
432 Объявляет — AnimDatabase::Editor::FViewportClient* ViewportClient = static_cast<AnimDatabase::Editor::FViewportClient*>(EditorViewportClient);
433 Вызывает check(ViewportClient)
434 Вызывает ViewportClient->ClearWarningMessage()
436 Объявляет — TSharedPtr<FControllerToolkit> EditorToolKit = StaticCastSharedPtr<FControllerToolkit>(ViewportClient->GetAssetEditorToolkit().Pin());
437 Если (!EditorToolKit.IsValid())
437   Завершает вызов без значения
439 Записывает в WeakToolkit значение EditorToolKit.ToWeakPtr()
441 Объявляет — TSharedPtr<UE::AnimDatabase::Editor::FPreviewScene> PreviewScene = ViewportClient->GetPreviewScene().Pin();
442 Если (!PreviewScene.IsValid())
442   Завершает вызов без значения
446 Объявляет — UAnimGenController* Controller = EditorToolKit->Controller;
447 Вызывает check(Controller)
451 Записывает в Controller->TrainingSettings->RangeIndentifierColorSeed значение Controller->ViewportSettings->RangeIdentifierColorSeed
452 Объявляет — const bool bTrainingSettingsUpdated = Controller->TrainingSettings->Update();
454 Если (bTrainingSettingsUpdated)
456   Вызывает ActiveRanges.Reset()
457   Вызывает EditorToolKit->TrainingSettingsWidget->ForceRefresh()
462 Объявляет — UAnimDatabase* TrainingDatabase = Controller->TrainingSettings->Database.Get();
463 Если (!TrainingDatabase)
465   Вызывает ViewportClient->SetWarningMessage( Controller->TrainingSettings->Database.IsNull() ? LOCTEXT("NoQuery", "Warning: No Training Database Provided.") : LOCTEXT("LoadingDatabase", "Loading Training Database..."))
469   Вызывает ActiveRanges.Reset()
470   Завершает вызов без значения
475 Объявляет — UAnimGenAutoEncoder* TrainingAutoEncoder = Controller->TrainingSettings->AutoEncoder.Get();
476 Если (!TrainingAutoEncoder)
478   Вызывает ViewportClient->SetWarningMessage( LOCTEXT("LoadingAutoEncoder", "Loading Training AutoEncoder..."))
480   Вызывает ActiveRanges.Reset()
481   Завершает вызов без значения
484 Если (!TrainingAutoEncoder->IsValid())
486   Вызывает ViewportClient->SetWarningMessage( LOCTEXT("AutoEncoderUntrained", "AutoEncoder not Trained..."))
488   Вызывает ActiveRanges.Reset()
489   Завершает вызов без значения
494 Цикл с условием — while (PreviewScene->GetCharacterNum() < MaxCharacterNum)
496   Объявляет — const int32 CharacterIdx = PreviewScene->AddCharacter();
497   Вызывает PreviewScene->SetCharacterVisibility(CharacterIdx, false)
502 Объявляет — USkinnedAsset* DesiredSkeletalMesh = TrainingDatabase->Skeleton ? TrainingDatabase->Skeleton->GetPreviewMesh() : nullptr;
503 Записывает в DesiredSkeletalMesh значение Controller->ViewportSettings->PreviewMesh ? Controller->ViewportSettings->PreviewMesh.Get() : DesiredSkeletalMesh
505 Цикл — for (int32 CharacterIdx = 0; CharacterIdx < MaxCharacterNum; CharacterIdx++)
507   Объявляет — USkinnedAsset* CurrentSkeletalMesh = PreviewScene->GetPoseableMeshComponent(CharacterIdx)->GetSkinnedAsset();
509   Если (DesiredSkeletalMesh && DesiredSkeletalMesh != CurrentSkeletalMesh)
511     Вызывает PreviewScene->GetPoseableMeshComponent(CharacterIdx)->SetSkinnedAssetAndUpdate(DesiredSkeletalMesh, true)
517 Объявляет — int32 QueryRangeNum = 0;
519 Объявляет — const int32 ControlSetNum = Controller->TrainingSettings->ControlSets.Num();
520 Цикл — for (int32 ControlSetIdx = 0; ControlSetIdx < ControlSetNum; ControlSetIdx++)
522   Обновляет QueryRangeNum операцией += с Controller->TrainingSettings->ControlSets[ControlSetIdx].Data->FrameRangeSet.GetTotalRangeNum()
525 Если (bTrainingSettingsUpdated || RangeTrajectoryLocations.IsEmpty())
527   Вызывает RangeTrajectoryLocations.SetNum(QueryRangeNum)
528   Вызывает RangeTrajectoryRotations.SetNum(QueryRangeNum)
530   Вызывает ParallelFor(QueryRangeNum, [this, TrainingDatabase, Controller](int32 RangeIdx) { int32 ControlSetIdx = INDEX_NONE, RangeEntry = INDEX_NONE, RangeRange = INDEX_NONE; const bool bFound = Controller::Private::FindControlSetsTotalRange(ControlSetIdx, RangeEntry, RangeRange, Controller->TrainingSettings->ControlSets, RangeIdx); check(bFound); const int32 RangeFrameNum = Controller->TrainingSettings->ControlSets[ControlSetIdx].Data->FrameRangeSet.GetEntryRangeLength(RangeEntry, RangeRange); const int32 RangeSequence = Controller->TrainingSettings->ControlSets[ControlSetIdx].Data->FrameRangeSet.GetEntrySequence(RangeEntry); const int32 RangeStart = Controller->TrainingSettings->ControlSets[ControlSetIdx].Data->FrameRangeSet.GetEntryRangeStart(RangeEntry, RangeRange); RangeTrajectoryLocations[RangeIdx].SetNumUninitialized({ RangeFrameNum }); RangeTrajectoryRotations[RangeIdx].SetNumUninitialized({ RangeFrameNum }); TrainingDatabase->GetRootLocation(RangeTrajectoryLocations[RangeIdx], RangeSequence, RangeStart); TrainingDatabase->GetRootRotation(RangeTrajectoryRotations[RangeIdx], RangeSequence, RangeStart); })
550 Записывает в CharacterNum значение FMath::Min(Controller->TrainingSettings->SelectedRanges.Num(), MaxCharacterNum)
552 Цикл — for (int32 CharacterIdx = 0; CharacterIdx < MaxCharacterNum; CharacterIdx++)
554   Вызывает PreviewScene->SetCharacterVisibility(CharacterIdx, CharacterIdx < CharacterNum)
559 Если (bTrainingSettingsUpdated || ActiveRanges != Controller->TrainingSettings->SelectedRanges)
561   Записывает в ActiveRanges значение Controller->TrainingSettings->SelectedRanges
565   Если (ActiveRanges.Num() > MaxCharacterNum)
567     Вызывает ViewportClient->SetWarningMessage(FText::Format( LOCTEXT("AnimGenTooManyRangesWarning", "Warning: Rendering characters for {0} for {1} selected ranges."), FText::AsNumber(MaxCharacterNum), FText::AsNumber(ActiveRanges.Num())))
575   Если (ActiveRanges.Num() == 0)
577     Вызывает EditorToolKit->TimelineModel->SetTimelineFrameRate(TrainingDatabase->GetFrameRate())
578     Вызывает EditorToolKit->TimelineModel->SetTimelinePlaybackRange(TRange<FFrameNumber>(0, 0))
579     Вызывает EditorToolKit->TimelineModel->SetTimelineWorkingRange(TRange<FFrameNumber>(0, 0))
580     Вызывает EditorToolKit->TimelineModel->SetTimelineViewRange(TRange<FFrameNumber>(0, 0))
581     Вызывает EditorToolKit->TimelineModel->SetTimelineFrameTime(FFrameTime::FromDecimal(0))
583   Иначе
583     Если (ActiveRanges.Num() == 1)
585       Объявляет — int32 ControlSetIdx = INDEX_NONE, RangeEntry = INDEX_NONE, RangeRange = INDEX_NONE;
586       Объявляет — const bool bFound = Controller::Private::FindControlSetsTotalRange(ControlSetIdx, RangeEntry, RangeRange, Controller->TrainingSettings->ControlSets, ActiveRanges[0]);
587       Вызывает check(bFound)
589       Объявляет — const int32 RangeStart = Controller->TrainingSettings->ControlSets[ControlSetIdx].Data->FrameRangeSet.GetEntryRangeStart(RangeEntry, RangeRange);
590       Объявляет — const int32 RangeLength = Controller->TrainingSettings->ControlSets[ControlSetIdx].Data->FrameRangeSet.GetEntryRangeLength(RangeEntry, RangeRange);
592       Вызывает EditorToolKit->TimelineModel->SetTimelineFrameRate(TrainingDatabase->GetFrameRate())
593       Вызывает EditorToolKit->TimelineModel->SetTimelinePlaybackRange(TRange<FFrameNumber>(RangeStart, RangeStart + RangeLength - 1))
594       Вызывает EditorToolKit->TimelineModel->SetTimelineWorkingRange(TRange<FFrameNumber>(RangeStart, RangeStart + RangeLength - 1))
595       Вызывает EditorToolKit->TimelineModel->SetTimelineViewRange(TRange<FFrameNumber>(RangeStart, RangeStart + RangeLength - 1))
596       Вызывает EditorToolKit->TimelineModel->SetTimelineFrameTime(FFrameTime::FromDecimal(RangeStart))
598     Иначе
600       Объявляет — int32 RangeLength = 1;
601       Перебор — for (const int32 ActiveRangeIdx : ActiveRanges)
603         Объявляет — int32 ControlSetIdx = INDEX_NONE, RangeEntry = INDEX_NONE, RangeRange = INDEX_NONE;
604         Объявляет — const bool bFound = Controller::Private::FindControlSetsTotalRange(ControlSetIdx, RangeEntry, RangeRange, Controller->TrainingSettings->ControlSets, ActiveRangeIdx);
605         Вызывает check(bFound)
606         Записывает в RangeLength значение FMath::Max(Controller->TrainingSettings->ControlSets[ControlSetIdx].Data->FrameRangeSet.GetEntryRangeLength(RangeEntry, RangeRange), RangeLength)
609       Вызывает EditorToolKit->TimelineModel->SetTimelineFrameRate(TrainingDatabase->GetFrameRate())
610       Вызывает EditorToolKit->TimelineModel->SetTimelinePlaybackRange(TRange<FFrameNumber>(0, RangeLength - 1))
611       Вызывает EditorToolKit->TimelineModel->SetTimelineWorkingRange(TRange<FFrameNumber>(0, RangeLength - 1))
612       Вызывает EditorToolKit->TimelineModel->SetTimelineViewRange(TRange<FFrameNumber>(0, RangeLength - 1))
613       Вызывает EditorToolKit->TimelineModel->SetTimelineFrameTime(FFrameTime::FromDecimal(0))
619 Вызывает CharacterSequenceIndices.SetNumUninitialized(CharacterNum)
620 Вызывает CharacterRangeTimes.SetNumUninitialized(CharacterNum)
621 Вызывает CharacterRangeStarts.SetNumUninitialized(CharacterNum)
622 Вызывает CharacterRangeLengths.SetNumUninitialized(CharacterNum)
623 Вызывает CharacterControlSetIndices.SetNumUninitialized(CharacterNum)
624 Вызывает CharacterControlSetEntries.SetNumUninitialized(CharacterNum)
625 Вызывает CharacterControlSetRanges.SetNumUninitialized(CharacterNum)
626 Вызывает CharacterControlSetFrames.SetNumUninitialized(CharacterNum)
628 Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
630   Объявляет — int32 ControlSetIdx = INDEX_NONE, RangeEntry = INDEX_NONE, RangeRange = INDEX_NONE;
631   Объявляет — const bool bFound = Controller::Private::FindControlSetsTotalRange(ControlSetIdx, RangeEntry, RangeRange, Controller->TrainingSettings->ControlSets, ActiveRanges[CharacterIdx]);
632   Вызывает check(bFound)
634   Объявляет — const UE::Learning::FFrameRangeSet& FrameRangeSet = Controller->TrainingSettings->ControlSets[ControlSetIdx].Data->FrameRangeSet;
636   Записывает в CharacterSequenceIndices[CharacterIdx] значение FrameRangeSet.GetEntrySequence(RangeEntry)
637   Записывает в CharacterRangeStarts[CharacterIdx] значение FrameRangeSet.GetEntryRangeStart(RangeEntry, RangeRange)
638   Записывает в CharacterRangeLengths[CharacterIdx] значение FrameRangeSet.GetEntryRangeLength(RangeEntry, RangeRange)
640   Записывает в CharacterRangeTimes[CharacterIdx] значение 0.0
641   Если (ActiveRanges.Num() == 1)
643     Записывает в CharacterRangeTimes[CharacterIdx] значение EditorToolKit->TimelineModel->GetTimelineFrameTime().AsDecimal() / TrainingDatabase->GetFrameRate().AsDecimal()
645   Иначе
647     Записывает в CharacterRangeTimes[CharacterIdx] значение FMath::Clamp( EditorToolKit->TimelineModel->GetTimelineFrameTime().AsDecimal() + (float)CharacterRangeStarts[CharacterIdx], (float)CharacterRangeStarts[CharacterIdx], (float)(CharacterRangeStarts[CharacterIdx] + CharacterRangeLengths[CharacterIdx] - 1)) / TrainingDatabase->GetFrameRate().AsDecimal()
653   Записывает в CharacterRangeTimes[CharacterIdx] значение FMath::Clamp(CharacterRangeTimes[CharacterIdx], 0.0f, FMath::Max(TrainingDatabase->GetSequenceDuration(CharacterSequenceIndices[CharacterIdx]), 0.0f))
657   Записывает в CharacterControlSetIndices[CharacterIdx] значение ControlSetIdx
658   Записывает в CharacterControlSetEntries[CharacterIdx] значение RangeEntry
659   Записывает в CharacterControlSetRanges[CharacterIdx] значение RangeRange
660   Записывает в CharacterControlSetFrames[CharacterIdx] значение FMath::Clamp( FMath::RoundToInt(CharacterRangeTimes[CharacterIdx] * TrainingDatabase->GetFrameRate().AsDecimal()) - CharacterRangeStarts[CharacterIdx], 0, CharacterRangeLengths[CharacterIdx] - 1)
664   Вызывает check(TrainingDatabase->GetAnimSequence(CharacterSequenceIndices[CharacterIdx]))
669 Объявляет — const int32 BoneNum = TrainingDatabase->GetBoneNum();
671 Если (!PoseState.IsValid())
673   Записывает в PoseState значение UAnimDatabasePoseStateLibrary::MakePoseState()
676 Объявляет — TArray<int32> BoneParents;
677 Вызывает TrainingDatabase->GetBoneParents(BoneParents)
679 Вызывает PoseState.CurrPoseData->Resize(CharacterNum, BoneNum, TrainingAutoEncoder->GetAttributeTypes(), TrainingAutoEncoder->GetAttributeNames())
680 Вызывает PoseState.PoseGlobalBoneData->Resize(CharacterNum, BoneNum)
684 Объявляет — const int32 DatabaseContentHash = TrainingDatabase->GetContentHash();
686 Если (FrameAttributeEntries != TrainingAutoEncoder->TrainedFrameAttributes || FrameAttributesDatabaseContentHash != DatabaseContentHash)
689   Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("RebuildingFrameAttributes", "Rebuilding AutoEncoder Frame Attributes in Database"));
690   Вызывает SlowTask.MakeDialog()
692   Записывает в FrameAttributeEntries значение TrainingAutoEncoder->TrainedFrameAttributes
693   Записывает в FrameAttributesDatabaseContentHash значение DatabaseContentHash
695   Объявляет — const int32 AttributeNum = FrameAttributeEntries.Num();
696   Вызывает FrameAttributes.SetNum(AttributeNum)
697   Цикл — for (int32 AttributeIdx = 0; AttributeIdx < AttributeNum; AttributeIdx++)
699     Записывает в FrameAttributes[AttributeIdx] значение UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributeFromFunction( TrainingDatabase, Controller->TrainingSettings->QueryRanges, FrameAttributeEntries[AttributeIdx].FrameAttribute)
704     Если (!FrameAttributes[AttributeIdx].IsValid())
706       Записывает в FrameAttributes[AttributeIdx] значение UAnimDatabaseFrameAttributeLibrary::MakeNullFrameAttribute(Controller->TrainingSettings->QueryRanges)
713 Вызывает TrainingDatabase->WaitForCompressionOnAnimSequences(CharacterSequenceIndices)
715 Вызывает TrainingDatabase->SamplePoseData( PoseState.CurrPoseData->View(), CharacterSequenceIndices, CharacterRangeTimes, FrameAttributes)
721 Если (Controller->ViewportSettings->bRangesStartAtOrigin)
723   Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
725     Объявляет — const FVector RootOffset = Controller::Private::GetRangeOffset( CharacterIdx, CharacterNum, Controller->ViewportSettings->RangeOffsetSpacing, Controller->ViewportSettings->bOffsetRanges, Controller->ViewportSettings->bOffsetRangesInGrid);
731     Объявляет — FTransform RangeStartRootTransform;
732     Вызывает TrainingDatabase->GetRootTransform(TLearningArrayView<1, FTransform>(&RangeStartRootTransform, 1), CharacterSequenceIndices[CharacterIdx], CharacterRangeStarts[CharacterIdx])
735     Вызывает Controller::Private::AdjustTransformRootTransform( PoseState.CurrPoseData->RootData.RootLocations[CharacterIdx], PoseState.CurrPoseData->RootData.RootRotations[CharacterIdx], PoseState.CurrPoseData->RootData.RootLinearVelocities[CharacterIdx], PoseState.CurrPoseData->RootData.RootAngularVelocities[CharacterIdx], RootOffset, RangeStartRootTransform, Controller->ViewportSettings->bDisableRootTranslation, Controller->ViewportSettings->bDisableRootRotation)
749 Вызывает AnimDatabase::PoseData::ForwardKinematics( PoseState.PoseGlobalBoneData->View(), PoseState.CurrPoseData->LocalBoneData.ConstView(), PoseState.CurrPoseData->RootData.ConstView(), BoneParents)
757 Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
759   Если (PreviewScene->GetPoseableMeshComponent(CharacterIdx)->GetSkinnedAsset())
761     Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
763       Объявляет — const FTransform BoneTransform = FTransform( ((FQuat)PoseState.PoseGlobalBoneData->BoneRotations[CharacterIdx][BoneIdx]).GetNormalized(), (FVector)PoseState.PoseGlobalBoneData->BoneLocations[CharacterIdx][BoneIdx], (FVector)PoseState.PoseGlobalBoneData->BoneScales[CharacterIdx][BoneIdx]);
768       Вызывает PreviewScene->GetPoseableMeshComponent(CharacterIdx)->SetBoneTransformByName(TrainingDatabase->GetBoneName(BoneIdx), BoneTransform, EBoneSpaces::WorldSpace)
771     Вызывает PreviewScene->GetPoseableMeshComponent(CharacterIdx)->RefreshBoneTransforms()
777 Если (Controller->TrainingSettings->ControlObject.ObservationObject.IsValid() && CharacterNum > 0)
779   Объявляет — TArray<TSharedPtr<FControlObjectTreeElement>>& ControlObjectTreeElements = EditorToolKit->ControlObjectWidget->GetTreeElementsRef();
781   Объявляет — bool bRefreshControlUI = ControlObjectTreeElements.Num() != CharacterNum;
783   Вызывает ControlObjectTreeElements.SetNum(CharacterNum)
785   Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
787     Если (!ControlObjectTreeElements[CharacterIdx].IsValid())
789       Записывает в ControlObjectTreeElements[CharacterIdx] значение MakeShared<FControlObjectTreeElement>()
790       Записывает в bRefreshControlUI значение true
793     Объявляет — const int32 FlatIndex = Controller->TrainingSettings->ControlSets[CharacterControlSetIndices[CharacterIdx]].Data->FrameRangeSet.GetEntryRangeOffset( CharacterControlSetEntries[CharacterIdx], CharacterControlSetRanges[CharacterIdx]) + CharacterControlSetFrames[CharacterIdx];
796     Обновляет bRefreshControlUI операцией |= с Controller::Private::UpdateControlObjectTreeElement( ControlObjectTreeElements[CharacterIdx], Controller->TrainingSettings->ControlObject.ObservationObject->Object, Controller->TrainingSettings->ControlSets[CharacterControlSetIndices[CharacterIdx]].Data->Controls[FlatIndex].ObjectElement)
801     Записывает в ControlObjectTreeElements[CharacterIdx]->Color значение Controller->TrainingSettings->QueryEntries[ActiveRanges[CharacterIdx]]->Color
804   Если (bRefreshControlUI)
806     Вызывает EditorToolKit->ControlObjectWidget->RefreshTreeElements()
809 Иначе
811   Объявляет — TArray<TSharedPtr<FControlObjectTreeElement>>& ControlObjectTreeElements = EditorToolKit->ControlObjectWidget->GetTreeElementsRef();
812   Если (!ControlObjectTreeElements.IsEmpty())
814     Вызывает ControlObjectTreeElements.Empty()
815     Вызывает EditorToolKit->ControlObjectWidget->RefreshTreeElements()
821 Вызывает EditorToolKit->TimelineModel->UpdateTimelineFrameTime(DeltaTime * TrainingDatabase->GetFrameRate().AsDecimal())
```

<a id="sym-211232"></a>

## UE::AnimGen::Editor::FControllerMode::Tick::__anon7065f44f0102

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerMode.cpp, строка 531 · function

```
UE::AnimGen::Editor::FControllerMode::Tick::__anon7065f44f0102(int32 RangeIdx)
```

Лямбда AST · строки 531–545

```
530 Захват лямбды — [this, TrainingDatabase, Controller]
532 Объявляет — int32 ControlSetIdx = INDEX_NONE, RangeEntry = INDEX_NONE, RangeRange = INDEX_NONE;
533 Объявляет — const bool bFound = Controller::Private::FindControlSetsTotalRange(ControlSetIdx, RangeEntry, RangeRange, Controller->TrainingSettings->ControlSets, RangeIdx);
534 Вызывает check(bFound)
536 Объявляет — const int32 RangeFrameNum = Controller->TrainingSettings->ControlSets[ControlSetIdx].Data->FrameRangeSet.GetEntryRangeLength(RangeEntry, RangeRange);
537 Объявляет — const int32 RangeSequence = Controller->TrainingSettings->ControlSets[ControlSetIdx].Data->FrameRangeSet.GetEntrySequence(RangeEntry);
538 Объявляет — const int32 RangeStart = Controller->TrainingSettings->ControlSets[ControlSetIdx].Data->FrameRangeSet.GetEntryRangeStart(RangeEntry, RangeRange);
540 Вызывает RangeTrajectoryLocations[RangeIdx].SetNumUninitialized({ RangeFrameNum })
541 Вызывает RangeTrajectoryRotations[RangeIdx].SetNumUninitialized({ RangeFrameNum })
543 Вызывает TrainingDatabase->GetRootLocation(RangeTrajectoryLocations[RangeIdx], RangeSequence, RangeStart)
544 Вызывает TrainingDatabase->GetRootRotation(RangeTrajectoryRotations[RangeIdx], RangeSequence, RangeStart)
```

<a id="sym-211233"></a>

## UE::AnimGen::Editor::FControllerMode::Render

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerMode.cpp, строка 824 · function

```
void UE::AnimGen::Editor::FControllerMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 824–1110

```
826 Если (TSharedPtr<FControllerToolkit> ToolKit = WeakToolkit.Pin())
830   Объявляет — UAnimDatabase* TrainingDatabase = ToolKit->Controller->TrainingSettings->Database.Get();
831   Если (!TrainingDatabase)
831     Завершает вызов без значения
835   Объявляет — UAnimGenAutoEncoder* TrainingAutoEncoder = ToolKit->Controller->TrainingSettings->AutoEncoder.Get();
836   Если (!TrainingAutoEncoder || !TrainingAutoEncoder->IsValid())
836     Завершает вызов без значения
840   Объявляет — TObjectPtr<UAnimGenBehavior> TrainingBehavior = ToolKit->Controller->TrainingSettings->Behavior;
841   Если (!TrainingBehavior)
841     Завершает вызов без значения
845   Если (ToolKit->Controller->ViewportSettings->bDrawSkeleton)
849     Объявляет — const int32 BoneNum = TrainingAutoEncoder->GetBoneNum();
851     Объявляет — TArray<int32> BoneIndices;
853     Если (ToolKit->Controller->ViewportSettings->bDrawRequiredBonesOnly)
855       Записывает в BoneIndices значение TrainingAutoEncoder->AutoEncodedRequiredBoneIndices
857     Иначе
859       Вызывает BoneIndices.SetNumUninitialized(BoneNum)
860       Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
862         Записывает в BoneIndices[BoneIdx] значение BoneIdx
866     Объявляет — const FLinearColor DefaultBoneColor = GetDefault<UPersonaOptions>()->DefaultBoneColor;
868     Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
872       Объявляет — FLinearColor BoneColor = DefaultBoneColor;
873       Записывает в BoneColor.A значение ToolKit->Controller->ViewportSettings->DrawSkeletonOpacity
875       Объявляет — FDrawDebugSkeletonSettings SkeletonSettings;
876       Записывает в SkeletonSettings.bDrawSimpleSkeleton значение ToolKit->Controller->ViewportSettings->bDrawSimpleSkeleton
877       Записывает в SkeletonSettings.BoneRadius значение ToolKit->Controller->ViewportSettings->DrawSkeletonScale
879       Вызывает UDrawDebugLibrary::DrawDebugSkeletonArrayView( FDebugDrawer::MakeDebugDrawer(PDI), PoseState.CurrPoseData->RootData.RootLocations[CharacterIdx], PoseState.CurrPoseData->RootData.RootRotations[CharacterIdx], PoseState.PoseGlobalBoneData->BoneLocations[CharacterIdx], PoseState.PoseGlobalBoneData->BoneRotations[CharacterIdx], BoneIndices, TrainingAutoEncoder->GetBoneParents(), BoneColor, false, SkeletonSettings)
893       Объявляет — FLinearColor VelocityBoneColor = BoneColor;
894       Записывает в VelocityBoneColor.A значение ToolKit->Controller->ViewportSettings->DrawLinearVelocitiesOpacity
896       Если (ToolKit->Controller->ViewportSettings->bDrawLinearVelocities)
898         Вызывает UDrawDebugLibrary::DrawDebugBoneVelocitiesArrayView( FDebugDrawer::MakeDebugDrawer(PDI), PoseState.PoseGlobalBoneData->BoneLocations[CharacterIdx], PoseState.PoseGlobalBoneData->BoneLinearVelocities[CharacterIdx], BoneIndices, VelocityBoneColor, ToolKit->Controller->ViewportSettings->DrawSkeletonScale * 0.5f, true, ToolKit->Controller->ViewportSettings->DrawLinearVelocitiesScale)
909       Если (ToolKit->Controller->ViewportSettings->bDrawAngularVelocities)
911         Вызывает UDrawDebugLibrary::DrawDebugBoneVelocitiesArrayView( FDebugDrawer::MakeDebugDrawer(PDI), PoseState.PoseGlobalBoneData->BoneLocations[CharacterIdx], PoseState.PoseGlobalBoneData->BoneAngularVelocities[CharacterIdx], BoneIndices, VelocityBoneColor, ToolKit->Controller->ViewportSettings->DrawSkeletonScale * 0.5f, true, ToolKit->Controller->ViewportSettings->DrawAngularVelocitiesScale)
924       Если (ToolKit->Controller->ViewportSettings->bDrawBoneTransforms)
926         Вызывает UDrawDebugLibrary::DrawDebugTransformsArrayView( FDebugDrawer::MakeDebugDrawer(PDI), PoseState.PoseGlobalBoneData->BoneLocations[CharacterIdx], PoseState.PoseGlobalBoneData->BoneRotations[CharacterIdx], PoseState.PoseGlobalBoneData->BoneScales[CharacterIdx], UDrawDebugLibrary::MakeDrawDebugLineStyleFromColor(BoneColor), false, ToolKit->Controller->ViewportSettings->DrawSkeletonScale * 5.0f)
940   Если (ToolKit->Controller->ViewportSettings->bDrawRangeIdentifier)
942     Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
944       Объявляет — FLinearColor IdentifierColor = ToolKit->Controller->ViewportSettings->bOverrideRangeIdentifierColor ? ToolKit->Controller->ViewportSettings->RangeIdentifierColorOverride : ToolKit->Controller->TrainingSettings->QueryEntries[ActiveRanges[CharacterIdx]]->Color;
946       Записывает в IdentifierColor.A значение ToolKit->Controller->ViewportSettings->DrawRangeIdentifierOpacity
948       Объявляет — const FVector IdentifierLocation = (FVector)PoseState.CurrPoseData->RootData.RootLocations[CharacterIdx] + (FVector)PoseState.CurrPoseData->RootData.RootRotations[CharacterIdx].RotateVector(FVector3f(0.0f, 0.0f, ToolKit->Controller->ViewportSettings->DrawRangeIdentifierHeight));
951       Объявляет — FDrawDebugLineStyle LineStyle;
952       Записывает в LineStyle.Color значение IdentifierColor
953       Записывает в LineStyle.Thickness значение ToolKit->Controller->ViewportSettings->DrawRangeIdentifierThickness
955       Вызывает UDrawDebugLibrary::DrawDebugSimpleSphere( FDebugDrawer::MakeDebugDrawer(PDI), IdentifierLocation, FRotator::ZeroRotator, LineStyle, true, ToolKit->Controller->ViewportSettings->DrawRangeIdentifierRadius)
967   Если (ToolKit->Controller->ViewportSettings->bDrawRoot && CharacterNum > 0)
969     Объявляет — FDrawDebugLineStyle LineStyle;
970     Записывает в LineStyle.Color значение FLinearColor::White
971     Записывает в LineStyle.Color.A значение ToolKit->Controller->ViewportSettings->DrawRootOpacity
972     Записывает в LineStyle.Thickness значение ToolKit->Controller->ViewportSettings->DrawSkeletonScale
974     Вызывает UDrawDebugLibrary::DrawDebugRotationsQuatArrayView( FDebugDrawer::MakeDebugDrawer(PDI), PoseState.CurrPoseData->RootData.RootLocations, PoseState.CurrPoseData->RootData.RootRotations, LineStyle, true, ToolKit->Controller->ViewportSettings->DrawRootScale)
985   Если (ToolKit->Controller->ViewportSettings->bDrawOrigin)
987     Объявляет — FDrawDebugLineStyle LineStyle;
988     Записывает в LineStyle.Color значение FLinearColor::White
989     Записывает в LineStyle.Color.A значение ToolKit->Controller->ViewportSettings->DrawOriginOpacity
990     Записывает в LineStyle.Thickness значение ToolKit->Controller->ViewportSettings->DrawOriginLineThickness
992     Вызывает UDrawDebugLibrary::DrawDebugTransform( FDebugDrawer::MakeDebugDrawer(PDI), FTransform::Identity, LineStyle, true, ToolKit->Controller->ViewportSettings->DrawOriginScale)
1002   Если (ToolKit->Controller->ViewportSettings->bDrawTrajectories && (!ToolKit->Controller->ViewportSettings->bRangesStartAtOrigin || !ToolKit->Controller->ViewportSettings->bDisableRootTranslation))
1006     Объявляет — FVector ForwardVector = FVector::ForwardVector;
1007     Выбор ветви — switch (TrainingAutoEncoder->TrainedSkeleton->GetPreviewForwardAxis())
1009       Ветка EAxis::X
1009         Записывает в ForwardVector значение FVector::XAxisVector
1009         Выходит из ближайшего цикла или switch — break;
1010       Ветка EAxis::Y
1010         Записывает в ForwardVector значение FVector::YAxisVector
1010         Выходит из ближайшего цикла или switch — break;
1011       Ветка EAxis::Z
1011         Записывает в ForwardVector значение FVector::ZAxisVector
1011         Выходит из ближайшего цикла или switch — break;
1014     Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
1016       Объявляет — const FVector RootOffset = Controller::Private::GetRangeOffset( CharacterIdx, CharacterNum, ToolKit->Controller->ViewportSettings->RangeOffsetSpacing, ToolKit->Controller->ViewportSettings->bOffsetRanges, ToolKit->Controller->ViewportSettings->bOffsetRangesInGrid);
1022       Вызывает UDrawDebugLibrary::DrawDebugRangeTrajectoryArrayView( FDebugDrawer::MakeDebugDrawer(PDI), RangeTrajectoryLocations[ActiveRanges[CharacterIdx]], RangeTrajectoryRotations[ActiveRanges[CharacterIdx]], true, ForwardVector, ToolKit->Controller->ViewportSettings->bDrawTrajectoryOrientations, ToolKit->Controller->ViewportSettings->bRangesStartAtOrigin, RootOffset)
1036   Если (ToolKit->Controller->ViewportSettings->bDrawDebugTraining)
1038     Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
1040       Объявляет — FLinearColor IdentifierColor = ToolKit->Controller->ViewportSettings->bOverrideRangeIdentifierColor ? ToolKit->Controller->ViewportSettings->RangeIdentifierColorOverride : ToolKit->Controller->TrainingSettings->QueryEntries[ActiveRanges[CharacterIdx]]->Color;
1042       Записывает в IdentifierColor.A значение ToolKit->Controller->ViewportSettings->DrawRangeIdentifierOpacity
1044       Объявляет — const int32 FlatIndex = ToolKit->Controller->TrainingSettings->ControlSets[CharacterControlSetIndices[CharacterIdx]].Data->FrameRangeSet.GetEntryRangeOffset( CharacterControlSetEntries[CharacterIdx], CharacterControlSetRanges[CharacterIdx]) + CharacterControlSetFrames[CharacterIdx];
1047       Записывает в PoseState.PoseIdx значение CharacterIdx
1049       Вызывает TrainingBehavior->DrawDebugControl( FDebugDrawer::MakeDebugDrawer(PDI), FDebugDrawer::MakeDebugDrawer(static_cast<AnimDatabase::Editor::FViewportClient*>(Viewport->GetClient())->GetOrMakeDebugDrawBuffer()), ToolKit->Controller->TrainingSettings->ControlObject, ToolKit->Controller->TrainingSettings->ControlSets[CharacterControlSetIndices[CharacterIdx]].Data->Controls[FlatIndex], PoseState, TrainingDatabase, TrainingAutoEncoder, CharacterIdx, CharacterSequenceIndices[CharacterIdx], CharacterRangeTimes[CharacterIdx], CharacterRangeStarts[CharacterIdx], CharacterRangeLengths[CharacterIdx], IdentifierColor)
1068   Если (ToolKit->Controller->TrainingSettings->DebugDrawer)
1070     Цикл — for (int32 CharacterIdx = 0; CharacterIdx < CharacterNum; CharacterIdx++)
1072       Объявляет — FLinearColor IdentifierColor = ToolKit->Controller->ViewportSettings->bOverrideRangeIdentifierColor ? ToolKit->Controller->ViewportSettings->RangeIdentifierColorOverride : ToolKit->Controller->TrainingSettings->QueryEntries[ActiveRanges[CharacterIdx]]->Color;
1074       Записывает в IdentifierColor.A значение ToolKit->Controller->ViewportSettings->DrawRangeIdentifierOpacity
1076       Объявляет — const FVector RootOffset = Controller::Private::GetRangeOffset( CharacterIdx, CharacterNum, ToolKit->Controller->ViewportSettings->RangeOffsetSpacing, ToolKit->Controller->ViewportSettings->bOffsetRanges, ToolKit->Controller->ViewportSettings->bOffsetRangesInGrid);
1082       Объявляет — FTransform RangeStartRootTransform = FTransform::Identity;
1083       Вызывает TrainingDatabase->GetRootTransform(TLearningArrayView<1, FTransform>(&RangeStartRootTransform, 1), CharacterSequenceIndices[CharacterIdx], CharacterRangeStarts[CharacterIdx])
1087       Объявляет — const FTransform RangeViewportTransform = !ToolKit->Controller->ViewportSettings->bRangesStartAtOrigin ? FTransform::Identity : RangeStartRootTransform.Inverse() * FTransform(FQuat::Identity, RootOffset, FVector::OneVector);
1090       Записывает в PoseState.PoseIdx значение CharacterIdx
1092       Вызывает ToolKit->Controller->TrainingSettings->DebugDrawer->DrawDebug( FDebugDrawer::MakeDebugDrawer(PDI), FDebugDrawer::MakeDebugDrawer(static_cast<AnimDatabase::Editor::FViewportClient*>(Viewport->GetClient())->GetOrMakeDebugDrawBuffer()), PoseState, TrainingDatabase, UAnimDatabaseFrameRangesLibrary::FrameRangesRangeAtIndex(ToolKit->Controller->TrainingSettings->QueryRanges, ActiveRanges[CharacterIdx]), RangeViewportTransform, CharacterIdx, CharacterSequenceIndices[CharacterIdx], CharacterRangeTimes[CharacterIdx], CharacterRangeStarts[CharacterIdx], CharacterRangeLengths[CharacterIdx], IdentifierColor)
1109 Вызывает FEdMode::Render(View, Viewport, PDI)
```

<a id="sym-211234"></a>

## UAnimGenEditorControllerAssetDefinition::GetAssetDisplayName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 73 · function

```
FText UAnimGenEditorControllerAssetDefinition::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AnimGenEditorControllerAssetDefinitionName", "Controller". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает LOCTEXT("AnimGenEditorControllerAssetDefinitionName", "Controller")
```

<a id="sym-211235"></a>

## UAnimGenEditorControllerAssetDefinition::GetAssetColor

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 78 · function

```
FLinearColor UAnimGenEditorControllerAssetDefinition::GetAssetColor() const
```

Возвращает результат FColor с аргументами 181, 177, 165. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает FColor(181, 177, 165)
```

<a id="sym-211236"></a>

## UAnimGenEditorControllerAssetDefinition::GetAssetClass

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 83 · function

```
TSoftClassPtr<UObject> UAnimGenEditorControllerAssetDefinition::GetAssetClass() const
```

Возвращает результат UAnimGenController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает UAnimGenController::StaticClass()
```

<a id="sym-211237"></a>

## UAnimGenEditorControllerAssetDefinition::GetAssetCategories

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 88 · function

```
TConstArrayView<FAssetCategoryPath> UAnimGenEditorControllerAssetDefinition::GetAssetCategories() const
```

AST · строки 88–92

```
90 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Animation, LOCTEXT("AnimGenControllerAssetDefinitionMenu", "AnimGen")) };
91 Возвращает Categories
```

<a id="sym-211238"></a>

## UAnimGenEditorControllerAssetDefinition::OpenAssets

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 94 · function

```
EAssetCommandResult UAnimGenEditorControllerAssetDefinition::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 94–114

```
96 Вызывает FPythonScriptInitHelper::InitPythonAndPipInstall(FSimpleDelegate::CreateLambda([ OpenArgs = FAssetOpenArgs(OpenArgs), // Taking a copy of OpenArgs.Assets as it's a TArrayView and this callback outlives the view OpenAssetsData = TArray<FAssetData>(OpenArgs.Assets)]() { FAssetArgs WrappedArgs(OpenAssetsData); for (UAnimGenController* Asset : WrappedArgs.LoadObjects<UAnimGenController>()) { TSharedRef<UE::AnimGen::Editor::FControllerToolkit> NewEditor(new UE::AnimGen::Editor::FControllerToolkit()); NewEditor->InitAssetEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Asset); } }), FSimpleDelegate::CreateLambda([]() { UE_LOGF(LogAnimGen, Warning, "AnimGen Controller toolkit may not function properly without Python enabled"); }))
113 Возвращает EAssetCommandResult::Handled
```

<a id="sym-211239"></a>

## UAnimGenEditorControllerAssetDefinition::OpenAssets::__anondab0bab00102

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 100 · function

```
UAnimGenEditorControllerAssetDefinition::OpenAssets::__anondab0bab00102()
```

Лямбда AST · строки 100–107

```
96 Захват лямбды — [ OpenArgs = FAssetOpenArgs(OpenArgs), // Taking a copy of OpenArgs.Assets as it's a TArrayView and this callback outlives the view OpenAssetsData = TArray<FAssetData>(OpenArgs.Assets)]
101 Объявляет — FAssetArgs WrappedArgs(OpenAssetsData);
102 Перебор — for (UAnimGenController* Asset : WrappedArgs.LoadObjects<UAnimGenController>())
104   Объявляет — TSharedRef<UE::AnimGen::Editor::FControllerToolkit> NewEditor(new UE::AnimGen::Editor::FControllerToolkit());
105   Вызывает NewEditor->InitAssetEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Asset)
```

<a id="sym-211240"></a>

## UAnimGenEditorControllerAssetDefinition::OpenAssets::__anondab0bab00202

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 109 · function

```
UAnimGenEditorControllerAssetDefinition::OpenAssets::__anondab0bab00202()
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — []
110 Вызывает UE_LOGF(LogAnimGen, Warning, "AnimGen Controller toolkit may not function properly without Python enabled")
```

<a id="sym-211241"></a>

## UAnimGenControllerEditorFactory::UAnimGenControllerEditorFactory

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 116 · function

```
UAnimGenControllerEditorFactory::UAnimGenControllerEditorFactory()
```

AST · строки 116–121

```
118 Записывает в bCreateNew значение true
119 Записывает в bEditAfterNew значение true
120 Записывает в SupportedClass значение UAnimGenController::StaticClass()
```

<a id="sym-211242"></a>

## UAnimGenControllerEditorFactory::FactoryCreateNew

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 123 · function

```
UObject * UAnimGenControllerEditorFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 123–126

```
125 Возвращает NewObject<UAnimGenController>(InParent, Name, Flags | RF_Transactional)
```

<a id="sym-211243"></a>

## UAnimGenControllerEditorFactory::ShouldShowInNewMenu

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 128 · function

```
bool UAnimGenControllerEditorFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 128–131

```
130 Возвращает true
```

<a id="sym-211244"></a>

## UAnimGenControllerEditorFactory::ConfigureProperties

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 133 · function

```
bool UAnimGenControllerEditorFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 133–136

```
135 Возвращает true
```

<a id="sym-211245"></a>

## UAnimGenControllerEditorFactory::GetDisplayName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 138 · function

```
FText UAnimGenControllerEditorFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AnimGenControllerEditorAsset_DisplayName", "Controller". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает LOCTEXT("AnimGenControllerEditorAsset_DisplayName", "Controller")
```

<a id="sym-211246"></a>

## UAnimGenControllerEditorFactory::GetMenuCategories

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 143 · function

```
uint32 UAnimGenControllerEditorFactory::GetMenuCategories() const
```

AST · строки 143–146

```
145 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-211247"></a>

## UAnimGenControllerEditorFactory::GetToolTip

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 148 · function

```
FText UAnimGenControllerEditorFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "AnimGenAControllerEditorAsset_Tooltip", "Asset for training a model which can create animation following a provided behavior.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает LOCTEXT("AnimGenAControllerEditorAsset_Tooltip", "Asset for training a model which can create animation following a provided behavior.")
```

<a id="sym-211248"></a>

## UAnimGenControllerEditorFactory::GetDefaultNewAssetName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 153 · function

```
FString UAnimGenControllerEditorFactory::GetDefaultNewAssetName() const
```

AST · строки 153–156

```
155 Возвращает FString(TEXT("AGC_NewAnimGenController"))
```

<a id="sym-211249"></a>

## UAnimGenControllerEditorFactory::GetMenuCategorySubMenus

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 158 · function

```
const TArray<FText> & UAnimGenControllerEditorFactory::GetMenuCategorySubMenus() const
```

Границы Ctags · строки 158–162

```
160 Объявляет — static TArray<FText> SubMenus{ LOCTEXT("SubMenuAnimGen", "AnimGen") };
161 Возвращает SubMenus
```

<a id="sym-211250"></a>

## UE::AnimGen::Editor::FControllerTrainingSettingsDetails::MakeInstance

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 166 · function

```
TSharedRef<IDetailCustomization> UE::AnimGen::Editor::FControllerTrainingSettingsDetails::MakeInstance()
```

AST · строки 166–169

```
168 Возвращает MakeShared<FControllerTrainingSettingsDetails>()
```

<a id="sym-211251"></a>

## UE::AnimGen::Editor::FControllerTrainingSettingsDetails::CustomizeDetails

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 171 · function

```
void UE::AnimGen::Editor::FControllerTrainingSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 171–291

```
175 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
176 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
177 Если (Objects.Num() != 1)
177   Завершает вызов без значения
179 Объявляет — UAnimGenControllerTrainingSettings* TrainingSettings = StaticCast<UAnimGenControllerTrainingSettings*>(Objects[0].Pin().Get());
180 Если (!TrainingSettings)
180   Завершает вызов без значения
184 Вызывает SelectedItems.Reset()
188 Объявляет — IDetailCategoryBuilder& DataCategory = DetailBuilder.EditCategory("Data", LOCTEXT("DataCategory", "Data"), ECategoryPriority::Important);
189 Вызывает DataCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenControllerTrainingSettings, Database), UAnimGenControllerTrainingSettings::StaticClass())
190 Вызывает DataCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenControllerTrainingSettings, FrameRanges), UAnimGenControllerTrainingSettings::StaticClass())
191 Вызывает DataCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenControllerTrainingSettings, AutoEncoder), UAnimGenControllerTrainingSettings::StaticClass())
192 Вызывает DataCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenControllerTrainingSettings, Behavior), UAnimGenControllerTrainingSettings::StaticClass())
194 Если (TrainingSettings->Database.Get() && TrainingSettings->Behavior && ( !TrainingSettings->ControlSchema.IsValid() || !TrainingSettings->ControlSchema.IsElementValid(TrainingSettings->ControlSchemaElement)))
199   Объявляет — FDetailWidgetRow& NeedsReimportErrorRow = DataCategory.AddCustomRow(LOCTEXT("InvalidBehaviorWarning", "Error")) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Error) .Message(LOCTEXT("InvalidBehaviorErrorMessage", "Behavior is invalid.")) ] ];
213 Объявляет — IDetailCategoryBuilder& ControlSetsCategory = DetailBuilder.EditCategory("ControlSets", LOCTEXT("ControlSetsCategory", "Control Sets"), ECategoryPriority::Important);
217 Если (TrainingSettings->QueryEntries.Num() > 0)
221   Вызывает SAssignNew(ListView, SListView<TSharedPtr<AnimDatabase::Editor::FQueryEntry>>) .ListItemsSource(&TrainingSettings->QueryEntries) .OnGenerateRow(this, &FControllerTrainingSettingsDetails::OnGenerateRow) .OnSelectionChanged(this, &FControllerTrainingSettingsDetails::OnSelectionChanged) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column("Icon") .DefaultLabel(FText::GetEmpty()) .FillWidth(0.05f) + SHeaderRow::Column("Sequence") .DefaultLabel(LOCTEXT("ColumnLabelAnimSequence", "Anim Sequence")) .FillWidth(0.7f) + SHeaderRow::Column("Start") .DefaultLabel(LOCTEXT("ColumnLabelStart", "Start")) .FillWidth(0.1f) + SHeaderRow::Column("Stop") .DefaultLabel(LOCTEXT("ColumnLabelStop", "Stop")) .FillWidth(0.1f) + SHeaderRow::Column("Mirrored") .DefaultLabel(LOCTEXT("ColumnLabelMirrored", "Mirrored")) .FillWidth(0.05f) )
246   Вызывает ListView->SetSelection(TrainingSettings->QueryEntries[0])
250   Операция — ControlSetsCategory.AddCustomRow(LOCTEXT("CategoryRanges", "Ranges")) .WholeRowContent() [ SNew(SBox) // We need to set the list view to a fixed maximum height otherwise it will fill the whole details panel. Unfortunately the // scroll bar of the details panel will get messed up if we make this too large and this is a wont-fix right now (UE-40387) // we therefore try to limit the size a bit even if this is annoying for users. .MaxDesiredHeight(500.0f) [ ListView.ToSharedRef() ] ]
265   Объявляет — TArray<TSharedPtr<AnimDatabase::Editor::FQueryEntry>, TInlineAllocator<16>> ResetSelectedItems;
266   Перебор — for (const TSharedPtr<AnimDatabase::Editor::FQueryEntry>& Item : ListView->GetItems())
268     Если (Item->bIsSelected)
270       Вызывает ResetSelectedItems.Add(Item)
273   Вызывает ListView->SetItemSelection(ResetSelectedItems, true)
275 Иначе
279   Операция — ControlSetsCategory.AddCustomRow(LOCTEXT("CategoryRanges", "Ranges")) .WholeRowContent() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock).Text( TrainingSettings->Database.IsNull() ? LOCTEXT("NoDatabase", "No Training Database Provided") : !TrainingSettings->Database.Get() ? LOCTEXT("LoadingDatabase", "Loading Training Database...") : !TrainingSettings->AutoEncoder.Get() ? LOCTEXT("LoadingAutoEncoder", "Loading Training AutoEncoder...") : LOCTEXT("EmptyRanges", "No Control Sets returned by Behavior")) ]
```

<a id="sym-211252"></a>

## UE::AnimGen::Editor::FControllerTrainingSettingsDetails::OnSelectionChanged

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 293 · function

```
void UE::AnimGen::Editor::FControllerTrainingSettingsDetails::OnSelectionChanged(TSharedPtr<AnimDatabase::Editor::FQueryEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 293–300

```
295 Вызывает ListView->GetSelectedItems(SelectedItems)
296 Перебор — for (const TSharedPtr<AnimDatabase::Editor::FQueryEntry>& Item : ListView->GetItems())
298   Записывает в Item->bIsSelected значение SelectedItems.Contains(Item)
```

<a id="sym-211253"></a>

## UE::AnimGen::Editor::FControllerTrainingSettingsDetails::OnGenerateRow

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 302 · function

```
TSharedRef<ITableRow> UE::AnimGen::Editor::FControllerTrainingSettingsDetails::OnGenerateRow(TSharedPtr<AnimDatabase::Editor::FQueryEntry> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST с фрагментами · строки 302–403

```
304 Операция — class SFilterMultiColumnRow : public SMultiColumnTableRow<TSharedPtr<AnimDatabase::Editor::FQueryEntry>> { public: SLATE_BEGIN_ARGS(SFilterMultiColumnRow) {} SLATE_ARGUMENT(TSharedPtr<AnimDatabase::Editor::FQueryEntry>, Item) SLATE_END_ARGS() void Construct(const FArguments& InArgs, const TSharedRef<STableViewBase>& InOwnerTableView) { Item = InArgs._Item; SMultiColumnTableRow<TSharedPtr<AnimDatabase::Editor::FQueryEntry>>::Construct(FSuperRowType::FArguments(), InOwnerTableView); } virtual TSharedRef<SWidget> GenerateWidgetForColumn(const FName& ColumnName) override { if (ColumnName == "Icon") { // Draw colored circle icon a.k.a "Range Identifier" return SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .MaxDesiredWidth(10.0f) .MaxDesiredHeight(10.0f) .MaxAspectRatio(1.0f) .MinAspectRatio(1.0f) [ SNew(SImage) .ColorAndOpacity(Item->Color) .Image(FCoreStyle::Get().GetBrush("GraphEditor.PinIcon")) ]; } else if (ColumnName == "Sequence") { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(SHyperlink).Text(FText::FromString(Item->Sequence->GetName())).OnNavigate_Lambda([this]() { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Item->Sequence); }) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock).Text(Item->bIsMirrored ? LOCTEXT("MirroredAddition", " (mirrored)") : FText::GetEmpty()) ]; } else if (ColumnName == "Start") { return SNew(SHorizontalBox) + SHorizontalBox::Slot() //.AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock).Text(FText::AsNumber(Item->StartFrame)) ]; } else if (ColumnName == "Stop") { return SNew(SHorizontalBox) + SHorizontalBox::Slot() //.AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock).Text(FText::AsNumber(Item->StopFrame)) ]; } else if (ColumnName == "Mirrored") { return SNew(SHorizontalBox) + SHorizontalBox::Slot() //.AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(SImage).Image(FCoreStyle::Get().GetBrush("GraphEditor.AlignNodesCenter")).RenderOpacity(Item->bIsMirrored ? 1.0f : 0.0f) ]; } return SNullWidget::NullWidget; } private: TSharedPtr<AnimDatabase::Editor::FQueryEntry> Item; }
402 Возвращает SNew(SFilterMultiColumnRow, OwnerTable).Item(Item)
```

<a id="sym-211254"></a>

## UE::AnimGen::Editor::FControllerTrainingSettingsDetails::OnGenerateRow::SFilterMultiColumnRow::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 307 · function

```
UE::AnimGen::Editor::FControllerTrainingSettingsDetails::OnGenerateRow::SFilterMultiColumnRow::SLATE_BEGIN_ARGS(SFilterMultiColumnRow)
```

AST · строки 307–307

```
307 Пустое тело функции.
```

<a id="sym-211255"></a>

## UE::AnimGen::Editor::FControllerTrainingSettingsDetails::OnGenerateRow::SFilterMultiColumnRow::SLATE_ARGUMENT

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 308 · function

```
UE::AnimGen::Editor::FControllerTrainingSettingsDetails::OnGenerateRow::SFilterMultiColumnRow::SLATE_ARGUMENT(TSharedPtr<AnimDatabase::Editor::FQueryEntry>,Item)
```

Границы Ctags · строки 308–315

```
313 Записывает в Item значение InArgs._Item
314 Вызывает SMultiColumnTableRow<TSharedPtr<AnimDatabase::Editor::FQueryEntry>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-211256"></a>

## UE::AnimGen::Editor::FControllerTrainingSettingsDetails::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 317 · function

```
TSharedRef<SWidget> UE::AnimGen::Editor::FControllerTrainingSettingsDetails::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 317–396

```
319 Если (ColumnName == "Icon")
322   Возвращает SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .MaxDesiredWidth(10.0f) .MaxDesiredHeight(10.0f) .MaxAspectRatio(1.0f) .MinAspectRatio(1.0f) [ SNew(SImage) .ColorAndOpacity(Item->Color) .Image(FCoreStyle::Get().GetBrush("GraphEditor.PinIcon")) ]
335 Иначе
335   Если (ColumnName == "Sequence")
337     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(SHyperlink).Text(FText::FromString(Item->Sequence->GetName())).OnNavigate_Lambda([this]() { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Item->Sequence); }) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock).Text(Item->bIsMirrored ? LOCTEXT("MirroredAddition", " (mirrored)") : FText::GetEmpty()) ]
358   Иначе
358     Если (ColumnName == "Start")
360       Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() //.AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock).Text(FText::AsNumber(Item->StartFrame)) ]
370     Иначе
370       Если (ColumnName == "Stop")
372         Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() //.AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock).Text(FText::AsNumber(Item->StopFrame)) ]
382       Иначе
382         Если (ColumnName == "Mirrored")
384           Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() //.AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(SImage).Image(FCoreStyle::Get().GetBrush("GraphEditor.AlignNodesCenter")).RenderOpacity(Item->bIsMirrored ? 1.0f : 0.0f) ]
395 Возвращает SNullWidget::NullWidget
```

<a id="sym-211257"></a>

## UE::AnimGen::Editor::FControllerTrainingSettingsDetails::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn::__anondab0bab00302

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 345 · function

```
UE::AnimGen::Editor::FControllerTrainingSettingsDetails::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn::__anondab0bab00302()
```

Лямбда AST · строки 345–347

```
344 Захват лямбды — [this]
346 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Item->Sequence)
```

<a id="sym-211258"></a>

## UE::AnimGen::Editor::FControllerDetails::MakeInstance

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 406 · function

```
TSharedRef<IDetailCustomization> UE::AnimGen::Editor::FControllerDetails::MakeInstance()
```

AST · строки 406–409

```
408 Возвращает MakeShared<FControllerDetails>()
```

<a id="sym-211259"></a>

## UE::AnimGen::Editor::FControllerDetails::CustomizeDetails

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 411 · function

```
void UE::AnimGen::Editor::FControllerDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 411–496

```
415 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
416 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
417 Если (Objects.Num() != 1)
417   Завершает вызов без значения
419 Объявляет — UAnimGenController* Controller = StaticCast<UAnimGenController*>(Objects[0].Pin().Get());
420 Если (!Controller)
420   Завершает вызов без значения
424 Объявляет — IDetailCategoryBuilder& ControllerCategory = DetailBuilder.EditCategory("Controller", LOCTEXT("ControllerCategory", "Controller"), ECategoryPriority::Important);
425 Вызывает ControllerCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenController, AutoEncoder), UAnimGenController::StaticClass())
426 Вызывает ControllerCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenController, FrameRate), UAnimGenController::StaticClass())
430 Если (Controller->IsValid() && Controller->TrainingSettings->Database.Get())
432   Объявляет — const UAnimDatabase* TrainingDatabase = Controller->TrainingSettings->Database.Get();
434   Объявляет — const FAnimDatabaseFrameRanges TrainingFrameRanges = Controller->TrainingSettings->FrameRanges ? UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromFunction(TrainingDatabase, UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromDatabase(TrainingDatabase), Controller->TrainingSettings->FrameRanges) : UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromDatabase(TrainingDatabase);
438   Если (UAnimDatabaseFrameRangesLibrary::FrameRangesContentHash(TrainingDatabase, TrainingFrameRanges) != Controller->TrainedFrameRangesContentHash)
440     Объявляет — FDetailWidgetRow& NeedsReimportErrorRow = ControllerCategory.AddCustomRow(LOCTEXT("ModifiedWarning", "Warning")) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(LOCTEXT("DatabaseModifiedWarningMessage", "Training Data appears to have changed since Controller was last trained.")) ] ];
455 Если (Controller->IsValid() && Controller->AutoEncoder && Controller->AutoEncoder->GetContentHash() != Controller->TrainedAutoEncoderContentHash)
457   Объявляет — FDetailWidgetRow& NeedsReimportErrorRow = ControllerCategory.AddCustomRow(LOCTEXT("ModifiedWarning", "Warning")) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Error) .Message(LOCTEXT("AutoEncoderModifiedWarningMessage", "Auto-Encoder appears to have changed since Controller was last trained. Controller may no longer function correctly.")) ] ];
471 Если (Controller->IsValid() && Controller->TrainingSettings->Behavior)
473   Объявляет — FAnimGenControlSchema ControllerSchema = UAnimGenControls::MakeControlSchema();
474   Объявляет — const FAnimGenControlSchemaElement SchemaElement = Controller->TrainingSettings->Behavior->SpecifyControl(ControllerSchema);
476   Если (Learning::Observation::GetSchemaObjectsCompatibilityHash(ControllerSchema.ObservationSchema->Schema, SchemaElement.SchemaElement) != Controller->TrainedSchemaCompatibilityHash)
478     Объявляет — FDetailWidgetRow& NeedsReimportErrorRow = ControllerCategory.AddCustomRow(LOCTEXT("ModifiedWarning", "Warning")) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Error) .Message(LOCTEXT("BehaviorModifiedWarningMessage", "Behavior appears to have changed since Controller was last trained.")) ] ];
493 Объявляет — IDetailCategoryBuilder& StatisticsCategory = DetailBuilder.EditCategory("Statistics", LOCTEXT("Statistics", "Statistics"), ECategoryPriority::Important);
494 Вызывает StatisticsCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenController, ControlEncoderSize), UAnimGenController::StaticClass())
495 Вызывает StatisticsCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGenController, DenoiserSize), UAnimGenController::StaticClass())
```

<a id="sym-211260"></a>

## UE::AnimGen::Editor::SControllerViewport::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 505 · function

```
UE::AnimGen::Editor::SControllerViewport::SLATE_BEGIN_ARGS(SControllerViewport)
```

AST · строки 505–505

```
505 Пустое тело функции.
```

<a id="sym-211261"></a>

## UE::AnimGen::Editor::SControllerViewport::SLATE_END_ARGS

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 506 · prototype

```
UE::AnimGen::Editor::SControllerViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-211262"></a>

## UE::AnimGen::Editor::SControllerViewport::Construct

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 508 · prototype

```
void UE::AnimGen::Editor::SControllerViewport::Construct(const FArguments & InArgs,const TSharedRef<FControllerToolkit> & InAssetEditorToolkit,const TSharedRef<AnimDatabase::Editor::FPreviewScene> & InPreviewScene,const FEditorModeID InModeID)
```

[Разбор связанной реализации](symbols-0212.md#sym-211271)

<a id="sym-211263"></a>

## UE::AnimGen::Editor::SControllerViewport::GetViewportWidget

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 515 · prototype

```
TSharedRef<SEditorViewport> UE::AnimGen::Editor::SControllerViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0212.md#sym-211272)

Комментарий исходника

```
~ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-211264"></a>

## UE::AnimGen::Editor::SControllerViewport::GetExtenders

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 516 · prototype

```
TSharedPtr<FExtender> UE::AnimGen::Editor::SControllerViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211273)

<a id="sym-211265"></a>

## UE::AnimGen::Editor::SControllerViewport::OnFloatingButtonClicked

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 517 · function

```
void UE::AnimGen::Editor::SControllerViewport::OnFloatingButtonClicked()
```

AST · строки 517–517

```
517 Пустое тело функции.
```

<a id="sym-211266"></a>

## UE::AnimGen::Editor::SControllerViewport::MakeEditorViewportClient

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 523 · prototype

```
TSharedRef<FEditorViewportClient> UE::AnimGen::Editor::SControllerViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0212.md#sym-211274)

Комментарий исходника

```
~SEditorViewport interface
```

<a id="sym-211267"></a>

## UE::AnimGen::Editor::SControllerViewport::BuildViewportToolbar

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 524 · prototype

```
TSharedPtr<SWidget> UE::AnimGen::Editor::SControllerViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0212.md#sym-211275)

<a id="sym-211268"></a>

## UE::AnimGen::Editor::SControllerViewportToolBar::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 544 · function

```
UE::AnimGen::Editor::SControllerViewportToolBar::SLATE_BEGIN_ARGS(SControllerViewportToolBar)
```

AST · строки 544–544

```
544 Пустое тело функции.
```

<a id="sym-211269"></a>

## UE::AnimGen::Editor::SControllerViewportToolBar::SLATE_END_ARGS

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 545 · prototype

```
UE::AnimGen::Editor::SControllerViewportToolBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-211270"></a>

## UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 548 · prototype

```
TSharedRef<SWidget> UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211277)

<a id="sym-211271"></a>

## UE::AnimGen::Editor::SControllerViewport::Construct

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 553 · function

```
void UE::AnimGen::Editor::SControllerViewport::Construct(const FArguments & InArgs,const TSharedRef<FControllerToolkit> & InAssetEditorToolkit,const TSharedRef<AnimDatabase::Editor::FPreviewScene> & InPreviewScene,const FEditorModeID InModeID)
```

AST · строки 553–568

```
559 Записывает в PreviewScenePtr значение InPreviewScene
560 Записывает в ControllerToolkit значение InAssetEditorToolkit.ToWeakPtr()
561 Записывает в ModeID значение InModeID
563 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments() .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .AddMetaData<FTagMetaData>(TEXT("AnimationTools.Viewport")) )
```

<a id="sym-211272"></a>

## UE::AnimGen::Editor::SControllerViewport::GetViewportWidget

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 570 · function

```
TSharedRef<SEditorViewport> UE::AnimGen::Editor::SControllerViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–573

```
572 Возвращает SharedThis(this)
```

<a id="sym-211273"></a>

## UE::AnimGen::Editor::SControllerViewport::GetExtenders

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 575 · function

```
TSharedPtr<FExtender> UE::AnimGen::Editor::SControllerViewport::GetExtenders() const
```

AST · строки 575–579

```
577 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
578 Возвращает Result
```

<a id="sym-211274"></a>

## UE::AnimGen::Editor::SControllerViewport::MakeEditorViewportClient

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 581 · function

```
TSharedRef<FEditorViewportClient> UE::AnimGen::Editor::SControllerViewport::MakeEditorViewportClient()
```

AST · строки 581–595

```
583 Записывает в ViewportClient значение MakeShared<AnimDatabase::Editor::FViewportClient>( PreviewScenePtr, SharedThis(this), StaticCastWeakPtr<FAssetEditorToolkit>(ControllerToolkit), ModeID)
589 Записывает в ViewportClient->ViewportType значение LVT_Perspective
590 Записывает в ViewportClient->bSetListenerPosition значение false
591 Вызывает ViewportClient->SetViewLocation(EditorViewportDefs::DefaultPerspectiveViewLocation)
592 Вызывает ViewportClient->SetViewRotation(EditorViewportDefs::DefaultPerspectiveViewRotation)
594 Возвращает ViewportClient.ToSharedRef()
```

<a id="sym-211275"></a>

## UE::AnimGen::Editor::SControllerViewport::BuildViewportToolbar

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 597 · function

```
TSharedPtr<SWidget> UE::AnimGen::Editor::SControllerViewport::BuildViewportToolbar()
```

AST · строки 597–600

```
599 Возвращает SNew(SControllerViewportToolBar, SharedThis(this), ControllerToolkit)
```

<a id="sym-211276"></a>

## UE::AnimGen::Editor::SControllerViewportToolBar::Construct

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 602 · function

```
void UE::AnimGen::Editor::SControllerViewportToolBar::Construct(const FArguments & InArgs,TSharedPtr<SControllerViewport> InViewport,TWeakPtr<FControllerToolkit> InControllerToolkit)
```

AST · строки 602–611

```
604 Вызывает SCommonEditorViewportToolbarBase::Construct( SCommonEditorViewportToolbarBase::FArguments() .AddRealtimeButton(false) .PreviewProfileController(MakeShared<FPreviewProfileController>()), InViewport)
610 Записывает в ControllerToolkit значение InControllerToolkit
```

<a id="sym-211277"></a>

## UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 613 · function

```
TSharedRef<SWidget> UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu() const
```

AST · строки 613–704

```
615 Вызывает GetInfoProvider().OnFloatingButtonClicked()
617 Объявляет — TSharedRef<SEditorViewport> ViewportRef = GetInfoProvider().GetViewportWidget();
619 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
620 Объявляет — FMenuBuilder ShowMenuBuilder(bInShouldCloseWindowAfterMenuSelection, ViewportRef->GetCommandList());
624 Вызывает ShowMenuBuilder.BeginSection("Skeleton", LOCTEXT("ShowMenu_SkeletonLabel", "Skeleton"))
626 Вызывает ShowMenuBuilder.AddMenuEntry( LOCTEXT("ShowMenu_SkeletonLabelSkeleton", "Skeleton"), LOCTEXT("ShowMenu_SkeletonLabelSkeletonToolTip", "Draw the character skeleton"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (ControllerToolkit.IsValid()) { ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawSkeleton = !ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawSkeleton; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return ControllerToolkit.IsValid() ? ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawSkeleton : false; })), NAME_None, EUserInterfaceActionType::ToggleButton)
638 Вызывает ShowMenuBuilder.AddMenuEntry( LOCTEXT("ShowMenu_SkeletonLabelLinearVelocities", "Linear Velocities"), LOCTEXT("ShowMenu_SkeletonLabelLinearVelocitiesToolTip", "Draw linear velocities"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (ControllerToolkit.IsValid()) { ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawLinearVelocities = !ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawLinearVelocities; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return ControllerToolkit.IsValid() ? ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawLinearVelocities : false; })), NAME_None, EUserInterfaceActionType::ToggleButton)
650 Вызывает ShowMenuBuilder.AddMenuEntry( LOCTEXT("ShowMenu_SkeletonLabelAngularVelocities", "Angular Velocities"), LOCTEXT("ShowMenu_SkeletonLabelAngularVelocitiesToolTip", "Draw Angular velocities"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (ControllerToolkit.IsValid()) { ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawAngularVelocities = !ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawAngularVelocities; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return ControllerToolkit.IsValid() ? ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawAngularVelocities : false; })), NAME_None, EUserInterfaceActionType::ToggleButton)
662 Вызывает ShowMenuBuilder.EndSection()
666 Вызывает ShowMenuBuilder.BeginSection("Root", LOCTEXT("ShowMenu_RootLabel", "Root"))
668 Вызывает ShowMenuBuilder.AddMenuEntry( LOCTEXT("ShowMenu_RootLabelRoot", "Root"), LOCTEXT("ShowMenu_RootLabelRootToolTip", "Draw Root"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (ControllerToolkit.IsValid()) { ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawRoot = !ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawRoot; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return ControllerToolkit.IsValid() ? ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawRoot : false; })), NAME_None, EUserInterfaceActionType::ToggleButton)
680 Вызывает ShowMenuBuilder.EndSection()
684 Вызывает ShowMenuBuilder.BeginSection("Origin", LOCTEXT("ShowMenu_OriginLabel", "Origin"))
686 Вызывает ShowMenuBuilder.AddMenuEntry( LOCTEXT("ShowMenu_OriginLabelOrigin", "Origin"), LOCTEXT("ShowMenu_OriginLabelOriginToolTip", "Draw Origin"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (ControllerToolkit.IsValid()) { ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawOrigin = !ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawOrigin; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return ControllerToolkit.IsValid() ? ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawOrigin : false; })), NAME_None, EUserInterfaceActionType::ToggleButton)
698 Вызывает ShowMenuBuilder.EndSection()
703 Возвращает ShowMenuBuilder.MakeWidget()
```

<a id="sym-211278"></a>

## UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00402

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 630 · function

```
UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00402()
```

Лямбда AST · строки 630–632

```
630 Захват лямбды — [this]
630 Если (ControllerToolkit.IsValid())
631   Записывает в ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawSkeleton значение !ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawSkeleton
```

<a id="sym-211279"></a>

## UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00502

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 634 · function

```
UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00502()
```

Лямбда AST · строки 634–634

```
634 Захват лямбды — [this]
634 Возвращает ControllerToolkit.IsValid() ? ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawSkeleton : false
```

<a id="sym-211280"></a>

## UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00602

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 642 · function

```
UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00602()
```

Лямбда AST · строки 642–644

```
642 Захват лямбды — [this]
642 Если (ControllerToolkit.IsValid())
643   Записывает в ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawLinearVelocities значение !ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawLinearVelocities
```

<a id="sym-211281"></a>

## UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00702

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 646 · function

```
UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00702()
```

Лямбда AST · строки 646–646

```
646 Захват лямбды — [this]
646 Возвращает ControllerToolkit.IsValid() ? ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawLinearVelocities : false
```

<a id="sym-211282"></a>

## UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00802

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 654 · function

```
UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00802()
```

Лямбда AST · строки 654–656

```
654 Захват лямбды — [this]
654 Если (ControllerToolkit.IsValid())
655   Записывает в ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawAngularVelocities значение !ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawAngularVelocities
```

<a id="sym-211283"></a>

## UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00902

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 658 · function

```
UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00902()
```

Лямбда AST · строки 658–658

```
658 Захват лямбды — [this]
658 Возвращает ControllerToolkit.IsValid() ? ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawAngularVelocities : false
```

<a id="sym-211284"></a>

## UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00a02

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 672 · function

```
UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00a02()
```

Лямбда AST · строки 672–674

```
672 Захват лямбды — [this]
672 Если (ControllerToolkit.IsValid())
673   Записывает в ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawRoot значение !ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawRoot
```

<a id="sym-211285"></a>

## UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00b02

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 676 · function

```
UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00b02()
```

Лямбда AST · строки 676–676

```
676 Захват лямбды — [this]
676 Возвращает ControllerToolkit.IsValid() ? ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawRoot : false
```

<a id="sym-211286"></a>

## UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00c02

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 690 · function

```
UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00c02()
```

Лямбда AST · строки 690–692

```
690 Захват лямбды — [this]
690 Если (ControllerToolkit.IsValid())
691   Записывает в ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawOrigin значение !ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawOrigin
```

<a id="sym-211287"></a>

## UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00d02

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 694 · function

```
UE::AnimGen::Editor::SControllerViewportToolBar::GenerateShowMenu::__anondab0bab00d02()
```

Лямбда AST · строки 694–694

```
694 Захват лямбды — [this]
694 Возвращает ControllerToolkit.IsValid() ? ControllerToolkit.Pin()->Controller->ViewportSettings->bDrawOrigin : false
```

<a id="sym-211288"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::FControllerTrainingModel

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 708 · prototype

```
UE::AnimGen::Editor::FControllerTrainingModel::FControllerTrainingModel()
```

Явное объявление · строки 708–708

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-211289"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::FControllerTrainingModel

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 709 · function

```
UE::AnimGen::Editor::FControllerTrainingModel::FControllerTrainingModel(TWeakPtr<FControllerToolkit> InToolkit)
```

AST · строки 709–709

```
709 Инициализирует — : Toolkit(InToolkit)
709 Пустое тело функции.
```

<a id="sym-211290"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::~FControllerTrainingModel

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 710 · function

```
UE::AnimGen::Editor::FControllerTrainingModel::~FControllerTrainingModel()
```

AST · строки 710–710

```
710 Если (IsTraining())
710   Вызывает StopTraining()
```

<a id="sym-211291"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::IsEmpty

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 712 · function

```
bool UE::AnimGen::Editor::FControllerTrainingModel::IsEmpty() const
```

AST · строки 712–720

```
714 Если (TSharedPtr<FControllerToolkit> ToolkitPtr = Toolkit.Pin())
716   Возвращает !ToolkitPtr->Controller->IsValid()
719 Возвращает false
```

<a id="sym-211292"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::StartTraining

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 722 · function

```
void UE::AnimGen::Editor::FControllerTrainingModel::StartTraining()
```

AST · строки 722–1526

```
724 Если (IsTraining())
724   Завершает вызов без значения
745 Если (TSharedPtr<FControllerToolkit> ToolkitPtr = Toolkit.Pin())
749   Записывает в ErrorMessage значение FText()
753   Объявляет — UAnimGenController* Controller = ToolkitPtr->Controller;
755   Объявляет — UAnimDatabase* TrainingDatabase = Controller->TrainingSettings->Database.LoadSynchronous();
757   Если (!TrainingDatabase)
759     Записывает в ErrorMessage значение LOCTEXT("DatabaseNotProvidedError", "Error: Database not Provided")
760     Завершает вызов без значения
763   Объявляет — USkeleton* TrainingSkeleton = TrainingDatabase->GetSkeleton();
765   Если (!TrainingSkeleton)
767     Записывает в ErrorMessage значение LOCTEXT("SkeletonNotProvidedError", "Error: Database contains no Skeleton")
768     Завершает вызов без значения
771   Объявляет — UAnimGenAutoEncoder* TrainingAutoEncoder = Controller->TrainingSettings->AutoEncoder.LoadSynchronous();
773   Если (!TrainingAutoEncoder)
775     Записывает в ErrorMessage значение LOCTEXT("AutoEncoderNotProvidedError", "Error: AutoEncoder not Provided")
776     Завершает вызов без значения
779   Если (!TrainingAutoEncoder->IsValid())
781     Записывает в ErrorMessage значение LOCTEXT("AutoEncoderNotTrainedError", "Error: AutoEncoder not Trained")
782     Завершает вызов без значения
785   Объявляет — const UAnimGenBehavior* Behavior = Controller->TrainingSettings->Behavior;
787   Если (!Behavior)
789     Записывает в ErrorMessage значение LOCTEXT("BehaviorNotProvidedError", "Error: Behavior not Provided")
790     Завершает вызов без значения
795   Объявляет — const FAnimDatabaseFrameRanges TrainingFrameRanges = Controller->TrainingSettings->FrameRanges ? UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromFunction(TrainingDatabase, UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromDatabase(TrainingDatabase), Controller->TrainingSettings->FrameRanges) : UAnimDatabaseFrameRangesLibrary::MakeFrameRangesFromDatabase(TrainingDatabase);
799   Объявляет — const int32 TrainingRangesTotalRangeNum = TrainingFrameRanges.FrameRangeSet->GetTotalRangeNum();
801   Если (TrainingRangesTotalRangeNum == 0)
803     Записывает в ErrorMessage значение LOCTEXT("TrainingFrameEmptyError", "Error: Training Frame Ranges are empty")
804     Завершает вызов без значения
809   Объявляет — TArray<int32> TrainingRangeSequenceIndices;
810   Вызывает TrainingRangeSequenceIndices.SetNumUninitialized(TrainingRangesTotalRangeNum)
811   Вызывает Learning::FrameRangeSet::AllRangeSequences(TrainingRangeSequenceIndices, *TrainingFrameRanges.FrameRangeSet)
813   Цикл — for (int32 RangeIdx = 0; RangeIdx < TrainingRangesTotalRangeNum; RangeIdx++)
815     Объявляет — const UAnimSequence* AnimSequence = TrainingDatabase->GetAnimSequence(TrainingRangeSequenceIndices[RangeIdx]);
817     Если (!AnimSequence)
819       Записывает в ErrorMessage значение LOCTEXT("NullAnimationError", "Error: Training data contains null animations.")
820       Завершает вызов без значения
823     Если (AnimSequence->IsValidAdditive())
825       Записывает в ErrorMessage значение FText::Format(LOCTEXT("AdditiveAnimationError", "Error: Training data contains additive animations: {0}."), FText::FromString(AnimSequence->GetName()))
826       Завершает вызов без значения
832   Объявляет — FAnimGenControlSchema ControllerSchema = UAnimGenControls::MakeControlSchema();
833   Объявляет — const FAnimGenControlSchemaElement SchemaElement = Behavior->SpecifyControl(ControllerSchema);
835   Если (!ControllerSchema.ObservationSchema->Schema.IsValid(SchemaElement.SchemaElement))
837     Записывает в ErrorMessage значение LOCTEXT("InvalidSchemaError", "Error: Invalid Schema Element returned")
838     Завершает вызов без значения
843   Объявляет — FAnimGenControlObject ControlObject = UAnimGenControls::MakeControlObject();
844   Объявляет — TArray<FAnimGenControlSet> ControlSets;
845   Вызывает Behavior->MakeControlSets(ControlSets, ControlObject, TrainingDatabase, TrainingFrameRanges)
847   Объявляет — const int32 ControlSetNum = ControlSets.Num();
849   Если (ControlSets.IsEmpty())
851     Записывает в ErrorMessage значение LOCTEXT("NoControlSetsError", "Error: No Control Sets Provided for Training")
852     Завершает вызов без значения
855   Цикл — for (int32 ControlSetIdx = 0; ControlSetIdx < ControlSetNum; ControlSetIdx++)
857     Если (!ControlSets[ControlSetIdx].IsValid())
859       Записывает в ErrorMessage значение LOCTEXT("InvalidControlSetsError", "Error: Invalid Control Sets Provided for Training")
860       Завершает вызов без значения
863     Объявляет — const int32 ControlSetObjectNum = ControlSets[ControlSetIdx].GetControls().Num();
865     Цикл — for (int32 ControlSetObjectIdx = 0; ControlSetObjectIdx < ControlSetObjectNum; ControlSetObjectIdx++)
867       Если (!UAnimGenControls::ValidateControlObjectMatchesSchema( ControllerSchema, SchemaElement, ControlObject, ControlSets[ControlSetIdx].GetControls()[ControlSetObjectIdx]))
873         Записывает в ErrorMessage значение LOCTEXT("InvalidControlSetObject", "Error: Control Set does not match format given by SpecifyControls (see log)")
874         Завершает вызов без значения
881   Объявляет — FAnimDatabaseFrameRanges DatabaseFrameRanges = UAnimGenControls::ControlSetFrameRanges(ControlSets[0]);
882   Цикл — for (int32 ControlSetIdx = 1; ControlSetIdx < ControlSetNum; ControlSetIdx++)
884     Записывает в DatabaseFrameRanges значение UAnimDatabaseFrameRangesLibrary::FrameRangesUnion(DatabaseFrameRanges, UAnimGenControls::ControlSetFrameRanges(ControlSets[ControlSetIdx]))
887   Объявляет — const int32 DatabaseTotalRangeNum = DatabaseFrameRanges.FrameRangeSet->GetTotalRangeNum();
889   Если (DatabaseTotalRangeNum == 0)
891     Записывает в ErrorMessage значение LOCTEXT("ControlSetsNoRangesError", "Error: Control Sets contain no ranges.")
892     Завершает вызов без значения
895   Объявляет — const int32 DatabaseTotalFrameNum = DatabaseFrameRanges.FrameRangeSet->GetTotalFrameNum();
897   Если (DatabaseTotalFrameNum == 0)
899     Записывает в ErrorMessage значение LOCTEXT("ControlSetsNoFramesError", "Error: Control Sets contain no frames.")
900     Завершает вызов без значения
905   Объявляет — const int32 AttributeNum = TrainingAutoEncoder->TrainedFrameAttributes.Num();
907   Объявляет — TArray<FAnimDatabaseFrameAttribute> TrainingDatabaseFrameAttributes;
908   Вызывает TrainingDatabaseFrameAttributes.SetNum(AttributeNum)
909   Цикл — for (int32 AttributeIdx = 0; AttributeIdx < AttributeNum; AttributeIdx++)
911     Записывает в TrainingDatabaseFrameAttributes[AttributeIdx] значение UAnimDatabaseFrameAttributeLibrary::MakeFrameAttributeFromFunction( TrainingDatabase, TrainingFrameRanges, TrainingAutoEncoder->TrainedFrameAttributes[AttributeIdx].FrameAttribute)
916     Если (!TrainingDatabaseFrameAttributes[AttributeIdx].IsValid() || TrainingAutoEncoder->AttributeTypes[AttributeIdx] != TrainingDatabaseFrameAttributes[AttributeIdx].Type)
919       Записывает в ErrorMessage значение LOCTEXT("AttributesTypesNotMatchingError", "Error: Attribute Types don't match previous used for training AutoEncoder.")
920       Завершает вызов без значения
926   Объявляет — const int32 RequiredBoneNum = TrainingAutoEncoder->AutoEncodedRequiredBoneIndices.Num();
928   Объявляет — TArray<int32> DatabaseRequiredBones;
929   Вызывает DatabaseRequiredBones.SetNumUninitialized(RequiredBoneNum)
930   Цикл — for (int32 BoneIdx = 0; BoneIdx < RequiredBoneNum; BoneIdx++)
932     Объявляет — const FName BoneName = TrainingAutoEncoder->GetBoneName(TrainingAutoEncoder->AutoEncodedRequiredBoneIndices[BoneIdx]);
933     Записывает в DatabaseRequiredBones[BoneIdx] значение TrainingDatabase->FindBoneIndex(BoneName)
934     Если (DatabaseRequiredBones[BoneIdx] == INDEX_NONE)
936       Записывает в ErrorMessage значение FText::Format( LOCTEXT("MissingBoneError", "Error: Bone {0} from AutoEncoder no longer found in database."), FText::FromName(BoneName))
939       Завершает вызов без значения
945   Записывает в Controller->AutoEncoder значение TrainingAutoEncoder
946   Записывает в Controller->ControlSchema значение ControllerSchema
947   Записывает в Controller->ControlSchemaElement значение SchemaElement
948   Записывает в Controller->FrameRate значение Controller->TrainingSettings->Database->GetFrameRate()
950   Записывает в Controller->TrainedFrameRangesContentHash значение UAnimDatabaseFrameRangesLibrary::FrameRangesContentHash(TrainingDatabase, TrainingFrameRanges)
951   Записывает в Controller->TrainedAutoEncoderContentHash значение Controller->AutoEncoder->GetContentHash()
952   Записывает в Controller->TrainedSchemaCompatibilityHash значение Learning::Observation::GetSchemaObjectsCompatibilityHash( ControllerSchema.ObservationSchema->Schema, SchemaElement.SchemaElement)
959   Объявляет — UE::AnimDatabase::FPoseData PoseData;
960   Вызывает PoseData.Resize(DatabaseTotalFrameNum, RequiredBoneNum, TrainingAutoEncoder->GetAttributeTypes(), TrainingAutoEncoder->GetAttributeNames())
964   Объявляет — TLearningArray<1, int32> DatabaseRangeSequenceIndices;
965   Вызывает DatabaseRangeSequenceIndices.SetNumUninitialized({ DatabaseTotalRangeNum })
966   Вызывает UE::Learning::FrameRangeSet::AllRangeSequences(DatabaseRangeSequenceIndices, *DatabaseFrameRanges.FrameRangeSet)
971   Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("LoadingAnimationData", "Loading Animation Data"));
972   Вызывает SlowTask.MakeDialog()
974   Вызывает TrainingDatabase->WaitForCompressionOnAnimSequencesFromArrayView(DatabaseRangeSequenceIndices)
978   Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("SamplingAnimationData", "Sampling Animation Data"));
979   Вызывает SlowTask.MakeDialog()
981   Вызывает ParallelFor(DatabaseTotalRangeNum, [ this, TrainingDatabase, &DatabaseRangeSequenceIndices, &PoseData, &DatabaseFrameRanges, &TrainingDatabaseFrameAttributes, TrainingAutoEncoder, &DatabaseRequiredBones](int32 RangeIdx) { TrainingDatabase->GetPoseSubsetData( PoseData.Slice( DatabaseFrameRanges.FrameRangeSet->GetAllRangeOffsets()[RangeIdx], DatabaseFrameRanges.FrameRangeSet->GetAllRangeLengths()[RangeIdx]), DatabaseRangeSequenceIndices[RangeIdx], DatabaseFrameRanges.FrameRangeSet->GetAllRangeStarts()[RangeIdx], DatabaseRequiredBones, TrainingDatabaseFrameAttributes); })
1008   Объявляет — const int32 PoseVectorSize = TrainingAutoEncoder->GetPoseVectorSize();
1010   Объявляет — TLearningArray<2, float> PoseVectors;
1011   Вызывает PoseVectors.SetNumUninitialized({ DatabaseTotalFrameNum, PoseVectorSize })
1014   Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("ComputingPoseVectors", "Computing Pose Vectors"));
1015   Вызывает SlowTask.MakeDialog()
1017   Вызывает UE::Learning::SlicedParallelFor(DatabaseTotalFrameNum, 512, [TrainingAutoEncoder, &PoseVectors, &PoseData](int32 SliceStart, int32 SliceLength) { TrainingAutoEncoder->ToPoseVectors( PoseVectors.Slice(SliceStart, SliceLength), PoseData.ConstSlice(SliceStart, SliceLength), TrainingAutoEncoder->AutoEncodedRequiredBoneIndices); TrainingAutoEncoder->NormalizePoseVectors(PoseVectors.Slice(SliceStart, SliceLength)); })
1028   Вызывает PoseData.Empty()
1036   Объявляет — const int32 PoseEncodingSize = TrainingAutoEncoder->GetEncodingSize();
1038   Записывает в EncodedVectors значение UE::Learning::SharedMemory::Allocate<2, float>({ DatabaseTotalFrameNum, PoseEncodingSize })
1041   Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("EncodingPoseVectors", "Encoding Pose Vectors"));
1042   Вызывает SlowTask.MakeDialog()
1044   Объявляет — TSharedPtr<UE::Learning::FNeuralNetworkInference> BatchInference = TrainingAutoEncoder->EncoderNetwork->GetNetwork()->CreateInferenceObject(DatabaseTotalFrameNum);
1045   Вызывает BatchInference->Evaluate(EncodedVectors.View, PoseVectors)
1046   Вызывает BatchInference.Reset()
1049   Вызывает PoseVectors.Empty()
1054   Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("NormalizeEncodedPoseVectors", "Normalizing Encoded Pose Vectors"));
1055   Вызывает SlowTask.MakeDialog()
1057   Вызывает Controller->EncodedPoseMeans.SetNumZeroed(PoseEncodingSize)
1058   Вызывает Controller->EncodedPoseStds.SetNumZeroed(PoseEncodingSize)
1059   Вызывает Controller->EncodedPoseMins.SetNumZeroed(PoseEncodingSize)
1060   Вызывает Controller->EncodedPoseMaxs.SetNumZeroed(PoseEncodingSize)
1062   Вызывает UE::AnimDatabase::Math::ComputeMeanStd( TLearningArrayView<1, float>(Controller->EncodedPoseMeans.GetData(), PoseEncodingSize), TLearningArrayView<1, float>(Controller->EncodedPoseStds.GetData(), PoseEncodingSize), EncodedVectors.View)
1067   Вызывает UE::AnimDatabase::Math::ComputeMinMax( TLearningArrayView<1, float>(Controller->EncodedPoseMins.GetData(), PoseEncodingSize), TLearningArrayView<1, float>(Controller->EncodedPoseMaxs.GetData(), PoseEncodingSize), EncodedVectors.View)
1072   Объявляет — float EncodedPoseStdStd = 0.0f;
1073   Вызывает UE::AnimDatabase::Math::ComputeMeanStd(Controller->EncodedPoseNormalizationScale, EncodedPoseStdStd, Controller->EncodedPoseStds)
1075   Вызывает Controller->NormalizeEncodedPoseVectorsInplace(EncodedVectors.View)
1079   Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("RecomputePoseVectorsStd", "Recomputing Encoding Pose Vectors Stds"));
1080   Вызывает SlowTask.MakeDialog()
1082   Объявляет — TLearningArray<1, float> NormalizedPoseMeans;
1083   Вызывает NormalizedPoseMeans.SetNumZeroed({ PoseEncodingSize })
1084   Вызывает Controller->NormalizedPoseStds.SetNumZeroed(PoseEncodingSize)
1086   Вызывает UE::AnimDatabase::Math::ComputeMeanStd( NormalizedPoseMeans, TLearningArrayView<1, float>(Controller->NormalizedPoseStds.GetData(), PoseEncodingSize), EncodedVectors.View)
1091   Вызывает NormalizedPoseMeans.Empty()
1094   Объявляет — TLearningArray<2, float> BlockNormalizePoseStds;
1095   Вызывает BlockNormalizePoseStds.SetNumUninitialized({ 4, PoseEncodingSize })
1096   Вызывает Learning::Array::Copy(BlockNormalizePoseStds[0], TLearningArrayView<1, float>(Controller->NormalizedPoseStds))
1097   Вызывает Learning::Array::Copy(BlockNormalizePoseStds[1], TLearningArrayView<1, float>(Controller->NormalizedPoseStds))
1098   Вызывает Learning::Array::Copy(BlockNormalizePoseStds[2], TLearningArrayView<1, float>(Controller->NormalizedPoseStds))
1099   Вызывает Learning::Array::Copy(BlockNormalizePoseStds[3], TLearningArrayView<1, float>(Controller->NormalizedPoseStds))
1105   Объявляет — const int32 ControlSchemaVectorSize = ControllerSchema.ObservationSchema->Schema.GetObservationVectorSize(SchemaElement.SchemaElement);
1106   Объявляет — const int32 ControlSchemaEncodedVectorSize = ControllerSchema.ObservationSchema->Schema.GetEncodedVectorSize(SchemaElement.SchemaElement);
1107   Объявляет — const int32 ControlSchemaDistributionVectorSize = ControllerSchema.ObservationSchema->Schema.GetObservationDistributionVectorSize(SchemaElement.SchemaElement);
1109   Записывает в Controller->ControlVectorSize значение ControlSchemaVectorSize
1110   Записывает в Controller->EncodedControlVectorSize значение ControlSchemaEncodedVectorSize
1111   Записывает в Controller->ControlDistributionVectorSize значение ControlSchemaDistributionVectorSize
1115   Объявляет — int32 ControlTotalFrameNum = 0;
1116   Объявляет — int32 TotalRangeNum = 0;
1118   Цикл — for (int32 ControlSetIdx = 0; ControlSetIdx < ControlSetNum; ControlSetIdx++)
1120     Вызывает check(ControlSets[ControlSetIdx].GetControls().Num() == ControlSets[ControlSetIdx].Data->FrameRangeSet.GetTotalFrameNum())
1121     Обновляет ControlTotalFrameNum операцией += с ControlSets[ControlSetIdx].GetControls().Num()
1122     Обновляет TotalRangeNum операцией += с ControlSets[ControlSetIdx].Data->FrameRangeSet.GetTotalRangeNum()
1125   Объявляет — TArray<int32, TInlineAllocator<32>> RangeSequenceIndices;
1126   Вызывает RangeSequenceIndices.SetNumUninitialized(TotalRangeNum)
1128   Записывает в RangeControlStarts значение UE::Learning::SharedMemory::Allocate<1, int32>({ TotalRangeNum })
1129   Записывает в RangeEncodedStarts значение UE::Learning::SharedMemory::Allocate<1, int32>({ TotalRangeNum })
1130   Записывает в RangeLengths значение UE::Learning::SharedMemory::Allocate<1, int32>({ TotalRangeNum })
1131   Записывает в ControlVectors значение UE::Learning::SharedMemory::Allocate<2, float>({ ControlTotalFrameNum, Controller->ControlVectorSize })
1133   Вызывает Controller->ControlVectorDistributionMins.SetNumZeroed(ControlSchemaDistributionVectorSize)
1134   Вызывает Controller->ControlVectorDistributionMaxs.SetNumZeroed(ControlSchemaDistributionVectorSize)
1136   Вызывает UE::Learning::Observation::InitObservationDistributionMinMax( Controller->ControlVectorDistributionMins, Controller->ControlVectorDistributionMaxs)
1140   Объявляет — int32 RangeOffset = 0;
1141   Объявляет — int32 ControlVectorOffset = 0;
1144   Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("ComputingControlVectors", "Computing Control Vectors"));
1145   Вызывает SlowTask.MakeDialog()
1147   Цикл — for (int32 ControlSetIdx = 0; ControlSetIdx < ControlSetNum; ControlSetIdx++)
1149     Объявляет — const UE::Learning::FFrameRangeSet& ControlSetTag = ControlSets[ControlSetIdx].Data->FrameRangeSet;
1151     Объявляет — int32 ControlObjectOffset = 0;
1153     Объявляет — const int32 EntryNum = ControlSetTag.GetEntryNum();
1155     Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
1157       Объявляет — const int32 SequenceIdx = ControlSetTag.GetEntrySequence(EntryIdx);
1158       Объявляет — const int32 RangeNum = ControlSetTag.GetEntryRangeNum(EntryIdx);
1160       Цикл — for (int32 RangeIdx = 0; RangeIdx < RangeNum; RangeIdx++)
1164         Объявляет — const int32 TagRangeStartFrame = ControlSetTag.GetEntryRangeStart(EntryIdx, RangeIdx);
1165         Объявляет — const int32 TagRangeFrameNum = ControlSetTag.GetEntryRangeLength(EntryIdx, RangeIdx);
1167         Объявляет — int32 DatabaseRangeEntryIdxStart = INDEX_NONE;
1168         Объявляет — int32 DatabaseRangeRangeIdxStart = INDEX_NONE;
1169         Объявляет — int32 DatabaseRangeRangeFrameStart = INDEX_NONE;
1170         Объявляет — int32 DatabaseRangeEntryIdxEnd = INDEX_NONE;
1171         Объявляет — int32 DatabaseRangeRangeIdxEnd = INDEX_NONE;
1172         Объявляет — int32 DatabaseRangeRangeFrameEnd = INDEX_NONE;
1173         Объявляет — const bool bFoundStart = DatabaseFrameRanges.FrameRangeSet->Find(DatabaseRangeEntryIdxStart, DatabaseRangeRangeIdxStart, DatabaseRangeRangeFrameStart, SequenceIdx, TagRangeStartFrame);
1174         Объявляет — const bool bFoundEnd = DatabaseFrameRanges.FrameRangeSet->Find(DatabaseRangeEntryIdxEnd, DatabaseRangeRangeIdxEnd, DatabaseRangeRangeFrameEnd, SequenceIdx, TagRangeStartFrame + TagRangeFrameNum - 1);
1176         Вызывает check(bFoundStart && bFoundEnd && DatabaseRangeEntryIdxStart == DatabaseRangeEntryIdxEnd && DatabaseRangeRangeIdxStart == DatabaseRangeRangeIdxEnd)
1178         Объявляет — const int32 FrameOffset = DatabaseFrameRanges.FrameRangeSet->GetEntryRangeOffset(DatabaseRangeEntryIdxStart, DatabaseRangeRangeIdxStart);
1180         Записывает в RangeSequenceIndices[RangeOffset] значение SequenceIdx
1181         Записывает в RangeEncodedStarts.View[RangeOffset] значение FrameOffset + DatabaseRangeRangeFrameStart
1182         Записывает в RangeControlStarts.View[RangeOffset] значение ControlVectorOffset
1183         Записывает в RangeLengths.View[RangeOffset] значение TagRangeFrameNum
1187         Цикл — for (int32 ControlFrameIdx = 0; ControlFrameIdx < TagRangeFrameNum; ControlFrameIdx++)
1189           Вызывает UE::Learning::Observation::SetVectorFromObject( ControlVectors.View[ControlVectorOffset + ControlFrameIdx], ControllerSchema.ObservationSchema->Schema, SchemaElement.SchemaElement, ControlObject.ObservationObject->Object, ControlSets[ControlSetIdx].GetControls()[ControlObjectOffset + ControlFrameIdx].ObjectElement)
1196           Вызывает UE::Learning::Observation::FitObservationDistributionMinMax( Controller->ControlVectorDistributionMins, Controller->ControlVectorDistributionMaxs, ControlVectors.View[ControlVectorOffset + ControlFrameIdx], ControllerSchema.ObservationSchema->Schema, SchemaElement.SchemaElement)
1206         Обновляет ControlObjectOffset операцией += с TagRangeFrameNum
1207         Обновляет ControlVectorOffset операцией += с TagRangeFrameNum
1208         Операция — RangeOffset++
1212     Вызывает check(ControlObjectOffset == ControlSets[ControlSetIdx].Data->FrameRangeSet.GetTotalFrameNum())
1216   Вызывает check(RangeOffset == TotalRangeNum)
1217   Вызывает check(ControlVectorOffset == ControlTotalFrameNum)
1219   Вызывает ControlObject.ObservationObject->Object.Empty()
1223   Объявляет — UE::NNE::RuntimeBasic::FModelBuilder::EActivationFunction BuilderActivationFunction = UE::NNE::RuntimeBasic::FModelBuilder::EActivationFunction::ReLU;
1224   Выбор ветви — switch (Controller->TrainingSettings->ActivationFunction)
1226     Ветка EAnimGenActivationFunction::ReLU
1226       Записывает в BuilderActivationFunction значение UE::NNE::RuntimeBasic::FModelBuilder::EActivationFunction::ReLU
1226       Выходит из ближайшего цикла или switch — break;
1227     Ветка EAnimGenActivationFunction::ELU
1227       Записывает в BuilderActivationFunction значение UE::NNE::RuntimeBasic::FModelBuilder::EActivationFunction::ELU
1227       Выходит из ближайшего цикла или switch — break;
1228     Ветка EAnimGenActivationFunction::TanH
1228       Записывает в BuilderActivationFunction значение UE::NNE::RuntimeBasic::FModelBuilder::EActivationFunction::TanH
1228       Выходит из ближайшего цикла или switch — break;
1229     Ветка EAnimGenActivationFunction::GELU
1229       Записывает в BuilderActivationFunction значение UE::NNE::RuntimeBasic::FModelBuilder::EActivationFunction::GELU
1229       Выходит из ближайшего цикла или switch — break;
1230     Ветка default
1230       Вызывает checkNoEntry()
1233   Объявляет — UE::Learning::Observation::FNetworkSettings ControlNetworkSettings;
1234   Записывает в ControlNetworkSettings.bUseCompressedLinearLayers значение Controller->TrainingSettings->bUseCompressedLinearLayers
1235   Выбор ветви — switch (Controller->TrainingSettings->WeightInit)
1237     Ветка EAnimGenWeightInit::Gaussian
1237       Записывает в ControlNetworkSettings.WeightInitialization значение UE::Learning::Observation::EWeightInitialization::KaimingGaussian
1237       Выходит из ближайшего цикла или switch — break;
1238     Ветка EAnimGenWeightInit::Uniform
1238       Записывает в ControlNetworkSettings.WeightInitialization значение UE::Learning::Observation::EWeightInitialization::KaimingUniform
1238       Выходит из ближайшего цикла или switch — break;
1239     Ветка default
1239       Вызывает checkNoEntry()
1242   Объявляет — UE::NNE::RuntimeBasic::FModelBuilder::FLinearLayerSettings LODLinearLayerSettings;
1243   Записывает в LODLinearLayerSettings.Type значение Controller->TrainingSettings->bUseCompressedLinearLayers ? UE::NNE::RuntimeBasic::FModelBuilder::ELinearLayerType::Compressed : UE::NNE::RuntimeBasic::FModelBuilder::ELinearLayerType::Normal
1246   Выбор ветви — switch (Controller->TrainingSettings->WeightInit)
1248     Ветка EAnimGenWeightInit::Gaussian
1248       Записывает в LODLinearLayerSettings.WeightInitializationSettings.Type значение UE::NNE::RuntimeBasic::FModelBuilder::EWeightInitializationType::KaimingGaussian
1248       Выходит из ближайшего цикла или switch — break;
1249     Ветка EAnimGenWeightInit::Uniform
1249       Записывает в LODLinearLayerSettings.WeightInitializationSettings.Type значение UE::NNE::RuntimeBasic::FModelBuilder::EWeightInitializationType::KaimingUniform
1249       Выходит из ближайшего цикла или switch — break;
1250     Ветка default
1250       Вызывает checkNoEntry()
1253   Объявляет — UE::NNE::RuntimeBasic::FModelBuilder ControllerBuilder(UE::Learning::Random::Int(Controller->TrainingSettings->RandomSeed ^ 0x5846ab8d));
1257   Объявляет — UE::NNE::RuntimeBasic::FModelBuilderElement ControllerEncoderElement;
1258   Вызывает UE::Learning::Observation::MakeEncoderNetworkModelBuilderElementFromSchema( ControllerEncoderElement, ControllerBuilder, ControllerSchema.ObservationSchema->Schema, SchemaElement.SchemaElement, ControlNetworkSettings)
1266   Объявляет — int32 ControllerCompatibilityHash = 0;
1267   Объявляет — TArray<uint8> ControllerFileData;
1268   Объявляет — uint32 ControllerInputSize, ControllerOutputSize;
1269   Вызывает ControllerBuilder.WriteFileDataAndReset( ControllerFileData, ControllerInputSize, ControllerOutputSize, ControllerEncoderElement)
1272   Записывает в Controller->ControlEncoderNetwork значение NewObject<ULearningNeuralNetworkData>(Controller)
1273   Вызывает Controller->ControlEncoderNetwork->Init(ControllerInputSize, ControllerOutputSize, ControllerCompatibilityHash, ControllerFileData)
1274   Вызывает ControllerFileData.Empty()
1276   Записывает в ControlEncoderNetworkData значение UE::Learning::SharedMemory::Allocate<1, uint8>({ Controller->ControlEncoderNetwork->GetSnapshotByteNum() })
1277   Вызывает Controller->ControlEncoderNetwork->SaveToSnapshot(MakeArrayView<uint8>(ControlEncoderNetworkData.View.GetData(), ControlEncoderNetworkData.View.Num()))
1280   Объявляет — int32 LOD0CompatibilityHash = 0;
1281   Объявляет — TArray<uint8> LOD0FileData;
1282   Объявляет — uint32 LOD0InputSize, LOD0OutputSize;
1283   Объявляет — UE::NNE::RuntimeBasic::FModelBuilder LOD0Builder(UE::Learning::Random::Int(Controller->TrainingSettings->RandomSeed ^ 0x5846ab8c));
1285   Вызывает LOD0Builder.WriteFileDataAndReset( LOD0FileData, LOD0InputSize, LOD0OutputSize, LOD0Builder.MakeSequence({ LOD0Builder.MakeResidualMLPWithLayerNorm( // [ Prev, Noise, Control ] PoseEncodingSize * 5 + Controller->EncodedControlVectorSize, PoseEncodingSize * 4, Controller->TrainingSettings->LOD0HiddenUnitNum, Controller->TrainingSettings->LOD0LayerNum, BuilderActivationFunction, false, LODLinearLayerSettings), LOD0Builder.MakeDenormalize(PoseEncodingSize * 4, LOD0Builder.MakeValuesZero(PoseEncodingSize * 4), BlockNormalizePoseStds.Flatten()) }))
1302   Записывает в Controller->LOD0Network значение NewObject<ULearningNeuralNetworkData>(Controller)
1303   Вызывает Controller->LOD0Network->Init(LOD0InputSize, LOD0OutputSize, LOD0CompatibilityHash, LOD0FileData)
1304   Вызывает LOD0FileData.Empty()
1306   Записывает в LOD0NetworkData значение UE::Learning::SharedMemory::Allocate<1, uint8>({ Controller->LOD0Network->GetSnapshotByteNum() })
1307   Вызывает Controller->LOD0Network->SaveToSnapshot(MakeArrayView<uint8>(LOD0NetworkData.View.GetData(), LOD0NetworkData.View.Num()))
1311   Объявляет — int32 LOD1CompatibilityHash = 0;
1312   Объявляет — TArray<uint8> LOD1FileData;
1313   Объявляет — uint32 LOD1InputSize, LOD1OutputSize;
1314   Объявляет — UE::NNE::RuntimeBasic::FModelBuilder LOD1Builder(UE::Learning::Random::Int(Controller->TrainingSettings->RandomSeed ^ 0x5846ab8c));
1316   Вызывает LOD1Builder.WriteFileDataAndReset( LOD1FileData, LOD1InputSize, LOD1OutputSize, LOD1Builder.MakeSequence({ LOD1Builder.MakeResidualMLPWithLayerNorm( // [ Prev, Noise, Control ] PoseEncodingSize * 5 + Controller->EncodedControlVectorSize, PoseEncodingSize * 4, Controller->TrainingSettings->LOD1HiddenUnitNum, Controller->TrainingSettings->LOD1LayerNum, BuilderActivationFunction, false, LODLinearLayerSettings), LOD1Builder.MakeDenormalize(PoseEncodingSize * 4, LOD1Builder.MakeValuesZero(PoseEncodingSize * 4), BlockNormalizePoseStds.Flatten()) }))
1333   Записывает в Controller->LOD1Network значение NewObject<ULearningNeuralNetworkData>(Controller)
1334   Вызывает Controller->LOD1Network->Init(LOD1InputSize, LOD1OutputSize, LOD1CompatibilityHash, LOD1FileData)
1335   Вызывает LOD1FileData.Empty()
1337   Записывает в LOD1NetworkData значение UE::Learning::SharedMemory::Allocate<1, uint8>({ Controller->LOD1Network->GetSnapshotByteNum() })
1338   Вызывает Controller->LOD1Network->SaveToSnapshot(MakeArrayView<uint8>(LOD1NetworkData.View.GetData(), LOD1NetworkData.View.Num()))
1342   Объявляет — int32 LOD2CompatibilityHash = 0;
1343   Объявляет — TArray<uint8> LOD2FileData;
1344   Объявляет — uint32 LOD2InputSize, LOD2OutputSize;
1345   Объявляет — UE::NNE::RuntimeBasic::FModelBuilder LOD2Builder(UE::Learning::Random::Int(Controller->TrainingSettings->RandomSeed ^ 0x5846ab8c));
1347   Вызывает LOD2Builder.WriteFileDataAndReset( LOD2FileData, LOD2InputSize, LOD2OutputSize, LOD2Builder.MakeSequence({ LOD2Builder.MakeResidualMLPWithLayerNorm( // [ Prev, Noise, Control ] PoseEncodingSize * 5 + Controller->EncodedControlVectorSize, PoseEncodingSize * 4, Controller->TrainingSettings->LOD2HiddenUnitNum, Controller->TrainingSettings->LOD2LayerNum, BuilderActivationFunction, false, LODLinearLayerSettings), LOD2Builder.MakeDenormalize(PoseEncodingSize * 4, LOD2Builder.MakeValuesZero(PoseEncodingSize * 4), BlockNormalizePoseStds.Flatten()) }))
1364   Записывает в Controller->LOD2Network значение NewObject<ULearningNeuralNetworkData>(Controller)
1365   Вызывает Controller->LOD2Network->Init(LOD2InputSize, LOD2OutputSize, LOD2CompatibilityHash, LOD2FileData)
1366   Вызывает LOD2FileData.Empty()
1368   Записывает в LOD2NetworkData значение UE::Learning::SharedMemory::Allocate<1, uint8>({ Controller->LOD2Network->GetSnapshotByteNum() })
1369   Вызывает Controller->LOD2Network->SaveToSnapshot(MakeArrayView<uint8>(LOD2NetworkData.View.GetData(), LOD2NetworkData.View.Num()))
1374   Записывает в Controller->ControlEncoderSize значение Controller->ControlEncoderNetwork->GetSnapshotByteNum() / 1000
1375   Записывает в Controller->DenoiserSize значение ( Controller->LOD0Network->GetSnapshotByteNum() + Controller->LOD1Network->GetSnapshotByteNum() + Controller->LOD2Network->GetSnapshotByteNum()) / 1000
1382   Вызывает Controller->TrainingSettings->ForceRefresh()
1383   Вызывает ToolkitPtr->TrainingSettingsWidget->ForceRefresh()
1384   Вызывает ToolkitPtr->EditingAssetWidget->ForceRefresh()
1390   Записывает в TrainProcessControls значение UE::Learning::SharedMemory::Allocate<1, volatile int32>({ TrainControlNum })
1391   Вызывает UE::Learning::Array::Zero(TrainProcessControls.View)
1397   Объявляет — const FString EnginePath = FPaths::EngineDir();
1398   Объявляет — const FString SitePackagesPath = UE::Learning::Trainer::GetSitePackagesPath(EnginePath);
1399   Объявляет — const FString IntermediatePath = FPaths::ProjectIntermediateDir() / TEXT("AnimGen");
1400   Объявляет — const FString TaskName = Controller->GetName();
1402   Объявляет — IFileManager& FileManager = IFileManager::Get();
1403   Объявляет — const FString TimeStamp = FDateTime::Now().ToFormattedString(TEXT("%Y-%m-%d_%H-%M-%S"));
1404   Объявляет — const FString ConfigPath = IntermediatePath / TEXT("Configs") / FString::Printf(TEXT("%s_%s.json"), *TaskName, *TimeStamp);
1406   Объявляет — TSharedRef<FJsonObject> ConfigObject = MakeShared<FJsonObject>();
1408   Вызывает ConfigObject->SetStringField(TEXT("TaskName"), *TaskName)
1409   Вызывает ConfigObject->SetStringField(TEXT("TimeStamp"), *TimeStamp)
1411   Вызывает ConfigObject->SetStringField(TEXT("EnginePath"), *FileManager.ConvertToAbsolutePathForExternalAppForRead(*EnginePath))
1412   Вызывает ConfigObject->SetStringField(TEXT("SitePackagesPath"), *FileManager.ConvertToAbsolutePathForExternalAppForRead(*SitePackagesPath))
1413   Вызывает ConfigObject->SetStringField(TEXT("IntermediatePath"), *FileManager.ConvertToAbsolutePathForExternalAppForRead(*IntermediatePath))
1415   Вызывает ConfigObject->SetNumberField(TEXT("RangeNum"), TotalRangeNum)
1416   Вызывает ConfigObject->SetNumberField(TEXT("DatabaseTotalFrameNum"), DatabaseTotalFrameNum)
1417   Вызывает ConfigObject->SetNumberField(TEXT("ControlTotalFrameNum"), ControlTotalFrameNum)
1419   Вызывает ConfigObject->SetNumberField(TEXT("ControllerByteNum"), Controller->ControlEncoderNetwork->GetSnapshotByteNum())
1420   Вызывает ConfigObject->SetNumberField(TEXT("LOD0ByteNum"), Controller->LOD0Network->GetSnapshotByteNum())
1421   Вызывает ConfigObject->SetNumberField(TEXT("LOD1ByteNum"), Controller->LOD1Network->GetSnapshotByteNum())
1422   Вызывает ConfigObject->SetNumberField(TEXT("LOD2ByteNum"), Controller->LOD2Network->GetSnapshotByteNum())
1424   Вызывает ConfigObject->SetNumberField(TEXT("DeltaTime"), 1.0f / Controller->FrameRate.AsDecimal())
1425   Вызывает ConfigObject->SetNumberField(TEXT("ControlVectorSize"), Controller->ControlVectorSize)
1426   Вызывает ConfigObject->SetNumberField(TEXT("EncodedControlVectorSize"), Controller->EncodedControlVectorSize)
1427   Вызывает ConfigObject->SetNumberField(TEXT("PoseEncodingSize"), PoseEncodingSize)
1428   Вызывает ConfigObject->SetNumberField(TEXT("DenoiserSteps"), Controller->TrainingSettings->DenoiserSteps)
1429   Вызывает ConfigObject->SetNumberField(TEXT("DenoiserLayerNum"), Controller->TrainingSettings->DenoiserLayerNum)
1430   Вызывает ConfigObject->SetNumberField(TEXT("DenoiserHiddenUnitNum"), Controller->TrainingSettings->DenoiserHiddenUnitNum)
1432   Вызывает ConfigObject->SetNumberField(TEXT("IterationNum"), Controller->TrainingSettings->NumberOfTrainingIterations)
1433   Вызывает ConfigObject->SetNumberField(TEXT("IterationDistillNum"), Controller->TrainingSettings->NumberOfDistillationIterations)
1434   Вызывает ConfigObject->SetNumberField(TEXT("WarmupIterations"), Controller->TrainingSettings->WarmupIterations)
1435   Вызывает ConfigObject->SetNumberField(TEXT("LearningRate"), Controller->TrainingSettings->LearningRate)
1436   Вызывает ConfigObject->SetNumberField(TEXT("BatchSize"), Controller->TrainingSettings->BatchSize)
1437   Вызывает ConfigObject->SetNumberField(TEXT("Seed"), Controller->TrainingSettings->RandomSeed)
1438   Вызывает ConfigObject->SetStringField(TEXT("Device"), Controller->TrainingSettings->Device == EAnimGenTrainingDevice::GPU ? TEXT("GPU") : TEXT("CPU"))
1440   Вызывает ConfigObject->SetNumberField(TEXT("PoseNoiseScale"), Controller->TrainingSettings->PoseNoiseScale)
1441   Вызывает ConfigObject->SetNumberField(TEXT("ControlNoiseScale"), Controller->TrainingSettings->ControlNoiseScale)
1442   Вызывает ConfigObject->SetNumberField(TEXT("RandomPoseSampleRate"), Controller->TrainingSettings->RandomPoseSampleRate)
1444   Объявляет — TArray<TSharedPtr<FJsonValue>> JSONRangeSequenceNames;
1445   Вызывает JSONRangeSequenceNames.Reserve(TotalRangeNum)
1446   Цикл — for (int32 RangeIdx = 0; RangeIdx < TotalRangeNum; RangeIdx++)
1448     Если (const UAnimSequence* AnimSequence = TrainingDatabase->GetAnimSequence(RangeSequenceIndices[RangeIdx]))
1450       Вызывает JSONRangeSequenceNames.Emplace(MakeShared<FJsonValueString>(AnimSequence->GetName()))
1452     Иначе
1454       Вызывает JSONRangeSequenceNames.Emplace(MakeShared<FJsonValueString>(TEXT("nullptr")))
1458   Вызывает ConfigObject->SetArrayField(TEXT("RangeSequenceNames"), JSONRangeSequenceNames)
1460   Объявляет — TArray<TSharedPtr<FJsonValue>> JSONNormalizedPoseStds;
1461   Вызывает JSONNormalizedPoseStds.Reserve(PoseEncodingSize)
1462   Цикл — for (int32 EncIdx = 0; EncIdx < PoseEncodingSize; EncIdx++)
1464     Вызывает JSONNormalizedPoseStds.Emplace(MakeShared<FJsonValueNumber>(Controller->NormalizedPoseStds[EncIdx]))
1466   Вызывает ConfigObject->SetArrayField(TEXT("NormalizedPoseStds"), JSONNormalizedPoseStds)
1468   Вызывает ConfigObject->SetObjectField(TEXT("ControlSchema"), UE::Learning::Trainer::ConvertObservationSchemaToJSON(ControllerSchema.ObservationSchema->Schema, SchemaElement.SchemaElement))
1472   Вызывает ConfigObject->SetStringField(TEXT("ControlGuid"), *TrainProcessControls.GetPlatformGuidString())
1473   Вызывает ConfigObject->SetStringField(TEXT("ControllerGuid"), *ControlEncoderNetworkData.GetPlatformGuidString())
1474   Вызывает ConfigObject->SetStringField(TEXT("LOD0Guid"), *LOD0NetworkData.GetPlatformGuidString())
1475   Вызывает ConfigObject->SetStringField(TEXT("LOD1Guid"), *LOD1NetworkData.GetPlatformGuidString())
1476   Вызывает ConfigObject->SetStringField(TEXT("LOD2Guid"), *LOD2NetworkData.GetPlatformGuidString())
1477   Вызывает ConfigObject->SetStringField(TEXT("RangeControlStartsGuid"), *RangeControlStarts.GetPlatformGuidString())
1478   Вызывает ConfigObject->SetStringField(TEXT("RangeEncodedStartsGuid"), *RangeEncodedStarts.GetPlatformGuidString())
1479   Вызывает ConfigObject->SetStringField(TEXT("RangeLengthsGuid"), *RangeLengths.GetPlatformGuidString())
1480   Вызывает ConfigObject->SetStringField(TEXT("ControlVectorsGuid"), *ControlVectors.GetPlatformGuidString())
1481   Вызывает ConfigObject->SetStringField(TEXT("EncodedVectorsGuid"), *EncodedVectors.GetPlatformGuidString())
1483   Объявляет — FString JsonString;
1484   Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&JsonString, 0);
1485   Вызывает FJsonSerializer::Serialize(ConfigObject, JsonWriter, true)
1487   Вызывает FFileHelper::SaveStringToFile(JsonString, *ConfigPath)
1491   Записывает в MaxTrainingIterations значение Controller->TrainingSettings->NumberOfTrainingIterations
1492   Записывает в MaxDistillIterations значение Controller->TrainingSettings->NumberOfDistillationIterations
1493   Записывает в TrainingIteration значение 0
1494   Записывает в DistillIteration значение 0
1495   Записывает в StartTrainingTimeIteration значение -1
1496   Записывает в StartDistillTimeIteration значение -1
1500   Объявляет — const FString PythonScriptPath = FPaths::EngineDir() / TEXT("Plugins/Experimental/Animation/AnimGen/Content/Python/train_controller.py");
1501   Объявляет — const FString PythonExecutablePath = UE::Learning::Trainer::GetPythonExecutablePath(FPaths::ProjectIntermediateDir());
1503   Объявляет — const FString CommandLineArguments = FString::Printf(TEXT("\"%s\" \"%s\""), *FileManager.ConvertToAbsolutePathForExternalAppForRead(*PythonScriptPath), *FileManager.ConvertToAbsolutePathForExternalAppForRead(*ConfigPath));
1507   Объявляет — UE::Learning::ESubprocessFlags SubprocessFlags = UE::Learning::ESubprocessFlags::None;
1508   Если (!Controller->TrainingSettings->bEnableLogging)
1508     Обновляет SubprocessFlags операцией |= с UE::Learning::ESubprocessFlags::NoRedirectOutput
1510   Вызывает check(!TrainProcess.IsRunning())
1511   Вызывает TrainProcess.Launch( FileManager.ConvertToAbsolutePathForExternalAppForRead(*PythonExecutablePath), CommandLineArguments, SubprocessFlags)
1516   Записывает в TrainingProgressNotification значение FSlateNotificationManager::Get().StartProgressNotification( FText::Format(LOCTEXT("ControllerProgressTrainingMessage", "Training {0}"), FText::FromString(Controller->GetName())), MaxTrainingIterations)
1520   Записывает в DistillProgressNotification значение FSlateNotificationManager::Get().StartProgressNotification( FText::Format(LOCTEXT("ControllerProgressDistillingMessage", "Distilling {0}"), FText::FromString(Controller->GetName())), MaxDistillIterations)
1524   Записывает в bTrainingRunning значение true
```

<a id="sym-211293"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::StartTraining::__anondab0bab00e02

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 990 · function

```
UE::AnimGen::Editor::FControllerTrainingModel::StartTraining::__anondab0bab00e02(int32 RangeIdx)
```

Лямбда AST · строки 990–999

```
981 Захват лямбды — [ this, TrainingDatabase, &DatabaseRangeSequenceIndices, &PoseData, &DatabaseFrameRanges, &TrainingDatabaseFrameAttributes, TrainingAutoEncoder, &DatabaseRequiredBones]
991 Вызывает TrainingDatabase->GetPoseSubsetData( PoseData.Slice( DatabaseFrameRanges.FrameRangeSet->GetAllRangeOffsets()[RangeIdx], DatabaseFrameRanges.FrameRangeSet->GetAllRangeLengths()[RangeIdx]), DatabaseRangeSequenceIndices[RangeIdx], DatabaseFrameRanges.FrameRangeSet->GetAllRangeStarts()[RangeIdx], DatabaseRequiredBones, TrainingDatabaseFrameAttributes)
```

<a id="sym-211294"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::StartTraining::__anondab0bab00f02

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1018 · function

```
UE::AnimGen::Editor::FControllerTrainingModel::StartTraining::__anondab0bab00f02(int32 SliceStart, int32 SliceLength)
```

Лямбда AST · строки 1018–1025

```
1017 Захват лямбды — [TrainingAutoEncoder, &PoseVectors, &PoseData]
1019 Вызывает TrainingAutoEncoder->ToPoseVectors( PoseVectors.Slice(SliceStart, SliceLength), PoseData.ConstSlice(SliceStart, SliceLength), TrainingAutoEncoder->AutoEncodedRequiredBoneIndices)
1024 Вызывает TrainingAutoEncoder->NormalizePoseVectors(PoseVectors.Slice(SliceStart, SliceLength))
```

<a id="sym-211295"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::StopTraining

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1528 · function

```
void UE::AnimGen::Editor::FControllerTrainingModel::StopTraining()
```

AST · строки 1528–1551

```
1530 Если (!IsTraining())
1530   Завершает вызов без значения
1532 Записывает в TrainProcessControls.View[TrainControlExit] значение 1
1534 Объявляет — float Timer = 0.0f;
1535 Объявляет — const float SleepDuration = 0.01f;
1536 Объявляет — const float Timeout = 5.0f;
1538 Цикл с условием — while (TrainProcess.Update())
1540   Если (Timer > Timeout)
1542     Вызывает TrainProcess.Terminate()
1543     Выходит из ближайшего цикла или switch — break;
1546   Обновляет Timer операцией += с SleepDuration
1547   Вызывает FPlatformProcess::Sleep(SleepDuration)
1550 Вызывает DoneTraining()
```

<a id="sym-211296"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::DoneTraining

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1553 · function

```
void UE::AnimGen::Editor::FControllerTrainingModel::DoneTraining()
```

AST · строки 1553–1579

```
1555 Записывает в bTrainingRunning значение false
1556 Вызывает TrainProcess.Terminate()
1557 Если (TrainingProgressNotification.IsValid())
1557   Вызывает FSlateNotificationManager::Get().CancelProgressNotification(TrainingProgressNotification)
1558 Если (DistillProgressNotification.IsValid())
1558   Вызывает FSlateNotificationManager::Get().CancelProgressNotification(DistillProgressNotification)
1559 Вызывает TrainingProgressNotification.Reset()
1560 Вызывает DistillProgressNotification.Reset()
1561 Записывает в MaxTrainingIterations значение 0
1562 Записывает в MaxDistillIterations значение 0
1563 Записывает в TrainingIteration значение 0
1564 Записывает в DistillIteration значение 0
1566 Вызывает Learning::SharedMemory::Deallocate(TrainProcessControls)
1568 Вызывает Learning::SharedMemory::Deallocate(ControlEncoderNetworkData)
1569 Вызывает Learning::SharedMemory::Deallocate(LOD0NetworkData)
1570 Вызывает Learning::SharedMemory::Deallocate(LOD1NetworkData)
1571 Вызывает Learning::SharedMemory::Deallocate(LOD2NetworkData)
1573 Вызывает Learning::SharedMemory::Deallocate(RangeControlStarts)
1574 Вызывает Learning::SharedMemory::Deallocate(RangeEncodedStarts)
1575 Вызывает Learning::SharedMemory::Deallocate(RangeLengths)
1577 Вызывает Learning::SharedMemory::Deallocate(ControlVectors)
1578 Вызывает Learning::SharedMemory::Deallocate(EncodedVectors)
```

<a id="sym-211297"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::IsTraining

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1581 · function

```
bool UE::AnimGen::Editor::FControllerTrainingModel::IsTraining() const
```

AST · строки 1581–1581

```
1581 Возвращает bTrainingRunning
```

<a id="sym-211298"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::GetProgressBarNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1583 · function

```
int32 UE::AnimGen::Editor::FControllerTrainingModel::GetProgressBarNum() const
```

AST · строки 1583–1583

```
1583 Возвращает 2
```

<a id="sym-211299"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::GetProcessName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1585 · function

```
FText UE::AnimGen::Editor::FControllerTrainingModel::GetProcessName(const int32 ProgressBarIdx) const
```

AST · строки 1585–1588

```
1587 Возвращает ProgressBarIdx == 0 ? LOCTEXT("TrainingProcess", "Training") : LOCTEXT("DistillingProcess", "Distilling")
```

<a id="sym-211300"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::GetTrainingStatus

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1590 · function

```
ETrainingStatus UE::AnimGen::Editor::FControllerTrainingModel::GetTrainingStatus(const int32 ProgressBarIdx) const
```

AST · строки 1590–1612

```
1592 Объявляет — const int32 CurrentIteration = GetIterationNum(ProgressBarIdx);
1593 Объявляет — const int32 MaxIteration = GetMaxIterationNum(ProgressBarIdx);
1595 Если ((!IsTraining() && Toolkit.IsValid() && Toolkit.Pin()->Controller->IsValid()) || (IsTraining() && CurrentIteration == MaxIteration - 1))
1598   Возвращает ETrainingStatus::Done
1600 Иначе
1600   Если (IsTraining() && CurrentIteration == 0)
1602     Возвращает ETrainingStatus::Preparing
1604   Иначе
1604     Если (IsTraining() && CurrentIteration > 0)
1606       Возвращает ETrainingStatus::Training
1608     Иначе
1610       Возвращает ETrainingStatus::NotStarted
```

<a id="sym-211301"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::GetErrorMessage

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1614 · function

```
FText UE::AnimGen::Editor::FControllerTrainingModel::GetErrorMessage() const
```

AST · строки 1614–1617

```
1616 Возвращает ErrorMessage
```

<a id="sym-211302"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::GetIterationNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1619 · function

```
int32 UE::AnimGen::Editor::FControllerTrainingModel::GetIterationNum(const int32 ProgressBarIdx) const
```

AST · строки 1619–1622

```
1621 Возвращает ProgressBarIdx == 0 ? TrainingIteration : DistillIteration
```

<a id="sym-211303"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::GetMaxIterationNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1624 · function

```
int32 UE::AnimGen::Editor::FControllerTrainingModel::GetMaxIterationNum(const int32 ProgressBarIdx) const
```

AST · строки 1624–1627

```
1626 Возвращает ProgressBarIdx == 0 ? MaxTrainingIterations : MaxDistillIterations
```

<a id="sym-211304"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::GetTrainingLoss

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1629 · function

```
float UE::AnimGen::Editor::FControllerTrainingModel::GetTrainingLoss(const int32 ProgressBarIdx) const
```

AST · строки 1629–1633

```
1631 Объявляет — const int32 ControlIdx = ProgressBarIdx == 0 ? TrainControlTrainingLoss : TrainControlDistillLoss;
1632 Возвращает IsTraining() ? ((float)TrainProcessControls.View[ControlIdx]) / 100000.0f : 0.0f
```

<a id="sym-211305"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::GetEstimateTimeRemaining

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1635 · function

```
TOptional<FTimespan> UE::AnimGen::Editor::FControllerTrainingModel::GetEstimateTimeRemaining(const int32 ProgressBarIdx) const
```

AST · строки 1635–1652

```
1637 Объявляет — const FDateTime StartTime = ProgressBarIdx == 0 ? StartTrainingTime : StartDistillTime;
1638 Объявляет — const int32 StartTimeIteration = ProgressBarIdx == 0 ? StartTrainingTimeIteration : StartDistillTimeIteration;
1639 Объявляет — const int32 CurrentIteration = GetIterationNum(ProgressBarIdx);
1640 Объявляет — const int32 MaxIterations = GetMaxIterationNum(ProgressBarIdx);
1642 Если (StartTimeIteration != -1 && CurrentIteration > StartTimeIteration + 250)
1644   Объявляет — const FTimespan ElapsedTime = FDateTime::Now() - StartTime;
1645   Объявляет — const int32 ElapsedIteration = CurrentIteration - StartTimeIteration;
1646   Объявляет — const int32 RemainingIteration = MaxIterations - CurrentIteration;
1647   Объявляет — const float IterationRatio = (float)RemainingIteration / (float)ElapsedIteration;
1648   Возвращает IterationRatio * ElapsedTime
1651 Возвращает TOptional<FTimespan>()
```

<a id="sym-211306"></a>

## UE::AnimGen::Editor::FControllerTrainingModel::Update

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1654 · function

```
void UE::AnimGen::Editor::FControllerTrainingModel::Update()
```

AST · строки 1654–1720

```
1656 Если (TSharedPtr<FControllerToolkit> ToolkitPtr = Toolkit.Pin())
1658   Объявляет — UAnimGenController* Controller = ToolkitPtr->Controller;
1660   Если (!bTrainingRunning)
1660     Завершает вызов без значения
1662   Если (TrainProcess.Update())
1664     Записывает в TrainingIteration значение TrainProcessControls.View[TrainControlTrainingIteration]
1665     Записывает в DistillIteration значение TrainProcessControls.View[TrainControlDistillIteration]
1669     Если (TrainingIteration > 250 && StartTrainingTimeIteration == -1)
1671       Записывает в StartTrainingTimeIteration значение TrainingIteration
1672       Записывает в StartTrainingTime значение FDateTime::Now()
1675     Если (DistillIteration > 250 && StartDistillTimeIteration == -1)
1677       Записывает в StartDistillTimeIteration значение DistillIteration
1678       Записывает в StartDistillTime значение FDateTime::Now()
1683     Если (TrainingProgressNotification.IsValid())
1685       Вызывает FSlateNotificationManager::Get().UpdateProgressNotification(TrainingProgressNotification, TrainingIteration + 1)
1688     Если (DistillProgressNotification.IsValid())
1690       Вызывает FSlateNotificationManager::Get().UpdateProgressNotification(DistillProgressNotification, DistillIteration + 1)
1695     Если (Controller->ControlEncoderNetwork && ControlEncoderNetworkData.View.GetData() && TrainProcessControls.View[TrainControlControlEncoderNetworkUpdate])
1699       Вызывает Controller->ControlEncoderNetwork->LoadFromSnapshot(ControlEncoderNetworkData.View)
1700       Вызывает Controller->Modify()
1701       Записывает в TrainProcessControls.View[TrainControlControlEncoderNetworkUpdate] значение 0
1704     Если (Controller->LOD0Network && Controller->LOD1Network && Controller->LOD2Network && LOD0NetworkData.View.GetData() && LOD1NetworkData.View.GetData() && LOD2NetworkData.View.GetData() && TrainProcessControls.View[TrainControlLODNetworkUpdate])
1708       Вызывает Controller->LOD0Network->LoadFromSnapshot(LOD0NetworkData.View)
1709       Вызывает Controller->LOD1Network->LoadFromSnapshot(LOD1NetworkData.View)
1710       Вызывает Controller->LOD2Network->LoadFromSnapshot(LOD2NetworkData.View)
1711       Вызывает Controller->Modify()
1712       Записывает в TrainProcessControls.View[TrainControlLODNetworkUpdate] значение 0
1715   Иначе
1717     Вызывает DoneTraining()
```

<a id="sym-211307"></a>

## UE::AnimGen::Editor::FControllerToolkit::InitAssetEditor

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1771 · function

```
void UE::AnimGen::Editor::FControllerToolkit::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UAnimGenController * InController)
```

AST · строки 1771–1891

```
1773 Записывает в Controller значение InController
1774 Вызывает Controller->TrainingSettings->LoadDatabaseAsync()
1775 Вызывает Controller->TrainingSettings->LoadAutoEncoderAsync()
1777 Записывает в PreviewScene значение MakeShared<AnimDatabase::Editor::FPreviewScene>(AnimDatabase::Editor::FPreviewScene::ConstructionValues().ShouldSimulatePhysics(true).ForceUseMovementComponentInNonGameWorld(true))
1779 Вызывает PreviewScene->GetWorld()->GetWorldSettings()->SetIsTemporarilyHiddenInEditor(false)
1782 Записывает в TimelineModel значение MakeShared<AnimDatabase::Editor::FTimelineModel>()
1783 Вызывает TimelineModel->SetTimelineSnapOnFrames(true)
1786 Записывает в TracksModel значение MakeShared<AnimDatabase::Editor::FTimelineTracksModel>()
1789 Записывает в TrainingModel значение MakeShared<FControllerTrainingModel>(StaticCastWeakPtr<FControllerToolkit>(AsWeak()))
1792 Записывает в ViewportWidget значение SNew(SControllerViewport, StaticCastSharedRef<FControllerToolkit>(AsShared()), PreviewScene.ToSharedRef(), FControllerMode::EditorModeId)
1793 Записывает в TimelineWidget значение SNew(AnimDatabase::Editor::STimeline, TimelineModel.ToWeakPtr(), TracksModel.ToWeakPtr())
1796 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
1798 Объявляет — FDetailsViewArgs Args;
1799 Записывает в Args.bHideSelectionTip значение true
1801 Записывает в EditingAssetWidget значение PropertyModule.CreateDetailView(Args)
1802 Вызывает EditingAssetWidget->SetObject(InController)
1804 Записывает в ViewportSettingsWidget значение PropertyModule.CreateDetailView(Args)
1805 Вызывает ViewportSettingsWidget->SetObject(InController->ViewportSettings)
1807 Объявляет — FAdvancedPreviewSceneModule& AdvancedPreviewSceneModule = FModuleManager::LoadModuleChecked<FAdvancedPreviewSceneModule>("AdvancedPreviewScene");
1808 Записывает в PreviewSettingsWidget значение AdvancedPreviewSceneModule.CreateAdvancedPreviewSceneSettingsWidget(PreviewScene.ToSharedRef())
1810 Записывает в TrainingSettingsWidget значение PropertyModule.CreateDetailView(Args)
1811 Вызывает TrainingSettingsWidget->SetObject(InController->TrainingSettings)
1813 Записывает в TrainingWidget значение SNew(STraining, TrainingModel.ToWeakPtr())
1814 Записывает в ControlObjectWidget значение SNew(SControlObject)
1817 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_AnimGenEditorController_Layout_v0.08") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical)->SetSizeCoefficient(0.2f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->AddTab(ControllerTabTrainingSettings, ETabState::OpenedTab) ->SetForegroundTab(ControllerTabTrainingSettings) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(ControllerTabTraining, ETabState::OpenedTab) ->AddTab(ControllerTabControlObject, ETabState::OpenedTab) ->SetForegroundTab(ControllerTabTraining) ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical)->SetSizeCoefficient(0.6f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.9f) ->AddTab(ControllerTabViewport, ETabState::OpenedTab)->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.1f) ->AddTab(ControllerTabTimeline, ETabState::OpenedTab)->SetHideTabWell(true) ) ) ->Split( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical)->SetSizeCoefficient(0.2f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(ControllerTabAssetDetails, ETabState::OpenedTab) ->AddTab(ControllerTabPreviewSettings, ETabState::OpenedTab) ->SetForegroundTab(ControllerTabAssetDetails) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(ControllerTabViewportSettings, ETabState::OpenedTab) ->SetForegroundTab(ControllerTabViewportSettings) ) ) ) );
1880 Объявляет — const bool bCreateDefaultStandaloneMenuParam = true;
1881 Объявляет — const bool bCreateDefaultToolbarParam = true;
1882 Объявляет — const bool bIsToolbarFocusableParam = false;
1883 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, TEXT("AnimGenEditorControllerApp"), StandaloneDefaultLayout, bCreateDefaultStandaloneMenuParam, bCreateDefaultToolbarParam, InController, bIsToolbarFocusableParam)
```

<a id="sym-211308"></a>

## UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1893 · function

```
void UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 1893–1947

```
1895 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_AnimGenEditorController", "Animation Generation Controller Editor"))
1896 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
1898 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
1900 Вызывает InTabManager->RegisterTabSpawner(ControllerTabViewport, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { return SNew(SDockTab).Label(LOCTEXT("ViewportTab_Title", "Viewport"))[ViewportWidget.ToSharedRef()]; })) .SetDisplayName(LOCTEXT("ViewportTab", "Viewport")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x"))
1906 Вызывает InTabManager->RegisterTabSpawner(ControllerTabAssetDetails, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { return SNew(SDockTab).Label(LOCTEXT("AssetDetailsTab_Title", "Asset Details"))[EditingAssetWidget.ToSharedRef()]; })) .SetDisplayName(LOCTEXT("AssetDetailsTab", "Controller Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
1912 Вызывает InTabManager->RegisterTabSpawner(ControllerTabViewportSettings, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { return SNew(SDockTab).Label(LOCTEXT("ViewportSettingsTab_Title", "Viewport Settings"))[ViewportSettingsWidget.ToSharedRef()]; })) .SetDisplayName(LOCTEXT("ViewportSettingsTab", "Viewport Settings")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
1918 Вызывает InTabManager->RegisterTabSpawner(ControllerTabPreviewSettings, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { return SNew(SDockTab).Label(LOCTEXT("PreviewSettingsTab_Title", "Preview Settings"))[PreviewSettingsWidget.ToSharedRef()]; })) .SetDisplayName(LOCTEXT("PreviewSettingsTab", "Preview Settings")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
1924 Вызывает InTabManager->RegisterTabSpawner(ControllerTabTimeline, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { return SNew(SDockTab).Label(LOCTEXT("TimelineTab_Title", "Timeline"))[TimelineWidget.ToSharedRef()]; })) .SetDisplayName(LOCTEXT("TimelineTab", "Timeline")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
1930 Вызывает InTabManager->RegisterTabSpawner(ControllerTabTrainingSettings, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { return SNew(SDockTab).Label(LOCTEXT("TrainingSettingsTab_Title", "Training Settings"))[TrainingSettingsWidget.ToSharedRef()]; })) .SetDisplayName(LOCTEXT("TrainingSettingsTab", "Training Settings")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
1936 Вызывает InTabManager->RegisterTabSpawner(ControllerTabTraining, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { return SNew(SDockTab).Label(LOCTEXT("TrainingTab_Title", "Training"))[TrainingWidget.ToSharedRef()]; })) .SetDisplayName(LOCTEXT("TrainingTab", "Training")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.StatsViewer"))
1942 Вызывает InTabManager->RegisterTabSpawner(ControllerTabControlObject, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { return SNew(SDockTab).Label(LOCTEXT("ControlObjectTab_Title", "Control Object"))[ControlObjectWidget.ToSharedRef()]; })) .SetDisplayName(LOCTEXT("ControlObjectTab", "Control Object")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-211309"></a>

## UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners::__anondab0bab01002

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1900 · function

```
UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners::__anondab0bab01002(const FSpawnTabArgs&)
```

Лямбда AST · строки 1900–1901

```
1900 Захват лямбды — [this]
1901 Возвращает SNew(SDockTab).Label(LOCTEXT("ViewportTab_Title", "Viewport"))[ViewportWidget.ToSharedRef()]
```

<a id="sym-211310"></a>

## UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners::__anondab0bab01102

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1906 · function

```
UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners::__anondab0bab01102(const FSpawnTabArgs&)
```

Лямбда AST · строки 1906–1907

```
1906 Захват лямбды — [this]
1907 Возвращает SNew(SDockTab).Label(LOCTEXT("AssetDetailsTab_Title", "Asset Details"))[EditingAssetWidget.ToSharedRef()]
```

<a id="sym-211311"></a>

## UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners::__anondab0bab01202

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1912 · function

```
UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners::__anondab0bab01202(const FSpawnTabArgs&)
```

Лямбда AST · строки 1912–1913

```
1912 Захват лямбды — [this]
1913 Возвращает SNew(SDockTab).Label(LOCTEXT("ViewportSettingsTab_Title", "Viewport Settings"))[ViewportSettingsWidget.ToSharedRef()]
```

<a id="sym-211312"></a>

## UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners::__anondab0bab01302

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1918 · function

```
UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners::__anondab0bab01302(const FSpawnTabArgs&)
```

Лямбда AST · строки 1918–1919

```
1918 Захват лямбды — [this]
1919 Возвращает SNew(SDockTab).Label(LOCTEXT("PreviewSettingsTab_Title", "Preview Settings"))[PreviewSettingsWidget.ToSharedRef()]
```

<a id="sym-211313"></a>

## UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners::__anondab0bab01402

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1924 · function

```
UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners::__anondab0bab01402(const FSpawnTabArgs&)
```

Лямбда AST · строки 1924–1925

```
1924 Захват лямбды — [this]
1925 Возвращает SNew(SDockTab).Label(LOCTEXT("TimelineTab_Title", "Timeline"))[TimelineWidget.ToSharedRef()]
```

<a id="sym-211314"></a>

## UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners::__anondab0bab01502

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1930 · function

```
UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners::__anondab0bab01502(const FSpawnTabArgs&)
```

Лямбда AST · строки 1930–1931

```
1930 Захват лямбды — [this]
1931 Возвращает SNew(SDockTab).Label(LOCTEXT("TrainingSettingsTab_Title", "Training Settings"))[TrainingSettingsWidget.ToSharedRef()]
```

<a id="sym-211315"></a>

## UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners::__anondab0bab01602

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1936 · function

```
UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners::__anondab0bab01602(const FSpawnTabArgs&)
```

Лямбда AST · строки 1936–1937

```
1936 Захват лямбды — [this]
1937 Возвращает SNew(SDockTab).Label(LOCTEXT("TrainingTab_Title", "Training"))[TrainingWidget.ToSharedRef()]
```

<a id="sym-211316"></a>

## UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners::__anondab0bab01702

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1942 · function

```
UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners::__anondab0bab01702(const FSpawnTabArgs&)
```

Лямбда AST · строки 1942–1943

```
1942 Захват лямбды — [this]
1943 Возвращает SNew(SDockTab).Label(LOCTEXT("ControlObjectTab_Title", "Control Object"))[ControlObjectWidget.ToSharedRef()]
```

<a id="sym-211317"></a>

## UE::AnimGen::Editor::FControllerToolkit::UnregisterTabSpawners

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1949 · function

```
void UE::AnimGen::Editor::FControllerToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 1949–1961

```
1951 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
1953 Вызывает InTabManager->UnregisterTabSpawner(ControllerTabViewport)
1954 Вызывает InTabManager->UnregisterTabSpawner(ControllerTabAssetDetails)
1955 Вызывает InTabManager->UnregisterTabSpawner(ControllerTabViewportSettings)
1956 Вызывает InTabManager->UnregisterTabSpawner(ControllerTabPreviewSettings)
1957 Вызывает InTabManager->UnregisterTabSpawner(ControllerTabTimeline)
1958 Вызывает InTabManager->UnregisterTabSpawner(ControllerTabTrainingSettings)
1959 Вызывает InTabManager->UnregisterTabSpawner(ControllerTabTraining)
1960 Вызывает InTabManager->UnregisterTabSpawner(ControllerTabControlObject)
```

<a id="sym-211318"></a>

## UE::AnimGen::Editor::FControllerToolkit::GetToolkitFName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1963 · function

```
FName UE::AnimGen::Editor::FControllerToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "AnimGenEditorController". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1963–1966

```
1965 Возвращает FName("AnimGenEditorController")
```

<a id="sym-211319"></a>

## UE::AnimGen::Editor::FControllerToolkit::GetBaseToolkitName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1968 · function

```
FText UE::AnimGen::Editor::FControllerToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AnimGenEditorControllerAppLabel", "AnimGen Controller Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1968–1971

```
1970 Возвращает LOCTEXT("AnimGenEditorControllerAppLabel", "AnimGen Controller Editor")
```

<a id="sym-211320"></a>

## UE::AnimGen::Editor::FControllerToolkit::GetToolkitName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1973 · function

```
FText UE::AnimGen::Editor::FControllerToolkit::GetToolkitName() const
```

AST · строки 1973–1978

```
1975 Объявляет — FFormatNamedArguments Args;
1976 Вызывает Args.Add(TEXT("AssetName"), FText::FromString(Controller->GetName()))
1977 Возвращает FText::Format(LOCTEXT("AnimGenEditorControllerToolkitName", "{AssetName}"), Args)
```

<a id="sym-211321"></a>

## UE::AnimGen::Editor::FControllerToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1980 · function

```
FLinearColor UE::AnimGen::Editor::FControllerToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 1980–1983

```
1982 Возвращает FLinearColor::White
```

<a id="sym-211322"></a>

## UE::AnimGen::Editor::FControllerToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1985 · function

```
FString UE::AnimGen::Editor::FControllerToolkit::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "AnimGenEditorController". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1985–1988

```
1987 Возвращает TEXT("AnimGenEditorController")
```

<a id="sym-211323"></a>

## UE::AnimGen::Editor::FControllerToolkit::Tick

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1990 · function

```
void UE::AnimGen::Editor::FControllerToolkit::Tick(float DeltaTime)
```

Передаёт управление TrainingModel->Update без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1990–1993

```
1992 Вызывает TrainingModel->Update()
```

<a id="sym-211324"></a>

## UE::AnimGen::Editor::FControllerToolkit::GetStatId

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorControllerToolkit.cpp, строка 1995 · function

```
TStatId UE::AnimGen::Editor::FControllerToolkit::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAnimGenEditorToolkit, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 1995–1998

```
1997 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAnimGenEditorToolkit, STATGROUP_Tickables)
```

<a id="sym-211325"></a>

## UE::AnimGen::Editor::FPerfCounter::FPerfCounter

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorPerfCounter.cpp, строка 8 · function

```
UE::AnimGen::Editor::FPerfCounter::FPerfCounter()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает Reset()
```

<a id="sym-211326"></a>

## UE::AnimGen::Editor::FPerfCounter::Reset

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorPerfCounter.cpp, строка 13 · function

```
void UE::AnimGen::Editor::FPerfCounter::Reset()
```

AST · строки 13–21

```
15 Записывает в CycleIdx значение 0
16 Объявляет — const int32 HistoryNum = History.Num();
17 Цикл — for (int32 HistoryIdx = 0; HistoryIdx < HistoryNum; HistoryIdx++)
19   Записывает в History[HistoryIdx] значение 0
```

<a id="sym-211327"></a>

## UE::AnimGen::Editor::FPerfCounter::Begin

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorPerfCounter.cpp, строка 23 · function

```
void UE::AnimGen::Editor::FPerfCounter::Begin()
```

AST · строки 23–26

```
25 Записывает в BeginCycles значение FPlatformTime::Cycles64()
```

<a id="sym-211328"></a>

## UE::AnimGen::Editor::FPerfCounter::End

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorPerfCounter.cpp, строка 28 · function

```
void UE::AnimGen::Editor::FPerfCounter::End()
```

AST · строки 28–32

```
30 Записывает в History[CycleIdx % History.Num()] значение FPlatformTime::Cycles64() - BeginCycles
31 Операция — CycleIdx++
```

<a id="sym-211329"></a>

## UE::AnimGen::Editor::FPerfCounter::GetAverage

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGenEditorPerfCounter.cpp, строка 34 · function

```
uint64 UE::AnimGen::Editor::FPerfCounter::GetAverage() const
```

AST · строки 34–45

```
36 Объявляет — uint64 Sum = 0;
38 Объявляет — const int32 HistoryNum = History.Num();
39 Цикл — for (int32 HistoryIdx = 0; HistoryIdx < HistoryNum; HistoryIdx++)
41   Обновляет Sum операцией += с History[HistoryIdx]
44 Возвращает Sum / HistoryNum
```

<a id="sym-211330"></a>

## UAnimGraphNode_AnimGenController::GetNodeTitleColor

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGraphNode_AnimGenController.cpp, строка 9 · function

```
FLinearColor UAnimGraphNode_AnimGenController::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.92f, 0.67f, 0.20f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает FLinearColor(0.92f, 0.67f, 0.20f)
```

<a id="sym-211331"></a>

## UAnimGraphNode_AnimGenController::GetTooltipText

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGraphNode_AnimGenController.cpp, строка 14 · function

```
FText UAnimGraphNode_AnimGenController::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeToolTip", "AnimGen Machine Learning based Controller". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("NodeToolTip", "AnimGen Machine Learning based Controller")
```

<a id="sym-211332"></a>

## UAnimGraphNode_AnimGenController::GetNodeTitle

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGraphNode_AnimGenController.cpp, строка 19 · function

```
FText UAnimGraphNode_AnimGenController::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "AnimGenController". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("NodeTitle", "AnimGenController")
```

<a id="sym-211333"></a>

## UAnimGraphNode_AnimGenController::GetMenuCategory

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGraphNode_AnimGenController.cpp, строка 24 · function

```
FText UAnimGraphNode_AnimGenController::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "NodeCategory", "Animation|AnimGen". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("NodeCategory", "Animation|AnimGen")
```

<a id="sym-211334"></a>

## UAnimGraphNode_AnimGenController::GetOutputLinkAttributes

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/AnimGraphNode_AnimGenController.cpp, строка 29 · function

```
void UAnimGraphNode_AnimGenController::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 29–35

```
31 Если (UE::Anim::IAnimRootMotionProvider::Get())
33   Вызывает OutAttributes.Add(UE::Anim::IAnimRootMotionProvider::AttributeName)
```

<a id="sym-211335"></a>

## UE::AnimGen::Editor::SControlObject::Construct

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorControlObject.cpp, строка 13 · function

```
void UE::AnimGen::Editor::SControlObject::Construct(const FArguments & InArgs)
```

AST · строки 13–40

```
15 Операция — ChildSlot [ SAssignNew(TreeView, STreeView<TSharedPtr<FControlObjectTreeElement>>) .TreeItemsSource(&TreeElements) .OnGenerateRow(this, &SControlObject::OnGenerateRow) .OnGetChildren(this, &SControlObject::OnGetChildren) .OnExpansionChanged(this, &SControlObject::OnExpansionChanged) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column("Icon") .DefaultLabel(FText::GetEmpty()) .FillWidth(0.05f) + SHeaderRow::Column("Tag") .DefaultLabel(LOCTEXT("ColumnLabelTag", "Tag")) .FillWidth(0.45f) + SHeaderRow::Column("Name") .DefaultLabel(LOCTEXT("ColumnLabelName", "Name")) .FillWidth(0.15f) + SHeaderRow::Column("Value") .DefaultLabel(LOCTEXT("ColumnLabelValue", "Value")) .FillWidth(0.35f) ) ]
39 Вызывает RefreshExpansion(TreeElements)
```

<a id="sym-211336"></a>

## UE::AnimGen::Editor::SControlObject::OnGenerateRow

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorControlObject.cpp, строка 42 · function

```
TSharedRef<ITableRow> UE::AnimGen::Editor::SControlObject::OnGenerateRow(TSharedPtr<FControlObjectTreeElement> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST с фрагментами · строки 42–237

```
44 Операция — class SFilterMultiColumnRow : public SMultiColumnTableRow<TSharedPtr<FControlObjectTreeElement>> { public: SLATE_BEGIN_ARGS(SFilterMultiColumnRow) {} SLATE_ARGUMENT(TSharedPtr<FControlObjectTreeElement>, Item) SLATE_END_ARGS() void Construct(const FArguments& InArgs, const TSharedRef<STableViewBase>& InOwnerTableView) { Item = InArgs._Item; SMultiColumnTableRow<TSharedPtr<FControlObjectTreeElement>>::Construct(FSuperRowType::FArguments(), InOwnerTableView); } virtual TSharedRef<SWidget> GenerateWidgetForColumn(const FName& ColumnName) override { if (ColumnName == "Icon") { // Draw colored circle icon a.k.a "Range Identifier" return SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .MaxDesiredWidth(10.0f) .MaxDesiredHeight(10.0f) .MaxAspectRatio(1.0f) .MinAspectRatio(1.0f) [ SNew(SImage) .ColorAndOpacity(MakeAttributeLambda([this]() { return (FSlateColor)Item->Color; })) .Image(FCoreStyle::Get().GetBrush("GraphEditor.PinIcon")) ]; } else if (ColumnName == "Tag") { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() .Padding(4.0f, 1.0f) [ SNew(SImage).Image(MakeAttributeLambda([this]() { switch (Item->Type) { case EControlObjectTreeElementType::Null: return FCoreStyle::Get().GetBrush("Icons.Denied"); case EControlObjectTreeElementType::Continuous: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.VariableIcon"); case EControlObjectTreeElementType::NamedDiscreteExclusive: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.VariableIcon"); case EControlObjectTreeElementType::NamedDiscreteInclusive: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.VariableIcon"); case EControlObjectTreeElementType::And: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.MapValueVariableIcon"); case EControlObjectTreeElementType::OrExclusive: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.MapValueVariableIcon"); case EControlObjectTreeElementType::OrInclusive: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.MapValueVariableIcon"); case EControlObjectTreeElementType::Array: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.ArrayVariableIcon"); case EControlObjectTreeElementType::Set: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.SetVariableIcon"); case EControlObjectTreeElementType::Encoding: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.FunctionIcon"); case EControlObjectTreeElementType::Sparse: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.VariableIcon"); case EControlObjectTreeElementType::NamedSparse: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.VariableIcon"); default: return FCoreStyle::Get().GetBrush("Level.EmptyIcon16x"); } })) ] + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock).Text(MakeAttributeLambda([this]() { return Item->Tag == NAME_None ? FText() : FText::FromName(Item->Tag); })) ]; } else if (ColumnName == "Name") { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock).Text(MakeAttributeLambda([this]() { return Item->Name == NAME_None ? FText() : FText::FromName(Item->Name); })) ]; } else if (ColumnName == "Value") { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock).Text(MakeAttributeLambda([this]() { if (Item->Type == EControlObjectTreeElementType::Continuous) { const int32 ItemNum = Item->ContinuousValues.Num(); FString Output = TEXT("["); for (int32 Idx = 0; Idx < ItemNum; Idx++) { Output.Append(FString::Printf(TEXT("% 7.2f"), Item->ContinuousValues[Idx])); if (Idx != ItemNum - 1) { Output.Append(TEXT(" ")); } } Output.Append(TEXT("]")); return FText::FromString(Output); } else if (Item->Type == EControlObjectTreeElementType::DiscreteExclusive) { return FText::FromString(FString::FromInt(Item->DiscreteValues[0])); } else if (Item->Type == EControlObjectTreeElementType::DiscreteInclusive) { const int32 ItemNum = Item->DiscreteValues.Num(); FString Output = TEXT("["); for (int32 Idx = 0; Idx < ItemNum; Idx++) { Output.Append(FString::FromInt(Item->DiscreteValues[Idx])); if (Idx != ItemNum - 1) { Output.Append(TEXT(" ")); } } Output.Append(TEXT("]")); return FText::FromString(Output); } else if (Item->Type == EControlObjectTreeElementType::NamedDiscreteExclusive) { return FText::FromName(Item->NamedValues[0]); } else if (Item->Type == EControlObjectTreeElementType::NamedDiscreteInclusive) { const int32 ItemNum = Item->NamedValues.Num(); FString Output = TEXT("["); for (int32 Idx = 0; Idx < ItemNum; Idx++) { Output.Append(Item->NamedValues[Idx].ToString()); if (Idx != ItemNum - 1) { Output.Append(TEXT(" ")); } } Output.Append(TEXT("]")); return FText::FromString(Output); } else if (Item->Type == EControlObjectTreeElementType::Sparse) { const int32 ItemNum = Item->DiscreteValues.Num(); FString Output = TEXT("["); for (int32 Idx = 0; Idx < ItemNum; Idx++) { Output.Append(FString::Printf(TEXT("%i: % 7.2f"), Item->DiscreteValues[Idx], Item->ContinuousValues[Idx])); if (Idx != ItemNum - 1) { Output.Append(TEXT(" ")); } } Output.Append(TEXT("]")); return FText::FromString(Output); } else if (Item->Type == EControlObjectTreeElementType::NamedSparse) { const int32 ItemNum = Item->NamedValues.Num(); FString Output = TEXT("["); for (int32 Idx = 0; Idx < ItemNum; Idx++) { Output.Append(FString::Printf(TEXT("%s: % 7.2f"), *Item->NamedValues[Idx].ToString(), Item->ContinuousValues[Idx])); if (Idx != ItemNum - 1) { Output.Append(TEXT(" ")); } } Output.Append(TEXT("]")); return FText::FromString(Output); } else { return FText(); } })).Font(FCoreStyle::GetDefaultFontStyle("Mono", 8)) ]; } return SNullWidget::NullWidget; } private: TSharedPtr<FControlObjectTreeElement> Item; }
236 Возвращает SNew(SFilterMultiColumnRow, OwnerTable).Item(Item)
```

<a id="sym-211337"></a>

## UE::AnimGen::Editor::SControlObject::OnGenerateRow::SFilterMultiColumnRow::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorControlObject.cpp, строка 47 · function

```
UE::AnimGen::Editor::SControlObject::OnGenerateRow::SFilterMultiColumnRow::SLATE_BEGIN_ARGS(SFilterMultiColumnRow)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-211338"></a>

## UE::AnimGen::Editor::SControlObject::OnGenerateRow::SFilterMultiColumnRow::SLATE_ARGUMENT

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorControlObject.cpp, строка 48 · function

```
UE::AnimGen::Editor::SControlObject::OnGenerateRow::SFilterMultiColumnRow::SLATE_ARGUMENT(TSharedPtr<FControlObjectTreeElement>,Item)
```

Границы Ctags · строки 48–55

```
53 Записывает в Item значение InArgs._Item
54 Вызывает SMultiColumnTableRow<TSharedPtr<FControlObjectTreeElement>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-211339"></a>

## UE::AnimGen::Editor::SControlObject::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorControlObject.cpp, строка 57 · function

```
TSharedRef<SWidget> UE::AnimGen::Editor::SControlObject::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 57–229

```
59 Если (ColumnName == "Icon")
62   Возвращает SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .MaxDesiredWidth(10.0f) .MaxDesiredHeight(10.0f) .MaxAspectRatio(1.0f) .MinAspectRatio(1.0f) [ SNew(SImage) .ColorAndOpacity(MakeAttributeLambda([this]() { return (FSlateColor)Item->Color; })) .Image(FCoreStyle::Get().GetBrush("GraphEditor.PinIcon")) ]
75 Иначе
75   Если (ColumnName == "Tag")
77     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() .Padding(4.0f, 1.0f) [ SNew(SImage).Image(MakeAttributeLambda([this]() { switch (Item->Type) { case EControlObjectTreeElementType::Null: return FCoreStyle::Get().GetBrush("Icons.Denied"); case EControlObjectTreeElementType::Continuous: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.VariableIcon"); case EControlObjectTreeElementType::NamedDiscreteExclusive: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.VariableIcon"); case EControlObjectTreeElementType::NamedDiscreteInclusive: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.VariableIcon"); case EControlObjectTreeElementType::And: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.MapValueVariableIcon"); case EControlObjectTreeElementType::OrExclusive: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.MapValueVariableIcon"); case EControlObjectTreeElementType::OrInclusive: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.MapValueVariableIcon"); case EControlObjectTreeElementType::Array: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.ArrayVariableIcon"); case EControlObjectTreeElementType::Set: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.SetVariableIcon"); case EControlObjectTreeElementType::Encoding: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.FunctionIcon"); case EControlObjectTreeElementType::Sparse: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.VariableIcon"); case EControlObjectTreeElementType::NamedSparse: return FCoreStyle::Get().GetBrush("Kismet.AllClasses.VariableIcon"); default: return FCoreStyle::Get().GetBrush("Level.EmptyIcon16x"); } })) ] + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock).Text(MakeAttributeLambda([this]() { return Item->Tag == NAME_None ? FText() : FText::FromName(Item->Tag); })) ]
121   Иначе
121     Если (ColumnName == "Name")
123       Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock).Text(MakeAttributeLambda([this]() { return Item->Name == NAME_None ? FText() : FText::FromName(Item->Name); })) ]
132     Иначе
132       Если (ColumnName == "Value")
134         Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(STextBlock).Text(MakeAttributeLambda([this]() { if (Item->Type == EControlObjectTreeElementType::Continuous) { const int32 ItemNum = Item->ContinuousValues.Num(); FString Output = TEXT("["); for (int32 Idx = 0; Idx < ItemNum; Idx++) { Output.Append(FString::Printf(TEXT("% 7.2f"), Item->ContinuousValues[Idx])); if (Idx != ItemNum - 1) { Output.Append(TEXT(" ")); } } Output.Append(TEXT("]")); return FText::FromString(Output); } else if (Item->Type == EControlObjectTreeElementType::DiscreteExclusive) { return FText::FromString(FString::FromInt(Item->DiscreteValues[0])); } else if (Item->Type == EControlObjectTreeElementType::DiscreteInclusive) { const int32 ItemNum = Item->DiscreteValues.Num(); FString Output = TEXT("["); for (int32 Idx = 0; Idx < ItemNum; Idx++) { Output.Append(FString::FromInt(Item->DiscreteValues[Idx])); if (Idx != ItemNum - 1) { Output.Append(TEXT(" ")); } } Output.Append(TEXT("]")); return FText::FromString(Output); } else if (Item->Type == EControlObjectTreeElementType::NamedDiscreteExclusive) { return FText::FromName(Item->NamedValues[0]); } else if (Item->Type == EControlObjectTreeElementType::NamedDiscreteInclusive) { const int32 ItemNum = Item->NamedValues.Num(); FString Output = TEXT("["); for (int32 Idx = 0; Idx < ItemNum; Idx++) { Output.Append(Item->NamedValues[Idx].ToString()); if (Idx != ItemNum - 1) { Output.Append(TEXT(" ")); } } Output.Append(TEXT("]")); return FText::FromString(Output); } else if (Item->Type == EControlObjectTreeElementType::Sparse) { const int32 ItemNum = Item->DiscreteValues.Num(); FString Output = TEXT("["); for (int32 Idx = 0; Idx < ItemNum; Idx++) { Output.Append(FString::Printf(TEXT("%i: % 7.2f"), Item->DiscreteValues[Idx], Item->ContinuousValues[Idx])); if (Idx != ItemNum - 1) { Output.Append(TEXT(" ")); } } Output.Append(TEXT("]")); return FText::FromString(Output); } else if (Item->Type == EControlObjectTreeElementType::NamedSparse) { const int32 ItemNum = Item->NamedValues.Num(); FString Output = TEXT("["); for (int32 Idx = 0; Idx < ItemNum; Idx++) { Output.Append(FString::Printf(TEXT("%s: % 7.2f"), *Item->NamedValues[Idx].ToString(), Item->ContinuousValues[Idx])); if (Idx != ItemNum - 1) { Output.Append(TEXT(" ")); } } Output.Append(TEXT("]")); return FText::FromString(Output); } else { return FText(); } })).Font(FCoreStyle::GetDefaultFontStyle("Mono", 8)) ]
228 Возвращает SNullWidget::NullWidget
```

<a id="sym-211340"></a>

## UE::AnimGen::Editor::SControlObject::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn::__anon29f60b910102

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorControlObject.cpp, строка 71 · function

```
UE::AnimGen::Editor::SControlObject::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn::__anon29f60b910102()
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [this]
71 Возвращает (FSlateColor)Item->Color
```

<a id="sym-211341"></a>

## UE::AnimGen::Editor::SControlObject::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn::__anon29f60b910202

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorControlObject.cpp, строка 91 · function

```
UE::AnimGen::Editor::SControlObject::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn::__anon29f60b910202()
```

Лямбда AST · строки 91–110

```
91 Захват лямбды — [this]
93 Выбор ветви — switch (Item->Type)
95   Ветка EControlObjectTreeElementType::Null
95     Возвращает FCoreStyle::Get().GetBrush("Icons.Denied")
96   Ветка EControlObjectTreeElementType::Continuous
96     Возвращает FCoreStyle::Get().GetBrush("Kismet.AllClasses.VariableIcon")
97   Ветка EControlObjectTreeElementType::NamedDiscreteExclusive
97     Возвращает FCoreStyle::Get().GetBrush("Kismet.AllClasses.VariableIcon")
98   Ветка EControlObjectTreeElementType::NamedDiscreteInclusive
98     Возвращает FCoreStyle::Get().GetBrush("Kismet.AllClasses.VariableIcon")
99   Ветка EControlObjectTreeElementType::And
99     Возвращает FCoreStyle::Get().GetBrush("Kismet.AllClasses.MapValueVariableIcon")
100   Ветка EControlObjectTreeElementType::OrExclusive
100     Возвращает FCoreStyle::Get().GetBrush("Kismet.AllClasses.MapValueVariableIcon")
101   Ветка EControlObjectTreeElementType::OrInclusive
101     Возвращает FCoreStyle::Get().GetBrush("Kismet.AllClasses.MapValueVariableIcon")
102   Ветка EControlObjectTreeElementType::Array
102     Возвращает FCoreStyle::Get().GetBrush("Kismet.AllClasses.ArrayVariableIcon")
103   Ветка EControlObjectTreeElementType::Set
103     Возвращает FCoreStyle::Get().GetBrush("Kismet.AllClasses.SetVariableIcon")
104   Ветка EControlObjectTreeElementType::Encoding
104     Возвращает FCoreStyle::Get().GetBrush("Kismet.AllClasses.FunctionIcon")
105   Ветка EControlObjectTreeElementType::Sparse
105     Возвращает FCoreStyle::Get().GetBrush("Kismet.AllClasses.VariableIcon")
106   Ветка EControlObjectTreeElementType::NamedSparse
106     Возвращает FCoreStyle::Get().GetBrush("Kismet.AllClasses.VariableIcon")
107   Ветка default
107     Возвращает FCoreStyle::Get().GetBrush("Level.EmptyIcon16x")
```

<a id="sym-211342"></a>

## UE::AnimGen::Editor::SControlObject::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn::__anon29f60b910302

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorControlObject.cpp, строка 118 · function

```
UE::AnimGen::Editor::SControlObject::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn::__anon29f60b910302()
```

Лямбда AST · строки 118–118

```
118 Захват лямбды — [this]
118 Возвращает Item->Tag == NAME_None ? FText() : FText::FromName(Item->Tag)
```

<a id="sym-211343"></a>

## UE::AnimGen::Editor::SControlObject::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn::__anon29f60b910402

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorControlObject.cpp, строка 129 · function

```
UE::AnimGen::Editor::SControlObject::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn::__anon29f60b910402()
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — [this]
129 Возвращает Item->Name == NAME_None ? FText() : FText::FromName(Item->Name)
```

<a id="sym-211344"></a>

## UE::AnimGen::Editor::SControlObject::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn::__anon29f60b910502

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorControlObject.cpp, строка 140 · function

```
UE::AnimGen::Editor::SControlObject::OnGenerateRow::SFilterMultiColumnRow::GenerateWidgetForColumn::__anon29f60b910502()
```

Лямбда AST · строки 140–224

```
140 Захват лямбды — [this]
142 Если (Item->Type == EControlObjectTreeElementType::Continuous)
144   Объявляет — const int32 ItemNum = Item->ContinuousValues.Num();
146   Объявляет — FString Output = TEXT("[");
147   Цикл — for (int32 Idx = 0; Idx < ItemNum; Idx++)
149     Вызывает Output.Append(FString::Printf(TEXT("% 7.2f"), Item->ContinuousValues[Idx]))
150     Если (Idx != ItemNum - 1)
150       Вызывает Output.Append(TEXT(" "))
152   Вызывает Output.Append(TEXT("]"))
154   Возвращает FText::FromString(Output)
156 Иначе
156   Если (Item->Type == EControlObjectTreeElementType::DiscreteExclusive)
158     Возвращает FText::FromString(FString::FromInt(Item->DiscreteValues[0]))
160   Иначе
160     Если (Item->Type == EControlObjectTreeElementType::DiscreteInclusive)
162       Объявляет — const int32 ItemNum = Item->DiscreteValues.Num();
164       Объявляет — FString Output = TEXT("[");
165       Цикл — for (int32 Idx = 0; Idx < ItemNum; Idx++)
167         Вызывает Output.Append(FString::FromInt(Item->DiscreteValues[Idx]))
168         Если (Idx != ItemNum - 1)
168           Вызывает Output.Append(TEXT(" "))
170       Вызывает Output.Append(TEXT("]"))
172       Возвращает FText::FromString(Output)
174     Иначе
174       Если (Item->Type == EControlObjectTreeElementType::NamedDiscreteExclusive)
176         Возвращает FText::FromName(Item->NamedValues[0])
178       Иначе
178         Если (Item->Type == EControlObjectTreeElementType::NamedDiscreteInclusive)
180           Объявляет — const int32 ItemNum = Item->NamedValues.Num();
182           Объявляет — FString Output = TEXT("[");
183           Цикл — for (int32 Idx = 0; Idx < ItemNum; Idx++)
185             Вызывает Output.Append(Item->NamedValues[Idx].ToString())
186             Если (Idx != ItemNum - 1)
186               Вызывает Output.Append(TEXT(" "))
188           Вызывает Output.Append(TEXT("]"))
190           Возвращает FText::FromString(Output)
192         Иначе
192           Если (Item->Type == EControlObjectTreeElementType::Sparse)
194             Объявляет — const int32 ItemNum = Item->DiscreteValues.Num();
196             Объявляет — FString Output = TEXT("[");
197             Цикл — for (int32 Idx = 0; Idx < ItemNum; Idx++)
199               Вызывает Output.Append(FString::Printf(TEXT("%i: % 7.2f"), Item->DiscreteValues[Idx], Item->ContinuousValues[Idx]))
200               Если (Idx != ItemNum - 1)
200                 Вызывает Output.Append(TEXT(" "))
202             Вызывает Output.Append(TEXT("]"))
204             Возвращает FText::FromString(Output)
206           Иначе
206             Если (Item->Type == EControlObjectTreeElementType::NamedSparse)
208               Объявляет — const int32 ItemNum = Item->NamedValues.Num();
210               Объявляет — FString Output = TEXT("[");
211               Цикл — for (int32 Idx = 0; Idx < ItemNum; Idx++)
213                 Вызывает Output.Append(FString::Printf(TEXT("%s: % 7.2f"), *Item->NamedValues[Idx].ToString(), Item->ContinuousValues[Idx]))
214                 Если (Idx != ItemNum - 1)
214                   Вызывает Output.Append(TEXT(" "))
216               Вызывает Output.Append(TEXT("]"))
218               Возвращает FText::FromString(Output)
220             Иначе
222               Возвращает FText()
```

<a id="sym-211345"></a>

## UE::AnimGen::Editor::SControlObject::OnGetChildren

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorControlObject.cpp, строка 239 · function

```
void UE::AnimGen::Editor::SControlObject::OnGetChildren(TSharedPtr<FControlObjectTreeElement> InItem,TArray<TSharedPtr<FControlObjectTreeElement>> & OutChildren)
```

Выполняет присваивание OutChildren из InItem->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 239–242

```
241 Записывает в OutChildren значение InItem->Children
```

<a id="sym-211346"></a>

## UE::AnimGen::Editor::SControlObject::OnExpansionChanged

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorControlObject.cpp, строка 244 · function

```
void UE::AnimGen::Editor::SControlObject::OnExpansionChanged(TSharedPtr<FControlObjectTreeElement> Item,bool bExpanded)
```

Выполняет присваивание Item->bIsExpanded из bExpanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 244–247

```
246 Записывает в Item->bIsExpanded значение bExpanded
```

<a id="sym-211347"></a>

## UE::AnimGen::Editor::SControlObject::RefreshExpansion

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorControlObject.cpp, строка 249 · function

```
void UE::AnimGen::Editor::SControlObject::RefreshExpansion(const TArrayView<const TSharedPtr<FControlObjectTreeElement>> Items)
```

AST · строки 249–256

```
251 Перебор — for (const TSharedPtr<FControlObjectTreeElement>& Item : Items)
253   Вызывает TreeView->SetItemExpansion(Item, Item->bIsExpanded)
254   Вызывает RefreshExpansion(Item->Children)
```

<a id="sym-211348"></a>

## UE::AnimGen::Editor::SControlObject::RefreshTreeElements

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorControlObject.cpp, строка 258 · function

```
void UE::AnimGen::Editor::SControlObject::RefreshTreeElements()
```

AST · строки 258–262

```
260 Вызывает TreeView->RequestTreeRefresh()
261 Вызывает RefreshExpansion(TreeElements)
```

<a id="sym-211349"></a>

## UE::AnimGen::Editor::SControlObject::GetTreeElementsRef

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorControlObject.cpp, строка 264 · function

```
TArray<TSharedPtr<FControlObjectTreeElement>> & UE::AnimGen::Editor::SControlObject::GetTreeElementsRef()
```

Границы Ctags · строки 264–267

```
266 Возвращает TreeElements
```

<a id="sym-211350"></a>

## UE::AnimGen::Editor::STraining::Construct

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorTraining.cpp, строка 15 · function

```
void UE::AnimGen::Editor::STraining::Construct(const FArguments & InArgs,const TWeakPtr<ITrainingModel> InTrainingModel)
```

AST · строки 15–142

```
17 Записывает в TrainingModel значение InTrainingModel
19 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(10.0f, 10.0f) .MaxHeight(30.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(10.0f, 0.0f) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Train", "Train")) .IsEnabled_Lambda([this]() { return TrainingModel.IsValid() ? !TrainingModel.Pin()->IsTraining() : false; }) .OnClicked_Lambda([this]() { if (TrainingModel.IsValid()) { TrainingModel.Pin()->StartTraining(); return FReply::Handled(); } return FReply::Unhandled(); }) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(10.0f, 0.0f) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .IsEnabled_Lambda([this]() { return TrainingModel.IsValid() ? TrainingModel.Pin()->IsTraining() : false; }) .OnClicked_Lambda([this]() { if (TrainingModel.IsValid()) { TrainingModel.Pin()->StopTraining(); return FReply::Handled(); } return FReply::Unhandled(); }) ] ];
50 Объявляет — const int32 ProgressBarNum = TrainingModel.IsValid() ? TrainingModel.Pin()->GetProgressBarNum() : 0;
52 Цикл — for (int32 ProgressBarIdx = 0; ProgressBarIdx < ProgressBarNum; ProgressBarIdx++)
54   Операция — VerticalBox->AddSlot() .Padding(10.0f, 10.0f) .MaxHeight(20.0f) [ SNew(SProgressBar) .Percent_Lambda([this, ProgressBarIdx]() { if (TrainingModel.IsValid()) { const int32 Iteration = TrainingModel.Pin()->GetIterationNum(ProgressBarIdx); const int32 MaxIteration = TrainingModel.Pin()->GetMaxIterationNum(ProgressBarIdx); return MaxIteration > 1 ? TOptional<float>((float)Iteration / (MaxIteration - 1)) : TOptional<float>(0.0f); } return TOptional<float>(0.0f); }) ]
72   Операция — VerticalBox->AddSlot() .Padding(10.0f, 10.0f) .MaxHeight(30.0f) [ SNew(STextBlock).Text_Lambda([this, ProgressBarIdx]() { if (TrainingModel.IsValid()) { const TSharedPtr<ITrainingModel> Model = TrainingModel.Pin(); const FText Name = Model->GetProcessName(ProgressBarIdx); const FText ErrorMessage = Model->GetErrorMessage(); if (!ErrorMessage.IsEmpty()) { return ErrorMessage; } switch (Model->GetTrainingStatus(ProgressBarIdx)) { case ETrainingStatus::NotStarted: return FText::Format(LOCTEXT("NotStartedStatus", "Status: {0} not started."), Name); case ETrainingStatus::Preparing: return FText::Format(LOCTEXT("PreparingStatus", "Status: {0} waiting..."), Name); case ETrainingStatus::Training: { TOptional<FTimespan> RemainingTime = Model->GetEstimateTimeRemaining(ProgressBarIdx); FText TimeRemainingText; if (RemainingTime.IsSet()) { FNumberFormattingOptions DigitsFormatOptions; DigitsFormatOptions.SetMinimumIntegralDigits(2); DigitsFormatOptions.SetMaximumIntegralDigits(2); TimeRemainingText = FText::Format( LOCTEXT("RemainingTime", ", time remaining {0}:{1}:{2}"), FText::AsNumber(RemainingTime->GetDays() * 24 + RemainingTime->GetHours(), &DigitsFormatOptions), FText::AsNumber(RemainingTime->GetMinutes(), &DigitsFormatOptions), FText::AsNumber(RemainingTime->GetSeconds(), &DigitsFormatOptions)); } FNumberFormattingOptions LossFormatOptions; LossFormatOptions.SetMinimumFractionalDigits(5); LossFormatOptions.SetMaximumFractionalDigits(5); FNumberFormattingOptions IterationFormatOptions; IterationFormatOptions.SetMinimumIntegralDigits(7); IterationFormatOptions.SetUseGrouping(false); return FText::Format(LOCTEXT("TrainingStatus", "Status: {0} iteration {1} of {2}, loss {3}{4}"), Name, FText::AsNumber(Model->GetIterationNum(ProgressBarIdx), &IterationFormatOptions), FText::AsNumber(Model->GetMaxIterationNum(ProgressBarIdx), &IterationFormatOptions), FText::AsNumber(Model->GetTrainingLoss(ProgressBarIdx), &LossFormatOptions), TimeRemainingText); } case ETrainingStatus::Done: return FText::Format(LOCTEXT("DoneStatus", "Status: {0} complete."), Name); default: return LOCTEXT("ErrorStatus", "Error"); } } else { return FText(); } }) ]
137 Операция — ChildSlot [ StaticCastSharedRef<SWidget>(VerticalBox) ]
```

<a id="sym-211351"></a>

## UE::AnimGen::Editor::STraining::Construct::__anon1b785ef50102

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorTraining.cpp, строка 33 · function

```
UE::AnimGen::Editor::STraining::Construct::__anon1b785ef50102()
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — [this]
33 Возвращает TrainingModel.IsValid() ? !TrainingModel.Pin()->IsTraining() : false
```

<a id="sym-211352"></a>

## UE::AnimGen::Editor::STraining::Construct::__anon1b785ef50202

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorTraining.cpp, строка 34 · function

```
UE::AnimGen::Editor::STraining::Construct::__anon1b785ef50202()
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — [this]
34 Если (TrainingModel.IsValid())
34   Вызывает TrainingModel.Pin()->StartTraining()
34   Возвращает FReply::Handled()
34 Возвращает FReply::Unhandled()
```

<a id="sym-211353"></a>

## UE::AnimGen::Editor::STraining::Construct::__anon1b785ef50302

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorTraining.cpp, строка 44 · function

```
UE::AnimGen::Editor::STraining::Construct::__anon1b785ef50302()
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — [this]
44 Возвращает TrainingModel.IsValid() ? TrainingModel.Pin()->IsTraining() : false
```

<a id="sym-211354"></a>

## UE::AnimGen::Editor::STraining::Construct::__anon1b785ef50402

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorTraining.cpp, строка 45 · function

```
UE::AnimGen::Editor::STraining::Construct::__anon1b785ef50402()
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [this]
45 Если (TrainingModel.IsValid())
45   Вызывает TrainingModel.Pin()->StopTraining()
45   Возвращает FReply::Handled()
45 Возвращает FReply::Unhandled()
```

<a id="sym-211355"></a>

## UE::AnimGen::Editor::STraining::Construct::__anon1b785ef50502

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorTraining.cpp, строка 60 · function

```
UE::AnimGen::Editor::STraining::Construct::__anon1b785ef50502()
```

Лямбда AST · строки 60–69

```
59 Захват лямбды — [this, ProgressBarIdx]
61 Если (TrainingModel.IsValid())
63   Объявляет — const int32 Iteration = TrainingModel.Pin()->GetIterationNum(ProgressBarIdx);
64   Объявляет — const int32 MaxIteration = TrainingModel.Pin()->GetMaxIterationNum(ProgressBarIdx);
65   Возвращает MaxIteration > 1 ? TOptional<float>((float)Iteration / (MaxIteration - 1)) : TOptional<float>(0.0f)
68 Возвращает TOptional<float>(0.0f)
```

<a id="sym-211356"></a>

## UE::AnimGen::Editor::STraining::Construct::__anon1b785ef50602

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Private/SAnimGenEditorTraining.cpp, строка 77 · function

```
UE::AnimGen::Editor::STraining::Construct::__anon1b785ef50602()
```

Лямбда AST · строки 77–132

```
76 Захват лямбды — [this, ProgressBarIdx]
78 Если (TrainingModel.IsValid())
80   Объявляет — const TSharedPtr<ITrainingModel> Model = TrainingModel.Pin();
82   Объявляет — const FText Name = Model->GetProcessName(ProgressBarIdx);
83   Объявляет — const FText ErrorMessage = Model->GetErrorMessage();
85   Если (!ErrorMessage.IsEmpty())
85     Возвращает ErrorMessage
87   Выбор ветви — switch (Model->GetTrainingStatus(ProgressBarIdx))
89     Ветка ETrainingStatus::NotStarted
89       Возвращает FText::Format(LOCTEXT("NotStartedStatus", "Status: {0} not started."), Name)
90     Ветка ETrainingStatus::Preparing
90       Возвращает FText::Format(LOCTEXT("PreparingStatus", "Status: {0} waiting..."), Name)
91     Ветка ETrainingStatus::Training
93       Объявляет — TOptional<FTimespan> RemainingTime = Model->GetEstimateTimeRemaining(ProgressBarIdx);
95       Объявляет — FText TimeRemainingText;
96       Если (RemainingTime.IsSet())
98         Объявляет — FNumberFormattingOptions DigitsFormatOptions;
99         Вызывает DigitsFormatOptions.SetMinimumIntegralDigits(2)
100         Вызывает DigitsFormatOptions.SetMaximumIntegralDigits(2)
102         Записывает в TimeRemainingText значение FText::Format( LOCTEXT("RemainingTime", ", time remaining {0}:{1}:{2}"), FText::AsNumber(RemainingTime->GetDays() * 24 + RemainingTime->GetHours(), &DigitsFormatOptions), FText::AsNumber(RemainingTime->GetMinutes(), &DigitsFormatOptions), FText::AsNumber(RemainingTime->GetSeconds(), &DigitsFormatOptions))
109       Объявляет — FNumberFormattingOptions LossFormatOptions;
110       Вызывает LossFormatOptions.SetMinimumFractionalDigits(5)
111       Вызывает LossFormatOptions.SetMaximumFractionalDigits(5)
113       Объявляет — FNumberFormattingOptions IterationFormatOptions;
114       Вызывает IterationFormatOptions.SetMinimumIntegralDigits(7)
115       Вызывает IterationFormatOptions.SetUseGrouping(false)
117       Возвращает FText::Format(LOCTEXT("TrainingStatus", "Status: {0} iteration {1} of {2}, loss {3}{4}"), Name, FText::AsNumber(Model->GetIterationNum(ProgressBarIdx), &IterationFormatOptions), FText::AsNumber(Model->GetMaxIterationNum(ProgressBarIdx), &IterationFormatOptions), FText::AsNumber(Model->GetTrainingLoss(ProgressBarIdx), &LossFormatOptions), TimeRemainingText)
124     Ветка ETrainingStatus::Done
124       Возвращает FText::Format(LOCTEXT("DoneStatus", "Status: {0} complete."), Name)
125     Ветка default
125       Возвращает LOCTEXT("ErrorStatus", "Error")
128 Иначе
130   Возвращает FText()
```

<a id="sym-211357"></a>

## FAnimGenEditorModule::StartupModule

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditor.h, строка 12 · prototype

```
void FAnimGenEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0212.md#sym-211113)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-211358"></a>

## FAnimGenEditorModule::ShutdownModule

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditor.h, строка 13 · prototype

```
void FAnimGenEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0212.md#sym-211114)

<a id="sym-211359"></a>

## UE::AnimGen::Editor::FAutoEncoderMode::FAutoEncoderMode

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderMode.h, строка 34 · prototype

```
UE::AnimGen::Editor::FAutoEncoderMode::FAutoEncoderMode()
```

[Разбор связанной реализации](symbols-0212.md#sym-211117)

<a id="sym-211360"></a>

## UE::AnimGen::Editor::FAutoEncoderMode::~FAutoEncoderMode

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderMode.h, строка 35 · prototype

```
UE::AnimGen::Editor::FAutoEncoderMode::~FAutoEncoderMode()
```

[Разбор связанной реализации](symbols-0212.md#sym-211118)

<a id="sym-211361"></a>

## UE::AnimGen::Editor::FAutoEncoderMode::Tick

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderMode.h, строка 39 · prototype

```
void UE::AnimGen::Editor::FAutoEncoderMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0212.md#sym-211119)

<a id="sym-211362"></a>

## UE::AnimGen::Editor::FAutoEncoderMode::Render

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderMode.h, строка 40 · prototype

```
void UE::AnimGen::Editor::FAutoEncoderMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0212.md#sym-211123)

<a id="sym-211363"></a>

## UAnimGenEditorAutoEncoderAssetDefinition::GetAssetDisplayName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 26 · prototype

```
FText UAnimGenEditorAutoEncoderAssetDefinition::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211124)

<a id="sym-211364"></a>

## UAnimGenEditorAutoEncoderAssetDefinition::GetAssetColor

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 27 · prototype

```
FLinearColor UAnimGenEditorAutoEncoderAssetDefinition::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211125)

<a id="sym-211365"></a>

## UAnimGenEditorAutoEncoderAssetDefinition::GetAssetClass

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 28 · prototype

```
TSoftClassPtr<UObject> UAnimGenEditorAutoEncoderAssetDefinition::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211126)

<a id="sym-211366"></a>

## UAnimGenEditorAutoEncoderAssetDefinition::GetAssetCategories

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 29 · prototype

```
TConstArrayView<FAssetCategoryPath> UAnimGenEditorAutoEncoderAssetDefinition::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211127)

<a id="sym-211367"></a>

## UAnimGenEditorAutoEncoderAssetDefinition::OpenAssets

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 30 · prototype

```
EAssetCommandResult UAnimGenEditorAutoEncoderAssetDefinition::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211128)

<a id="sym-211368"></a>

## UAnimGenAutoEncoderEditorFactory::UAnimGenAutoEncoderEditorFactory

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 40 · prototype

```
UAnimGenAutoEncoderEditorFactory::UAnimGenAutoEncoderEditorFactory()
```

[Разбор связанной реализации](symbols-0212.md#sym-211131)

<a id="sym-211369"></a>

## UAnimGenAutoEncoderEditorFactory::FactoryCreateNew

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 43 · prototype

```
UObject * UAnimGenAutoEncoderEditorFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0212.md#sym-211132)

Комментарий исходника

```
UFactory overrides.
```

<a id="sym-211370"></a>

## UAnimGenAutoEncoderEditorFactory::GetDisplayName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 44 · prototype

```
FText UAnimGenAutoEncoderEditorFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211135)

<a id="sym-211371"></a>

## UAnimGenAutoEncoderEditorFactory::GetMenuCategories

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 45 · prototype

```
uint32 UAnimGenAutoEncoderEditorFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211136)

<a id="sym-211372"></a>

## UAnimGenAutoEncoderEditorFactory::GetToolTip

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 46 · prototype

```
FText UAnimGenAutoEncoderEditorFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211137)

<a id="sym-211373"></a>

## UAnimGenAutoEncoderEditorFactory::GetDefaultNewAssetName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 47 · prototype

```
FString UAnimGenAutoEncoderEditorFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211138)

<a id="sym-211374"></a>

## UAnimGenAutoEncoderEditorFactory::ConfigureProperties

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 48 · prototype

```
bool UAnimGenAutoEncoderEditorFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0212.md#sym-211134)

<a id="sym-211375"></a>

## UAnimGenAutoEncoderEditorFactory::ShouldShowInNewMenu

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 49 · prototype

```
bool UAnimGenAutoEncoderEditorFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211133)

<a id="sym-211376"></a>

## UAnimGenAutoEncoderEditorFactory::GetMenuCategorySubMenus

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 50 · prototype

```
const TArray<FText> & UAnimGenAutoEncoderEditorFactory::GetMenuCategorySubMenus() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211139)

<a id="sym-211377"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::MakeInstance

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 72 · prototype

```
TSharedRef<IDetailCustomization> UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0212.md#sym-211140)

<a id="sym-211378"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::CustomizeDetails

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 74 · prototype

```
void UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0212.md#sym-211141)

<a id="sym-211379"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::OnGenerateRow

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 77 · prototype

```
TSharedRef<ITableRow> UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::OnGenerateRow(TSharedPtr<AnimDatabase::Editor::FQueryEntry> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0212.md#sym-211143)

Комментарий исходника

```
Callback to generate a single row of the list of ranges
```

<a id="sym-211380"></a>

## UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::OnSelectionChanged

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 80 · prototype

```
void UE::AnimGen::Editor::FAutoEncoderTrainingSettingsDetails::OnSelectionChanged(TSharedPtr<AnimDatabase::Editor::FQueryEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0212.md#sym-211142)

Комментарий исходника

```
Callback for when the selection changes
```

<a id="sym-211381"></a>

## UE::AnimGen::Editor::FAutoEncoderDetails::MakeInstance

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 96 · prototype

```
TSharedRef<IDetailCustomization> UE::AnimGen::Editor::FAutoEncoderDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0212.md#sym-211148)

<a id="sym-211382"></a>

## UE::AnimGen::Editor::FAutoEncoderDetails::CustomizeDetails

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 98 · prototype

```
void UE::AnimGen::Editor::FAutoEncoderDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0212.md#sym-211149)

<a id="sym-211383"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::InitAssetEditor

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 105 · prototype

```
void UE::AnimGen::Editor::FAutoEncoderToolkit::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UAnimGenAutoEncoder * InAutoEncoder)
```

[Разбор связанной реализации](symbols-0212.md#sym-211207)

<a id="sym-211384"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::RegisterTabSpawners

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 107 · prototype

```
void UE::AnimGen::Editor::FAutoEncoderToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0212.md#sym-211208)

<a id="sym-211385"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::UnregisterTabSpawners

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 108 · prototype

```
void UE::AnimGen::Editor::FAutoEncoderToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0212.md#sym-211216)

<a id="sym-211386"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::GetToolkitFName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 109 · prototype

```
FName UE::AnimGen::Editor::FAutoEncoderToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211217)

<a id="sym-211387"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::GetBaseToolkitName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 110 · prototype

```
FText UE::AnimGen::Editor::FAutoEncoderToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211218)

<a id="sym-211388"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::GetToolkitName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 111 · prototype

```
FText UE::AnimGen::Editor::FAutoEncoderToolkit::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211219)

<a id="sym-211389"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 112 · prototype

```
FLinearColor UE::AnimGen::Editor::FAutoEncoderToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211220)

<a id="sym-211390"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 113 · prototype

```
FString UE::AnimGen::Editor::FAutoEncoderToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211221)

<a id="sym-211391"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::ReconstructTimelineWidget

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 116 · prototype

```
void UE::AnimGen::Editor::FAutoEncoderToolkit::ReconstructTimelineWidget()
```

[Разбор связанной реализации](symbols-0212.md#sym-211222)

Комментарий исходника

```
Reconstruct the timeline widget. This can be used for when new ranges are selected.
```

<a id="sym-211392"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::Tick

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 119 · prototype

```
void UE::AnimGen::Editor::FAutoEncoderToolkit::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0212.md#sym-211223)

Комментарий исходника

```
Begin FTickableEditorObject interface
```

<a id="sym-211393"></a>

## UE::AnimGen::Editor::FAutoEncoderToolkit::GetStatId

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorAutoEncoderToolkit.h, строка 120 · prototype

```
TStatId UE::AnimGen::Editor::FAutoEncoderToolkit::GetStatId() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211224)

<a id="sym-211394"></a>

## UE::AnimGen::Editor::FControllerMode::FControllerMode

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerMode.h, строка 33 · prototype

```
UE::AnimGen::Editor::FControllerMode::FControllerMode()
```

[Разбор связанной реализации](symbols-0212.md#sym-211229)

<a id="sym-211395"></a>

## UE::AnimGen::Editor::FControllerMode::~FControllerMode

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerMode.h, строка 34 · prototype

```
UE::AnimGen::Editor::FControllerMode::~FControllerMode()
```

[Разбор связанной реализации](symbols-0212.md#sym-211230)

<a id="sym-211396"></a>

## UE::AnimGen::Editor::FControllerMode::Tick

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerMode.h, строка 38 · prototype

```
void UE::AnimGen::Editor::FControllerMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0212.md#sym-211231)

<a id="sym-211397"></a>

## UE::AnimGen::Editor::FControllerMode::Render

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerMode.h, строка 39 · prototype

```
void UE::AnimGen::Editor::FControllerMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0212.md#sym-211233)

<a id="sym-211398"></a>

## UAnimGenEditorControllerAssetDefinition::GetAssetDisplayName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 26 · prototype

```
FText UAnimGenEditorControllerAssetDefinition::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211234)

<a id="sym-211399"></a>

## UAnimGenEditorControllerAssetDefinition::GetAssetColor

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 27 · prototype

```
FLinearColor UAnimGenEditorControllerAssetDefinition::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211235)

<a id="sym-211400"></a>

## UAnimGenEditorControllerAssetDefinition::GetAssetClass

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 28 · prototype

```
TSoftClassPtr<UObject> UAnimGenEditorControllerAssetDefinition::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211236)

<a id="sym-211401"></a>

## UAnimGenEditorControllerAssetDefinition::GetAssetCategories

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 29 · prototype

```
TConstArrayView<FAssetCategoryPath> UAnimGenEditorControllerAssetDefinition::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211237)

<a id="sym-211402"></a>

## UAnimGenEditorControllerAssetDefinition::OpenAssets

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 30 · prototype

```
EAssetCommandResult UAnimGenEditorControllerAssetDefinition::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211238)

<a id="sym-211403"></a>

## UAnimGenControllerEditorFactory::UAnimGenControllerEditorFactory

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 40 · prototype

```
UAnimGenControllerEditorFactory::UAnimGenControllerEditorFactory()
```

[Разбор связанной реализации](symbols-0212.md#sym-211241)

<a id="sym-211404"></a>

## UAnimGenControllerEditorFactory::FactoryCreateNew

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 43 · prototype

```
UObject * UAnimGenControllerEditorFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0212.md#sym-211242)

Комментарий исходника

```
UFactory overrides.
```

<a id="sym-211405"></a>

## UAnimGenControllerEditorFactory::GetDisplayName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 44 · prototype

```
FText UAnimGenControllerEditorFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211245)

<a id="sym-211406"></a>

## UAnimGenControllerEditorFactory::GetMenuCategories

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 45 · prototype

```
uint32 UAnimGenControllerEditorFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211246)

<a id="sym-211407"></a>

## UAnimGenControllerEditorFactory::GetToolTip

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 46 · prototype

```
FText UAnimGenControllerEditorFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211247)

<a id="sym-211408"></a>

## UAnimGenControllerEditorFactory::GetDefaultNewAssetName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 47 · prototype

```
FString UAnimGenControllerEditorFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211248)

<a id="sym-211409"></a>

## UAnimGenControllerEditorFactory::ConfigureProperties

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 48 · prototype

```
bool UAnimGenControllerEditorFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0212.md#sym-211244)

<a id="sym-211410"></a>

## UAnimGenControllerEditorFactory::ShouldShowInNewMenu

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 49 · prototype

```
bool UAnimGenControllerEditorFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211243)

<a id="sym-211411"></a>

## UAnimGenControllerEditorFactory::GetMenuCategorySubMenus

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 50 · prototype

```
const TArray<FText> & UAnimGenControllerEditorFactory::GetMenuCategorySubMenus() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211249)

<a id="sym-211412"></a>

## UE::AnimGen::Editor::FControllerTrainingSettingsDetails::MakeInstance

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 74 · prototype

```
TSharedRef<IDetailCustomization> UE::AnimGen::Editor::FControllerTrainingSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0212.md#sym-211250)

<a id="sym-211413"></a>

## UE::AnimGen::Editor::FControllerTrainingSettingsDetails::CustomizeDetails

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 76 · prototype

```
void UE::AnimGen::Editor::FControllerTrainingSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0212.md#sym-211251)

<a id="sym-211414"></a>

## UE::AnimGen::Editor::FControllerTrainingSettingsDetails::OnGenerateRow

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 79 · prototype

```
TSharedRef<ITableRow> UE::AnimGen::Editor::FControllerTrainingSettingsDetails::OnGenerateRow(TSharedPtr<AnimDatabase::Editor::FQueryEntry> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0212.md#sym-211253)

Комментарий исходника

```
Callback to generate a single row of the list of ranges
```

<a id="sym-211415"></a>

## UE::AnimGen::Editor::FControllerTrainingSettingsDetails::OnSelectionChanged

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 82 · prototype

```
void UE::AnimGen::Editor::FControllerTrainingSettingsDetails::OnSelectionChanged(TSharedPtr<AnimDatabase::Editor::FQueryEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0212.md#sym-211252)

Комментарий исходника

```
Callback for when the selection changes
```

<a id="sym-211416"></a>

## UE::AnimGen::Editor::FControllerDetails::MakeInstance

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 98 · prototype

```
TSharedRef<IDetailCustomization> UE::AnimGen::Editor::FControllerDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0212.md#sym-211258)

<a id="sym-211417"></a>

## UE::AnimGen::Editor::FControllerDetails::CustomizeDetails

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 100 · prototype

```
void UE::AnimGen::Editor::FControllerDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0212.md#sym-211259)

<a id="sym-211418"></a>

## UE::AnimGen::Editor::FControllerToolkit::InitAssetEditor

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 107 · prototype

```
void UE::AnimGen::Editor::FControllerToolkit::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UAnimGenController * InController)
```

[Разбор связанной реализации](symbols-0212.md#sym-211307)

<a id="sym-211419"></a>

## UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 109 · prototype

```
void UE::AnimGen::Editor::FControllerToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0212.md#sym-211308)

<a id="sym-211420"></a>

## UE::AnimGen::Editor::FControllerToolkit::UnregisterTabSpawners

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 110 · prototype

```
void UE::AnimGen::Editor::FControllerToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0212.md#sym-211317)

<a id="sym-211421"></a>

## UE::AnimGen::Editor::FControllerToolkit::GetToolkitFName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 111 · prototype

```
FName UE::AnimGen::Editor::FControllerToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211318)

<a id="sym-211422"></a>

## UE::AnimGen::Editor::FControllerToolkit::GetBaseToolkitName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 112 · prototype

```
FText UE::AnimGen::Editor::FControllerToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211319)

<a id="sym-211423"></a>

## UE::AnimGen::Editor::FControllerToolkit::GetToolkitName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 113 · prototype

```
FText UE::AnimGen::Editor::FControllerToolkit::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211320)

<a id="sym-211424"></a>

## UE::AnimGen::Editor::FControllerToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 114 · prototype

```
FLinearColor UE::AnimGen::Editor::FControllerToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211321)

<a id="sym-211425"></a>

## UE::AnimGen::Editor::FControllerToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 115 · prototype

```
FString UE::AnimGen::Editor::FControllerToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211322)

<a id="sym-211426"></a>

## UE::AnimGen::Editor::FControllerToolkit::AddToolbarButton

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 116 · prototype

```
void UE::AnimGen::Editor::FControllerToolkit::AddToolbarButton(FToolBarBuilder & Builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-211427"></a>

## UE::AnimGen::Editor::FControllerToolkit::Tick

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 119 · prototype

```
void UE::AnimGen::Editor::FControllerToolkit::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0212.md#sym-211323)

Комментарий исходника

```
FTickableEditorObject interface
```

<a id="sym-211428"></a>

## UE::AnimGen::Editor::FControllerToolkit::GetStatId

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorControllerToolkit.h, строка 120 · prototype

```
TStatId UE::AnimGen::Editor::FControllerToolkit::GetStatId() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211324)

<a id="sym-211429"></a>

## UE::AnimGen::Editor::FPerfCounter::FPerfCounter

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorPerfCounter.h, строка 15 · prototype

```
UE_API UE::AnimGen::Editor::FPerfCounter::FPerfCounter()
```

[Разбор связанной реализации](symbols-0212.md#sym-211325)

<a id="sym-211430"></a>

## UE::AnimGen::Editor::FPerfCounter::Reset

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorPerfCounter.h, строка 17 · prototype

```
UE_API void UE::AnimGen::Editor::FPerfCounter::Reset()
```

[Разбор связанной реализации](symbols-0212.md#sym-211326)

<a id="sym-211431"></a>

## UE::AnimGen::Editor::FPerfCounter::Begin

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorPerfCounter.h, строка 18 · prototype

```
UE_API void UE::AnimGen::Editor::FPerfCounter::Begin()
```

[Разбор связанной реализации](symbols-0212.md#sym-211327)

<a id="sym-211432"></a>

## UE::AnimGen::Editor::FPerfCounter::End

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorPerfCounter.h, строка 19 · prototype

```
UE_API void UE::AnimGen::Editor::FPerfCounter::End()
```

[Разбор связанной реализации](symbols-0212.md#sym-211328)

<a id="sym-211433"></a>

## UE::AnimGen::Editor::FPerfCounter::GetAverage

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorPerfCounter.h, строка 20 · prototype

```
UE_API uint64 UE::AnimGen::Editor::FPerfCounter::GetAverage() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211329)

<a id="sym-211434"></a>

## UE::AnimGen::Editor::ITrainingModel::IsEmpty

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorTraining.h, строка 22 · function

```
bool UE::AnimGen::Editor::ITrainingModel::IsEmpty() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-211435"></a>

## UE::AnimGen::Editor::ITrainingModel::StartTraining

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorTraining.h, строка 24 · function

```
void UE::AnimGen::Editor::ITrainingModel::StartTraining()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-211436"></a>

## UE::AnimGen::Editor::ITrainingModel::StopTraining

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorTraining.h, строка 25 · function

```
void UE::AnimGen::Editor::ITrainingModel::StopTraining()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-211437"></a>

## UE::AnimGen::Editor::ITrainingModel::IsTraining

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorTraining.h, строка 26 · function

```
bool UE::AnimGen::Editor::ITrainingModel::IsTraining() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-211438"></a>

## UE::AnimGen::Editor::ITrainingModel::GetProgressBarNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorTraining.h, строка 28 · function

```
int32 UE::AnimGen::Editor::ITrainingModel::GetProgressBarNum() const
```

AST · строки 28–28

```
28 Возвращает 0
```

<a id="sym-211439"></a>

## UE::AnimGen::Editor::ITrainingModel::GetProcessName

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorTraining.h, строка 29 · function

```
FText UE::AnimGen::Editor::ITrainingModel::GetProcessName(const int32 ProgressBarIdx) const
```

Возвращает результат NSLOCTEXT с аргументами "AnimGenTraining", "TrainingProcess", "Training". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает NSLOCTEXT("AnimGenTraining", "TrainingProcess", "Training")
```

<a id="sym-211440"></a>

## UE::AnimGen::Editor::ITrainingModel::GetIterationNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorTraining.h, строка 30 · function

```
int32 UE::AnimGen::Editor::ITrainingModel::GetIterationNum(const int32 ProgressBarIdx) const
```

AST · строки 30–30

```
30 Возвращает 0
```

<a id="sym-211441"></a>

## UE::AnimGen::Editor::ITrainingModel::GetMaxIterationNum

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorTraining.h, строка 31 · function

```
int32 UE::AnimGen::Editor::ITrainingModel::GetMaxIterationNum(const int32 ProgressBarIdx) const
```

AST · строки 31–31

```
31 Возвращает 0
```

<a id="sym-211442"></a>

## UE::AnimGen::Editor::ITrainingModel::GetTrainingStatus

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorTraining.h, строка 32 · function

```
ETrainingStatus UE::AnimGen::Editor::ITrainingModel::GetTrainingStatus(const int32 ProgressBarIdx) const
```

AST · строки 32–32

```
32 Возвращает ETrainingStatus::NotStarted
```

<a id="sym-211443"></a>

## UE::AnimGen::Editor::ITrainingModel::GetTrainingLoss

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorTraining.h, строка 33 · function

```
float UE::AnimGen::Editor::ITrainingModel::GetTrainingLoss(const int32 ProgressBarIdx) const
```

AST · строки 33–33

```
33 Возвращает 0.0f
```

<a id="sym-211444"></a>

## UE::AnimGen::Editor::ITrainingModel::GetEstimateTimeRemaining

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorTraining.h, строка 34 · function

```
TOptional<FTimespan> UE::AnimGen::Editor::ITrainingModel::GetEstimateTimeRemaining(const int32 ProgressBarIdx) const
```

AST · строки 34–34

```
34 Возвращает TOptional<FTimespan>()
```

<a id="sym-211445"></a>

## UE::AnimGen::Editor::ITrainingModel::GetErrorMessage

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGenEditorTraining.h, строка 36 · function

```
FText UE::AnimGen::Editor::ITrainingModel::GetErrorMessage() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает FText()
```

<a id="sym-211446"></a>

## UAnimGraphNode_AnimGenController::GetNodeTitleColor

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGraphNode_AnimGenController.h, строка 20 · prototype

```
FLinearColor UAnimGraphNode_AnimGenController::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211330)

<a id="sym-211447"></a>

## UAnimGraphNode_AnimGenController::GetTooltipText

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGraphNode_AnimGenController.h, строка 21 · prototype

```
FText UAnimGraphNode_AnimGenController::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211331)

<a id="sym-211448"></a>

## UAnimGraphNode_AnimGenController::GetNodeTitle

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGraphNode_AnimGenController.h, строка 22 · prototype

```
FText UAnimGraphNode_AnimGenController::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211332)

<a id="sym-211449"></a>

## UAnimGraphNode_AnimGenController::GetMenuCategory

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGraphNode_AnimGenController.h, строка 23 · prototype

```
FText UAnimGraphNode_AnimGenController::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211333)

<a id="sym-211450"></a>

## UAnimGraphNode_AnimGenController::GetOutputLinkAttributes

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/AnimGraphNode_AnimGenController.h, строка 26 · prototype

```
void UAnimGraphNode_AnimGenController::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211334)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-211451"></a>

## UE::AnimGen::Editor::SControlObject::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/SAnimGenEditorControlObject.h, строка 48 · function

```
UE::AnimGen::Editor::SControlObject::SLATE_BEGIN_ARGS(SControlObject)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-211452"></a>

## UE::AnimGen::Editor::SControlObject::SLATE_END_ARGS

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/SAnimGenEditorControlObject.h, строка 49 · prototype

```
UE::AnimGen::Editor::SControlObject::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-211453"></a>

## UE::AnimGen::Editor::SControlObject::Construct

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/SAnimGenEditorControlObject.h, строка 51 · prototype

```
UE_API void UE::AnimGen::Editor::SControlObject::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0212.md#sym-211335)

<a id="sym-211454"></a>

## UE::AnimGen::Editor::SControlObject::OnGenerateRow

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/SAnimGenEditorControlObject.h, строка 53 · prototype

```
UE_API TSharedRef<ITableRow> UE::AnimGen::Editor::SControlObject::OnGenerateRow(TSharedPtr<FControlObjectTreeElement> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0212.md#sym-211336)

<a id="sym-211455"></a>

## UE::AnimGen::Editor::SControlObject::OnGetChildren

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/SAnimGenEditorControlObject.h, строка 54 · prototype

```
UE_API void UE::AnimGen::Editor::SControlObject::OnGetChildren(TSharedPtr<FControlObjectTreeElement> InItem,TArray<TSharedPtr<FControlObjectTreeElement>> & OutChildren)
```

[Разбор связанной реализации](symbols-0212.md#sym-211345)

<a id="sym-211456"></a>

## UE::AnimGen::Editor::SControlObject::OnExpansionChanged

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/SAnimGenEditorControlObject.h, строка 55 · prototype

```
UE_API void UE::AnimGen::Editor::SControlObject::OnExpansionChanged(TSharedPtr<FControlObjectTreeElement> Item,bool bExpanded)
```

[Разбор связанной реализации](symbols-0212.md#sym-211346)

<a id="sym-211457"></a>

## UE::AnimGen::Editor::SControlObject::RefreshExpansion

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/SAnimGenEditorControlObject.h, строка 57 · prototype

```
UE_API void UE::AnimGen::Editor::SControlObject::RefreshExpansion(const TArrayView<const TSharedPtr<FControlObjectTreeElement>> Items)
```

[Разбор связанной реализации](symbols-0212.md#sym-211347)

<a id="sym-211458"></a>

## UE::AnimGen::Editor::SControlObject::RefreshTreeElements

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/SAnimGenEditorControlObject.h, строка 58 · prototype

```
UE_API void UE::AnimGen::Editor::SControlObject::RefreshTreeElements()
```

[Разбор связанной реализации](symbols-0212.md#sym-211348)

<a id="sym-211459"></a>

## UE::AnimGen::Editor::SControlObject::GetTreeElementsRef

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/SAnimGenEditorControlObject.h, строка 60 · prototype

```
UE_API TArray<TSharedPtr<FControlObjectTreeElement>> & UE::AnimGen::Editor::SControlObject::GetTreeElementsRef()
```

[Разбор связанной реализации](symbols-0212.md#sym-211349)

<a id="sym-211460"></a>

## UE::AnimGen::Editor::STraining::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/SAnimGenEditorTraining.h, строка 18 · function

```
UE::AnimGen::Editor::STraining::SLATE_BEGIN_ARGS(STraining)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-211461"></a>

## UE::AnimGen::Editor::STraining::SLATE_END_ARGS

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/SAnimGenEditorTraining.h, строка 19 · prototype

```
UE::AnimGen::Editor::STraining::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-211462"></a>

## UE::AnimGen::Editor::STraining::Construct

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/Public/SAnimGenEditorTraining.h, строка 21 · prototype

```
UE_API void UE::AnimGen::Editor::STraining::Construct(const FArguments & InArgs,const TWeakPtr<ITrainingModel> InTrainingModel)
```

[Разбор связанной реализации](symbols-0212.md#sym-211350)

<a id="sym-211463"></a>

## UE::Anim::BoneMask::FCompactPoseRotationsCS::SetBoneRotationCS

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 22 · function

```
void UE::Anim::BoneMask::FCompactPoseRotationsCS::SetBoneRotationCS(const FCompactPoseBoneIndex & BoneIndex,const FQuat & NewRotationCS)
```

AST · строки 22–27

```
24 Объявляет — const int32 Idx = BoneIndex.GetInt();
25 Записывает в ComponentSpaceMask[Idx] значение true
26 Записывает в BoneRotationsCS[Idx] значение NewRotationCS
```

<a id="sym-211464"></a>

## UE::Anim::BoneMask::FCompactPoseRotationsCS::InitPose

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 29 · function

```
void UE::Anim::BoneMask::FCompactPoseRotationsCS::InitPose(const FCompactPose & LocalPose,const bool bRootSpace=false)
```

AST · строки 29–45

```
32 Вызывает BoneRotationsCS.Reset()
33 Вызывает ComponentSpaceMask.Reset()
35 Объявляет — const int32 NumBones = LocalPose.GetNumBones();
37 Вызывает BoneRotationsCS.AddUninitialized(NumBones)
38 Вызывает ComponentSpaceMask.Reserve(NumBones)
41 Записывает в BoneRotationsCS[0] значение bRootSpace ? FQuat::Identity : LocalPose[FCompactPoseBoneIndex(0)].GetRotation()
42 Вызывает ComponentSpaceMask.Add(true)
44 Вызывает ComponentSpaceMask.Add(false, NumBones - 1)
```

<a id="sym-211465"></a>

## UE::Anim::BoneMask::FCompactPoseRotationsCS::SafeGetBoneRotationCS

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 47 · function

```
const FQuat & UE::Anim::BoneMask::FCompactPoseRotationsCS::SafeGetBoneRotationCS(const FCompactPoseBoneIndex BoneIndex,const FCompactPose & LocalPose)
```

Границы Ctags · строки 47–61

```
49 Объявляет — const int32 Idx = BoneIndex.GetInt();
51 Если (ensureMsgf(ComponentSpaceMask.IsValidIndex(Idx), TEXT("BoneMask::FCompactPoseRotationsCS. SafeGetBoneRotationCS. Bone Index '%d' is not a valid index in ComponentSpaceMask with Num: %d"), Idx, ComponentSpaceMask.Num()))
54   Если (ComponentSpaceMask[Idx] == false)
56     Вызывает CalculateRotationCS(BoneIndex, LocalPose)
60 Возвращает UnsafeGetBoneRotationCS(BoneIndex)
```

<a id="sym-211466"></a>

## UE::Anim::BoneMask::FCompactPoseRotationsCS::UnsafeGetBoneRotationCS

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 64 · function

```
const FQuat & UE::Anim::BoneMask::FCompactPoseRotationsCS::UnsafeGetBoneRotationCS(const FCompactPoseBoneIndex BoneIndex)
```

Границы Ctags · строки 64–75

```
66 Если (ensureMsgf(BoneRotationsCS.IsValidIndex(BoneIndex.GetInt()), TEXT("BoneMask::FCompactPoseRotationsCS. UnsafeGetBoneRotationCS Bone Index '%d' is not a valid index BoneRotationsCS with Num: %d"), BoneIndex.GetInt(), BoneRotationsCS.Num()))
69   Возвращает BoneRotationsCS[BoneIndex.GetInt()]
71 Иначе
73   Возвращает FQuat::Identity
```

<a id="sym-211467"></a>

## UE::Anim::BoneMask::FCompactPoseRotationsCS::CalculateRotationCS

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 77 · function

```
void UE::Anim::BoneMask::FCompactPoseRotationsCS::CalculateRotationCS(const FCompactPoseBoneIndex BoneIndex,const FCompactPose & LocalPose)
```

AST · строки 77–139

```
79 Если (ensureMsgf(LocalPose.IsValid(), TEXT("BoneMask::FCompactPoseRotationsCS. LocalPose is not valid")))
81   Если (ensureMsgf(LocalPose.IsValidIndex(BoneIndex), TEXT("BoneMask::FCompactPoseRotationsCS. Bone Index '%d' is not a valid index in Local Pose with Num Bones: %d"), BoneIndex.GetInt(), LocalPose.GetNumBones()))
85     Объявляет — const FCompactPoseBoneIndex ParentIndex = LocalPose.GetParentBoneIndex(BoneIndex);
86     Если (ensureMsgf(LocalPose.IsValidIndex(ParentIndex), TEXT("BoneMask::FCompactPoseRotationsCS. Bone Index '%d' Parent of '%d' is not a valid index in Local Pose with Num Bones: %d"), ParentIndex.GetInt(), BoneIndex.GetInt(), LocalPose.GetNumBones()))
89       Объявляет — const int32 ParentBoneIdx = ParentIndex.GetInt();
90       Если (ensureMsgf(ComponentSpaceMask.IsValidIndex(ParentBoneIdx), TEXT("BoneMask::FCompactPoseRotationsCS. Bone Index '%d' Parent of '%d' is not a valid index in ComponentSpaceMask with Num: %d"), ParentBoneIdx, BoneIndex.GetInt(), ComponentSpaceMask.Num()))
94         Если (ComponentSpaceMask[ParentBoneIdx] == false)
97           Вызывает CalculateRotationCS(ParentIndex, LocalPose)
100         Объявляет — const int32 BoneIdx = BoneIndex.GetInt();
102         Если (ensureMsgf(ComponentSpaceMask[ParentBoneIdx] == true, TEXT("BoneMask::FCompactPoseRotationsCS. ComponentSpaceMask flag for Bone Index '%d' is not true"), ParentBoneIdx))
105           Объявляет — FQuat LocalPoseRotation = LocalPose[BoneIndex].GetRotation();
106           Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
107             Если (LocalPoseRotation.ContainsNaN())
109               Вызывает logOrEnsureNanError(TEXT("LocalPose for BoneIndex '%d' ContainsNaN"), BoneIdx)
110               Записывает в LocalPoseRotation значение FQuat::Identity
113             Если (BoneRotationsCS[ParentBoneIdx].ContainsNaN())
115               Вызывает logOrEnsureNanError(TEXT("BoneRotationsCS for BoneIndex '%d' ContainsNaN"), ParentBoneIdx)
116               Записывает в BoneRotationsCS[ParentBoneIdx] значение FQuat::Identity
121           Записывает в BoneRotationsCS[BoneIdx] значение BoneRotationsCS[ParentBoneIdx] * LocalPoseRotation
123           Вызывает BoneRotationsCS[BoneIdx].Normalize()
125           Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
126             Если (BoneRotationsCS[BoneIdx].ContainsNaN())
128               Вызывает logOrEnsureNanError(TEXT("BoneRotationsCS for BoneIndex '%d' ContainsNaN"), BoneIdx)
129               Записывает в BoneRotationsCS[BoneIdx] значение FQuat::Identity
133           Записывает в ComponentSpaceMask[BoneIdx] значение true
```

<a id="sym-211468"></a>

## BoneMaskBlend

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 167 · function

```
void BoneMaskBlend(FCompactPose & BasePose,TConstArrayView<FCompactPose> BlendPoses,FBlendedCurve & BaseCurve,TConstArrayView<FBlendedCurve> BlendedCurves,UE::Anim::FStackAttributeContainer & BaseAttributes,TConstArrayView<UE::Anim::FStackAttributeContainer> BlendAttributes,FAnimationPoseData & OutAnimationPoseData,TConstArrayView<FPerBoneBlendWeight> BoneBlendWeightsForAttributes,TConstArrayView<UE::Anim::BoneMask::FBodyPartData> BodyPartsData,enum ECurveBlendOption::Type CurveBlendOption,bool bRootSpace=false)
```

AST · строки 167–466

```
171 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BoneMaskBlend)
175 Объявляет — FCompactPose& OutPose = OutAnimationPoseData.GetPose();
176 Объявляет — FBlendedCurve& OutCurve = OutAnimationPoseData.GetCurve();
177 Объявляет — UE::Anim::FStackAttributeContainer& OutAttributes = OutAnimationPoseData.GetAttributes();
180 Объявляет — const int32 NumPoses = BlendPoses.Num();
181 Если (NumPoses == 0 || BodyPartsData.Num() == 0)
183   Вызывает OutPose.MoveBonesFrom(BasePose)
184   Вызывает OutAttributes.MoveFrom(BaseAttributes)
185   Завершает вызов без значения
188 Объявляет — const int32 NumBones = BasePose.GetNumBones();
189 Вызывает check(BoneBlendWeightsForAttributes.Num() == NumBones)
190 Вызывает check(OutPose.GetNumBones() == NumBones)
192 Перебор — for (const FPerBoneBlendWeight& PerBoneBlendWeight : BoneBlendWeightsForAttributes)
194   Вызывает check(PerBoneBlendWeight.SourceIndex >= 0)
195   Вызывает check(PerBoneBlendWeight.SourceIndex < NumPoses)
198 Перебор — for (const FCompactPose& BlendPose : BlendPoses)
200   Вызывает check(BlendPose.GetNumBones() == NumBones)
203 Операция — using FBoneMaskBlendScratchArea = UE::Anim::BoneMask::FBoneMaskBlendScratchArea;
204 Объявляет — FBoneMaskBlendScratchArea& ScratchArea = FBoneMaskBlendScratchArea::Get();
205 Объявляет — TArray<float>& MaxPoseWeights = ScratchArea.MaxPoseWeights;
206 Вызывает MaxPoseWeights.Reset()
207 Вызывает MaxPoseWeights.AddZeroed(NumPoses)
209 Объявляет — const FBoneContainer& BoneContainer = BasePose.GetBoneContainer();
212 Объявляет — FBoneMaskBlendScratchArea::FBoneMaskPoseCS& SourcePoseCS = ScratchArea.SourcePoseCS;
213 Объявляет — TArray<FBoneMaskBlendScratchArea::FBoneMaskPoseCS>& TargetPosesCS = ScratchArea.TargetPosesCS;
214 Объявляет — FBoneMaskBlendScratchArea::FBoneMaskPoseCS& BlendPoseCS = ScratchArea.BlendPoseCS;
218 Записывает в OutPose значение BasePose
222 Объявляет — const int32 NumBlendPoses = BlendPoses.Num();
223 Вызывает TargetPosesCS.SetNum(NumBlendPoses, EAllowShrinking::No)
224 Цикл — for (int32 PoseIndex = 0; PoseIndex < NumBlendPoses; ++PoseIndex)
227   Вызывает TargetPosesCS[PoseIndex].InitPose(BlendPoses[PoseIndex], bRootSpace)
231 Перебор — for (const UE::Anim::BoneMask::FBodyPartData& BodyPart : BodyPartsData)
233   Объявляет — const int32 BodyPartIndex = BodyPart.PartIndex;
234   Если (FAnimWeight::IsRelevant(BodyPart.LocalSpaceWeight))
237     Перебор — for(const UE::Anim::BoneMask::FPerBoneData& BoneData : BodyPart.PerBoneData)
239       Объявляет — const FCompactPoseBoneIndex BoneIndex = BoneData.BoneIndex;
241       Если (ensureMsgf(BasePose.IsValidIndex(BoneIndex), TEXT("BoneMask. Bone Index '%d' is not a valid index in BasePose ('%d' bones)"), BoneIndex.GetInt(), BasePose.GetNumBones()))
244         Объявляет — const int32 PoseIndex = BodyPart.SourcePoseIndex;
245         Объявляет — const FCompactPoseBoneIndex ParentIndex = BoneContainer.GetParentBoneIndex(BoneIndex);
247         Объявляет — const float BlendWeight = BoneData.Weight * BodyPart.LocalSpaceWeight;
248         Записывает в MaxPoseWeights[PoseIndex] значение FMath::Max(MaxPoseWeights[PoseIndex], BlendWeight)
250         Объявляет — const FTransform& BaseAtom = BasePose[BoneIndex];
251         Объявляет — const FTransform& TargetAtom = BlendPoses[PoseIndex][BoneIndex];
252         Объявляет — FTransform BlendAtom;
254         Если (!FAnimWeight::IsRelevant(BlendWeight))
256           Записывает в BlendAtom значение BaseAtom
258         Иначе
258           Если (FAnimWeight::IsFullWeight(BlendWeight))
260             Записывает в BlendAtom значение TargetAtom
262           Иначе
264             Записывает в BlendAtom значение BaseAtom
265             Вызывает BlendAtom.BlendWith(TargetAtom, BlendWeight)
268         Записывает в OutPose[BoneIndex] значение BlendAtom
270         Записывает в BasePose[BoneIndex] значение BlendAtom
275   Если (FAnimWeight::IsRelevant(BodyPart.MeshSpaceWeight))
279     Вызывает SourcePoseCS.InitPose(BasePose, bRootSpace)
280     Вызывает BlendPoseCS.InitPose(BasePose, bRootSpace)
284     Перебор — for(const UE::Anim::BoneMask::FPerBoneData& BoneData : BodyPart.PerBoneData)
286       Объявляет — const FCompactPoseBoneIndex BoneIndex = BoneData.BoneIndex;
288       Если (ensureMsgf(BasePose.IsValidIndex(BoneIndex), TEXT("BoneMask Mesh Space Blend. Bone Index '%d' is not a valid index in BasePose ('%d' bones)"), BoneIndex.GetInt(), BasePose.GetNumBones()))
291         Объявляет — const int32 PoseIndex = BodyPart.SourcePoseIndex;
292         Вызывает check(BlendPoses.IsValidIndex(PoseIndex))
293         Объявляет — const FCompactPoseBoneIndex ParentIndex = BoneContainer.GetParentBoneIndex(BoneIndex);
295         Объявляет — const float BlendWeight = BoneData.Weight * BodyPart.MeshSpaceWeight;
296         Записывает в MaxPoseWeights[PoseIndex] значение FMath::Max(MaxPoseWeights[PoseIndex], BlendWeight)
298         Объявляет — const FTransform& BaseAtom = BasePose[BoneIndex];
299         Объявляет — const FTransform& TargetAtom = BlendPoses[PoseIndex][BoneIndex];
300         Объявляет — FTransform BlendAtom;
302         Если (!FAnimWeight::IsRelevant(BlendWeight))
304           Записывает в BlendAtom значение BaseAtom
305           Вызывает BlendPoseCS.SetBoneRotationCS(BoneIndex, SourcePoseCS.SafeGetBoneRotationCS(BoneIndex, BasePose))
307         Иначе
307           Если (FAnimWeight::IsFullWeight(BlendWeight))
309             Записывает в BlendAtom значение TargetAtom
310             Вызывает BlendPoseCS.SetBoneRotationCS(BoneIndex, TargetPosesCS[PoseIndex].SafeGetBoneRotationCS(BoneIndex, BlendPoses[PoseIndex]))
312           Иначе
314             Записывает в BlendAtom значение BaseAtom
315             Вызывает BlendAtom.BlendWith(TargetAtom, BlendWeight)
318             Объявляет — const FQuat BlendedRotation = FQuat::FastLerp(SourcePoseCS.SafeGetBoneRotationCS(BoneIndex, BasePose), TargetPosesCS[PoseIndex].SafeGetBoneRotationCS(BoneIndex, BlendPoses[PoseIndex]), BlendWeight);
319             Вызывает BlendPoseCS.SetBoneRotationCS(BoneIndex, BlendedRotation.GetNormalized())
322         Если (ParentIndex != INDEX_NONE)
325           Объявляет — FQuat LocalBlendQuat = BlendPoseCS.SafeGetBoneRotationCS(ParentIndex, BasePose).Inverse() * BlendPoseCS.UnsafeGetBoneRotationCS(BoneIndex);
326           Вызывает LocalBlendQuat.Normalize()
327           Вызывает BlendAtom.SetRotation(LocalBlendQuat)
330         Записывает в OutPose[BoneIndex] значение BlendAtom
335     Перебор — for(const FCompactPoseBoneIndex& BoneIndex : BodyPart.ChildIndices)
337       Объявляет — const FTransform& BaseAtom = BasePose[BoneIndex];
338       Объявляет — const FCompactPoseBoneIndex ParentIndex = BoneContainer.GetParentBoneIndex(BoneIndex);
339       Объявляет — FTransform BlendAtom;
341       Записывает в BlendAtom значение BaseAtom
342       Вызывает BlendPoseCS.SetBoneRotationCS(BoneIndex, SourcePoseCS.SafeGetBoneRotationCS(BoneIndex, BasePose))
344       Если (ParentIndex != INDEX_NONE)
347         Объявляет — FQuat LocalBlendQuat = BlendPoseCS.SafeGetBoneRotationCS(ParentIndex, BasePose).Inverse() * BlendPoseCS.UnsafeGetBoneRotationCS(BoneIndex);
348         Вызывает LocalBlendQuat.Normalize()
349         Вызывает BlendAtom.SetRotation(LocalBlendQuat)
352       Записывает в OutPose[BoneIndex] значение BlendAtom
357     Записывает в BasePose значение OutPose
367 Объявляет — TArray<const FBlendedCurve*>& SourceCurves = ScratchArea.SourceCurves;
368 Объявляет — TArray<float>& SourceWeights = ScratchArea.SourceWeights;
370 Вызывает SourceCurves.Reset()
371 Вызывает SourceCurves.SetNumUninitialized(NumPoses + 1)
372 Вызывает SourceWeights.Reset()
373 Вызывает SourceWeights.SetNumUninitialized(NumPoses + 1)
375 Записывает в SourceCurves[0] значение &BaseCurve
376 Записывает в SourceWeights[0] значение 1.f
378 Цикл — for (int32 Idx = 0; Idx < NumPoses; ++Idx)
380   Записывает в SourceCurves[Idx + 1] значение &BlendedCurves[Idx]
381   Записывает в SourceWeights[Idx + 1] значение MaxPoseWeights[Idx]
387 Если (SourceCurves.Num() > 0)
389   Объявляет — ECurveBlendOption::Type BlendOption = CurveBlendOption;
390   Если (BlendOption == ECurveBlendOption::Type::BlendByWeight)
392     Вызывает BlendCurves(SourceCurves, SourceWeights, OutCurve)
394   Иначе
394     Если (BlendOption == ECurveBlendOption::Type::NormalizeByWeight)
396       Объявляет — float SumOfWeight = 0.f;
397       Перебор — for (const auto& Weight : SourceWeights)
399         Обновляет SumOfWeight операцией += с Weight
402       Если (FAnimWeight::IsRelevant(SumOfWeight))
404         Объявляет — TArray<float> NormalizeSourceWeights;
405         Вызывает NormalizeSourceWeights.AddUninitialized(SourceWeights.Num())
406         Цикл — for (int32 Idx = 0; Idx < SourceWeights.Num(); ++Idx)
408           Записывает в NormalizeSourceWeights[Idx] значение SourceWeights[Idx] / SumOfWeight
411         Вызывает BlendCurves(SourceCurves, NormalizeSourceWeights, OutCurve)
413       Иначе
415         Вызывает BlendCurves(SourceCurves, SourceWeights, OutCurve)
418     Иначе
418       Если (BlendOption == ECurveBlendOption::Type::UseMaxValue)
420         Вызывает OutCurve.Override(*SourceCurves[0], SourceWeights[0])
422         Цикл — for (int32 CurveIndex = 1; CurveIndex < SourceCurves.Num(); ++CurveIndex)
424           Вызывает OutCurve.UseMaxValue(*SourceCurves[CurveIndex])
427       Иначе
427         Если (BlendOption == ECurveBlendOption::Type::UseMinValue)
429           Вызывает OutCurve.Override(*SourceCurves[0], SourceWeights[0])
431           Цикл — for (int32 CurveIndex = 1; CurveIndex < SourceCurves.Num(); ++CurveIndex)
433             Вызывает OutCurve.UseMinValue(*SourceCurves[CurveIndex])
436         Иначе
436           Если (BlendOption == ECurveBlendOption::Type::UseBasePose)
438             Вызывает OutCurve.Override(*SourceCurves[0], SourceWeights[0])
440           Иначе
440             Если (BlendOption == ECurveBlendOption::Type::DoNotOverride)
442               Вызывает OutCurve.Override(*SourceCurves[0], SourceWeights[0])
444               Цикл — for (int32 CurveIndex = 1; CurveIndex < SourceCurves.Num(); ++CurveIndex)
446                 Вызывает OutCurve.CombinePreserved(*SourceCurves[CurveIndex])
449             Иначе
451               Вызывает OutCurve.Override(*SourceCurves[0], SourceWeights[0])
453               Цикл — for (int32 CurveIndex = 1; CurveIndex < SourceCurves.Num(); ++CurveIndex)
455                 Вызывает OutCurve.Combine(*SourceCurves[CurveIndex])
464 Вызывает OutAttributes.MoveFrom(BaseAttributes)
```

<a id="sym-211469"></a>

## FAnimNode_BoneMask::Initialize_AnyThread

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 471 · function

```
void FAnimNode_BoneMask::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 471–489

```
473 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
474 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
476 Объявляет — const int NumPoses = BlendPoses.Num();
477 Вызывает checkSlow(BlendWeights.Num() == NumPoses)
480 Вызывает BasePose.Initialize(Context)
482 Если (NumPoses > 0)
484   Цикл — for (int32 ChildIndex = 0; ChildIndex < NumPoses; ++ChildIndex)
486     Вызывает BlendPoses[ChildIndex].Initialize(Context)
```

<a id="sym-211470"></a>

## FAnimNode_BoneMask::UpdateCachedBoneData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 491 · function

```
void FAnimNode_BoneMask::UpdateCachedBoneData(const FBoneContainer & RequiredBones,const USkeleton * Skeleton)
```

AST · строки 491–653

```
493 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_BoneMask_UpdateCachedBoneData)
495 Объявляет — bool bForceRebuild = false;
496 Ветка препроцессора — #if WITH_EDITOR
497   Записывает в bForceRebuild значение UE::Anim::BoneMask::CVarBoneMaskWeightsForceRebuild.GetValueOnAnyThread() > 0
500 Если (BoneMaskDefinitionDataAsset == nullptr || Skeleton == nullptr)
502   Завершает вызов без значения
507 Если (bForceRebuild || (RequiredBones.GetSerialNumber() != RequiredBonesSerialNumber))
511 Объявляет — const FBoneMaskDefinition& BoneMaskDefinition = BoneMaskDefinitionDataAsset->GetBoneMaskDefinition();
513 Если (bUpdateSkeletonDataOnDemand)
515   Если (((UE::Anim::BoneMask::bUpdateCacheDataWhenBoneContainerChanges == true) && (RequiredBones.GetSerialNumber() != RequiredBonesSerialNumber)) || ((UE::Anim::BoneMask::bUpdateCacheDataWhenBoneContainerChanges == false) && (CachedSkeleton.Get() != Skeleton)))
518     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_BoneMask_UpdateSkeletonDataOnDemand)
520     Объявляет — auto GetBoneWeightsForBodyPartToFill = [&, this](int32 BodyPartIdx) -> TArray<FBoneMaskPerBoneData>&{ return BodyPartsSkeletonData[BodyPartIdx].SkeletonPoseBoneWeights; };
522     Объявляет — auto GetChildBoneIndicesForBodyPartToFill = [&, this](int32 BodyPartIdx) -> TArray<int32>&{ return BodyPartsSkeletonData[BodyPartIdx].SkeletonPoseChildBoneIndices; };
524     Вызывает BodyPartsSkeletonData.Reset(BoneMaskDefinition.BodyPartDefinitions.Num())
525     Вызывает BodyPartsSkeletonData.AddDefaulted(BoneMaskDefinition.BodyPartDefinitions.Num())
526     Вызывает BoneMaskDefinitionDataAsset->UpdateBoneMaskCachedData(*Skeleton, BoneMaskDefinition, GetBoneWeightsForBodyPartToFill, GetChildBoneIndicesForBodyPartToFill)
528     Записывает в CachedSkeleton значение Skeleton
532 Объявляет — auto GetBoneWeightsForBodyPartConst = [&, this](int32 BodyPartIdx) -> const TArray<FBoneMaskPerBoneData>& { return bUpdateSkeletonDataOnDemand ? BodyPartsSkeletonData[BodyPartIdx].SkeletonPoseBoneWeights : BoneMaskDefinition.BodyPartDefinitions[BodyPartIdx].SkeletonPoseBoneWeights; };
537 Объявляет — auto GetChildBoneIndicesForBodyPartConst = [&, this](int32 BodyPartIdx) -> const TArray<int32>& { return bUpdateSkeletonDataOnDemand ? BodyPartsSkeletonData[BodyPartIdx].SkeletonPoseChildBoneIndices : BoneMaskDefinition.BodyPartDefinitions[BodyPartIdx].SkeletonPoseChildBoneIndices; };
543 Объявляет — const TArray<FBoneIndexType>& RequiredBoneIndices = RequiredBones.GetBoneIndicesArray();
544 Объявляет — const int32 NumRequiredBones = RequiredBoneIndices.Num();
548 Вызывает CurrentBoneBlendWeightsForAttributes.Reset(NumRequiredBones)
549 Вызывает CurrentBoneBlendWeightsForAttributes.AddZeroed(NumRequiredBones)
553 Объявляет — const int32 BodyPartsNum = BoneMaskDefinition.BodyPartDefinitions.Num();
554 Вызывает BodyPartsData.SetNum(BodyPartsNum, EAllowShrinking::No)
555 Цикл — for (int32 BodyPartIndex = 0; BodyPartIndex < BodyPartsNum; ++BodyPartIndex)
557   Объявляет — const TArray<FBoneMaskPerBoneData>& SkeletonPoseBoneWeights = GetBoneWeightsForBodyPartConst(BodyPartIndex);
558   Объявляет — const TArray<int32>& SkeletonPoseChildBoneIndices = GetChildBoneIndicesForBodyPartConst(BodyPartIndex);
560   Объявляет — UE::Anim::BoneMask::FBodyPartData& BodyPart = BodyPartsData[BodyPartIndex];
561   Объявляет — const FBoneMaskBodyPartDefinition& BodyPartDef = BoneMaskDefinition.BodyPartDefinitions[BodyPartIndex];
562   Объявляет — FBoneMaskEntry BoneMaskEntry = BoneMask.BoneMaskMap.FindRef(BodyPartDef.Name, FBoneMaskEntry());
563   Записывает в BodyPart.LocalSpaceWeight значение BoneMaskEntry.LocalSpaceWeight
564   Записывает в BodyPart.MeshSpaceWeight значение BoneMaskEntry.MeshSpaceWeight
566   Объявляет — float PartWeight = FMath::Max(BodyPart.MeshSpaceWeight, BodyPart.LocalSpaceWeight);
567   Если (!FAnimWeight::IsRelevant(PartWeight))
570     Переходит к следующей итерации — continue;
573   Ветка препроцессора — #if WITH_EDITORONLY_DATA
574     Записывает в BodyPart.DebugPartName значение BodyPartDef.Name
581   Объявляет — int32 PoseIndex = 0;
583   Объявляет — const FName BodyPartName = BodyPartDef.Name;
584   Цикл — for (int32 Idx = 0; Idx < BodyParts.Num(); Idx++)
586     Если (BodyParts[Idx].Names.ContainsByPredicate([&BodyPartName](const FName& Item) { return Item == BodyPartName; }))
588       Записывает в PoseIndex значение Idx + 1
589       Выходит из ближайшего цикла или switch — break;
592   Записывает в BodyPart.SourcePoseIndex значение PoseIndex
594   Объявляет — const int32 NumBonesInBodyPart = SkeletonPoseBoneWeights.Num();
595   Записывает в BodyPart.PartIndex значение BodyPartIndex
596   Вызывает BodyPart.PerBoneData.Reset(NumBonesInBodyPart)
597   Перебор — for (const FBoneMaskPerBoneData& BoneData : SkeletonPoseBoneWeights)
599     Объявляет — const FCompactPoseBoneIndex CompactPoseBoneIndex = RequiredBones.GetCompactPoseIndexFromSkeletonPoseIndex(FSkeletonPoseBoneIndex(BoneData.SkeletonPoseBoneIndex));
600     Если (CompactPoseBoneIndex != INDEX_NONE)
602       Вызывает BodyPart.PerBoneData.Add(UE::Anim::BoneMask::FPerBoneData(CompactPoseBoneIndex, BoneData.BlendWeight))
604       Записывает в CurrentBoneBlendWeightsForAttributes[CompactPoseBoneIndex.GetInt()].SourceIndex значение PoseIndex
605       Записывает в CurrentBoneBlendWeightsForAttributes[CompactPoseBoneIndex.GetInt()].BlendWeight значение PartWeight * BoneData.BlendWeight
609   Объявляет — const int32 NumBonesInChildrenOfBodyPart = SkeletonPoseChildBoneIndices.Num();
610   Вызывает BodyPart.ChildIndices.Reset(NumBonesInChildrenOfBodyPart)
611   Перебор — for (const int32 ChildBoneIndex : SkeletonPoseChildBoneIndices)
613     Объявляет — const FCompactPoseBoneIndex CompactPoseBoneIndex = RequiredBones.GetCompactPoseIndexFromSkeletonPoseIndex(FSkeletonPoseBoneIndex(ChildBoneIndex));
614     Если (CompactPoseBoneIndex != INDEX_NONE)
616       Вызывает BodyPart.ChildIndices.Emplace(CompactPoseBoneIndex)
625 Объявляет — int32 OriginalReserve = CurvePoseSourceIndices.Max();
626 Вызывает CurvePoseSourceIndices.Empty()
628 Вызывает Skeleton->ForEachCurveMetaData([this, &RequiredBones](const FName& InCurveName, const FCurveMetaData& InMetaData) { for (const FBoneReference& LinkedBone : InMetaData.LinkedBones) { FCompactPoseBoneIndex CompactPoseIndex = LinkedBone.GetCompactPoseIndex(RequiredBones); if (CompactPoseIndex != INDEX_NONE) { if (CurrentBoneBlendWeightsForAttributes[CompactPoseIndex.GetInt()].BlendWeight > 0.f) { CurvePoseSourceIndices.Add(InCurveName, CurrentBoneBlendWeightsForAttributes[CompactPoseIndex.GetInt()].SourceIndex); break; } } } })
646 Если (CurvePoseSourceIndices.Num() > OriginalReserve)
648   Вызывает CurvePoseSourceIndices.Shrink()
652 Записывает в RequiredBonesSerialNumber значение RequiredBones.GetSerialNumber()
```

<a id="sym-211471"></a>

## FAnimNode_BoneMask::UpdateCachedBoneData::__anon854d8c6b0102

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 520 · function

```
TArray<FBoneMaskPerBoneData> & FAnimNode_BoneMask::UpdateCachedBoneData::__anon854d8c6b0102(int32 BodyPartIdx)
```

Лямбда AST · строки 520–520

```
520 Захват лямбды — [&, this]
520 Возвращает BodyPartsSkeletonData[BodyPartIdx].SkeletonPoseBoneWeights
```

<a id="sym-211472"></a>

## FAnimNode_BoneMask::UpdateCachedBoneData::__anon854d8c6b0202

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 522 · function

```
TArray<int32> & FAnimNode_BoneMask::UpdateCachedBoneData::__anon854d8c6b0202(int32 BodyPartIdx)
```

Лямбда AST · строки 522–522

```
522 Захват лямбды — [&, this]
522 Возвращает BodyPartsSkeletonData[BodyPartIdx].SkeletonPoseChildBoneIndices
```

<a id="sym-211473"></a>

## FAnimNode_BoneMask::UpdateCachedBoneData::__anon854d8c6b0302

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 533 · function

```
const TArray<FBoneMaskPerBoneData> & FAnimNode_BoneMask::UpdateCachedBoneData::__anon854d8c6b0302(int32 BodyPartIdx)
```

Лямбда AST · строки 533–535

```
532 Захват лямбды — [&, this]
534 Возвращает bUpdateSkeletonDataOnDemand ? BodyPartsSkeletonData[BodyPartIdx].SkeletonPoseBoneWeights : BoneMaskDefinition.BodyPartDefinitions[BodyPartIdx].SkeletonPoseBoneWeights
```

<a id="sym-211474"></a>

## FAnimNode_BoneMask::UpdateCachedBoneData::__anon854d8c6b0402

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 538 · function

```
const TArray<int32> & FAnimNode_BoneMask::UpdateCachedBoneData::__anon854d8c6b0402(int32 BodyPartIdx)
```

Лямбда AST · строки 538–540

```
537 Захват лямбды — [&, this]
539 Возвращает bUpdateSkeletonDataOnDemand ? BodyPartsSkeletonData[BodyPartIdx].SkeletonPoseChildBoneIndices : BoneMaskDefinition.BodyPartDefinitions[BodyPartIdx].SkeletonPoseChildBoneIndices
```

<a id="sym-211475"></a>

## FAnimNode_BoneMask::UpdateCachedBoneData::__anon854d8c6b0502

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 586 · function

```
FAnimNode_BoneMask::UpdateCachedBoneData::__anon854d8c6b0502(const FName& Item)
```

Лямбда AST · строки 586–586

```
586 Захват лямбды — [&BodyPartName]
586 Возвращает Item == BodyPartName
```

<a id="sym-211476"></a>

## FAnimNode_BoneMask::UpdateCachedBoneData::__anon854d8c6b0602

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 629 · function

```
FAnimNode_BoneMask::UpdateCachedBoneData::__anon854d8c6b0602(const FName& InCurveName, const FCurveMetaData& InMetaData)
```

Лямбда AST · строки 629–642

```
628 Захват лямбды — [this, &RequiredBones]
630 Перебор — for (const FBoneReference& LinkedBone : InMetaData.LinkedBones)
632   Объявляет — FCompactPoseBoneIndex CompactPoseIndex = LinkedBone.GetCompactPoseIndex(RequiredBones);
633   Если (CompactPoseIndex != INDEX_NONE)
635     Если (CurrentBoneBlendWeightsForAttributes[CompactPoseIndex.GetInt()].BlendWeight > 0.f)
637       Вызывает CurvePoseSourceIndices.Add(InCurveName, CurrentBoneBlendWeightsForAttributes[CompactPoseIndex.GetInt()].SourceIndex)
638       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-211477"></a>

## FAnimNode_BoneMask::CacheBones_AnyThread

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 655 · function

```
void FAnimNode_BoneMask::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 655–675

```
657 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread)
659 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_BoneMask_CacheBones)
661 Вызывает BasePose.CacheBones(Context)
662 Объявляет — int32 NumPoses = BlendPoses.Num();
663 Цикл — for (int32 ChildIndex = 0; ChildIndex < NumPoses; ChildIndex++)
665   Вызывает BlendPoses[ChildIndex].CacheBones(Context)
668 Объявляет — const FBoneContainer& RequiredBones = Context.AnimInstanceProxy->GetRequiredBones();
669 Если (RequiredBones.GetSerialNumber() != RequiredBonesSerialNumber)
673   Вызывает UpdateCachedBoneData(Context.AnimInstanceProxy->GetRequiredBones(), Context.AnimInstanceProxy->GetSkeleton())
```

<a id="sym-211478"></a>

## FAnimNode_BoneMask::Update_AnyThread

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 677 · function

```
void FAnimNode_BoneMask::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 677–724

```
679 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
681 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_BoneMask_Update)
683 Записывает в bHasRelevantPoses значение false
684 Объявляет — int32 RootMotionBlendPose = -1;
685 Объявляет — float RootMotionWeight = 0.f;
687 Если (IsLODEnabled(Context.AnimInstanceProxy))
689   Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
691   Если (BoneMaskDefinitionDataAsset)
693     Цикл — for (int32 ChildIndex = 0; ChildIndex < BlendPoses.Num(); ++ChildIndex)
695       Объявляет — const float ChildWeight = BlendWeights[ChildIndex];
696       Если (FAnimWeight::IsRelevant(ChildWeight))
698         Если (bHasRelevantPoses == false)
700           Вызывает UpdateCachedBoneData(Context.AnimInstanceProxy->GetRequiredBones(), Context.AnimInstanceProxy->GetSkeleton())
702           Записывает в bHasRelevantPoses значение true
706         Вызывает BlendPoses[ChildIndex].Update(Context.FractionalWeightAndRootMotion(ChildWeight, 0.0f))
713 Объявляет — const float BaseRootMotionWeight = 1.f - RootMotionWeight;
714 Если (BaseRootMotionWeight < ZERO_ANIMWEIGHT_THRESH)
716   Вызывает BasePose.Update(Context.FractionalWeightAndRootMotion(1.f, BaseRootMotionWeight))
718 Иначе
720   Вызывает BasePose.Update(Context)
723 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Num Poses"), BlendPoses.Num())
```

<a id="sym-211479"></a>

## FAnimNode_BoneMask::Evaluate_AnyThread

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 726 · function

```
void FAnimNode_BoneMask::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 726–802

```
728 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
729 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_BoneMask_Evaluate)
731 Объявляет — using namespace UE::Anim;
733 Объявляет — const int NumPoses = BlendPoses.Num();
734 Если ((NumPoses == 0) || !bHasRelevantPoses || (BodyPartsData.Num() == 0) || (BoneMaskDefinitionDataAsset == nullptr))
736   Вызывает BasePose.Evaluate(Output)
738 Иначе
740   Объявляет — FPoseContext BasePoseContext(Output);
743   Вызывает BasePose.Evaluate(BasePoseContext)
745   Объявляет — TArrayView<FCompactPose> TargetBlendPoses((FCompactPose*)FMemory_Alloca(NumPoses * sizeof(FCompactPose)), NumPoses);
746   Объявляет — TArrayView<FBlendedCurve> TargetBlendCurves((FBlendedCurve*)FMemory_Alloca(NumPoses * sizeof(FBlendedCurve)), NumPoses);
747   Объявляет — TArrayView<FStackAttributeContainer> TargetBlendAttributes((FStackAttributeContainer*)FMemory_Alloca(NumPoses * sizeof(FStackAttributeContainer)), NumPoses);
749   Цикл — for (int32 ChildIndex = 0; ChildIndex < NumPoses; ++ChildIndex)
752     Операция — new (&TargetBlendPoses[ChildIndex]) FCompactPose
753     Операция — new (&TargetBlendCurves[ChildIndex]) FBlendedCurve
754     Операция — new (&TargetBlendAttributes[ChildIndex]) FStackAttributeContainer
756     Если (FAnimWeight::IsRelevant(BlendWeights[ChildIndex]))
758       Объявляет — FPoseContext CurrentPoseContext(Output);
759       Вызывает BlendPoses[ChildIndex].Evaluate(CurrentPoseContext)
761       Вызывает TargetBlendPoses[ChildIndex].MoveBonesFrom(CurrentPoseContext.Pose)
762       Вызывает TargetBlendCurves[ChildIndex].MoveFrom(CurrentPoseContext.Curve)
763       Вызывает TargetBlendAttributes[ChildIndex].MoveFrom(CurrentPoseContext.CustomAttributes)
765     Иначе
767       Вызывает TargetBlendPoses[ChildIndex].ResetToRefPose(BasePoseContext.Pose.GetBoneContainer())
768       Вызывает TargetBlendCurves[ChildIndex].InitFrom(Output.Curve)
773   Вызывает FNamedValueArrayUtils::RemoveByPredicate(BasePoseContext.Curve, CurvePoseSourceIndices, [](const UE::Anim::FCurveElement& InOutBasePoseElement, const UE::Anim::FCurveElementIndexed& InSourceIndexElement) { // if source index is set, remove base pose curve value return (InSourceIndexElement.Index != INDEX_NONE); })
781   Цикл — for (int32 ChildIndex = 0; ChildIndex < NumPoses; ++ChildIndex)
783     Вызывает FNamedValueArrayUtils::RemoveByPredicate(TargetBlendCurves[ChildIndex], CurvePoseSourceIndices, [ChildIndex](const UE::Anim::FCurveElement& InOutBasePoseElement, const UE::Anim::FCurveElementIndexed& InSourceIndexElement) { // if not source, remove it return (InSourceIndexElement.Index != INDEX_NONE) && (InSourceIndexElement.Index != ChildIndex); })
791   Объявляет — FAnimationPoseData AnimationPoseData(Output);
792   Вызывает BoneMaskBlend(BasePoseContext.Pose, TargetBlendPoses, BasePoseContext.Curve, TargetBlendCurves, BasePoseContext.CustomAttributes, TargetBlendAttributes, AnimationPoseData, CurrentBoneBlendWeightsForAttributes, BodyPartsData, CurveBlendOption, bProcessMeshSpaceAsRootSpace)
795   Цикл — for (int32 ChildIndex = 0; ChildIndex < NumPoses; ++ChildIndex)
797     Вызывает TargetBlendPoses[ChildIndex].~FCompactPose()
798     Вызывает TargetBlendCurves[ChildIndex].~FBlendedCurve()
799     Вызывает TargetBlendAttributes[ChildIndex].~FStackAttributeContainer()
```

<a id="sym-211480"></a>

## FAnimNode_BoneMask::Evaluate_AnyThread::__anon854d8c6b0702

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 775 · function

```
FAnimNode_BoneMask::Evaluate_AnyThread::__anon854d8c6b0702(const UE::Anim::FCurveElement& InOutBasePoseElement, const UE::Anim::FCurveElementIndexed& InSourceIndexElement)
```

Лямбда AST · строки 775–778

```
774 Захват лямбды — []
777 Возвращает (InSourceIndexElement.Index != INDEX_NONE)
```

<a id="sym-211481"></a>

## FAnimNode_BoneMask::Evaluate_AnyThread::__anon854d8c6b0802

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 785 · function

```
FAnimNode_BoneMask::Evaluate_AnyThread::__anon854d8c6b0802(const UE::Anim::FCurveElement& InOutBasePoseElement, const UE::Anim::FCurveElementIndexed& InSourceIndexElement)
```

Лямбда AST · строки 785–788

```
784 Захват лямбды — [ChildIndex]
787 Возвращает (InSourceIndexElement.Index != INDEX_NONE) && (InSourceIndexElement.Index != ChildIndex)
```

<a id="sym-211482"></a>

## FAnimNode_BoneMask::GatherDebugData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/AnimNode_BoneMask.cpp, строка 805 · function

```
void FAnimNode_BoneMask::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 805–820

```
807 Фрагмент с неоднозначным синтаксисом — DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData) const
808 Объявляет — int NumPoses = BlendPoses.Num();
810 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
811 Обновляет DebugLine операцией += с FString::Printf(TEXT("(Num Poses: %i)"), NumPoses)
812 Вызывает DebugData.AddDebugItem(DebugLine)
814 Вызывает BasePose.GatherDebugData(DebugData.BranchFlow(1.f))
816 Цикл — for (int32 ChildIndex = 0; ChildIndex < NumPoses; ++ChildIndex)
818   Вызывает BlendPoses[ChildIndex].GatherDebugData(DebugData.BranchFlow(BlendWeights[ChildIndex]))
```

<a id="sym-211483"></a>

## FAnimNode_CopyBoneAdvanced::FAnimNode_CopyBoneAdvanced

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneAdvanced.cpp, строка 15 · function

```
FAnimNode_CopyBoneAdvanced::FAnimNode_CopyBoneAdvanced()
```

AST · строки 15–23

```
16 Инициализирует — : TranslationWeight(FVector::One()) , RotationWeight(1.0f) , ScaleWeight(1.0f) , ControlSpace(BCS_ComponentSpace) , bTranslationInCustomBoneSpace(true) , bPropagateToChildren(true)
22 Пустое тело функции.
```

<a id="sym-211484"></a>

## FAnimNode_CopyBoneAdvanced::GatherDebugData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneAdvanced.cpp, строка 25 · function

```
void FAnimNode_CopyBoneAdvanced::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 25–36

```
27 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
28 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
30 Обновляет DebugLine операцией += с "("
31 Вызывает AddDebugNodeData(DebugLine)
32 Обновляет DebugLine операцией += с FString::Printf(TEXT(" Src: %s Dst: %s)"), *SourceBone.BoneName.ToString(), *TargetBone.BoneName.ToString())
33 Вызывает DebugData.AddDebugItem(DebugLine)
35 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-211485"></a>

## FAnimNode_CopyBoneAdvanced::EvaluateSkeletalControl_AnyThread

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneAdvanced.cpp, строка 38 · function

```
void FAnimNode_CopyBoneAdvanced::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST с фрагментами · строки 38–148

```
40 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(EvaluateSkeletalControl_AnyThread)
41 Вызывает SCOPE_CYCLE_COUNTER(STAT_CopyBoneAdvanced_Eval)
42 Вызывает check(OutBoneTransforms.Num() == 0)
45 Объявляет — const bool bCopyTranslation = !TranslationWeight.IsNearlyZero();
46 Объявляет — const bool bCopyRotation = !FMath::IsNearlyZero(RotationWeight);
47 Объявляет — const bool bCopyScale = !FMath::IsNearlyZero(ScaleWeight);
48 Если (!bCopyTranslation && !bCopyRotation && !bCopyScale)
50   Завершает вызов без значения
54 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
55 Объявляет — FCompactPoseBoneIndex SourceBoneIndex = SourceBone.GetCompactPoseIndex(BoneContainer);
56 Объявляет — FCompactPoseBoneIndex TargetBoneIndex = TargetBone.GetCompactPoseIndex(BoneContainer);
58 Объявляет — FTransform SourceBoneTM = Output.Pose.GetComponentSpaceTransform(SourceBoneIndex);
59 Объявляет — FTransform TargetBoneTM = Output.Pose.GetComponentSpaceTransform(TargetBoneIndex);
62 Объявляет — FMatrix TranslationWeightMatrix(FVector::ForwardVector, FVector::RightVector, FVector::UpVector, FVector::Zero());
63 Если (bTranslationInCustomBoneSpace)
65   Объявляет — FTransform TranslationBoneSpaceTM;
66   Если (TranslationSpaceBone.BoneIndex == INDEX_NONE)
69     Записывает в TranslationBoneSpaceTM значение TargetBoneTM
71   Иначе
73     Объявляет — FCompactPoseBoneIndex TranslationBoneIndex = TranslationSpaceBone.GetCompactPoseIndex(BoneContainer);
74     Записывает в TranslationBoneSpaceTM значение Output.Pose.GetComponentSpaceTransform(TranslationBoneIndex)
77   Вызывает FAnimationRuntime::ConvertCSTransformToBoneSpace(Output.AnimInstanceProxy->GetComponentTransform(), Output.Pose, TranslationBoneSpaceTM, SourceBoneIndex, ControlSpace)
80   Объявляет — const FQuat BoneSpaceQuat = TranslationBoneSpaceTM.GetRotation();
81   Записывает в TranslationWeightMatrix значение BoneSpaceQuat.ToMatrix()
84 Если (ControlSpace != BCS_ComponentSpace)
87   Вызывает FAnimationRuntime::ConvertCSTransformToBoneSpace(Output.AnimInstanceProxy->GetComponentTransform(), Output.Pose, SourceBoneTM, SourceBoneIndex, ControlSpace)
88   Вызывает FAnimationRuntime::ConvertCSTransformToBoneSpace(Output.AnimInstanceProxy->GetComponentTransform(), Output.Pose, TargetBoneTM, TargetBoneIndex, ControlSpace)
92 Если (bCopyTranslation)
95   Объявляет — const FVector DeltaTranslation = SourceBoneTM.GetTranslation() - TargetBoneTM.GetTranslation();
97   Объявляет — FVector Forward, Right, Up;
98   Вызывает TranslationWeightMatrix.GetScaledAxes(Forward, Right, Up)
101   Объявляет — FVector WeightedDelta = TranslationWeight.X * Forward * Forward.Dot(DeltaTranslation);
102   Обновляет WeightedDelta операцией += с TranslationWeight.Y * Right * Right.Dot(DeltaTranslation)
103   Обновляет WeightedDelta операцией += с TranslationWeight.Z * Up * Up.Dot(DeltaTranslation)
105   Вызывает TargetBoneTM.AddToTranslation(WeightedDelta)
108 Если (bCopyRotation)
111   Вызывает TargetBoneTM.SetRotation(FQuat::Slerp(TargetBoneTM.GetRotation(), SourceBoneTM.GetRotation(), RotationWeight))
114 Если (bCopyScale)
117   Объявляет — const FVector DeltaScale = SourceBoneTM.GetScale3D() - TargetBoneTM.GetScale3D();
118   Вызывает TargetBoneTM.SetScale3D(TargetBoneTM.GetScale3D() + DeltaScale * ScaleWeight)
121 Если (ControlSpace != BCS_ComponentSpace)
124   Вызывает FAnimationRuntime::ConvertBoneSpaceTransformToCS(Output.AnimInstanceProxy->GetComponentTransform(), Output.Pose, TargetBoneTM, TargetBoneIndex, ControlSpace)
128 Если (bPropagateToChildren)
131   Вызывает OutBoneTransforms.Add(FBoneTransform(TargetBoneIndex, TargetBoneTM))
133 Иначе
136   Перебор — for (const FCompactPoseBoneIndex& ChildCompactIdx : ChildBoneIndices)
139     Вызывает Output.Pose.GetComponentSpaceTransform(ChildCompactIdx)
143   Вызывает Output.Pose.SetComponentSpaceTransform(TargetBoneIndex, TargetBoneTM)
146 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Source Bone"), SourceBone.BoneName)
147 Вызывает TRACE_ANIM_NODE_VALUE(Output, TEXT("Target Bone"), TargetBone.BoneName)
```

<a id="sym-211486"></a>

## FAnimNode_CopyBoneAdvanced::IsValidToEvaluate

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneAdvanced.cpp, строка 150 · function

```
bool FAnimNode_CopyBoneAdvanced::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 150–161

```
152 Если ((TranslationSpaceBone.BoneIndex != INDEX_NONE) && bTranslationInCustomBoneSpace)
154   Если (TranslationSpaceBone.IsValidToEvaluate(RequiredBones) == false)
156     Возвращает false
160 Возвращает (TargetBone.IsValidToEvaluate(RequiredBones) && (TargetBone==SourceBone || SourceBone.IsValidToEvaluate(RequiredBones)))
```

<a id="sym-211487"></a>

## FAnimNode_CopyBoneAdvanced::InitializeBoneReferences

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneAdvanced.cpp, строка 163 · function

```
void FAnimNode_CopyBoneAdvanced::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 163–190

```
165 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(InitializeBoneReferences)
166 Вызывает SourceBone.Initialize(RequiredBones)
167 Вызывает TargetBone.Initialize(RequiredBones)
168 Вызывает TranslationSpaceBone.Initialize(RequiredBones)
170 Если ((bPropagateToChildren == false) && TargetBone.IsValidToEvaluate(RequiredBones))
174   Объявляет — const FMeshPoseBoneIndex TargetBoneMeshPoseIdx = TargetBone.GetMeshPoseIndex(RequiredBones);
175   Объявляет — TArray<int32> ChildBoneIndicesAsInt;
176   Вызывает RequiredBones.GetReferenceSkeleton().GetDirectChildBones(TargetBoneMeshPoseIdx.GetInt(), ChildBoneIndicesAsInt)
177   Вызывает ChildBoneIndices.Reserve(ChildBoneIndicesAsInt.Num())
178   Перебор — for (const int32 ChildIdx : ChildBoneIndicesAsInt)
180     Объявляет — const FMeshPoseBoneIndex MeshPoseBoneIdx = FMeshPoseBoneIndex(ChildIdx);
181     Объявляет — const FSkeletonPoseBoneIndex SkeletonPoseBoneIndex = RequiredBones.GetSkeletonPoseIndexFromMeshPoseIndex(MeshPoseBoneIdx);
182     Объявляет — const FCompactPoseBoneIndex CompactIndex = RequiredBones.GetCompactPoseIndexFromSkeletonPoseIndex(SkeletonPoseBoneIndex);
184     Если (CompactIndex != INDEX_NONE)
186       Вызывает ChildBoneIndices.Add(CompactIndex)
```

<a id="sym-211488"></a>

## UE::Anim::CopyBoneMotion::IsDebugEnabled

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 28 · function

```
bool UE::Anim::CopyBoneMotion::IsDebugEnabled()
```

AST · строки 28–35

```
30 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
31   Возвращает CVarDebug.GetValueOnAnyThread() > 0
32   Ветка препроцессора — #else
33     Возвращает false
```

<a id="sym-211489"></a>

## UE::Anim::CopyBoneMotion::ShouldShowCopiedMotion

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 37 · function

```
bool UE::Anim::CopyBoneMotion::ShouldShowCopiedMotion()
```

AST · строки 37–45

```
39 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
40   Возвращает CVarDebug.GetValueOnAnyThread() == 2 || CVarDebug.GetValueOnAnyThread() == 4
42   Ветка препроцессора — #else
43     Возвращает false
```

<a id="sym-211490"></a>

## UE::Anim::CopyBoneMotion::ShouldDrawMotionHistory

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 47 · function

```
bool UE::Anim::CopyBoneMotion::ShouldDrawMotionHistory()
```

AST · строки 47–55

```
49 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
50   Возвращает CVarDebug.GetValueOnAnyThread() == 3 || CVarDebug.GetValueOnAnyThread() == 4
52   Ветка препроцессора — #else
53     Возвращает false
```

<a id="sym-211491"></a>

## UE::Anim::CopyBoneMotion::ReOrientDeltaQuat

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 57 · function

```
FQuat UE::Anim::CopyBoneMotion::ReOrientDeltaQuat(const FQuat DeltaQuat,const FQuat NewOrientation)
```

AST · строки 57–69

```
59 Объявляет — FVector DeltaAxis;
60 Объявляет — float DeltaAngle;
61 Вызывает DeltaQuat.ToAxisAndAngle(DeltaAxis, DeltaAngle)
63 Объявляет — FVector ReOrientedAxis = NewOrientation.RotateVector(DeltaAxis);
65 Объявляет — FQuat ReOrientedQuat(ReOrientedAxis, DeltaAngle);
66 Вызывает ReOrientedQuat.Normalize()
68 Возвращает ReOrientedQuat
```

<a id="sym-211492"></a>

## UE::Anim::CopyBoneMotion::GetPoseHistoryCollectorNodeFromTag

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 71 · function

```
const bool UE::Anim::CopyBoneMotion::GetPoseHistoryCollectorNodeFromTag(const FName Tag,const UAnimInstance * AnimInstance,const FAnimNode_PoseSearchHistoryCollector_Base * & OutNode)
```

AST · строки 71–86

```
73 Если (IAnimClassInterface* AnimBlueprintClass = IAnimClassInterface::GetFromClass(AnimInstance->GetClass()))
75   Если (const FAnimSubsystem_Tag* TagSubsystem = AnimBlueprintClass->FindSubsystem<FAnimSubsystem_Tag>())
77     Записывает в OutNode значение TagSubsystem->FindNodeByTag<const FAnimNode_PoseSearchHistoryCollector_Base>(Tag, AnimInstance)
78     Если (OutNode)
80       Возвращает true
85 Возвращает false
```

<a id="sym-211493"></a>

## UE::Anim::CopyBoneMotion::GetAxisVector

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 88 · function

```
FVector UE::Anim::CopyBoneMotion::GetAxisVector(const EAxis::Type InAxis)
```

AST · строки 88–97

```
90 Выбор ветви — switch (InAxis)
92   Ветка EAxis::X
92     Возвращает FVector::ForwardVector
93   Ветка EAxis::Y
93     Возвращает FVector::RightVector
94   Ветка default
95   Ветка EAxis::Z
95     Возвращает FVector::UpVector
96 Операция — ;
```

<a id="sym-211494"></a>

## UE::Anim::CopyBoneMotion::GetSignedAngleAroundAxis

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 98 · function

```
float UE::Anim::CopyBoneMotion::GetSignedAngleAroundAxis(const FQuat & Rotation,const FVector & TwistAxis)
```

AST · строки 98–111

```
100 Объявляет — FQuat Swing, Twist;
102 Вызывает Rotation.ToSwingTwist(TwistAxis, Swing, Twist)
103 Если (FVector::DotProduct(Twist.GetRotationAxis(), TwistAxis) > 0)
105   Возвращает -Twist.GetAngle()
107 Иначе
109   Возвращает Twist.GetAngle()
```

<a id="sym-211495"></a>

## UE::Anim::CopyBoneMotion::GetTransformDelta

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 113 · function

```
FTransform UE::Anim::CopyBoneMotion::GetTransformDelta(const FTransform & InFrom,const FTransform & InTo)
```

AST · строки 113–120

```
116 Объявляет — FVector TranslationDelta = InTo.GetTranslation() - InFrom.GetTranslation();
117 Объявляет — FQuat RotationDelta = InTo.GetRotation() * InFrom.GetRotation().Inverse();
118 Вызывает RotationDelta.Normalize()
119 Возвращает FTransform(RotationDelta, TranslationDelta, FVector(1.f,1.f,1.f))
```

<a id="sym-211496"></a>

## UE::Anim::CopyBoneMotion::RemoveRootRotation

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 122 · function

```
void UE::Anim::CopyBoneMotion::RemoveRootRotation(FTransform & InOutTransform,const FQuat & RootRotInv)
```

AST · строки 122–126

```
124 Вызывает InOutTransform.SetRotation(RootRotInv * InOutTransform.GetRotation())
125 Вызывает InOutTransform.SetTranslation(RootRotInv.RotateVector(InOutTransform.GetTranslation()))
```

<a id="sym-211497"></a>

## FAnimNode_CopyBoneMotion::FAnimNode_CopyBoneMotion

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 129 · function

```
FAnimNode_CopyBoneMotion::FAnimNode_CopyBoneMotion()
```

AST · строки 129–131

```
130 Пустое тело функции.
```

<a id="sym-211498"></a>

## FAnimNode_CopyBoneMotion::GatherDebugData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 133 · function

```
void FAnimNode_CopyBoneMotion::GatherDebugData(FNodeDebugData & DebugData)
```

AST · строки 133–142

```
135 Вызывает Super::GatherDebugData(DebugData)
137 Если (bUseBasePose)
139   Вызывает BasePose.GatherDebugData(DebugData)
140   Вызывает BasePoseReference.GatherDebugData(DebugData)
```

<a id="sym-211499"></a>

## FAnimNode_CopyBoneMotion::Initialize_AnyThread

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 144 · function

```
void FAnimNode_CopyBoneMotion::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 144–153

```
146 Вызывает Super::Initialize_AnyThread(Context)
148 Если (bUseBasePose)
150   Вызывает BasePose.Initialize(Context)
151   Вызывает BasePoseReference.Initialize(Context)
```

<a id="sym-211500"></a>

## FAnimNode_CopyBoneMotion::UpdateInternal

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 155 · function

```
void FAnimNode_CopyBoneMotion::UpdateInternal(const FAnimationUpdateContext & Context)
```

AST · строки 155–165

```
157 Вызывает Super::UpdateInternal(Context)
160 Если (!bIsFirstUpdate && UpdateCounter.HasEverBeenUpdated() && !UpdateCounter.WasSynchronizedCounter(Context.AnimInstanceProxy->GetUpdateCounter()))
162   Вызывает Reset()
164 Вызывает UpdateCounter.SynchronizeWith(Context.AnimInstanceProxy->GetUpdateCounter())
```

<a id="sym-211501"></a>

## FAnimNode_CopyBoneMotion::EvaluateSkeletalControl_AnyThread

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 167 · function

```
void FAnimNode_CopyBoneMotion::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST · строки 167–449

```
169 Вызывает SCOPE_CYCLE_COUNTER(STAT_CopyMotion_Eval)
170 Вызывает check(OutBoneTransforms.Num() == 0)
171 Вызывает Super::EvaluateSkeletalControl_AnyThread(Output, OutBoneTransforms)
173 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
174 Объявляет — FTransformNoScale TransformOffset;
175 Объявляет — EBoneControlSpace TransformOffsetSpace = EBoneControlSpace::BCS_ComponentSpace;
177 Если (bUseBasePose)
179   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_CopyMotion_CopyTransforms)
181   Объявляет — FComponentSpacePoseContext BaseData(Output);
183   Вызывает BasePose.EvaluateComponentSpace(BaseData)
186   Объявляет — FComponentSpacePoseContext ReferencePoseData(Output);
188   Вызывает BasePoseReference.EvaluateComponentSpace(ReferencePoseData)
191   Объявляет — const FCompactPoseBoneIndex CompactPoseSourceBoneIdx = SourceBone.GetCompactPoseIndex(BoneContainer);
193   Объявляет — FTransform SourceToTransform;
194   Объявляет — const FAnimNode_PoseSearchHistoryCollector_Base* PoseHistoryNode = nullptr;
195   Объявляет — const UE::PoseSearch::FPoseHistory* PoseHistory = nullptr;
197   Если (bUseBasePose && (Delay > 0.0f))
199     Если (UE::Anim::CopyBoneMotion::GetPoseHistoryCollectorNodeFromTag(PoseHistoryTag, CastChecked<const UAnimInstance>(Output.GetAnimInstanceObject()), PoseHistoryNode))
201       Записывает в PoseHistory значение PoseHistoryNode->GetPoseHistoryPtr()
206   Объявляет — const USkeleton* Skeleton = BoneContainer.GetSkeletalMeshAsset()->GetSkeleton();
207   Объявляет — auto GetBasePoseTransformWithHistory = [this, PoseHistory, Skeleton, &BaseData, &BoneContainer, &Output](FCompactPoseBoneIndex CompactBoneIdx, FTransform & OutTransform) { if (PoseHistory) { const FSkeletonPoseBoneIndex SkeletonBoneIdx = BoneContainer.GetSkeletonPoseIndexFromCompactPoseIndex(CompactBoneIdx); if (PoseHistory->GetTransformAtTime(-Delay, OutTransform, Skeleton, SkeletonBoneIdx.GetInt())) { return; } LogRequestError(Output, SkeletonBoneIdx); } // If no pose history is found, use current frame instead OutTransform = BaseData.Pose.GetComponentSpaceTransform(CompactBoneIdx); };
222   Вызывает GetBasePoseTransformWithHistory(CompactPoseSourceBoneIdx, SourceToTransform)
223   Объявляет — FTransform SourceFromTransform = ReferencePoseData.Pose.GetComponentSpaceTransform(CompactPoseSourceBoneIdx);
225   Если (CopySpace.IsValidToEvaluate(BoneContainer))
227     Объявляет — const FCompactPoseBoneIndex CompactPoseReferenceBoneIdx = CopySpace.GetCompactPoseIndex(BoneContainer);
229     Объявляет — FTransform BoneSpaceToTransform;
230     Вызывает GetBasePoseTransformWithHistory(CompactPoseReferenceBoneIdx, BoneSpaceToTransform)
232     Объявляет — FTransform BoneSpaceFromPoseTransform = ReferencePoseData.Pose.GetComponentSpaceTransform(CompactPoseReferenceBoneIdx);
235     Если (bUseRootSpace)
237       Объявляет — const FCompactPoseBoneIndex RootBoneIdx = FCompactPoseBoneIndex(0);
239       Объявляет — FTransform RootToTransform;
240       Вызывает GetBasePoseTransformWithHistory(RootBoneIdx, RootToTransform)
241       Объявляет — FQuat RootToRot = RootToTransform.GetRotation();
242       Если (!RootToRot.IsIdentity(SMALL_NUMBER))
244         Объявляет — const FQuat RootToRotInv = RootToRot.Inverse();
245         Вызывает UE::Anim::CopyBoneMotion::RemoveRootRotation(SourceToTransform, RootToRotInv)
246         Вызывает UE::Anim::CopyBoneMotion::RemoveRootRotation(BoneSpaceToTransform, RootToRotInv)
249       Объявляет — FQuat RootFromRot = ReferencePoseData.Pose.GetComponentSpaceTransform(RootBoneIdx).GetRotation();
250       Если (!RootFromRot.IsIdentity(SMALL_NUMBER))
252         Объявляет — const FQuat RootFromRotInv = RootFromRot.Inverse();
253         Вызывает UE::Anim::CopyBoneMotion::RemoveRootRotation(SourceFromTransform, RootFromRotInv)
254         Вызывает UE::Anim::CopyBoneMotion::RemoveRootRotation(BoneSpaceFromPoseTransform, RootFromRotInv)
259     Вызывает UpdateCopySpace(SourceToTransform, SourceFromTransform, BoneSpaceToTransform, BoneSpaceFromPoseTransform, TransformOffset)
262   Иначе
265     Если (bUseRootSpace)
267       Объявляет — const FCompactPoseBoneIndex RootBoneIdx = FCompactPoseBoneIndex(0);
268       Объявляет — FTransform RootToTransform;
269       Вызывает GetBasePoseTransformWithHistory(RootBoneIdx, RootToTransform)
270       Объявляет — FQuat RootToRot = RootToTransform.GetRotation();
272       Если (!RootToRot.IsIdentity(SMALL_NUMBER))
274         Вызывает UE::Anim::CopyBoneMotion::RemoveRootRotation(SourceToTransform, RootToRot.Inverse())
277       Объявляет — FQuat RootFromRot = ReferencePoseData.Pose.GetComponentSpaceTransform(RootBoneIdx).GetRotation();
278       Если (!RootFromRot.IsIdentity(SMALL_NUMBER))
280         Вызывает UE::Anim::CopyBoneMotion::RemoveRootRotation(SourceFromTransform, RootFromRot.Inverse())
285     Записывает в TransformOffset значение UE::Anim::CopyBoneMotion::GetTransformDelta(SourceFromTransform, SourceToTransform)
288   Если (UE::Anim::CopyBoneMotion::ShouldShowCopiedMotion())
291     Записывает в Output значение ReferencePoseData
294 Иначе
298   Записывает в TransformOffset.Location.X значение Output.Curve.Get(TranslationX_CurveName)
299   Записывает в TransformOffset.Location.Y значение Output.Curve.Get(TranslationY_CurveName)
300   Записывает в TransformOffset.Location.Z значение Output.Curve.Get(TranslationZ_CurveName)
302   Записывает в RotationOffset.Pitch значение Output.Curve.Get(RotationPitch_CurveName)
303   Записывает в RotationOffset.Yaw значение Output.Curve.Get(RotationYaw_CurveName)
304   Записывает в RotationOffset.Roll значение Output.Curve.Get(RotationRoll_CurveName)
307 Если (HasTargetCurve())
310   Объявляет — const float CurrentTargetCurveValue = Output.Curve.Get(TargetCurveName);
311   Объявляет — const float TargetCurveMotionDelta = GetTargetCurveValue(TransformOffset, TargetCurveComponent);
312   Вызывает Output.Curve.Set(TargetCurveName, CurrentTargetCurveValue + TargetCurveMotionDelta * TargetCurveScale)
315 Если (!HasTargetBone(BoneContainer))
318   Завершает вызов без значения
322 Если (TranslationRemapCurve)
324   Объявляет — TArray<FRichCurveEditInfoConst, TInlineAllocator<16>> Curves;
325   Вызывает TranslationRemapCurve->GetCurves(Curves)
326   Записывает в TransformOffset.Location.X значение Curves[0].CurveToEdit->Eval(TransformOffset.Location.X)
327   Записывает в TransformOffset.Location.Y значение Curves[1].CurveToEdit->Eval(TransformOffset.Location.Y)
328   Записывает в TransformOffset.Location.Z значение Curves[2].CurveToEdit->Eval(TransformOffset.Location.Z)
330 Обновляет TransformOffset.Location операцией *= с TranslationScale
334 Объявляет — float Angle;
335 Объявляет — FVector Axis;
336 Вызывает TransformOffset.Rotation.ToAxisAndAngle(Axis, Angle)
337 Если (RotationRemapCurve)
339   Записывает в Angle значение RotationRemapCurve->GetFloatValue(Angle)
341 Записывает в TransformOffset.Rotation значение FQuat(Axis, Angle * RotationScale)
344 Объявляет — const FCompactPoseBoneIndex CompactPoseBoneToModify = BoneToModify.GetCompactPoseIndex(BoneContainer);
345 Объявляет — const FTransform InitialBoneToModifyTM = Output.Pose.GetComponentSpaceTransform(CompactPoseBoneToModify);
346 Объявляет — FTransform NewBoneTM = InitialBoneToModifyTM;
348 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
349   Объявляет — const FTransform& ComponentTransform = Output.AnimInstanceProxy->GetComponentTransform();
350   Объявляет — const FTransform OriginalBoneWS = NewBoneTM * ComponentTransform;
351   Записывает в ApplySpaceDebugTransform значение FTransform::Identity
354 Записывает в TransformOffset.Location значение TranslationOffset.RotateVector(TransformOffset.Location)
355 Записывает в TransformOffset.Rotation значение UE::Anim::CopyBoneMotion::ReOrientDeltaQuat(TransformOffset.Rotation, FQuat(RotationOffset))
357 Вызывает UpdateApplySpace(Output, BoneContainer, CompactPoseBoneToModify, TransformOffset, NewBoneTM)
359 Объявляет — const float DeltaSeconds = Output.AnimInstanceProxy->GetDeltaSeconds();
360 Если (bDeltaSmoothing)
362   Объявляет — FTransform AdditiveTransform = NewBoneTM;
364   Вызывает FAnimationRuntime::ConvertTransformToAdditive(AdditiveTransform, InitialBoneToModifyTM)
366   Если (bIsFirstUpdate || (TranslationSmoothingTime <= 0.0f && RotationSmoothingTime <= 0.0f))
368     Записывает в SpringState.CurrentTransform значение AdditiveTransform
369     Записывает в SpringState.Velocity значение FVector::ZeroVector
370     Записывает в SpringState.AngularVelocity значение FVector::ZeroVector
372   Иначе
375     Вызывает SpringMath::CriticalSpringDamper(SpringState.CurrentTransform.Location, SpringState.Velocity, AdditiveTransform.GetTranslation(), TranslationSmoothingTime, DeltaSeconds)
376     Вызывает SpringMath::CriticalSpringDamperQuat(SpringState.CurrentTransform.Rotation, SpringState.AngularVelocity, AdditiveTransform.GetRotation(), RotationSmoothingTime, DeltaSeconds)
379     Записывает в NewBoneTM значение InitialBoneToModifyTM
381     Объявляет — const ScalarRegister AdditiveWeight(1.f);
382     Вызывает NewBoneTM.Accumulate(SpringState.CurrentTransform, AdditiveWeight)
385 Иначе
387   Если (bIsFirstUpdate || (TranslationSmoothingTime <= 0.0f && RotationSmoothingTime <= 0.0f))
389     Записывает в SpringState.CurrentTransform значение NewBoneTM
390     Записывает в SpringState.Velocity значение FVector::ZeroVector
391     Записывает в SpringState.AngularVelocity значение FVector::ZeroVector
393   Иначе
396     Вызывает SpringMath::CriticalSpringDamper(SpringState.CurrentTransform.Location, SpringState.Velocity, NewBoneTM.GetTranslation(), TranslationSmoothingTime, DeltaSeconds)
397     Вызывает SpringMath::CriticalSpringDamperQuat(SpringState.CurrentTransform.Rotation, SpringState.AngularVelocity, NewBoneTM.GetRotation(), RotationSmoothingTime, DeltaSeconds)
398     Вызывает NewBoneTM.SetTranslation(SpringState.CurrentTransform.Location)
399     Вызывает NewBoneTM.SetRotation(SpringState.CurrentTransform.Rotation)
403 Если (UE::Anim::CopyBoneMotion::IsDebugEnabled())
405   Ветка препроцессора — #if ENABLE_ANIM_DEBUG
406     Объявляет — const FQuat& DebugApplySpaceOrientation = (ApplySpace.IsValidToEvaluate(BoneContainer)) ? OriginalBoneWS.GetRotation() : ApplySpaceDebugTransform.GetRotation() * ComponentTransform.GetRotation();
407     Объявляет — const FTransform TargetBoneTransformWS = NewBoneTM * ComponentTransform;
409     Вызывает Output.AnimInstanceProxy->AnimDrawDebugCoordinateSystem(OriginalBoneWS.GetLocation(), DebugApplySpaceOrientation.Rotator(), 15.0f, false, -1.0f, 2.0f, SDPG_Foreground)
411     Вызывает Output.AnimInstanceProxy->AnimDrawDebugLine(OriginalBoneWS.GetLocation(), TargetBoneTransformWS.GetLocation(), FColor::Yellow, false, -1.0f, 1.0f, SDPG_Foreground)
413     Объявляет — float Angle;
414     Объявляет — FVector Axis;
415     Вызывает TransformOffset.Rotation.ToAxisAndAngle(Axis, Angle)
417     Вызывает Output.AnimInstanceProxy->AnimDrawDebugLine(TargetBoneTransformWS.GetLocation(), TargetBoneTransformWS.GetLocation() + DebugApplySpaceOrientation.RotateVector(Axis) * 10.0f, FColor::Yellow, false, -1.0f, 1.0f, SDPG_Foreground)
418     Вызывает Output.AnimInstanceProxy->AnimDrawDebugCoordinateSystem(TargetBoneTransformWS.GetLocation(), DebugApplySpaceOrientation.Rotator(), 10.0f, false, -1.0f, 1.0f, SDPG_Foreground)
420     Объявляет — const bool bShouldDrawMotionHistory = UE::Anim::CopyBoneMotion::ShouldDrawMotionHistory();
421     Объявляет — const FVector LocDebug = TargetBoneTransformWS.GetLocation();
422     Объявляет — const FVector RotDebug = LocDebug + DebugApplySpaceOrientation.RotateVector(Axis) * 2.0f;
424     Если (bShouldDrawMotionHistory)
427       Если ((bIsDrawHistoryEnabled == bShouldDrawMotionHistory) && !bIsFirstUpdate)
431         Вызывает Output.AnimInstanceProxy->AnimDrawDebugLine(LocDebug, RotDebug, FColor::Cyan, false, 2.0f, 0.05f, SDPG_World)
432         Вызывает Output.AnimInstanceProxy->AnimDrawDebugLine(LastRotDebug, LastLocDebug, FColor::Cyan, false, 2.0f, 0.05f, SDPG_World)
433         Вызывает Output.AnimInstanceProxy->AnimDrawDebugLine(LastLocDebug, RotDebug, FColor::Cyan, false, 2.0f, 0.05f, SDPG_World)
434         Вызывает Output.AnimInstanceProxy->AnimDrawDebugLine(LastRotDebug, RotDebug, FColor::Cyan, false, 2.0f, 0.05f, SDPG_World)
437         Вызывает Output.AnimInstanceProxy->AnimDrawDebugLine(LocDebug, LastLocDebug, FColor::Yellow, false, 2.0f, 0.2f, SDPG_World)
440     Записывает в LastRotDebug значение RotDebug
441     Записывает в LastLocDebug значение LocDebug
443     Записывает в bIsDrawHistoryEnabled значение bShouldDrawMotionHistory
447 Вызывает OutBoneTransforms.Add( FBoneTransform(BoneToModify.GetCompactPoseIndex(BoneContainer), NewBoneTM) )
448 Записывает в bIsFirstUpdate значение false
```

<a id="sym-211502"></a>

## FAnimNode_CopyBoneMotion::EvaluateSkeletalControl_AnyThread::__anone9302e7a0102

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 208 · function

```
FAnimNode_CopyBoneMotion::EvaluateSkeletalControl_AnyThread::__anone9302e7a0102(FCompactPoseBoneIndex CompactBoneIdx, FTransform & OutTransform)
```

Лямбда AST · строки 208–220

```
207 Захват лямбды — [this, PoseHistory, Skeleton, &BaseData, &BoneContainer, &Output]
209 Если (PoseHistory)
211   Объявляет — const FSkeletonPoseBoneIndex SkeletonBoneIdx = BoneContainer.GetSkeletonPoseIndexFromCompactPoseIndex(CompactBoneIdx);
212   Если (PoseHistory->GetTransformAtTime(-Delay, OutTransform, Skeleton, SkeletonBoneIdx.GetInt()))
214     Завершает вызов без значения
216   Вызывает LogRequestError(Output, SkeletonBoneIdx)
219 Записывает в OutTransform значение BaseData.Pose.GetComponentSpaceTransform(CompactBoneIdx)
```

<a id="sym-211503"></a>

## FAnimNode_CopyBoneMotion::CacheBones_AnyThread

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 451 · function

```
void FAnimNode_CopyBoneMotion::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST · строки 451–460

```
453 Вызывает Super::CacheBones_AnyThread(Context)
455 Если (bUseBasePose)
457   Вызывает BasePose.CacheBones(Context)
458   Вызывает BasePoseReference.CacheBones(Context)
```

<a id="sym-211504"></a>

## FAnimNode_CopyBoneMotion::UpdateComponentPose_AnyThread

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 462 · function

```
void FAnimNode_CopyBoneMotion::UpdateComponentPose_AnyThread(const FAnimationUpdateContext & Context)
```

AST · строки 462–471

```
464 Вызывает Super::UpdateComponentPose_AnyThread(Context)
466 Если (bUseBasePose)
468   Вызывает BasePose.Update(Context)
469   Вызывает BasePoseReference.Update(Context)
```

<a id="sym-211505"></a>

## FAnimNode_CopyBoneMotion::IsValidToEvaluate

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 473 · function

```
bool FAnimNode_CopyBoneMotion::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 473–504

```
475 Если ( UE::Anim::CopyBoneMotion::CVarEnable.GetValueOnAnyThread() == 0)
477   Возвращает false
480 Если (!HasTargetBone(RequiredBones) && !HasTargetCurve())
482   Возвращает false
485 Если ((ApplySpace.BoneIndex != INDEX_NONE) && (ApplySpace.IsValidToEvaluate(RequiredBones) == false))
487   Возвращает false
490 Если (bUseBasePose)
492   Если (SourceBone.IsValidToEvaluate(RequiredBones) == false)
494     Возвращает false
497   Если ((CopySpace.BoneIndex != INDEX_NONE) && (CopySpace.IsValidToEvaluate(RequiredBones) == false))
499     Возвращает false
503 Возвращает true
```

<a id="sym-211506"></a>

## FAnimNode_CopyBoneMotion::InitializeBoneReferences

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 506 · function

```
void FAnimNode_CopyBoneMotion::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST · строки 506–514

```
508 Вызывает Super::InitializeBoneReferences(RequiredBones)
510 Вызывает BoneToModify.Initialize(RequiredBones)
511 Вызывает SourceBone.Initialize(RequiredBones)
512 Вызывает CopySpace.Initialize(RequiredBones)
513 Вызывает ApplySpace.Initialize(RequiredBones)
```

<a id="sym-211507"></a>

## FAnimNode_CopyBoneMotion::GetTargetCurveValue

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 516 · function

```
float FAnimNode_CopyBoneMotion::GetTargetCurveValue(const FTransformNoScale & InTransformDelta,ECopyBoneMotion_Component MotionComponent)
```

AST · строки 516–528

```
518 Если (MotionComponent == ECopyBoneMotion_Component::RotationAngle)
520   Объявляет — const FVector TwistAxis = UE::Anim::CopyBoneMotion::GetAxisVector(TargetCurveRotationAxis);
521   Объявляет — const float SignedAngle = UE::Anim::CopyBoneMotion::GetSignedAngleAroundAxis(InTransformDelta.Rotation, TwistAxis);
522   Возвращает FMath::RadiansToDegrees(SignedAngle)
524 Иначе
526   Возвращает InTransformDelta.Location[static_cast<int32>(MotionComponent)]
```

<a id="sym-211508"></a>

## FAnimNode_CopyBoneMotion::HasTargetBone

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 530 · function

```
bool FAnimNode_CopyBoneMotion::HasTargetBone(const FBoneContainer & BoneContainer) const
```

Возвращает результат BoneToModify.IsValidToEvaluate с аргументами BoneContainer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–533

```
532 Возвращает BoneToModify.IsValidToEvaluate(BoneContainer)
```

<a id="sym-211509"></a>

## FAnimNode_CopyBoneMotion::HasTargetCurve

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 535 · function

```
bool FAnimNode_CopyBoneMotion::HasTargetCurve() const
```

Результат определяет оператор != для левого операнда TargetCurveName и правого операнда NAME_None.

AST · строки 535–538

```
537 Возвращает TargetCurveName != NAME_None
```

<a id="sym-211510"></a>

## FAnimNode_CopyBoneMotion::Reset

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 540 · function

```
void FAnimNode_CopyBoneMotion::Reset()
```

Выполняет присваивание bIsFirstUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 540–543

```
542 Записывает в bIsFirstUpdate значение true
```

<a id="sym-211511"></a>

## FAnimNode_CopyBoneMotion::UpdateApplySpace

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 545 · function

```
void FAnimNode_CopyBoneMotion::UpdateApplySpace(FComponentSpacePoseContext & Output,const FBoneContainer & BoneContainer,FCompactPoseBoneIndex CompactPoseBoneToModify,FTransformNoScale & InOutTransformOffset,FTransform & InOutNewBoneTM)
```

AST · строки 545–598

```
547 Если ((InOutTransformOffset.Rotation.Rotator().IsNearlyZero() == false) || (InOutTransformOffset.Location.IsNearlyZero() == false))
550   Объявляет — const bool bUseApplySpace = ApplySpace.IsValidToEvaluate(BoneContainer);
552   Если (bUseApplySpace)
554     Объявляет — const FCompactPoseBoneIndex CompactPoseApplySpaceIdx = ApplySpace.GetCompactPoseIndex(BoneContainer);
556     Объявляет — const FTransform ApplySpaceBoneTransform = Output.Pose.GetComponentSpaceTransform(CompactPoseApplySpaceIdx);
557     Ветка препроцессора — #if ENABLE_ANIM_DEBUG
558       Записывает в ApplySpaceDebugTransform значение ApplySpaceBoneTransform
561     Объявляет — const FTransform ApplySpaceRefPose = FAnimationRuntime::GetComponentSpaceRefPose(CompactPoseApplySpaceIdx, BoneContainer);
562     Объявляет — FTransform DeltaApplySpace = UE::Anim::CopyBoneMotion::GetTransformDelta(ApplySpaceRefPose, ApplySpaceBoneTransform);
564     Вызывает DeltaApplySpace.SetTranslation(FVector::ZeroVector)
567     Записывает в InOutNewBoneTM значение InOutNewBoneTM * DeltaApplySpace.Inverse()
569     Вызывает InOutNewBoneTM.SetRotation(InOutTransformOffset.Rotation * InOutNewBoneTM.GetRotation())
570     Вызывает InOutNewBoneTM.AddToTranslation(InOutTransformOffset.Location)
571     Если (RotationPivot.IsNearlyZero() == false)
575       Объявляет — const FVector PivotDelta = InOutTransformOffset.Rotation.RotateVector(RotationPivot) - RotationPivot;
576       Вызывает InOutNewBoneTM.AddToTranslation(PivotDelta)
580     Записывает в InOutNewBoneTM значение InOutNewBoneTM * DeltaApplySpace
584   Иначе
587     Вызывает InOutNewBoneTM.SetRotation(InOutTransformOffset.Rotation * InOutNewBoneTM.GetRotation())
588     Вызывает InOutNewBoneTM.AddToTranslation(InOutTransformOffset.Location)
589     Если (RotationPivot.IsNearlyZero() == false)
593       Объявляет — const FVector PivotDelta = InOutTransformOffset.Rotation.RotateVector(RotationPivot) - RotationPivot;
594       Вызывает InOutNewBoneTM.AddToTranslation(PivotDelta)
```

<a id="sym-211512"></a>

## FAnimNode_CopyBoneMotion::UpdateCopySpace

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 600 · function

```
void FAnimNode_CopyBoneMotion::UpdateCopySpace(const FTransform & SourceToTransform,const FTransform & SourceFromTransform,const FTransform & BoneSpaceToTransform,const FTransform & BoneSpaceFromPoseTransform,FTransformNoScale & OutTransformOffset)
```

AST · строки 600–606

```
603 Объявляет — FTransform DeltaCopySpace = UE::Anim::CopyBoneMotion::GetTransformDelta(BoneSpaceFromPoseTransform, BoneSpaceToTransform);
604 Объявляет — FTransform DeltaSourceBone = UE::Anim::CopyBoneMotion::GetTransformDelta(SourceFromTransform, SourceToTransform);
605 Записывает в OutTransformOffset значение UE::Anim::CopyBoneMotion::GetTransformDelta(DeltaCopySpace, DeltaSourceBone)
```

<a id="sym-211513"></a>

## FAnimNode_CopyBoneMotion::LogRequestError

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneControllers/AnimNode_CopyBoneMotion.cpp, строка 608 · function

```
void FAnimNode_CopyBoneMotion::LogRequestError(const FComponentSpacePoseContext & Context,const FSkeletonPoseBoneIndex BoneIdx)
```

AST · строки 608–627

```
610 Ветка препроцессора — #if WITH_EDITORONLY_DATA
611   Объявляет — const int32 NodePropertyIndex = Context.GetCurrentNodeId();
613   Объявляет — const FBoneContainer& BoneContainer = Context.Pose.GetPose().GetBoneContainer();
614   Объявляет — const USkeleton* Skeleton = BoneContainer.GetSkeletalMeshAsset()->GetSkeleton();
616   Объявляет — FName BoneName = Skeleton->GetReferenceSkeleton().GetBoneName(BoneIdx.GetInt());
618   Объявляет — UAnimBlueprint* AnimBlueprint = Context.AnimInstanceProxy->GetAnimBlueprint();
619   Объявляет — UAnimBlueprintGeneratedClass* AnimClass = AnimBlueprint ? AnimBlueprint->GetAnimBlueprintGeneratedClass() : nullptr;
620   Объявляет — const UObject* RequesterNode = AnimClass ? AnimClass->GetVisualNodeFromNodePropertyIndex(NodePropertyIndex) : nullptr;
622   Вызывает Context.LogMessage(FTokenizedMessage::Create(EMessageSeverity::Error) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("CopyBoneMotionPoseHistoryError", "PoseHistory lookup failed for bone {0} (delay: {1}). Verify bone is tracked and delay does not exceed time horizon. Source Node: "), FText::FromName(BoneName), Delay))) ->AddToken(FUObjectToken::Create(RequesterNode)))
```

<a id="sym-211514"></a>

## UBoneMaskDefinitionDataAsset::ConditionallyUpdateBoneMaskCachedData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneMaskTypes.cpp, строка 16 · function

```
void UBoneMaskDefinitionDataAsset::ConditionallyUpdateBoneMaskCachedData() const
```

AST · строки 16–24

```
18 Если (!Skeleton || !NeedsBoneMaskUpdate(*Skeleton))
20   Завершает вызов без значения
23 Вызывает UpdateBoneMaskCachedData_Internal()
```

<a id="sym-211515"></a>

## UBoneMaskDefinitionDataAsset::UpdateBoneMaskCachedData_Internal

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneMaskTypes.cpp, строка 26 · function

```
void UBoneMaskDefinitionDataAsset::UpdateBoneMaskCachedData_Internal() const
```

AST · строки 26–39

```
28 Если (Skeleton)
30   Объявляет — auto GetBoneWeightsForBodyPartToFill = [this](int32 BodyPartIdx) -> TArray<FBoneMaskPerBoneData>& { return BoneMaskDefinition.BodyPartDefinitions[BodyPartIdx].SkeletonPoseBoneWeights; };
32   Объявляет — auto GetChildBoneIndicesForBodyPartToFill = [this](int32 BodyPartIdx) -> TArray<int32>& { return BoneMaskDefinition.BodyPartDefinitions[BodyPartIdx].SkeletonPoseChildBoneIndices; };
34   Вызывает UpdateBoneMaskCachedData(*Skeleton, BoneMaskDefinition, GetBoneWeightsForBodyPartToFill, GetChildBoneIndicesForBodyPartToFill)
36   Записывает в SkeletonGuid значение Skeleton->GetGuid()
37   Записывает в VirtualBoneGuid значение Skeleton->GetVirtualBoneGuid()
```

<a id="sym-211516"></a>

## UBoneMaskDefinitionDataAsset::UpdateBoneMaskCachedData_Internal::__anondcfc82360102

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneMaskTypes.cpp, строка 30 · function

```
TArray<FBoneMaskPerBoneData> & UBoneMaskDefinitionDataAsset::UpdateBoneMaskCachedData_Internal::__anondcfc82360102(int32 BodyPartIdx)
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — [this]
30 Возвращает BoneMaskDefinition.BodyPartDefinitions[BodyPartIdx].SkeletonPoseBoneWeights
```

<a id="sym-211517"></a>

## UBoneMaskDefinitionDataAsset::UpdateBoneMaskCachedData_Internal::__anondcfc82360202

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneMaskTypes.cpp, строка 32 · function

```
TArray<int32> & UBoneMaskDefinitionDataAsset::UpdateBoneMaskCachedData_Internal::__anondcfc82360202(int32 BodyPartIdx)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — [this]
32 Возвращает BoneMaskDefinition.BodyPartDefinitions[BodyPartIdx].SkeletonPoseChildBoneIndices
```

<a id="sym-211518"></a>

## UBoneMaskDefinitionDataAsset::NeedsBoneMaskUpdate

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneMaskTypes.cpp, строка 42 · function

```
bool UBoneMaskDefinitionDataAsset::NeedsBoneMaskUpdate(const USkeleton & InSkeleton) const
```

AST · строки 42–45

```
44 Возвращает (UE::Anim::BoneMask::CVarBoneMaskDataAssetForceRebuild.GetValueOnAnyThread() > 0) || (InSkeleton.GetGuid() != SkeletonGuid) || (InSkeleton.GetVirtualBoneGuid() != VirtualBoneGuid)
```

<a id="sym-211519"></a>

## UBoneMaskDefinitionDataAsset::UpdateBoneMaskCachedData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneMaskTypes.cpp, строка 48 · function

```
void UBoneMaskDefinitionDataAsset::UpdateBoneMaskCachedData(const USkeleton & Skeleton,const FBoneMaskDefinition & BoneMaskDefinition,FGetBoneWeightsForBodyPartsCallback GetBoneWeightsForBodyPartsCallback,FGetChildBoneIndicesForBodyPartCallback GetChildBoneIndicesForBodyPartCallback)
```

AST · строки 48–141

```
54 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton.GetReferenceSkeleton();
55 Объявляет — const int32 NumBones = RefSkeleton.GetNum();
57 Объявляет — TArray<float> FullSkeletonBoneWeights;
58 Вызывает FullSkeletonBoneWeights.Reserve(NumBones)
59 Цикл — for (int32 BodyPartIdx = 0; BodyPartIdx < BoneMaskDefinition.BodyPartDefinitions.Num(); ++BodyPartIdx)
61   Объявляет — const FBoneMaskBodyPartDefinition& BodyPartDef = BoneMaskDefinition.BodyPartDefinitions[BodyPartIdx];
64   Вызывает FullSkeletonBoneWeights.Reset()
65   Вызывает FullSkeletonBoneWeights.AddZeroed(NumBones)
67   Цикл — for (int32 BranchIndex = 0; BranchIndex < BodyPartDef.BranchFilters.Num(); ++BranchIndex)
69     Объявляет — const FBranchFilter& BranchFilter = BodyPartDef.BranchFilters[BranchIndex];
70     Объявляет — const int32 MaskBoneIndex = RefSkeleton.FindBoneIndex(BranchFilter.BoneName);
72     Если (MaskBoneIndex != INDEX_NONE)
75       Объявляет — const float IncreaseWeightPerDepth = (BranchFilter.BlendDepth != 0) ? (1.f / ((float)BranchFilter.BlendDepth)) : 1.f;
79       Цикл — for (int32 BoneIndex = MaskBoneIndex; BoneIndex < NumBones; ++BoneIndex)
82         Объявляет — const int32 Depth = RefSkeleton.GetDepthBetweenBones(BoneIndex, MaskBoneIndex);
83         Если (Depth != -1)
85           Объявляет — const float BoneWeight = FMath::Clamp<float>((IncreaseWeightPerDepth * (float)(Depth + 1)), 0.f, 1.f);
86           Записывает в FullSkeletonBoneWeights[BoneIndex] значение BoneWeight
93   Объявляет — TArray<FBoneMaskPerBoneData>& SkeletonPoseBoneWeights = GetBoneWeightsForBodyPartsCallback(BodyPartIdx);
94   Вызывает SkeletonPoseBoneWeights.Reset()
95   Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
97     Если (FAnimWeight::IsRelevant(FullSkeletonBoneWeights[BoneIndex]))
99       Объявляет — int32 BoneIndexInArray = SkeletonPoseBoneWeights.IndexOfByPredicate([BoneIndex](const FBoneMaskPerBoneData& BoneData) { return BoneData.SkeletonPoseBoneIndex == BoneIndex; });
100       Если (BoneIndexInArray == INDEX_NONE)
102         Объявляет — FBoneMaskPerBoneData BoneData;
103         Записывает в BoneData.BlendWeight значение FullSkeletonBoneWeights[BoneIndex]
104         Записывает в BoneData.SkeletonPoseBoneIndex значение BoneIndex
105         Вызывает SkeletonPoseBoneWeights.Emplace(BoneData)
111 Цикл — for (int32 BodyPartIdx = 0; BodyPartIdx < BoneMaskDefinition.BodyPartDefinitions.Num(); ++BodyPartIdx)
113   Объявляет — TArray<FBoneMaskPerBoneData>& SkeletonPoseBoneWeights = GetBoneWeightsForBodyPartsCallback(BodyPartIdx);
114   Вызывает Algo::Sort(SkeletonPoseBoneWeights, [](const FBoneMaskPerBoneData& A, const FBoneMaskPerBoneData& B) { // Sort our elements from root to leaf. return A.SkeletonPoseBoneIndex < B.SkeletonPoseBoneIndex; })
121 Цикл — for (int32 BodyPartIdx = 0; BodyPartIdx < BoneMaskDefinition.BodyPartDefinitions.Num(); ++BodyPartIdx)
123   Объявляет — TArray<FBoneMaskPerBoneData>& SkeletonPoseBoneWeights = GetBoneWeightsForBodyPartsCallback(BodyPartIdx);
124   Объявляет — TArray<int32>& SkeletonPoseChildBoneIndices = GetChildBoneIndicesForBodyPartCallback(BodyPartIdx);
125   Вызывает SkeletonPoseChildBoneIndices.Reset()
127   Перебор — for (FBoneMaskPerBoneData& BoneData : SkeletonPoseBoneWeights)
129     Объявляет — TArray<int32> ChildBoneIndicesAsInt;
130     Вызывает RefSkeleton.GetDirectChildBones(BoneData.SkeletonPoseBoneIndex, ChildBoneIndicesAsInt)
131     Перебор — for (const int32 ChildIdx : ChildBoneIndicesAsInt)
133       Если (SkeletonPoseBoneWeights.ContainsByPredicate([ChildIdx](const FBoneMaskPerBoneData& BoneData) { return BoneData.SkeletonPoseBoneIndex == ChildIdx; }) == false)
136         Вызывает SkeletonPoseChildBoneIndices.Add(ChildIdx)
```

<a id="sym-211520"></a>

## UBoneMaskDefinitionDataAsset::UpdateBoneMaskCachedData::__anondcfc82360302

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneMaskTypes.cpp, строка 99 · function

```
UBoneMaskDefinitionDataAsset::UpdateBoneMaskCachedData::__anondcfc82360302(const FBoneMaskPerBoneData& BoneData)
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [BoneIndex]
99 Возвращает BoneData.SkeletonPoseBoneIndex == BoneIndex
```

<a id="sym-211521"></a>

## UBoneMaskDefinitionDataAsset::UpdateBoneMaskCachedData::__anondcfc82360402

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneMaskTypes.cpp, строка 115 · function

```
UBoneMaskDefinitionDataAsset::UpdateBoneMaskCachedData::__anondcfc82360402(const FBoneMaskPerBoneData& A, const FBoneMaskPerBoneData& B)
```

Лямбда AST · строки 115–118

```
114 Захват лямбды — []
117 Возвращает A.SkeletonPoseBoneIndex < B.SkeletonPoseBoneIndex
```

<a id="sym-211522"></a>

## UBoneMaskDefinitionDataAsset::UpdateBoneMaskCachedData::__anondcfc82360502

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneMaskTypes.cpp, строка 133 · function

```
UBoneMaskDefinitionDataAsset::UpdateBoneMaskCachedData::__anondcfc82360502(const FBoneMaskPerBoneData& BoneData)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [ChildIdx]
133 Возвращает BoneData.SkeletonPoseBoneIndex == ChildIdx
```

<a id="sym-211523"></a>

## UBoneMaskDefinitionDataAsset::Serialize

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneMaskTypes.cpp, строка 143 · function

```
void UBoneMaskDefinitionDataAsset::Serialize(FArchive & Ar)
```

AST · строки 143–155

```
145 Ветка препроцессора — #if WITH_EDITORONLY_DATA
146   Если (Ar.IsSaving())
149     Вызывает ConditionallyUpdateBoneMaskCachedData()
154 Вызывает Super::Serialize(Ar)
```

<a id="sym-211524"></a>

## UBoneMaskDefinitionDataAsset::GetBoneMaskDefinition

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneMaskTypes.cpp, строка 157 · function

```
const FBoneMaskDefinition & UBoneMaskDefinitionDataAsset::GetBoneMaskDefinition() const
```

Границы Ctags · строки 157–164

```
159 Ветка препроцессора — #if WITH_EDITORONLY_DATA
160   Вызывает ConditionallyUpdateBoneMaskCachedData()
163 Возвращает BoneMaskDefinition
```

<a id="sym-211525"></a>

## UBoneMaskDefinitionDataAsset::PostEditChangeProperty

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneMaskTypes.cpp, строка 167 · function

```
void UBoneMaskDefinitionDataAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 167–175

```
169 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
174 Вызывает UpdateBoneMaskCachedData_Internal()
```

<a id="sym-211526"></a>

## UBoneMaskDefinitionDataAsset::PostLoad

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Private/BoneMaskTypes.cpp, строка 178 · function

```
void UBoneMaskDefinitionDataAsset::PostLoad()
```

AST · строки 178–185

```
180 Вызывает Super::PostLoad()
182 Ветка препроцессора — #if WITH_EDITORONLY_DATA
183   Вызывает ConditionallyUpdateBoneMaskCachedData()
```

<a id="sym-211527"></a>

## UE::Anim::BoneMask::FPerBoneData::FPerBoneData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/AnimNode_BoneMask.h, строка 21 · function

```
UE::Anim::BoneMask::FPerBoneData::FPerBoneData(const FCompactPoseBoneIndex InBoneIndex,const float InWeight)
```

AST · строки 21–26

```
22 Инициализирует — : BoneIndex(InBoneIndex) , Weight(InWeight)
24 Пустое тело функции.
```

<a id="sym-211528"></a>

## FAnimNode_BoneMask::FAnimNode_BoneMask

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/AnimNode_BoneMask.h, строка 142 · function

```
FAnimNode_BoneMask::FAnimNode_BoneMask()
```

AST · строки 142–148

```
143 Инициализирует — : CurveBlendOption(ECurveBlendOption::Override) , bHasRelevantPoses(false) , LODThreshold(INDEX_NONE) , RequiredBonesSerialNumber(0)
147 Пустое тело функции.
```

<a id="sym-211529"></a>

## FAnimNode_BoneMask::Initialize_AnyThread

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/AnimNode_BoneMask.h, строка 151 · prototype

```
UE_API void FAnimNode_BoneMask::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0212.md#sym-211469)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-211530"></a>

## FAnimNode_BoneMask::CacheBones_AnyThread

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/AnimNode_BoneMask.h, строка 152 · prototype

```
UE_API void FAnimNode_BoneMask::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-0212.md#sym-211477)

<a id="sym-211531"></a>

## FAnimNode_BoneMask::Update_AnyThread

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/AnimNode_BoneMask.h, строка 153 · prototype

```
UE_API void FAnimNode_BoneMask::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0212.md#sym-211478)

<a id="sym-211532"></a>

## FAnimNode_BoneMask::Evaluate_AnyThread

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/AnimNode_BoneMask.h, строка 154 · prototype

```
UE_API void FAnimNode_BoneMask::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0212.md#sym-211479)

<a id="sym-211533"></a>

## FAnimNode_BoneMask::GatherDebugData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/AnimNode_BoneMask.h, строка 155 · prototype

```
UE_API void FAnimNode_BoneMask::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0212.md#sym-211482)

<a id="sym-211534"></a>

## FAnimNode_BoneMask::GetLODThreshold

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/AnimNode_BoneMask.h, строка 156 · function

```
int32 FAnimNode_BoneMask::GetLODThreshold() const
```

AST · строки 156–156

```
156 Возвращает LODThreshold
```

<a id="sym-211535"></a>

## FAnimNode_BoneMask::AddPose

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/AnimNode_BoneMask.h, строка 159 · function

```
void FAnimNode_BoneMask::AddPose()
```

AST · строки 159–169

```
161 Вызывает BlendWeights.Add(1.f)
163 Операция — new (BlendPoses) FPoseLink()
165 Если (BlendPoses.Num() > 1)
167   Вызывает BodyParts.AddDefaulted_GetRef().Names.Add(NAME_None)
```

<a id="sym-211536"></a>

## FAnimNode_BoneMask::RemovePose

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/AnimNode_BoneMask.h, строка 171 · function

```
void FAnimNode_BoneMask::RemovePose(int32 PoseIndex)
```

AST · строки 171–183

```
173 Если (PoseIndex >= 1)
175   Вызывает BlendWeights.RemoveAt(PoseIndex)
176   Вызывает BlendPoses.RemoveAt(PoseIndex)
178   Если (BodyParts.IsValidIndex(PoseIndex - 1))
180     Вызывает BodyParts.RemoveAt(PoseIndex - 1)
```

<a id="sym-211537"></a>

## FAnimNode_BoneMask::InvalidateCachedBoneData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/AnimNode_BoneMask.h, строка 186 · function

```
void FAnimNode_BoneMask::InvalidateCachedBoneData()
```

Выполняет присваивание RequiredBonesSerialNumber из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 186–186

```
186 Записывает в RequiredBonesSerialNumber значение 0
```

<a id="sym-211538"></a>

## FAnimNode_BoneMask::UpdateCachedBoneData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/AnimNode_BoneMask.h, строка 191 · prototype

```
UE_API void FAnimNode_BoneMask::UpdateCachedBoneData(const FBoneContainer & RequiredBones,const USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-0212.md#sym-211470)

Комментарий исходника

```
Update cached data if required
```

<a id="sym-211539"></a>

## FAnimNode_CopyBoneAdvanced::FAnimNode_CopyBoneAdvanced

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneAdvanced.h, строка 56 · prototype

```
UE_API FAnimNode_CopyBoneAdvanced::FAnimNode_CopyBoneAdvanced()
```

[Разбор связанной реализации](symbols-0212.md#sym-211483)

<a id="sym-211540"></a>

## FAnimNode_CopyBoneAdvanced::GatherDebugData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneAdvanced.h, строка 59 · prototype

```
UE_API void FAnimNode_CopyBoneAdvanced::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0212.md#sym-211484)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-211541"></a>

## FAnimNode_CopyBoneAdvanced::EvaluateSkeletalControl_AnyThread

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneAdvanced.h, строка 63 · prototype

```
UE_API void FAnimNode_CopyBoneAdvanced::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-0212.md#sym-211485)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-211542"></a>

## FAnimNode_CopyBoneAdvanced::IsValidToEvaluate

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneAdvanced.h, строка 64 · prototype

```
UE_API bool FAnimNode_CopyBoneAdvanced::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-0212.md#sym-211486)

<a id="sym-211543"></a>

## FAnimNode_CopyBoneAdvanced::InitializeBoneReferences

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneAdvanced.h, строка 69 · prototype

```
UE_API void FAnimNode_CopyBoneAdvanced::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-0212.md#sym-211487)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-211544"></a>

## FAnimNode_CopyBoneMotion::FAnimNode_CopyBoneMotion

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneMotion.h, строка 33 · prototype

```
UE_API FAnimNode_CopyBoneMotion::FAnimNode_CopyBoneMotion()
```

[Разбор связанной реализации](symbols-0212.md#sym-211497)

<a id="sym-211545"></a>

## FAnimNode_CopyBoneMotion::GatherDebugData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneMotion.h, строка 36 · prototype

```
UE_API void FAnimNode_CopyBoneMotion::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0212.md#sym-211498)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-211546"></a>

## FAnimNode_CopyBoneMotion::UpdateInternal

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneMotion.h, строка 37 · prototype

```
UE_API void FAnimNode_CopyBoneMotion::UpdateInternal(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0212.md#sym-211500)

<a id="sym-211547"></a>

## FAnimNode_CopyBoneMotion::Initialize_AnyThread

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneMotion.h, строка 41 · prototype

```
UE_API void FAnimNode_CopyBoneMotion::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0212.md#sym-211499)

Комментарий исходника

```
FAnimNode_SkeletalControlBase interface
```

<a id="sym-211548"></a>

## FAnimNode_CopyBoneMotion::EvaluateSkeletalControl_AnyThread

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneMotion.h, строка 42 · prototype

```
UE_API void FAnimNode_CopyBoneMotion::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-0212.md#sym-211501)

<a id="sym-211549"></a>

## FAnimNode_CopyBoneMotion::UpdateComponentPose_AnyThread

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneMotion.h, строка 43 · prototype

```
UE_API void FAnimNode_CopyBoneMotion::UpdateComponentPose_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0212.md#sym-211504)

<a id="sym-211550"></a>

## FAnimNode_CopyBoneMotion::CacheBones_AnyThread

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneMotion.h, строка 44 · prototype

```
UE_API void FAnimNode_CopyBoneMotion::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-0212.md#sym-211503)

<a id="sym-211551"></a>

## FAnimNode_CopyBoneMotion::IsValidToEvaluate

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneMotion.h, строка 45 · prototype

```
UE_API bool FAnimNode_CopyBoneMotion::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-0212.md#sym-211505)

<a id="sym-211552"></a>

## FAnimNode_CopyBoneMotion::InitializeBoneReferences

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneMotion.h, строка 169 · prototype

```
UE_API void FAnimNode_CopyBoneMotion::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-0212.md#sym-211506)

<a id="sym-211553"></a>

## FAnimNode_CopyBoneMotion::GetTargetCurveValue

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneMotion.h, строка 170 · prototype

```
UE_API float FAnimNode_CopyBoneMotion::GetTargetCurveValue(const FTransformNoScale & InTransformDelta,ECopyBoneMotion_Component MotionComponent)
```

[Разбор связанной реализации](symbols-0212.md#sym-211507)

<a id="sym-211554"></a>

## FAnimNode_CopyBoneMotion::HasTargetBone

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneMotion.h, строка 171 · prototype

```
UE_API bool FAnimNode_CopyBoneMotion::HasTargetBone(const FBoneContainer & BoneContainer) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211508)

<a id="sym-211555"></a>

## FAnimNode_CopyBoneMotion::HasTargetCurve

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneMotion.h, строка 172 · prototype

```
UE_API bool FAnimNode_CopyBoneMotion::HasTargetCurve() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211509)

<a id="sym-211556"></a>

## FAnimNode_CopyBoneMotion::Reset

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneMotion.h, строка 173 · prototype

```
UE_API void FAnimNode_CopyBoneMotion::Reset()
```

[Разбор связанной реализации](symbols-0212.md#sym-211510)

<a id="sym-211557"></a>

## FAnimNode_CopyBoneMotion::UpdateApplySpace

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneMotion.h, строка 185 · prototype

```
void FAnimNode_CopyBoneMotion::UpdateApplySpace(FComponentSpacePoseContext & Output,const FBoneContainer & BoneContainer,FCompactPoseBoneIndex CompactPoseBoneToModify,FTransformNoScale & InOutTransformOffset,FTransform & InOutNewBoneTM)
```

[Разбор связанной реализации](symbols-0212.md#sym-211511)

<a id="sym-211558"></a>

## FAnimNode_CopyBoneMotion::UpdateCopySpace

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneMotion.h, строка 186 · prototype

```
void FAnimNode_CopyBoneMotion::UpdateCopySpace(const FTransform & SourceToTransform,const FTransform & SourceFromTransform,const FTransform & BoneSpaceToTransform,const FTransform & BoneSpaceFromPoseTransform,FTransformNoScale & OutTransformOffset)
```

[Разбор связанной реализации](symbols-0212.md#sym-211512)

<a id="sym-211559"></a>

## FAnimNode_CopyBoneMotion::LogRequestError

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneControllers/AnimNode_CopyBoneMotion.h, строка 197 · prototype

```
void FAnimNode_CopyBoneMotion::LogRequestError(const FComponentSpacePoseContext & Context,const FSkeletonPoseBoneIndex BoneIdx)
```

[Разбор связанной реализации](symbols-0212.md#sym-211513)

<a id="sym-211560"></a>

## FBoneMaskEntry::FBoneMaskEntry

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneMaskTypes.h, строка 54 · prototype

```
FBoneMaskEntry::FBoneMaskEntry()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-211561"></a>

## FBoneMaskEntry::FBoneMaskEntry

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneMaskTypes.h, строка 55 · function

```
FBoneMaskEntry::FBoneMaskEntry(const float InLocalSpaceWeight,const float InMeshSpaceWeight)
```

AST · строки 55–60

```
56 Инициализирует — : LocalSpaceWeight(InLocalSpaceWeight) , MeshSpaceWeight(InMeshSpaceWeight)
58 Пустое тело функции.
```

<a id="sym-211562"></a>

## FBoneMaskDefinition::FindBodyPart

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneMaskTypes.h, строка 82 · function

```
const FBoneMaskBodyPartDefinition * FBoneMaskDefinition::FindBodyPart(const FName & Name) const
```

AST · строки 82–88

```
84 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BoneMask_FindBodyPart)
87 Возвращает BodyPartDefinitions.FindByPredicate([&Name](const FBoneMaskBodyPartDefinition& Item) { return Item.Name == Name; })
```

<a id="sym-211563"></a>

## FBoneMaskDefinition::FindBodyPart::__anon8a4b513f0102

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneMaskTypes.h, строка 87 · function

```
FBoneMaskDefinition::FindBodyPart::__anon8a4b513f0102(const FBoneMaskBodyPartDefinition& Item)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — [&Name]
87 Возвращает Item.Name == Name
```

<a id="sym-211564"></a>

## FBoneMaskDefinition::FindBodyPart

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneMaskTypes.h, строка 90 · function

```
FBoneMaskBodyPartDefinition * FBoneMaskDefinition::FindBodyPart(const FName & Name)
```

AST · строки 90–94

```
92 Объявляет — const FBoneMaskDefinition* ConstThis = this;
93 Возвращает const_cast<FBoneMaskBodyPartDefinition*>(ConstThis->FindBodyPart(Name))
```

<a id="sym-211565"></a>

## FBoneMaskDefinition::AddBodyPartDefinition

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneMaskTypes.h, строка 96 · function

```
void FBoneMaskDefinition::AddBodyPartDefinition(const FName & Name,const TArray<FBranchFilter> & BranchFilters)
```

AST · строки 96–101

```
98 Объявляет — FBoneMaskBodyPartDefinition& NewDef = BodyPartDefinitions.AddDefaulted_GetRef();
99 Записывает в NewDef.Name значение Name
100 Записывает в NewDef.BranchFilters значение BranchFilters
```

<a id="sym-211566"></a>

## UBoneMaskDefinitionDataAsset::ConditionallyUpdateBoneMaskCachedData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneMaskTypes.h, строка 120 · prototype

```
void UBoneMaskDefinitionDataAsset::ConditionallyUpdateBoneMaskCachedData() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211514)

<a id="sym-211567"></a>

## UBoneMaskDefinitionDataAsset::UpdateBoneMaskCachedData_Internal

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneMaskTypes.h, строка 122 · prototype

```
void UBoneMaskDefinitionDataAsset::UpdateBoneMaskCachedData_Internal() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211515)

<a id="sym-211568"></a>

## UBoneMaskDefinitionDataAsset::NeedsBoneMaskUpdate

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneMaskTypes.h, строка 125 · prototype

```
bool UBoneMaskDefinitionDataAsset::NeedsBoneMaskUpdate(const USkeleton & InSkeleton) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211518)

Комментарий исходника

```
Check whether per-bone blend weights are valid according to the skeleton (GUID check)
```

<a id="sym-211569"></a>

## UBoneMaskDefinitionDataAsset::Serialize

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneMaskTypes.h, строка 135 · prototype

```
void UBoneMaskDefinitionDataAsset::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0212.md#sym-211523)

<a id="sym-211570"></a>

## UBoneMaskDefinitionDataAsset::GetBoneMaskDefinition

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneMaskTypes.h, строка 136 · prototype

```
const FBoneMaskDefinition & UBoneMaskDefinitionDataAsset::GetBoneMaskDefinition() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211524)

<a id="sym-211571"></a>

## UBoneMaskDefinitionDataAsset::PostLoad

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneMaskTypes.h, строка 137 · prototype

```
void UBoneMaskDefinitionDataAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0212.md#sym-211526)

<a id="sym-211572"></a>

## UBoneMaskDefinitionDataAsset::UpdateBoneMaskCachedData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneMaskTypes.h, строка 141 · prototype

```
void UBoneMaskDefinitionDataAsset::UpdateBoneMaskCachedData(const USkeleton & Skeleton,const FBoneMaskDefinition & BoneMaskDefinition,FGetBoneWeightsForBodyPartsCallback GetBoneWeightsForBodyPartsCallback,FGetChildBoneIndicesForBodyPartCallback GetChildBoneIndicesForBodyPartCallback)
```

[Разбор связанной реализации](symbols-0212.md#sym-211519)

<a id="sym-211573"></a>

## UBoneMaskDefinitionDataAsset::PostEditChangeProperty

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/Public/BoneMaskTypes.h, строка 144 · prototype

```
void UBoneMaskDefinitionDataAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0212.md#sym-211525)

<a id="sym-211574"></a>

## UAnimGraphNode_BoneMask::UAnimGraphNode_BoneMask

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_BoneMask.cpp, строка 21 · function

```
UAnimGraphNode_BoneMask::UAnimGraphNode_BoneMask(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–25

```
22 Инициализирует — : Super(ObjectInitializer)
24 Вызывает Node.AddPose()
```

<a id="sym-211575"></a>

## UAnimGraphNode_BoneMask::GetNodeTitleColor

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_BoneMask.cpp, строка 27 · function

```
FLinearColor UAnimGraphNode_BoneMask::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.2f, 0.8f, 0.2f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает FLinearColor(0.2f, 0.8f, 0.2f)
```

<a id="sym-211576"></a>

## UAnimGraphNode_BoneMask::GetTooltipText

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_BoneMask.cpp, строка 32 · function

```
FText UAnimGraphNode_BoneMask::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_Mask_Tooltip", "Bone Mask". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("AnimGraphNode_Mask_Tooltip", "Bone Mask")
```

<a id="sym-211577"></a>

## UAnimGraphNode_BoneMask::GetNodeTitle

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_BoneMask.cpp, строка 37 · function

```
FText UAnimGraphNode_BoneMask::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_Mask_Title", "Bone Mask". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает LOCTEXT("AnimGraphNode_Mask_Title", "Bone Mask")
```

<a id="sym-211578"></a>

## UAnimGraphNode_BoneMask::PostEditChangeProperty

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_BoneMask.cpp, строка 42 · function

```
void UAnimGraphNode_BoneMask::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-211579"></a>

## UAnimGraphNode_BoneMask::GetNodeCategory

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_BoneMask.cpp, строка 47 · function

```
FString UAnimGraphNode_BoneMask::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Blends". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает TEXT("Animation|Blends")
```

<a id="sym-211580"></a>

## UAnimGraphNode_BoneMask::CustomizeDetails

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_BoneMask.cpp, строка 52 · function

```
void UAnimGraphNode_BoneMask::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 52–57

```
54 Объявляет — TSharedRef<IPropertyHandle> NodeHandle = DetailBuilder.GetProperty(FName(TEXT("Node")), GetClass());
56 Вызывает Super::CustomizeDetails(DetailBuilder)
```

<a id="sym-211581"></a>

## UAnimGraphNode_BoneMask::PreloadRequiredAssets

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_BoneMask.cpp, строка 59 · function

```
void UAnimGraphNode_BoneMask::PreloadRequiredAssets()
```

Передаёт управление Super::PreloadRequiredAssets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-211582"></a>

## UAnimGraphNode_BoneMask::GetNodeContextMenuActions

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_BoneMask.cpp, строка 64 · function

```
void UAnimGraphNode_BoneMask::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 64–122

```
66 Объявляет — static auto AddInputPose = [this](const FToolMenuContext& InMenuContext) { UAnimGraphNode_BoneMask* MutableThis = const_cast<UAnimGraphNode_BoneMask*>(this); FScopedTransaction Transaction(LOCTEXT("AddPinToBoneMask", "AddPinToBoneMask")); MutableThis->Modify(); MutableThis->Node.AddPose(); MutableThis->ReconstructNode(); FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(MutableThis->GetBlueprint()); };
78 Объявляет — static auto RemoveInputPose = [this](const FToolMenuContext& InMenuContext, int32 Index) { UAnimGraphNode_BoneMask* MutableThis = const_cast<UAnimGraphNode_BoneMask*>(this); if (Index >= 1) { FScopedTransaction Transaction(LOCTEXT("RemovePinFromBoneMask", "RemovePinToBoneMask")); MutableThis->Modify(); MutableThis->Node.RemovePose(Index); MutableThis->ReconstructNode(); FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(MutableThis->GetBlueprint()); } };
93 Если (!Context->bIsDebugging)
95   Объявляет — FToolMenuSection& Section = Menu->AddSection("AnimGraphNodeMask", LOCTEXT("Mask", "Mask"));
96   Если (Context->Pin != NULL)
98     Если (Context->Pin->Direction == EGPD_Input)
100       Объявляет — FProperty* AssociatedProperty;
101       Объявляет — int32 ArrayIndex;
102       Вызывает GetPinAssociatedProperty(GetFNodeType(), Context->Pin, AssociatedProperty, ArrayIndex)
104       Вызывает Section.AddMenuEntry( FName(TEXT("Remove Input Pose")), LOCTEXT("RemoveInputPose", "Remove Input Pose"), FText(), FSlateIcon(), FToolMenuExecuteAction::CreateLambda(RemoveInputPose, ArrayIndex))
112   Иначе
114     Вызывает Section.AddMenuEntry( FName(TEXT("Add Input Pose")), LOCTEXT("AddInputPose", "Add Input Pose"), FText(), FSlateIcon(), FToolMenuExecuteAction::CreateLambda(AddInputPose))
```

<a id="sym-211583"></a>

## UAnimGraphNode_BoneMask::GetNodeContextMenuActions::__anon1c766a5d0102

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_BoneMask.cpp, строка 67 · function

```
UAnimGraphNode_BoneMask::GetNodeContextMenuActions::__anon1c766a5d0102(const FToolMenuContext& InMenuContext)
```

Лямбда AST · строки 67–76

```
66 Захват лямбды — [this]
68 Объявляет — UAnimGraphNode_BoneMask* MutableThis = const_cast<UAnimGraphNode_BoneMask*>(this);
70 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddPinToBoneMask", "AddPinToBoneMask"));
71 Вызывает MutableThis->Modify()
73 Вызывает MutableThis->Node.AddPose()
74 Вызывает MutableThis->ReconstructNode()
75 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(MutableThis->GetBlueprint())
```

<a id="sym-211584"></a>

## UAnimGraphNode_BoneMask::GetNodeContextMenuActions::__anon1c766a5d0202

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_BoneMask.cpp, строка 79 · function

```
UAnimGraphNode_BoneMask::GetNodeContextMenuActions::__anon1c766a5d0202(const FToolMenuContext& InMenuContext, int32 Index)
```

Лямбда AST · строки 79–91

```
78 Захват лямбды — [this]
80 Объявляет — UAnimGraphNode_BoneMask* MutableThis = const_cast<UAnimGraphNode_BoneMask*>(this);
82 Если (Index >= 1)
84   Объявляет — FScopedTransaction Transaction(LOCTEXT("RemovePinFromBoneMask", "RemovePinToBoneMask"));
85   Вызывает MutableThis->Modify()
87   Вызывает MutableThis->Node.RemovePose(Index)
88   Вызывает MutableThis->ReconstructNode()
89   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(MutableThis->GetBlueprint())
```

<a id="sym-211585"></a>

## UAnimGraphNode_BoneMask::ValidateAnimNodeDuringCompilation

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_BoneMask.cpp, строка 124 · function

```
void UAnimGraphNode_BoneMask::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

Передаёт управление UAnimGraphNode_Base::ValidateAnimNodeDuringCompilation с аргументами ForSkeleton, MessageLog. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает UAnimGraphNode_Base::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
```

<a id="sym-211586"></a>

## UAnimGraphNode_BoneMask::Serialize

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_BoneMask.cpp, строка 129 · function

```
void UAnimGraphNode_BoneMask::Serialize(FArchive & Ar)
```

AST · строки 129–134

```
131 Вызывает Super::Serialize(Ar)
133 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
```

<a id="sym-211587"></a>

## UAnimGraphNode_BoneMask::PostLoad

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_BoneMask.cpp, строка 136 · function

```
void UAnimGraphNode_BoneMask::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает Super::PostLoad()
```

<a id="sym-211588"></a>

## UAnimGraphNode_CopyBoneAdvanced::GetControllerDescription

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_CopyBoneAdvanced.cpp, строка 12 · function

```
FText UAnimGraphNode_CopyBoneAdvanced::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "CopyBoneAdvanced", "Copy Bone Advanced". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("CopyBoneAdvanced", "Copy Bone Advanced")
```

<a id="sym-211589"></a>

## UAnimGraphNode_CopyBoneAdvanced::GetTooltipText

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_CopyBoneAdvanced.cpp, строка 17 · function

```
FText UAnimGraphNode_CopyBoneAdvanced::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_CopyBoneAdvanced_Tooltip", "The Copy Bone control copies the Transform data or any component of it - i.e. Translation, Rotation, or Scale - from one bone to another.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает LOCTEXT("AnimGraphNode_CopyBoneAdvanced_Tooltip", "The Copy Bone control copies the Transform data or any component of it - i.e. Translation, Rotation, or Scale - from one bone to another.")
```

<a id="sym-211590"></a>

## UAnimGraphNode_CopyBoneAdvanced::GetNodeTitle

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_CopyBoneAdvanced.cpp, строка 22 · function

```
FText UAnimGraphNode_CopyBoneAdvanced::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 22–44

```
24 Если ((TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle) && (Node.TargetBone.BoneName == NAME_None) && (Node.SourceBone.BoneName == NAME_None))
26   Возвращает GetControllerDescription()
28 Иначе
30   Объявляет — FFormatNamedArguments Args;
31   Вызывает Args.Add(TEXT("ControllerDescription"), GetControllerDescription())
32   Вызывает Args.Add(TEXT("SourceBoneName"), FText::FromName(Node.SourceBone.BoneName))
33   Вызывает Args.Add(TEXT("TargetBoneName"), FText::FromName(Node.TargetBone.BoneName))
35   Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
37     Возвращает FText::Format(LOCTEXT("AnimGraphNode_CopyBoneAdvanced_ListTitle", "{ControllerDescription} - Source Bone: {SourceBoneName} - Target Bone: {TargetBoneName}"), Args)
39   Иначе
41     Возвращает FText::Format(LOCTEXT("AnimGraphNode_CopyBoneAdvanced_Title", "{ControllerDescription}\nSource Bone: {SourceBoneName}\nTarget Bone: {TargetBoneName}"), Args)
```

<a id="sym-211591"></a>

## UAnimGraphNode_CopyBoneAdvanced::CopyNodeDataToPreviewNode

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_CopyBoneAdvanced.cpp, строка 46 · function

```
void UAnimGraphNode_CopyBoneAdvanced::CopyNodeDataToPreviewNode(FAnimNode_Base * InPreviewNode)
```

AST · строки 46–54

```
48 Объявляет — FAnimNode_CopyBoneAdvanced* CopyBoneNode = static_cast<FAnimNode_CopyBoneAdvanced*>(InPreviewNode);
51 Записывает в CopyBoneNode->TranslationWeight значение Node.TranslationWeight
52 Записывает в CopyBoneNode->RotationWeight значение Node.RotationWeight
53 Записывает в CopyBoneNode->ScaleWeight значение Node.ScaleWeight
```

<a id="sym-211592"></a>

## UAnimGraphNode_CopyBoneAdvanced::CopyPinDefaultsToNodeData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_CopyBoneAdvanced.cpp, строка 56 · function

```
void UAnimGraphNode_CopyBoneAdvanced::CopyPinDefaultsToNodeData(UEdGraphPin * InPin)
```

AST · строки 56–70

```
58 Если (InPin->GetName() == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_CopyBoneAdvanced, TranslationWeight))
60   Вызывает GetDefaultValue(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_CopyBoneAdvanced, TranslationWeight), Node.TranslationWeight)
62 Иначе
62   Если (InPin->GetName() == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_CopyBoneAdvanced, RotationWeight))
64     Записывает в Node.RotationWeight значение FCString::Atof(*InPin->GetDefaultAsString())
66   Иначе
66     Если (InPin->GetName() == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_CopyBoneAdvanced, ScaleWeight))
68       Записывает в Node.ScaleWeight значение FCString::Atof(*InPin->GetDefaultAsString())
```

<a id="sym-211593"></a>

## UAnimGraphNode_CopyBoneMotion::GetControllerDescription

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_CopyBoneMotion.cpp, строка 16 · function

```
FText UAnimGraphNode_CopyBoneMotion::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "CopyBoneMotion", "Copy Bone Motion". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("CopyBoneMotion", "Copy Bone Motion")
```

<a id="sym-211594"></a>

## UAnimGraphNode_CopyBoneMotion::GetTooltipText

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_CopyBoneMotion.cpp, строка 21 · function

```
FText UAnimGraphNode_CopyBoneMotion::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Copy Bone Motion", "Applies motion from a source, such as a curve, to a bone". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("Copy Bone Motion", "Applies motion from a source, such as a curve, to a bone")
```

<a id="sym-211595"></a>

## UAnimGraphNode_CopyBoneMotion::GetNodeTitle

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_CopyBoneMotion.cpp, строка 26 · function

```
FText UAnimGraphNode_CopyBoneMotion::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат GetControllerDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает GetControllerDescription()
```

<a id="sym-211596"></a>

## UAnimGraphNode_CopyBoneMotion::GetNodeTitleColor

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_CopyBoneMotion.cpp, строка 31 · function

```
FLinearColor UAnimGraphNode_CopyBoneMotion::GetNodeTitleColor() const
```

AST · строки 31–34

```
33 Возвращает FLinearColor(FColor(153.f, 0.f, 0.f))
```

<a id="sym-211597"></a>

## UAnimGraphNode_CopyBoneMotion::CustomizePinData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_CopyBoneMotion.cpp, строка 36 · function

```
void UAnimGraphNode_CopyBoneMotion::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

Передаёт управление Super::CustomizePinData с аргументами Pin, SourcePropertyName, ArrayIndex. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Super::CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
```

<a id="sym-211598"></a>

## UAnimGraphNode_CopyBoneMotion::CustomizeDetails

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_CopyBoneMotion.cpp, строка 41 · function

```
void UAnimGraphNode_CopyBoneMotion::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-211599"></a>

## UAnimGraphNode_CopyBoneMotion::CopyNodeDataToPreviewNode

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_CopyBoneMotion.cpp, строка 45 · function

```
void UAnimGraphNode_CopyBoneMotion::CopyNodeDataToPreviewNode(FAnimNode_Base * InPreviewNode)
```

AST · строки 45–60

```
47 Объявляет — FAnimNode_CopyBoneMotion* CopyMotionNode = static_cast<FAnimNode_CopyBoneMotion*>(InPreviewNode);
50 Записывает в CopyMotionNode->TranslationScale значение Node.TranslationScale
51 Записывает в CopyMotionNode->TranslationRemapCurve значение Node.TranslationRemapCurve
52 Записывает в CopyMotionNode->TranslationOffset значение Node.TranslationOffset
54 Записывает в CopyMotionNode->RotationOffset значение Node.RotationOffset
55 Записывает в CopyMotionNode->RotationPivot значение Node.RotationPivot
56 Записывает в CopyMotionNode->RotationScale значение Node.RotationScale
57 Записывает в CopyMotionNode->RotationRemapCurve значение Node.RotationRemapCurve
59 Записывает в CopyMotionNode->Delay значение Node.Delay
```

<a id="sym-211600"></a>

## UAnimGraphNode_CopyBoneMotion::CopyPinDefaultsToNodeData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_CopyBoneMotion.cpp, строка 62 · function

```
void UAnimGraphNode_CopyBoneMotion::CopyPinDefaultsToNodeData(UEdGraphPin * InPin)
```

AST · строки 62–84

```
64 Если (InPin->GetName() == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_CopyBoneMotion, TranslationScale))
66   Вызывает GetDefaultValue(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_CopyBoneMotion, TranslationScale), Node.TranslationScale)
68 Иначе
68   Если (InPin->GetName() == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_CopyBoneMotion, TranslationOffset))
70     Вызывает GetDefaultValue(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_CopyBoneMotion, TranslationOffset), Node.TranslationOffset)
72   Иначе
72     Если (InPin->GetName() == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_CopyBoneMotion, RotationScale))
74       Записывает в Node.RotationScale значение FCString::Atof(*InPin->GetDefaultAsString())
76     Иначе
76       Если (InPin->GetName() == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_CopyBoneMotion, RotationOffset))
78         Вызывает GetDefaultValue(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_CopyBoneMotion, RotationOffset), Node.RotationOffset)
80       Иначе
80         Если (InPin->GetName() == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_CopyBoneMotion, RotationPivot))
82           Вызывает GetDefaultValue(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_CopyBoneMotion, RotationPivot), Node.RotationPivot)
```

<a id="sym-211601"></a>

## UAnimGraphNode_CopyBoneMotion::PostEditChangeProperty

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimGraph/AnimGraphNode_CopyBoneMotion.cpp, строка 86 · function

```
void UAnimGraphNode_CopyBoneMotion::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 86–107

```
88 Объявляет — bool bShouldRebuildChain = false;
90 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FAnimNode_CopyBoneMotion, CurvePrefix))
92   Объявляет — FScopedTransaction Transaction(LOCTEXT("AnimGraphNode_ChangeCurvePrefix", "Change Curve Prefix"));
93   Вызывает Modify()
96   Записывает в Node.TranslationX_CurveName значение UMotionExtractorUtilityLibrary::GenerateCurveName(Node.CurvePrefix, EMotionExtractor_MotionType::Translation, EMotionExtractor_Axis::X)
97   Записывает в Node.TranslationY_CurveName значение UMotionExtractorUtilityLibrary::GenerateCurveName(Node.CurvePrefix, EMotionExtractor_MotionType::Translation, EMotionExtractor_Axis::Y)
98   Записывает в Node.TranslationZ_CurveName значение UMotionExtractorUtilityLibrary::GenerateCurveName(Node.CurvePrefix, EMotionExtractor_MotionType::Translation, EMotionExtractor_Axis::Z)
99   Записывает в Node.RotationRoll_CurveName значение UMotionExtractorUtilityLibrary::GenerateCurveName(Node.CurvePrefix, EMotionExtractor_MotionType::Rotation, EMotionExtractor_Axis::X)
100   Записывает в Node.RotationPitch_CurveName значение UMotionExtractorUtilityLibrary::GenerateCurveName(Node.CurvePrefix, EMotionExtractor_MotionType::Rotation, EMotionExtractor_Axis::Y)
101   Записывает в Node.RotationYaw_CurveName значение UMotionExtractorUtilityLibrary::GenerateCurveName(Node.CurvePrefix, EMotionExtractor_MotionType::Rotation, EMotionExtractor_Axis::Z)
103   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
106 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-211602"></a>

## FAnimationLayeringUncookedOnlyModule::StartupModule

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimationLayeringUncookedOnly.cpp, строка 11 · prototype

```
void FAnimationLayeringUncookedOnlyModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-211603"></a>

## FAnimationLayeringUncookedOnlyModule::ShutdownModule

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimationLayeringUncookedOnly.cpp, строка 12 · prototype

```
void FAnimationLayeringUncookedOnlyModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0212.md#sym-211605)

<a id="sym-211604"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimationLayeringUncookedOnly.cpp, строка 15 · function

```
IMPLEMENT_MODULE(FAnimationLayeringUncookedOnlyModule,AnimationLayeringUncookedOnly)
```

Границы Ctags · строки 15–22

```
19 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
21 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("BoneMaskEntry", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FBoneMaskEntryDetails::MakeInstance))
```

<a id="sym-211605"></a>

## FAnimationLayeringUncookedOnlyModule::ShutdownModule

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/AnimationLayeringUncookedOnly.cpp, строка 24 · function

```
void FAnimationLayeringUncookedOnlyModule::ShutdownModule()
```

AST · строки 24–29

```
26 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
28 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("BoneMaskEntry")
```

<a id="sym-211606"></a>

## FBoneMaskEntryDetails::MakeInstance

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/BoneMaskDetailCustomization.cpp, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> FBoneMaskEntryDetails::MakeInstance()
```

AST · строки 14–17

```
16 Возвращает MakeShareable(new FBoneMaskEntryDetails())
```

<a id="sym-211607"></a>

## FBoneMaskEntryDetails::CustomizeHeader

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/BoneMaskDetailCustomization.cpp, строка 20 · function

```
void FBoneMaskEntryDetails::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 20–79

```
22 Объявляет — TSharedPtr<IPropertyHandle> LocalWeightHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBoneMaskEntry, LocalSpaceWeight));
23 Объявляет — TSharedPtr<IPropertyHandle> MeshWeightHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBoneMaskEntry, MeshSpaceWeight));
25 Операция — HeaderRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
30 Операция — HeaderRow.ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromString(TEXT("Local Space"))) .Margin(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) .Font(CustomizationUtils.GetRegularFont()) ] +SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 4.0f, 0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .MinDesiredWidth(140.0f) [ LocalWeightHandle->CreatePropertyValueWidget() ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromString(TEXT("Mesh Space"))) .Margin(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) .Font(CustomizationUtils.GetRegularFont()) ] +SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 4.0f, 0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .MinDesiredWidth(140.0f) [ MeshWeightHandle->CreatePropertyValueWidget() ] ] ]
```

<a id="sym-211608"></a>

## FBoneMaskEntryDetails::CustomizeChildren

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Private/BoneMaskDetailCustomization.cpp, строка 81 · function

```
void FBoneMaskEntryDetails::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-211609"></a>

## UAnimGraphNode_BoneMask::Serialize

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_BoneMask.h, строка 20 · prototype

```
void UAnimGraphNode_BoneMask::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0212.md#sym-211586)

Комментарий исходника

```
UObject interface
```

<a id="sym-211610"></a>

## UAnimGraphNode_BoneMask::PostLoad

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_BoneMask.h, строка 21 · prototype

```
void UAnimGraphNode_BoneMask::PostLoad()
```

[Разбор связанной реализации](symbols-0212.md#sym-211587)

<a id="sym-211611"></a>

## UAnimGraphNode_BoneMask::GetNodeTitleColor

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_BoneMask.h, строка 25 · prototype

```
FLinearColor UAnimGraphNode_BoneMask::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211575)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-211612"></a>

## UAnimGraphNode_BoneMask::GetTooltipText

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_BoneMask.h, строка 26 · prototype

```
FText UAnimGraphNode_BoneMask::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211576)

<a id="sym-211613"></a>

## UAnimGraphNode_BoneMask::GetNodeTitle

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_BoneMask.h, строка 27 · prototype

```
FText UAnimGraphNode_BoneMask::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211577)

<a id="sym-211614"></a>

## UAnimGraphNode_BoneMask::PostEditChangeProperty

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_BoneMask.h, строка 28 · prototype

```
void UAnimGraphNode_BoneMask::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0212.md#sym-211578)

<a id="sym-211615"></a>

## UAnimGraphNode_BoneMask::GetNodeContextMenuActions

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_BoneMask.h, строка 32 · prototype

```
void UAnimGraphNode_BoneMask::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211582)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-211616"></a>

## UAnimGraphNode_BoneMask::GetNodeCategory

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_BoneMask.h, строка 36 · prototype

```
FString UAnimGraphNode_BoneMask::GetNodeCategory() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211579)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-211617"></a>

## UAnimGraphNode_BoneMask::CustomizeDetails

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_BoneMask.h, строка 37 · prototype

```
void UAnimGraphNode_BoneMask::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0212.md#sym-211580)

<a id="sym-211618"></a>

## UAnimGraphNode_BoneMask::PreloadRequiredAssets

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_BoneMask.h, строка 38 · prototype

```
void UAnimGraphNode_BoneMask::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0212.md#sym-211581)

<a id="sym-211619"></a>

## UAnimGraphNode_BoneMask::ValidateAnimNodeDuringCompilation

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_BoneMask.h, строка 43 · prototype

```
void UAnimGraphNode_BoneMask::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0212.md#sym-211585)

Комментарий исходника

```
Gives each visual node a chance to validate that they are still valid in the context of the compiled class, giving a last shot at error or warning generation after primary compilation is finished
```

<a id="sym-211620"></a>

## UAnimGraphNode_CopyBoneAdvanced::GetNodeTitle

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_CopyBoneAdvanced.h, строка 19 · prototype

```
FText UAnimGraphNode_CopyBoneAdvanced::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211590)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-211621"></a>

## UAnimGraphNode_CopyBoneAdvanced::GetTooltipText

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_CopyBoneAdvanced.h, строка 20 · prototype

```
FText UAnimGraphNode_CopyBoneAdvanced::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211589)

<a id="sym-211622"></a>

## UAnimGraphNode_CopyBoneAdvanced::GetControllerDescription

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_CopyBoneAdvanced.h, строка 25 · prototype

```
FText UAnimGraphNode_CopyBoneAdvanced::GetControllerDescription() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211588)

Комментарий исходника

```
UAnimGraphNode_SkeletalControlBase interface
```

<a id="sym-211623"></a>

## UAnimGraphNode_CopyBoneAdvanced::GetNode

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_CopyBoneAdvanced.h, строка 26 · function

```
const FAnimNode_SkeletalControlBase * UAnimGraphNode_CopyBoneAdvanced::GetNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 26–26

```
26 Возвращает &Node
```

<a id="sym-211624"></a>

## UAnimGraphNode_CopyBoneAdvanced::CopyNodeDataToPreviewNode

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_CopyBoneAdvanced.h, строка 27 · prototype

```
void UAnimGraphNode_CopyBoneAdvanced::CopyNodeDataToPreviewNode(FAnimNode_Base * InPreviewNode)
```

[Разбор связанной реализации](symbols-0212.md#sym-211591)

<a id="sym-211625"></a>

## UAnimGraphNode_CopyBoneAdvanced::CopyPinDefaultsToNodeData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_CopyBoneAdvanced.h, строка 28 · prototype

```
void UAnimGraphNode_CopyBoneAdvanced::CopyPinDefaultsToNodeData(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0212.md#sym-211592)

<a id="sym-211626"></a>

## UAnimGraphNode_CopyBoneMotion::GetNodeTitle

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_CopyBoneMotion.h, строка 25 · prototype

```
UE_API FText UAnimGraphNode_CopyBoneMotion::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211595)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-211627"></a>

## UAnimGraphNode_CopyBoneMotion::GetNodeTitleColor

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_CopyBoneMotion.h, строка 26 · prototype

```
UE_API FLinearColor UAnimGraphNode_CopyBoneMotion::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211596)

<a id="sym-211628"></a>

## UAnimGraphNode_CopyBoneMotion::GetTooltipText

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_CopyBoneMotion.h, строка 27 · prototype

```
UE_API FText UAnimGraphNode_CopyBoneMotion::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211594)

<a id="sym-211629"></a>

## UAnimGraphNode_CopyBoneMotion::CustomizeDetails

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_CopyBoneMotion.h, строка 28 · prototype

```
UE_API void UAnimGraphNode_CopyBoneMotion::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0212.md#sym-211598)

<a id="sym-211630"></a>

## UAnimGraphNode_CopyBoneMotion::CustomizePinData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_CopyBoneMotion.h, строка 34 · prototype

```
UE_API void UAnimGraphNode_CopyBoneMotion::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211597)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-211631"></a>

## UAnimGraphNode_CopyBoneMotion::CopyNodeDataToPreviewNode

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_CopyBoneMotion.h, строка 35 · prototype

```
UE_API void UAnimGraphNode_CopyBoneMotion::CopyNodeDataToPreviewNode(FAnimNode_Base * AnimNode)
```

[Разбор связанной реализации](symbols-0212.md#sym-211599)

<a id="sym-211632"></a>

## UAnimGraphNode_CopyBoneMotion::CopyPinDefaultsToNodeData

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_CopyBoneMotion.h, строка 36 · prototype

```
UE_API void UAnimGraphNode_CopyBoneMotion::CopyPinDefaultsToNodeData(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0212.md#sym-211600)

<a id="sym-211633"></a>

## UAnimGraphNode_CopyBoneMotion::PostEditChangeProperty

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_CopyBoneMotion.h, строка 39 · prototype

```
UE_API void UAnimGraphNode_CopyBoneMotion::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0212.md#sym-211601)

<a id="sym-211634"></a>

## UAnimGraphNode_CopyBoneMotion::GetControllerDescription

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_CopyBoneMotion.h, строка 42 · prototype

```
UE_API FText UAnimGraphNode_CopyBoneMotion::GetControllerDescription() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211593)

Комментарий исходника

```
UAnimGraphNode_SkeletalControlBase interface
```

<a id="sym-211635"></a>

## UAnimGraphNode_CopyBoneMotion::GetNode

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/AnimGraph/AnimGraphNode_CopyBoneMotion.h, строка 43 · function

```
const FAnimNode_SkeletalControlBase * UAnimGraphNode_CopyBoneMotion::GetNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 43–43

```
43 Возвращает &Node
```

<a id="sym-211636"></a>

## FBoneMaskEntryDetails::MakeInstance

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/BoneMaskDetailCustomization.h, строка 17 · prototype

```
TSharedRef<IPropertyTypeCustomization> FBoneMaskEntryDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0212.md#sym-211606)

<a id="sym-211637"></a>

## FBoneMaskEntryDetails::CustomizeHeader

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/BoneMaskDetailCustomization.h, строка 21 · prototype

```
void FBoneMaskEntryDetails::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0212.md#sym-211607)

<a id="sym-211638"></a>

## FBoneMaskEntryDetails::CustomizeChildren

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/Public/BoneMaskDetailCustomization.h, строка 22 · prototype

```
void FBoneMaskEntryDetails::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0212.md#sym-211608)

<a id="sym-211639"></a>

## UAnimNotifyState_EarlyOutContextualAnimWindow::UAnimNotifyState_EarlyOutContextualAnimWindow

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/AnimNotifyState_EarlyOutContextualAnimWindow.cpp, строка 11 · function

```
UAnimNotifyState_EarlyOutContextualAnimWindow::UAnimNotifyState_EarlyOutContextualAnimWindow(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-211640"></a>

## UAnimNotifyState_EarlyOutContextualAnimWindow::NotifyTick

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/AnimNotifyState_EarlyOutContextualAnimWindow.cpp, строка 17 · function

```
void UAnimNotifyState_EarlyOutContextualAnimWindow::NotifyTick(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,float FrameDeltaTime,const FAnimNotifyEventReference & EventReference)
```

AST · строки 17–38

```
19 Если (MeshComp)
21   Объявляет — ACharacter* CharacterOwner = Cast<ACharacter>(MeshComp->GetOwner());
22   Если (CharacterOwner && CharacterOwner->IsLocallyControlled())
24     Если (UCharacterMovementComponent* MoveComp = CharacterOwner->GetCharacterMovement())
26       Если (!MoveComp->GetLastInputVector().IsNearlyZero())
28         Объявляет — UContextualAnimSceneActorComponent* Comp = CharacterOwner->FindComponentByClass<UContextualAnimSceneActorComponent>();
29         Если (Comp)
31           Вызывает Comp->EarlyOutContextualAnimScene(bStopEveryone)
```

<a id="sym-211641"></a>

## UAnimNotifyState_EarlyOutContextualAnimWindow::GetNotifyName_Implementation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/AnimNotifyState_EarlyOutContextualAnimWindow.cpp, строка 40 · function

```
FString UAnimNotifyState_EarlyOutContextualAnimWindow::GetNotifyName_Implementation() const
```

AST · строки 40–43

```
42 Возвращает FString(TEXT("Early Out Contextual Anim"))
```

<a id="sym-211642"></a>

## UAnimNotifyState_IKWindow::Serialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/AnimNotifyState_IKWindow.cpp, строка 9 · function

```
void UAnimNotifyState_IKWindow::Serialize(FArchive & Ar)
```

AST · строки 9–25

```
11 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
12 Если (Ar.IsLoading())
14   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
15   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
19     Вызывает BlendIn.SetBlendOption(EAlphaBlendOption::Linear)
20     Вызывает BlendOut.SetBlendOption(EAlphaBlendOption::Linear)
24 Вызывает Super::Serialize(Ar)
```

<a id="sym-211643"></a>

## UAnimNotifyState_IKWindow::UAnimNotifyState_IKWindow

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/AnimNotifyState_IKWindow.cpp, строка 27 · function

```
UAnimNotifyState_IKWindow::UAnimNotifyState_IKWindow(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–32

```
28 Инициализирует — : Super(ObjectInitializer)
30 Вызывает BlendIn.SetBlendTime(0.25f)
31 Вызывает BlendOut.SetBlendTime(0.25f)
```

<a id="sym-211644"></a>

## UAnimNotifyState_IKWindow::GetNotifyName_Implementation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/AnimNotifyState_IKWindow.cpp, строка 34 · function

```
FString UAnimNotifyState_IKWindow::GetNotifyName_Implementation() const
```

AST · строки 34–37

```
36 Возвращает FString::Printf(TEXT("IK (%s)"), *GoalName.ToString())
```

<a id="sym-211645"></a>

## UAnimNotifyState_IKWindow::GetIKAlphaValue

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/AnimNotifyState_IKWindow.cpp, строка 39 · function

```
float UAnimNotifyState_IKWindow::GetIKAlphaValue(const FName & GoalName,const FAnimMontageInstance * MontageInstance)
```

AST · строки 39–79

```
41 Если (MontageInstance && MontageInstance->Montage)
43   Перебор — for (const FAnimNotifyEvent& NotifyEvent : MontageInstance->Montage->Notifies)
45     Объявляет — const UAnimNotifyState_IKWindow* Notify = NotifyEvent.NotifyStateClass ? Cast<const UAnimNotifyState_IKWindow>(NotifyEvent.NotifyStateClass) : nullptr;
46     Если (Notify && Notify->bEnable && Notify->GoalName == GoalName)
48       Объявляет — const float PlayLength = MontageInstance->Montage->GetPlayLength();
49       Объявляет — const float StartTime = FMath::Clamp(NotifyEvent.GetTriggerTime(), 0.f, PlayLength);
50       Объявляет — const float EndTime = FMath::Clamp(NotifyEvent.GetEndTriggerTime(), 0.f, PlayLength);
52       Если (FMath::IsWithinInclusive(MontageInstance->GetPosition(), StartTime, EndTime))
54         Объявляет — const float WindowLength = NotifyEvent.GetDuration();
55         Объявляет — const float LocalPos = FMath::GetMappedRangeValueClamped(FVector2D(StartTime, EndTime), FVector2D(0.f, WindowLength), MontageInstance->GetPosition());
56         Объявляет — const float BlendInTime = Notify->BlendIn.GetBlendTime();
57         Объявляет — const float BlendOutTime = Notify->BlendOut.GetBlendTime();
58         Объявляет — const float BlendOutStartTimeLocal = WindowLength - BlendOutTime;
59         Если (LocalPos >= BlendOutStartTimeLocal)
61           Объявляет — const float Alpha = FMath::GetMappedRangeValueClamped(FVector2D(BlendOutStartTimeLocal, WindowLength), FVector2D(0.f, 1.f), LocalPos);
62           Возвращает 1.f - FAlphaBlend::AlphaToBlendOption(Alpha, Notify->BlendOut.GetBlendOption(), Notify->BlendOut.GetCustomCurve())
64         Иначе
64           Если (LocalPos <= BlendInTime)
66             Объявляет — const float Alpha = FMath::GetMappedRangeValueClamped(FVector2D(0.f, BlendInTime), FVector2D(0.f, 1.f), LocalPos);
67             Возвращает FAlphaBlend::AlphaToBlendOption(Alpha, Notify->BlendIn.GetBlendOption(), Notify->BlendIn.GetCustomCurve())
69           Иначе
71             Возвращает 1.f
78 Возвращает 0.f
```

<a id="sym-211646"></a>

## UContextualAnimActorInterface::UContextualAnimActorInterface

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimActorInterface.cpp, строка 7 · function

```
UContextualAnimActorInterface::UContextualAnimActorInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–9

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-211647"></a>

## FContextualAnimRepData::IncrementRepCounter

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 44 · function

```
void FContextualAnimRepData::IncrementRepCounter()
```

AST · строки 44–53

```
46 Объявляет — static uint8 Counter = 0;
47 Если (Counter >= UINT8_MAX)
49   Записывает в Counter значение 0
51 Операция — ++Counter
52 Записывает в RepCounter значение Counter
```

<a id="sym-211648"></a>

## CalculateWarpPointsForBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 55 · function

```
int32 CalculateWarpPointsForBindings(const FContextualAnimSceneBindings & Bindings,int32 SectionIdx,int32 AnimSetIdx,TArray<FContextualAnimWarpPoint> & OutWarpPoints)
```

AST · строки 55–82

```
57 Объявляет — const UContextualAnimSceneAsset* Asset = Bindings.GetSceneAsset();
58 Если (Asset == nullptr)
60   Вызывает UE_LOGF(LogContextualAnim, Warning, "CalculateWarpPointsForBindings Invalid Scene Asset. Bindings Id: %d Bindings Num: %d SectionIdx: %d AnimSetIdx: %d", Bindings.GetID(), Bindings.Num(), SectionIdx, AnimSetIdx)
61   Возвращает 0
64 Объявляет — const FContextualAnimSceneSection* Section = Asset->GetSection(SectionIdx);
65 Если (Section == nullptr)
67   Вызывает UE_LOGF(LogContextualAnim, Warning, "CalculateWarpPointsForBindings Invalid Section. Bindings Id: %d Bindings Num: %d SectionIdx: %d AnimSetIdx: %d", Bindings.GetID(), Bindings.Num(), SectionIdx, AnimSetIdx)
68   Возвращает 0
71 Вызывает OutWarpPoints.Reset(Section->GetWarpPointDefinitions().Num())
72 Перебор — for (const FContextualAnimWarpPointDefinition& WarpPointDef : Section->GetWarpPointDefinitions())
74   Объявляет — FContextualAnimWarpPoint WarpPoint;
75   Если (Bindings.CalculateWarpPoint(WarpPointDef, WarpPoint))
77     Вызывает OutWarpPoints.Add(WarpPoint)
81 Возвращает OutWarpPoints.Num()
```

<a id="sym-211649"></a>

## UContextualAnimSceneActorComponent::UContextualAnimSceneActorComponent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 84 · function

```
UContextualAnimSceneActorComponent::UContextualAnimSceneActorComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 84–90

```
85 Инициализирует — : Super(ObjectInitializer)
87 Записывает в PrimaryComponentTick.bCanEverTick значение false
88 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение false
89 Вызывает SetIsReplicatedByDefault(true)
```

<a id="sym-211650"></a>

## UContextualAnimSceneActorComponent::AddReferencedObjects

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 92 · function

```
void UContextualAnimSceneActorComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 92–98

```
94 Объявляет — UContextualAnimSceneActorComponent* This = CastChecked<UContextualAnimSceneActorComponent>(InThis);
95 Вызывает This->Bindings.AddReferencedObjects(Collector)
97 Вызывает Super::AddReferencedObjects(This, Collector)
```

<a id="sym-211651"></a>

## UContextualAnimSceneActorComponent::GetLifetimeReplicatedProps

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 100 · function

```
void UContextualAnimSceneActorComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 100–110

```
102 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
104 Объявляет — FDoRepLifetimeParams Params;
105 Записывает в Params.bIsPushBased значение true
106 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UContextualAnimSceneActorComponent, RepBindings, Params)
107 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UContextualAnimSceneActorComponent, RepLateJoinData, Params)
108 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UContextualAnimSceneActorComponent, RepTransitionSingleActorData, Params)
109 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UContextualAnimSceneActorComponent, RepTransitionData, Params)
```

<a id="sym-211652"></a>

## UContextualAnimSceneActorComponent::EndPlay

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 112 · function

```
void UContextualAnimSceneActorComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 112–126

```
114 Если (ContextualAnimSceneActorComponentCVars::bLeaveSceneOnEndPlay && IsInActiveScene())
116   Вызывает LeaveScene()
119 Если (OwnerAnimInstance.IsValid())
121   Вызывает OwnerAnimInstance->OnMontageBlendingOut.RemoveDynamic(this, &UContextualAnimSceneActorComponent::OnMontageBlendingOut)
122   Вызывает OwnerAnimInstance->OnPlayMontageNotifyBegin.RemoveDynamic(this, &UContextualAnimSceneActorComponent::OnPlayMontageNotifyBegin)
125 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-211653"></a>

## UContextualAnimSceneActorComponent::IsOwnerLocallyControlled

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 128 · function

```
bool UContextualAnimSceneActorComponent::IsOwnerLocallyControlled() const
```

AST · строки 128–136

```
130 Если (const APawn* OwnerPawn = Cast<APawn>(GetOwner()))
132   Возвращает OwnerPawn->IsLocallyControlled()
135 Возвращает false
```

<a id="sym-211654"></a>

## UContextualAnimSceneActorComponent::IsInActiveScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 138 · function

```
bool UContextualAnimSceneActorComponent::IsInActiveScene() const
```

AST · строки 138–141

```
140 Возвращает (Bindings.IsValid() && Bindings.FindBindingByActor(GetOwner()) != nullptr)
```

<a id="sym-211655"></a>

## UContextualAnimSceneActorComponent::PlayAnimation_Internal

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 143 · function

```
void UContextualAnimSceneActorComponent::PlayAnimation_Internal(UAnimSequenceBase * Animation,float StartTime,bool bSyncPlaybackTime)
```

AST · строки 143–203

```
145 Если (UAnimInstance* AnimInstance = UContextualAnimUtilities::TryGetAnimInstance(GetOwner()))
147   Вызывает UE_LOGF(LogContextualAnim, Verbose, "%-21ls \t\tUContextualAnimSceneActorComponent::PlayAnimation_Internal Playing Animation. Actor: %ls Anim: %ls StartTime: %f bSyncPlaybackTime: %d", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), *GetNameSafe(Animation), StartTime, bSyncPlaybackTime)
151   Записывает в OwnerAnimInstance значение AnimInstance
153   Если (Animation)
156     Объявляет — UAnimMontage* AnimMontage = Cast<UAnimMontage>(Animation);
159     Вызывает AnimsPlayed.Add(AnimMontage)
161     Вызывает AnimInstance->Montage_Play(AnimMontage, 1.f, EMontagePlayReturnType::MontageLength, StartTime)
163     Вызывает AnimInstance->OnMontageBlendingOut.AddUniqueDynamic(this, &UContextualAnimSceneActorComponent::OnMontageBlendingOut)
164     Вызывает AnimInstance->OnPlayMontageNotifyBegin.AddUniqueDynamic(this, &UContextualAnimSceneActorComponent::OnPlayMontageNotifyBegin)
166     Записывает в LoopCounter значение 0
169     Если (bSyncPlaybackTime)
171       Если (FAnimMontageInstance* MontageInstance = AnimInstance->GetActiveMontageInstance())
173         Если (const FContextualAnimSceneBinding* SyncLeader = Bindings.GetSyncLeader())
175           Если (SyncLeader->GetActor() != GetOwner())
177             Объявляет — FAnimMontageInstance* LeaderMontageInstance = SyncLeader->GetAnimMontageInstance();
178             Объявляет — const UAnimSequenceBase* AnimSequence = SyncLeader->GetAnimation();
179             Если (LeaderMontageInstance && LeaderMontageInstance->Montage == AnimSequence && MontageInstance->GetMontageSyncLeader() == nullptr)
181               Вызывает UE_LOGF(LogContextualAnim, VeryVerbose, "%-21ls \t\tUContextualAnimSceneActorComponent::PlayAnimation_Internal Syncing Animation. Actor: %ls Anim: %ls StartTime: %f bSyncPlaybackTime: %d", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), *GetNameSafe(Animation), StartTime, bSyncPlaybackTime)
184               Вызывает MontageInstance->MontageSync_Follow(LeaderMontageInstance)
192   Иначе
194     Вызывает AnimInstance->StopAllMontages(0.f)
198 Объявляет — USkeletalMeshComponent* SkelMeshComp = UContextualAnimUtilities::TryGetSkeletalMeshComponent(GetOwner());
199 Если (SkelMeshComp && !SkelMeshComp->OnTickPose.IsBoundToObject(this))
201   Вызывает SkelMeshComp->OnTickPose.AddUObject(this, &UContextualAnimSceneActorComponent::OnTickPose)
```

<a id="sym-211656"></a>

## UContextualAnimSceneActorComponent::AddOrUpdateWarpTargets

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 205 · function

```
void UContextualAnimSceneActorComponent::AddOrUpdateWarpTargets(int32 SectionIdx,int32 AnimSetIdx,const TArray<FContextualAnimWarpPoint> & WarpPoints,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

AST · строки 205–260

```
208 Объявляет — ACharacter* CharacterOwner = Cast<ACharacter>(GetOwner());
209 Объявляет — UMotionWarpingComponent* MotionWarpComp = CharacterOwner ? CharacterOwner->GetComponentByClass<UMotionWarpingComponent>() : nullptr;
210 Если (MotionWarpComp == nullptr)
212   Завершает вызов без значения
216 Вызывает MotionWarpComp->RemoveAllWarpTargets()
218 Если (const FContextualAnimSceneBinding* Binding = Bindings.FindBindingByActor(GetOwner()))
220   Если (WarpPoints.Num() > 0)
222     Объявляет — const UContextualAnimSceneAsset* Asset = Bindings.GetSceneAsset();
223     Если (Asset == nullptr)
225       Вызывает UE_LOGF(LogContextualAnim, Warning, "%-21ls UContextualAnimSceneActorComponent::AddOrUpdateWarpTargets Invalid Scene Asset. Actor: %ls Bindings Id: %d Bindings Num: %d SectionIdx: %d AnimSetIdx: %d", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), Bindings.GetID(), Bindings.Num(), SectionIdx, AnimSetIdx)
227       Завершает вызов без значения
230     Объявляет — UAnimSequenceBase* AniamtionSequence = Binding->GetAnimation();
231     Если (AniamtionSequence == nullptr)
233       Завершает вызов без значения
236     Перебор — for (const FContextualAnimWarpPoint& WarpPoint : WarpPoints)
238       Если (WarpPoint.Name != NAME_None)
240         Объявляет — float StartTime, EndTime;
241         Вызывает UContextualAnimUtilities::GetStartAndEndTimeForWarpSection(AniamtionSequence, WarpPoint.Name, StartTime, EndTime)
242         Объявляет — const FTransform TransformRelativeToWarpPoint = Asset->GetAlignmentTransform(*Binding, Bindings, WarpPoint.Name, EndTime);
243         Объявляет — const FTransform WarpTargetTransform = TransformRelativeToWarpPoint * WarpPoint.Transform;
244         Вызывает MotionWarpComp->AddOrUpdateWarpTargetFromTransform(WarpPoint.Name, WarpTargetTransform)
245         Вызывает WarpTargetNamesCache.AddUnique(WarpPoint.Name)
250   Объявляет — const FName Role = Bindings.GetRoleFromBinding(*Binding);
251   Перебор — for (const FContextualAnimWarpTarget& WarpTarget : ExternalWarpTargets)
253     Если (WarpTarget.Role == Role)
255       Вызывает MotionWarpComp->AddOrUpdateWarpTargetFromTransform(WarpTarget.TargetName, FTransform(WarpTarget.TargetRotation, WarpTarget.TargetLocation))
256       Вызывает WarpTargetNamesCache.AddUnique(WarpTarget.TargetName)
```

<a id="sym-211657"></a>

## UContextualAnimSceneActorComponent::LateJoinContextualAnimScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 262 · function

```
bool UContextualAnimSceneActorComponent::LateJoinContextualAnimScene(AActor * Actor,FName Role,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

AST · строки 262–338

```
264 Если (!GetOwner()->HasAuthority())
266   Возвращает false
269 Если (!Bindings.IsValid())
271   Вызывает UE_LOGF(LogContextualAnim, Warning, "%-21ls UContextualAnimSceneActorComponent::LateJoinContextualAnimScene Invalid Bindings", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()))
272   Возвращает false
277 Если (const FContextualAnimSceneBinding* Leader = Bindings.GetSyncLeader())
279   Если (Leader->GetActor() != GetOwner())
281     Если (UContextualAnimSceneActorComponent* Comp = Leader->GetSceneActorComponent())
283       Возвращает Comp->LateJoinContextualAnimScene(Actor, Role, ExternalWarpTargets)
288 Вызывает UE_LOGF(LogContextualAnim, Verbose, "%-21ls UContextualAnimSceneActorComponent::LateJoinContextualAnimScene Owner: %ls Bindings Id: %d Asset: %ls. Requester: %ls Role: %ls", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), Bindings.GetID(), *GetNameSafe(Bindings.GetSceneAsset()), *GetNameSafe(Actor), *Role.ToString())
292 Объявляет — const int32 SectionIdx = 0;
293 Объявляет — const int32 AnimSetIdx = 0;
296 Если (!IsValid(Actor) || !Bindings.BindActorToRole(*Actor, Role, SectionIdx, AnimSetIdx))
298   Вызывает UE_LOGF(LogContextualAnim, Warning, "%-21ls UContextualAnimSceneActorComponent::LateJoinContextualAnimScene Failed. Reason: Adding %ls to the bindings for role: %ls failed!", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(Actor), *Role.ToString())
301   Возвращает false
305 Перебор — for (const FContextualAnimSceneBinding& OtherBinding : Bindings)
307   Если (OtherBinding.GetActor() != GetOwner() && OtherBinding.GetActor() != Actor)
309     Если (UContextualAnimSceneActorComponent* Comp = OtherBinding.GetSceneActorComponent())
311       Вызывает Comp->Bindings.BindActorToRole(*Actor, Role, SectionIdx, AnimSetIdx)
316 Объявляет — TArray<FContextualAnimWarpPoint> WarpPoints;
317 Вызывает CalculateWarpPointsForBindings(Bindings, SectionIdx, AnimSetIdx, WarpPoints)
320 Если (const FContextualAnimSceneBinding* Binding = Bindings.FindBindingByActor(Actor))
322   Если (UContextualAnimSceneActorComponent* Comp = Binding->GetSceneActorComponent())
324     Вызывает Comp->LateJoinScene(Bindings, SectionIdx, AnimSetIdx, WarpPoints, ExternalWarpTargets)
329 Записывает в RepLateJoinData.Actor значение Actor
330 Записывает в RepLateJoinData.Role значение Role
331 Записывает в RepLateJoinData.WarpPoints значение MoveTemp(WarpPoints)
332 Записывает в RepLateJoinData.ExternalWarpTargets значение ExternalWarpTargets
333 Вызывает RepLateJoinData.IncrementRepCounter()
334 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UContextualAnimSceneActorComponent, RepLateJoinData, this)
335 Вызывает GetOwner()->ForceNetUpdate()
337 Возвращает true
```

<a id="sym-211658"></a>

## UContextualAnimSceneActorComponent::LateJoinScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 340 · function

```
void UContextualAnimSceneActorComponent::LateJoinScene(const FContextualAnimSceneBindings & InBindings,int32 SectionIdx,int32 AnimSetIdx,const TArray<FContextualAnimWarpPoint> & WarpPoints,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

AST · строки 340–375

```
342 Если (Bindings.IsValid())
344   Вызывает UE_LOGF(LogContextualAnim, Verbose, "%-21ls UContextualAnimSceneActorComponent::LateJoinScene Actor: %ls Bindings Id: %d Asset: %ls. Leaving current scene", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), Bindings.GetID(), *GetNameSafe(Bindings.GetSceneAsset()))
347   Вызывает LeaveScene()
350 Если (const FContextualAnimSceneBinding* Binding = InBindings.FindBindingByActor(GetOwner()))
352   Вызывает UE_LOGF(LogContextualAnim, Verbose, "%-21ls UContextualAnimSceneActorComponent::LateJoinScene Actor: %ls Role: %ls Bindings Id: %d Asset: %ls", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), *InBindings.GetRoleFromBinding(*Binding).ToString(), InBindings.GetID(), *GetNameSafe(InBindings.GetSceneAsset()))
355   Записывает в Bindings значение InBindings
357   Объявляет — const FContextualAnimTrack* AnimTrack = Bindings.GetSceneAsset()->GetAnimTrack(SectionIdx, AnimSetIdx, Bindings.GetRoleFromBinding(*Binding));
358   Вызывает check(AnimTrack)
361   Объявляет — UAnimSequenceBase* AnimSequence = Binding->GetAnimation();
363   Вызывает PlayAnimation_Internal(AnimSequence, 0.f, false)
365   Вызывает AddOrUpdateWarpTargets(SectionIdx, AnimSetIdx, WarpPoints, ExternalWarpTargets)
367   Вызывает SetCollisionState(*Binding)
369   Вызывает SetMovementState(*Binding, *AnimTrack)
371   Вызывает OnLateJoinScene(*Binding, SectionIdx, AnimSetIdx)
373   Вызывает OnJoinedSceneDelegate.Broadcast(this)
```

<a id="sym-211659"></a>

## UContextualAnimSceneActorComponent::OnLateJoinScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 377 · function

```
void UContextualAnimSceneActorComponent::OnLateJoinScene(const FContextualAnimSceneBinding & Binding,int32 SectionIdx,int32 AnimSetIdx)
```

AST · строки 377–380

```
378 Пустое тело функции.
```

<a id="sym-211660"></a>

## UContextualAnimSceneActorComponent::OnRep_LateJoinData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 382 · function

```
void UContextualAnimSceneActorComponent::OnRep_LateJoinData()
```

AST · строки 382–441

```
386 Вызывает UE_LOGF(LogContextualAnim, Verbose, "%-21ls UContextualAnimSceneActorComponent::OnRep_LateJoinData Owner: %ls Bindings Id: %d Asset: %ls. Requester: %ls Role: %ls RepCounter: %d", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), Bindings.GetID(), *GetNameSafe(Bindings.GetSceneAsset()), *GetNameSafe(RepLateJoinData.Actor.Get()), *RepLateJoinData.Role.ToString(), RepLateJoinData.RepCounter)
390 Если (!RepLateJoinData.IsValid())
392   Завершает вызов без значения
395 Если (!Bindings.IsValid())
397   Вызывает UE_LOGF(LogContextualAnim, Warning, "%-21ls UContextualAnimSceneActorComponent::OnRep_LateJoinData Invalid Bindings", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()))
398   Завершает вызов без значения
401 Объявляет — AActor* Actor = RepLateJoinData.Actor.Get();
402 Если (Actor == nullptr)
404   Вызывает UE_LOGF(LogContextualAnim, Warning, "%-21ls UContextualAnimSceneActorComponent::OnRep_LateJoinData Invalid Actor in RepLateJoinData", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()))
405   Завершает вызов без значения
408 Объявляет — const FName Role = RepLateJoinData.Role;
409 Объявляет — const int32 SectionIdx = 0;
410 Объявляет — const int32 AnimSetIdx = 0;
413 Если (!IsValid(Actor) || !Bindings.BindActorToRole(*Actor, Role, SectionIdx, AnimSetIdx))
415   Вызывает UE_LOGF(LogContextualAnim, Warning, "%-21ls UContextualAnimSceneActorComponent::OnRep_LateJoinData Failed. Reason: Adding %ls to the bindings for role: %ls failed!", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(Actor), *Role.ToString())
418   Завершает вызов без значения
422 Перебор — for (const FContextualAnimSceneBinding& OtherBinding : Bindings)
424   Если (OtherBinding.GetActor() != GetOwner() && OtherBinding.GetActor() != Actor)
426     Если (UContextualAnimSceneActorComponent* Comp = OtherBinding.GetSceneActorComponent())
428       Вызывает Comp->Bindings.BindActorToRole(*Actor, Role, SectionIdx, AnimSetIdx)
434 Если (const FContextualAnimSceneBinding* Binding = Bindings.FindBindingByActor(Actor))
436   Если (UContextualAnimSceneActorComponent* Comp = Binding->GetSceneActorComponent())
438     Вызывает Comp->LateJoinScene(Bindings, SectionIdx, AnimSetIdx, RepLateJoinData.WarpPoints, RepLateJoinData.ExternalWarpTargets)
```

<a id="sym-211661"></a>

## UContextualAnimSceneActorComponent::TransitionContextualAnimScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 443 · function

```
bool UContextualAnimSceneActorComponent::TransitionContextualAnimScene(FName SectionName,int32 AnimSetIdx,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

AST · строки 443–492

```
445 Если (!GetOwner()->HasAuthority())
447   Возвращает false
452 Если (const FContextualAnimSceneBinding* Leader = Bindings.GetSyncLeader())
454   Если (Leader->GetActor() != GetOwner())
456     Если (UContextualAnimSceneActorComponent* Comp = Leader->GetSceneActorComponent())
458       Возвращает Comp->TransitionContextualAnimScene(SectionName, AnimSetIdx, ExternalWarpTargets)
463 Если (const FContextualAnimSceneBinding* OwnerBinding = Bindings.FindBindingByActor(GetOwner()))
465   Объявляет — const int32 SectionIdx = Bindings.GetSceneAsset()->GetSectionIndex(SectionName);
466   Если (SectionIdx != INDEX_NONE)
468     Вызывает UE_LOGF(LogContextualAnim, Verbose, "%-21ls UContextualAnimSceneActorComponent::TransitionTo Actor: %ls SectionName: %ls", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), *SectionName.ToString())
472     Объявляет — TArray<FContextualAnimWarpPoint> WarpPoints;
473     Вызывает CalculateWarpPointsForBindings(Bindings, SectionIdx, AnimSetIdx, WarpPoints)
475     Вызывает HandleTransitionEveryone(SectionIdx, AnimSetIdx, WarpPoints, ExternalWarpTargets)
477     Записывает в RepTransitionData.Id значение Bindings.GetID()
478     Записывает в RepTransitionData.SectionIdx значение SectionIdx
479     Записывает в RepTransitionData.AnimSetIdx значение AnimSetIdx
480     Записывает в RepTransitionData.bStopEveryone значение false
481     Записывает в RepTransitionData.WarpPoints значение MoveTemp(WarpPoints)
482     Записывает в RepTransitionData.ExternalWarpTargets значение ExternalWarpTargets
483     Вызывает RepTransitionData.IncrementRepCounter()
484     Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UContextualAnimSceneActorComponent, RepTransitionData, this)
485     Вызывает GetOwner()->ForceNetUpdate()
487     Возвращает true
491 Возвращает false
```

<a id="sym-211662"></a>

## UContextualAnimSceneActorComponent::TransitionContextualAnimScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 494 · function

```
bool UContextualAnimSceneActorComponent::TransitionContextualAnimScene(FName SectionName,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

AST · строки 494–521

```
496 Если (!Bindings.IsValid())
498   Вызывает UE_LOGF(LogContextualAnim, Warning, "%-21ls UContextualAnimSceneActorComponent::TransitionContextualAnimScene Invalid Bindings", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()))
499   Возвращает false
502 Объявляет — const int32 SectionIdx = Bindings.GetSceneAsset()->GetSectionIndex(SectionName);
503 Если (SectionIdx == INDEX_NONE)
505   Вызывает UE_LOGF(LogContextualAnim, Warning, "%-21ls UContextualAnimSceneActorComponent::TransitionContextualAnimScene. Invalid SectionName. Actor: %ls SectionName: %ls", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), *SectionName.ToString())
508   Возвращает false
511 Объявляет — const int32 AnimSetIdx = Bindings.FindAnimSetForTransitionTo(SectionIdx);
512 Если (AnimSetIdx == INDEX_NONE)
514   Вызывает UE_LOGF(LogContextualAnim, Warning, "%-21ls UContextualAnimSceneActorComponent::TransitionContextualAnimScene. Can't find AnimSet. Actor: %ls SectionName: %ls", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), *SectionName.ToString())
517   Возвращает false
520 Возвращает TransitionContextualAnimScene(SectionName, AnimSetIdx, ExternalWarpTargets)
```

<a id="sym-211663"></a>

## UContextualAnimSceneActorComponent::HandleTransitionEveryone

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 523 · function

```
void UContextualAnimSceneActorComponent::HandleTransitionEveryone(int32 NewSectionIdx,int32 NewAnimSetIdx,const TArray<FContextualAnimWarpPoint> & WarpPoints,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

AST · строки 523–540

```
527 Вызывает HandleTransitionSelf(NewSectionIdx, NewAnimSetIdx, WarpPoints, ExternalWarpTargets)
530 Перебор — for (const FContextualAnimSceneBinding& Binding : Bindings)
532   Если (Binding.GetActor() != GetOwner())
534     Если (UContextualAnimSceneActorComponent* Comp = Binding.GetSceneActorComponent())
536       Вызывает Comp->HandleTransitionSelf(NewSectionIdx, NewAnimSetIdx, WarpPoints, ExternalWarpTargets)
```

<a id="sym-211664"></a>

## UContextualAnimSceneActorComponent::HandleTransitionSelf

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 542 · function

```
void UContextualAnimSceneActorComponent::HandleTransitionSelf(int32 NewSectionIdx,int32 NewAnimSetIdx,const TArray<FContextualAnimWarpPoint> & WarpPoints,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

AST · строки 542–574

```
544 Если (!Bindings.IsValid())
546   Вызывает UE_LOGF(LogContextualAnim, Warning, "%-21ls UContextualAnimSceneActorComponent::HandleTransitionSelf Invalid Bindings. Actor: %ls NewSectionIdx: %d NewAnimSetIdx: %d", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), NewSectionIdx, NewAnimSetIdx)
548   Завершает вызов без значения
552 Вызывает Bindings.TransitionTo(NewSectionIdx, NewAnimSetIdx)
555 Объявляет — const FContextualAnimSceneBinding& Binding = *Bindings.FindBindingByActor(GetOwner());
556 Объявляет — UAnimSequenceBase* AnimationSequence = Binding.GetAnimation();
557 Вызывает PlayAnimation_Internal(AnimationSequence, 0.f, Bindings.ShouldBindingSyncAnimation(Binding))
559 Вызывает AddOrUpdateWarpTargets(NewSectionIdx, NewAnimSetIdx, WarpPoints, ExternalWarpTargets)
561 Объявляет — const FContextualAnimTrack& AnimTrack = Bindings.GetAnimTrackFromBinding(Binding);
562 Если (AnimTrack.bChangeMovementMode)
564   Если (UCharacterMovementComponent* MovementComp = Binding.GetCharacterMovementComponent())
566     Если (MovementComp->MovementMode != AnimTrack.MovementMode)
568       Вызывает MovementComp->SetMovementMode(AnimTrack.MovementMode)
573 Вызывает OnTransitionScene(Binding, NewSectionIdx, NewAnimSetIdx)
```

<a id="sym-211665"></a>

## UContextualAnimSceneActorComponent::OnTransitionScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 576 · function

```
void UContextualAnimSceneActorComponent::OnTransitionScene(const FContextualAnimSceneBinding & Binding,int32 NewSectionIdx,int32 NewAnimSetIdx)
```

AST · строки 576–579

```
577 Пустое тело функции.
```

<a id="sym-211666"></a>

## UContextualAnimSceneActorComponent::TransitionSingleActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 581 · function

```
bool UContextualAnimSceneActorComponent::TransitionSingleActor(int32 SectionIdx,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

AST · строки 581–599

```
583 Если (!Bindings.IsValid())
585   Вызывает UE_LOGF(LogContextualAnim, Warning, "%-21ls UContextualAnimSceneActorComponent::TransitionSingleActor Invalid Bindings", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()))
586   Возвращает false
589 Объявляет — const int32 AnimSetIdx = Bindings.FindAnimSetForTransitionTo(SectionIdx);
590 Если (AnimSetIdx == INDEX_NONE)
592   Вызывает UE_LOGF(LogContextualAnim, Warning, "%-21ls UContextualAnimSceneActorComponent::TransitionSingleActor. Can't find AnimSet. Actor: %ls SectionIdx: %d", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), SectionIdx)
595   Возвращает false
598 Возвращает TransitionSingleActor(SectionIdx, AnimSetIdx, ExternalWarpTargets)
```

<a id="sym-211667"></a>

## UContextualAnimSceneActorComponent::TransitionSingleActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 601 · function

```
bool UContextualAnimSceneActorComponent::TransitionSingleActor(int32 SectionIdx,int32 AnimSetIdx,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

AST · строки 601–660

```
603 Если (!GetOwner()->HasAuthority())
605   Возвращает false
608 Если (FContextualAnimSceneBinding* OwnerBinding = Bindings.FindBindingByActor(GetOwner()))
610   Если (const UContextualAnimSceneAsset* Asset = Bindings.GetSceneAsset())
612     Объявляет — const FContextualAnimTrack* AnimTrack = Asset->GetAnimTrack(SectionIdx, AnimSetIdx, Bindings.GetRoleFromBinding(*OwnerBinding));
613     Если (AnimTrack && AnimTrack->Animation)
616       Вызывает UE_LOGF(LogContextualAnim, Verbose, "%-21ls UContextualAnimSceneActorComponent::TransitionSingleActor Actor: %ls SectionIdx: %d AnimSetIdx: %d", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), SectionIdx, AnimSetIdx)
619       Вызывает OwnerBinding->SetAnimTrack(*AnimTrack)
620       Вызывает Bindings.UpdateBindingOverridesIfNeeded()
623       Объявляет — TArray<FContextualAnimWarpPoint> WarpPoints;
624       Вызывает CalculateWarpPointsForBindings(Bindings, SectionIdx, AnimSetIdx, WarpPoints)
626       Объявляет — UAnimSequenceBase* AnimationSequence = OwnerBinding->GetAnimation();
627       Вызывает PlayAnimation_Internal(AnimationSequence, 0.f, false)
629       Вызывает AddOrUpdateWarpTargets(SectionIdx, AnimSetIdx, WarpPoints, ExternalWarpTargets)
631       Если (AnimTrack->bChangeMovementMode)
633         Если (UCharacterMovementComponent* MovementComp = OwnerBinding->GetCharacterMovementComponent())
635           Если (MovementComp->MovementMode != AnimTrack->MovementMode)
637             Вызывает MovementComp->SetMovementMode(AnimTrack->MovementMode)
642       Вызывает OnTransitionSingleActor(*OwnerBinding, SectionIdx, AnimSetIdx)
644       Записывает в RepTransitionSingleActorData.Id значение Bindings.GetID()
645       Записывает в RepTransitionSingleActorData.SectionIdx значение SectionIdx
646       Записывает в RepTransitionSingleActorData.AnimSetIdx значение AnimSetIdx
647       Записывает в RepTransitionSingleActorData.bStopEveryone значение false
648       Записывает в RepTransitionSingleActorData.WarpPoints значение MoveTemp(WarpPoints)
649       Записывает в RepTransitionSingleActorData.ExternalWarpTargets значение ExternalWarpTargets
650       Вызывает RepTransitionSingleActorData.IncrementRepCounter()
651       Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UContextualAnimSceneActorComponent, RepTransitionSingleActorData, this)
652       Вызывает GetOwner()->ForceNetUpdate()
654       Возвращает true
659 Возвращает false
```

<a id="sym-211668"></a>

## UContextualAnimSceneActorComponent::OnTransitionSingleActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 662 · function

```
void UContextualAnimSceneActorComponent::OnTransitionSingleActor(const FContextualAnimSceneBinding & Binding,int32 NewSectionIdx,int32 NewAnimSetIdx)
```

AST · строки 662–665

```
663 Пустое тело функции.
```

<a id="sym-211669"></a>

## UContextualAnimSceneActorComponent::OnRep_RepTransitionSingleActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 667 · function

```
void UContextualAnimSceneActorComponent::OnRep_RepTransitionSingleActor()
```

AST · строки 667–741

```
669 Вызывает UE_LOGF(LogContextualAnim, Verbose, "%-21ls UContextualAnimSceneActorComponent::OnRep_RepTransitionSingleActor Owner: %ls Id: %d RepCounter: %d SectionIdx: %d AnimSetIdx: %d Current Bindings ID: %d", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), RepTransitionSingleActorData.Id, RepTransitionSingleActorData.RepCounter, RepTransitionSingleActorData.SectionIdx, RepTransitionSingleActorData.AnimSetIdx, Bindings.IsValid() ? Bindings.GetID() : -1)
673 Если (!RepTransitionSingleActorData.IsValid())
675   Завершает вызов без значения
678 Если (FContextualAnimSceneBinding* OwnerBinding = Bindings.FindBindingByActor(GetOwner()))
680   Если (RepTransitionSingleActorData.SectionIdx != MAX_uint8 && RepTransitionSingleActorData.AnimSetIdx != MAX_uint8)
682     Если (const UContextualAnimSceneAsset* Asset = Bindings.GetSceneAsset())
684       Объявляет — const FContextualAnimTrack* AnimTrack = Asset->GetAnimTrack(RepTransitionSingleActorData.SectionIdx, RepTransitionSingleActorData.AnimSetIdx, Bindings.GetRoleFromBinding(*OwnerBinding));
685       Если (AnimTrack)
687         Вызывает OwnerBinding->SetAnimTrack(*AnimTrack)
688         Вызывает Bindings.UpdateBindingOverridesIfNeeded()
690         Объявляет — UAnimSequenceBase* TrackAnimationSequence = OwnerBinding->GetAnimation();
691         Вызывает PlayAnimation_Internal(TrackAnimationSequence, 0.f, false)
693         Вызывает AddOrUpdateWarpTargets(RepTransitionSingleActorData.SectionIdx, RepTransitionSingleActorData.AnimSetIdx, RepTransitionSingleActorData.WarpPoints, RepTransitionSingleActorData.ExternalWarpTargets)
695         Если (AnimTrack->bChangeMovementMode)
697           Если (UCharacterMovementComponent* MovementComp = OwnerBinding->GetCharacterMovementComponent())
699             Если (MovementComp->MovementMode != AnimTrack->MovementMode)
701               Вызывает MovementComp->SetMovementMode(AnimTrack->MovementMode)
706         Вызывает OnTransitionSingleActor(*OwnerBinding, RepTransitionSingleActorData.SectionIdx, RepTransitionSingleActorData.AnimSetIdx)
710   Иначе
716     Если (RepTransitionSingleActorData.Id == Bindings.GetID())
719       Если (RepTransitionSingleActorData.bStopEveryone)
723         Объявляет — FContextualAnimSceneBindings TempBindings = Bindings;
725         Перебор — for (const FContextualAnimSceneBinding& OtherBinding : TempBindings)
727           Если (OtherBinding.GetActor() != GetOwner())
729             Если (UContextualAnimSceneActorComponent* Comp = OtherBinding.GetSceneActorComponent())
731               Вызывает Comp->LeaveScene()
737       Вызывает LeaveScene()
```

<a id="sym-211670"></a>

## UContextualAnimSceneActorComponent::StartContextualAnimScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 743 · function

```
bool UContextualAnimSceneActorComponent::StartContextualAnimScene(const FContextualAnimSceneBindings & InBindings)
```

Возвращает результат StartContextualAnimScene с аргументами InBindings, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–746

```
745 Возвращает StartContextualAnimScene(InBindings, {})
```

<a id="sym-211671"></a>

## UContextualAnimSceneActorComponent::LateJoinContextualAnimScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 748 · function

```
bool UContextualAnimSceneActorComponent::LateJoinContextualAnimScene(AActor * Actor,FName Role)
```

Возвращает результат LateJoinContextualAnimScene с аргументами Actor, Role, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 748–751

```
750 Возвращает LateJoinContextualAnimScene(Actor, Role, {})
```

<a id="sym-211672"></a>

## UContextualAnimSceneActorComponent::TransitionContextualAnimScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 753 · function

```
bool UContextualAnimSceneActorComponent::TransitionContextualAnimScene(FName SectionName)
```

Возвращает результат TransitionContextualAnimScene с аргументами SectionName, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 753–756

```
755 Возвращает TransitionContextualAnimScene(SectionName, {})
```

<a id="sym-211673"></a>

## UContextualAnimSceneActorComponent::TransitionContextualAnimSceneToSpecificSet

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 758 · function

```
bool UContextualAnimSceneActorComponent::TransitionContextualAnimSceneToSpecificSet(FName SectionName,int32 AnimSetIdx)
```

Возвращает результат TransitionContextualAnimScene с аргументами SectionName, AnimSetIdx, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 758–761

```
760 Возвращает TransitionContextualAnimScene(SectionName, AnimSetIdx, {})
```

<a id="sym-211674"></a>

## UContextualAnimSceneActorComponent::TransitionSingleActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 763 · function

```
bool UContextualAnimSceneActorComponent::TransitionSingleActor(int32 SectionIdx,int32 AnimSetIdx)
```

Возвращает результат TransitionSingleActor с аргументами SectionIdx, AnimSetIdx, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 763–766

```
765 Возвращает TransitionSingleActor(SectionIdx, AnimSetIdx, {})
```

<a id="sym-211675"></a>

## UContextualAnimSceneActorComponent::FindIdealStartTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 768 · function

```
float UContextualAnimSceneActorComponent::FindIdealStartTime(const FContextualAnimSceneBindings & InBindings,const FContextualAnimSceneBinding & Binding,const TArray<FContextualAnimWarpPoint> & WarpPoints) const
```

AST · строки 768–834

```
770 Объявляет — float IdealStartTime = 0.f;
772 Объявляет — const UContextualAnimSceneAsset* Asset = InBindings.GetSceneAsset();
773 Если (Asset && Binding.GetAnimation() && WarpPoints.Num() > 0)
777   Объявляет — float WarpStartTime, WarpEndTime;
778   Объявляет — FName WarpTargetName = UContextualAnimUtilities::GetStartAndEndTimeForWarpSection(Binding.GetAnimation(), 0, WarpStartTime, WarpEndTime);
781   Объявляет — const FContextualAnimWarpPoint* WarpPoint = WarpPoints.FindByPredicate([WarpTargetName](const FContextualAnimWarpPoint& Item) { return Item.Name == WarpTargetName; });
782   Если (WarpPoint == nullptr)
784     Вызывает UE_LOGF(LogContextualAnim, Verbose, "FindIdealStartTime: No warp point found for WarpTargetName: %ls Actor: %ls Animation: %ls", *WarpTargetName.ToString(), *GetNameSafe(GetOwner()), *GetNameSafe(Binding.GetAnimation()))
786     Возвращает IdealStartTime
790   Объявляет — const float MaxSearchTime = WarpEndTime - Asset->GetFindIdealStartTimeMargin();
791   Если (MaxSearchTime <= 0.f)
793     Возвращает IdealStartTime
797   Объявляет — const FVector AnimStartLocation = Asset->GetAlignmentTransform(Binding, InBindings, WarpTargetName, 0.f).GetLocation();
798   Объявляет — const FVector AnimSyncLocation = Asset->GetAlignmentTransform(Binding, InBindings, WarpTargetName, WarpEndTime).GetLocation();
801   Объявляет — const FVector ActorLocationRelative = GetOwner()->GetActorTransform().GetRelativeTransform(WarpPoint->Transform).GetLocation();
804   Объявляет — const float PerfectDistSq = FVector::DistSquared2D(AnimStartLocation, AnimSyncLocation);
807   Объявляет — const float ActualDistSq = FVector::DistSquared2D(ActorLocationRelative, AnimSyncLocation);
811   Если (ActualDistSq < PerfectDistSq)
813     Объявляет — const float SampleInterval = 1.f / 30.f;
815     Цикл — for (float Time = 0.f; Time <= MaxSearchTime; Time += SampleInterval)
817       Объявляет — const FVector FrameLocation = Asset->GetAlignmentTransform(Binding, InBindings, WarpPoint->Name, Time).GetLocation();
818       Объявляет — const float FrameDistSq = FVector::DistSquared2D(FrameLocation, AnimSyncLocation);
820       Если (FrameDistSq <= ActualDistSq)
822         Записывает в IdealStartTime значение Time
823         Выходит из ближайшего цикла или switch — break;
828   Вызывает UE_LOGF(LogContextualAnim, Verbose, "IdealStartTime: %.3f (MaxSearch: %.3f) ActualDist: %.1f PerfectDist: %.1f Actor: %ls Animation: %ls AnimStartLoc: %ls AnimSyncLoc: %ls ActorLocRelative: %ls", IdealStartTime, MaxSearchTime, FMath::Sqrt(ActualDistSq), FMath::Sqrt(PerfectDistSq), *GetNameSafe(GetOwner()), *GetNameSafe(Binding.GetAnimation()), *AnimStartLocation.ToString(), *AnimSyncLocation.ToString(), *ActorLocationRelative.ToString())
833 Возвращает IdealStartTime
```

<a id="sym-211676"></a>

## UContextualAnimSceneActorComponent::FindIdealStartTime::__anon4c1cd0af0102

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 781 · function

```
UContextualAnimSceneActorComponent::FindIdealStartTime::__anon4c1cd0af0102(const FContextualAnimWarpPoint& Item)
```

Лямбда AST · строки 781–781

```
781 Захват лямбды — [WarpTargetName]
781 Возвращает Item.Name == WarpTargetName
```

<a id="sym-211677"></a>

## UContextualAnimSceneActorComponent::StartContextualAnimScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 836 · function

```
bool UContextualAnimSceneActorComponent::StartContextualAnimScene(const FContextualAnimSceneBindings & InBindings,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

AST · строки 836–894

```
838 Вызывает UE_LOGF(LogContextualAnim, Verbose, "%-21ls UContextualAnimSceneActorComponent::StartContextualAnim Actor: %ls", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()))
841 Объявляет — const FContextualAnimSceneBinding* OwnerBinding = InBindings.FindBindingByActor(GetOwner());
842 Если (ensureAlways(OwnerBinding))
844   Если (GetOwner()->HasAuthority())
850     Объявляет — TArray<FContextualAnimWarpPoint> WarpPoints;
851     Вызывает CalculateWarpPointsForBindings(InBindings, OwnerBinding->GetSectionIdx(), OwnerBinding->GetAnimSetIdx(), WarpPoints)
855     Объявляет — float IdealStartTime = 0.f;
856     Объявляет — const UContextualAnimSceneAsset* Asset = InBindings.GetSceneAsset();
857     Если (Asset && Asset->ShouldFindIdealAnimStartTime())
859       Записывает в IdealStartTime значение FindIdealStartTime(InBindings, *OwnerBinding, WarpPoints)
862     Вызывает JoinScene(InBindings, WarpPoints, ExternalWarpTargets, IdealStartTime)
864     Перебор — for (const FContextualAnimSceneBinding& Binding : InBindings)
866       Если (Binding.GetActor() != GetOwner())
868         Если (UContextualAnimSceneActorComponent* Comp = Binding.GetSceneActorComponent())
870           Вызывает Comp->JoinScene(InBindings, WarpPoints, ExternalWarpTargets, IdealStartTime)
875     Записывает в RepBindings.Bindings значение InBindings
876     Записывает в RepBindings.WarpPoints значение MoveTemp(WarpPoints)
877     Записывает в RepBindings.ExternalWarpTargets значение ExternalWarpTargets
878     Записывает в RepBindings.StartTime значение IdealStartTime
879     Вызывает RepBindings.IncrementRepCounter()
881     Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UContextualAnimSceneActorComponent, RepBindings, this)
882     Вызывает GetOwner()->ForceNetUpdate()
884     Возвращает true
886   Иначе
886     Если (GetOwner()->GetLocalRole() == ROLE_AutonomousProxy)
888       Вызывает ServerStartContextualAnimScene(InBindings)
889       Возвращает true
893 Возвращает false
```

<a id="sym-211678"></a>

## UContextualAnimSceneActorComponent::ServerStartContextualAnimScene_Implementation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 896 · function

```
void UContextualAnimSceneActorComponent::ServerStartContextualAnimScene_Implementation(const FContextualAnimSceneBindings & InBindings)
```

Передаёт управление StartContextualAnimScene с аргументами InBindings, {}. Сам вызов записан как отдельная инструкция.

AST · строки 896–899

```
898 Вызывает StartContextualAnimScene(InBindings, {})
```

<a id="sym-211679"></a>

## UContextualAnimSceneActorComponent::ServerStartContextualAnimScene_Validate

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 901 · function

```
bool UContextualAnimSceneActorComponent::ServerStartContextualAnimScene_Validate(const FContextualAnimSceneBindings & InBindings)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 901–904

```
903 Возвращает true
```

<a id="sym-211680"></a>

## UContextualAnimSceneActorComponent::EarlyOutContextualAnimScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 906 · function

```
void UContextualAnimSceneActorComponent::EarlyOutContextualAnimScene(bool bStopEveryone)
```

AST · строки 906–970

```
908 Если (const FContextualAnimSceneBinding* Binding = Bindings.FindBindingByActor(GetOwner()))
910   Объявляет — const UAnimInstance* AnimInstance = Binding->GetAnimInstance();
911   Объявляет — const UAnimMontage* ActiveMontage = AnimInstance ? AnimInstance->GetCurrentActiveMontage() : nullptr;
912   Вызывает UE_LOGF(LogContextualAnim, Verbose, "%-21ls UContextualAnimSceneActorComponent::EarlyOutContextualAnimScene Actor: %ls ActiveMontage: %ls bStopEveryone: %d", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), *GetNameSafe(ActiveMontage), bStopEveryone)
915   Если (Binding->GetAnimation() == ActiveMontage)
917     Объявляет — const uint8 BindingsId = Bindings.GetID();
920     Если (bStopEveryone)
924       Объявляет — FContextualAnimSceneBindings TempBindings = Bindings;
926       Перебор — for (const FContextualAnimSceneBinding& OtherBinding : TempBindings)
928         Если (OtherBinding.GetActor() != GetOwner())
930           Если (UContextualAnimSceneActorComponent* Comp = OtherBinding.GetSceneActorComponent())
932             Вызывает Comp->LeaveScene()
939     Вызывает LeaveScene()
942     Если (GetOwner()->HasAuthority())
944       Записывает в RepTransitionSingleActorData.Id значение BindingsId
945       Записывает в RepTransitionSingleActorData.SectionIdx значение MAX_uint8
946       Записывает в RepTransitionSingleActorData.AnimSetIdx значение MAX_uint8
947       Записывает в RepTransitionSingleActorData.bStopEveryone значение bStopEveryone
948       Вызывает RepTransitionSingleActorData.WarpPoints.Reset()
949       Вызывает RepTransitionSingleActorData.ExternalWarpTargets.Reset()
950       Вызывает RepTransitionSingleActorData.IncrementRepCounter()
952       Вызывает RepLateJoinData.Reset()
953       Вызывает RepTransitionData.Reset()
954       Вызывает RepBindings.Reset()
956       Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UContextualAnimSceneActorComponent, RepTransitionSingleActorData, this)
957       Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UContextualAnimSceneActorComponent, RepLateJoinData, this)
958       Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UContextualAnimSceneActorComponent, RepTransitionData, this)
959       Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UContextualAnimSceneActorComponent, RepBindings, this)
961       Вызывает GetOwner()->ForceNetUpdate()
964     Иначе
964       Если (GetOwner()->GetLocalRole() == ROLE_AutonomousProxy)
966         Вызывает ServerEarlyOutContextualAnimScene(bStopEveryone)
```

<a id="sym-211681"></a>

## UContextualAnimSceneActorComponent::ServerEarlyOutContextualAnimScene_Implementation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 972 · function

```
void UContextualAnimSceneActorComponent::ServerEarlyOutContextualAnimScene_Implementation(bool bStopEveryone)
```

Передаёт управление EarlyOutContextualAnimScene с аргументами bStopEveryone. Сам вызов записан как отдельная инструкция.

AST · строки 972–975

```
974 Вызывает EarlyOutContextualAnimScene(bStopEveryone)
```

<a id="sym-211682"></a>

## UContextualAnimSceneActorComponent::ServerEarlyOutContextualAnimScene_Validate

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 977 · function

```
bool UContextualAnimSceneActorComponent::ServerEarlyOutContextualAnimScene_Validate(bool bStopEveryone)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 977–980

```
979 Возвращает true
```

<a id="sym-211683"></a>

## UContextualAnimSceneActorComponent::OnRep_TransitionData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 982 · function

```
void UContextualAnimSceneActorComponent::OnRep_TransitionData()
```

AST · строки 982–1001

```
984 Вызывает UE_LOGF(LogContextualAnim, Verbose, "%-21ls UContextualAnimSceneActorComponent::OnRep_TransitionData Actor: %ls SectionIdx: %d AnimsetIdx: %d RepCounter: %d", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), RepTransitionData.SectionIdx, RepTransitionData.AnimSetIdx, RepTransitionData.RepCounter)
987 Если (!RepTransitionData.IsValid())
989   Завершает вызов без значения
992 Если (!Bindings.IsValid())
994   Вызывает UE_LOGF(LogContextualAnim, Warning, "%-21ls UContextualAnimSceneActorComponent::OnRep_TransitionData Actor: %ls Current bindings INVALID", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()))
997   Завершает вызов без значения
1000 Вызывает HandleTransitionEveryone(RepTransitionData.SectionIdx, RepTransitionData.AnimSetIdx, RepTransitionData.WarpPoints, RepTransitionData.ExternalWarpTargets)
```

<a id="sym-211684"></a>

## UContextualAnimSceneActorComponent::OnRep_Bindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1003 · function

```
void UContextualAnimSceneActorComponent::OnRep_Bindings()
```

AST · строки 1003–1044

```
1005 Вызывает UE_LOGF(LogContextualAnim, Verbose, "%-21ls UContextualAnimSceneActorComponent::OnRep_Bindings Actor: %ls Rep Bindings Id: %d RepCounter: %d Num: %d Current Bindings Id: %d Num: %d", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), RepBindings.Bindings.GetID(), RepBindings.RepCounter, RepBindings.Bindings.Num(), Bindings.GetID(), Bindings.Num())
1008 Если (!RepBindings.IsValid())
1010   Завершает вызов без значения
1014 Если (RepBindings.Bindings.IsValid())
1017   Вызывает RepBindings.Bindings.UpdateBindingOverridesIfNeeded()
1019   Объявляет — const FContextualAnimSceneBinding* OwnerBinding = RepBindings.Bindings.FindBindingByActor(GetOwner());
1020   Если (ensureAlways(OwnerBinding))
1023     Вызывает JoinScene(RepBindings.Bindings, RepBindings.WarpPoints, RepBindings.ExternalWarpTargets, RepBindings.StartTime)
1029     Перебор — for (const FContextualAnimSceneBinding& Binding : RepBindings.Bindings)
1031       Если (Binding.GetActor() != GetOwner())
1033         Объявляет — UContextualAnimSceneActorComponent* Comp = Binding.GetSceneActorComponent();
1035         Если (ensureMsgf(Comp, TEXT("%-21s UContextualAnimSceneActorComponent::OnRep_Bindings Actor: %s Current UContextualAnimSceneActorComponent INVALID"), *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(Binding.GetActor())))
1038           Вызывает Comp->JoinScene(RepBindings.Bindings, RepBindings.WarpPoints, RepBindings.ExternalWarpTargets, RepBindings.StartTime)
```

<a id="sym-211685"></a>

## UContextualAnimSceneActorComponent::SetIgnoreCollisionWithOtherActors

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1046 · function

```
void UContextualAnimSceneActorComponent::SetIgnoreCollisionWithOtherActors(bool bValue) const
```

AST · строки 1046–1058

```
1048 Объявляет — const AActor* OwnerActor = GetOwner();
1050 Перебор — for (const FContextualAnimSceneBinding& Binding : Bindings)
1052   Объявляет — AActor* OtherActor = Binding.GetActor();
1053   Если (OtherActor && OtherActor != OwnerActor)
1055     Вызывает SetIgnoreCollisionWithActor(*OtherActor, bValue)
```

<a id="sym-211686"></a>

## UContextualAnimSceneActorComponent::SetIgnoreCollisionWithActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1060 · function

```
void UContextualAnimSceneActorComponent::SetIgnoreCollisionWithActor(AActor & Actor,bool bValue) const
```

AST · строки 1060–1077

```
1062 Если (UPrimitiveComponent* RootPrimitiveComponent = Cast<UPrimitiveComponent>(GetOwner()->GetRootComponent()))
1064   Вызывает RootPrimitiveComponent->IgnoreActorWhenMoving(&Actor, bValue)
1068   Если (bValue)
1070     Вызывает Actor.OnEndPlay.AddUniqueDynamic(const_cast<UContextualAnimSceneActorComponent*>(this), &UContextualAnimSceneActorComponent::OnIgnoredActorEndPlay)
1072   Иначе
1074     Вызывает Actor.OnEndPlay.RemoveDynamic(this, &UContextualAnimSceneActorComponent::OnIgnoredActorEndPlay)
```

<a id="sym-211687"></a>

## UContextualAnimSceneActorComponent::OnIgnoredActorEndPlay

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1079 · function

```
void UContextualAnimSceneActorComponent::OnIgnoredActorEndPlay(AActor * InEndPlayActor,EEndPlayReason::Type EndPlayReason)
```

AST · строки 1079–1096

```
1081 Объявляет — AActor* OwnerActor = GetOwner();
1082 Если (!OwnerActor)
1084   Завершает вызов без значения
1087 Объявляет — UPrimitiveComponent* RootPrimitiveComponent = Cast<UPrimitiveComponent>(OwnerActor->GetRootComponent());
1088 Если (!RootPrimitiveComponent)
1090   Завершает вызов без значения
1095 Вызывает RootPrimitiveComponent->IgnoreActorWhenMoving(InEndPlayActor, false)
```

<a id="sym-211688"></a>

## UContextualAnimSceneActorComponent::SetCollisionState

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1098 · function

```
void UContextualAnimSceneActorComponent::SetCollisionState(const FContextualAnimSceneBinding & Binding)
```

AST · строки 1098–1137

```
1100 Если (const UContextualAnimSceneAsset* Asset = Bindings.GetSceneAsset())
1102   Объявляет — const TArray<FContextualAnimCollisionBehaviorParams>& CollisionBehaviorParams = Asset->GetCollisionBehaviors();
1103   Перебор — for (const FContextualAnimCollisionBehaviorParams& CollisionBehaviorParam : CollisionBehaviorParams)
1105     Если (CollisionBehaviorParam.CollisionBehavior == EContextualAnimCollisionBehavior::IgnoreActorWhenMoving)
1107       Вызывает SetIgnoreCollisionWithOtherActors(true)
1109     Иначе
1109       Если (CollisionBehaviorParam.CollisionBehavior == EContextualAnimCollisionBehavior::IgnoreChannels)
1111         Если (UPrimitiveComponent* RootPrimitiveComponent = Cast<UPrimitiveComponent>(GetOwner()->GetRootComponent()))
1113           Объявляет — const TArray<TEnumAsByte<ECollisionChannel>>& ChannelsToIgnore = CollisionBehaviorParam.GetCollisionChannelsToIgnoreForRole(Bindings.GetRoleFromBinding(Binding));
1114           Если (ChannelsToIgnore.Num() > 0)
1116             Вызывает CharacterPropertiesBackup.CollisionResponses.Reset(ChannelsToIgnore.Num())
1117             Перебор — for (ECollisionChannel Channel : ChannelsToIgnore)
1119               Объявляет — ECollisionResponse Response = RootPrimitiveComponent->GetCollisionResponseToChannel(Channel);
1120               Вызывает CharacterPropertiesBackup.CollisionResponses.Add(MakeTuple(Channel, Response))
1122               Вызывает RootPrimitiveComponent->SetCollisionResponseToChannel(Channel, ECR_Ignore)
1127       Иначе
1127         Если (CollisionBehaviorParam.CollisionBehavior == EContextualAnimCollisionBehavior::CollisionProfile)
1129           Если (UPrimitiveComponent* RootPrimitiveComponent = Cast<UPrimitiveComponent>(GetOwner()->GetRootComponent()))
1131             Записывает в CharacterPropertiesBackup.CollisionProfileResponses значение RootPrimitiveComponent->GetCollisionResponseToChannels()
1132             Вызывает RootPrimitiveComponent->SetCollisionProfileName(CollisionBehaviorParam.GetCollisionProfileNameForRole(Bindings.GetRoleFromBinding(Binding)).Name)
```

<a id="sym-211689"></a>

## UContextualAnimSceneActorComponent::RestoreCollisionState

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1139 · function

```
void UContextualAnimSceneActorComponent::RestoreCollisionState(const FContextualAnimSceneBinding & Binding)
```

AST · строки 1139–1175

```
1141 Если (const UContextualAnimSceneAsset* Asset = Bindings.GetSceneAsset())
1143   Объявляет — const TArray<FContextualAnimCollisionBehaviorParams>& CollisionBehaviorParams = Asset->GetCollisionBehaviors();
1144   Перебор — for (const FContextualAnimCollisionBehaviorParams& CollisionBehaviorParam : CollisionBehaviorParams)
1146     Если (CollisionBehaviorParam.CollisionBehavior == EContextualAnimCollisionBehavior::IgnoreActorWhenMoving)
1148       Вызывает SetIgnoreCollisionWithOtherActors(false)
1150     Иначе
1150       Если (CollisionBehaviorParam.CollisionBehavior == EContextualAnimCollisionBehavior::IgnoreChannels)
1152         Если (UPrimitiveComponent* RootPrimitiveComponent = Cast<UPrimitiveComponent>(GetOwner()->GetRootComponent()))
1154           Перебор — for (const TTuple<ECollisionChannel, ECollisionResponse>& Response : CharacterPropertiesBackup.CollisionResponses)
1156             Вызывает RootPrimitiveComponent->SetCollisionResponseToChannel(Response.Get<0>(), Response.Get<1>())
1159           Вызывает CharacterPropertiesBackup.CollisionResponses.Reset()
1162       Иначе
1162         Если (CollisionBehaviorParam.CollisionBehavior == EContextualAnimCollisionBehavior::CollisionProfile)
1164           Если (UPrimitiveComponent* RootPrimitiveComponent = Cast<UPrimitiveComponent>(GetOwner()->GetRootComponent()))
1166             Если (CharacterPropertiesBackup.CollisionProfileResponses.IsSet())
1168               Вызывает RootPrimitiveComponent->SetCollisionResponseToChannels(CharacterPropertiesBackup.CollisionProfileResponses.GetValue())
1169               Вызывает CharacterPropertiesBackup.CollisionProfileResponses.Reset()
```

<a id="sym-211690"></a>

## UContextualAnimSceneActorComponent::OnJoinedScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1177 · function

```
void UContextualAnimSceneActorComponent::OnJoinedScene(const FContextualAnimSceneBindings & InBindings)
```

AST · строки 1177–1180

```
1178 Пустое тело функции.
```

<a id="sym-211691"></a>

## UContextualAnimSceneActorComponent::OnLeftScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1182 · function

```
void UContextualAnimSceneActorComponent::OnLeftScene()
```

AST · строки 1182–1185

```
1183 Пустое тело функции.
```

<a id="sym-211692"></a>

## UContextualAnimSceneActorComponent::JoinScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1187 · function

```
void UContextualAnimSceneActorComponent::JoinScene(const FContextualAnimSceneBindings & InBindings,const TArray<FContextualAnimWarpPoint> WarpPoints,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets,float StartTime)
```

AST · строки 1187–1217

```
1189 Если (Bindings.IsValid())
1191   Вызывает LeaveScene()
1194 Если (const FContextualAnimSceneBinding* Binding = InBindings.FindBindingByActor(GetOwner()))
1196   Вызывает UE_LOGF(LogContextualAnim, Verbose, "%-21ls UContextualAnimSceneActorComponent::JoinScene Actor: %ls Role: %ls InBindings Id: %d Asset: %ls", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), *InBindings.GetRoleFromBinding(*Binding).ToString(), InBindings.GetID(), *GetNameSafe(InBindings.GetSceneAsset()))
1199   Вызывает AnimsPlayed.Reset()
1201   Записывает в Bindings значение InBindings
1203   Объявляет — UAnimSequenceBase* AnimationSequence = Binding->GetAnimation();
1204   Вызывает PlayAnimation_Internal(AnimationSequence, StartTime, Bindings.ShouldBindingSyncAnimation(*Binding))
1206   Вызывает AddOrUpdateWarpTargets(Binding->GetSectionIdx(), Binding->GetAnimSetIdx(), WarpPoints, ExternalWarpTargets)
1208   Вызывает SetCollisionState(*Binding)
1210   Объявляет — const FContextualAnimTrack& AnimTrack = Bindings.GetAnimTrackFromBinding(*Binding);
1211   Вызывает SetMovementState(*Binding, AnimTrack)
1213   Вызывает OnJoinScene(*Binding)
1215   Вызывает OnJoinedSceneDelegate.Broadcast(this)
```

<a id="sym-211693"></a>

## UContextualAnimSceneActorComponent::OnJoinScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1219 · function

```
void UContextualAnimSceneActorComponent::OnJoinScene(const FContextualAnimSceneBinding & Binding)
```

AST · строки 1219–1222

```
1220 Пустое тело функции.
```

<a id="sym-211694"></a>

## UContextualAnimSceneActorComponent::LeaveScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1224 · function

```
void UContextualAnimSceneActorComponent::LeaveScene()
```

AST · строки 1224–1295

```
1226 Если (const FContextualAnimSceneBinding* Binding = Bindings.FindBindingByActor(GetOwner()))
1228   Вызывает OnPreLeaveScene(*Binding)
1230   Вызывает UE_LOGF(LogContextualAnim, Verbose, "%-21ls UContextualAnimSceneActorComponent::LeaveScene Actor: %ls Role: %ls Current Bindings Id: %d Asset: %ls", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), *Bindings.GetRoleFromBinding(*Binding).ToString(), Bindings.GetID(), *GetNameSafe(Bindings.GetSceneAsset()))
1234   Если (OwnerAnimInstance.IsValid())
1236     Вызывает OwnerAnimInstance->OnMontageBlendingOut.RemoveDynamic(this, &UContextualAnimSceneActorComponent::OnMontageBlendingOut)
1237     Вызывает OwnerAnimInstance->OnPlayMontageNotifyBegin.RemoveDynamic(this, &UContextualAnimSceneActorComponent::OnPlayMontageNotifyBegin)
1240     Объявляет — const UAnimMontage* AnimMontage = OwnerAnimInstance->GetCurrentActiveMontage();
1241     Если (AnimMontage)
1243       Вызывает UE_LOGF(LogContextualAnim, VeryVerbose, "\t\t Stopping animation (%ls) from LeaveScene", *GetNameSafe(AnimMontage))
1244       Вызывает OwnerAnimInstance->Montage_Stop(AnimMontage->GetDefaultBlendOutTime())
1247     Вызывает OwnerAnimInstance.Reset()
1251   Объявляет — USkeletalMeshComponent* SkelMeshComp = Binding->GetSkeletalMeshComponent();
1252   Если (SkelMeshComp && SkelMeshComp->OnTickPose.IsBoundToObject(this))
1254     Вызывает SkelMeshComp->OnTickPose.RemoveAll(this)
1257   Вызывает RestoreCollisionState(*Binding)
1259   Вызывает RestoreMovementState(*Binding)
1261   Если (WarpTargetNamesCache.Num() > 0)
1263     Если (UMotionWarpingComponent* MotionWarpComp = Binding->GetMotionWarpingComponent())
1265       Вызывает MotionWarpComp->RemoveWarpTargets(WarpTargetNamesCache)
1268     Вызывает WarpTargetNamesCache.Reset()
1271   Вызывает IKTargets.Reset()
1275   Перебор — for (const FContextualAnimSceneBinding& OtherBinding : Bindings)
1277     Объявляет — AActor* OwnerActor = GetOwner();
1278     Если (OtherBinding.GetActor() != OwnerActor)
1280       Если (UContextualAnimSceneActorComponent* Comp = OtherBinding.GetSceneActorComponent())
1282         Вызывает Comp->OtherActorLeftScene(*OwnerActor)
1287   Вызывает OnLeaveScene(*Binding)
1289   Вызывает AnimsPlayed.Reset()
1291   Вызывает Bindings.Reset()
1293   Вызывает OnLeftSceneDelegate.Broadcast(this)
```

<a id="sym-211695"></a>

## UContextualAnimSceneActorComponent::OtherActorLeftScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1297 · function

```
void UContextualAnimSceneActorComponent::OtherActorLeftScene(AActor & Actor)
```

AST · строки 1297–1315

```
1299 Если (Bindings.IsValid())
1301   Если (const UContextualAnimSceneAsset* Asset = Bindings.GetSceneAsset())
1303     Объявляет — const TArray<FContextualAnimCollisionBehaviorParams>& CollisionBehaviorParams = Asset->GetCollisionBehaviors();
1304     Перебор — for (const FContextualAnimCollisionBehaviorParams& CollisionBehaviorParam : CollisionBehaviorParams)
1306       Если (CollisionBehaviorParam.CollisionBehavior == EContextualAnimCollisionBehavior::IgnoreActorWhenMoving)
1308         Вызывает SetIgnoreCollisionWithActor(Actor, false)
1312     Вызывает Bindings.RemoveActor(Actor)
```

<a id="sym-211696"></a>

## UContextualAnimSceneActorComponent::OnLeaveScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1317 · function

```
void UContextualAnimSceneActorComponent::OnLeaveScene(const FContextualAnimSceneBinding & Binding)
```

AST · строки 1317–1320

```
1318 Пустое тело функции.
```

<a id="sym-211697"></a>

## UContextualAnimSceneActorComponent::SetMovementState

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1322 · function

```
void UContextualAnimSceneActorComponent::SetMovementState(const FContextualAnimSceneBinding & Binding,const FContextualAnimTrack & AnimTrack)
```

AST · строки 1322–1386

```
1324 Если (UCharacterMovementComponent* MovementComp = Binding.GetCharacterMovementComponent())
1327   Записывает в CharacterPropertiesBackup.bSimulatePhysics значение MovementComp->UpdatedPrimitive && MovementComp->UpdatedPrimitive->IsSimulatingPhysics()
1330   Если (const UContextualAnimSceneAsset* Asset = Bindings.GetSceneAsset())
1332     Если (Asset->ShouldIgnoreClientMovementErrorChecksAndCorrection())
1334       Записывает в CharacterPropertiesBackup.bIgnoreClientMovementErrorChecksAndCorrection значение MovementComp->bIgnoreClientMovementErrorChecksAndCorrection
1335       Записывает в MovementComp->bIgnoreClientMovementErrorChecksAndCorrection значение true
1338     Если (Asset->ShouldDisableMovementReplicationForSimulatedProxy())
1340       Объявляет — AActor* OwnerActor = GetOwner();
1341       Если (OwnerActor && OwnerActor->HasAuthority() && OwnerActor->GetRemoteRole() == ROLE_SimulatedProxy)
1343         Записывает в CharacterPropertiesBackup.bReplicatingMovement значение OwnerActor->IsReplicatingMovement()
1344         Вызывает OwnerActor->SetReplicateMovement(false)
1349   Если (AnimTrack.bControlCharacterRotation)
1351     Записывает в CharacterPropertiesBackup.RotationProperties значение FCharacterRotationProperties()
1352     Записывает в CharacterPropertiesBackup.RotationProperties->bAllowPhysicsRotationDuringAnimRootMotion значение MovementComp->bAllowPhysicsRotationDuringAnimRootMotion
1353     Записывает в CharacterPropertiesBackup.RotationProperties->bUseControllerDesiredRotation значение MovementComp->bUseControllerDesiredRotation
1354     Записывает в CharacterPropertiesBackup.RotationProperties->bOrientRotationToMovement значение MovementComp->bOrientRotationToMovement
1357     Записывает в MovementComp->bAllowPhysicsRotationDuringAnimRootMotion значение false
1358     Записывает в MovementComp->bUseControllerDesiredRotation значение false
1359     Записывает в MovementComp->bOrientRotationToMovement значение false
1361   Иначе
1363     Вызывает CharacterPropertiesBackup.RotationProperties.Reset()
1366   Если (UPrimitiveComponent* const UpdatedPrimitive = MovementComp->UpdatedPrimitive)
1368     Вызывает UpdatedPrimitive->SetSimulatePhysics(false)
1371   Если (AnimTrack.bChangeMovementMode)
1373     Записывает в CharacterPropertiesBackup.MovementMode значение MovementComp->MovementMode
1374     Записывает в CharacterPropertiesBackup.CustomMovementMode значение MovementComp->CustomMovementMode
1375     Если (MovementComp->MovementMode != AnimTrack.MovementMode)
1377       Вызывает MovementComp->SetMovementMode(AnimTrack.MovementMode, AnimTrack.CustomMovementMode)
1380   Иначе
1382     Вызывает CharacterPropertiesBackup.MovementMode.Reset()
1383     Записывает в CharacterPropertiesBackup.CustomMovementMode значение 0
```

<a id="sym-211698"></a>

## UContextualAnimSceneActorComponent::RestoreMovementState

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1388 · function

```
void UContextualAnimSceneActorComponent::RestoreMovementState(const FContextualAnimSceneBinding & Binding)
```

AST · строки 1388–1439

```
1391 Если (UCharacterMovementComponent* MovementComp = Binding.GetCharacterMovementComponent())
1394   Если (const UContextualAnimSceneAsset* Asset = Bindings.GetSceneAsset())
1396     Если (Asset->ShouldIgnoreClientMovementErrorChecksAndCorrection())
1398       Записывает в MovementComp->bIgnoreClientMovementErrorChecksAndCorrection значение CharacterPropertiesBackup.bIgnoreClientMovementErrorChecksAndCorrection
1401     Если (Asset->ShouldDisableMovementReplicationForSimulatedProxy())
1403       Объявляет — AActor* OwnerActor = GetOwner();
1404       Если (OwnerActor && OwnerActor->HasAuthority() && OwnerActor->GetRemoteRole() == ROLE_SimulatedProxy)
1406         Вызывает OwnerActor->SetReplicateMovement(CharacterPropertiesBackup.bReplicatingMovement)
1411   Если (CharacterPropertiesBackup.RotationProperties.IsSet())
1413     Записывает в MovementComp->bAllowPhysicsRotationDuringAnimRootMotion значение CharacterPropertiesBackup.RotationProperties->bAllowPhysicsRotationDuringAnimRootMotion
1414     Записывает в MovementComp->bUseControllerDesiredRotation значение CharacterPropertiesBackup.RotationProperties->bUseControllerDesiredRotation
1415     Записывает в MovementComp->bOrientRotationToMovement значение CharacterPropertiesBackup.RotationProperties->bOrientRotationToMovement
1418   Если (CharacterPropertiesBackup.MovementMode.IsSet())
1420     Если ( (CharacterPropertiesBackup.MovementMode == MOVE_Walking || CharacterPropertiesBackup.MovementMode == MOVE_NavWalking) && (MovementComp->GetGroundMovementMode() == MOVE_Walking || MovementComp->GetGroundMovementMode() == MOVE_NavWalking))
1426       Вызывает MovementComp->SetMovementMode(MovementComp->GetGroundMovementMode(), CharacterPropertiesBackup.CustomMovementMode)
1428     Иначе
1428       Если (*CharacterPropertiesBackup.MovementMode)
1430         Вызывает MovementComp->SetMovementMode(*CharacterPropertiesBackup.MovementMode, CharacterPropertiesBackup.CustomMovementMode)
1434   Если (UPrimitiveComponent* const UpdatedPrimitive = MovementComp->UpdatedPrimitive)
1436     Вызывает UpdatedPrimitive->SetSimulatePhysics(CharacterPropertiesBackup.bSimulatePhysics)
```

<a id="sym-211699"></a>

## UContextualAnimSceneActorComponent::CanLeaveScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1441 · function

```
bool UContextualAnimSceneActorComponent::CanLeaveScene(const FContextualAnimSceneBinding & Binding)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1441–1444

```
1443 Возвращает true
```

<a id="sym-211700"></a>

## UContextualAnimSceneActorComponent::OnPreLeaveScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1446 · function

```
void UContextualAnimSceneActorComponent::OnPreLeaveScene(const FContextualAnimSceneBinding & Binding)
```

AST · строки 1446–1449

```
1447 Пустое тело функции.
```

<a id="sym-211701"></a>

## UContextualAnimSceneActorComponent::OnMontageBlendingOut

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1451 · function

```
void UContextualAnimSceneActorComponent::OnMontageBlendingOut(UAnimMontage * Montage,bool bInterrupted)
```

AST · строки 1451–1504

```
1453 Вызывает UE_LOGF(LogContextualAnim, Verbose, "%-21ls UContextualAnimSceneActorComponent::OnMontageBlendingOut Actor: %ls Montage: %ls bInterrupted: %d", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), *GetNameSafe(Montage), bInterrupted)
1456 Если (const FContextualAnimSceneBinding* Binding = Bindings.FindBindingByActor(GetOwner()))
1459   Объявляет — int32 NumAnimsRemoved = AnimsPlayed.RemoveSingleSwap(Montage);
1460   Если (NumAnimsRemoved > 0)
1462     Вызывает OnMontageBlendingOutDelegate.Broadcast(this, Montage, bInterrupted)
1465   Если (AnimsPlayed.Num() > 0)
1467     Вызывает UE_LOGF(LogContextualAnim, Verbose, "%-21ls \tUContextualAnimSceneActorComponent::OnMontageBlendingOut AnimsPlayed Num: %d", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), AnimsPlayed.Num())
1468     Завершает вызов без значения
1471   Если (!CanLeaveScene(*Binding))
1473     Вызывает UE_LOGF(LogContextualAnim, Verbose, "%-21ls \tUContextualAnimSceneActorComponent::OnMontageBlendingOut CanLeaveScene FALSE", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()))
1474     Завершает вызов без значения
1477   Объявляет — const uint8 BindingsId = Bindings.GetID();
1480   Вызывает LeaveScene()
1482   Если (GetOwner()->HasAuthority())
1484     Записывает в RepTransitionSingleActorData.Id значение BindingsId
1485     Записывает в RepTransitionSingleActorData.SectionIdx значение MAX_uint8
1486     Записывает в RepTransitionSingleActorData.AnimSetIdx значение MAX_uint8
1487     Записывает в RepTransitionSingleActorData.bStopEveryone значение false
1488     Вызывает RepTransitionSingleActorData.WarpPoints.Reset()
1489     Вызывает RepTransitionSingleActorData.ExternalWarpTargets.Reset()
1490     Вызывает RepTransitionSingleActorData.IncrementRepCounter()
1492     Вызывает RepLateJoinData.Reset()
1493     Вызывает RepTransitionData.Reset()
1494     Вызывает RepBindings.Reset()
1496     Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UContextualAnimSceneActorComponent, RepTransitionSingleActorData, this)
1497     Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UContextualAnimSceneActorComponent, RepLateJoinData, this)
1498     Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UContextualAnimSceneActorComponent, RepTransitionData, this)
1499     Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UContextualAnimSceneActorComponent, RepBindings, this)
1501     Вызывает GetOwner()->ForceNetUpdate()
```

<a id="sym-211702"></a>

## UContextualAnimSceneActorComponent::OnPlayMontageNotifyBegin

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1506 · function

```
void UContextualAnimSceneActorComponent::OnPlayMontageNotifyBegin(FName NotifyName,const FBranchingPointNotifyPayload & BranchingPointNotifyPayload)
```

AST · строки 1506–1513

```
1508 Вызывает UE_LOGF(LogContextualAnim, Verbose, "%-21ls UContextualAnimSceneActorComponent::OnNotifyBeginReceived Actor: %ls Animation: %ls NotifyName: %ls", *UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()), *GetNameSafe(GetOwner()), *GetNameSafe(BranchingPointNotifyPayload.SequenceAsset), *NotifyName.ToString())
1511 Вызывает OnPlayMontageNotifyBeginDelegate.Broadcast(this, NotifyName)
```

<a id="sym-211703"></a>

## UContextualAnimSceneActorComponent::OnTickPose

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1515 · function

```
void UContextualAnimSceneActorComponent::OnTickPose(class USkinnedMeshComponent * SkinnedMeshComponent,float DeltaTime,bool bNeedsValidRootMotion)
```

AST · строки 1515–1555

```
1518 Объявляет — const FContextualAnimSceneBinding* BindingPtr = Bindings.IsValid() ? Bindings.FindBindingByActor(GetOwner()) : nullptr;
1519 Объявляет — const FAnimMontageInstance* MontageInstance = BindingPtr ? BindingPtr->GetAnimMontageInstance() : nullptr;
1520 Если (MontageInstance && MontageInstance->Montage && MontageInstance->Montage == BindingPtr->GetAnimation())
1522   Объявляет — const float MontagePos = MontageInstance->GetPosition();
1523   Объявляет — const FName NextSection = MontageInstance->GetNextSection();
1526   Если (NextSection == NAME_None && MontageInstance->Montage->bEnableAutoBlendOut == false)
1528     Объявляет — float StartTime = 0.f;
1529     Объявляет — float EndTime = 0.f;
1530     Вызывает MontageInstance->Montage->GetSectionStartAndEndTime(MontageInstance->Montage->GetSectionIndex(MontageInstance->GetCurrentSection()), StartTime, EndTime)
1533     Если (LoopCounter == 0 && FMath::IsNearlyEqual(MontagePos, EndTime, UE_KINDA_SMALL_NUMBER))
1535       Вызывает OnMontageReachedEndDelegate.Broadcast(this, MontageInstance->Montage, 0)
1536       Операция — LoopCounter++
1540   Иначе
1540     Если (NextSection == MontageInstance->GetCurrentSection())
1542       Если (MontagePos < MontageInstance->GetPreviousPosition())
1544         Операция — LoopCounter++
1545         Вызывает OnMontageReachedEndDelegate.Broadcast(this, MontageInstance->Montage, LoopCounter)
1551 Если (GetNetMode() != NM_DedicatedServer)
1553   Вызывает UpdateIKTargets()
```

<a id="sym-211704"></a>

## UContextualAnimSceneActorComponent::UpdateIKTargets

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1557 · function

```
void UContextualAnimSceneActorComponent::UpdateIKTargets()
```

AST · строки 1557–1678

```
1559 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ContextualAnim_UpdateIKTargets)
1561 Вызывает IKTargets.Reset()
1563 Если (!Bindings.IsValid())
1565   Завершает вызов без значения
1568 Объявляет — const FContextualAnimSceneBinding* BindingPtr = Bindings.FindBindingByActor(GetOwner());
1569 Если (BindingPtr == nullptr)
1571   Завершает вызов без значения
1574 Объявляет — const FAnimMontageInstance* MontageInstance = BindingPtr->GetAnimMontageInstance();
1575 Если (MontageInstance == nullptr)
1577   Завершает вызов без значения
1580 Объявляет — const TArray<FContextualAnimIKTargetDefinition>& IKTargetDefs = Bindings.GetIKTargetDefContainerFromBinding(*BindingPtr).IKTargetDefs;
1582 Перебор — for (const FContextualAnimIKTargetDefinition& IKTargetDef : IKTargetDefs)
1584   Объявляет — float Alpha = 0.f;
1586   Объявляет — const EContextualAnimIKTargetAlphaProvider AlphaProvider = Bindings.GetSceneAsset()->GetIKTargetParams().AlphaProvider;
1587   Если (AlphaProvider == EContextualAnimIKTargetAlphaProvider::AnimNotifyState)
1589     Записывает в Alpha значение UAnimNotifyState_IKWindow::GetIKAlphaValue(IKTargetDef.GoalName, MontageInstance)
1591   Иначе
1591     Если (AlphaProvider == EContextualAnimIKTargetAlphaProvider::Curve)
1593       Если (const UAnimInstance* AnimInstance = BindingPtr->GetAnimInstance())
1595         Записывает в Alpha значение AnimInstance->GetCurveValue(IKTargetDef.GoalName)
1598     Иначе
1598       Если (AlphaProvider == EContextualAnimIKTargetAlphaProvider::None)
1600         Записывает в Alpha значение 1.f
1602       Иначе
1604         Вызывает check(false)
1610   Если (const FContextualAnimSceneBinding* TargetBinding = Bindings.FindBindingByRole(IKTargetDef.TargetRoleName))
1615     Объявляет — const UAnimSequenceBase* TargetAnimation = TargetBinding->GetAnimation();
1616     Если (TargetAnimation)
1619       Объявляет — const FAnimMontageInstance* TargetMontageInstance = TargetBinding->GetAnimMontageInstance();
1620       Если (!TargetMontageInstance || TargetMontageInstance->Montage != TargetAnimation)
1622         Записывает в Alpha значение 0.f
1626     Если (Alpha > 0.f)
1628       Если (const UMeshComponent* TargetMeshComp = UContextualAnimUtilities::TryGetMeshComponentWithSocket(TargetBinding->GetActor(), IKTargetDef.TargetBoneName))
1630         Если (IKTargetDef.Provider == EContextualAnimIKTargetProvider::Autogenerated)
1632           Объявляет — const FTransform IKTargetParentTransform = TargetMeshComp->GetSocketTransform(IKTargetDef.TargetBoneName);
1634           Объявляет — const float Time = MontageInstance->GetPosition();
1635           Объявляет — const FTransform IKTargetTransform = Bindings.GetIKTargetTransformFromBinding(*BindingPtr, IKTargetDef.GoalName, Time) * IKTargetParentTransform;
1637           Вызывает IKTargets.Add(FContextualAnimIKTarget(IKTargetDef.GoalName, IKTargetDef.BoneName, Alpha, IKTargetTransform))
1639           Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1640             Если (CVarContextualAnimIKDebug.GetValueOnGameThread() > 0)
1642               Объявляет — const FColor Color = FColor::MakeRedToGreenColorFromScalar(Alpha);
1643               Объявляет — const float DrawDebugDuration = CVarContextualAnimIKDrawDebugLifetime.GetValueOnGameThread();
1644               Вызывает DrawDebugLine(GetWorld(), IKTargetParentTransform.GetLocation(), IKTargetTransform.GetLocation(), Color, false, DrawDebugDuration, 0, 0.5f)
1645               Вызывает DrawDebugCoordinateSystem(GetWorld(), IKTargetTransform.GetLocation(), IKTargetTransform.Rotator(), 10.f, false, DrawDebugDuration, 0, 0.5f)
1647               Если (const USkeletalMeshComponent* SkelMesh = BindingPtr->GetSkeletalMeshComponent())
1649                 Вызывает DrawDebugDirectionalArrow(GetWorld(), SkelMesh->GetSocketLocation(IKTargetDef.BoneName), IKTargetTransform.GetLocation(), 5.f, Color, false, DrawDebugDuration, 0, 0.5f)
1654         Иначе
1654           Если (IKTargetDef.Provider == EContextualAnimIKTargetProvider::Bone)
1656             Объявляет — const FTransform IKTargetTransform = TargetMeshComp->GetSocketTransform(IKTargetDef.TargetBoneName);
1658             Вызывает IKTargets.Add(FContextualAnimIKTarget(IKTargetDef.GoalName, IKTargetDef.BoneName, Alpha, IKTargetTransform))
1660             Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1661               Если (CVarContextualAnimIKDebug.GetValueOnGameThread() > 0)
1663                 Объявляет — const FColor Color = FColor::MakeRedToGreenColorFromScalar(Alpha);
1664                 Объявляет — const float DrawDebugDuration = CVarContextualAnimIKDrawDebugLifetime.GetValueOnGameThread();
1665                 Вызывает DrawDebugCoordinateSystem(GetWorld(), IKTargetTransform.GetLocation(), IKTargetTransform.Rotator(), 10.f, false, DrawDebugDuration, 0, 0.5f)
1667                 Если (const USkeletalMeshComponent* SkelMesh = BindingPtr->GetSkeletalMeshComponent())
1669                   Вызывает DrawDebugDirectionalArrow(GetWorld(), SkelMesh->GetSocketLocation(IKTargetDef.BoneName), IKTargetTransform.GetLocation(), 5.f, Color, false, DrawDebugDuration, 0, 0.5f)
```

<a id="sym-211705"></a>

## UContextualAnimSceneActorComponent::AddIKGoals_Implementation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1680 · function

```
void UContextualAnimSceneActorComponent::AddIKGoals_Implementation(TMap<FName,FIKRigGoal> & OutGoals)
```

AST · строки 1680–1696

```
1682 Вызывает OutGoals.Reserve(IKTargets.Num())
1684 Перебор — for(const FContextualAnimIKTarget& IKTarget : IKTargets)
1686   Объявляет — FIKRigGoal Goal;
1687   Записывает в Goal.Name значение IKTarget.GoalName
1688   Записывает в Goal.Position значение IKTarget.Transform.GetLocation()
1689   Записывает в Goal.Rotation значение IKTarget.Transform.Rotator()
1690   Записывает в Goal.PositionAlpha значение IKTarget.Alpha
1691   Записывает в Goal.RotationAlpha значение IKTarget.Alpha
1692   Записывает в Goal.PositionSpace значение EIKRigGoalSpace::World
1693   Записывает в Goal.RotationSpace значение EIKRigGoalSpace::World
1694   Вызывает OutGoals.Add(Goal.Name, Goal)
```

<a id="sym-211706"></a>

## UContextualAnimSceneActorComponent::GetIKTargetByGoalName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1698 · function

```
const FContextualAnimIKTarget & UContextualAnimSceneActorComponent::GetIKTargetByGoalName(FName GoalName) const
```

Границы Ctags · строки 1698–1705

```
1700 Объявляет — const FContextualAnimIKTarget* IKTargetPtr = IKTargets.FindByPredicate([GoalName](const FContextualAnimIKTarget& IKTarget){ return IKTarget.GoalName == GoalName; });
1704 Возвращает IKTargetPtr ? *IKTargetPtr : FContextualAnimIKTarget::InvalidIKTarget
```

<a id="sym-211707"></a>

## UContextualAnimSceneActorComponent::GetIKTargetByGoalName::__anon4c1cd0af0202

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneActorComponent.cpp, строка 1700 · function

```
UContextualAnimSceneActorComponent::GetIKTargetByGoalName::__anon4c1cd0af0202(const FContextualAnimIKTarget& IKTarget)
```

Лямбда AST · строки 1700–1702

```
1700 Захват лямбды — [GoalName]
1701 Возвращает IKTarget.GoalName == GoalName
```

<a id="sym-211708"></a>

## GetCompactPoseBoneIndexFromPose

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 12 · function

```
FCompactPoseBoneIndex GetCompactPoseBoneIndexFromPose(const FCSPose<FCompactPose> & Pose,const FName & BoneName)
```

AST · строки 12–25

```
14 Объявляет — const FBoneContainer& BoneContainer = Pose.GetPose().GetBoneContainer();
15 Цикл — for (int32 Idx = Pose.GetPose().GetNumBones() - 1; Idx >= 0; Idx--)
17   Если (BoneContainer.GetReferenceSkeleton().GetBoneName(BoneContainer.GetBoneIndicesArray()[Idx]) == BoneName)
19     Возвращает FCompactPoseBoneIndex(Idx)
23 Вызывает checkf(false, TEXT("BoneName: %s Pose.Asset: %s Pose.NumBones: %d"), *BoneName.ToString(), *GetNameSafe(Pose.GetPose().GetBoneContainer().GetAsset()), Pose.GetPose().GetNumBones())
24 Возвращает FCompactPoseBoneIndex(INDEX_NONE)
```

<a id="sym-211709"></a>

## ExtractPoseIgnoringForceRootLock

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 27 · function

```
void ExtractPoseIgnoringForceRootLock(UAnimSequenceBase * AnimSequenceBase,const FBoneContainer & BoneContainer,float Time,bool bExtractRootMotion,FCSPose<FCompactPose> & OutPose)
```

AST · строки 27–51

```
29 Объявляет — UAnimSequence* AnimSequence = nullptr;
30 Если (UAnimMontage* AnimMontage = Cast<UAnimMontage>(AnimSequenceBase))
32   Если (AnimMontage->SlotAnimTracks.Num() > 0)
34     Объявляет — const float ClampedTime = FMath::Clamp(Time, 0.f, AnimMontage->CalculateSequenceLength());
35     Если (FAnimSegment* Segment = AnimMontage->SlotAnimTracks[0].AnimTrack.GetSegmentAtTime(ClampedTime))
37       Записывает в AnimSequence значение Cast<UAnimSequence>(Segment->GetAnimReference())
41 Иначе
43   Записывает в AnimSequence значение Cast<UAnimSequence>(AnimSequenceBase)
46 Если (AnimSequence)
48   Объявляет — TGuardValue<bool> ForceRootLockGuard(AnimSequence->bForceRootLock, false);
49   Вызывает UContextualAnimUtilities::ExtractComponentSpacePose(AnimSequenceBase, BoneContainer, Time, bExtractRootMotion, OutPose)
```

<a id="sym-211710"></a>

## FContextualAnimSet::GetNumMandatoryRoles

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 56 · function

```
int32 FContextualAnimSet::GetNumMandatoryRoles() const
```

AST · строки 56–67

```
58 Объявляет — int32 Result = 0;
59 Перебор — for (const FContextualAnimTrack& AnimTrack : Tracks)
61   Если (!AnimTrack.bOptional)
63     Операция — Result++
66 Возвращает Result
```

<a id="sym-211711"></a>

## FContextualAnimSceneSection::GetAnimSet

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 72 · function

```
const FContextualAnimSet * FContextualAnimSceneSection::GetAnimSet(int32 AnimSetIdx) const
```

AST · строки 72–75

```
74 Возвращает AnimSets.IsValidIndex(AnimSetIdx) ? &AnimSets[AnimSetIdx] : nullptr
```

<a id="sym-211712"></a>

## FContextualAnimSceneSection::GenerateAlignmentTracks

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 77 · function

```
void FContextualAnimSceneSection::GenerateAlignmentTracks(UContextualAnimSceneAsset & SceneAsset)
```

AST · строки 77–158

```
79 Если (!SceneAsset.ShouldPrecomputeAlignmentTracks())
81   Перебор — for (FContextualAnimSet& AnimSet : AnimSets)
83     Перебор — for (FContextualAnimTrack& AnimTrack : AnimSet.Tracks)
85       Вызывает AnimTrack.AlignmentData.Empty()
89   Завершает вызов без значения
96 Объявляет — FMemMark Mark(FMemStack::Get());
98 Перебор — for (FContextualAnimSet& AnimSet : AnimSets)
101   Перебор — for (FContextualAnimTrack& AnimTrack : AnimSet.Tracks)
103     Вызывает UE_LOGF(LogContextualAnim, Log, "Generating AlignmentTracks Tracks. Animation: %ls", *GetNameSafe(AnimTrack.Animation))
105     Объявляет — const FTransform MeshToComponentInverse = FTransform(SceneAsset.GetMeshToComponentForRole(AnimTrack.Role).GetRotation()).Inverse();
106     Объявляет — const float SampleInterval = 1.f / SceneAsset.GetSampleRate();
109     Объявляет — const int32 TotalTracks = WarpPointDefinitions.Num();
110     Вызывает AnimTrack.AlignmentData.Initialize(TotalTracks, SampleInterval)
111     Цикл — for (int32 Idx = 0; Idx < TotalTracks; Idx++)
113       Вызывает AnimTrack.AlignmentData.Tracks.TrackNames.Add(WarpPointDefinitions[Idx].WarpTargetName)
114       Вызывает AnimTrack.AlignmentData.Tracks.AnimationTracks.AddZeroed()
117     Если (const UAnimSequenceBase* Animation = AnimTrack.Animation)
119       Объявляет — float Time = 0.f;
120       Объявляет — float EndTime = Animation->GetPlayLength();
121       Объявляет — int32 SampleIndex = 0;
122       Цикл с условием — while (Time < EndTime)
124         Записывает в Time значение FMath::Clamp(SampleIndex * SampleInterval, 0.f, EndTime)
125         Операция — SampleIndex++
127         Объявляет — const FTransform RootTransform = MeshToComponentInverse * (UContextualAnimUtilities::ExtractRootTransformFromAnimation(Animation, Time) * AnimTrack.MeshToScene);
129         Цикл — for (int32 Idx = 0; Idx < TotalTracks; Idx++)
131           Объявляет — FRawAnimSequenceTrack& AlignmentTrack = AnimTrack.AlignmentData.Tracks.AnimationTracks[Idx];
133           Объявляет — const FTransform* WarpPointTransform = AnimSet.WarpPoints.Find(WarpPointDefinitions[Idx].WarpTargetName);
134           Объявляет — const FTransform RootRelativeToWarpPoint = WarpPointTransform ? RootTransform.GetRelativeTransform(*WarpPointTransform) : RootTransform;
136           Вызывает AlignmentTrack.PosKeys.Add(FVector3f(RootRelativeToWarpPoint.GetLocation()))
137           Вызывает AlignmentTrack.RotKeys.Add(FQuat4f(RootRelativeToWarpPoint.GetRotation()))
141     Иначе
143       Объявляет — const FTransform RootTransform = MeshToComponentInverse * AnimTrack.MeshToScene;
145       Цикл — for (int32 Idx = 0; Idx < TotalTracks; Idx++)
147         Объявляет — FRawAnimSequenceTrack& SceneTrack = AnimTrack.AlignmentData.Tracks.AnimationTracks[Idx];
149         Объявляет — const FTransform* WarpPointTransform = AnimSet.WarpPoints.Find(WarpPointDefinitions[Idx].WarpTargetName);
150         Объявляет — const FTransform RootRelativeToWarpPoint = WarpPointTransform ? RootTransform.GetRelativeTransform(*WarpPointTransform) : RootTransform;
152         Вызывает SceneTrack.PosKeys.Add(FVector3f(RootRelativeToWarpPoint.GetLocation()))
153         Вызывает SceneTrack.RotKeys.Add(FQuat4f(RootRelativeToWarpPoint.GetRotation()))
```

<a id="sym-211713"></a>

## FContextualAnimSceneSection::GenerateIKTargetTracks

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 160 · function

```
void FContextualAnimSceneSection::GenerateIKTargetTracks(UContextualAnimSceneAsset & SceneAsset)
```

AST · строки 160–343

```
166 Объявляет — FMemMark Mark(FMemStack::Get());
168 Перебор — for (FContextualAnimSet& AnimSet : AnimSets)
170   Перебор — for (FContextualAnimTrack& AnimTrack : AnimSet.Tracks)
172     Вызывает AnimTrack.IKTargetData.Empty()
174     Объявляет — const TArray<FContextualAnimIKTargetDefinition>& IKTargetDefs = SceneAsset.GetIKTargetDefsForRole(AnimTrack.Role).IKTargetDefs;
175     Если (IKTargetDefs.Num() == 0)
177       Переходит к следующей итерации — continue;
180     Если (UAnimSequenceBase* Animation = AnimTrack.Animation)
182       Вызывает UE_LOGF(LogContextualAnim, Log, "Generating IK Target Tracks. Animation: %ls", *GetNameSafe(Animation))
184       Объявляет — const float SampleInterval = 1.f / SceneAsset.GetSampleRate();
186       Объявляет — TArray<FBoneIndexType> RequiredBoneIndexArray;
189       Операция — struct FPoseExtractionHelper { const FContextualAnimTrack* TargetAnimTrackPtr = nullptr; TArray<TTuple<FName, FName, int32, FName, int32>> BonesData; //0: GoalName, 1: MyBoneName 2: MyBoneIndex, 3: TargetBoneName, 4: TargetBoneIndex }
194       Объявляет — TMap<FName, FPoseExtractionHelper> PoseExtractionHelperMap;
195       Вызывает PoseExtractionHelperMap.Reserve(IKTargetDefs.Num())
197       Объявляет — int32 TotalTracks = 0;
198       Перебор — for (const FContextualAnimIKTargetDefinition& IKTargetDef : IKTargetDefs)
200         Если (IKTargetDef.Provider == EContextualAnimIKTargetProvider::Autogenerated)
202           Объявляет — const FName TargetRole = IKTargetDef.TargetRoleName;
203           Объявляет — FPoseExtractionHelper* DataPtr = PoseExtractionHelperMap.Find(TargetRole);
204           Если (DataPtr == nullptr)
207             Объявляет — const FContextualAnimTrack* TargetAnimTrackPtr = GetAnimTrack(AnimTrack.AnimSetIdx, TargetRole);
208             Если (TargetAnimTrackPtr == nullptr)
210               Вызывает UE_LOGF(LogContextualAnim, Warning, "\t Can't find AnimTrack for TargetRole '%ls'", *TargetRole.ToString())
211               Переходит к следующей итерации — continue;
214             Записывает в DataPtr значение &PoseExtractionHelperMap.Add(TargetRole)
215             Записывает в DataPtr->TargetAnimTrackPtr значение TargetAnimTrackPtr
218           Объявляет — const FName BoneName = IKTargetDef.BoneName;
219           Объявляет — const int32 BoneIndex = Animation->GetSkeleton()->GetReferenceSkeleton().FindBoneIndex(BoneName);
220           Если (BoneIndex == INDEX_NONE)
222             Вызывает UE_LOGF(LogContextualAnim, Warning, "\t Can't find BoneIndex. BoneName: %ls Animation: %ls Skel: %ls", *BoneName.ToString(), *GetNameSafe(Animation), *GetNameSafe(Animation->GetSkeleton()))
225             Переходит к следующей итерации — continue;
230           Объявляет — FName TargetBoneName = IKTargetDef.TargetBoneName;
231           Объявляет — const UAnimSequenceBase* TargetAnimation = DataPtr->TargetAnimTrackPtr->Animation;
232           Объявляет — const int32 TargetBoneIndex = TargetAnimation ? TargetAnimation->GetSkeleton()->GetReferenceSkeleton().FindBoneIndex(TargetBoneName) : INDEX_NONE;
233           Если (TargetBoneIndex == INDEX_NONE)
235             Вызывает UE_LOGF(LogContextualAnim, Log, "\t Can't find TargetBoneIndex. BoneName: %ls Animation: %ls Skel: %ls. Track for this bone will be relative to the origin of the target role.", *TargetBoneName.ToString(), *GetNameSafe(TargetAnimation), TargetAnimation ? *GetNameSafe(TargetAnimation->GetSkeleton()) : nullptr)
238             Записывает в TargetBoneName значение NAME_None
241           Вызывает RequiredBoneIndexArray.AddUnique(BoneIndex)
243           Вызывает DataPtr->BonesData.Add(MakeTuple(IKTargetDef.GoalName, BoneName, BoneIndex, TargetBoneName, TargetBoneIndex))
244           Операция — TotalTracks++
246           Вызывает UE_LOGF(LogContextualAnim, Log, "\t Bone added for extraction. GoalName: %ls BoneName: %ls (%d) TargetRole: %ls TargetAnimation: %ls TargetBone: %ls (%d)", *IKTargetDef.GoalName.ToString(), *BoneName.ToString(), BoneIndex, *TargetRole.ToString(), *GetNameSafe(TargetAnimation), *TargetBoneName.ToString(), TargetBoneIndex)
251       Если (TotalTracks > 0)
254         Вызывает Animation->GetSkeleton()->GetReferenceSkeleton().EnsureParentsExistAndSort(RequiredBoneIndexArray)
255         Объявляет — FBoneContainer BoneContainer = FBoneContainer(RequiredBoneIndexArray, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::DisallowAll), *Animation->GetSkeleton());
258         Вызывает AnimTrack.IKTargetData.Initialize(TotalTracks, SampleInterval)
259         Вызывает AnimTrack.IKTargetData.Tracks.TrackNames.AddZeroed(TotalTracks)
260         Вызывает AnimTrack.IKTargetData.Tracks.AnimationTracks.AddZeroed(TotalTracks)
262         Объявляет — float Time = 0.f;
263         Объявляет — float EndTime = Animation->GetPlayLength();
264         Объявляет — int32 SampleIndex = 0;
265         Цикл с условием — while (Time < EndTime)
267           Записывает в Time значение FMath::Clamp(SampleIndex * SampleInterval, 0.f, EndTime)
268           Операция — SampleIndex++
271           Объявляет — FCSPose<FCompactPose> ComponentSpacePose;
272           Вызывает ExtractPoseIgnoringForceRootLock(Animation, BoneContainer, Time, false, ComponentSpacePose)
275           Перебор — for (auto& Data : PoseExtractionHelperMap)
278             Объявляет — FCSPose<FCompactPose> OtherComponentSpacePose;
279             Объявляет — TArray<FBoneIndexType> OtherRequiredBoneIndexArray;
280             Объявляет — FBoneContainer OtherBoneContainer;
281             Объявляет — UAnimSequenceBase* OtherAnimation = Data.Value.TargetAnimTrackPtr->Animation;
282             Если (OtherAnimation)
285               Вызывает OtherRequiredBoneIndexArray.Reserve(Data.Value.BonesData.Num())
286               Цикл — for (int32 Idx = 0; Idx < Data.Value.BonesData.Num(); Idx++)
288                 Объявляет — const int32 TargetBoneIndex = Data.Value.BonesData[Idx].Get<4>();
289                 Если (TargetBoneIndex != INDEX_NONE)
291                   Вызывает OtherRequiredBoneIndexArray.AddUnique(TargetBoneIndex)
295               Если (OtherRequiredBoneIndexArray.Num() > 0)
298                 Вызывает OtherAnimation->GetSkeleton()->GetReferenceSkeleton().EnsureParentsExistAndSort(OtherRequiredBoneIndexArray)
299                 Записывает в OtherBoneContainer значение FBoneContainer(OtherRequiredBoneIndexArray, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::DisallowAll), *OtherAnimation->GetSkeleton())
302                 Вызывает ExtractPoseIgnoringForceRootLock(OtherAnimation, OtherBoneContainer, Time, false, OtherComponentSpacePose)
306             Цикл — for (int32 Idx = 0; Idx < Data.Value.BonesData.Num(); Idx++)
308               Объявляет — const FName TrackName = Data.Value.BonesData[Idx].Get<0>();
309               Записывает в AnimTrack.IKTargetData.Tracks.TrackNames[Idx] значение TrackName
312               Объявляет — const FName BoneName = Data.Value.BonesData[Idx].Get<1>();
313               Объявляет — const FCompactPoseBoneIndex BoneIndex = GetCompactPoseBoneIndexFromPose(ComponentSpacePose, BoneName);
314               Объявляет — const FTransform BoneTransform = (ComponentSpacePose.GetComponentSpaceTransform(BoneIndex) * AnimTrack.MeshToScene);
317               Объявляет — FTransform OtherBoneTransform = Data.Value.TargetAnimTrackPtr->MeshToScene;
318               Объявляет — const FName TargetBoneName = Data.Value.BonesData[Idx].Get<3>();
319               Если (TargetBoneName != NAME_None)
321                 Объявляет — const FCompactPoseBoneIndex OtherBoneIndex = GetCompactPoseBoneIndexFromPose(OtherComponentSpacePose, TargetBoneName);
322                 Записывает в OtherBoneTransform значение (OtherComponentSpacePose.GetComponentSpaceTransform(OtherBoneIndex) * Data.Value.TargetAnimTrackPtr->MeshToScene)
326               Объявляет — const FTransform BoneRelativeToOther = BoneTransform.GetRelativeTransform(OtherBoneTransform);
329               Объявляет — FRawAnimSequenceTrack& NewTrack = AnimTrack.IKTargetData.Tracks.AnimationTracks[Idx];
330               Вызывает NewTrack.PosKeys.Add(FVector3f(BoneRelativeToOther.GetLocation()))
331               Вызывает NewTrack.RotKeys.Add(FQuat4f(BoneRelativeToOther.GetRotation()))
333               Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t\t Animation: %ls Time: %f BoneName: %ls (T: %ls) Target Animation: %ls TargetBoneName: %ls (T: %ls)", *GetNameSafe(Animation), Time, *BoneName.ToString(), *BoneTransform.GetLocation().ToString(), *GetNameSafe(OtherAnimation), *TargetBoneName.ToString(), *OtherBoneTransform.GetLocation().ToString())
```

<a id="sym-211714"></a>

## FContextualAnimSceneSection::GetAnimTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 345 · function

```
const FContextualAnimTrack * FContextualAnimSceneSection::GetAnimTrack(int32 AnimSetIdx,const FName & Role) const
```

AST · строки 345–353

```
347 Если (AnimSets.IsValidIndex(AnimSetIdx))
349   Возвращает AnimSets[AnimSetIdx].Tracks.FindByPredicate([Role](const FContextualAnimTrack& AnimTrack) { return AnimTrack.Role == Role; })
352 Возвращает nullptr
```

<a id="sym-211715"></a>

## FContextualAnimSceneSection::GetAnimTrack::__anon6f215b830102

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 349 · function

```
FContextualAnimSceneSection::GetAnimTrack::__anon6f215b830102(const FContextualAnimTrack& AnimTrack)
```

Лямбда AST · строки 349–349

```
349 Захват лямбды — [Role]
349 Возвращает AnimTrack.Role == Role
```

<a id="sym-211716"></a>

## FContextualAnimSceneSection::GetAnimTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 355 · function

```
const FContextualAnimTrack * FContextualAnimSceneSection::GetAnimTrack(int32 AnimSetIdx,int32 AnimTrackIdx) const
```

AST · строки 355–367

```
357 Если (AnimSets.IsValidIndex(AnimSetIdx))
359   Объявляет — const FContextualAnimSet& AnimSet = AnimSets[AnimSetIdx];
360   Если (AnimSet.Tracks.IsValidIndex(AnimTrackIdx))
362     Возвращает &AnimSet.Tracks[AnimTrackIdx]
366 Возвращает nullptr
```

<a id="sym-211717"></a>

## FContextualAnimSceneSection::GetIKTargetTransformForRoleAtTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 369 · function

```
FTransform FContextualAnimSceneSection::GetIKTargetTransformForRoleAtTime(int32 AnimSetIdx,FName Role,FName TrackName,float Time) const
```

AST · строки 369–377

```
371 Если (const FContextualAnimTrack* AnimTrack = GetAnimTrack(AnimSetIdx, Role))
373   Возвращает AnimTrack->IKTargetData.ExtractTransformAtTime(TrackName, Time)
376 Возвращает FTransform::Identity
```

<a id="sym-211718"></a>

## FContextualAnimSceneSection::FindFirstAnimTrackForRoleThatPassesSelectionCriteria

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 379 · function

```
const FContextualAnimTrack * FContextualAnimSceneSection::FindFirstAnimTrackForRoleThatPassesSelectionCriteria(const FName & Role,const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Querier) const
```

AST · строки 379–406

```
381 Перебор — for (const FContextualAnimSet& AnimSet : AnimSets)
383   Перебор — for (const FContextualAnimTrack& AnimTrack : AnimSet.Tracks)
385     Если (AnimTrack.Role == Role)
387       Объявляет — bool bSuccess = true;
388       Перебор — for (const UContextualAnimSelectionCriterion* Criterion : AnimTrack.SelectionCriteria)
390         Если (Criterion && !Criterion->DoesQuerierPassCondition(Primary, Querier))
392           Записывает в bSuccess значение false
393           Выходит из ближайшего цикла или switch — break;
397       Если (bSuccess)
399         Возвращает &AnimTrack
405 Возвращает nullptr
```

<a id="sym-211719"></a>

## UContextualAnimSceneAsset::UContextualAnimSceneAsset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 411 · function

```
UContextualAnimSceneAsset::UContextualAnimSceneAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 411–415

```
412 Инициализирует — : Super(ObjectInitializer)
414 Записывает в SampleRate значение 15
```

<a id="sym-211720"></a>

## UContextualAnimSceneAsset::PostLoad

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 417 · function

```
void UContextualAnimSceneAsset::PostLoad()
```

AST с фрагментами · строки 417–445

```
419 Вызывает Super::PostLoad()
424 Ветка препроцессора — #if WITH_EDITORONLY_DATA
425   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (CollisionBehavior_DEPRECATED != EContextualAnimCollisionBehavior::None)
429   Вызывает UE_LOGF(LogContextualAnim, Log, "UContextualAnimSceneAsset::PostLoad - Collision Behavior Deprecation, Adding Entry For %ls (%ls)", *GetNameSafe(this), *UEnum::GetValueAsString(CollisionBehavior_DEPRECATED))
431   Объявляет — FContextualAnimCollisionBehaviorParams BehaviourParams;
432   Записывает в BehaviourParams.CollisionBehavior значение CollisionBehavior_DEPRECATED
433   Записывает в BehaviourParams.CollisionChannelsToIgnoreParams значение CollisionChannelsToIgnoreParams_DEPRECATED
435   Вызывает CollisionBehaviors.Insert(BehaviourParams, 0)
437   Записывает в CollisionBehavior_DEPRECATED значение EContextualAnimCollisionBehavior::None
438   Вызывает CollisionChannelsToIgnoreParams_DEPRECATED.Empty()
441   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-211721"></a>

## UContextualAnimSceneAsset::PreSave

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 447 · function

```
void UContextualAnimSceneAsset::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 447–452

```
449 Вызывает Super::PreSave(ObjectSaveContext)
451 Вызывает PrecomputeData()
```

<a id="sym-211722"></a>

## UContextualAnimSceneAsset::PrecomputeData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 454 · function

```
void UContextualAnimSceneAsset::PrecomputeData()
```

AST · строки 454–483

```
456 Если (!HasValidData())
458   Завершает вызов без значения
462 Цикл — for (int32 SectionIdx = 0; SectionIdx < Sections.Num(); SectionIdx++)
464   Объявляет — FContextualAnimSceneSection& Section = Sections[SectionIdx];
465   Цикл — for (int32 SetIdx = 0; SetIdx < Section.AnimSets.Num(); SetIdx++)
467     Объявляет — FContextualAnimSet& AnimSet = Section.AnimSets[SetIdx];
468     Цикл — for (int32 TrackIdx = 0; TrackIdx < AnimSet.Tracks.Num(); TrackIdx++)
470       Объявляет — FContextualAnimTrack& AnimTrack = AnimSet.Tracks[TrackIdx];
471       Записывает в AnimTrack.SectionIdx значение SectionIdx
472       Записывает в AnimTrack.AnimSetIdx значение SetIdx
473       Записывает в AnimTrack.AnimTrackIdx значение TrackIdx
478   Вызывает Section.GenerateAlignmentTracks(*this)
481   Вызывает Section.GenerateIKTargetTracks(*this)
```

<a id="sym-211723"></a>

## UContextualAnimSceneAsset::FindAnimTrackByAnimation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 485 · function

```
const FContextualAnimTrack * UContextualAnimSceneAsset::FindAnimTrackByAnimation(const UAnimSequenceBase * Animation) const
```

AST · строки 485–501

```
487 Объявляет — const FContextualAnimTrack* Result = nullptr;
489 Вызывает ForEachAnimTrack([&Result, Animation](const FContextualAnimTrack& AnimTrack) { if(AnimTrack.Animation == Animation) { Result = &AnimTrack; return UE::ContextualAnim::EForEachResult::Break; } return UE::ContextualAnim::EForEachResult::Continue; })
500 Возвращает Result
```

<a id="sym-211724"></a>

## UContextualAnimSceneAsset::FindAnimTrackByAnimation::__anon6f215b830202

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 490 · function

```
UContextualAnimSceneAsset::FindAnimTrackByAnimation::__anon6f215b830202(const FContextualAnimTrack& AnimTrack)
```

Лямбда AST · строки 490–498

```
489 Захват лямбды — [&Result, Animation]
491 Если (AnimTrack.Animation == Animation)
493   Записывает в Result значение &AnimTrack
494   Возвращает UE::ContextualAnim::EForEachResult::Break
497 Возвращает UE::ContextualAnim::EForEachResult::Continue
```

<a id="sym-211725"></a>

## UContextualAnimSceneAsset::GetSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 503 · function

```
const FContextualAnimSceneSection * UContextualAnimSceneAsset::GetSection(int32 SectionIdx) const
```

AST · строки 503–506

```
505 Возвращает (Sections.IsValidIndex(SectionIdx)) ? &Sections[SectionIdx] : nullptr
```

<a id="sym-211726"></a>

## UContextualAnimSceneAsset::GetSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 508 · function

```
const FContextualAnimSceneSection * UContextualAnimSceneAsset::GetSection(const FName & SectionName) const
```

AST · строки 508–511

```
510 Возвращает Sections.FindByPredicate([&SectionName](const FContextualAnimSceneSection& Section) { return Section.Name == SectionName; })
```

<a id="sym-211727"></a>

## UContextualAnimSceneAsset::GetSection::__anon6f215b830302

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 510 · function

```
UContextualAnimSceneAsset::GetSection::__anon6f215b830302(const FContextualAnimSceneSection& Section)
```

Лямбда AST · строки 510–510

```
510 Захват лямбды — [&SectionName]
510 Возвращает Section.Name == SectionName
```

<a id="sym-211728"></a>

## UContextualAnimSceneAsset::GetAnimSet

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 513 · function

```
const FContextualAnimSet * UContextualAnimSceneAsset::GetAnimSet(int32 SectionIdx,int32 AnimSetIdx) const
```

AST · строки 513–517

```
515 Объявляет — const FContextualAnimSceneSection* Section = GetSection(SectionIdx);
516 Возвращает Section ? Section->GetAnimSet(AnimSetIdx) : nullptr
```

<a id="sym-211729"></a>

## UContextualAnimSceneAsset::GetSectionIndex

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 519 · function

```
int32 UContextualAnimSceneAsset::GetSectionIndex(const FName & SectionName) const
```

AST · строки 519–522

```
521 Возвращает Sections.IndexOfByPredicate([&SectionName](const FContextualAnimSceneSection& Section) { return Section.Name == SectionName; })
```

<a id="sym-211730"></a>

## UContextualAnimSceneAsset::GetSectionIndex::__anon6f215b830402

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 521 · function

```
UContextualAnimSceneAsset::GetSectionIndex::__anon6f215b830402(const FContextualAnimSceneSection& Section)
```

Лямбда AST · строки 521–521

```
521 Захват лямбды — [&SectionName]
521 Возвращает Section.Name == SectionName
```

<a id="sym-211731"></a>

## UContextualAnimSceneAsset::GetAnimTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 524 · function

```
const FContextualAnimTrack * UContextualAnimSceneAsset::GetAnimTrack(int32 SectionIdx,int32 AnimSetIdx,const FName & Role) const
```

AST · строки 524–527

```
526 Возвращает (Sections.IsValidIndex(SectionIdx)) ? Sections[SectionIdx].GetAnimTrack(AnimSetIdx, Role) : nullptr
```

<a id="sym-211732"></a>

## UContextualAnimSceneAsset::GetAnimTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 529 · function

```
const FContextualAnimTrack * UContextualAnimSceneAsset::GetAnimTrack(int32 SectionIdx,int32 AnimSetIdx,int32 AnimTrackIdx) const
```

AST · строки 529–532

```
531 Возвращает (Sections.IsValidIndex(SectionIdx)) ? Sections[SectionIdx].GetAnimTrack(AnimSetIdx, AnimTrackIdx) : nullptr
```

<a id="sym-211733"></a>

## UContextualAnimSceneAsset::ForEachAnimTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 534 · function

```
void UContextualAnimSceneAsset::ForEachAnimTrack(FForEachAnimTrackFunction Function) const
```

AST · строки 534–549

```
536 Перебор — for (const FContextualAnimSceneSection& Section : Sections)
538   Перебор — for (const FContextualAnimSet& Set : Section.AnimSets)
540     Перебор — for (const FContextualAnimTrack& AnimTrack : Set.Tracks)
542       Если (Function(AnimTrack) == UE::ContextualAnim::EForEachResult::Break)
544         Завершает вызов без значения
```

<a id="sym-211734"></a>

## UContextualAnimSceneAsset::GetRoles

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 551 · function

```
TArray<FName> UContextualAnimSceneAsset::GetRoles() const
```

AST · строки 551–564

```
553 Объявляет — TArray<FName> Result;
555 Если (RolesAsset)
557   Перебор — for (const FContextualAnimRoleDefinition& RoleDef : RolesAsset->Roles)
559     Вызывает Result.Add(RoleDef.Name)
563 Возвращает Result
```

<a id="sym-211735"></a>

## UContextualAnimSceneAsset::GetNumMandatoryRoles

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 566 · function

```
int32 UContextualAnimSceneAsset::GetNumMandatoryRoles(int32 SectionIdx,int32 AnimSetIdx) const
```

AST · строки 566–570

```
568 Объявляет — const FContextualAnimSet* AnimSet = GetAnimSet(SectionIdx, AnimSetIdx);
569 Возвращает AnimSet ? AnimSet->GetNumMandatoryRoles() : 0
```

<a id="sym-211736"></a>

## UContextualAnimSceneAsset::GetMeshToComponentForRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 572 · function

```
const FTransform & UContextualAnimSceneAsset::GetMeshToComponentForRole(const FName & Role) const
```

Границы Ctags · строки 572–583

```
574 Если (RolesAsset)
576   Если (const FContextualAnimRoleDefinition* RoleDef = RolesAsset->FindRoleDefinitionByName(Role))
578     Возвращает RoleDef->MeshToComponent
582 Возвращает FTransform::Identity
```

<a id="sym-211737"></a>

## UContextualAnimSceneAsset::GetSectionNames

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 585 · function

```
TArray<FName> UContextualAnimSceneAsset::GetSectionNames() const
```

AST · строки 585–595

```
587 Объявляет — TArray<FName> Result;
589 Перебор — for (const FContextualAnimSceneSection& Section : Sections)
591   Вызывает Result.Add(Section.Name)
594 Возвращает Result
```

<a id="sym-211738"></a>

## UContextualAnimSceneAsset::Query

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 597 · function

```
bool UContextualAnimSceneAsset::Query(FName Role,FContextualAnimQueryResult & OutResult,const FContextualAnimQueryParams & QueryParams,const FTransform & ToWorldTransform) const
```

AST · строки 597–622

```
601 Объявляет — FContextualAnimSceneBindingContext Primary(ToWorldTransform);
602 Объявляет — FContextualAnimSceneBindingContext Querier(QueryParams.Querier.IsValid() ? QueryParams.Querier->GetActorTransform() : QueryParams.QueryTransform);
604 Объявляет — const FContextualAnimTrack* AnimTrack = Sections.IsValidIndex(0) ? Sections[0].FindFirstAnimTrackForRoleThatPassesSelectionCriteria(Role, Primary, Querier) : nullptr;
605 Если (AnimTrack)
607   Записывает в OutResult.AnimSetIdx значение AnimTrack->AnimSetIdx
608   Записывает в OutResult.Animation значение Cast<UAnimMontage>(AnimTrack->Animation)
609   Записывает в OutResult.EntryTransform значение GetAlignmentTransform(*AnimTrack, 0, 0.f) * ToWorldTransform
610   Записывает в OutResult.SyncTransform значение GetAlignmentTransform(*AnimTrack, 0, AnimTrack->GetSyncTimeForWarpSection(0)) * ToWorldTransform
612   Если (QueryParams.bFindAnimStartTime)
614     Объявляет — const FVector LocalLocation = (Querier.GetTransform().GetRelativeTransform(ToWorldTransform)).GetLocation();
615     Записывает в OutResult.AnimStartTime значение FindBestAnimStartTime(*AnimTrack, LocalLocation)
618   Возвращает true
621 Возвращает false
```

<a id="sym-211739"></a>

## UContextualAnimSceneAsset::FindBestAnimStartTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 624 · function

```
float UContextualAnimSceneAsset::FindBestAnimStartTime(const FContextualAnimTrack & AnimTrack,const FVector & LocalLocation) const
```

AST · строки 624–663

```
628 Объявляет — float BestTime = 0.f;
630 Если (AnimTrack.AnimMaxStartTime < 0.f)
632   Возвращает BestTime
635 Объявляет — const FVector SyncPointLocation = GetAlignmentTransform(AnimTrack, 0, AnimTrack.GetSyncTimeForWarpSection(0)).GetLocation();
636 Объявляет — const float PerfectDistToSyncPointSq = GetAlignmentTransform(AnimTrack, 0, 0.f).GetTranslation().SizeSquared2D();
637 Объявляет — const float ActualDistToSyncPointSq = FVector::DistSquared2D(LocalLocation, SyncPointLocation);
639 Если (ActualDistToSyncPointSq < PerfectDistToSyncPointSq)
641   Объявляет — float BestDistance = MAX_FLT;
642   Объявляет — TArrayView<const FVector3f> PosKeys(AnimTrack.AlignmentData.Tracks.AnimationTracks[0].PosKeys.GetData(), AnimTrack.AlignmentData.Tracks.AnimationTracks[0].PosKeys.Num());
645   Цикл — for (int32 Idx = 0; Idx < PosKeys.Num(); Idx++)
647     Объявляет — const float Time = Idx * AnimTrack.AlignmentData.SampleInterval;
648     Если (AnimTrack.AnimMaxStartTime > 0.f && Time >= AnimTrack.AnimMaxStartTime)
650       Выходит из ближайшего цикла или switch — break;
653     Объявляет — const float DistFromCurrentFrameToSyncPointSq = FVector::DistSquared2D(SyncPointLocation, (FVector)PosKeys[Idx]);
654     Если (DistFromCurrentFrameToSyncPointSq < ActualDistToSyncPointSq)
656       Записывает в BestTime значение Time
657       Выходит из ближайшего цикла или switch — break;
662 Возвращает BestTime
```

<a id="sym-211740"></a>

## UContextualAnimSceneAsset::GetNumSections

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 665 · function

```
int32 UContextualAnimSceneAsset::GetNumSections() const
```

Возвращает результат Sections.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 665–668

```
667 Возвращает Sections.Num()
```

<a id="sym-211741"></a>

## UContextualAnimSceneAsset::GetNumAnimSetsInSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 670 · function

```
int32 UContextualAnimSceneAsset::GetNumAnimSetsInSection(int32 SectionIdx) const
```

AST · строки 670–673

```
672 Возвращает Sections.IsValidIndex(SectionIdx) ? Sections[SectionIdx].AnimSets.Num() : 0
```

<a id="sym-211742"></a>

## UContextualAnimSceneAsset::GetIKTargetDefsForRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 675 · function

```
const FContextualAnimIKTargetDefContainer & UContextualAnimSceneAsset::GetIKTargetDefsForRole(const FName & Role) const
```

Границы Ctags · строки 675–679

```
677 Объявляет — const FContextualAnimIKTargetDefContainer* Ptr = IKTargetParams.IKTargetDefsForEachRole.FindByPredicate([Role](const FContextualAnimIKTargetDefContainer& Item) { return Item.Role == Role; });
678 Возвращает Ptr ? *Ptr : FContextualAnimIKTargetDefContainer::EmptyContainer
```

<a id="sym-211743"></a>

## UContextualAnimSceneAsset::GetIKTargetDefsForRole::__anon6f215b830502

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 677 · function

```
UContextualAnimSceneAsset::GetIKTargetDefsForRole::__anon6f215b830502(const FContextualAnimIKTargetDefContainer& Item)
```

Лямбда AST · строки 677–677

```
677 Захват лямбды — [Role]
677 Возвращает Item.Role == Role
```

<a id="sym-211744"></a>

## UContextualAnimSceneAsset::GetIKTargetTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 681 · function

```
FTransform UContextualAnimSceneAsset::GetIKTargetTransform(int32 SectionIdx,int32 AnimSetIdx,int32 AnimTrackIdx,const FName & TrackName,float Time) const
```

AST · строки 681–689

```
683 Если (const FContextualAnimTrack* AnimTrack = GetAnimTrack(SectionIdx, AnimSetIdx, AnimTrackIdx))
685   Возвращает AnimTrack->IKTargetData.ExtractTransformAtTime(TrackName, Time)
688 Возвращает FTransform::Identity
```

<a id="sym-211745"></a>

## UContextualAnimSceneAsset::GetIKTargetTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 691 · function

```
FTransform UContextualAnimSceneAsset::GetIKTargetTransform(const FContextualAnimSceneBinding & InBinding,const FName & TrackName,float Time) const
```

AST · строки 691–694

```
693 Возвращает InBinding.GetIKTargetData().ExtractTransformAtTime(TrackName, Time)
```

<a id="sym-211746"></a>

## UContextualAnimSceneAsset::GetAlignmentTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 696 · function

```
FTransform UContextualAnimSceneAsset::GetAlignmentTransform(int32 SectionIdx,int32 AnimSetIdx,int32 AnimTrackIdx,int32 WarpPointIdx,float Time) const
```

AST · строки 696–704

```
698 Если (const FContextualAnimTrack* AnimTrack = GetAnimTrack(SectionIdx, AnimSetIdx, AnimTrackIdx))
700   Возвращает GetAlignmentTransform(*AnimTrack, WarpPointIdx, Time)
703 Возвращает FTransform::Identity
```

<a id="sym-211747"></a>

## UContextualAnimSceneAsset::GetAlignmentTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 706 · function

```
FTransform UContextualAnimSceneAsset::GetAlignmentTransform(int32 SectionIdx,int32 AnimSetIdx,int32 AnimTrackIdx,const FName & WarpPointName,float Time) const
```

AST · строки 706–714

```
708 Если (const FContextualAnimTrack* AnimTrack = GetAnimTrack(SectionIdx, AnimSetIdx, AnimTrackIdx))
710   Возвращает GetAlignmentTransform(*AnimTrack, WarpPointName, Time)
713 Возвращает FTransform::Identity
```

<a id="sym-211748"></a>

## UContextualAnimSceneAsset::GetAlignmentTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 716 · function

```
FTransform UContextualAnimSceneAsset::GetAlignmentTransform(const FContextualAnimTrack & AnimTrack,int32 WarpPointIdx,float Time) const
```

AST · строки 716–760

```
720 Если (ShouldPrecomputeAlignmentTracks() && AnimTrack.AlignmentData.Tracks.GetNum() > 0)
722   Возвращает AnimTrack.AlignmentData.ExtractTransformAtTime(WarpPointIdx, Time)
725 Объявляет — const FContextualAnimSceneSection* Section = GetSection(AnimTrack.SectionIdx);
726 Если (Section == nullptr)
728   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimSceneAsset::GetAlignmentTransform Failed. Reason: Can't get AnimSceneSection. Asset: %ls Section Idx: %d", *GetNameSafe(this), AnimTrack.SectionIdx)
729   Возвращает FTransform::Identity
732 Если (Section->GetWarpPointDefinitions().IsValidIndex(WarpPointIdx))
734   Объявляет — const FContextualAnimSet* AnimSet = GetAnimSet(AnimTrack.SectionIdx, AnimTrack.AnimSetIdx);
735   Если (AnimSet == nullptr)
737     Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimSceneAsset::GetAlignmentTransform Failed. Reason: Can't get AnimSet. Asset: %ls Section Idx: %d Anim Set Idx: %d", *GetNameSafe(this), AnimTrack.SectionIdx, AnimTrack.AnimSetIdx)
738     Возвращает FTransform::Identity
741   Объявляет — const FName WarpTargetName = Section->GetWarpPointDefinitions()[WarpPointIdx].WarpTargetName;
742   Если (const FTransform* WarpPointTransformPtr = AnimSet->WarpPoints.Find(WarpTargetName))
744     Объявляет — const FTransform MeshToComponentInverse = FTransform(GetMeshToComponentForRole(AnimTrack.Role).GetRotation()).Inverse();
746     Если (AnimTrack.Animation)
748       Объявляет — const FTransform RootTransform = MeshToComponentInverse * (UContextualAnimUtilities::ExtractRootTransformFromAnimation(AnimTrack.Animation, Time) * AnimTrack.MeshToScene);
749       Возвращает RootTransform.GetRelativeTransform(*WarpPointTransformPtr)
751     Иначе
753       Объявляет — const FTransform RootTransform = MeshToComponentInverse * AnimTrack.MeshToScene;
754       Возвращает RootTransform.GetRelativeTransform(*WarpPointTransformPtr)
759 Возвращает FTransform::Identity
```

<a id="sym-211749"></a>

## UContextualAnimSceneAsset::GetAlignmentTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 762 · function

```
FTransform UContextualAnimSceneAsset::GetAlignmentTransform(const FContextualAnimTrack & AnimTrack,const FName & WarpPointName,float Time) const
```

AST · строки 762–780

```
764 Объявляет — const FContextualAnimSceneSection* Section = GetSection(AnimTrack.SectionIdx);
765 Если (Section == nullptr)
767   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimSceneAsset::GetAlignmentTransform Failed. Reason: Can't get AnimSceneSection. Asset: %ls Section Idx: %d", *GetNameSafe(this), AnimTrack.SectionIdx)
768   Возвращает FTransform::Identity
771 Цикл — for (int32 Idx = 0; Idx < Section->GetWarpPointDefinitions().Num(); Idx++)
773   Если (Section->GetWarpPointDefinitions()[Idx].WarpTargetName == WarpPointName)
775     Возвращает GetAlignmentTransform(AnimTrack, Idx, Time)
779 Возвращает FTransform::Identity
```

<a id="sym-211750"></a>

## UContextualAnimSceneAsset::GetAlignmentTransformForRoleRelativeToOtherRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 782 · function

```
FTransform UContextualAnimSceneAsset::GetAlignmentTransformForRoleRelativeToOtherRole(int32 SectionIdx,int32 AnimSetIdx,FName Role,FName OtherRole,float Time) const
```

AST · строки 782–795

```
784 Если (const FContextualAnimTrack* AnimTrack = GetAnimTrack(SectionIdx, AnimSetIdx, Role))
786   Если (const FContextualAnimTrack* OtherAnimTrack = GetAnimTrack(SectionIdx, AnimSetIdx, OtherRole))
788     Объявляет — const FTransform FromRoleRelativeToWarpPoint = GetAlignmentTransform(SectionIdx, AnimSetIdx, AnimTrack->AnimTrackIdx, 0, Time);
789     Объявляет — const FTransform ToRoleRelativeToWarpPoint = GetAlignmentTransform(SectionIdx, AnimSetIdx, OtherAnimTrack->AnimTrackIdx, 0, Time);
790     Возвращает FromRoleRelativeToWarpPoint.GetRelativeTransform(ToRoleRelativeToWarpPoint)
794 Возвращает FTransform::Identity
```

<a id="sym-211751"></a>

## UContextualAnimSceneAsset::GetAlignmentTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 797 · function

```
FTransform UContextualAnimSceneAsset::GetAlignmentTransform(const FContextualAnimSceneBinding & InBinding,const FContextualAnimSceneBindings & InBindings,FName WarpPointName,float Time) const
```

AST · строки 797–838

```
799 Если (InBinding.GetAlignmentData().Tracks.GetNum() > 0)
801   Возвращает InBinding.GetAlignmentData().ExtractTransformAtTime(WarpPointName, Time)
804 Объявляет — const FContextualAnimSceneSection* Section = GetSection(InBinding.GetSectionIdx());
805 Если (Section == nullptr)
807   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimSceneAsset::GetAlignmentTransform Failed. Reason: Can't get AnimSceneSection. Asset: %ls Section Idx: %d", *GetNameSafe(this), InBinding.GetSectionIdx())
808   Возвращает FTransform::Identity
811 Объявляет — const FContextualAnimSet* AnimSet = GetAnimSet(InBinding.GetSectionIdx(), InBinding.GetAnimSetIdx());
812 Если (AnimSet == nullptr)
814   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimSceneAsset::GetAlignmentTransform Failed. Reason: Can't get AnimSet. Asset: %ls Section Idx: %d Anim Set Idx: %d", *GetNameSafe(this), InBinding.GetSectionIdx(), InBinding.GetAnimSetIdx())
815   Возвращает FTransform::Identity
818 Объявляет — const UAnimSequenceBase* Animation = InBinding.GetAnimation();
820 Если (const FTransform* WarpPointTransformPtr = AnimSet->WarpPoints.Find(WarpPointName))
823   Объявляет — const FName Role = InBindings.GetRoleFromBinding(InBinding);
824   Объявляет — const FTransform MeshToComponentInverse = FTransform(GetMeshToComponentForRole(Role).GetRotation()).Inverse();
826   Если (Animation)
828     Объявляет — const FTransform RootTransform = MeshToComponentInverse * (UContextualAnimUtilities::ExtractRootTransformFromAnimation(Animation, Time) * InBinding.GetMeshToScene());
829     Возвращает RootTransform.GetRelativeTransform(*WarpPointTransformPtr)
831   Иначе
833     Объявляет — const FTransform RootTransform = MeshToComponentInverse * InBinding.GetMeshToScene();
834     Возвращает RootTransform.GetRelativeTransform(*WarpPointTransformPtr)
837 Возвращает FTransform::Identity
```

<a id="sym-211752"></a>

## UContextualAnimSceneAsset::FindAnimTrackForRoleWithClosestEntryLocation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 840 · function

```
const FContextualAnimTrack * UContextualAnimSceneAsset::FindAnimTrackForRoleWithClosestEntryLocation(int32 SectionIdx,const FName & Role,const FContextualAnimSceneBindingContext & Primary,const FVector & TestLocation) const
```

AST · строки 840–867

```
842 Объявляет — const FContextualAnimTrack* Result = nullptr;
844 Объявляет — float BestDistanceSq = MAX_FLT;
846 Если (const FContextualAnimSceneSection* Section = GetSection(SectionIdx))
848   Перебор — for (const FContextualAnimSet& AnimSet : Section->AnimSets)
850     Перебор — for (const FContextualAnimTrack& AnimTrack : AnimSet.Tracks)
852       Если (AnimTrack.Role == Role)
854         Объявляет — const FTransform EntryTransform = GetAlignmentTransform(AnimTrack, 0, 0.f) * Primary.GetTransform();
855         Объявляет — const float DistSq = FVector::DistSquared(EntryTransform.GetLocation(), TestLocation);
856         Если (DistSq < BestDistanceSq)
858           Записывает в BestDistanceSq значение DistSq
859           Записывает в Result значение &AnimTrack
866 Возвращает Result
```

<a id="sym-211753"></a>

## GetContextualAnimPoint

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 869 · function

```
FContextualAnimPoint GetContextualAnimPoint(const UContextualAnimSceneAsset & SceneAsset,const FContextualAnimTrack & PrimaryAnimTrack,const FContextualAnimTrack & SecondaryAnimTrack,const FContextualAnimSceneBindingContext & PrimaryContext,int32 SampleRate,EContextualAnimPointType Type)
```

AST · строки 869–902

```
871 Вызывает check(SampleRate > 0)
873 Если (SecondaryAnimTrack.Animation)
875   Объявляет — const float Interval = 1.f / SampleRate;
877   Объявляет — float T1 = 0.f;
878   Если (Type == EContextualAnimPointType::SyncFrame)
880     Записывает в T1 значение SecondaryAnimTrack.GetSyncTimeForWarpSection(0)
882   Иначе
882     Если (Type == EContextualAnimPointType::LastFrame)
884       Записывает в T1 значение FMath::Max(SecondaryAnimTrack.Animation->GetPlayLength() - Interval, 0.f)
887   Объявляет — float T2 = T1 + Interval;
889   Объявляет — const float Delta = (SecondaryAnimTrack.GetRootTransformAtTime(T2).GetTranslation() - SecondaryAnimTrack.GetRootTransformAtTime(T1).GetTranslation()).Size();
890   Объявляет — const float Speed = Delta / Interval;
892   Объявляет — const FTransform SecondaryRelativeToWarpPoint = SceneAsset.GetAlignmentTransform(SecondaryAnimTrack.SectionIdx, SecondaryAnimTrack.AnimSetIdx, SecondaryAnimTrack.AnimTrackIdx, 0, T1);
893   Объявляет — const FTransform PrimaryRelativeToWarpPoint = SceneAsset.GetAlignmentTransform(PrimaryAnimTrack.SectionIdx, PrimaryAnimTrack.AnimSetIdx, PrimaryAnimTrack.AnimTrackIdx, 0, T1);
894   Объявляет — const FTransform FinalTransform = SecondaryRelativeToWarpPoint.GetRelativeTransform(PrimaryRelativeToWarpPoint) * PrimaryContext.GetTransform();
896   Возвращает FContextualAnimPoint(SecondaryAnimTrack.Role, FinalTransform, Speed, SecondaryAnimTrack.SectionIdx, SecondaryAnimTrack.AnimSetIdx, SecondaryAnimTrack.AnimTrackIdx)
898 Иначе
900   Возвращает FContextualAnimPoint(SecondaryAnimTrack.Role, FTransform::Identity, 0.f, SecondaryAnimTrack.SectionIdx, SecondaryAnimTrack.AnimSetIdx, SecondaryAnimTrack.AnimTrackIdx)
```

<a id="sym-211754"></a>

## UContextualAnimSceneAsset::GetAlignmentPointsForSecondaryRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 904 · function

```
void UContextualAnimSceneAsset::GetAlignmentPointsForSecondaryRole(EContextualAnimPointType Type,int32 SectionIdx,const FContextualAnimSceneBindingContext & Primary,TArray<FContextualAnimPoint> & OutResult) const
```

AST · строки 904–921

```
906 Если (Sections.IsValidIndex(SectionIdx))
908   Вызывает OutResult.Reset(Sections[SectionIdx].AnimSets.Num())
910   Перебор — for (const FContextualAnimSet& AnimSet : Sections[SectionIdx].AnimSets)
912     Объявляет — const FContextualAnimTrack* PrimaryAnimTrack = AnimSet.Tracks.FindByPredicate([this](const FContextualAnimTrack& AnimTrack){ return AnimTrack.Role == PrimaryRole; });
913     Объявляет — const FContextualAnimTrack* SecondaryAnimTrack = AnimSet.Tracks.FindByPredicate([this](const FContextualAnimTrack& AnimTrack) { return AnimTrack.Role != PrimaryRole; });
915     Если (PrimaryAnimTrack && SecondaryAnimTrack)
917       Вызывает OutResult.Add(GetContextualAnimPoint(*this, *PrimaryAnimTrack, *SecondaryAnimTrack, Primary, GetSampleRate(), Type))
```

<a id="sym-211755"></a>

## UContextualAnimSceneAsset::GetAlignmentPointsForSecondaryRole::__anon6f215b830602

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 912 · function

```
UContextualAnimSceneAsset::GetAlignmentPointsForSecondaryRole::__anon6f215b830602(const FContextualAnimTrack& AnimTrack)
```

Лямбда AST · строки 912–912

```
912 Захват лямбды — [this]
912 Возвращает AnimTrack.Role == PrimaryRole
```

<a id="sym-211756"></a>

## UContextualAnimSceneAsset::GetAlignmentPointsForSecondaryRole::__anon6f215b830702

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 913 · function

```
UContextualAnimSceneAsset::GetAlignmentPointsForSecondaryRole::__anon6f215b830702(const FContextualAnimTrack& AnimTrack)
```

Лямбда AST · строки 913–913

```
913 Захват лямбды — [this]
913 Возвращает AnimTrack.Role != PrimaryRole
```

<a id="sym-211757"></a>

## UContextualAnimSceneAsset::GetAlignmentPointsForSecondaryRoleConsideringSelectionCriteria

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 923 · function

```
void UContextualAnimSceneAsset::GetAlignmentPointsForSecondaryRoleConsideringSelectionCriteria(EContextualAnimPointType Type,int32 SectionIdx,const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Querier,EContextualAnimCriterionToConsider CriterionToConsider,TArray<FContextualAnimPoint> & OutResult) const
```

AST · строки 923–961

```
925 Если (Sections.IsValidIndex(SectionIdx))
927   Вызывает OutResult.Reset(Sections[SectionIdx].AnimSets.Num())
929   Перебор — for (const FContextualAnimSet& AnimSet : Sections[SectionIdx].AnimSets)
931     Объявляет — const FContextualAnimTrack* PrimaryAnimTrack = AnimSet.Tracks.FindByPredicate([this](const FContextualAnimTrack& AnimTrack) { return AnimTrack.Role == PrimaryRole; });
932     Объявляет — const FContextualAnimTrack* SecondaryAnimTrack = AnimSet.Tracks.FindByPredicate([this](const FContextualAnimTrack& AnimTrack) { return AnimTrack.Role != PrimaryRole; });
934     Если (PrimaryAnimTrack && SecondaryAnimTrack)
936       Объявляет — bool bSuccess = true;
937       Перебор — for (const UContextualAnimSelectionCriterion* Criterion : SecondaryAnimTrack->SelectionCriteria)
939         Если (Criterion)
941           Если ((CriterionToConsider == EContextualAnimCriterionToConsider::All) || (CriterionToConsider == EContextualAnimCriterionToConsider::Spatial && Criterion->Type == EContextualAnimCriterionType::Spatial) || (CriterionToConsider == EContextualAnimCriterionToConsider::Other && Criterion->Type == EContextualAnimCriterionType::Other))
945             Если (!Criterion->DoesQuerierPassCondition(Primary, Querier))
947               Записывает в bSuccess значение false
948               Выходит из ближайшего цикла или switch — break;
954       Если (bSuccess)
956         Вызывает OutResult.Add(GetContextualAnimPoint(*this, *PrimaryAnimTrack, *SecondaryAnimTrack, Primary, GetSampleRate(), Type))
```

<a id="sym-211758"></a>

## UContextualAnimSceneAsset::GetAlignmentPointsForSecondaryRoleConsideringSelectionCriteria::__anon6f215b830802

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 931 · function

```
UContextualAnimSceneAsset::GetAlignmentPointsForSecondaryRoleConsideringSelectionCriteria::__anon6f215b830802(const FContextualAnimTrack& AnimTrack)
```

Лямбда AST · строки 931–931

```
931 Захват лямбды — [this]
931 Возвращает AnimTrack.Role == PrimaryRole
```

<a id="sym-211759"></a>

## UContextualAnimSceneAsset::GetAlignmentPointsForSecondaryRoleConsideringSelectionCriteria::__anon6f215b830902

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 932 · function

```
UContextualAnimSceneAsset::GetAlignmentPointsForSecondaryRoleConsideringSelectionCriteria::__anon6f215b830902(const FContextualAnimTrack& AnimTrack)
```

Лямбда AST · строки 932–932

```
932 Захват лямбды — [this]
932 Возвращает AnimTrack.Role != PrimaryRole
```

<a id="sym-211760"></a>

## UContextualAnimSceneAsset::BP_FindAnimationForRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 966 · function

```
UAnimSequenceBase * UContextualAnimSceneAsset::BP_FindAnimationForRole(int32 SectionIdx,int32 AnimSetIdx,FName Role) const
```

AST · строки 966–970

```
968 Объявляет — const FContextualAnimTrack* AnimTrack = GetAnimTrack(SectionIdx, AnimSetIdx, Role);
969 Возвращает AnimTrack ? AnimTrack->Animation : nullptr
```

<a id="sym-211761"></a>

## UContextualAnimSceneAsset::BP_GetAlignmentTransformForRoleRelativeToWarpPoint

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 972 · function

```
FTransform UContextualAnimSceneAsset::BP_GetAlignmentTransformForRoleRelativeToWarpPoint(int32 SectionIdx,int32 AnimSetIdx,FName Role,float Time) const
```

AST · строки 972–980

```
974 Если (const FContextualAnimTrack* AnimTrack = GetAnimTrack(SectionIdx, AnimSetIdx, Role))
976   Возвращает GetAlignmentTransform(AnimTrack->SectionIdx, AnimTrack->AnimSetIdx, AnimTrack->AnimTrackIdx, 0, Time)
979 Возвращает FTransform::Identity
```

<a id="sym-211762"></a>

## UContextualAnimSceneAsset::BP_GetIKTargetTransformForRoleAtTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 982 · function

```
FTransform UContextualAnimSceneAsset::BP_GetIKTargetTransformForRoleAtTime(int32 SectionIdx,int32 AnimSetIdx,FName Role,FName TrackName,float Time) const
```

AST · строки 982–985

```
984 Возвращает (Sections.IsValidIndex(SectionIdx)) ? Sections[SectionIdx].GetIKTargetTransformForRoleAtTime(AnimSetIdx, Role, TrackName, Time) : FTransform::Identity
```

<a id="sym-211763"></a>

## UContextualAnimSceneAsset::BP_GetIKTargetTransformForBindingAtTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 987 · function

```
FTransform UContextualAnimSceneAsset::BP_GetIKTargetTransformForBindingAtTime(const FContextualAnimSceneBinding & InBinding,FName TrackName,float Time) const
```

AST · строки 987–990

```
989 Возвращает InBinding.GetIKTargetData().ExtractTransformAtTime(TrackName, Time)
```

<a id="sym-211764"></a>

## UContextualAnimSceneAsset::BP_FindAnimSetIndexByAnimation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 992 · function

```
int32 UContextualAnimSceneAsset::BP_FindAnimSetIndexByAnimation(int32 SectionIdx,const UAnimSequenceBase * Animation) const
```

AST · строки 992–1009

```
994 Если (Sections.IsValidIndex(SectionIdx))
996   Перебор — for (const FContextualAnimSet& Set : Sections[SectionIdx].AnimSets)
998     Перебор — for (const FContextualAnimTrack& AnimTrack : Set.Tracks)
1000       Если (AnimTrack.Animation == Animation)
1002         Возвращает AnimTrack.AnimSetIdx
1008 Возвращает INDEX_NONE
```

<a id="sym-211765"></a>

## UContextualAnimSceneAsset::BP_GetStartAndEndTimeForWarpSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSceneAsset.cpp, строка 1011 · function

```
void UContextualAnimSceneAsset::BP_GetStartAndEndTimeForWarpSection(int32 SectionIdx,int32 AnimSetIdx,FName Role,FName WarpSectionName,float & OutStartTime,float & OutEndTime) const
```

AST · строки 1011–1018

```
1013 Записывает в OutStartTime значение OutEndTime = 0.f
1014 Если (const FContextualAnimTrack* AnimTrack = GetAnimTrack(SectionIdx, AnimSetIdx, Role))
1016   Вызывает AnimTrack->GetStartAndEndTimeForWarpSection(WarpSectionName, OutStartTime, OutEndTime)
```

<a id="sym-211766"></a>

## UContextualAnimSelectionCriterion::UContextualAnimSelectionCriterion

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSelectionCriterion.cpp, строка 8 · function

```
UContextualAnimSelectionCriterion::UContextualAnimSelectionCriterion(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-211767"></a>

## UContextualAnimSelectionCriterion::GetSceneAssetOwner

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSelectionCriterion.cpp, строка 13 · function

```
UContextualAnimSceneAsset * UContextualAnimSelectionCriterion::GetSceneAssetOwner() const
```

AST · строки 13–16

```
15 Возвращает Cast<UContextualAnimSceneAsset>(GetOuter())
```

<a id="sym-211768"></a>

## UContextualAnimSelectionCriterion_Blueprint::UContextualAnimSelectionCriterion_Blueprint

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSelectionCriterion.cpp, строка 20 · function

```
UContextualAnimSelectionCriterion_Blueprint::UContextualAnimSelectionCriterion_Blueprint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–23

```
21 Инициализирует — : Super(ObjectInitializer)
22 Пустое тело функции.
```

<a id="sym-211769"></a>

## UContextualAnimSelectionCriterion_Blueprint::GetSceneAsset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSelectionCriterion.cpp, строка 25 · function

```
const UContextualAnimSceneAsset * UContextualAnimSelectionCriterion_Blueprint::GetSceneAsset() const
```

Возвращает результат GetSceneAssetOwner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает GetSceneAssetOwner()
```

<a id="sym-211770"></a>

## UContextualAnimSelectionCriterion_Blueprint::DoesQuerierPassCondition

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSelectionCriterion.cpp, строка 30 · function

```
bool UContextualAnimSelectionCriterion_Blueprint::DoesQuerierPassCondition(const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Querier) const
```

Возвращает результат BP_DoesQuerierPassCondition с аргументами Primary, Querier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает BP_DoesQuerierPassCondition(Primary, Querier)
```

<a id="sym-211771"></a>

## UContextualAnimSelectionCriterion_TriggerArea::UContextualAnimSelectionCriterion_TriggerArea

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSelectionCriterion.cpp, строка 38 · function

```
UContextualAnimSelectionCriterion_TriggerArea::UContextualAnimSelectionCriterion_TriggerArea(const FObjectInitializer & ObjectInitializer)
```

AST · строки 38–46

```
39 Инициализирует — : Super(ObjectInitializer)
42 Вызывает PolygonPoints.Add(FVector(100, -100, 0))
43 Вызывает PolygonPoints.Add(FVector(-100, -100, 0))
44 Вызывает PolygonPoints.Add(FVector(-100, 100, 0))
45 Вызывает PolygonPoints.Add(FVector(100, 100, 0))
```

<a id="sym-211772"></a>

## UContextualAnimSelectionCriterion_TriggerArea::DoesQuerierPassCondition

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSelectionCriterion.cpp, строка 48 · function

```
bool UContextualAnimSelectionCriterion_TriggerArea::DoesQuerierPassCondition(const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Querier) const
```

AST · строки 48–76

```
50 Вызывает check(PolygonPoints.Num() == 4)
52 Объявляет — bool bResult = false;
54 Объявляет — const FTransform PrimaryTransform = Primary.GetTransform();
55 Объявляет — const FTransform QuerierTransform = Querier.GetTransform();
57 Объявляет — const float HalfHeight = FMath::Max((Height / 2.f), 0.f);
58 Объявляет — const float VDist = FMath::Abs((PrimaryTransform.GetLocation().Z + PolygonPoints[0].Z + HalfHeight) - QuerierTransform.GetLocation().Z);
59 Если (VDist <= HalfHeight)
61   Объявляет — const FVector2D TestPoint = FVector2D(QuerierTransform.GetLocation());
62   Объявляет — const int32 NumPoints = PolygonPoints.Num();
63   Объявляет — float AngleSum = 0.0f;
64   Цикл — for (int32 PointIndex = 0; PointIndex < NumPoints; ++PointIndex)
66     Объявляет — const FVector2D& VecAB = FVector2D(PrimaryTransform.TransformPositionNoScale(PolygonPoints[PointIndex])) - TestPoint;
67     Объявляет — const FVector2D& VecAC = FVector2D(PrimaryTransform.TransformPositionNoScale(PolygonPoints[(PointIndex + 1) % NumPoints])) - TestPoint;
68     Объявляет — const float Angle = FMath::Sign(FVector2D::CrossProduct(VecAB, VecAC)) * FMath::Acos(FMath::Clamp(FVector2D::DotProduct(VecAB, VecAC) / (VecAB.Size() * VecAC.Size()), -1.0f, 1.0f));
69     Обновляет AngleSum операцией += с Angle
72   Записывает в bResult значение (FMath::Abs(AngleSum) > 0.001f)
75 Возвращает bResult
```

<a id="sym-211773"></a>

## UContextualAnimSelectionCriterion_Cone::DoesQuerierPassCondition

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSelectionCriterion.cpp, строка 81 · function

```
bool UContextualAnimSelectionCriterion_Cone::DoesQuerierPassCondition(const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Querier) const
```

AST · строки 81–109

```
83 Объявляет — bool bResult = false;
85 Объявляет — const FTransform PrimaryTransform = Primary.GetTransform();
86 Объявляет — const FTransform QuerierTransform = Querier.GetTransform();
87 Объявляет — const float ActualDist = FVector::Dist(PrimaryTransform.GetLocation(), QuerierTransform.GetLocation());
89 Если (ActualDist <= Distance)
91   Объявляет — auto CheckCondition = [this](const FTransform& A, const FTransform& B) { const FVector VecA = (A.GetLocation() - B.GetLocation()).GetSafeNormal2D(); const FVector VecB = B.GetRotation().GetForwardVector().RotateAngleAxis(Offset, FVector::UpVector); return FVector::DotProduct(VecA, VecB) > FMath::Cos(FMath::Clamp(FMath::DegreesToRadians(HalfAngle), 0.f, PI)); };
98   Если (Mode == EContextualAnimCriterionConeMode::ToPrimary)
100     Записывает в bResult значение CheckCondition(PrimaryTransform, QuerierTransform)
102   Иначе
102     Если (Mode == EContextualAnimCriterionConeMode::FromPrimary)
104       Записывает в bResult значение CheckCondition(QuerierTransform, PrimaryTransform)
108 Возвращает bResult
```

<a id="sym-211774"></a>

## UContextualAnimSelectionCriterion_Cone::DoesQuerierPassCondition::__anon1bf8d5ca0102

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSelectionCriterion.cpp, строка 92 · function

```
UContextualAnimSelectionCriterion_Cone::DoesQuerierPassCondition::__anon1bf8d5ca0102(const FTransform& A, const FTransform& B)
```

Лямбда AST · строки 92–96

```
91 Захват лямбды — [this]
93 Объявляет — const FVector VecA = (A.GetLocation() - B.GetLocation()).GetSafeNormal2D();
94 Объявляет — const FVector VecB = B.GetRotation().GetForwardVector().RotateAngleAxis(Offset, FVector::UpVector);
95 Возвращает FVector::DotProduct(VecA, VecB) > FMath::Cos(FMath::Clamp(FMath::DegreesToRadians(HalfAngle), 0.f, PI))
```

<a id="sym-211775"></a>

## UContextualAnimSelectionCriterion_Distance::DoesQuerierPassCondition

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimSelectionCriterion.cpp, строка 114 · function

```
bool UContextualAnimSelectionCriterion_Distance::DoesQuerierPassCondition(const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Querier) const
```

AST · строки 114–131

```
116 Объявляет — const FTransform PrimaryTransform = Primary.GetTransform();
117 Объявляет — const FTransform QuerierTransform = Querier.GetTransform();
119 Объявляет — float Distance = 0.f;
120 Если (Mode == EContextualAnimCriterionDistanceMode::Distance_2D)
122   Записывает в Distance значение FVector::Dist2D(PrimaryTransform.GetLocation(), QuerierTransform.GetLocation())
124 Иначе
124   Если (Mode == EContextualAnimCriterionDistanceMode::Distance_3D)
126     Записывает в Distance значение FVector::Dist(PrimaryTransform.GetLocation(), QuerierTransform.GetLocation())
129 Объявляет — const bool bResult = FMath::IsWithinInclusive(Distance, MinDistance, MaxDistance);
130 Возвращает bResult
```

<a id="sym-211776"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogContextualAnim)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-211777"></a>

## FContextualAnimSceneBinding::SetOverrideData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 25 · function

```
void FContextualAnimSceneBinding::SetOverrideData(const FContextualAnimationOverrideData & InData)
```

AST · строки 25–32

```
27 Записывает в Animation значение InData.AnimSequence
28 Записывает в MeshToScene значение InData.MeshToScene
30 Записывает в AlignmentData значение InData.AlignmentData
31 Записывает в IKTargetData значение InData.IKTargetData
```

<a id="sym-211778"></a>

## FContextualAnimAlignmentTrackContainer::ExtractTransformAtTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 42 · function

```
FTransform FContextualAnimAlignmentTrackContainer::ExtractTransformAtTime(const FName & TrackName,float Time) const
```

AST · строки 42–46

```
44 Объявляет — const int32 TrackIndex = Tracks.TrackNames.IndexOfByKey(TrackName);
45 Возвращает ExtractTransformAtTime(TrackIndex, Time)
```

<a id="sym-211779"></a>

## FContextualAnimAlignmentTrackContainer::ExtractTransformAtTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 48 · function

```
FTransform FContextualAnimAlignmentTrackContainer::ExtractTransformAtTime(int32 TrackIndex,float Time) const
```

AST · строки 48–61

```
50 Объявляет — FTransform AlignmentTransform = FTransform::Identity;
52 Если (Tracks.AnimationTracks.IsValidIndex(TrackIndex))
54   Объявляет — const FRawAnimSequenceTrack& Track = Tracks.AnimationTracks[TrackIndex];
55   Объявляет — const int32 TotalFrames = Track.PosKeys.Num();
56   Объявляет — const float TrackLength = (TotalFrames - 1) * SampleInterval;
57   Вызывает FAnimationUtils::ExtractTransformFromTrack(Track, Time, TotalFrames, TrackLength, EAnimInterpolationType::Linear, AlignmentTransform)
60 Возвращает AlignmentTransform
```

<a id="sym-211780"></a>

## FContextualAnimTrack::GetSyncTimeForWarpSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 63 · function

```
float FContextualAnimTrack::GetSyncTimeForWarpSection(int32 WarpSectionIndex) const
```

AST · строки 63–68

```
65 Объявляет — float StartTime, EndTime;
66 Вызывает GetStartAndEndTimeForWarpSection(WarpSectionIndex, StartTime, EndTime)
67 Возвращает EndTime
```

<a id="sym-211781"></a>

## FContextualAnimTrack::GetSyncTimeForWarpSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 70 · function

```
float FContextualAnimTrack::GetSyncTimeForWarpSection(const FName & WarpSectionName) const
```

AST · строки 70–75

```
72 Объявляет — float StartTime, EndTime;
73 Вызывает GetStartAndEndTimeForWarpSection(WarpSectionName, StartTime, EndTime)
74 Возвращает EndTime
```

<a id="sym-211782"></a>

## FContextualAnimTrack::GetStartAndEndTimeForWarpSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 77 · function

```
void FContextualAnimTrack::GetStartAndEndTimeForWarpSection(int32 WarpSectionIndex,float & OutStartTime,float & OutEndTime) const
```

AST · строки 77–137

```
82 Записывает в OutStartTime значение 0.f
83 Записывает в OutEndTime значение 0.f
85 Если (Animation && WarpSectionIndex >= 0)
87   Объявляет — FName LastWarpTargetName = NAME_None;
88   Объявляет — int32 LastWarpSectionIndex = INDEX_NONE;
90   Цикл — for (int32 Idx = 0; Idx < Animation->Notifies.Num(); Idx++)
92     Объявляет — const FAnimNotifyEvent& NotifyEvent = Animation->Notifies[Idx];
93     Если (const UAnimNotifyState_MotionWarping* Notify = Cast<const UAnimNotifyState_MotionWarping>(NotifyEvent.NotifyStateClass))
95       Если (const URootMotionModifier_Warp* Modifier = Cast<const URootMotionModifier_Warp>(Notify->RootMotionModifier))
97         Объявляет — const FName WarpTargetName = Modifier->WarpTargetName;
98         Если (WarpTargetName != NAME_None)
101           Если (LastWarpSectionIndex == INDEX_NONE)
103             Записывает в LastWarpTargetName значение WarpTargetName
104             Записывает в OutStartTime значение NotifyEvent.GetTriggerTime()
105             Записывает в OutEndTime значение NotifyEvent.GetEndTriggerTime()
106             Записывает в LastWarpSectionIndex значение 0
110           Иначе
110             Если (WarpTargetName == LastWarpTargetName)
112               Записывает в OutStartTime значение NotifyEvent.GetTriggerTime()
113               Записывает в OutEndTime значение NotifyEvent.GetEndTriggerTime()
116             Иначе
119               Если (WarpSectionIndex > LastWarpSectionIndex)
121                 Записывает в LastWarpTargetName значение WarpTargetName
122                 Записывает в OutStartTime значение NotifyEvent.GetTriggerTime()
123                 Записывает в OutEndTime значение NotifyEvent.GetEndTriggerTime()
124                 Операция — LastWarpSectionIndex++
127               Иначе
129                 Выходит из ближайшего цикла или switch — break;
```

<a id="sym-211783"></a>

## FContextualAnimTrack::GetStartAndEndTimeForWarpSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 139 · function

```
void FContextualAnimTrack::GetStartAndEndTimeForWarpSection(const FName & WarpSectionName,float & OutStartTime,float & OutEndTime) const
```

AST · строки 139–179

```
144 Записывает в OutStartTime значение 0.f
145 Записывает в OutEndTime значение 0.f
147 Объявляет — int32 Index = INDEX_NONE;
148 Объявляет — float LastEndTime = 0.f;
149 Если (Animation && WarpSectionName != NAME_None)
151   Цикл — for (int32 Idx = 0; Idx < Animation->Notifies.Num(); Idx++)
153     Объявляет — const FAnimNotifyEvent& NotifyEvent = Animation->Notifies[Idx];
154     Если (const UAnimNotifyState_MotionWarping* Notify = Cast<const UAnimNotifyState_MotionWarping>(NotifyEvent.NotifyStateClass))
156       Если (const URootMotionModifier_Warp* Config = Cast<const URootMotionModifier_Warp>(Notify->RootMotionModifier))
158         Объявляет — const FName WarpTargetName = Config->WarpTargetName;
159         Если (WarpSectionName == WarpTargetName)
161           Объявляет — const float NotifyEndTriggerTime = NotifyEvent.GetEndTriggerTime();
162           Если (NotifyEndTriggerTime > LastEndTime)
164             Записывает в LastEndTime значение NotifyEndTriggerTime
165             Записывает в Index значение Idx
173 Если (Index != INDEX_NONE)
175   Объявляет — const FAnimNotifyEvent& NotifyEvent = Animation->Notifies[Index];
176   Записывает в OutStartTime значение NotifyEvent.GetTriggerTime()
177   Записывает в OutEndTime значение NotifyEvent.GetEndTriggerTime()
```

<a id="sym-211784"></a>

## FContextualAnimTrack::DoesQuerierPassSelectionCriteria

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 181 · function

```
bool FContextualAnimTrack::DoesQuerierPassSelectionCriteria(const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Querier) const
```

AST · строки 181–197

```
183 Перебор — for (const UContextualAnimSelectionCriterion* Criterion : SelectionCriteria)
185   Если (Criterion && !Criterion->DoesQuerierPassCondition(Primary, Querier))
187     Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t\t\t '%ls' condition check failed.", *GetNameSafe(Criterion))
188     Возвращает false
190   Иначе
192     Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t\t\t '%ls' condition check passed.", *GetNameSafe(Criterion))
196 Возвращает true
```

<a id="sym-211785"></a>

## FContextualAnimTrack::GetRootTransformAtTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 199 · function

```
FTransform FContextualAnimTrack::GetRootTransformAtTime(float Time) const
```

AST · строки 199–208

```
201 Объявляет — FTransform RootTransform = FTransform::Identity;
202 Если (Animation)
204   Записывает в RootTransform значение UContextualAnimUtilities::ExtractRootTransformFromAnimation(Animation, Time)
207 Возвращает RootTransform * MeshToScene
```

<a id="sym-211786"></a>

## FContextualAnimSceneBindingContext::SetExternalTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 213 · function

```
void FContextualAnimSceneBindingContext::SetExternalTransform(const FTransform & InTransform)
```

Выполняет присваивание ExternalTransform из InTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–216

```
215 Записывает в ExternalTransform значение InTransform
```

<a id="sym-211787"></a>

## FContextualAnimSceneBindingContext::AddGameplayTag

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 218 · function

```
void FContextualAnimSceneBindingContext::AddGameplayTag(const FGameplayTag & Tag)
```

Передаёт управление ExternalGameplayTags.AddTag с аргументами Tag. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает ExternalGameplayTags.AddTag(Tag)
```

<a id="sym-211788"></a>

## FContextualAnimSceneBindingContext::HasMatchingGameplayTag

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 223 · function

```
bool FContextualAnimSceneBindingContext::HasMatchingGameplayTag(const FGameplayTag & TagToCheck) const
```

Возвращает результат ExternalGameplayTags.HasTag с аргументами TagToCheck. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает ExternalGameplayTags.HasTag(TagToCheck)
```

<a id="sym-211789"></a>

## FContextualAnimSceneBindingContext::HasAllMatchingGameplayTags

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 228 · function

```
bool FContextualAnimSceneBindingContext::HasAllMatchingGameplayTags(const FGameplayTagContainer & TagContainer) const
```

Возвращает результат ExternalGameplayTags.HasAll с аргументами TagContainer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает ExternalGameplayTags.HasAll(TagContainer)
```

<a id="sym-211790"></a>

## FContextualAnimSceneBindingContext::HasAnyMatchingGameplayTags

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 233 · function

```
bool FContextualAnimSceneBindingContext::HasAnyMatchingGameplayTags(const FGameplayTagContainer & TagContainer) const
```

Возвращает результат ExternalGameplayTags.HasAny с аргументами TagContainer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает ExternalGameplayTags.HasAny(TagContainer)
```

<a id="sym-211791"></a>

## FContextualAnimSceneBindingContext::GetTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 238 · function

```
FTransform FContextualAnimSceneBindingContext::GetTransform() const
```

AST · строки 238–254

```
241 Если (ExternalTransform.IsSet())
243   Возвращает ExternalTransform.GetValue()
245 Иначе
245   Если (UContextualAnimSceneActorComponent* Comp = GetSceneActorComponent())
247     Если (AActor* OwnerActor = Comp->GetOwner())
249       Возвращает Comp->AlignmentOffset * OwnerActor->GetActorTransform()
253 Возвращает FTransform::Identity
```

<a id="sym-211792"></a>

## FContextualAnimSceneBindingContext::GetVelocity

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 256 · function

```
FVector FContextualAnimSceneBindingContext::GetVelocity() const
```

AST · строки 256–268

```
258 Если (ExternalVelocity.IsSet())
260   Возвращает ExternalVelocity.GetValue()
262 Иначе
262   Если (AActor* ActorPtr = GetActor())
264     Возвращает ActorPtr->GetVelocity()
267 Возвращает FVector::ZeroVector
```

<a id="sym-211793"></a>

## FContextualAnimSceneBindingContext::GetSceneActorComponent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 270 · function

```
UContextualAnimSceneActorComponent * FContextualAnimSceneBindingContext::GetSceneActorComponent() const
```

AST · строки 270–281

```
272 Если (!CachedSceneActorComp.IsValid() || CachedSceneActorComp->GetOwner() != GetActor())
274   Если (Actor.IsValid())
276     Записывает в CachedSceneActorComp значение Actor->FindComponentByClass<UContextualAnimSceneActorComponent>()
280 Возвращает CachedSceneActorComp.Get()
```

<a id="sym-211794"></a>

## FContextualAnimSceneBindingContext::GetAnimInstance

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 283 · function

```
UAnimInstance * FContextualAnimSceneBindingContext::GetAnimInstance() const
```

AST · строки 283–291

```
285 Если (!CachedAnimInstance.IsValid() || CachedAnimInstance->GetOwningActor() != GetActor())
287   Записывает в CachedAnimInstance значение UContextualAnimUtilities::TryGetAnimInstance(GetActor())
290 Возвращает CachedAnimInstance.Get()
```

<a id="sym-211795"></a>

## FContextualAnimSceneBindingContext::GetSkeletalMeshComponent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 293 · function

```
USkeletalMeshComponent * FContextualAnimSceneBindingContext::GetSkeletalMeshComponent() const
```

AST · строки 293–301

```
295 Если (!CachedSkeletalMesh.IsValid() || CachedSkeletalMesh->GetOwner() != GetActor())
297   Записывает в CachedSkeletalMesh значение UContextualAnimUtilities::TryGetSkeletalMeshComponent(GetActor())
300 Возвращает CachedSkeletalMesh.Get()
```

<a id="sym-211796"></a>

## FContextualAnimSceneBindingContext::GetCharacterMovementComponent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 303 · function

```
UCharacterMovementComponent * FContextualAnimSceneBindingContext::GetCharacterMovementComponent() const
```

AST · строки 303–314

```
305 Если (!CachedMovementComp.IsValid() || CachedMovementComp->GetOwner() != GetActor())
307   Если (Actor.IsValid())
309     Записывает в CachedMovementComp значение Actor->FindComponentByClass<UCharacterMovementComponent>()
313 Возвращает CachedMovementComp.Get()
```

<a id="sym-211797"></a>

## FContextualAnimSceneBindingContext::GetMotionWarpingComponent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 316 · function

```
UMotionWarpingComponent * FContextualAnimSceneBindingContext::GetMotionWarpingComponent() const
```

AST · строки 316–327

```
318 Если (!CachedMotionWarpingComp.IsValid() || CachedMotionWarpingComp->GetOwner() != GetActor())
320   Если (Actor.IsValid())
322     Записывает в CachedMotionWarpingComp значение Actor->FindComponentByClass<UMotionWarpingComponent>()
326 Возвращает CachedMotionWarpingComp.Get()
```

<a id="sym-211798"></a>

## FContextualAnimSceneBinding::FContextualAnimSceneBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 332 · function

```
FContextualAnimSceneBinding::FContextualAnimSceneBinding(const FContextualAnimSceneBindingContext & InContext,const FContextualAnimTrack & InAnimTrack)
```

AST · строки 332–336

```
334 Записывает в Context значение InContext
335 Вызывает SetAnimTrack(InAnimTrack)
```

<a id="sym-211799"></a>

## FContextualAnimSceneBinding::GetIKTargetTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 338 · function

```
FTransform FContextualAnimSceneBinding::GetIKTargetTransform(const FName & TrackName,float Time) const
```

Возвращает результат IKTargetData.ExtractTransformAtTime с аргументами TrackName, Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает IKTargetData.ExtractTransformAtTime(TrackName, Time)
```

<a id="sym-211800"></a>

## FContextualAnimSceneBinding::GetAlignmentTransform

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 343 · function

```
FTransform FContextualAnimSceneBinding::GetAlignmentTransform(const FName & TrackName,float Time) const
```

Возвращает результат AlignmentData.ExtractTransformAtTime с аргументами TrackName, Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает AlignmentData.ExtractTransformAtTime(TrackName, Time)
```

<a id="sym-211801"></a>

## FContextualAnimSceneBinding::SetAnimTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 348 · function

```
void FContextualAnimSceneBinding::SetAnimTrack(const FContextualAnimTrack & InAnimTrack)
```

AST · строки 348–357

```
350 Записывает в SectionIdx значение InAnimTrack.SectionIdx
351 Записывает в AnimSetIdx значение InAnimTrack.AnimSetIdx
352 Записывает в AnimTrackIdx значение InAnimTrack.AnimTrackIdx
353 Записывает в Animation значение InAnimTrack.Animation
354 Записывает в AlignmentData значение InAnimTrack.AlignmentData
355 Записывает в IKTargetData значение InAnimTrack.IKTargetData
356 Записывает в MeshToScene значение InAnimTrack.MeshToScene
```

<a id="sym-211802"></a>

## FContextualAnimSceneBinding::GetAnimMontageInstance

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 359 · function

```
FAnimMontageInstance * FContextualAnimSceneBinding::GetAnimMontageInstance() const
```

AST · строки 359–367

```
361 Если (UAnimInstance* AnimInstance = GetAnimInstance())
363   Возвращает AnimInstance->GetActiveMontageInstance()
366 Возвращает nullptr
```

<a id="sym-211803"></a>

## FContextualAnimSceneBinding::GetAnimMontageTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 369 · function

```
float FContextualAnimSceneBinding::GetAnimMontageTime() const
```

AST · строки 369–373

```
371 Объявляет — const FAnimMontageInstance* MontageInstance = GetAnimMontageInstance();
372 Возвращает MontageInstance ? MontageInstance->GetPosition() : -1.f
```

<a id="sym-211804"></a>

## FContextualAnimSceneBinding::GetCurrentSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 375 · function

```
FName FContextualAnimSceneBinding::GetCurrentSection() const
```

AST · строки 375–379

```
377 Объявляет — const FAnimMontageInstance* MontageInstance = GetAnimMontageInstance();
378 Возвращает MontageInstance ? MontageInstance->GetCurrentSection() : NAME_None
```

<a id="sym-211805"></a>

## FContextualAnimSceneBinding::GetCurrentSectionIndex

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 381 · function

```
int32 FContextualAnimSceneBinding::GetCurrentSectionIndex() const
```

AST · строки 381–390

```
383 Если (const FAnimMontageInstance* MontageInstance = GetAnimMontageInstance())
385   Объявляет — float CurrentPosition;
386   Возвращает MontageInstance->Montage->GetAnimCompositeSectionIndexFromPos(MontageInstance->GetPosition(), CurrentPosition)
389 Возвращает INDEX_NONE
```

<a id="sym-211806"></a>

## FContextualAnimSceneBindings::FContextualAnimSceneBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 395 · function

```
FContextualAnimSceneBindings::FContextualAnimSceneBindings(const UContextualAnimSceneAsset & InSceneAsset,int32 InSectionIdx,int32 InAnimSetIdx)
```

AST · строки 395–404

```
397 Если (ensureAlways(InSceneAsset.HasValidData()))
399   Записывает в SceneAsset значение &InSceneAsset
400   Записывает в SectionIdx_DEPRECATED значение InSectionIdx
401   Записывает в AnimSetIdx_DEPRECATED значение InAnimSetIdx
402   Вызывает GenerateUniqueId()
```

<a id="sym-211807"></a>

## FContextualAnimSceneBindings::FContextualAnimSceneBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 406 · function

```
FContextualAnimSceneBindings::FContextualAnimSceneBindings(const UContextualAnimSceneAsset & InSceneAsset)
```

AST · строки 406–413

```
408 Если (ensureAlways(InSceneAsset.HasValidData()))
410   Записывает в SceneAsset значение &InSceneAsset
411   Вызывает GenerateUniqueId()
```

<a id="sym-211808"></a>

## FContextualAnimSceneBindings::GenerateUniqueId

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 415 · function

```
void FContextualAnimSceneBindings::GenerateUniqueId()
```

AST · строки 415–424

```
417 Объявляет — static uint8 IncrementID = 0;
418 Если (IncrementID >= UINT8_MAX)
420   Записывает в IncrementID значение 0
422 Операция — ++IncrementID
423 Записывает в Id значение IncrementID
```

<a id="sym-211809"></a>

## FContextualAnimSceneBindings::AddReferencedObjects

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 426 · function

```
void FContextualAnimSceneBindings::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 426–432

```
428 Если (SceneAsset)
430   Вызывает Collector.AddReferencedObject(SceneAsset)
```

<a id="sym-211810"></a>

## FContextualAnimSceneBindings::IsValid

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 434 · function

```
bool FContextualAnimSceneBindings::IsValid() const
```

AST · строки 434–437

```
436 Возвращает Id != 0 && SceneAsset && SceneAsset->HasValidData() && Num() > 0
```

<a id="sym-211811"></a>

## FContextualAnimSceneBindings::Reset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 439 · function

```
void FContextualAnimSceneBindings::Reset()
```

AST · строки 439–446

```
441 Записывает в Id значение 0
442 Записывает в SceneAsset значение nullptr
443 Записывает в SectionIdx_DEPRECATED значение INDEX_NONE
444 Записывает в AnimSetIdx_DEPRECATED значение INDEX_NONE
445 Вызывает Data.Reset()
```

<a id="sym-211812"></a>

## FContextualAnimSceneBindings::Clear

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 448 · function

```
void FContextualAnimSceneBindings::Clear()
```

Передаёт управление Data.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 448–451

```
450 Вызывает Data.Reset()
```

<a id="sym-211813"></a>

## FContextualAnimSceneBindings::ShouldSyncAnimation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 453 · function

```
bool FContextualAnimSceneBindings::ShouldSyncAnimation() const
```

AST · строки 453–471

```
455 Объявляет — const FContextualAnimSceneBinding* SyncLeader = GetSyncLeader();
456 Объявляет — const FContextualAnimSceneSection* Section = SyncLeader ? SceneAsset->GetSection(SyncLeader->GetSectionIdx()) : nullptr;
457 Если (Section == nullptr || Section->ShouldSyncAnimations() == false)
459   Возвращает false
462 Цикл — for (int32 Idx = 0; Idx < Data.Num(); Idx++)
464   Если (Data[Idx].GetActor() != SyncLeader->GetActor() && Data[Idx].GetSectionIdx() != SyncLeader->GetSectionIdx())
466     Возвращает false
470 Возвращает true
```

<a id="sym-211814"></a>

## FContextualAnimSceneBindings::ShouldBindingSyncAnimation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 473 · function

```
bool FContextualAnimSceneBindings::ShouldBindingSyncAnimation(const FContextualAnimSceneBinding & Binding) const
```

AST · строки 473–481

```
478 Объявляет — const FContextualAnimSceneBinding* SyncLeader = GetSyncLeader();
479 Объявляет — const FContextualAnimSceneSection* Section = SyncLeader ? SceneAsset->GetSection(SyncLeader->GetSectionIdx()) : nullptr;
480 Возвращает Section && Section->ShouldSyncAnimations() && SyncLeader->GetActor() != Binding.GetActor() && SyncLeader->GetSectionIdx() == Binding.GetSectionIdx()
```

<a id="sym-211815"></a>

## FContextualAnimSceneBindings::AreAllBindingsInTheSameSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 483 · function

```
bool FContextualAnimSceneBindings::AreAllBindingsInTheSameSection() const
```

AST · строки 483–498

```
485 Если (Data.Num() > 1)
487   Объявляет — const int8 SectionIdx = Data[0].GetSectionIdx();
488   Цикл — for (int32 Idx = 1; Idx < Data.Num(); Idx++)
490     Если (Data[Idx].GetSectionIdx() != SectionIdx)
492       Возвращает false
497 Возвращает true
```

<a id="sym-211816"></a>

## FContextualAnimSceneBindings::GetSyncLeader

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 500 · function

```
const FContextualAnimSceneBinding * FContextualAnimSceneBindings::GetSyncLeader() const
```

AST · строки 500–504

```
503 Возвращает IsValid() ? Data.FindByPredicate([this](const FContextualAnimSceneBinding& Item) { return GetRoleFromBinding(Item) != SceneAsset->GetPrimaryRole(); }) : nullptr
```

<a id="sym-211817"></a>

## FContextualAnimSceneBindings::GetSyncLeader::__anonbb24ab4a0102

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 503 · function

```
FContextualAnimSceneBindings::GetSyncLeader::__anonbb24ab4a0102(const FContextualAnimSceneBinding& Item)
```

Лямбда AST · строки 503–503

```
503 Захват лямбды — [this]
503 Возвращает GetRoleFromBinding(Item) != SceneAsset->GetPrimaryRole()
```

<a id="sym-211818"></a>

## FContextualAnimSceneBindings::GetPrimaryBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 506 · function

```
const FContextualAnimSceneBinding * FContextualAnimSceneBindings::GetPrimaryBinding() const
```

AST · строки 506–509

```
508 Возвращает IsValid() ? Data.FindByPredicate([this](const FContextualAnimSceneBinding& Item) { return GetRoleFromBinding(Item) == SceneAsset->GetPrimaryRole(); }) : nullptr
```

<a id="sym-211819"></a>

## FContextualAnimSceneBindings::GetPrimaryBinding::__anonbb24ab4a0202

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 508 · function

```
FContextualAnimSceneBindings::GetPrimaryBinding::__anonbb24ab4a0202(const FContextualAnimSceneBinding& Item)
```

Лямбда AST · строки 508–508

```
508 Захват лямбды — [this]
508 Возвращает GetRoleFromBinding(Item) == SceneAsset->GetPrimaryRole()
```

<a id="sym-211820"></a>

## FContextualAnimSceneBindings::BindActorToRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 511 · function

```
bool FContextualAnimSceneBindings::BindActorToRole(AActor & ActorRef,FName Role,int32 SectionIdx,int32 AnimSetIdx)
```

AST · строки 511–548

```
513 Объявляет — const UContextualAnimSceneActorComponent* Comp = ActorRef.FindComponentByClass<UContextualAnimSceneActorComponent>();
514 Если (Comp == nullptr)
516   Вызывает UE_LOGF(LogContextualAnim, Warning, "FContextualAnimSceneBindings::BindActorToRole. Failed to bind Actor: '%ls' to Role: '%ls'. Reason: Missing SceneActorComp", *GetNameSafe(&ActorRef), *Role.ToString())
518   Возвращает false
521 Если (SceneAsset == nullptr)
523   Вызывает UE_LOGF(LogContextualAnim, Warning, "FContextualAnimSceneBindings::BindActorToRole. Failed to bind Actor: '%ls' (Net Role: %d) to Role: '%ls'. Reason: Invalid SceneAsset", *GetNameSafe(&ActorRef), ActorRef.GetLocalRole(), *Role.ToString())
525   Возвращает false
528 Если (const FContextualAnimSceneBinding* Binding = FindBindingByRole(Role))
530   Вызывает UE_LOGF(LogContextualAnim, Warning, "FContextualAnimSceneBindings::BindActorToRole. Failed to bind Actor: '%ls' to Role: '%ls'. Reason: %ls already bound", *GetNameSafe(&ActorRef), *Role.ToString(), *GetNameSafe(Binding->GetActor()))
532   Возвращает false
535 Объявляет — const FContextualAnimTrack* AnimTrackPtr = SceneAsset->GetAnimTrack(SectionIdx, AnimSetIdx, Role);
536 Если (AnimTrackPtr == nullptr)
538   Вызывает UE_LOGF(LogContextualAnim, Warning, "FContextualAnimSceneBindings::BindActorToRole. Failed to bind Actor: '%ls' to Role: '%ls'. Reason: Can't find valid AnimTrack for it. SceneAsset: %ls SectionIdx: %d AnimSetIdx: %d", *GetNameSafe(&ActorRef), *Role.ToString(), *GetNameSafe(SceneAsset), SectionIdx, AnimSetIdx)
540   Возвращает false
543 Вызывает Data.Add(FContextualAnimSceneBinding(FContextualAnimSceneBindingContext(&ActorRef), *AnimTrackPtr))
545 Вызывает UpdateBindingOverridesIfNeeded()
547 Возвращает true
```

<a id="sym-211821"></a>

## FContextualAnimSceneBindings::GetAnimTrackFromBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 550 · function

```
const FContextualAnimTrack & FContextualAnimSceneBindings::GetAnimTrackFromBinding(const FContextualAnimSceneBinding & Binding) const
```

Границы Ctags · строки 550–568

```
552 Если (!IsValid())
554   Вызывает UE_LOGF(LogContextualAnim, Warning, "FContextualAnimSceneBindings::GetAnimTrackFromBinding Failed. Reason: Invalid Bindings. Bindings ID: %d Num: %d Scene Asset: %ls", GetID(), Num(), *GetNameSafe(GetSceneAsset()))
557   Возвращает FContextualAnimTrack::EmptyTrack
560 Если (const FContextualAnimTrack* AnimTrack = GetSceneAsset()->GetAnimTrack(Binding.SectionIdx, Binding.AnimSetIdx, Binding.AnimTrackIdx))
562   Возвращает *AnimTrack
565 Вызывает UE_LOGF(LogContextualAnim, Warning, "FContextualAnimSceneBindings::GetAnimTrackFromBinding Failed. Reason: Can't find AnimTrack for binding. Bindings ID: %d Num: %d Scene Asset: %ls", GetID(), Num(), *GetNameSafe(GetSceneAsset()))
567 Возвращает FContextualAnimTrack::EmptyTrack
```

<a id="sym-211822"></a>

## FContextualAnimSceneBindings::GetIKTargetDefContainerFromBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 570 · function

```
const FContextualAnimIKTargetDefContainer & FContextualAnimSceneBindings::GetIKTargetDefContainerFromBinding(const FContextualAnimSceneBinding & Binding) const
```

Границы Ctags · строки 570–581

```
572 Если (!IsValid())
574   Вызывает UE_LOGF(LogContextualAnim, Warning, "FContextualAnimSceneBindings::GetIKTargetDefContainerFromBinding Failed. Reason: Invalid Bindings. Bindings ID: %d Num: %d Scene Asset: %ls", GetID(), Num(), *GetNameSafe(GetSceneAsset()))
577   Возвращает FContextualAnimIKTargetDefContainer::EmptyContainer
580 Возвращает GetSceneAsset()->GetIKTargetDefsForRole(GetRoleFromBinding(Binding))
```

<a id="sym-211823"></a>

## FContextualAnimSceneBindings::GetIKTargetTransformFromBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 583 · function

```
FTransform FContextualAnimSceneBindings::GetIKTargetTransformFromBinding(const FContextualAnimSceneBinding & Binding,const FName & TrackName,float Time) const
```

AST · строки 583–599

```
585 Если (!IsValid())
587   Вызывает UE_LOGF(LogContextualAnim, Warning, "FContextualAnimSceneBindings::GetIKTargetTransformFromBinding Failed. Reason: Invalid Bindings. Bindings ID: %d Num: %d Scene Asset: %ls", GetID(), Num(), *GetNameSafe(GetSceneAsset()))
590   Возвращает FTransform::Identity
593 Если (Binding.GetIKTargetData().Tracks.GetNum() > 0)
595   Возвращает Binding.GetIKTargetTransform(TrackName, Time)
598 Возвращает GetSceneAsset()->GetIKTargetTransform(Binding.SectionIdx, Binding.AnimSetIdx, Binding.AnimTrackIdx, TrackName, Time)
```

<a id="sym-211824"></a>

## FContextualAnimSceneBindings::GetAlignmentTransformFromBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 601 · function

```
FTransform FContextualAnimSceneBindings::GetAlignmentTransformFromBinding(const FContextualAnimSceneBinding & Binding,const FName & TrackName,float Time) const
```

AST · строки 601–617

```
603 Если (!IsValid())
605   Вызывает UE_LOGF(LogContextualAnim, Warning, "FContextualAnimSceneBindings::GetAlignmentTransformFromBinding Failed. Reason: Invalid Bindings. Bindings ID: %d Num: %d Scene Asset: %ls", GetID(), Num(), *GetNameSafe(GetSceneAsset()))
608   Возвращает FTransform::Identity
611 Если (Binding.GetAlignmentData().Tracks.GetNum() > 0)
613   Возвращает Binding.GetAlignmentTransform(TrackName, Time)
616 Возвращает GetSceneAsset()->GetAlignmentTransform(Binding.SectionIdx, Binding.AnimSetIdx, Binding.AnimTrackIdx, TrackName, Time)
```

<a id="sym-211825"></a>

## FContextualAnimSceneBindings::GetRoleFromBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 619 · function

```
const FName & FContextualAnimSceneBindings::GetRoleFromBinding(const FContextualAnimSceneBinding & Binding) const
```

Границы Ctags · строки 619–622

```
621 Возвращает GetAnimTrackFromBinding(Binding).Role
```

<a id="sym-211826"></a>

## FContextualAnimSceneBindings::CheckConditions

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 624 · function

```
bool FContextualAnimSceneBindings::CheckConditions(const UContextualAnimSceneAsset & SceneAsset,int32 SectionIdx,int32 AnimSetIdx,const TMap<FName,FContextualAnimSceneBindingContext> & Params)
```

AST · строки 624–707

```
626 Вызывает check(SceneAsset.HasValidData())
628 Объявляет — auto DoCheck = [&SceneAsset, SectionIdx, AnimSetIdx](const FContextualAnimSceneBindingContext& Primary, const FContextualAnimSceneBindingContext& Querier, const FName& Role) { AActor* Actor = Querier.GetActor(); UContextualAnimSceneActorComponent* SceneActorComp = Actor ? Actor->FindComponentByClass<UContextualAnimSceneActorComponent>() : nullptr; if (SceneActorComp == nullptr) { UE_LOGF(LogContextualAnim, Verbose, "\t\t\t Missing ContextualAnimSceneActorComponent on the Actor."); return false; } const FContextualAnimTrack* AnimTrack = SceneAsset.GetAnimTrack(SectionIdx, AnimSetIdx, Role); if (AnimTrack == nullptr) { UE_LOGF(LogContextualAnim, Verbose, "\t\t\t Missing AnimTrack in SceneAsset for role '%ls'.", *Role.ToString()); return false; } if (AnimTrack->DoesQuerierPassSelectionCriteria(Primary, Querier) == false) { return false; } return true; };
654 Объявляет — const FName PrimaryRole = SceneAsset.GetPrimaryRole();
655 Объявляет — const FContextualAnimSceneBindingContext* PrimaryPtr = Params.Find(PrimaryRole);
656 Если (PrimaryPtr == nullptr)
658   Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t\t Missing actor to bind to the primary role '%ls'.", *PrimaryRole.ToString())
659   Возвращает false
664 Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t\t Checking binding conditions for primary role '%ls' (Actor: %ls)", *PrimaryRole.ToString(), *GetNameSafe(PrimaryPtr->GetActor()))
666 Если (DoCheck(*PrimaryPtr, *PrimaryPtr, PrimaryRole) == false)
668   Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t\t Actor '%ls' failed to pass some of the conditions for primary role '%ls'.", *GetNameSafe(PrimaryPtr->GetActor()), *PrimaryRole.ToString())
669   Возвращает false
671 Иначе
673   Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t\t Actor '%ls' passed all the conditions for primary role '%ls'.", *GetNameSafe(PrimaryPtr->GetActor()), *PrimaryRole.ToString())
677 Объявляет — int32 ValidEntries = 1;
678 Перебор — for (const auto& Pair : Params)
680   Объявляет — FName RoleToBind = Pair.Key;
681   Если (RoleToBind != PrimaryRole)
683     Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t\t Checking binding conditions for role '%ls' (Actor: %ls)", *RoleToBind.ToString(), *GetNameSafe(Pair.Value.GetActor()))
684     Если (DoCheck(*PrimaryPtr, Pair.Value, RoleToBind) == false)
686       Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t\t Actor '%ls' failed to pass some of the conditions for role '%ls'.", *GetNameSafe(Pair.Value.GetActor()), *RoleToBind.ToString())
687       Возвращает false
689     Иначе
691       Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t\t Actor '%ls' passed all the conditions for role '%ls'.", *GetNameSafe(Pair.Value.GetActor()), *RoleToBind.ToString())
692       Операция — ValidEntries++
697 Объявляет — const int32 NumMandatoryRoles = SceneAsset.GetNumMandatoryRoles(SectionIdx, AnimSetIdx);
698 Если (ValidEntries < NumMandatoryRoles)
700   Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t Missing mandatory roles %d/%d. SceneAsset: %ls SectionIdx: %d AnimSetIdx: %d", ValidEntries, NumMandatoryRoles, *GetNameSafe(&SceneAsset), SectionIdx, AnimSetIdx)
703   Возвращает false
706 Возвращает true
```

<a id="sym-211827"></a>

## FContextualAnimSceneBindings::CheckConditions::__anonbb24ab4a0302

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 629 · function

```
FContextualAnimSceneBindings::CheckConditions::__anonbb24ab4a0302(const FContextualAnimSceneBindingContext& Primary, const FContextualAnimSceneBindingContext& Querier, const FName& Role)
```

Лямбда AST · строки 629–651

```
628 Захват лямбды — [&SceneAsset, SectionIdx, AnimSetIdx]
630 Объявляет — AActor* Actor = Querier.GetActor();
631 Объявляет — UContextualAnimSceneActorComponent* SceneActorComp = Actor ? Actor->FindComponentByClass<UContextualAnimSceneActorComponent>() : nullptr;
632 Если (SceneActorComp == nullptr)
634   Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t\t\t Missing ContextualAnimSceneActorComponent on the Actor.")
635   Возвращает false
638 Объявляет — const FContextualAnimTrack* AnimTrack = SceneAsset.GetAnimTrack(SectionIdx, AnimSetIdx, Role);
639 Если (AnimTrack == nullptr)
641   Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t\t\t Missing AnimTrack in SceneAsset for role '%ls'.", *Role.ToString())
642   Возвращает false
645 Если (AnimTrack->DoesQuerierPassSelectionCriteria(Primary, Querier) == false)
647   Возвращает false
650 Возвращает true
```

<a id="sym-211828"></a>

## FContextualAnimSceneBindings::TryCreateBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 709 · function

```
bool FContextualAnimSceneBindings::TryCreateBindings(const UContextualAnimSceneAsset & SceneAsset,int32 SectionIdx,int32 AnimSetIdx,const TMap<FName,FContextualAnimSceneBindingContext> & Params,FContextualAnimSceneBindings & OutBindings)
```

AST · строки 709–731

```
711 Вызывает check(SceneAsset.HasValidData())
713 Вызывает OutBindings.Reset()
715 Если (FContextualAnimSceneBindings::CheckConditions(SceneAsset, SectionIdx, AnimSetIdx, Params))
717   Записывает в OutBindings значение FContextualAnimSceneBindings(SceneAsset)
718   Перебор — for (const auto& Pair : Params)
720     Объявляет — const FContextualAnimTrack* AnimTrackPtr = SceneAsset.GetAnimTrack(SectionIdx, AnimSetIdx, Pair.Key);
721     Вызывает check(AnimTrackPtr)
723     Вызывает OutBindings.Data.Add(FContextualAnimSceneBinding(Pair.Value, *AnimTrackPtr))
726   Вызывает check(OutBindings.IsValid())
727   Возвращает true
730 Возвращает false
```

<a id="sym-211829"></a>

## FContextualAnimSceneBindings::TryCreateBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 733 · function

```
bool FContextualAnimSceneBindings::TryCreateBindings(const UContextualAnimSceneAsset & SceneAsset,int32 SectionIdx,int32 AnimSetIdx,const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Secondary,FContextualAnimSceneBindings & OutBindings)
```

AST · строки 733–756

```
735 Вызывает check(SceneAsset.HasValidData())
737 Вызывает OutBindings.Reset()
739 Объявляет — const TArray<FContextualAnimRoleDefinition>& Roles = SceneAsset.GetRolesAsset()->Roles;
740 Если (Roles.Num() > 2)
742   Вызывает UE_LOGF(LogContextualAnim, Warning, "FContextualAnimSceneBindings::TryCreateBindings Failed. Reason: Trying to create bindings with two actors for a SceneAsset with more than two roles. SceneAsset: %ls Num Roles: %d SectionIdx: %d AnimSetIdx: %d", *GetNameSafe(&SceneAsset), Roles.Num(), SectionIdx, AnimSetIdx)
745   Возвращает false
748 Объявляет — TMap<FName, FContextualAnimSceneBindingContext> Params;
749 Перебор — for(const FContextualAnimRoleDefinition& RoleDef : Roles)
751   Объявляет — const FName PrimaryRole = SceneAsset.GetPrimaryRole();
752   Вызывает Params.Add(RoleDef.Name, (RoleDef.Name == PrimaryRole) ? Primary : Secondary)
755 Возвращает TryCreateBindings(SceneAsset, SectionIdx, AnimSetIdx, Params, OutBindings)
```

<a id="sym-211830"></a>

## FContextualAnimSceneBindings::FindAnimSet

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 758 · function

```
int32 FContextualAnimSceneBindings::FindAnimSet(const UContextualAnimSceneAsset & SceneAsset,int32 SectionIdx,const TMap<FName,FContextualAnimSceneBindingContext> & Params)
```

AST · строки 758–845

```
760 Вызывает check(SceneAsset.HasValidData())
762 Объявляет — const FContextualAnimSceneSection* Section = SceneAsset.GetSection(SectionIdx);
763 Если (Section == nullptr)
765   Возвращает INDEX_NONE
768 Объявляет — int32 AnimSetIdxSelected = INDEX_NONE;
769 Объявляет — const int32 NumSets = Section->GetNumAnimSets();
770 Объявляет — int32 NumValid = 0;
772 Вызывает UE_LOGF(LogContextualAnim, Verbose, "Find AnimSet in Section '%d' ('%ls'). NumSets: %d. SceneAsset: %ls", SectionIdx, *Section->GetName().ToString(), NumSets, *GetNameSafe(&SceneAsset))
775 Если (NumSets == 1)
777   Объявляет — const FContextualAnimSet* AnimSet = Section->GetAnimSet(0);
778   Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t Checking binding conditions for AnimSet '0' ('%ls').", *AnimSet->Name.ToString())
780   Если (CheckConditions(SceneAsset, SectionIdx, 0, Params))
782     Записывает в AnimSetIdxSelected значение 0
783     Записывает в NumValid значение 1
785     Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t AnimSet '0' ('%ls') can be selected", *AnimSet->Name.ToString())
787   Иначе
789     Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t AnimSet '0' ('%ls') can NOT be selected.", *AnimSet->Name.ToString())
792 Иначе
792   Если (NumSets > 1)
794     Объявляет — TArray<TTuple<int32, float>, TInlineAllocator<5>> ValidSets;
796     Объявляет — float TotalWeight = 0;
797     Цикл — for (int32 AnimSetIdx = 0; AnimSetIdx < NumSets; AnimSetIdx++)
799       Объявляет — const FContextualAnimSet* AnimSet = Section->GetAnimSet(AnimSetIdx);
800       Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t Checking binding conditions for AnimSet '%d' ('%ls').", AnimSetIdx, *AnimSet->Name.ToString())
802       Если (CheckConditions(SceneAsset, SectionIdx, AnimSetIdx, Params))
804         Объявляет — const float AnimSetRandomWeight = FMath::Max(AnimSet->RandomWeight, 0);
805         Вызывает ValidSets.Add(MakeTuple(AnimSetIdx, AnimSetRandomWeight))
806         Обновляет TotalWeight операцией += с AnimSetRandomWeight
808         Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t AnimSet '%d' ('%ls') can be selected. Adding it to the list of valid sets with a random weight of %.2f.", AnimSetIdx, *AnimSet->Name.ToString(), AnimSetRandomWeight)
811       Иначе
813         Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t AnimSet '%d' ('%ls') can NOT be selected.", AnimSetIdx, *Section->GetAnimSet(AnimSetIdx)->Name.ToString())
819     Вызывает Algo::RandomShuffle(ValidSets)
821     Записывает в NumValid значение ValidSets.Num()
822     Объявляет — float RandomValue = FMath::RandRange(0.f, TotalWeight);
823     Цикл — for (int32 Idx = 0; Idx < NumValid; Idx++)
825       Обновляет RandomValue операцией -= с FMath::Max(ValidSets[Idx].Get<1>(), 0)
826       Если (RandomValue <= 0)
828         Записывает в AnimSetIdxSelected значение ValidSets[Idx].Get<0>()
829         Выходит из ближайшего цикла или switch — break;
834 Если (AnimSetIdxSelected != INDEX_NONE)
836   Вызывает UE_LOGF(LogContextualAnim, Verbose, "Find AnimSet Result: SUCCESS. %d/%d AnimSets have passed the binding conditions. AnimSet '%d' ('%ls') was selected.", NumValid, NumSets, AnimSetIdxSelected, *SceneAsset.GetSection(SectionIdx)->GetAnimSet(AnimSetIdxSelected)->Name.ToString())
839 Иначе
841   Вызывает UE_LOGF(LogContextualAnim, Verbose, "Find AnimSet Result: FAILURE. No AnimSet passed the binding conditions.")
844 Возвращает AnimSetIdxSelected
```

<a id="sym-211831"></a>

## FContextualAnimSceneBindings::TryCreateBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 847 · function

```
bool FContextualAnimSceneBindings::TryCreateBindings(const UContextualAnimSceneAsset & SceneAsset,int32 SectionIdx,const TMap<FName,FContextualAnimSceneBindingContext> & Params,FContextualAnimSceneBindings & OutBindings)
```

AST · строки 847–869

```
849 Вызывает check(SceneAsset.HasValidData())
850 Вызывает OutBindings.Reset()
852 Объявляет — const int32 AnimSetIdxSelected = FindAnimSet(SceneAsset, SectionIdx, Params);
853 Если (AnimSetIdxSelected != INDEX_NONE)
855   Записывает в OutBindings значение FContextualAnimSceneBindings(SceneAsset)
856   Перебор — for (const auto& Pair : Params)
858     Объявляет — const FContextualAnimTrack* AnimTrackPtr = SceneAsset.GetAnimTrack(SectionIdx, AnimSetIdxSelected, Pair.Key);
859     Вызывает check(AnimTrackPtr)
861     Вызывает OutBindings.Data.Add(FContextualAnimSceneBinding(Pair.Value, *AnimTrackPtr))
864   Вызывает check(OutBindings.IsValid())
865   Возвращает true
868 Возвращает false
```

<a id="sym-211832"></a>

## FContextualAnimSceneBindings::FindAnimSetForTransitionTo

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 871 · function

```
int32 FContextualAnimSceneBindings::FindAnimSetForTransitionTo(int32 NewSectionIdx) const
```

AST · строки 871–895

```
873 Если (!IsValid())
875   Вызывает UE_LOGF(LogContextualAnim, Warning, "FContextualAnimSceneBindings::FindAnimSetForTransition Invalid Bindings")
876   Возвращает INDEX_NONE
879 Объявляет — const FContextualAnimSceneSection* Section = GetSceneAsset()->GetSection(NewSectionIdx);
880 Если (Section == nullptr)
882   Вызывает UE_LOGF(LogContextualAnim, Warning, "FContextualAnimSceneBindings::FindAnimSetForTransition. Invalid NewSectionIdx %d", NewSectionIdx)
883   Возвращает INDEX_NONE
886 Объявляет — TMap<FName, FContextualAnimSceneBindingContext> Params;
887 Вызывает Params.Reserve(Num())
888 Перебор — for (const FContextualAnimSceneBinding& Binding : Data)
890   Вызывает Params.Add(GetRoleFromBinding(Binding), Binding.GetContext())
893 Объявляет — const int32 AnimSetIdxSelected = FContextualAnimSceneBindings::FindAnimSet(*GetSceneAsset(), NewSectionIdx, Params);
894 Возвращает AnimSetIdxSelected
```

<a id="sym-211833"></a>

## FContextualAnimSceneBindings::TryCreateBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 897 · function

```
bool FContextualAnimSceneBindings::TryCreateBindings(const UContextualAnimSceneAsset & SceneAsset,int32 SectionIdx,const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Secondary,FContextualAnimSceneBindings & OutBindings)
```

AST · строки 897–920

```
899 Вызывает check(SceneAsset.HasValidData())
901 Вызывает OutBindings.Reset()
903 Объявляет — const TArray<FContextualAnimRoleDefinition>& Roles = SceneAsset.GetRolesAsset()->Roles;
904 Если (Roles.Num() > 2)
906   Вызывает UE_LOGF(LogContextualAnim, Warning, "FContextualAnimSceneBindings::TryCreateBindings Failed. Reason: Trying to create bindings with two actors for a SceneAsset with more than two roles. SceneAsset: %ls Num Roles: %d SectionIdx: %d", *GetNameSafe(&SceneAsset), Roles.Num(), SectionIdx)
909   Возвращает false
912 Объявляет — TMap<FName, FContextualAnimSceneBindingContext> Params;
913 Перебор — for (const FContextualAnimRoleDefinition& RoleDef : Roles)
915   Объявляет — const FName PrimaryRole = SceneAsset.GetPrimaryRole();
916   Вызывает Params.Add(RoleDef.Name, (RoleDef.Name == PrimaryRole) ? Primary : Secondary)
919 Возвращает TryCreateBindings(SceneAsset, SectionIdx, Params, OutBindings)
```

<a id="sym-211834"></a>

## FContextualAnimSceneBindings::CalculateWarpPoints

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 923 · function

```
void FContextualAnimSceneBindings::CalculateWarpPoints(TArray<FContextualAnimWarpPoint> & OutWarpPoints) const
```

AST · строки 923–932

```
927 Объявляет — const FContextualAnimSceneBinding* Binding = IsValid() ? GetPrimaryBinding() : nullptr;
928 Если (Binding)
930   Вызывает CalculateWarpPoints(OutWarpPoints, Binding->GetSectionIdx())
```

<a id="sym-211835"></a>

## FContextualAnimSceneBindings::CalculateWarpPoints

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 934 · function

```
void FContextualAnimSceneBindings::CalculateWarpPoints(TArray<FContextualAnimWarpPoint> & OutWarpPoints,int32 SectionIdx) const
```

AST · строки 934–947

```
936 Если (IsValid())
938   Если (const FContextualAnimSceneSection* Section = GetSceneAsset()->GetSection(SectionIdx))
940     Перебор — for (const FContextualAnimWarpPointDefinition& Def : Section->GetWarpPointDefinitions())
942       Объявляет — FContextualAnimWarpPoint& WarpPoint = OutWarpPoints.AddDefaulted_GetRef();
943       Вызывает CalculateWarpPoint(Def, WarpPoint)
```

<a id="sym-211836"></a>

## FContextualAnimSceneBindings::CalculateWarpPoint

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 949 · function

```
bool FContextualAnimSceneBindings::CalculateWarpPoint(const FContextualAnimWarpPointDefinition & WarpPointDef,FContextualAnimWarpPoint & OutWarpPoint) const
```

AST · строки 949–1038

```
951 Если (!IsValid())
953   Объявляет — const UContextualAnimSceneAsset* Asset = SceneAsset.Get();
954   Вызывает UE_LOGF(LogContextualAnim, Warning, "FContextualAnimSceneBindings::CalculateWarpPoint failed. Reason: Invalid Bindings. Id: %d Asset: %ls HasValidData: %d Num: %d", GetID(), *GetNameSafe(Asset), Asset ? Asset->HasValidData() : 0, Num())
957   Возвращает false
960 Если (WarpPointDef.Mode == EContextualAnimWarpPointDefinitionMode::PrimaryActor)
962   Если (const FContextualAnimSceneBinding* PrimaryBinding = GetPrimaryBinding())
964     Записывает в OutWarpPoint.Name значение WarpPointDef.WarpTargetName
965     Записывает в OutWarpPoint.Transform значение PrimaryBinding->GetTransform()
966     Возвращает true
968   Иначе
970     Вызывает UE_LOGF(LogContextualAnim, VeryVerbose, "FContextualAnimSceneBindings::CalculateWarpPoint failed. Reason: Can't find Primary Binding. Asset: %ls WarpPointDefinitionMode: PrimaryActor WarpTargetName: %ls", *GetNameSafe(SceneAsset.Get()), *WarpPointDef.WarpTargetName.ToString())
974 Иначе
974   Если (WarpPointDef.Mode == EContextualAnimWarpPointDefinitionMode::Socket)
976     Если (const FContextualAnimSceneBinding* PrimaryBinding = GetPrimaryBinding())
978       Если (UMeshComponent* Component = UContextualAnimUtilities::TryGetMeshComponentWithSocket(PrimaryBinding->GetActor(), WarpPointDef.SocketName))
980         Объявляет — const FTransform SocketTransform = Component->GetSocketTransform(WarpPointDef.SocketName, ERelativeTransformSpace::RTS_Actor);
981         Объявляет — FTransform WarpPointTransform = SocketTransform * PrimaryBinding->GetTransform();
982         Вызывает WarpPointTransform.SetScale3D(FVector(1.f))
984         Записывает в OutWarpPoint.Name значение WarpPointDef.WarpTargetName
985         Записывает в OutWarpPoint.Transform значение WarpPointTransform
986         Возвращает true
988       Иначе
990         Вызывает UE_LOGF(LogContextualAnim, VeryVerbose, "FContextualAnimSceneBindings::CalculateWarpPoint failed. Reason: Can't find socket used as warp point in primary actor. Asset: %ls WarpPointDefinitionMode: Socket WarpTargetName: %ls SocketName: %ls Primary Actor: %ls", *GetNameSafe(SceneAsset.Get()), *WarpPointDef.WarpTargetName.ToString(), *WarpPointDef.SocketName.ToString(), *GetNameSafe(PrimaryBinding->GetActor()))
994     Иначе
996       Вызывает UE_LOGF(LogContextualAnim, VeryVerbose, "FContextualAnimSceneBindings::CalculateWarpPoint failed. Reason: Can't find Primary Binding. Asset: %ls WarpPointDefinitionMode: Socket WarpTargetName: %ls SocketName: %ls", *GetNameSafe(SceneAsset.Get()), *WarpPointDef.WarpTargetName.ToString(), *WarpPointDef.SocketName.ToString())
1000   Иначе
1000     Если (WarpPointDef.Mode == EContextualAnimWarpPointDefinitionMode::Custom)
1002       Объявляет — const FContextualAnimWarpPointCustomParams& Params = WarpPointDef.Params;
1004       Если (const FContextualAnimSceneBinding* Binding = FindBindingByRole(Params.Origin))
1006         Записывает в OutWarpPoint.Name значение WarpPointDef.WarpTargetName
1007         Если (Params.bAlongClosestDistance)
1009           Если (const FContextualAnimSceneBinding* OtherBinding = FindBindingByRole(Params.OtherRole))
1011             Объявляет — const FTransform T1 = Binding->GetTransform();
1012             Объявляет — const FTransform T2 = OtherBinding->GetTransform();
1014             Вызывает OutWarpPoint.Transform.SetLocation(FMath::Lerp<FVector>(T1.GetLocation(), T2.GetLocation(), Params.Weight))
1015             Вызывает OutWarpPoint.Transform.SetRotation((T2.GetLocation() - T1.GetLocation()).GetSafeNormal2D().ToOrientationQuat())
1016             Возвращает true
1018           Иначе
1020             Вызывает UE_LOGF(LogContextualAnim, VeryVerbose, "FContextualAnimSceneBindings::CalculateWarpPoint failed. Reason: Can't find binding for Params.OtherRole. Asset: %ls WarpPointDefinitionMode: Custom WarpTargetName: %ls Params.OtherRole: %ls", *GetNameSafe(SceneAsset.Get()), *WarpPointDef.WarpTargetName.ToString(), *Params.OtherRole.ToString())
1024         Иначе
1026           Записывает в OutWarpPoint.Transform значение Binding->GetTransform()
1027           Возвращает true
1030       Иначе
1032         Вызывает UE_LOGF(LogContextualAnim, VeryVerbose, "FContextualAnimSceneBindings::CalculateWarpPoint failed. Reason: Can't find binding for Params.Origin. Asset: %ls WarpPointDefinitionMode: Custom WarpTargetName: %ls Params.Origin: %ls", *GetNameSafe(SceneAsset.Get()), *WarpPointDef.WarpTargetName.ToString(), *Params.Origin.ToString())
1037 Возвращает false
```

<a id="sym-211837"></a>

## FContextualAnimSceneBindings::TransitionTo

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 1040 · function

```
void FContextualAnimSceneBindings::TransitionTo(int32 NewSectionIdx,int32 NewAnimSetIdx)
```

AST · строки 1040–1061

```
1042 Если (!IsValid())
1044   Вызывает UE_LOGF(LogContextualAnim, Warning, "FContextualAnimSceneBindings::TransitionTo NewSectionIdx: %d NewAnimSetIdx: %d Failed. Reason: Invalid Bindings. Bindings ID: %d Num: %d Scene Asset: %ls.", NewSectionIdx, NewAnimSetIdx, GetID(), Num(), *GetNameSafe(GetSceneAsset()))
1046   Завершает вызов без значения
1049 Если (const FContextualAnimSet* AnimSet = SceneAsset->GetAnimSet(NewSectionIdx, NewAnimSetIdx))
1051   Перебор — for (FContextualAnimSceneBinding& Binding : Data)
1053     Если (const FContextualAnimTrack* AnimTrack = SceneAsset->GetAnimTrack(NewSectionIdx, NewAnimSetIdx, GetRoleFromBinding(Binding)))
1055       Вызывает Binding.SetAnimTrack(*AnimTrack)
1059   Вызывает UpdateBindingOverridesIfNeeded()
```

<a id="sym-211838"></a>

## FContextualAnimSceneBindings::RemoveActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 1063 · function

```
bool FContextualAnimSceneBindings::RemoveActor(AActor & ActorRef)
```

AST · строки 1063–1075

```
1065 Цикл — for (int32 Idx = 0; Idx < Data.Num(); Idx++)
1067   Если (Data[Idx].GetActor() == &ActorRef)
1069     Вызывает Data.RemoveAt(Idx)
1070     Возвращает true
1074 Возвращает false
```

<a id="sym-211839"></a>

## FContextualAnimSceneBindings::SetOverrideProvider

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 1077 · function

```
void FContextualAnimSceneBindings::SetOverrideProvider(const TScriptInterface<IContextualAnimOverrideInterface> & Provider)
```

AST · строки 1077–1081

```
1079 Записывает в OverrideProviderInterface значение Provider
1080 Вызывает UpdateBindingOverridesIfNeeded()
```

<a id="sym-211840"></a>

## FContextualAnimSceneBindings::UpdateBindingOverridesIfNeeded

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimTypes.cpp, строка 1083 · function

```
bool FContextualAnimSceneBindings::UpdateBindingOverridesIfNeeded()
```

AST · строки 1083–1120

```
1085 Если (OverrideProviderInterface == nullptr)
1087   Возвращает false
1090 Если (SceneAsset == nullptr)
1092   Возвращает false
1095 Перебор — for (FContextualAnimSceneBinding& Binding : Data)
1097   Объявляет — const FContextualAnimTrack* AnimTrack = SceneAsset->GetAnimTrack(Binding.SectionIdx, Binding.AnimSetIdx, GetRoleFromBinding(Binding));
1098   Если (AnimTrack)
1100     Объявляет — FContextualAnimationOverrideData OverrideData(*AnimTrack);
1101     Если (OverrideProviderInterface->GetCASAnimationDataOverride(Binding, *this, *AnimTrack, OverrideData))
1103       Вызывает Binding.SetOverrideData(OverrideData)
1108 Перебор — for (FContextualAnimSceneBinding& Binding : Data)
1111   Если (SceneAsset->ShouldPrecomputeAlignmentTracks())
1113     Вызывает UContextualAnimUtilities::GenerateAlignmentTrack(*SceneAsset, Binding, *this, Binding.GetAlignmentData())
1116   Вызывает UContextualAnimUtilities::GenerateIKTargetTrack(*SceneAsset, Binding, *this, Binding.GetIKTargetData())
1119 Возвращает true
```

<a id="sym-211841"></a>

## UContextualAnimUtilities::ExtractLocalSpacePose

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 24 · function

```
void UContextualAnimUtilities::ExtractLocalSpacePose(const UAnimSequenceBase * Animation,const FBoneContainer & BoneContainer,float Time,bool bExtractRootMotion,FCompactPose & OutPose)
```

AST · строки 24–44

```
26 Вызывает OutPose.SetBoneContainer(&BoneContainer)
28 Объявляет — FBlendedCurve Curve;
29 Вызывает Curve.InitFrom(BoneContainer)
31 Объявляет — FAnimExtractContext Context(static_cast<double>(Time), bExtractRootMotion);
33 Объявляет — UE::Anim::FStackAttributeContainer Attributes;
34 Объявляет — FAnimationPoseData AnimationPoseData(OutPose, Curve, Attributes);
35 Если (const UAnimSequence* AnimSequence = Cast<UAnimSequence>(Animation))
37   Вызывает AnimSequence->GetBonePose(AnimationPoseData, Context)
39 Иначе
39   Если (const UAnimMontage* AnimMontage = Cast<UAnimMontage>(Animation))
41     Объявляет — const FAnimTrack& AnimTrack = AnimMontage->SlotAnimTracks[0].AnimTrack;
42     Вызывает AnimTrack.GetAnimationPose(AnimationPoseData, Context)
```

<a id="sym-211842"></a>

## UContextualAnimUtilities::ExtractComponentSpacePose

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 46 · function

```
void UContextualAnimUtilities::ExtractComponentSpacePose(const UAnimSequenceBase * Animation,const FBoneContainer & BoneContainer,float Time,bool bExtractRootMotion,FCSPose<FCompactPose> & OutPose)
```

AST · строки 46–51

```
48 Объявляет — FCompactPose Pose;
49 Вызывает ExtractLocalSpacePose(Animation, BoneContainer, Time, bExtractRootMotion, Pose)
50 Вызывает OutPose.InitPose(MoveTemp(Pose))
```

<a id="sym-211843"></a>

## UContextualAnimUtilities::ExtractRootMotionFromAnimation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 53 · function

```
FTransform UContextualAnimUtilities::ExtractRootMotionFromAnimation(const UAnimSequenceBase * Animation,float StartTime,float EndTime)
```

AST · строки 53–66

```
55 Если (const UAnimMontage* Anim = Cast<UAnimMontage>(Animation))
57   Возвращает Anim->ExtractRootMotionFromTrackRange(StartTime, EndTime, FAnimExtractContext())
60 Если (const UAnimSequence* Anim = Cast<UAnimSequence>(Animation))
62   Возвращает Anim->ExtractRootMotionFromRange(StartTime, EndTime, FAnimExtractContext())
65 Возвращает FTransform::Identity
```

<a id="sym-211844"></a>

## UContextualAnimUtilities::ExtractRootTransformFromAnimation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 68 · function

```
FTransform UContextualAnimUtilities::ExtractRootTransformFromAnimation(const UAnimSequenceBase * Animation,float Time)
```

AST · строки 68–87

```
70 Если (const UAnimMontage* AnimMontage = Cast<UAnimMontage>(Animation))
72   Если (const FAnimSegment* Segment = AnimMontage->SlotAnimTracks[0].AnimTrack.GetSegmentAtTime(Time))
74     Если (const UAnimSequence* AnimSequence = Cast<UAnimSequence>(Segment->GetAnimReference()))
76       Объявляет — const float AnimSequenceTime = Segment->ConvertTrackPosToAnimPos(Time);
77       Возвращает AnimSequence->ExtractRootTrackTransform(FAnimExtractContext(static_cast<double>(AnimSequenceTime)), nullptr)
81 Иначе
81   Если (const UAnimSequence* AnimSequence = Cast<UAnimSequence>(Animation))
83     Возвращает AnimSequence->ExtractRootTrackTransform(FAnimExtractContext(static_cast<double>(Time)), nullptr)
86 Возвращает FTransform::Identity
```

<a id="sym-211845"></a>

## UContextualAnimUtilities::BP_DrawDebugPose

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 89 · function

```
void UContextualAnimUtilities::BP_DrawDebugPose(const UObject * WorldContextObject,const UAnimSequenceBase * Animation,float Time,FTransform LocalToWorldTransform,FLinearColor Color,float LifeTime,float Thickness)
```

AST · строки 89–98

```
91 Если (GEngine)
93   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
95     Вызывает DrawPose(World, Animation, Time, LocalToWorldTransform, Color, LifeTime, Thickness)
```

<a id="sym-211846"></a>

## UContextualAnimUtilities::DrawPose

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 100 · function

```
void UContextualAnimUtilities::DrawPose(const UWorld * World,const UAnimSequenceBase * Animation,float Time,FTransform LocalToWorldTransform,FLinearColor Color,float LifeTime,float Thickness)
```

AST · строки 100–110

```
102 Если (World)
104   Объявляет — auto DrawFunction = [World](const FVector& LineStart, const FVector& LineEnd, const FColor& Color, float LifeTime, float Thickness) { DrawDebugLine(World, LineStart, LineEnd, Color, false, LifeTime, 0, Thickness); };
108   Вызывает DrawPose(Animation, Time, LocalToWorldTransform, Color, LifeTime, Thickness, DrawFunction)
```

<a id="sym-211847"></a>

## UContextualAnimUtilities::DrawPose::__anon5bc62a110102

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 104 · function

```
UContextualAnimUtilities::DrawPose::__anon5bc62a110102(const FVector& LineStart, const FVector& LineEnd, const FColor& Color, float LifeTime, float Thickness)
```

Лямбда AST · строки 104–106

```
104 Захват лямбды — [World]
105 Вызывает DrawDebugLine(World, LineStart, LineEnd, Color, false, LifeTime, 0, Thickness)
```

<a id="sym-211848"></a>

## UContextualAnimUtilities::DrawPose

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 112 · function

```
void UContextualAnimUtilities::DrawPose(FPrimitiveDrawInterface * PDI,const UAnimSequenceBase * Animation,float Time,FTransform LocalToWorldTransform,FLinearColor Color,float Thickness)
```

AST · строки 112–122

```
114 Если (PDI)
116   Объявляет — auto DrawFunction = [PDI](const FVector& LineStart, const FVector& LineEnd, const FColor& Color, float LifeTime, float Thickness) { PDI->DrawLine(LineStart, LineEnd, Color, 0, Thickness); };
120   Вызывает DrawPose(Animation, Time, LocalToWorldTransform, Color, 0, Thickness, DrawFunction)
```

<a id="sym-211849"></a>

## UContextualAnimUtilities::DrawPose::__anon5bc62a110202

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 116 · function

```
UContextualAnimUtilities::DrawPose::__anon5bc62a110202(const FVector& LineStart, const FVector& LineEnd, const FColor& Color, float LifeTime, float Thickness)
```

Лямбда AST · строки 116–118

```
116 Захват лямбды — [PDI]
117 Вызывает PDI->DrawLine(LineStart, LineEnd, Color, 0, Thickness)
```

<a id="sym-211850"></a>

## UContextualAnimUtilities::DrawPose

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 124 · function

```
void UContextualAnimUtilities::DrawPose(const UAnimSequenceBase * Animation,float Time,FTransform LocalToWorldTransform,FLinearColor Color,float LifeTime,float Thickness,FDrawLineFunction DrawFunction)
```

AST · строки 124–163

```
126 Объявляет — FMemMark Mark(FMemStack::Get());
128 Записывает в Time значение FMath::Clamp(Time, 0.f, Animation->GetPlayLength())
130 Объявляет — const int32 TotalBones = Animation->GetSkeleton()->GetReferenceSkeleton().GetNum();
131 Объявляет — TArray<FBoneIndexType> RequiredBoneIndexArray;
132 Вызывает RequiredBoneIndexArray.Reserve(TotalBones)
133 Цикл — for (int32 Idx = 0; Idx < TotalBones; Idx++)
135   Вызывает RequiredBoneIndexArray.Add(Idx)
138 Объявляет — FBoneContainer BoneContainer(RequiredBoneIndexArray, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::DisallowAll), *Animation->GetSkeleton());
139 Объявляет — FCSPose<FCompactPose> ComponentSpacePose;
140 Вызывает UContextualAnimUtilities::ExtractComponentSpacePose(Animation, BoneContainer, Time, true, ComponentSpacePose)
142 Цикл — for (int32 Index = 0; Index < ComponentSpacePose.GetPose().GetNumBones(); ++Index)
144   Объявляет — const FCompactPoseBoneIndex CompactPoseBoneIndex = FCompactPoseBoneIndex(Index);
145   Объявляет — const FCompactPoseBoneIndex ParentIndex = ComponentSpacePose.GetPose().GetParentBoneIndex(CompactPoseBoneIndex);
146   Объявляет — FVector Start, End;
148   Объявляет — const FTransform Transform = ComponentSpacePose.GetComponentSpaceTransform(CompactPoseBoneIndex) * LocalToWorldTransform;
150   Если (ParentIndex.GetInt() >= 0)
152     Записывает в Start значение (ComponentSpacePose.GetComponentSpaceTransform(ParentIndex) * LocalToWorldTransform).GetLocation()
153     Записывает в End значение Transform.GetLocation()
155   Иначе
157     Записывает в Start значение LocalToWorldTransform.GetLocation()
158     Записывает в End значение Transform.GetLocation()
161   Вызывает DrawFunction(Start, End, Color.ToFColor(false), LifeTime, Thickness)
```

<a id="sym-211851"></a>

## UContextualAnimUtilities::DrawDebugAnimSet

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 165 · function

```
void UContextualAnimUtilities::DrawDebugAnimSet(const UWorld * World,const UContextualAnimSceneAsset & SceneAsset,const FContextualAnimSet & AnimSet,float Time,const FTransform & ToWorldTransform,const FColor & Color,float LifeTime,float Thickness)
```

AST · строки 165–183

```
167 Если (World)
169   Перебор — for (const FContextualAnimTrack& AnimTrack : AnimSet.Tracks)
171     Объявляет — const FTransform Transform = (FTransform(SceneAsset.GetMeshToComponentForRole(AnimTrack.Role).GetRotation()) * SceneAsset.GetAlignmentTransform(AnimTrack, 0, Time)) * ToWorldTransform;
173     Если (const UAnimSequenceBase* Animation = AnimTrack.Animation)
175       Вызывает DrawPose(World, Animation, Time, Transform, Color, LifeTime, Thickness)
177     Иначе
179       Вызывает DrawDebugCoordinateSystem(World, Transform.GetLocation(), Transform.Rotator(), 50.f, false, LifeTime, 0, Thickness)
```

<a id="sym-211852"></a>

## UContextualAnimUtilities::FindFirstWarpingWindowForWarpTarget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 185 · function

```
const FAnimNotifyEvent * UContextualAnimUtilities::FindFirstWarpingWindowForWarpTarget(const UAnimSequenceBase * Animation,FName WarpTargetName)
```

AST · строки 185–207

```
187 Если (Animation)
189   Возвращает Animation->Notifies.FindByPredicate([WarpTargetName](const FAnimNotifyEvent& NotifyEvent) { if (const UAnimNotifyState_MotionWarping* Notify = Cast<UAnimNotifyState_MotionWarping>(NotifyEvent.NotifyStateClass)) { if (const URootMotionModifier_Warp* Modifier = Cast<URootMotionModifier_Warp>(Notify->RootMotionModifier)) { if (Modifier->WarpTargetName == WarpTargetName) { return true; } } } return false; })
206 Возвращает nullptr
```

<a id="sym-211853"></a>

## UContextualAnimUtilities::FindFirstWarpingWindowForWarpTarget::__anon5bc62a110302

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 190 · function

```
UContextualAnimUtilities::FindFirstWarpingWindowForWarpTarget::__anon5bc62a110302(const FAnimNotifyEvent& NotifyEvent)
```

Лямбда AST · строки 190–203

```
189 Захват лямбды — [WarpTargetName]
191 Если (const UAnimNotifyState_MotionWarping* Notify = Cast<UAnimNotifyState_MotionWarping>(NotifyEvent.NotifyStateClass))
193   Если (const URootMotionModifier_Warp* Modifier = Cast<URootMotionModifier_Warp>(Notify->RootMotionModifier))
195     Если (Modifier->WarpTargetName == WarpTargetName)
197       Возвращает true
202 Возвращает false
```

<a id="sym-211854"></a>

## UContextualAnimUtilities::TryGetMeshComponentWithSocket

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 209 · function

```
UMeshComponent * UContextualAnimUtilities::TryGetMeshComponentWithSocket(const AActor * Actor,FName SocketName)
```

AST · строки 209–224

```
211 Если (Actor)
213   Объявляет — TInlineComponentArray<UMeshComponent*> Components(Actor);
214   Перебор — for (UMeshComponent* Component : Components)
216     Если (Component && Component->DoesSocketExist(SocketName))
218       Возвращает Component
223 Возвращает nullptr
```

<a id="sym-211855"></a>

## UContextualAnimUtilities::TryGetSkeletalMeshComponent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 226 · function

```
USkeletalMeshComponent * UContextualAnimUtilities::TryGetSkeletalMeshComponent(const AActor * Actor)
```

AST · строки 226–246

```
228 Объявляет — USkeletalMeshComponent* SkelMeshComp = nullptr;
229 Если (Actor)
231   Если (const ACharacter* Character = Cast<const ACharacter>(Actor))
233     Записывает в SkelMeshComp значение Character->GetMesh()
235   Иначе
235     Если (Actor->GetClass()->ImplementsInterface(UContextualAnimActorInterface::StaticClass()))
237       Записывает в SkelMeshComp значение IContextualAnimActorInterface::Execute_GetMesh(Actor)
239     Иначе
241       Записывает в SkelMeshComp значение Actor->FindComponentByClass<USkeletalMeshComponent>()
245 Возвращает SkelMeshComp
```

<a id="sym-211856"></a>

## UContextualAnimUtilities::TryGetAnimInstance

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 248 · function

```
UAnimInstance * UContextualAnimUtilities::TryGetAnimInstance(const AActor * Actor)
```

AST · строки 248–256

```
250 Если (USkeletalMeshComponent* SkelMeshComp = UContextualAnimUtilities::TryGetSkeletalMeshComponent(Actor))
252   Возвращает SkelMeshComp->GetAnimInstance()
255 Возвращает nullptr
```

<a id="sym-211857"></a>

## UContextualAnimUtilities::TryGetActiveAnimMontageInstance

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 258 · function

```
FAnimMontageInstance * UContextualAnimUtilities::TryGetActiveAnimMontageInstance(const AActor * Actor)
```

AST · строки 258–266

```
260 Если (UAnimInstance* AnimInstance = UContextualAnimUtilities::TryGetAnimInstance(Actor))
262   Возвращает AnimInstance->GetActiveMontageInstance()
265 Возвращает nullptr
```

<a id="sym-211858"></a>

## UContextualAnimUtilities::GetSyncTimeForWarpSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 268 · function

```
float UContextualAnimUtilities::GetSyncTimeForWarpSection(const UAnimSequenceBase * Animation,const FName & WarpSectionName)
```

AST · строки 268–273

```
270 Объявляет — float StartTime, EndTime;
271 Вызывает GetStartAndEndTimeForWarpSection(Animation, WarpSectionName, StartTime, EndTime)
272 Возвращает EndTime
```

<a id="sym-211859"></a>

## UContextualAnimUtilities::GetStartAndEndTimeForWarpSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 275 · function

```
void UContextualAnimUtilities::GetStartAndEndTimeForWarpSection(const UAnimSequenceBase * Animation,const FName & WarpSectionName,float & OutStartTime,float & OutEndTime)
```

AST · строки 275–315

```
280 Записывает в OutStartTime значение 0.f
281 Записывает в OutEndTime значение 0.f
283 Объявляет — int32 Index = INDEX_NONE;
284 Объявляет — float LastEndTime = 0.f;
285 Если (Animation && WarpSectionName != NAME_None)
287   Цикл — for (int32 Idx = 0; Idx < Animation->Notifies.Num(); Idx++)
289     Объявляет — const FAnimNotifyEvent& NotifyEvent = Animation->Notifies[Idx];
290     Если (const UAnimNotifyState_MotionWarping* Notify = Cast<const UAnimNotifyState_MotionWarping>(NotifyEvent.NotifyStateClass))
292       Если (const URootMotionModifier_Warp* Config = Cast<const URootMotionModifier_Warp>(Notify->RootMotionModifier))
294         Объявляет — const FName WarpTargetName = Config->WarpTargetName;
295         Если (WarpSectionName == WarpTargetName)
297           Объявляет — const float NotifyEndTriggerTime = NotifyEvent.GetEndTriggerTime();
298           Если (NotifyEndTriggerTime > LastEndTime)
300             Записывает в LastEndTime значение NotifyEndTriggerTime
301             Записывает в Index значение Idx
309 Если (Index != INDEX_NONE)
311   Объявляет — const FAnimNotifyEvent& NotifyEvent = Animation->Notifies[Index];
312   Записывает в OutStartTime значение NotifyEvent.GetTriggerTime()
313   Записывает в OutEndTime значение NotifyEvent.GetEndTriggerTime()
```

<a id="sym-211860"></a>

## UContextualAnimUtilities::GetStartAndEndTimeForWarpSection

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 317 · function

```
FName UContextualAnimUtilities::GetStartAndEndTimeForWarpSection(const UAnimSequenceBase * Animation,int32 DesiredWarpSectionOrdinal,float & OutStartTime,float & OutEndTime)
```

AST · строки 317–384

```
319 Записывает в OutStartTime значение 0.f
320 Записывает в OutEndTime значение 0.f
322 Если (Animation && DesiredWarpSectionOrdinal >= 0)
324   Объявляет — FName CurrentSectionName = NAME_None;
325   Объявляет — int32 CurrentSectionOrdinal = INDEX_NONE;
327   Цикл — for (int32 Idx = 0; Idx < Animation->Notifies.Num(); Idx++)
329     Объявляет — const FAnimNotifyEvent& NotifyEvent = Animation->Notifies[Idx];
330     Если (const UAnimNotifyState_MotionWarping* Notify = Cast<const UAnimNotifyState_MotionWarping>(NotifyEvent.NotifyStateClass))
332       Если (const URootMotionModifier_Warp* Modifier = Cast<const URootMotionModifier_Warp>(Notify->RootMotionModifier))
334         Объявляет — const FName WarpTargetName = Modifier->WarpTargetName;
335         Если (WarpTargetName != NAME_None)
338           Если (CurrentSectionOrdinal == INDEX_NONE)
340             Записывает в CurrentSectionName значение WarpTargetName
341             Записывает в CurrentSectionOrdinal значение 0
342             Записывает в OutStartTime значение NotifyEvent.GetTriggerTime()
343             Записывает в OutEndTime значение NotifyEvent.GetEndTriggerTime()
347           Иначе
347             Если (WarpTargetName == CurrentSectionName)
349               Записывает в OutEndTime значение FMath::Max(OutEndTime, NotifyEvent.GetEndTriggerTime())
352             Иначе
356               Если (CurrentSectionOrdinal == DesiredWarpSectionOrdinal)
358                 Выходит из ближайшего цикла или switch — break;
362               Записывает в CurrentSectionName значение WarpTargetName
363               Операция — CurrentSectionOrdinal++
364               Записывает в OutStartTime значение NotifyEvent.GetTriggerTime()
365               Записывает в OutEndTime значение NotifyEvent.GetEndTriggerTime()
373   Если (CurrentSectionOrdinal != DesiredWarpSectionOrdinal)
375     Записывает в OutStartTime значение 0.f
376     Записывает в OutEndTime значение 0.f
377     Возвращает NAME_None
380   Возвращает CurrentSectionName
383 Возвращает NAME_None
```

<a id="sym-211861"></a>

## UContextualAnimUtilities::GenerateAlignmentTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 386 · function

```
void UContextualAnimUtilities::GenerateAlignmentTrack(const UContextualAnimSceneAsset & SceneAsset,const FContextualAnimSceneBinding & InBinding,const FContextualAnimSceneBindings & InBindings,FContextualAnimAlignmentTrackContainer & Container)
```

AST · строки 386–459

```
388 Если (!SceneAsset.ShouldPrecomputeAlignmentTracks())
390   Вызывает Container.Empty()
391   Завершает вызов без значения
398 Объявляет — FMemMark Mark(FMemStack::Get());
402 Объявляет — int32 SectionIndex = InBinding.GetSectionIdx();
403 Объявляет — int32 AnimSetIndex = InBinding.GetAnimSetIdx();
405 Объявляет — const FContextualAnimSceneSection* AnimSection = SceneAsset.GetSection(SectionIndex);
406 Объявляет — const FContextualAnimSet* AnimSet = AnimSection->GetAnimSet(AnimSetIndex);
408 Объявляет — const FName& Role = InBindings.GetRoleFromBinding(InBinding);
410 Объявляет — const FTransform MeshToComponentInverse = FTransform(SceneAsset.GetMeshToComponentForRole(Role).GetRotation()).Inverse();
411 Объявляет — const float SampleInterval = 1.f / SceneAsset.GetSampleRate();
414 Объявляет — const int32 TotalTracks = AnimSection->GetWarpPointDefinitions().Num();
415 Вызывает Container.Initialize(TotalTracks, SampleInterval)
416 Цикл — for (int32 Idx = 0; Idx < TotalTracks; Idx++)
418   Вызывает Container.Tracks.TrackNames.Add(AnimSection->GetWarpPointDefinitions()[Idx].WarpTargetName)
419   Вызывает Container.Tracks.AnimationTracks.AddZeroed()
422 Если (const UAnimSequenceBase* Animation = InBinding.GetAnimation())
424   Объявляет — float Time = 0.f;
425   Объявляет — float EndTime = Animation->GetPlayLength();
426   Объявляет — int32 SampleIndex = 0;
427   Цикл с условием — while (Time < EndTime)
429     Записывает в Time значение FMath::Clamp(SampleIndex * SampleInterval, 0.f, EndTime)
430     Операция — SampleIndex++
432     Объявляет — const FTransform RootTransform = MeshToComponentInverse * (UContextualAnimUtilities::ExtractRootTransformFromAnimation(Animation, Time) * InBinding.GetMeshToScene());
434     Цикл — for (int32 Idx = 0; Idx < TotalTracks; Idx++)
436       Объявляет — const FTransform* WarpPointTransform = AnimSet->WarpPoints.Find(AnimSection->GetWarpPointDefinitions()[Idx].WarpTargetName);
437       Объявляет — const FTransform RootRelativeToWarpPoint = WarpPointTransform ? RootTransform.GetRelativeTransform(*WarpPointTransform) : RootTransform;
439       Объявляет — FRawAnimSequenceTrack& AlignmentTrack = Container.Tracks.AnimationTracks[Idx];
440       Вызывает AlignmentTrack.PosKeys.Add(FVector3f(RootRelativeToWarpPoint.GetLocation()))
441       Вызывает AlignmentTrack.RotKeys.Add(FQuat4f(RootRelativeToWarpPoint.GetRotation()))
445 Иначе
447   Объявляет — const FTransform RootTransform = MeshToComponentInverse *InBinding.GetMeshToScene();
449   Цикл — for (int32 Idx = 0; Idx < TotalTracks; Idx++)
451     Объявляет — const FTransform* WarpPointTransform = AnimSet->WarpPoints.Find(AnimSection->GetWarpPointDefinitions()[Idx].WarpTargetName);
452     Объявляет — const FTransform RootRelativeToWarpPoint = WarpPointTransform ? RootTransform.GetRelativeTransform(*WarpPointTransform) : RootTransform;
454     Объявляет — FRawAnimSequenceTrack& SceneTrack = Container.Tracks.AnimationTracks[Idx];
455     Вызывает SceneTrack.PosKeys.Add(FVector3f(RootRelativeToWarpPoint.GetLocation()))
456     Вызывает SceneTrack.RotKeys.Add(FQuat4f(RootRelativeToWarpPoint.GetRotation()))
```

<a id="sym-211862"></a>

## UContextualAnimUtilities::ExtractPoseIgnoringForceRootLock

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 461 · function

```
void UContextualAnimUtilities::ExtractPoseIgnoringForceRootLock(UAnimSequenceBase * AnimSequenceBase,const FBoneContainer & BoneContainer,float Time,bool bExtractRootMotion,FCSPose<FCompactPose> & OutPose)
```

AST · строки 461–485

```
463 Объявляет — UAnimSequence* AnimSequence = nullptr;
464 Если (UAnimMontage* AnimMontage = Cast<UAnimMontage>(AnimSequenceBase))
466   Если (AnimMontage->SlotAnimTracks.Num() > 0)
468     Объявляет — const float ClampedTime = FMath::Clamp(Time, 0.f, AnimMontage->CalculateSequenceLength());
469     Если (FAnimSegment* Segment = AnimMontage->SlotAnimTracks[0].AnimTrack.GetSegmentAtTime(ClampedTime))
471       Записывает в AnimSequence значение Cast<UAnimSequence>(Segment->GetAnimReference())
475 Иначе
477   Записывает в AnimSequence значение Cast<UAnimSequence>(AnimSequenceBase)
480 Если (AnimSequence)
482   Объявляет — TGuardValue<bool> ForceRootLockGuard(AnimSequence->bForceRootLock, false);
483   Вызывает UContextualAnimUtilities::ExtractComponentSpacePose(AnimSequenceBase, BoneContainer, Time, bExtractRootMotion, OutPose)
```

<a id="sym-211863"></a>

## UContextualAnimUtilities::GetCompactPoseBoneIndexFromPose

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 487 · function

```
FCompactPoseBoneIndex UContextualAnimUtilities::GetCompactPoseBoneIndexFromPose(const FCSPose<FCompactPose> & Pose,const FName & BoneName)
```

AST · строки 487–500

```
489 Объявляет — const FBoneContainer& BoneContainer = Pose.GetPose().GetBoneContainer();
490 Цикл — for (int32 Idx = Pose.GetPose().GetNumBones() - 1; Idx >= 0; Idx--)
492   Если (BoneContainer.GetReferenceSkeleton().GetBoneName(BoneContainer.GetBoneIndicesArray()[Idx]) == BoneName)
494     Возвращает FCompactPoseBoneIndex(Idx)
498 Вызывает checkf(false, TEXT("BoneName: %s Pose.Asset: %s Pose.NumBones: %d"), *BoneName.ToString(), *GetNameSafe(Pose.GetPose().GetBoneContainer().GetAsset()), Pose.GetPose().GetNumBones())
499 Возвращает FCompactPoseBoneIndex(INDEX_NONE)
```

<a id="sym-211864"></a>

## UContextualAnimUtilities::GenerateIKTargetTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 502 · function

```
void UContextualAnimUtilities::GenerateIKTargetTrack(const UContextualAnimSceneAsset & SceneAsset,const FContextualAnimSceneBinding & InBinding,const FContextualAnimSceneBindings & InBindings,FContextualAnimAlignmentTrackContainer & Container)
```

AST · строки 502–679

```
508 Объявляет — FMemMark Mark(FMemStack::Get());
510 Объявляет — const FName& Role = InBindings.GetRoleFromBinding(InBinding);
511 Объявляет — const TArray<FContextualAnimIKTargetDefinition>& IKTargetDefs = SceneAsset.GetIKTargetDefsForRole(Role).IKTargetDefs;
513 Если (IKTargetDefs.Num() == 0)
515   Завершает вызов без значения
518 Если (UAnimSequenceBase* Animation = InBinding.GetAnimation())
520   Вызывает UE_LOGF(LogContextualAnim, Log, "Generating IK Target Tracks. Animation: %ls", *GetNameSafe(Animation))
522   Объявляет — const float SampleInterval = 1.f / SceneAsset.GetSampleRate();
524   Объявляет — TArray<FBoneIndexType> RequiredBoneIndexArray;
527   Операция — struct FPoseExtractionHelper { //const FContextualAnimTrack* TargetAnimTrackPtr = nullptr; const FContextualAnimSceneBinding* TargetBindingPtr = nullptr; TArray<TTuple<FName, FName, int32, FName, int32>> BonesData; //0: GoalName, 1: MyBoneName 2: MyBoneIndex, 3: TargetBoneName, 4: TargetBoneIndex }
534   Объявляет — TMap<FName, FPoseExtractionHelper> PoseExtractionHelperMap;
535   Вызывает PoseExtractionHelperMap.Reserve(IKTargetDefs.Num())
538   Объявляет — int32 TotalTracks = 0;
539   Перебор — for (const FContextualAnimIKTargetDefinition& IKTargetDef : IKTargetDefs)
541     Если (IKTargetDef.Provider == EContextualAnimIKTargetProvider::Autogenerated)
543       Объявляет — const FName TargetRole = IKTargetDef.TargetRoleName;
545       Объявляет — FPoseExtractionHelper* DataPtr = PoseExtractionHelperMap.Find(TargetRole);
546       Если (DataPtr == nullptr)
549         Объявляет — const FContextualAnimSceneBinding* TargetBinding = InBindings.FindBindingByRole(TargetRole);
551         Записывает в DataPtr значение &PoseExtractionHelperMap.Add(TargetRole)
552         Записывает в DataPtr->TargetBindingPtr значение TargetBinding
555       Объявляет — const FName BoneName = IKTargetDef.BoneName;
556       Объявляет — const int32 BoneIndex = Animation->GetSkeleton()->GetReferenceSkeleton().FindBoneIndex(BoneName);
557       Если (BoneIndex == INDEX_NONE)
559         Вызывает UE_LOGF(LogContextualAnim, Warning, "\t Can't find BoneIndex. BoneName: %ls Animation: %ls Skel: %ls", *BoneName.ToString(), *GetNameSafe(Animation), *GetNameSafe(Animation->GetSkeleton()))
562         Переходит к следующей итерации — continue;
567       Объявляет — FName TargetBoneName = IKTargetDef.TargetBoneName;
568       Объявляет — const UAnimSequenceBase* TargetAnimation = DataPtr->TargetBindingPtr->GetAnimation();
570       Объявляет — const int32 TargetBoneIndex = TargetAnimation ? TargetAnimation->GetSkeleton()->GetReferenceSkeleton().FindBoneIndex(TargetBoneName) : INDEX_NONE;
571       Если (TargetBoneIndex == INDEX_NONE)
573         Вызывает UE_LOGF(LogContextualAnim, Log, "\t Can't find TargetBoneIndex. BoneName: %ls Animation: %ls Skel: %ls. Track for this bone will be relative to the origin of the target role.", *TargetBoneName.ToString(), *GetNameSafe(TargetAnimation), TargetAnimation ? *GetNameSafe(TargetAnimation->GetSkeleton()) : nullptr)
576         Записывает в TargetBoneName значение NAME_None
579       Вызывает RequiredBoneIndexArray.AddUnique(BoneIndex)
581       Вызывает DataPtr->BonesData.Add(MakeTuple(IKTargetDef.GoalName, BoneName, BoneIndex, TargetBoneName, TargetBoneIndex))
582       Операция — TotalTracks++
584       Вызывает UE_LOGF(LogContextualAnim, Log, "\t Bone added for extraction. GoalName: %ls BoneName: %ls (%d) TargetRole: %ls TargetAnimation: %ls TargetBone: %ls (%d)", *IKTargetDef.GoalName.ToString(), *BoneName.ToString(), BoneIndex, *TargetRole.ToString(), *GetNameSafe(TargetAnimation), *TargetBoneName.ToString(), TargetBoneIndex)
589   Если (TotalTracks > 0)
592     Вызывает Animation->GetSkeleton()->GetReferenceSkeleton().EnsureParentsExistAndSort(RequiredBoneIndexArray)
593     Объявляет — FBoneContainer BoneContainer = FBoneContainer(RequiredBoneIndexArray, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::DisallowAll), *Animation->GetSkeleton());
596     Вызывает Container.Initialize(TotalTracks, SampleInterval)
597     Вызывает Container.Tracks.TrackNames.AddZeroed(TotalTracks)
598     Вызывает Container.Tracks.AnimationTracks.AddZeroed(TotalTracks)
600     Объявляет — float Time = 0.f;
601     Объявляет — float EndTime = Animation->GetPlayLength();
602     Объявляет — int32 SampleIndex = 0;
603     Цикл с условием — while (Time < EndTime)
605       Записывает в Time значение FMath::Clamp(SampleIndex * SampleInterval, 0.f, EndTime)
606       Операция — SampleIndex++
609       Объявляет — FCSPose<FCompactPose> ComponentSpacePose;
610       Вызывает UContextualAnimUtilities::ExtractPoseIgnoringForceRootLock(Animation, BoneContainer, Time, false, ComponentSpacePose)
613       Перебор — for (auto& Data : PoseExtractionHelperMap)
616         Объявляет — FCSPose<FCompactPose> OtherComponentSpacePose;
617         Объявляет — TArray<FBoneIndexType> OtherRequiredBoneIndexArray;
618         Объявляет — FBoneContainer OtherBoneContainer;
619         Объявляет — UAnimSequenceBase* OtherAnimation = Data.Value.TargetBindingPtr->GetAnimation();
620         Если (OtherAnimation)
623           Вызывает OtherRequiredBoneIndexArray.Reserve(Data.Value.BonesData.Num())
624           Цикл — for (int32 Idx = 0; Idx < Data.Value.BonesData.Num(); Idx++)
626             Объявляет — const int32 TargetBoneIndex = Data.Value.BonesData[Idx].Get<4>();
627             Если (TargetBoneIndex != INDEX_NONE)
629               Вызывает OtherRequiredBoneIndexArray.AddUnique(TargetBoneIndex)
633           Если (OtherRequiredBoneIndexArray.Num() > 0)
636             Вызывает OtherAnimation->GetSkeleton()->GetReferenceSkeleton().EnsureParentsExistAndSort(OtherRequiredBoneIndexArray)
637             Записывает в OtherBoneContainer значение FBoneContainer(OtherRequiredBoneIndexArray, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::DisallowAll), *OtherAnimation->GetSkeleton())
640             Вызывает UContextualAnimUtilities::ExtractPoseIgnoringForceRootLock(OtherAnimation, OtherBoneContainer, Time, false, OtherComponentSpacePose)
644         Цикл — for (int32 Idx = 0; Idx < Data.Value.BonesData.Num(); Idx++)
646           Объявляет — const FName TrackName = Data.Value.BonesData[Idx].Get<0>();
647           Записывает в Container.Tracks.TrackNames[Idx] значение TrackName
650           Объявляет — const FName BoneName = Data.Value.BonesData[Idx].Get<1>();
651           Объявляет — const FCompactPoseBoneIndex BoneIndex = UContextualAnimUtilities::GetCompactPoseBoneIndexFromPose(ComponentSpacePose, BoneName);
652           Объявляет — const FTransform BoneTransform = (ComponentSpacePose.GetComponentSpaceTransform(BoneIndex) * InBinding.GetMeshToScene());
655           Объявляет — FTransform OtherBoneTransform = Data.Value.TargetBindingPtr->GetMeshToScene();
656           Объявляет — const FName TargetBoneName = Data.Value.BonesData[Idx].Get<3>();
657           Если (TargetBoneName != NAME_None)
659             Объявляет — const FCompactPoseBoneIndex OtherBoneIndex = UContextualAnimUtilities::GetCompactPoseBoneIndexFromPose(OtherComponentSpacePose, TargetBoneName);
660             Записывает в OtherBoneTransform значение (OtherComponentSpacePose.GetComponentSpaceTransform(OtherBoneIndex) * Data.Value.TargetBindingPtr->GetMeshToScene())
664           Объявляет — const FTransform BoneRelativeToOther = BoneTransform.GetRelativeTransform(OtherBoneTransform);
667           Объявляет — FRawAnimSequenceTrack& NewTrack = Container.Tracks.AnimationTracks[Idx];
668           Вызывает NewTrack.PosKeys.Add(FVector3f(BoneRelativeToOther.GetLocation()))
669           Вызывает NewTrack.RotKeys.Add(FQuat4f(BoneRelativeToOther.GetRotation()))
671           Вызывает UE_LOGF(LogContextualAnim, Verbose, "\t\t Animation: %ls Time: %f BoneName: %ls (T: %ls) Target Animation: %ls TargetBoneName: %ls (T: %ls)", *GetNameSafe(Animation), Time, *BoneName.ToString(), *BoneTransform.GetLocation().ToString(), *GetNameSafe(OtherAnimation), *TargetBoneName.ToString(), *OtherBoneTransform.GetLocation().ToString())
```

<a id="sym-211865"></a>

## UContextualAnimUtilities::BP_Montage_GetSectionStartAndEndTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 681 · function

```
void UContextualAnimUtilities::BP_Montage_GetSectionStartAndEndTime(const UAnimMontage * Montage,int32 SectionIndex,float & OutStartTime,float & OutEndTime)
```

AST · строки 681–687

```
683 Если (Montage)
685   Вызывает Montage->GetSectionStartAndEndTime(SectionIndex, OutStartTime, OutEndTime)
```

<a id="sym-211866"></a>

## UContextualAnimUtilities::BP_Montage_GetSectionTimeLeftFromPos

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 689 · function

```
float UContextualAnimUtilities::BP_Montage_GetSectionTimeLeftFromPos(const UAnimMontage * Montage,float Position)
```

AST · строки 689–693

```
692 Возвращает Montage ? (const_cast<UAnimMontage*>(Montage))->GetSectionTimeLeftFromPos(Position) : -1.f
```

<a id="sym-211867"></a>

## UContextualAnimUtilities::BP_Montage_GetSectionLength

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 695 · function

```
float UContextualAnimUtilities::BP_Montage_GetSectionLength(const UAnimMontage * Montage,int32 SectionIndex)
```

AST · строки 695–698

```
697 Возвращает Montage ? Montage->GetSectionLength(SectionIndex) : -1.f
```

<a id="sym-211868"></a>

## UContextualAnimUtilities::DrawSector

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 700 · function

```
void UContextualAnimUtilities::DrawSector(FPrimitiveDrawInterface & PDI,const FVector & Origin,const FVector & Direction,float MinDistance,float MaxDistance,float MinAngle,float MaxAngle,const FLinearColor & Color,uint8 DepthPriority,float Thickness,bool bDashedLine)
```

AST · строки 700–770

```
702 Если (MinAngle == 0 && MaxAngle == 0)
704   Вызывает DrawCircle(&PDI, Origin, FVector(1, 0, 0), FVector(0, 1, 0), Color, 30.f, 12, SDPG_World, 1.f)
705   Завершает вызов без значения
709 Объявляет — const FVector LeftDirection = Direction.RotateAngleAxis(MinAngle, FVector::UpVector);
710 Объявляет — const FVector RightDirection = Direction.RotateAngleAxis(MaxAngle, FVector::UpVector);
712 Если (bDashedLine)
714   Вызывает DrawDashedLine(&PDI, Origin + (LeftDirection * MinDistance), Origin + (LeftDirection * MaxDistance), Color, 10.f, DepthPriority)
715   Вызывает DrawDashedLine(&PDI, Origin + (RightDirection * MinDistance), Origin + (RightDirection * MaxDistance), Color, 10.f, DepthPriority)
717 Иначе
719   Вызывает PDI.DrawLine(Origin + (LeftDirection * MinDistance), Origin + (LeftDirection * MaxDistance), Color, DepthPriority, Thickness)
720   Вызывает PDI.DrawLine(Origin + (RightDirection * MinDistance), Origin + (RightDirection * MaxDistance), Color, DepthPriority, Thickness)
724 Объявляет — FVector LastDirection = LeftDirection;
725 Объявляет — float Angle = MinAngle;
726 Цикл с условием — while (Angle < MaxAngle)
728   Записывает в Angle значение FMath::Clamp<float>(Angle + 10, MinAngle, MaxAngle)
730   Объявляет — const float Length = MinDistance;
731   Объявляет — const FVector NewDirection = Direction.RotateAngleAxis(Angle, FVector::UpVector);
732   Объявляет — const FVector LineStart = Origin + (LastDirection * Length);
733   Объявляет — const FVector LineEnd = Origin + (NewDirection * Length);
735   Если (bDashedLine)
737     Вызывает DrawDashedLine(&PDI, LineStart, LineEnd, Color, 10.f, DepthPriority)
739   Иначе
741     Вызывает PDI.DrawLine(LineStart, LineEnd, Color, DepthPriority, Thickness)
744   Записывает в LastDirection значение NewDirection
748 Записывает в LastDirection значение LeftDirection
749 Записывает в Angle значение MinAngle
750 Цикл с условием — while (Angle < MaxAngle)
752   Записывает в Angle значение FMath::Clamp<float>(Angle + 10, MinAngle, MaxAngle)
754   Объявляет — const float Length = MaxDistance;
755   Объявляет — const FVector NewDirection = Direction.RotateAngleAxis(Angle, FVector::UpVector);
756   Объявляет — const FVector LineStart = Origin + (LastDirection * Length);
757   Объявляет — const FVector LineEnd = Origin + (NewDirection * Length);
759   Если (bDashedLine)
761     Вызывает DrawDashedLine(&PDI, LineStart, LineEnd, Color, 10.f, DepthPriority)
763   Иначе
765     Вызывает PDI.DrawLine(LineStart, LineEnd, Color, DepthPriority, Thickness)
768   Записывает в LastDirection значение NewDirection
```

<a id="sym-211869"></a>

## UContextualAnimUtilities::BP_CreateContextualAnimSceneBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 772 · function

```
bool UContextualAnimUtilities::BP_CreateContextualAnimSceneBindings(const UContextualAnimSceneAsset * SceneAsset,const TMap<FName,FContextualAnimSceneBindingContext> & Params,FContextualAnimSceneBindings & OutBindings)
```

AST · строки 772–782

```
774 Если (SceneAsset == nullptr || !SceneAsset->HasValidData())
776   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_CreateContextualAnimSceneBindings Failed. Reason: Invalid or Empty SceneAsset (%ls)", *GetNameSafe(SceneAsset))
777   Возвращает false
780 Объявляет — const int32 SectionIdx = 0;
781 Возвращает FContextualAnimSceneBindings::TryCreateBindings(*SceneAsset, SectionIdx, Params, OutBindings)
```

<a id="sym-211870"></a>

## UContextualAnimUtilities::BP_CreateContextualAnimSceneBindingsForTwoActors

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 784 · function

```
bool UContextualAnimUtilities::BP_CreateContextualAnimSceneBindingsForTwoActors(const UContextualAnimSceneAsset * SceneAsset,const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Secondary,FContextualAnimSceneBindings & OutBindings)
```

AST · строки 784–794

```
786 Если (SceneAsset == nullptr || !SceneAsset->HasValidData())
788   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_CreateContextualAnimSceneBindingsForTwoActors Failed. Reason: Invalid or Empty SceneAsset (%ls)", *GetNameSafe(SceneAsset))
789   Возвращает false
792 Объявляет — const int32 SectionIdx = 0;
793 Возвращает FContextualAnimSceneBindings::TryCreateBindings(*SceneAsset, SectionIdx, Primary, Secondary, OutBindings)
```

<a id="sym-211871"></a>

## UContextualAnimUtilities::BP_AddContextualAnimationOverrideProvider

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 796 · function

```
void UContextualAnimUtilities::BP_AddContextualAnimationOverrideProvider(FContextualAnimSceneBindings & InBindings,TScriptInterface<IContextualAnimOverrideInterface> & OverrideProvider,FContextualAnimSceneBindings & OutBindings)
```

AST · строки 796–800

```
798 Вызывает InBindings.SetOverrideProvider(OverrideProvider)
799 Записывает в OutBindings значение InBindings
```

<a id="sym-211872"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetIndices

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 805 · function

```
void UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetIndices(const FContextualAnimSceneBindings & Bindings,int32 & SectionIdx,int32 & AnimSetIdx)
```

AST · строки 805–832

```
809 Если (!Bindings.IsValid())
811   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetIndices Failed. Reason: Invalid Bindings. SceneAsset: %ls", *GetNameSafe(Bindings.GetSceneAsset()))
812   Завершает вызов без значения
815 Если (!Bindings.AreAllBindingsInTheSameSection())
817   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetIndices Failed. Reason: Not all the actors are in the same section. SceneAsset: %ls", *GetNameSafe(Bindings.GetSceneAsset()))
819   Завершает вызов без значения
822 Объявляет — const FContextualAnimSceneBinding* PrimaryBinding = Bindings.GetPrimaryBinding();
823 Если (PrimaryBinding == nullptr)
825   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetIndices Failed. Reason: Can't find Primary Binding. SceneAsset: %ls", *GetNameSafe(Bindings.GetSceneAsset()))
827   Завершает вызов без значения
830 Записывает в SectionIdx значение PrimaryBinding->GetSectionIdx()
831 Записывает в AnimSetIdx значение PrimaryBinding->GetAnimSetIdx()
```

<a id="sym-211873"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetBindingByRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 834 · function

```
const FContextualAnimSceneBinding & UContextualAnimUtilities::BP_SceneBindings_GetBindingByRole(const FContextualAnimSceneBindings & Bindings,FName Role)
```

Границы Ctags · строки 834–842

```
836 Если (const FContextualAnimSceneBinding* SceneActorData = Bindings.FindBindingByRole(Role))
838   Возвращает *SceneActorData
841 Возвращает FContextualAnimSceneBinding::InvalidBinding
```

<a id="sym-211874"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetBindingByActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 844 · function

```
const FContextualAnimSceneBinding & UContextualAnimUtilities::BP_SceneBindings_GetBindingByActor(const FContextualAnimSceneBindings & Bindings,const AActor * Actor)
```

Границы Ctags · строки 844–852

```
846 Если (const FContextualAnimSceneBinding* SceneActorData = Bindings.FindBindingByActor(Actor))
848   Возвращает *SceneActorData
851 Возвращает FContextualAnimSceneBinding::InvalidBinding
```

<a id="sym-211875"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetPrimaryBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 854 · function

```
const FContextualAnimSceneBinding & UContextualAnimUtilities::BP_SceneBindings_GetPrimaryBinding(const FContextualAnimSceneBindings & Bindings)
```

Границы Ctags · строки 854–862

```
856 Если (const FContextualAnimSceneBinding* SceneActorData = Bindings.GetPrimaryBinding())
858   Возвращает *SceneActorData
861 Возвращает FContextualAnimSceneBinding::InvalidBinding
```

<a id="sym-211876"></a>

## UContextualAnimUtilities::BP_SceneBindings_CalculateWarpPoints

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 864 · function

```
void UContextualAnimUtilities::BP_SceneBindings_CalculateWarpPoints(const FContextualAnimSceneBindings & Bindings,TArray<FContextualAnimWarpPoint> & OutWarpPoints)
```

AST · строки 864–890

```
868 Если (!Bindings.IsValid())
870   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_CalculateWarpPoints Failed. Reason: Invalid Bindings. SceneAsset: %ls", *GetNameSafe(Bindings.GetSceneAsset()))
871   Завершает вызов без значения
874 Если (!Bindings.AreAllBindingsInTheSameSection())
876   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_CalculateWarpPoints Failed. Reason: Not all the actors are in the same section. SceneAsset: %ls", *GetNameSafe(Bindings.GetSceneAsset()))
878   Завершает вызов без значения
881 Объявляет — const FContextualAnimSceneBinding* PrimaryBinding = Bindings.GetPrimaryBinding();
882 Если (PrimaryBinding == nullptr)
884   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_CalculateWarpPoints Failed. Reason: Can't find Primary Binding. SceneAsset: %ls", *GetNameSafe(Bindings.GetSceneAsset()))
886   Завершает вызов без значения
889 Вызывает BP_SceneBindings_CalculateWarpPointsForSectionAtIndex(Bindings, PrimaryBinding->GetSectionIdx(), OutWarpPoints)
```

<a id="sym-211877"></a>

## UContextualAnimUtilities::BP_SceneBindings_CalculateWarpPointsForSectionAtIndex

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 892 · function

```
void UContextualAnimUtilities::BP_SceneBindings_CalculateWarpPointsForSectionAtIndex(const FContextualAnimSceneBindings & Bindings,int32 SectionIdx,TArray<FContextualAnimWarpPoint> & OutWarpPoints)
```

Передаёт управление Bindings.CalculateWarpPoints с аргументами OutWarpPoints, SectionIdx. Сам вызов записан как отдельная инструкция.

AST · строки 892–895

```
894 Вызывает Bindings.CalculateWarpPoints(OutWarpPoints, SectionIdx)
```

<a id="sym-211878"></a>

## UContextualAnimUtilities::BP_SceneBindings_AddOrUpdateWarpTargetsForBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 897 · function

```
void UContextualAnimUtilities::BP_SceneBindings_AddOrUpdateWarpTargetsForBindings(const FContextualAnimSceneBindings & Bindings)
```

AST · строки 897–923

```
901 Если (!Bindings.IsValid())
903   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_AddOrUpdateWarpTargetsForBindings Failed. Reason: Invalid Bindings. SceneAsset: %ls", *GetNameSafe(Bindings.GetSceneAsset()))
904   Завершает вызов без значения
907 Если (!Bindings.AreAllBindingsInTheSameSection())
909   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_AddOrUpdateWarpTargetsForBindings Failed. Reason: Not all the actors are in the same section. SceneAsset: %ls", *GetNameSafe(Bindings.GetSceneAsset()))
911   Завершает вызов без значения
914 Объявляет — const FContextualAnimSceneBinding* PrimaryBinding = Bindings.GetPrimaryBinding();
915 Если (PrimaryBinding == nullptr)
917   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_AddOrUpdateWarpTargetsForBindings Failed. Reason: Can't find Primary Binding. SceneAsset: %ls", *GetNameSafe(Bindings.GetSceneAsset()))
919   Завершает вызов без значения
922 Вызывает BP_SceneBindings_AddOrUpdateWarpTargetsForSectionAtIndex(Bindings, PrimaryBinding->GetSectionIdx())
```

<a id="sym-211879"></a>

## UContextualAnimUtilities::BP_SceneBindings_AddOrUpdateWarpTargetsForSectionAtIndex

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 925 · function

```
void UContextualAnimUtilities::BP_SceneBindings_AddOrUpdateWarpTargetsForSectionAtIndex(const FContextualAnimSceneBindings & Bindings,int32 SectionIdx)
```

AST · строки 925–960

```
927 Если (!Bindings.IsValid())
929   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_AddOrUpdateWarpTargetsForBindings Failed. Reason: Invalid Bindings. SceneAsset: %ls", *GetNameSafe(Bindings.GetSceneAsset()))
930   Завершает вызов без значения
933 Объявляет — const FContextualAnimSceneSection* Section = Bindings.GetSceneAsset()->GetSection(SectionIdx);
934 Если (Section == nullptr)
936   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_AddOrUpdateWarpTargetsForBindings Failed. Reason: Invalid Section Idx. SceneAsset: %ls", *GetNameSafe(Bindings.GetSceneAsset()))
937   Завершает вызов без значения
940 Если (Section->GetWarpPointDefinitions().Num() > 0)
942   Перебор — for (const FContextualAnimWarpPointDefinition& WarpPointDef : Section->GetWarpPointDefinitions())
944     Объявляет — FContextualAnimWarpPoint WarpPoint;
945     Если (Bindings.CalculateWarpPoint(WarpPointDef, WarpPoint))
947       Перебор — for (const FContextualAnimSceneBinding& Binding : Bindings)
949         Если (UMotionWarpingComponent* MotionWarpComp = Binding.GetActor()->FindComponentByClass<UMotionWarpingComponent>())
951           Объявляет — const float Time = UContextualAnimUtilities::GetSyncTimeForWarpSection(Binding.GetAnimation(), WarpPointDef.WarpTargetName);
952           Объявляет — const FTransform TransformRelativeToWarpPoint = Bindings.GetAlignmentTransformFromBinding(Binding, WarpPointDef.WarpTargetName, Time);
953           Объявляет — const FTransform WarpTargetTransform = TransformRelativeToWarpPoint * WarpPoint.Transform;
954           Вызывает MotionWarpComp->AddOrUpdateWarpTargetFromTransform(WarpPoint.Name, WarpTargetTransform)
```

<a id="sym-211880"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetAlignmentTransformForRoleRelativeToOtherRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 962 · function

```
FTransform UContextualAnimUtilities::BP_SceneBindings_GetAlignmentTransformForRoleRelativeToOtherRole(const FContextualAnimSceneBindings & Bindings,FName Role,FName RelativeToRole,float Time=0.f)
```

AST · строки 962–998

```
964 Объявляет — FTransform Result = FTransform::Identity;
966 Если (const UContextualAnimSceneAsset* SceneAsset = Bindings.GetSceneAsset())
968   Объявляет — const FContextualAnimSceneBinding* Binding = Bindings.FindBindingByRole(Role);
969   Если (Binding == nullptr)
971     Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_GetAlignmentTransformForRoleRelativeToOtherRole Failed. Reason: Can't find binding for '%ls'.", *Role.ToString())
972     Возвращает Result
975   Объявляет — const FContextualAnimSceneBinding* OtherBinding = Bindings.FindBindingByRole(RelativeToRole);
976   Если (OtherBinding == nullptr)
978     Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_GetAlignmentTransformForRoleRelativeToOtherRole Failed. Reason: Can't find binding for '%ls'.", *RelativeToRole.ToString())
979     Возвращает Result
982   Если (Binding->GetSectionIdx() != OtherBinding->GetSectionIdx())
984     Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_GetAlignmentTransformForRoleRelativeToOtherRole Failed. Reason: Actors in different Sections.")
985     Возвращает Result
988   Если (Binding->GetAnimSetIdx() != OtherBinding->GetAnimSetIdx())
990     Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_GetAlignmentTransformForRoleRelativeToOtherRole Failed. Reason: Actors in different Sets.")
991     Возвращает Result
994   Записывает в Result значение SceneAsset->GetAlignmentTransformForRoleRelativeToOtherRole(Binding->GetSectionIdx(), Binding->GetAnimSetIdx(), Role, RelativeToRole, Time)
997 Возвращает Result
```

<a id="sym-211881"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetAlignmentTransformForRoleRelativeToWarpPoint

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 1000 · function

```
FTransform UContextualAnimUtilities::BP_SceneBindings_GetAlignmentTransformForRoleRelativeToWarpPoint(const FContextualAnimSceneBindings & Bindings,FName Role,const FContextualAnimWarpPoint & WarpPoint,float Time)
```

AST · строки 1000–1014

```
1002 Объявляет — FTransform Result = FTransform::Identity;
1004 Если (const UContextualAnimSceneAsset* SceneAsset = Bindings.GetSceneAsset())
1006   Если (const FContextualAnimSceneBinding* Binding = Bindings.FindBindingByRole(Role))
1008     Объявляет — const FContextualAnimTrack& AnimTrack = Bindings.GetAnimTrackFromBinding(*Binding);
1009     Возвращает SceneAsset->GetAlignmentTransform(AnimTrack, WarpPoint.Name, Time)
1013 Возвращает Result
```

<a id="sym-211882"></a>

## UContextualAnimUtilities::BP_SceneBinding_GetAnimationFromBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 1016 · function

```
const UAnimSequenceBase * UContextualAnimUtilities::BP_SceneBinding_GetAnimationFromBinding(const FContextualAnimSceneBindings & Bindings,const FContextualAnimSceneBinding & Binding)
```

AST · строки 1016–1025

```
1018 Если (!Bindings.IsValid())
1020   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBinding_GetAnimationFromBinding Failed. Reason: Invalid Bindings. SceneAsset: %ls", *GetNameSafe(Bindings.GetSceneAsset()))
1021   Возвращает nullptr
1024 Возвращает Binding.GetAnimation()
```

<a id="sym-211883"></a>

## UContextualAnimUtilities::BP_SceneBinding_GetRoleFromBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 1027 · function

```
FName UContextualAnimUtilities::BP_SceneBinding_GetRoleFromBinding(const FContextualAnimSceneBindings & Bindings,const FContextualAnimSceneBinding & Binding)
```

AST · строки 1027–1036

```
1029 Если (!Bindings.IsValid())
1031   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBinding_GetRoleFromBinding Failed. Reason: Invalid Bindings. SceneAsset: %ls", *GetNameSafe(Bindings.GetSceneAsset()))
1032   Возвращает NAME_None
1035 Возвращает Bindings.GetAnimTrackFromBinding(Binding).Role
```

<a id="sym-211884"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetAlignmentTransformFromBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 1038 · function

```
FTransform UContextualAnimUtilities::BP_SceneBindings_GetAlignmentTransformFromBinding(const FContextualAnimSceneBindings & Bindings,const FContextualAnimSceneBinding & Binding,const FContextualAnimWarpPoint & WarpPoint)
```

AST · строки 1038–1052

```
1040 Если (!Bindings.IsValid())
1042   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_GetAlignmentTransformFromBinding Failed. Reason: Invalid Bindings. SceneAsset: %ls", *GetNameSafe(Bindings.GetSceneAsset()))
1043   Возвращает FTransform::Identity
1046 Объявляет — const FContextualAnimTrack& AnimTrack = Bindings.GetAnimTrackFromBinding(Binding);
1048 Объявляет — float StartTime, EndTime;
1049 Вызывает AnimTrack.GetStartAndEndTimeForWarpSection(WarpPoint.Name, StartTime, EndTime)
1051 Возвращает Bindings.GetSceneAsset()->GetAlignmentTransform(AnimTrack, WarpPoint.Name, EndTime) * WarpPoint.Transform
```

<a id="sym-211885"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetNames

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 1054 · function

```
void UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetNames(const FContextualAnimSceneBindings & Bindings,FName & SectionName,FName & AnimSetName)
```

AST · строки 1054–1080

```
1058 Если (!Bindings.IsValid())
1060   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetNames Failed. Reason: Invalid Bindings. SceneAsset: %ls", *GetNameSafe(Bindings.GetSceneAsset()))
1061   Завершает вызов без значения
1064 Если (!Bindings.AreAllBindingsInTheSameSection())
1066   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetNames Failed. Reason: Not all the actors are in the same section. SceneAsset: %ls", *GetNameSafe(Bindings.GetSceneAsset()))
1068   Завершает вызов без значения
1071 Объявляет — const FContextualAnimSceneBinding* PrimaryBinding = Bindings.GetPrimaryBinding();
1072 Если (PrimaryBinding == nullptr)
1074   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetNames Failed. Reason: Can't find Primary Binding. SceneAsset: %ls", *GetNameSafe(Bindings.GetSceneAsset()))
1076   Завершает вызов без значения
1079 Вызывает BP_SceneBindings_GetSectionAndAnimSetNamesFromBinding(Bindings, *PrimaryBinding, SectionName, AnimSetName)
```

<a id="sym-211886"></a>

## UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetNamesFromBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 1082 · function

```
void UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetNamesFromBinding(const FContextualAnimSceneBindings & Bindings,const FContextualAnimSceneBinding & Binding,FName & SectionName,FName & AnimSetName)
```

AST · строки 1082–1111

```
1084 Записывает в SectionName значение NAME_None
1085 Записывает в AnimSetName значение NAME_None
1087 Если (!Bindings.IsValid())
1089   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetNamesFromBinding Failed. Reason: Invalid Bindings. SceneAsset: %ls", *GetNameSafe(Bindings.GetSceneAsset()))
1090   Завершает вызов без значения
1093 Объявляет — const FContextualAnimSceneSection* Section = Bindings.GetSceneAsset()->GetSection(Binding.GetSectionIdx());
1094 Если (Section == nullptr)
1096   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetNamesFromBinding Failed. Reason: '%d' is not a valid section idx in '%ls'", Binding.GetSectionIdx(), *GetNameSafe(Bindings.GetSceneAsset()))
1098   Завершает вызов без значения
1101 Объявляет — const FContextualAnimSet* AnimSet = Section->GetAnimSet(Binding.GetAnimSetIdx());
1102 Если (AnimSet == nullptr)
1104   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindings_GetSectionAndAnimSetNamesFromBinding Failed. Reason: '%d' is not a valid anim set idx in '%ls'", Binding.GetAnimSetIdx(), *GetNameSafe(Bindings.GetSceneAsset()))
1106   Завершает вызов без значения
1109 Записывает в SectionName значение Section->GetName()
1110 Записывает в AnimSetName значение AnimSet->Name
```

<a id="sym-211887"></a>

## UContextualAnimUtilities::BP_SceneBindingContext_GetCurrentSectionAndAnimSetNames

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 1113 · function

```
void UContextualAnimUtilities::BP_SceneBindingContext_GetCurrentSectionAndAnimSetNames(const FContextualAnimSceneBindingContext & BindingContext,FName & SectionName,FName & AnimSetName)
```

AST · строки 1113–1140

```
1115 Записывает в SectionName значение NAME_None
1116 Записывает в AnimSetName значение NAME_None
1118 Объявляет — const UContextualAnimSceneActorComponent* SceneComp = BindingContext.GetSceneActorComponent();
1119 Если (SceneComp == nullptr)
1121   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindingContext_GetCurrentSectionAndAnimSetNames Failed. Reason: Missing SceneActorComp. Actor: %ls", *GetNameSafe(BindingContext.GetActor()))
1122   Завершает вызов без значения
1125 Объявляет — const FContextualAnimSceneBindings& Bindings = SceneComp->GetBindings();
1126 Если (!Bindings.IsValid())
1128   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindingContext_GetCurrentSectionAndAnimSetNames Failed. Reason: Invalid Bindings. Actor: %ls", *GetNameSafe(BindingContext.GetActor()))
1129   Завершает вызов без значения
1132 Объявляет — const FContextualAnimSceneBinding* Binding = Bindings.FindBindingByActor(BindingContext.GetActor());
1133 Если (Binding == nullptr)
1135   Вызывает UE_LOGF(LogContextualAnim, Warning, "UContextualAnimUtilities::BP_SceneBindingContext_GetCurrentSectionAndAnimSetNames Failed. Reason: Can't find Binding. Actor: %ls", *GetNameSafe(BindingContext.GetActor()))
1136   Завершает вызов без значения
1139 Вызывает BP_SceneBindings_GetSectionAndAnimSetNamesFromBinding(Bindings, *Binding, SectionName, AnimSetName)
```

<a id="sym-211888"></a>

## UContextualAnimUtilities::BP_SceneBinding_GetSectionAndAnimSetIndices

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 1142 · function

```
void UContextualAnimUtilities::BP_SceneBinding_GetSectionAndAnimSetIndices(const FContextualAnimSceneBinding & Binding,int32 & SectionIdx,int32 & AnimSetIdx)
```

AST · строки 1142–1146

```
1144 Записывает в SectionIdx значение Binding.GetSectionIdx()
1145 Записывает в AnimSetIdx значение Binding.GetAnimSetIdx()
```

<a id="sym-211889"></a>

## UContextualAnimUtilities::GenerateAlignmentTracksForBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 1148 · function

```
void UContextualAnimUtilities::GenerateAlignmentTracksForBindings(UContextualAnimSceneAsset & SceneAsset,FContextualAnimSceneBindings & InBindings)
```

AST · строки 1148–1162

```
1154 Объявляет — FMemMark Mark(FMemStack::Get());
1156 Перебор — for (FContextualAnimSceneBinding& Binding : InBindings)
1158   Объявляет — const FName Role = InBindings.GetRoleFromBinding(Binding);
1160   Вызывает GenerateAlignmentTrackForBinding(SceneAsset, Role, Binding)
```

<a id="sym-211890"></a>

## UContextualAnimUtilities::GenerateAlignmentTrackForBinding

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimUtilities.cpp, строка 1164 · function

```
void UContextualAnimUtilities::GenerateAlignmentTrackForBinding(UContextualAnimSceneAsset & SceneAsset,const FName & Role,FContextualAnimSceneBinding & Binding)
```

AST · строки 1164–1223

```
1166 Объявляет — const FContextualAnimSceneSection& Section = *SceneAsset.GetSection(Binding.GetSectionIdx());
1167 Объявляет — const FContextualAnimSet& AnimSet = *Section.GetAnimSet(Binding.GetAnimSetIdx());
1169 Объявляет — const FTransform MeshToComponentInverse = FTransform(SceneAsset.GetMeshToComponentForRole(Role).GetRotation()).Inverse();
1170 Объявляет — const float SampleInterval = 1.f / SceneAsset.GetSampleRate();
1173 Объявляет — const int32 TotalTracks = Section.GetWarpPointDefinitions().Num();
1175 Объявляет — FContextualAnimAlignmentTrackContainer& AlignmentData = Binding.GetAlignmentData();
1176 Вызывает AlignmentData.Initialize(TotalTracks, SampleInterval)
1178 Цикл — for (int32 Idx = 0; Idx < TotalTracks; Idx++)
1180   Вызывает AlignmentData.Tracks.TrackNames.Add(Section.GetWarpPointDefinitions()[Idx].WarpTargetName)
1181   Вызывает AlignmentData.Tracks.AnimationTracks.AddZeroed()
1184 Если (const UAnimSequenceBase* Animation = Binding.GetAnimation())
1186   Объявляет — float Time = 0.f;
1187   Объявляет — float EndTime = Animation->GetPlayLength();
1188   Объявляет — int32 SampleIndex = 0;
1189   Цикл с условием — while (Time < EndTime)
1191     Записывает в Time значение FMath::Clamp(SampleIndex * SampleInterval, 0.f, EndTime)
1192     Операция — SampleIndex++
1194     Объявляет — const FTransform RootTransform = MeshToComponentInverse * (UContextualAnimUtilities::ExtractRootTransformFromAnimation(Animation, Time) * Binding.GetMeshToScene());
1196     Цикл — for (int32 Idx = 0; Idx < TotalTracks; Idx++)
1198       Объявляет — FRawAnimSequenceTrack& AlignmentTrack = AlignmentData.Tracks.AnimationTracks[Idx];
1200       Объявляет — const FTransform* WarpPointTransform = AnimSet.WarpPoints.Find(Section.GetWarpPointDefinitions()[Idx].WarpTargetName);
1201       Объявляет — const FTransform RootRelativeToWarpPoint = WarpPointTransform ? RootTransform.GetRelativeTransform(*WarpPointTransform) : RootTransform;
1203       Вызывает AlignmentTrack.PosKeys.Add(FVector3f(RootRelativeToWarpPoint.GetLocation()))
1204       Вызывает AlignmentTrack.RotKeys.Add(FQuat4f(RootRelativeToWarpPoint.GetRotation()))
1208 Иначе
1210   Объявляет — const FTransform RootTransform = MeshToComponentInverse * Binding.GetMeshToScene();
1212   Цикл — for (int32 Idx = 0; Idx < TotalTracks; Idx++)
1214     Объявляет — FRawAnimSequenceTrack& SceneTrack = AlignmentData.Tracks.AnimationTracks[Idx];
1216     Объявляет — const FTransform* WarpPointTransform = AnimSet.WarpPoints.Find(Section.GetWarpPointDefinitions()[Idx].WarpTargetName);
1217     Объявляет — const FTransform RootRelativeToWarpPoint = WarpPointTransform ? RootTransform.GetRelativeTransform(*WarpPointTransform) : RootTransform;
1219     Вызывает SceneTrack.PosKeys.Add(FVector3f(RootRelativeToWarpPoint.GetLocation()))
1220     Вызывает SceneTrack.RotKeys.Add(FQuat4f(RootRelativeToWarpPoint.GetRotation()))
```

<a id="sym-211891"></a>

## FContextualAnimationModule::StartupModule

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimation.cpp, строка 8 · function

```
void FContextualAnimationModule::StartupModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-211892"></a>

## FContextualAnimationModule::ShutdownModule

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Private/ContextualAnimation.cpp, строка 12 · function

```
void FContextualAnimationModule::ShutdownModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-211893"></a>

## UAnimNotifyState_EarlyOutContextualAnimWindow::UAnimNotifyState_EarlyOutContextualAnimWindow

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/AnimNotifyState_EarlyOutContextualAnimWindow.h, строка 22 · prototype

```
UE_API UAnimNotifyState_EarlyOutContextualAnimWindow::UAnimNotifyState_EarlyOutContextualAnimWindow(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0212.md#sym-211639)

<a id="sym-211894"></a>

## UAnimNotifyState_EarlyOutContextualAnimWindow::NotifyTick

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/AnimNotifyState_EarlyOutContextualAnimWindow.h, строка 24 · prototype

```
UE_API void UAnimNotifyState_EarlyOutContextualAnimWindow::NotifyTick(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,float FrameDeltaTime,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-0212.md#sym-211640)

<a id="sym-211895"></a>

## UAnimNotifyState_EarlyOutContextualAnimWindow::GetNotifyName_Implementation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/AnimNotifyState_EarlyOutContextualAnimWindow.h, строка 25 · prototype

```
UE_API FString UAnimNotifyState_EarlyOutContextualAnimWindow::GetNotifyName_Implementation() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211641)

<a id="sym-211896"></a>

## UAnimNotifyState_IKWindow::Serialize

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/AnimNotifyState_IKWindow.h, строка 19 · prototype

```
void UAnimNotifyState_IKWindow::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0212.md#sym-211642)

<a id="sym-211897"></a>

## UAnimNotifyState_IKWindow::UAnimNotifyState_IKWindow

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/AnimNotifyState_IKWindow.h, строка 33 · prototype

```
UE_API UAnimNotifyState_IKWindow::UAnimNotifyState_IKWindow(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0212.md#sym-211643)

<a id="sym-211898"></a>

## UAnimNotifyState_IKWindow::GetNotifyName_Implementation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/AnimNotifyState_IKWindow.h, строка 35 · prototype

```
UE_API FString UAnimNotifyState_IKWindow::GetNotifyName_Implementation() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211644)

<a id="sym-211899"></a>

## UAnimNotifyState_IKWindow::GetIKAlphaValue

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/AnimNotifyState_IKWindow.h, строка 37 · prototype

```
UE_API float UAnimNotifyState_IKWindow::GetIKAlphaValue(const FName & GoalName,const struct FAnimMontageInstance * MontageInstance)
```

[Разбор связанной реализации](symbols-0212.md#sym-211645)

<a id="sym-211900"></a>

## IContextualAnimActorInterface::GENERATED_IINTERFACE_BODY

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimActorInterface.h, строка 16 · prototype

```
IContextualAnimActorInterface::GENERATED_IINTERFACE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-575)

<a id="sym-211901"></a>

## IContextualAnimActorInterface::RefreshEditorPreview

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimActorInterface.h, строка 23 · prototype

```
void IContextualAnimActorInterface::RefreshEditorPreview()
```

Явное объявление · строки 23–23

```
23 Событие IContextualAnimActorInterface::RefreshEditorPreview допускает переопределение в Blueprint. Нативная точка реализации — RefreshEditorPreview_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-211902"></a>

## FContextualAnimationOverrideData::FContextualAnimationOverrideData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimOverrideInterface.h, строка 20 · function

```
FContextualAnimationOverrideData::FContextualAnimationOverrideData()
```

AST · строки 20–23

```
21 Пустое тело функции.
```

<a id="sym-211903"></a>

## FContextualAnimationOverrideData::FContextualAnimationOverrideData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimOverrideInterface.h, строка 25 · function

```
FContextualAnimationOverrideData::FContextualAnimationOverrideData(const FContextualAnimTrack & InAnimTrack)
```

AST · строки 25–29

```
27 Записывает в AnimSequence значение InAnimTrack.Animation
28 Записывает в MeshToScene значение InAnimTrack.MeshToScene
```

<a id="sym-211904"></a>

## IContextualAnimOverrideInterface::GetCASAnimationDataOverride

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimOverrideInterface.h, строка 57 · prototype

```
bool IContextualAnimOverrideInterface::GetCASAnimationDataOverride(const FContextualAnimSceneBinding & InBinding,const FContextualAnimSceneBindings & InBindings,const FContextualAnimTrack & InAnimTrack,FContextualAnimationOverrideData & OutData)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-211905"></a>

## IContextualAnimOverrideInterface::GetCASAnimActorPreviewDataOverrideForRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimOverrideInterface.h, строка 64 · function

```
bool IContextualAnimOverrideInterface::GetCASAnimActorPreviewDataOverrideForRole(const FName & InRole,FContextualAnimActorPreviewData & OutPreviewData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–64

```
64 Возвращает false
```

<a id="sym-211906"></a>

## IContextualAnimOverrideInterface::OnCASPreviewActorSpawned

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimOverrideInterface.h, строка 69 · function

```
void IContextualAnimOverrideInterface::OnCASPreviewActorSpawned(const FName & InRole,AActor * InSpawnedActor)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-211907"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 19 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FContextualAnimSceneActorCompDelegate,class UContextualAnimSceneActorComponent *,SceneActorComponent)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FContextualAnimSceneActorCompDelegate,class UContextualAnimSceneActorComponent *,SceneActorComponent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-211908"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 20 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FContextualAnimPlayMontageNotifyBeginDelegate,class UContextualAnimSceneActorComponent *,SceneActorComponent,FName,NotifyName)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FContextualAnimPlayMontageNotifyBeginDelegate,class UContextualAnimSceneActorComponent *,SceneActorComponent,FName,NotifyName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-211909"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 21 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FContextualAnimOnMontageBlendingOutDelegate,class UContextualAnimSceneActorComponent *,SceneComponent,UAnimMontage * const,BlendingOutMontage,bool,bInterrupted)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FContextualAnimOnMontageBlendingOutDelegate,class UContextualAnimSceneActorComponent *,SceneComponent,UAnimMontage * const,BlendingOutMontage,bool,bInterrupted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-211910"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 22 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FContextualAnimOnMontageReachedEndDelegate,class UContextualAnimSceneActorComponent *,SceneComponent,UAnimMontage * const,Montage,int32,LoopCounter)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FContextualAnimOnMontageReachedEndDelegate,class UContextualAnimSceneActorComponent *,SceneComponent,UAnimMontage * const,Montage,int32,LoopCounter). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-211911"></a>

## FContextualAnimWarpTarget::FContextualAnimWarpTarget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 29 · prototype

```
FContextualAnimWarpTarget::FContextualAnimWarpTarget()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-211912"></a>

## FContextualAnimWarpTarget::FContextualAnimWarpTarget

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 30 · function

```
FContextualAnimWarpTarget::FContextualAnimWarpTarget(const FName InRole,const FName InWarpTargetName,const FTransform & InTargetTransform)
```

AST · строки 30–36

```
31 Инициализирует — : Role(InRole) , TargetName(InWarpTargetName) , TargetLocation(InTargetTransform.GetLocation()) , TargetRotation(InTargetTransform.GetRotation())
35 Пустое тело функции.
```

<a id="sym-211913"></a>

## FContextualAnimRepData::IncrementRepCounter

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 61 · prototype

```
void FContextualAnimRepData::IncrementRepCounter()
```

[Разбор связанной реализации](symbols-0212.md#sym-211647)

<a id="sym-211914"></a>

## FContextualAnimRepData::IsValid

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 62 · function

```
bool FContextualAnimRepData::IsValid() const
```

Результат определяет оператор != для левого операнда RepCounter и правого операнда 0.

AST · строки 62–62

```
62 Возвращает RepCounter != 0
```

<a id="sym-211915"></a>

## FContextualAnimRepBindingsData::Reset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 83 · function

```
void FContextualAnimRepBindingsData::Reset()
```

AST · строки 83–90

```
85 Записывает в RepCounter значение 0
86 Вызывает Bindings.Reset()
87 Вызывает WarpPoints.Reset()
88 Вызывает ExternalWarpTargets.Reset()
89 Записывает в StartTime значение 0.f
```

<a id="sym-211916"></a>

## FContextualAnimRepLateJoinData::Reset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 113 · function

```
void FContextualAnimRepLateJoinData::Reset()
```

AST · строки 113–120

```
115 Записывает в RepCounter значение 0
116 Записывает в Actor значение nullptr
117 Записывает в Role значение NAME_None
118 Вызывает WarpPoints.Reset()
119 Вызывает ExternalWarpTargets.Reset()
```

<a id="sym-211917"></a>

## FContextualAnimRepTransitionData::Reset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 147 · function

```
void FContextualAnimRepTransitionData::Reset()
```

AST · строки 147–156

```
149 Записывает в RepCounter значение 0
150 Записывает в Id значение 0
151 Записывает в SectionIdx значение 0
152 Записывает в AnimSetIdx значение 0
153 Записывает в bStopEveryone значение false
154 Вызывает WarpPoints.Reset()
155 Вызывает ExternalWarpTargets.Reset()
```

<a id="sym-211918"></a>

## UContextualAnimSceneActorComponent::UContextualAnimSceneActorComponent

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 191 · prototype

```
UE_API UContextualAnimSceneActorComponent::UContextualAnimSceneActorComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0212.md#sym-211649)

<a id="sym-211919"></a>

## UContextualAnimSceneActorComponent::AddReferencedObjects

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 193 · prototype

```
UE_API void UContextualAnimSceneActorComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0212.md#sym-211650)

<a id="sym-211920"></a>

## UContextualAnimSceneActorComponent::GetLifetimeReplicatedProps

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 194 · prototype

```
UE_API void UContextualAnimSceneActorComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211651)

<a id="sym-211921"></a>

## UContextualAnimSceneActorComponent::EndPlay

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 195 · prototype

```
UE_API void UContextualAnimSceneActorComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0212.md#sym-211652)

<a id="sym-211922"></a>

## UContextualAnimSceneActorComponent::AddIKGoals_Implementation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 197 · prototype

```
UE_API void UContextualAnimSceneActorComponent::AddIKGoals_Implementation(TMap<FName,FIKRigGoal> & OutGoals)
```

[Разбор связанной реализации](symbols-0212.md#sym-211705)

<a id="sym-211923"></a>

## UContextualAnimSceneActorComponent::GetBindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 200 · function

```
const FContextualAnimSceneBindings & UContextualAnimSceneActorComponent::GetBindings() const
```

Границы Ctags · строки 200–200

```
200 Возвращает Bindings
```

<a id="sym-211924"></a>

## UContextualAnimSceneActorComponent::IsInActiveScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 203 · prototype

```
UE_API bool UContextualAnimSceneActorComponent::IsInActiveScene() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211654)

<a id="sym-211925"></a>

## UContextualAnimSceneActorComponent::OnJoinedScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 207 · prototype

```
UE_API void UContextualAnimSceneActorComponent::OnJoinedScene(const FContextualAnimSceneBindings & InBindings)
```

[Разбор связанной реализации](symbols-0212.md#sym-211690)

Комментарий исходника

```
Called when the actor owner of this component joins an scene
```

<a id="sym-211926"></a>

## UContextualAnimSceneActorComponent::OnLeftScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 211 · prototype

```
UE_API void UContextualAnimSceneActorComponent::OnLeftScene()
```

[Разбор связанной реализации](symbols-0212.md#sym-211691)

Комментарий исходника

```
Called from the scene instance when the actor owner of this component leave an scene
```

<a id="sym-211927"></a>

## UContextualAnimSceneActorComponent::GetIKTargets

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 214 · function

```
const TArray<FContextualAnimIKTarget> & UContextualAnimSceneActorComponent::GetIKTargets() const
```

Границы Ctags · строки 214–214

```
214 Возвращает IKTargets
```

<a id="sym-211928"></a>

## UContextualAnimSceneActorComponent::GetIKTargetByGoalName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 217 · prototype

```
UE_API const FContextualAnimIKTarget & UContextualAnimSceneActorComponent::GetIKTargetByGoalName(FName GoalName) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211706)

<a id="sym-211929"></a>

## UContextualAnimSceneActorComponent::StartContextualAnimScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 220 · prototype

```
UE_API bool UContextualAnimSceneActorComponent::StartContextualAnimScene(const FContextualAnimSceneBindings & InBindings)
```

[Разбор связанной реализации](symbols-0212.md#sym-211670)

<a id="sym-211930"></a>

## UContextualAnimSceneActorComponent::LateJoinContextualAnimScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 223 · prototype

```
UE_API bool UContextualAnimSceneActorComponent::LateJoinContextualAnimScene(AActor * Actor,FName Role)
```

[Разбор связанной реализации](symbols-0212.md#sym-211671)

<a id="sym-211931"></a>

## UContextualAnimSceneActorComponent::TransitionContextualAnimScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 226 · prototype

```
UE_API bool UContextualAnimSceneActorComponent::TransitionContextualAnimScene(FName SectionName)
```

[Разбор связанной реализации](symbols-0212.md#sym-211672)

<a id="sym-211932"></a>

## UContextualAnimSceneActorComponent::TransitionContextualAnimSceneToSpecificSet

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 229 · prototype

```
UE_API bool UContextualAnimSceneActorComponent::TransitionContextualAnimSceneToSpecificSet(FName SectionName,int32 AnimSetIdx)
```

[Разбор связанной реализации](symbols-0212.md#sym-211673)

<a id="sym-211933"></a>

## UContextualAnimSceneActorComponent::TransitionSingleActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 232 · prototype

```
UE_API bool UContextualAnimSceneActorComponent::TransitionSingleActor(int32 SectionIdx,int32 AnimSetIdx)
```

[Разбор связанной реализации](symbols-0212.md#sym-211674)

<a id="sym-211934"></a>

## UContextualAnimSceneActorComponent::StartContextualAnimScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 234 · prototype

```
UE_API bool UContextualAnimSceneActorComponent::StartContextualAnimScene(const FContextualAnimSceneBindings & InBindings,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

[Разбор связанной реализации](symbols-0212.md#sym-211677)

<a id="sym-211935"></a>

## UContextualAnimSceneActorComponent::LateJoinContextualAnimScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 235 · prototype

```
UE_API bool UContextualAnimSceneActorComponent::LateJoinContextualAnimScene(AActor * Actor,FName Role,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

[Разбор связанной реализации](symbols-0212.md#sym-211657)

<a id="sym-211936"></a>

## UContextualAnimSceneActorComponent::TransitionContextualAnimScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 236 · prototype

```
UE_API bool UContextualAnimSceneActorComponent::TransitionContextualAnimScene(FName SectionName,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

[Разбор связанной реализации](symbols-0212.md#sym-211662)

<a id="sym-211937"></a>

## UContextualAnimSceneActorComponent::TransitionContextualAnimScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 237 · prototype

```
UE_API bool UContextualAnimSceneActorComponent::TransitionContextualAnimScene(FName SectionName,int32 AnimSetIdx,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

[Разбор связанной реализации](symbols-0212.md#sym-211661)

<a id="sym-211938"></a>

## UContextualAnimSceneActorComponent::TransitionSingleActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 238 · prototype

```
UE_API bool UContextualAnimSceneActorComponent::TransitionSingleActor(int32 SectionIdx,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

[Разбор связанной реализации](symbols-0212.md#sym-211666)

<a id="sym-211939"></a>

## UContextualAnimSceneActorComponent::TransitionSingleActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 239 · prototype

```
UE_API bool UContextualAnimSceneActorComponent::TransitionSingleActor(int32 SectionIdx,int32 AnimSetIdx,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

[Разбор связанной реализации](symbols-0212.md#sym-211667)

<a id="sym-211940"></a>

## UContextualAnimSceneActorComponent::EarlyOutContextualAnimScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 242 · prototype

```
UE_API void UContextualAnimSceneActorComponent::EarlyOutContextualAnimScene(bool bStopEveryone=false)
```

[Разбор связанной реализации](symbols-0212.md#sym-211680)

<a id="sym-211941"></a>

## UContextualAnimSceneActorComponent::IsOwnerLocallyControlled

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 244 · prototype

```
UE_API bool UContextualAnimSceneActorComponent::IsOwnerLocallyControlled() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211653)

<a id="sym-211942"></a>

## UContextualAnimSceneActorComponent::OnIgnoredActorEndPlay

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 247 · prototype

```
UE_API void UContextualAnimSceneActorComponent::OnIgnoredActorEndPlay(AActor * Actor,EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0212.md#sym-211687)

<a id="sym-211943"></a>

## UContextualAnimSceneActorComponent::UpdateIKTargets

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 309 · prototype

```
UE_API void UContextualAnimSceneActorComponent::UpdateIKTargets()
```

[Разбор связанной реализации](symbols-0212.md#sym-211704)

<a id="sym-211944"></a>

## UContextualAnimSceneActorComponent::OnTickPose

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 316 · prototype

```
UE_API void UContextualAnimSceneActorComponent::OnTickPose(class USkinnedMeshComponent * SkinnedMeshComponent,float DeltaTime,bool bNeedsValidRootMotion)
```

[Разбор связанной реализации](symbols-0212.md#sym-211703)

Комментарий исходника

```
Event called right before owner's mesh ticks the pose when we are in a scene instance and IK Targets are required. 
Used to update IK Targets before animation need them
```

<a id="sym-211945"></a>

## UContextualAnimSceneActorComponent::OnRep_Bindings

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 319 · prototype

```
UE_API void UContextualAnimSceneActorComponent::OnRep_Bindings()
```

[Разбор связанной реализации](symbols-0212.md#sym-211684)

<a id="sym-211946"></a>

## UContextualAnimSceneActorComponent::OnRep_LateJoinData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 322 · prototype

```
UE_API void UContextualAnimSceneActorComponent::OnRep_LateJoinData()
```

[Разбор связанной реализации](symbols-0212.md#sym-211660)

<a id="sym-211947"></a>

## UContextualAnimSceneActorComponent::OnRep_RepTransitionSingleActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 325 · prototype

```
UE_API void UContextualAnimSceneActorComponent::OnRep_RepTransitionSingleActor()
```

[Разбор связанной реализации](symbols-0212.md#sym-211669)

<a id="sym-211948"></a>

## UContextualAnimSceneActorComponent::OnRep_TransitionData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 328 · prototype

```
UE_API void UContextualAnimSceneActorComponent::OnRep_TransitionData()
```

[Разбор связанной реализации](symbols-0212.md#sym-211683)

<a id="sym-211949"></a>

## UContextualAnimSceneActorComponent::SetIgnoreCollisionWithActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 330 · prototype

```
UE_API void UContextualAnimSceneActorComponent::SetIgnoreCollisionWithActor(AActor & Actor,bool bValue) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211686)

<a id="sym-211950"></a>

## UContextualAnimSceneActorComponent::SetIgnoreCollisionWithOtherActors

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 331 · prototype

```
UE_API void UContextualAnimSceneActorComponent::SetIgnoreCollisionWithOtherActors(bool bValue) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211685)

<a id="sym-211951"></a>

## UContextualAnimSceneActorComponent::SetCollisionState

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 333 · prototype

```
UE_API void UContextualAnimSceneActorComponent::SetCollisionState(const FContextualAnimSceneBinding & Binding)
```

[Разбор связанной реализации](symbols-0212.md#sym-211688)

<a id="sym-211952"></a>

## UContextualAnimSceneActorComponent::RestoreCollisionState

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 334 · prototype

```
UE_API void UContextualAnimSceneActorComponent::RestoreCollisionState(const FContextualAnimSceneBinding & Binding)
```

[Разбор связанной реализации](symbols-0212.md#sym-211689)

<a id="sym-211953"></a>

## UContextualAnimSceneActorComponent::SetMovementState

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 336 · prototype

```
UE_API void UContextualAnimSceneActorComponent::SetMovementState(const FContextualAnimSceneBinding & Binding,const FContextualAnimTrack & AnimTrack)
```

[Разбор связанной реализации](symbols-0212.md#sym-211697)

<a id="sym-211954"></a>

## UContextualAnimSceneActorComponent::RestoreMovementState

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 337 · prototype

```
UE_API void UContextualAnimSceneActorComponent::RestoreMovementState(const FContextualAnimSceneBinding & Binding)
```

[Разбор связанной реализации](symbols-0212.md#sym-211698)

<a id="sym-211955"></a>

## UContextualAnimSceneActorComponent::OnMontageBlendingOut

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 340 · prototype

```
UE_API void UContextualAnimSceneActorComponent::OnMontageBlendingOut(UAnimMontage * Montage,bool bInterrupted)
```

[Разбор связанной реализации](symbols-0212.md#sym-211701)

<a id="sym-211956"></a>

## UContextualAnimSceneActorComponent::OnPlayMontageNotifyBegin

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 343 · prototype

```
UE_API void UContextualAnimSceneActorComponent::OnPlayMontageNotifyBegin(FName NotifyName,const FBranchingPointNotifyPayload & BranchingPointNotifyPayload)
```

[Разбор связанной реализации](symbols-0212.md#sym-211702)

<a id="sym-211957"></a>

## UContextualAnimSceneActorComponent::JoinScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 348 · prototype

```
UE_API void UContextualAnimSceneActorComponent::JoinScene(const FContextualAnimSceneBindings & InBindings,const TArray<FContextualAnimWarpPoint> WarpPoints,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets,float StartTime=0.f)
```

[Разбор связанной реализации](symbols-0212.md#sym-211692)

<a id="sym-211958"></a>

## UContextualAnimSceneActorComponent::OnJoinScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 350 · prototype

```
UE_API void UContextualAnimSceneActorComponent::OnJoinScene(const FContextualAnimSceneBinding & Binding)
```

[Разбор связанной реализации](symbols-0212.md#sym-211693)

<a id="sym-211959"></a>

## UContextualAnimSceneActorComponent::LeaveScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 352 · prototype

```
UE_API void UContextualAnimSceneActorComponent::LeaveScene()
```

[Разбор связанной реализации](symbols-0212.md#sym-211694)

<a id="sym-211960"></a>

## UContextualAnimSceneActorComponent::CanLeaveScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 354 · prototype

```
UE_API bool UContextualAnimSceneActorComponent::CanLeaveScene(const FContextualAnimSceneBinding & Binding)
```

[Разбор связанной реализации](symbols-0212.md#sym-211699)

<a id="sym-211961"></a>

## UContextualAnimSceneActorComponent::OnPreLeaveScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 357 · prototype

```
UE_API void UContextualAnimSceneActorComponent::OnPreLeaveScene(const FContextualAnimSceneBinding & Binding)
```

[Разбор связанной реализации](symbols-0212.md#sym-211700)

Комментарий исходника

```
Called just before the scene leaving happens (which calls OnLeaveScene)
```

<a id="sym-211962"></a>

## UContextualAnimSceneActorComponent::OnLeaveScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 359 · prototype

```
UE_API void UContextualAnimSceneActorComponent::OnLeaveScene(const FContextualAnimSceneBinding & Binding)
```

[Разбор связанной реализации](symbols-0212.md#sym-211696)

<a id="sym-211963"></a>

## UContextualAnimSceneActorComponent::LateJoinScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 361 · prototype

```
UE_API void UContextualAnimSceneActorComponent::LateJoinScene(const FContextualAnimSceneBindings & InBindings,int32 SectionIdx,int32 AnimSetIdx,const TArray<FContextualAnimWarpPoint> & WarpPoints,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

[Разбор связанной реализации](symbols-0212.md#sym-211658)

<a id="sym-211964"></a>

## UContextualAnimSceneActorComponent::OnLateJoinScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 363 · prototype

```
UE_API void UContextualAnimSceneActorComponent::OnLateJoinScene(const FContextualAnimSceneBinding & Binding,int32 SectionIdx,int32 AnimSetIdx)
```

[Разбор связанной реализации](symbols-0212.md#sym-211659)

<a id="sym-211965"></a>

## UContextualAnimSceneActorComponent::ServerStartContextualAnimScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 366 · prototype

```
UE_API void UContextualAnimSceneActorComponent::ServerStartContextualAnimScene(const FContextualAnimSceneBindings & InBindings)
```

Явное объявление · строки 366–366

```
366 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerStartContextualAnimScene_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0212.md#sym-211678)

<a id="sym-211966"></a>

## UContextualAnimSceneActorComponent::ServerEarlyOutContextualAnimScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 369 · prototype

```
UE_API void UContextualAnimSceneActorComponent::ServerEarlyOutContextualAnimScene(bool bStopEveryone)
```

Явное объявление · строки 369–369

```
369 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerEarlyOutContextualAnimScene_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0212.md#sym-211681)

<a id="sym-211967"></a>

## UContextualAnimSceneActorComponent::PlayAnimation_Internal

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 371 · prototype

```
UE_API void UContextualAnimSceneActorComponent::PlayAnimation_Internal(UAnimSequenceBase * Animation,float StartTime,bool bSyncPlaybackTime)
```

[Разбор связанной реализации](symbols-0212.md#sym-211655)

<a id="sym-211968"></a>

## UContextualAnimSceneActorComponent::AddOrUpdateWarpTargets

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 373 · prototype

```
UE_API void UContextualAnimSceneActorComponent::AddOrUpdateWarpTargets(int32 SectionIdx,int32 AnimSetIdx,const TArray<FContextualAnimWarpPoint> & WarpPoints,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

[Разбор связанной реализации](symbols-0212.md#sym-211656)

<a id="sym-211969"></a>

## UContextualAnimSceneActorComponent::HandleTransitionSelf

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 375 · prototype

```
UE_API void UContextualAnimSceneActorComponent::HandleTransitionSelf(int32 NewSectionIdx,int32 NewAnimSetIdx,const TArray<FContextualAnimWarpPoint> & WarpPoints,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

[Разбор связанной реализации](symbols-0212.md#sym-211664)

<a id="sym-211970"></a>

## UContextualAnimSceneActorComponent::HandleTransitionEveryone

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 377 · prototype

```
UE_API void UContextualAnimSceneActorComponent::HandleTransitionEveryone(int32 NewSectionIdx,int32 NewAnimSetIdx,const TArray<FContextualAnimWarpPoint> & WarpPoints,const TArray<FContextualAnimWarpTarget> & ExternalWarpTargets)
```

[Разбор связанной реализации](symbols-0212.md#sym-211663)

<a id="sym-211971"></a>

## UContextualAnimSceneActorComponent::OnTransitionScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 379 · prototype

```
UE_API void UContextualAnimSceneActorComponent::OnTransitionScene(const FContextualAnimSceneBinding & Binding,int32 SectionIdx,int32 AnimSetIdx)
```

[Разбор связанной реализации](symbols-0212.md#sym-211665)

<a id="sym-211972"></a>

## UContextualAnimSceneActorComponent::OnTransitionSingleActor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 381 · prototype

```
UE_API void UContextualAnimSceneActorComponent::OnTransitionSingleActor(const FContextualAnimSceneBinding & Binding,int32 SectionIdx,int32 AnimSetIdx)
```

[Разбор связанной реализации](symbols-0212.md#sym-211668)

<a id="sym-211973"></a>

## UContextualAnimSceneActorComponent::OtherActorLeftScene

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 383 · prototype

```
UE_API void UContextualAnimSceneActorComponent::OtherActorLeftScene(AActor & Actor)
```

[Разбор связанной реализации](symbols-0212.md#sym-211695)

<a id="sym-211974"></a>

## UContextualAnimSceneActorComponent::FindIdealStartTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneActorComponent.h, строка 390 · prototype

```
float UContextualAnimSceneActorComponent::FindIdealStartTime(const FContextualAnimSceneBindings & InBindings,const FContextualAnimSceneBinding & Binding,const TArray<FContextualAnimWarpPoint> & WarpPoints) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211675)

Комментарий исходника

```
Finds ideal start time for the interaction based on the distance from the actor to the warp target in the animation and the actual distance in game. 
Effectively skipping the portion of the 'approach-motion' the actor doesn't need.
Returns 0 if the actor is far enough to play the full animation from the beginning.
```

<a id="sym-211975"></a>

## FContextualAnimCollisionBehaviorParams::GetCollisionChannelsToIgnoreForRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 63 · function

```
const TArray<TEnumAsByte<ECollisionChannel>> & FContextualAnimCollisionBehaviorParams::GetCollisionChannelsToIgnoreForRole(FName Role) const
```

Границы Ctags · строки 63–75

```
65 Если (CollisionBehavior == EContextualAnimCollisionBehavior::IgnoreChannels)
67   Если (const FContextualAnimIgnoreChannelsParam* Param = CollisionChannelsToIgnoreParams.FindByPredicate([Role](const FContextualAnimIgnoreChannelsParam& Item) { return Item.Role == Role; }))
69     Возвращает Param->Channels
73 Объявляет — static const TArray<TEnumAsByte<ECollisionChannel>> EmptyArray;
74 Возвращает EmptyArray
```

<a id="sym-211976"></a>

## FContextualAnimCollisionBehaviorParams::GetCollisionChannelsToIgnoreForRole::__anon30a339cc0102

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 67 · function

```
FContextualAnimCollisionBehaviorParams::GetCollisionChannelsToIgnoreForRole::__anon30a339cc0102(const FContextualAnimIgnoreChannelsParam& Item)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [Role]
67 Возвращает Item.Role == Role
```

<a id="sym-211977"></a>

## FContextualAnimCollisionBehaviorParams::GetCollisionProfileNameForRole

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 77 · function

```
FCollisionProfileName FContextualAnimCollisionBehaviorParams::GetCollisionProfileNameForRole(FName Role) const
```

AST · строки 77–88

```
79 Если (CollisionBehavior == EContextualAnimCollisionBehavior::CollisionProfile)
81   Если (const FContextualAnimCollisionProfileParam* Param = CollisionProfileParams.FindByPredicate([Role](const FContextualAnimCollisionProfileParam& Item) { return Item.Role == Role; }))
83     Возвращает Param->Profile
87 Возвращает FCollisionProfileName()
```

<a id="sym-211978"></a>

## FContextualAnimCollisionBehaviorParams::GetCollisionProfileNameForRole::__anon30a339cc0202

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 81 · function

```
FContextualAnimCollisionBehaviorParams::GetCollisionProfileNameForRole::__anon30a339cc0202(const FContextualAnimCollisionProfileParam& Item)
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — [Role]
81 Возвращает Item.Role == Role
```

<a id="sym-211979"></a>

## UContextualAnimRolesAsset::UContextualAnimRolesAsset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 117 · function

```
UContextualAnimRolesAsset::UContextualAnimRolesAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 117–117

```
117 Инициализирует — : Super(ObjectInitializer)
117 Пустое тело функции.
```

<a id="sym-211980"></a>

## UContextualAnimRolesAsset::FindRoleDefinitionByName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 119 · function

```
const FContextualAnimRoleDefinition * UContextualAnimRolesAsset::FindRoleDefinitionByName(const FName & Name) const
```

AST · строки 119–122

```
121 Возвращает Roles.FindByPredicate([Name](const FContextualAnimRoleDefinition& RoleDef) { return RoleDef.Name == Name; })
```

<a id="sym-211981"></a>

## UContextualAnimRolesAsset::FindRoleDefinitionByName::__anon30a339cc0302

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 121 · function

```
UContextualAnimRolesAsset::FindRoleDefinitionByName::__anon30a339cc0302(const FContextualAnimRoleDefinition& RoleDef)
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — [Name]
121 Возвращает RoleDef.Name == Name
```

<a id="sym-211982"></a>

## UContextualAnimRolesAsset::GetNumRoles

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 124 · function

```
int32 UContextualAnimRolesAsset::GetNumRoles() const
```

Возвращает результат Roles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает Roles.Num()
```

<a id="sym-211983"></a>

## FContextualAnimSet::GetNumMandatoryRoles

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 153 · prototype

```
UE_API int32 FContextualAnimSet::GetNumMandatoryRoles() const
```

[Разбор связанной реализации](symbols-0212.md#sym-211710)

<a id="sym-211984"></a>

## FContextualAnimSceneSection::GetAnimSet

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 164 · prototype

```
UE_API const FContextualAnimSet * FContextualAnimSceneSection::GetAnimSet(int32 AnimSetIdx) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211711)

<a id="sym-211985"></a>

## FContextualAnimSceneSection::GetAnimTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 166 · prototype

```
UE_API const FContextualAnimTrack * FContextualAnimSceneSection::GetAnimTrack(int32 AnimSetIdx,const FName & Role) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211714)

<a id="sym-211986"></a>

## FContextualAnimSceneSection::GetAnimTrack

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 168 · prototype

```
UE_API const FContextualAnimTrack * FContextualAnimSceneSection::GetAnimTrack(int32 AnimSetIdx,int32 AnimTrackIdx) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211716)

<a id="sym-211987"></a>

## FContextualAnimSceneSection::GetIKTargetTransformForRoleAtTime

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 170 · prototype

```
UE_API FTransform FContextualAnimSceneSection::GetIKTargetTransformForRoleAtTime(int32 AnimSetIdx,FName Role,FName TrackName,float Time) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211717)

<a id="sym-211988"></a>

## FContextualAnimSceneSection::FindFirstAnimTrackForRoleThatPassesSelectionCriteria

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 172 · prototype

```
UE_API const FContextualAnimTrack * FContextualAnimSceneSection::FindFirstAnimTrackForRoleThatPassesSelectionCriteria(const FName & Role,const FContextualAnimSceneBindingContext & Primary,const FContextualAnimSceneBindingContext & Querier) const
```

[Разбор связанной реализации](symbols-0212.md#sym-211718)

<a id="sym-211989"></a>

## FContextualAnimSceneSection::GetName

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 174 · function

```
FName FContextualAnimSceneSection::GetName() const
```

AST · строки 174–174

```
174 Возвращает Name
```

<a id="sym-211990"></a>

## FContextualAnimSceneSection::GetWarpPointDefinitions

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 175 · function

```
const TArray<FContextualAnimWarpPointDefinition> & FContextualAnimSceneSection::GetWarpPointDefinitions() const
```

Границы Ctags · строки 175–175

```
175 Возвращает WarpPointDefinitions
```

<a id="sym-211991"></a>

## FContextualAnimSceneSection::GetNumAnimSets

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 176 · function

```
int32 FContextualAnimSceneSection::GetNumAnimSets() const
```

Возвращает результат AnimSets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает AnimSets.Num()
```

<a id="sym-211992"></a>

## FContextualAnimSceneSection::ShouldSyncAnimations

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 177 · function

```
bool FContextualAnimSceneSection::ShouldSyncAnimations() const
```

AST · строки 177–177

```
177 Возвращает bSyncAnimations
```

<a id="sym-211993"></a>

## FContextualAnimSceneSection::GenerateAlignmentTracks

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 193 · prototype

```
UE_API void FContextualAnimSceneSection::GenerateAlignmentTracks(UContextualAnimSceneAsset & SceneAsset)
```

[Разбор связанной реализации](symbols-0212.md#sym-211712)

<a id="sym-211994"></a>

## FContextualAnimSceneSection::GenerateIKTargetTracks

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 194 · prototype

```
UE_API void FContextualAnimSceneSection::GenerateIKTargetTracks(UContextualAnimSceneAsset & SceneAsset)
```

[Разбор связанной реализации](symbols-0212.md#sym-211713)

<a id="sym-211995"></a>

## FContextualAnimPoint::FContextualAnimPoint

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 223 · function

```
FContextualAnimPoint::FContextualAnimPoint()
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-211996"></a>

## FContextualAnimPoint::FContextualAnimPoint

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 224 · function

```
FContextualAnimPoint::FContextualAnimPoint(const FName & InRole,const FTransform & InTransform,float InSpeed,int32 InSectionIdx,int32 InAnimSetIdx,int32 InAnimTrackIdx)
```

AST · строки 224–226

```
225 Инициализирует — : Role(InRole), Transform(InTransform), Speed(InSpeed), SectionIdx(InSectionIdx), AnimSetIdx(InAnimSetIdx), AnimTrackIdx(InAnimTrackIdx)
226 Пустое тело функции.
```

<a id="sym-211997"></a>

## UContextualAnimSceneAsset::UContextualAnimSceneAsset

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 310 · prototype

```
UE_API UContextualAnimSceneAsset::UContextualAnimSceneAsset(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0212.md#sym-211719)

<a id="sym-211998"></a>

## UContextualAnimSceneAsset::PostLoad

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 313 · prototype

```
UE_API void UContextualAnimSceneAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0212.md#sym-211720)

Комментарий исходника

```
Migrate deprecated objects.
```

<a id="sym-211999"></a>

## UContextualAnimSceneAsset::PreSave

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 315 · prototype

```
UE_API void UContextualAnimSceneAsset::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0212.md#sym-211721)

<a id="sym-212000"></a>

## UContextualAnimSceneAsset::PrecomputeData

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/Public/ContextualAnimSceneAsset.h, строка 317 · prototype

```
UE_API void UContextualAnimSceneAsset::PrecomputeData()
```

[Разбор связанной реализации](symbols-0212.md#sym-211722)

