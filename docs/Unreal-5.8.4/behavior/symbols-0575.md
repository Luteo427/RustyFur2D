# Записи 574001–575000

[По модулям](README.md) · [Предыдущий том](symbols-0574.md) · [Следующий том](symbols-0576.md)

<a id="sym-574001"></a>

## UPCGPointArrayData::GetBoundsMaxValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 49 · prototype

```
FPCGPointBoundsMax::ValueRange UPCGPointArrayData::GetBoundsMaxValueRange(bool bAllocate=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564453)

<a id="sym-574002"></a>

## UPCGPointArrayData::GetColorValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 50 · prototype

```
FPCGPointColor::ValueRange UPCGPointArrayData::GetColorValueRange(bool bAllocate=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564454)

<a id="sym-574003"></a>

## UPCGPointArrayData::GetSteepnessValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 51 · prototype

```
FPCGPointSteepness::ValueRange UPCGPointArrayData::GetSteepnessValueRange(bool bAllocate=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564455)

<a id="sym-574004"></a>

## UPCGPointArrayData::GetSeedValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 52 · prototype

```
FPCGPointSeed::ValueRange UPCGPointArrayData::GetSeedValueRange(bool bAllocate=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564456)

<a id="sym-574005"></a>

## UPCGPointArrayData::GetMetadataEntryValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 53 · prototype

```
FPCGPointMetadataEntry::ValueRange UPCGPointArrayData::GetMetadataEntryValueRange(bool bAllocate=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564457)

<a id="sym-574006"></a>

## UPCGPointArrayData::GetConstTransformValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 55 · prototype

```
FPCGPointTransform::ConstValueRange UPCGPointArrayData::GetConstTransformValueRange() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564458)

<a id="sym-574007"></a>

## UPCGPointArrayData::GetConstDensityValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 56 · prototype

```
FPCGPointDensity::ConstValueRange UPCGPointArrayData::GetConstDensityValueRange() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564459)

<a id="sym-574008"></a>

## UPCGPointArrayData::GetConstBoundsMinValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 57 · prototype

```
FPCGPointBoundsMin::ConstValueRange UPCGPointArrayData::GetConstBoundsMinValueRange() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564460)

<a id="sym-574009"></a>

## UPCGPointArrayData::GetConstBoundsMaxValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 58 · prototype

```
FPCGPointBoundsMax::ConstValueRange UPCGPointArrayData::GetConstBoundsMaxValueRange() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564461)

<a id="sym-574010"></a>

## UPCGPointArrayData::GetConstColorValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 59 · prototype

```
FPCGPointColor::ConstValueRange UPCGPointArrayData::GetConstColorValueRange() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564462)

<a id="sym-574011"></a>

## UPCGPointArrayData::GetConstSteepnessValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 60 · prototype

```
FPCGPointSteepness::ConstValueRange UPCGPointArrayData::GetConstSteepnessValueRange() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564463)

<a id="sym-574012"></a>

## UPCGPointArrayData::GetConstSeedValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 61 · prototype

```
FPCGPointSeed::ConstValueRange UPCGPointArrayData::GetConstSeedValueRange() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564464)

<a id="sym-574013"></a>

## UPCGPointArrayData::GetConstMetadataEntryValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 62 · prototype

```
FPCGPointMetadataEntry::ConstValueRange UPCGPointArrayData::GetConstMetadataEntryValueRange() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564465)

<a id="sym-574014"></a>

## UPCGPointArrayData::InitializeSpatialDataInternal

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 66 · prototype

```
void UPCGPointArrayData::InitializeSpatialDataInternal(const FPCGInitializeFromDataParams & InParams)
```

[Разбор связанной реализации](symbols-0565.md#sym-564437)

<a id="sym-574015"></a>

## UPCGPointArrayData::FlattenPropertiesIfNeeded

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 69 · prototype

```
void UPCGPointArrayData::FlattenPropertiesIfNeeded(EPCGPointNativeProperties Property=EPCGPointNativeProperties::All)
```

[Разбор связанной реализации](symbols-0565.md#sym-564441)

<a id="sym-574016"></a>

## UPCGPointArrayData::GetProperty

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 72 · function

```
FPCGPointArrayProperty<typename TPCGPointNativeProperty<Property>::Type> * UPCGPointArrayData::GetProperty(bool bWithInheritance=true)
```

AST · строки 72–120

```
74 Если (bWithInheritance)
76   Если (EnumHasAnyFlags(static_cast<EPCGPointNativeProperties>(InheritedProperties), TPCGPointNativeProperty<Property>::EnumValue))
78     Вызывает check(ParentData)
79     Возвращает ParentData->GetProperty<Property>(bWithInheritance)
83 Если (Property == EPCGPointNativeProperties::Transform)
85   Возвращает &PointArray.Transform
87 Иначе
87   Если (Property == EPCGPointNativeProperties::Density)
89     Возвращает &PointArray.Density
91   Иначе
91     Если (Property == EPCGPointNativeProperties::Steepness)
93       Возвращает &PointArray.Steepness
95     Иначе
95       Если (Property == EPCGPointNativeProperties::BoundsMin)
97         Возвращает &PointArray.BoundsMin
99       Иначе
99         Если (Property == EPCGPointNativeProperties::BoundsMax)
101           Возвращает &PointArray.BoundsMax
103         Иначе
103           Если (Property == EPCGPointNativeProperties::Color)
105             Возвращает &PointArray.Color
107           Иначе
107             Если (Property == EPCGPointNativeProperties::Seed)
109               Возвращает &PointArray.Seed
111             Иначе
111               Если (Property == EPCGPointNativeProperties::MetadataEntry)
113                 Возвращает &PointArray.MetadataEntry
115               Иначе
117                 Операция — static_assert(TPCGPointUnsupportedProperty<Property>::Value, "Unsupported EPCGPointNativeProperties value");
118                 Возвращает nullptr
```

<a id="sym-574017"></a>

## UPCGPointArrayData::GetProperty

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 123 · function

```
const FPCGPointArrayProperty<typename TPCGPointNativeProperty<Property>::Type> * UPCGPointArrayData::GetProperty(bool bWithInheritance=true) const
```

AST · строки 123–171

```
125 Если (bWithInheritance)
127   Если (EnumHasAnyFlags(static_cast<EPCGPointNativeProperties>(InheritedProperties), TPCGPointNativeProperty<Property>::EnumValue))
129     Вызывает check(ParentData)
130     Возвращает ParentData->GetProperty<Property>(bWithInheritance)
134 Если (Property == EPCGPointNativeProperties::Transform)
136   Возвращает &PointArray.Transform
138 Иначе
138   Если (Property == EPCGPointNativeProperties::Density)
140     Возвращает &PointArray.Density
142   Иначе
142     Если (Property == EPCGPointNativeProperties::Steepness)
144       Возвращает &PointArray.Steepness
146     Иначе
146       Если (Property == EPCGPointNativeProperties::BoundsMin)
148         Возвращает &PointArray.BoundsMin
150       Иначе
150         Если (Property == EPCGPointNativeProperties::BoundsMax)
152           Возвращает &PointArray.BoundsMax
154         Иначе
154           Если (Property == EPCGPointNativeProperties::Color)
156             Возвращает &PointArray.Color
158           Иначе
158             Если (Property == EPCGPointNativeProperties::Seed)
160               Возвращает &PointArray.Seed
162             Иначе
162               Если (Property == EPCGPointNativeProperties::MetadataEntry)
164                 Возвращает &PointArray.MetadataEntry
166               Иначе
168                 Операция — static_assert(TPCGPointUnsupportedProperty<Property>::Value, "Unsupported EPCGPointNativeProperties value");
169                 Возвращает nullptr
```

<a id="sym-574018"></a>

## UPCGPointArrayData::FlattenPropertyIfNeeded

Plugins/PCG/Source/PCG/Public/Data/PCGPointArrayData.h, строка 174 · function

```
bool UPCGPointArrayData::FlattenPropertyIfNeeded()
```

AST · строки 174–209

```
176 Операция — using PropertyType = typename TPCGPointNativeProperty<NativeProperty>::Type;
177 Объявляет — EPCGPointNativeProperties EnumValue = TPCGPointNativeProperty<NativeProperty>::EnumValue;
178 Объявляет — EPCGPointNativeProperties InheritedPropertiesEnum = static_cast<EPCGPointNativeProperties>(InheritedProperties);
180 Если (!EnumHasAnyFlags(InheritedPropertiesEnum, EnumValue))
182   Возвращает false
185 Объявляет — const FPCGPointArrayProperty<PropertyType>* InheritedProperty = GetProperty<NativeProperty>(/*bWithInheritance=*/true);
186 Объявляет — FPCGPointArrayProperty<PropertyType>* Property = GetProperty<NativeProperty>(/*bWithInheritance=*/false);
189 Если (ensure(InheritedProperty != Property))
191   Если (InheritedProperty->IsAllocated())
193     Вызывает Property->Allocate(/*bInitializeValues=*/false)
196   Вызывает check(InheritedProperty->Num() == Property->Num())
197   Вызывает InheritedProperty->CopyTo(*Property, 0, 0, Property->Num())
200 Вызывает EnumRemoveFlags(InheritedPropertiesEnum, EnumValue)
201 Записывает в InheritedProperties значение static_cast<uint32>(InheritedPropertiesEnum)
203 Если (InheritedPropertiesEnum == EPCGPointNativeProperties::None)
205   Записывает в ParentData значение nullptr
208 Возвращает true
```

<a id="sym-574019"></a>

## PCGPointHelpers::Lerp

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 22 · prototype

```
void PCGPointHelpers::Lerp(const FPCGPoint & A,const FPCGPoint & B,float Ratio,const UPCGMetadata * SourceMetadata,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata)
```

[Разбор связанной реализации](symbols-0565.md#sym-564466)

<a id="sym-574020"></a>

## PCGPointHelpers::Bilerp

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 23 · prototype

```
void PCGPointHelpers::Bilerp(const FPCGPoint & X0Y0,const FPCGPoint & X1Y0,const FPCGPoint & X0Y1,const FPCGPoint & X1Y1,const UPCGMetadata * SourceMetadata,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata,float XFactor,float YFactor)
```

[Разбор связанной реализации](symbols-0565.md#sym-564469)

<a id="sym-574021"></a>

## PCGPointHelpers::BilerpWithSnapping

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 24 · prototype

```
void PCGPointHelpers::BilerpWithSnapping(const FPCGPoint & X0Y0,const FPCGPoint & X1Y0,const FPCGPoint & X0Y1,const FPCGPoint & X1Y1,const UPCGMetadata * SourceMetadata,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata,float XFactor,float YFactor)
```

[Разбор связанной реализации](symbols-0565.md#sym-564467)

<a id="sym-574022"></a>

## FPCGPointRef::FPCGPointRef

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 31 · prototype

```
FPCGPointRef::FPCGPointRef(const FPCGPoint & InPoint)
```

[Разбор связанной реализации](symbols-0565.md#sym-564470)

<a id="sym-574023"></a>

## FPCGPointRef::FPCGPointRef

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 32 · prototype

```
FPCGPointRef::FPCGPointRef(const FPCGPoint & InPoint,const FBox & InBoundsOverride)
```

[Разбор связанной реализации](symbols-0565.md#sym-564471)

<a id="sym-574024"></a>

## FPCGPointRefSemantics::GetBoundingBox

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 46 · function

```
const FBoxSphereBounds & FPCGPointRefSemantics::GetBoundingBox(const FPCGPointRef & InPoint)
```

Границы Ctags · строки 46–49

```
48 Возвращает InPoint.Bounds
```

<a id="sym-574025"></a>

## FPCGPointRefSemantics::AreElementsEqual

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 51 · function

```
const bool FPCGPointRefSemantics::AreElementsEqual(const FPCGPointRef & A,const FPCGPointRef & B)
```

Результат определяет оператор == для левого операнда A.Point и правого операнда B.Point.

AST · строки 51–55

```
54 Возвращает A.Point == B.Point
```

<a id="sym-574026"></a>

## FPCGPointRefSemantics::ApplyOffset

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 57 · function

```
void FPCGPointRefSemantics::ApplyOffset(FPCGPointRef & InPoint)
```

AST · строки 57–60

```
59 Вызывает ensureMsgf(false, TEXT("Not implemented"))
```

<a id="sym-574027"></a>

## FPCGPointRefSemantics::SetElementId

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 62 · function

```
void FPCGPointRefSemantics::SetElementId(const FPCGPointRef & Element,FOctreeElementId2 OctreeElementID)
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-574028"></a>

## UPCGPointData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 82 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS void UPCGPointData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0565.md#sym-564472)

Комментарий исходника

```
~Begin UObject Interface
```

<a id="sym-574029"></a>

## UPCGPointData::CreateStaticAccessor

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 86 · prototype

```
UE_API TUniquePtr<IPCGAttributeAccessor> UPCGPointData::CreateStaticAccessor(const FPCGAttributePropertySelector & InSelector,bool bQuiet=false)
```

[Разбор связанной реализации](symbols-0565.md#sym-564475)

Комментарий исходника

```
Static helper to create an accessor on a data that doesn't yet exist, as accessors for point data don't rely on existing data.
```

<a id="sym-574030"></a>

## UPCGPointData::GetPointAccessorMethods

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 89 · prototype

```
UE_API FPCGAttributeAccessorMethods UPCGPointData::GetPointAccessorMethods()
```

[Разбор связанной реализации](symbols-0565.md#sym-564476)

Комментарий исходника

```
Get the functions to the accessor factory
```

<a id="sym-574031"></a>

## UPCGPointData::IsValidRef

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 92 · function

```
bool UPCGPointData::IsValidRef(const PCGPointOctree::FPointRef & InPointRef) const
```

Возвращает результат Points.IsValidIndex с аргументами InPointRef.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает Points.IsValidIndex(InPointRef.Index)
```

<a id="sym-574032"></a>

## UPCGPointData::GetTransformsCopy

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 94 · prototype

```
UE_API TArray<FTransform> UPCGPointData::GetTransformsCopy() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564481)

<a id="sym-574033"></a>

## UPCGPointData::GetTransformValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 96 · prototype

```
UE_API FPCGPointTransform::ValueRange UPCGPointData::GetTransformValueRange(bool bAllocate=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564483)

<a id="sym-574034"></a>

## UPCGPointData::GetDensityValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 97 · prototype

```
UE_API FPCGPointDensity::ValueRange UPCGPointData::GetDensityValueRange(bool bAllocate=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564484)

<a id="sym-574035"></a>

## UPCGPointData::GetBoundsMinValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 98 · prototype

```
UE_API FPCGPointBoundsMin::ValueRange UPCGPointData::GetBoundsMinValueRange(bool bAllocate=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564485)

<a id="sym-574036"></a>

## UPCGPointData::GetBoundsMaxValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 99 · prototype

```
UE_API FPCGPointBoundsMax::ValueRange UPCGPointData::GetBoundsMaxValueRange(bool bAllocate=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564486)

<a id="sym-574037"></a>

## UPCGPointData::GetColorValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 100 · prototype

```
UE_API FPCGPointColor::ValueRange UPCGPointData::GetColorValueRange(bool bAllocate=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564487)

<a id="sym-574038"></a>

## UPCGPointData::GetSteepnessValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 101 · prototype

```
UE_API FPCGPointSteepness::ValueRange UPCGPointData::GetSteepnessValueRange(bool bAllocate=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564488)

<a id="sym-574039"></a>

## UPCGPointData::GetSeedValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 102 · prototype

```
UE_API FPCGPointSeed::ValueRange UPCGPointData::GetSeedValueRange(bool bAllocate=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564489)

<a id="sym-574040"></a>

## UPCGPointData::GetMetadataEntryValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 103 · prototype

```
UE_API FPCGPointMetadataEntry::ValueRange UPCGPointData::GetMetadataEntryValueRange(bool bAllocate=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564490)

<a id="sym-574041"></a>

## UPCGPointData::GetConstTransformValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 105 · prototype

```
UE_API FPCGPointTransform::ConstValueRange UPCGPointData::GetConstTransformValueRange() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564491)

<a id="sym-574042"></a>

## UPCGPointData::GetConstDensityValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 106 · prototype

```
UE_API FPCGPointDensity::ConstValueRange UPCGPointData::GetConstDensityValueRange() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564492)

<a id="sym-574043"></a>

## UPCGPointData::GetConstBoundsMinValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 107 · prototype

```
UE_API FPCGPointBoundsMin::ConstValueRange UPCGPointData::GetConstBoundsMinValueRange() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564493)

<a id="sym-574044"></a>

## UPCGPointData::GetConstBoundsMaxValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 108 · prototype

```
UE_API FPCGPointBoundsMax::ConstValueRange UPCGPointData::GetConstBoundsMaxValueRange() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564494)

<a id="sym-574045"></a>

## UPCGPointData::GetConstColorValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 109 · prototype

```
UE_API FPCGPointColor::ConstValueRange UPCGPointData::GetConstColorValueRange() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564495)

<a id="sym-574046"></a>

## UPCGPointData::GetConstSteepnessValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 110 · prototype

```
UE_API FPCGPointSteepness::ConstValueRange UPCGPointData::GetConstSteepnessValueRange() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564496)

<a id="sym-574047"></a>

## UPCGPointData::GetConstSeedValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 111 · prototype

```
UE_API FPCGPointSeed::ConstValueRange UPCGPointData::GetConstSeedValueRange() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564497)

<a id="sym-574048"></a>

## UPCGPointData::GetConstMetadataEntryValueRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 112 · prototype

```
UE_API FPCGPointMetadataEntry::ConstValueRange UPCGPointData::GetConstMetadataEntryValueRange() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564498)

<a id="sym-574049"></a>

## UPCGPointData::MoveRange

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 114 · prototype

```
UE_API void UPCGPointData::MoveRange(int32 RangeStartIndex,int32 MoveToIndex,int32 NumElements)
```

[Разбор связанной реализации](symbols-0565.md#sym-564505)

<a id="sym-574050"></a>

## UPCGPointData::CopyPointsTo

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 116 · prototype

```
UE_API void UPCGPointData::CopyPointsTo(UPCGBasePointData * OutData,int32 ReadStartIndex,int32 WriteStartIndex,int32 Count) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564504)

<a id="sym-574051"></a>

## UPCGPointData::ToPointData

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 120 · function

```
const UPCGPointData * UPCGPointData::ToPointData(FPCGContext * Context,const FBox & InBounds=FBox (EForceInit::ForceInit)) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 120–120

```
120 Возвращает this
```

<a id="sym-574052"></a>

## UPCGPointData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 122 · prototype

```
UE_API UPCGSpatialData * UPCGPointData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564503)

<a id="sym-574053"></a>

## UPCGPointData::GetPoints

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 127 · function

```
const TArray<FPCGPoint> & UPCGPointData::GetPoints() const
```

Границы Ctags · строки 127–127

```
127 Возвращает Points
```

<a id="sym-574054"></a>

## UPCGPointData::GetPointsCopy

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 130 · function

```
TArray<FPCGPoint> UPCGPointData::GetPointsCopy() const
```

AST · строки 130–130

```
130 Возвращает Points
```

<a id="sym-574055"></a>

## UPCGPointData::GetNumPoints

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 132 · function

```
int32 UPCGPointData::GetNumPoints() const
```

Возвращает результат Points.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает Points.Num()
```

<a id="sym-574056"></a>

## UPCGPointData::SetNumPoints

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 134 · prototype

```
UE_API void UPCGPointData::SetNumPoints(int32 InNumPoints,bool bInitializeValues=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564500)

<a id="sym-574057"></a>

## UPCGPointData::GetPoint

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 137 · prototype

```
UE_API FPCGPoint UPCGPointData::GetPoint(int32 Index) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564501)

<a id="sym-574058"></a>

## UPCGPointData::SetPoints

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 140 · prototype

```
UE_API void UPCGPointData::SetPoints(const TArray<FPCGPoint> & InPoints)
```

[Разбор связанной реализации](symbols-0565.md#sym-564499)

<a id="sym-574059"></a>

## UPCGPointData::GetMutablePoints

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 142 · prototype

```
UE_API TArray<FPCGPoint> & UPCGPointData::GetMutablePoints()
```

[Разбор связанной реализации](symbols-0565.md#sym-564473)

<a id="sym-574060"></a>

## UPCGPointData::GetOctree

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 146 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API const PointOctree & UPCGPointData::GetOctree() const
```

Реализация для этой записи пока не установлена.

<a id="sym-574061"></a>

## UPCGPointData::IsOctreeDirty

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 148 · function

```
bool UPCGPointData::IsOctreeDirty() const
```

AST · строки 148–148

```
148 Возвращает bOctreeOldIsDirty
```

<a id="sym-574062"></a>

## UPCGPointData::RebuildOctreeOld

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 152 · prototype

```
void UPCGPointData::RebuildOctreeOld() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564502)

<a id="sym-574063"></a>

## UPCGPointData::DirtyCache

Plugins/PCG/Source/PCG/Public/Data/PCGPointData.h, строка 154 · function

```
void UPCGPointData::DirtyCache()
```

AST · строки 154–158

```
156 Вызывает Super::DirtyCache()
157 Записывает в bOctreeOldIsDirty значение true
```

<a id="sym-574064"></a>

## UPCGPolyLineData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 26 · function

```
UPCGPolyLineData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoPolyline)
```

Границы Ctags · строки 26–30

```
30 Возвращает 1
```

<a id="sym-574065"></a>

## UPCGPolyLineData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 31 · prototype

```
UE_API FBox UPCGPolyLineData::GetBounds() const
```

Реализация для этой записи пока не установлена.

<a id="sym-574066"></a>

## UPCGPolyLineData::GetTransform

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 36 · function

```
FTransform UPCGPolyLineData::GetTransform() const
```

AST · строки 36–36

```
36 Возвращает FTransform::Identity
```

<a id="sym-574067"></a>

## UPCGPolyLineData::GetNumSegments

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 40 · prototype

```
int UPCGPolyLineData::GetNumSegments() const
```

Явное объявление · строки 40–40

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-574068"></a>

## UPCGPolyLineData::GetNumVertices

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 43 · prototype

```
UE_API int UPCGPolyLineData::GetNumVertices() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564508)

<a id="sym-574069"></a>

## UPCGPolyLineData::GetSegmentLength

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 47 · prototype

```
double UPCGPolyLineData::GetSegmentLength(int SegmentIndex) const
```

Явное объявление · строки 47–47

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-574070"></a>

## UPCGPolyLineData::GetLocationAtAlpha

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 51 · prototype

```
FVector UPCGPolyLineData::GetLocationAtAlpha(float Alpha) const
```

Явное объявление · строки 51–51

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-574071"></a>

## UPCGPolyLineData::GetTransformAtDistance

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 62 · prototype

```
FTransform UPCGPolyLineData::GetTransformAtDistance(int SegmentIndex,double Distance,bool bWorldSpace=true,FBox * OutBounds=nullptr) const
```

Явное объявление · строки 62–62

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-574072"></a>

## UPCGPolyLineData::K2_GetTransformAtDistance

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 66 · prototype

```
UE_API FTransform UPCGPolyLineData::K2_GetTransformAtDistance(int SegmentIndex,double Distance,FBox & OutBounds,bool bWorldSpace=true) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564509)

Комментарий исходника

```
Get the location at a distance along the line.
```

<a id="sym-574073"></a>

## UPCGPolyLineData::GetLocationAtDistance

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 70 · function

```
FVector UPCGPolyLineData::GetLocationAtDistance(int SegmentIndex,double Distance,bool bWorldSpace=true) const
```

AST · строки 70–70

```
70 Возвращает GetTransformAtDistance(SegmentIndex, Distance, bWorldSpace).GetLocation()
```

<a id="sym-574074"></a>

## UPCGPolyLineData::GetCurvatureAtDistance

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 74 · function

```
double UPCGPolyLineData::GetCurvatureAtDistance(int SegmentIndex,double Distance) const
```

AST · строки 74–74

```
74 Возвращает 0
```

<a id="sym-574075"></a>

## UPCGPolyLineData::GetAlphaAtDistance

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 81 · prototype

```
UE_API float UPCGPolyLineData::GetAlphaAtDistance(int SegmentIndex,double Distance) const
```

Комментарий исходника

```
Get a value [0,1] representing how far along the point is to the end of the line. Each segment on the line represents a same-size interval.
For example, if there are three segments, each segment will take up 0.333... of the interval.
```

<a id="sym-574076"></a>

## UPCGPolyLineData::GetInputKeyAtDistance

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 85 · function

```
float UPCGPolyLineData::GetInputKeyAtDistance(int SegmentIndex,double Distance) const
```

AST · строки 85–85

```
85 Возвращает 0
```

<a id="sym-574077"></a>

## UPCGPolyLineData::GetInputKeyAtAlpha

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 89 · prototype

```
UE_API float UPCGPolyLineData::GetInputKeyAtAlpha(float Alpha) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564510)

Комментарий исходника

```
Get the input key from the normalized distance of [0, 1] across the entire the poly line.
```

<a id="sym-574078"></a>

## UPCGPolyLineData::GetTangentsAtSegmentStart

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 93 · prototype

```
UE_API void UPCGPolyLineData::GetTangentsAtSegmentStart(int SegmentIndex,FVector & OutArriveTangent,FVector & OutLeaveTangent) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564511)

Комментарий исходника

```
Get the arrive and leave tangents for a control point via its segment index.
```

<a id="sym-574079"></a>

## UPCGPolyLineData::GetDistanceAtSegmentStart

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 97 · function

```
double UPCGPolyLineData::GetDistanceAtSegmentStart(int SegmentIndex) const
```

AST · строки 97–97

```
97 Возвращает 0
```

<a id="sym-574080"></a>

## UPCGPolyLineData::IsClosed

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 101 · function

```
bool UPCGPolyLineData::IsClosed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-574081"></a>

## UPCGPolyLineData::WriteMetadataToPoint

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 107 · function

```
void UPCGPolyLineData::WriteMetadataToPoint(float InputKey,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-574082"></a>

## UPCGPolyLineData::GetConstVerticesEntryKeys

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 109 · function

```
TConstArrayView<PCGMetadataEntryKey> UPCGPolyLineData::GetConstVerticesEntryKeys() const
```

AST · строки 109–109

```
109 Возвращает {}
```

<a id="sym-574083"></a>

## UPCGPolyLineData::AllocateMetadataEntries

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 110 · function

```
void UPCGPolyLineData::AllocateMetadataEntries()
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-574084"></a>

## UPCGPolyLineData::GetMutableVerticesEntryKeys

Plugins/PCG/Source/PCG/Public/Data/PCGPolyLineData.h, строка 111 · function

```
TArrayView<PCGMetadataEntryKey> UPCGPolyLineData::GetMutableVerticesEntryKeys()
```

AST · строки 111–111

```
111 Возвращает {}
```

<a id="sym-574085"></a>

## PCGPolygon2DData::ReversePolygon

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 46 · prototype

```
void PCGPolygon2DData::ReversePolygon(UE::Geometry::FGeneralPolygon2d & Polygon,TArray<int64> & PolygonEntryKeys)
```

[Разбор связанной реализации](symbols-0565.md#sym-564514)

Комментарий исходника

```
Reverses the given polygon & its entry keys with proper hole support.
```

<a id="sym-574086"></a>

## PCGPolygon2DData::PolygonVertexCount

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 49 · prototype

```
int PCGPolygon2DData::PolygonVertexCount(const UE::Geometry::FGeneralPolygon2d & InPoly)
```

[Разбор связанной реализации](symbols-0565.md#sym-564515)

Комментарий исходника

```
Counts the number of vertices in a polygon, including the hole vertices.
```

<a id="sym-574087"></a>

## PCGPolygon2DData::GetVertexIndex

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 52 · prototype

```
int PCGPolygon2DData::GetVertexIndex(const UE::Geometry::FGeneralPolygon2d & InPoly,int InSegmentIndex,int InHoleIndex)
```

[Разбор связанной реализации](symbols-0565.md#sym-564516)

Комментарий исходника

```
Returns the vertex index (0 to number of vertices - 1) from a segment index & hole index.
```

<a id="sym-574088"></a>

## PCGPolygon2DData::GetStartEndVertexIndices

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 55 · prototype

```
void PCGPolygon2DData::GetStartEndVertexIndices(const UE::Geometry::FGeneralPolygon2d & InPoly,int InSegmentIndex,int InHoleIndex,int & OutStartVertexIndex,int & OutEndVertexIndex)
```

[Разбор связанной реализации](symbols-0565.md#sym-564517)

Комментарий исходника

```
Returns the vertex indices of a segment start and end.
```

<a id="sym-574089"></a>

## FPCGDataTypeInfoPolygon2D::PCG_DECLARE_LEGACY_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 63 · prototype

```
FPCGDataTypeInfoPolygon2D::PCG_DECLARE_LEGACY_TYPE_INFO(EPCGDataType::Polygon2D)
```

[Одноимённые определения макроса](macros.md#macro-1634)

<a id="sym-574090"></a>

## FPCGDataTypeInfoPolygon2D::SupportsConversionTo

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 65 · prototype

```
bool FPCGDataTypeInfoPolygon2D::SupportsConversionTo(const FPCGDataTypeIdentifier & ThisType,const FPCGDataTypeIdentifier & OutputType,TSubclassOf<UPCGSettings> * OptionalOutConversionSettings,FText * OptionalOutCompatibilityMessage) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564521)

<a id="sym-574091"></a>

## UPCGPolygon2DData::UPCGPolygon2DData

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 75 · prototype

```
UPCGPolygon2DData::UPCGPolygon2DData(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0565.md#sym-564520)

<a id="sym-574092"></a>

## UPCGPolygon2DData::Serialize

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 78 · prototype

```
void UPCGPolygon2DData::Serialize(FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0565.md#sym-564522)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-574093"></a>

## UPCGPolygon2DData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 79 · prototype

```
void UPCGPolygon2DData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0565.md#sym-564523)

<a id="sym-574094"></a>

## UPCGPolygon2DData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 83 · prototype

```
UPCGPolygon2DData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoPolygon2D)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-574095"></a>

## UPCGPolygon2DData::GetDefaultMetadataDomainID

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 86 · function

```
FPCGMetadataDomainID UPCGPolygon2DData::GetDefaultMetadataDomainID() const
```

AST · строки 86–86

```
86 Возвращает PCGMetadataDomainID::Elements
```

<a id="sym-574096"></a>

## UPCGPolygon2DData::GetAllSupportedMetadataDomainIDs

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 87 · function

```
TArray<FPCGMetadataDomainID> UPCGPolygon2DData::GetAllSupportedMetadataDomainIDs() const
```

AST · строки 87–87

```
87 Возвращает { PCGMetadataDomainID::Data, PCGMetadataDomainID::Elements }
```

<a id="sym-574097"></a>

## UPCGPolygon2DData::GetMetadataDomainIDFromSelector

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 88 · prototype

```
FPCGMetadataDomainID UPCGPolygon2DData::GetMetadataDomainIDFromSelector(const FPCGAttributePropertySelector & InSelector) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564525)

<a id="sym-574098"></a>

## UPCGPolygon2DData::SetDomainFromDomainID

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 89 · prototype

```
bool UPCGPolygon2DData::SetDomainFromDomainID(const FPCGMetadataDomainID & InDomainID,FPCGAttributePropertySelector & InOutSelector) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564526)

<a id="sym-574099"></a>

## UPCGPolygon2DData::SupportsFullDataCrc

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 92 · function

```
bool UPCGPolygon2DData::SupportsFullDataCrc() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–92

```
92 Возвращает true
```

<a id="sym-574100"></a>

## UPCGPolygon2DData::GetDimension

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 97 · function

```
int UPCGPolygon2DData::GetDimension() const
```

AST · строки 97–97

```
97 Возвращает 2
```

<a id="sym-574101"></a>

## UPCGPolygon2DData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 98 · prototype

```
FBox UPCGPolygon2DData::GetBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564532)

<a id="sym-574102"></a>

## UPCGPolygon2DData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 99 · prototype

```
bool UPCGPolygon2DData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564527)

<a id="sym-574103"></a>

## UPCGPolygon2DData::ProjectPoint

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 100 · prototype

```
bool UPCGPolygon2DData::ProjectPoint(const FTransform & Transform,const FBox & Bounds,const FPCGProjectionParams & Params,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564528)

<a id="sym-574104"></a>

## UPCGPolygon2DData::WriteMetadataToPoint

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 102 · prototype

```
void UPCGPolygon2DData::WriteMetadataToPoint(float InputKey,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564529)

<a id="sym-574105"></a>

## UPCGPolygon2DData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 105 · prototype

```
UPCGSpatialData * UPCGPolygon2DData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564531)

<a id="sym-574106"></a>

## UPCGPolygon2DData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 110 · prototype

```
const UPCGPointData * UPCGPolygon2DData::CreatePointData(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564533)

Комментарий исходника

```
~Begin UPCGSpatialDataWithPointCache interface
```

<a id="sym-574107"></a>

## UPCGPolygon2DData::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 111 · prototype

```
const UPCGPointArrayData * UPCGPolygon2DData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564534)

<a id="sym-574108"></a>

## UPCGPolygon2DData::GetTransform

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 115 · function

```
FTransform UPCGPolygon2DData::GetTransform() const
```

AST · строки 115–115

```
115 Возвращает Transform
```

<a id="sym-574109"></a>

## UPCGPolygon2DData::GetNumSegments

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 116 · prototype

```
int UPCGPolygon2DData::GetNumSegments() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564536)

<a id="sym-574110"></a>

## UPCGPolygon2DData::GetNumVertices

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 117 · function

```
int UPCGPolygon2DData::GetNumVertices() const
```

Возвращает результат GetNumSegments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает GetNumSegments()
```

<a id="sym-574111"></a>

## UPCGPolygon2DData::GetSegmentLength

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 118 · prototype

```
double UPCGPolygon2DData::GetSegmentLength(int SegmentIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564537)

<a id="sym-574112"></a>

## UPCGPolygon2DData::GetLocationAtAlpha

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 119 · prototype

```
FVector UPCGPolygon2DData::GetLocationAtAlpha(float Alpha) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564538)

<a id="sym-574113"></a>

## UPCGPolygon2DData::GetTransformAtAlpha

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 120 · prototype

```
FTransform UPCGPolygon2DData::GetTransformAtAlpha(float Alpha) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564539)

<a id="sym-574114"></a>

## UPCGPolygon2DData::GetTransformAtDistance

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 121 · prototype

```
FTransform UPCGPolygon2DData::GetTransformAtDistance(int SegmentIndex,double Distance,bool bWorldSpace=true,FBox * OutBounds=nullptr) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564540)

<a id="sym-574115"></a>

## UPCGPolygon2DData::GetInputKeyAtDistance

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 122 · prototype

```
float UPCGPolygon2DData::GetInputKeyAtDistance(int SegmentIndex,double Distance) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564541)

<a id="sym-574116"></a>

## UPCGPolygon2DData::GetDistanceAtSegmentStart

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 123 · prototype

```
double UPCGPolygon2DData::GetDistanceAtSegmentStart(int SegmentIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564542)

<a id="sym-574117"></a>

## UPCGPolygon2DData::IsClosed

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 124 · function

```
bool UPCGPolygon2DData::IsClosed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–124

```
124 Возвращает true
```

<a id="sym-574118"></a>

## UPCGPolygon2DData::GetConstVerticesEntryKeys

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 126 · function

```
TConstArrayView<PCGMetadataEntryKey> UPCGPolygon2DData::GetConstVerticesEntryKeys() const
```

AST · строки 126–126

```
126 Возвращает VertexEntryKeys
```

<a id="sym-574119"></a>

## UPCGPolygon2DData::AllocateMetadataEntries

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 127 · prototype

```
void UPCGPolygon2DData::AllocateMetadataEntries()
```

[Разбор связанной реализации](symbols-0565.md#sym-564547)

<a id="sym-574120"></a>

## UPCGPolygon2DData::GetMutableVerticesEntryKeys

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 128 · function

```
TArrayView<PCGMetadataEntryKey> UPCGPolygon2DData::GetMutableVerticesEntryKeys()
```

AST · строки 128–128

```
128 Возвращает VertexEntryKeys
```

<a id="sym-574121"></a>

## UPCGPolygon2DData::CreateStaticAccessor

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 132 · prototype

```
TUniquePtr<IPCGAttributeAccessor> UPCGPolygon2DData::CreateStaticAccessor(const UPCGPolygon2DData * InData,const FPCGAttributePropertySelector & InSelector,bool bQuiet=false,bool bConst=false)
```

[Разбор связанной реализации](symbols-0565.md#sym-564548)

Комментарий исходника

```
Static helper to create an accessor on a data that doesn't yet exist, as accessors for spline data don't rely on existing data.
```

<a id="sym-574122"></a>

## UPCGPolygon2DData::CreateAccessorKeys

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 135 · prototype

```
TUniquePtr<IPCGAttributeAccessorKeys> UPCGPolygon2DData::CreateAccessorKeys(const FPCGAttributePropertySelector & InSelector,bool bQuiet=false)
```

[Разбор связанной реализации](symbols-0565.md#sym-564549)

Комментарий исходника

```
Helper to create an accessor keys for data that doesn't yet exist.
```

<a id="sym-574123"></a>

## UPCGPolygon2DData::CreateConstAccessorKeys

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 136 · prototype

```
TUniquePtr<const IPCGAttributeAccessorKeys> UPCGPolygon2DData::CreateConstAccessorKeys(const FPCGAttributePropertySelector & InSelector,bool bQuiet=false) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564550)

<a id="sym-574124"></a>

## UPCGPolygon2DData::GetPolygon2DAccessorMethods

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 139 · prototype

```
FPCGAttributeAccessorMethods UPCGPolygon2DData::GetPolygon2DAccessorMethods()
```

[Разбор связанной реализации](symbols-0565.md#sym-564551)

Комментарий исходника

```
Get the functions to the accessor factory
```

<a id="sym-574125"></a>

## UPCGPolygon2DData::UpdateVertexInPlace

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 147 · function

```
void UPCGPolygon2DData::UpdateVertexInPlace(const FVector2d & Vertex,int32 HoleIndex,int32 VertexIndex)
```

Передаёт управление Polygon.UpdateVertexInPlace с аргументами Vertex, HoleIndex, VertexIndex. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает Polygon.UpdateVertexInPlace(Vertex, HoleIndex, VertexIndex)
```

<a id="sym-574126"></a>

## UPCGPolygon2DData::GetPolygon

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 153 · function

```
const UE::Geometry::FGeneralPolygon2d & UPCGPolygon2DData::GetPolygon() const
```

Границы Ctags · строки 153–153

```
153 Возвращает Polygon
```

<a id="sym-574127"></a>

## UPCGPolygon2DData::GetSegmentIndexToSegmentAndHoleIndices

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 154 · function

```
const TMap<int,TPair<int,int>> & UPCGPolygon2DData::GetSegmentIndexToSegmentAndHoleIndices() const
```

Границы Ctags · строки 154–154

```
154 Возвращает SegmentIndexToSegmentAndHoleIndices
```

<a id="sym-574128"></a>

## UPCGPolygon2DData::SetPolygon

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 156 · prototype

```
void UPCGPolygon2DData::SetPolygon(const UE::Geometry::FGeneralPolygon2d & InPolygon,TConstArrayView<PCGMetadataEntryKey> * InOptionalEntryKeys=nullptr)
```

[Разбор связанной реализации](symbols-0565.md#sym-564543)

<a id="sym-574129"></a>

## UPCGPolygon2DData::SetPolygon

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 157 · prototype

```
void UPCGPolygon2DData::SetPolygon(UE::Geometry::FGeneralPolygon2d && InPolygon,TConstArrayView<PCGMetadataEntryKey> * InOptionalEntryKeys=nullptr)
```

[Разбор связанной реализации](symbols-0565.md#sym-564544)

<a id="sym-574130"></a>

## UPCGPolygon2DData::SetTransform

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 158 · prototype

```
void UPCGPolygon2DData::SetTransform(const FTransform & InTransform,bool bCheckWinding=false)
```

[Разбор связанной реализации](symbols-0565.md#sym-564545)

<a id="sym-574131"></a>

## UPCGPolygon2DData::WriteMetadataToEntry

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 160 · prototype

```
void UPCGPolygon2DData::WriteMetadataToEntry(float InputKey,PCGMetadataEntryKey & OutEntryKey,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564530)

<a id="sym-574132"></a>

## UPCGPolygon2DData::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 163 · prototype

```
const UPCGBasePointData * UPCGPolygon2DData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564535)

<a id="sym-574133"></a>

## UPCGPolygon2DData::UpdateMappings

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DData.h, строка 166 · prototype

```
void UPCGPolygon2DData::UpdateMappings()
```

[Разбор связанной реализации](symbols-0565.md#sym-564546)

<a id="sym-574134"></a>

## UPCGPolygon2DInteriorSurfaceData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DInteriorData.h, строка 16 · prototype

```
void UPCGPolygon2DInteriorSurfaceData::Initialize(FPCGContext * Context,const UPCGPolygon2DData * InPolygonData)
```

[Разбор связанной реализации](symbols-0565.md#sym-564556)

<a id="sym-574135"></a>

## UPCGPolygon2DInteriorSurfaceData::AddToCrc

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DInteriorData.h, строка 19 · prototype

```
void UPCGPolygon2DInteriorSurfaceData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564557)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-574136"></a>

## UPCGPolygon2DInteriorSurfaceData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DInteriorData.h, строка 23 · prototype

```
FBox UPCGPolygon2DInteriorSurfaceData::GetBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564558)

Комментарий исходника

```
~Begin UPCGSpatialData interface
```

<a id="sym-574137"></a>

## UPCGPolygon2DInteriorSurfaceData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DInteriorData.h, строка 24 · prototype

```
bool UPCGPolygon2DInteriorSurfaceData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564559)

<a id="sym-574138"></a>

## UPCGPolygon2DInteriorSurfaceData::ProjectPoint

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DInteriorData.h, строка 25 · prototype

```
bool UPCGPolygon2DInteriorSurfaceData::ProjectPoint(const FTransform & Transform,const FBox & Bounds,const FPCGProjectionParams & Params,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564560)

<a id="sym-574139"></a>

## UPCGPolygon2DInteriorSurfaceData::HasNonTrivialTransform

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DInteriorData.h, строка 26 · function

```
bool UPCGPolygon2DInteriorSurfaceData::HasNonTrivialTransform() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-574140"></a>

## UPCGPolygon2DInteriorSurfaceData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DInteriorData.h, строка 28 · prototype

```
UPCGSpatialData * UPCGPolygon2DInteriorSurfaceData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564561)

<a id="sym-574141"></a>

## UPCGPolygon2DInteriorSurfaceData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DInteriorData.h, строка 33 · prototype

```
const UPCGPointData * UPCGPolygon2DInteriorSurfaceData::CreatePointData(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564562)

Комментарий исходника

```
~Begin UPCGSpatialDataWithPointCache interface
```

<a id="sym-574142"></a>

## UPCGPolygon2DInteriorSurfaceData::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DInteriorData.h, строка 34 · prototype

```
const UPCGPointArrayData * UPCGPolygon2DInteriorSurfaceData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564563)

<a id="sym-574143"></a>

## UPCGPolygon2DInteriorSurfaceData::GetPolygonData

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DInteriorData.h, строка 37 · function

```
const UPCGPolygon2DData * UPCGPolygon2DInteriorSurfaceData::GetPolygonData() const
```

AST · строки 37–37

```
37 Возвращает Polygon
```

<a id="sym-574144"></a>

## UPCGPolygon2DInteriorSurfaceData::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGPolygon2DInteriorData.h, строка 40 · prototype

```
const UPCGBasePointData * UPCGPolygon2DInteriorSurfaceData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564564)

<a id="sym-574145"></a>

## UPCGPrimitiveData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGPrimitiveData.h, строка 25 · prototype

```
UE_API void UPCGPrimitiveData::Initialize(UPrimitiveComponent * InPrim)
```

Реализация для этой записи пока не установлена.

<a id="sym-574146"></a>

## UPCGPrimitiveData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGPrimitiveData.h, строка 28 · prototype

```
UPCGPrimitiveData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoPrimitive)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-574147"></a>

## UPCGPrimitiveData::GetDimension

Plugins/PCG/Source/PCG/Public/Data/PCGPrimitiveData.h, строка 33 · function

```
int UPCGPrimitiveData::GetDimension() const
```

AST · строки 33–33

```
33 Возвращает 3
```

<a id="sym-574148"></a>

## UPCGPrimitiveData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGPrimitiveData.h, строка 34 · function

```
FBox UPCGPrimitiveData::GetBounds() const
```

AST · строки 34–34

```
34 Возвращает CachedBounds
```

<a id="sym-574149"></a>

## UPCGPrimitiveData::GetStrictBounds

Plugins/PCG/Source/PCG/Public/Data/PCGPrimitiveData.h, строка 35 · function

```
FBox UPCGPrimitiveData::GetStrictBounds() const
```

AST · строки 35–35

```
35 Возвращает CachedStrictBounds
```

<a id="sym-574150"></a>

## UPCGPrimitiveData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGPrimitiveData.h, строка 36 · prototype

```
UE_API bool UPCGPrimitiveData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564567)

<a id="sym-574151"></a>

## UPCGPrimitiveData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGPrimitiveData.h, строка 41 · prototype

```
UE_API UPCGSpatialData * UPCGPrimitiveData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564571)

<a id="sym-574152"></a>

## UPCGPrimitiveData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGPrimitiveData.h, строка 46 · prototype

```
UE_API const UPCGPointData * UPCGPrimitiveData::CreatePointData(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564568)

Комментарий исходника

```
~Begin UPCGSpatialDataWithPointCache implementation
```

<a id="sym-574153"></a>

## UPCGPrimitiveData::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGPrimitiveData.h, строка 47 · prototype

```
UE_API const UPCGPointArrayData * UPCGPrimitiveData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564569)

<a id="sym-574154"></a>

## UPCGPrimitiveData::GetComponent

Plugins/PCG/Source/PCG/Public/Data/PCGPrimitiveData.h, строка 50 · function

```
TWeakObjectPtr<UPrimitiveComponent> UPCGPrimitiveData::GetComponent() const
```

AST · строки 50–50

```
50 Возвращает Primitive
```

<a id="sym-574155"></a>

## UPCGPrimitiveData::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGPrimitiveData.h, строка 56 · prototype

```
UE_API const UPCGBasePointData * UPCGPrimitiveData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564570)

<a id="sym-574156"></a>

## UPCGProjectionData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 19 · prototype

```
UE_API void UPCGProjectionData::Initialize(const UPCGSpatialData * InSource,const UPCGSpatialData * InTarget,const FPCGProjectionParams & InProjectionParams)
```

[Разбор связанной реализации](symbols-0565.md#sym-564574)

<a id="sym-574157"></a>

## UPCGProjectionData::PostLoad

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 22 · prototype

```
UE_API void UPCGProjectionData::PostLoad()
```

[Разбор связанной реализации](symbols-0565.md#sym-564575)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-574158"></a>

## UPCGProjectionData::GetProjectionParams

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 25 · function

```
const FPCGProjectionParams & UPCGProjectionData::GetProjectionParams() const
```

Границы Ctags · строки 25–25

```
25 Возвращает ProjectionParams
```

<a id="sym-574159"></a>

## UPCGProjectionData::ComputeCrc

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 28 · prototype

```
UE_API FPCGCrc UPCGProjectionData::ComputeCrc(bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564576)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-574160"></a>

## UPCGProjectionData::AddToCrc

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 29 · prototype

```
UE_API void UPCGProjectionData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564577)

<a id="sym-574161"></a>

## UPCGProjectionData::GetDimension

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 33 · prototype

```
UE_API int UPCGProjectionData::GetDimension() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564578)

Комментарий исходника

```
~Begin UPCGSpatialData interface
```

<a id="sym-574162"></a>

## UPCGProjectionData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 34 · prototype

```
UE_API FBox UPCGProjectionData::GetBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564579)

<a id="sym-574163"></a>

## UPCGProjectionData::GetStrictBounds

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 35 · prototype

```
UE_API FBox UPCGProjectionData::GetStrictBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564580)

<a id="sym-574164"></a>

## UPCGProjectionData::GetNormal

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 36 · prototype

```
UE_API FVector UPCGProjectionData::GetNormal() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564581)

<a id="sym-574165"></a>

## UPCGProjectionData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 37 · prototype

```
UE_API bool UPCGProjectionData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564583)

<a id="sym-574166"></a>

## UPCGProjectionData::HasNonTrivialTransform

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 38 · prototype

```
UE_API bool UPCGProjectionData::HasNonTrivialTransform() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564584)

<a id="sym-574167"></a>

## UPCGProjectionData::RequiresCollapseToSample

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 39 · prototype

```
UE_API bool UPCGProjectionData::RequiresCollapseToSample() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564585)

<a id="sym-574168"></a>

## UPCGProjectionData::InitializeTargetMetadata

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 40 · prototype

```
UE_API void UPCGProjectionData::InitializeTargetMetadata(const FPCGInitializeFromDataParams & InParams,UPCGMetadata * MetadataToInitialize) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564598)

<a id="sym-574169"></a>

## UPCGProjectionData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 42 · prototype

```
UE_API UPCGSpatialData * UPCGProjectionData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564596)

<a id="sym-574170"></a>

## UPCGProjectionData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 47 · prototype

```
UE_API const UPCGPointData * UPCGProjectionData::CreatePointData(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564586)

Комментарий исходника

```
~Begin UPCGSpatialDataWithPointCache interface
```

<a id="sym-574171"></a>

## UPCGProjectionData::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 48 · prototype

```
UE_API const UPCGPointArrayData * UPCGProjectionData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564587)

<a id="sym-574172"></a>

## UPCGProjectionData::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 52 · prototype

```
UE_API const UPCGBasePointData * UPCGProjectionData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564588)

<a id="sym-574173"></a>

## UPCGProjectionData::CopyBaseProjectionClass

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 54 · prototype

```
UE_API void UPCGProjectionData::CopyBaseProjectionClass(UPCGProjectionData * NewProjectionData) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564595)

<a id="sym-574174"></a>

## UPCGProjectionData::ProjectBounds

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 56 · prototype

```
UE_API FBox UPCGProjectionData::ProjectBounds(const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564582)

<a id="sym-574175"></a>

## UPCGProjectionData::ApplyProjectionResult

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 59 · prototype

```
UE_API void UPCGProjectionData::ApplyProjectionResult(const FPCGPoint & InTargetPoint,FPCGPoint & InOutProjected) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564593)

Комментарий исходника

```
Applies data from target point to projected point, conditionally according to the projection params.
```

<a id="sym-574176"></a>

## UPCGProjectionData::GetIncludeExcludeAttributeNames

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 61 · prototype

```
UE_API void UPCGProjectionData::GetIncludeExcludeAttributeNames(TSet<FName> & OutAttributeNames) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564594)

<a id="sym-574177"></a>

## UPCGProjectionData::SetupTargetMetadata

Plugins/PCG/Source/PCG/Public/Data/PCGProjectionData.h, строка 63 · prototype

```
UE_API void UPCGProjectionData::SetupTargetMetadata(UPCGMetadata * MetadataToInitialize) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564597)

<a id="sym-574178"></a>

## UPCGRenderTargetData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGRenderTargetData.h, строка 31 · prototype

```
UPCGRenderTargetData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoRenderTarget2D)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-574179"></a>

## UPCGRenderTargetData::AddToCrc

Plugins/PCG/Source/PCG/Public/Data/PCGRenderTargetData.h, строка 32 · prototype

```
void UPCGRenderTargetData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564606)

<a id="sym-574180"></a>

## UPCGRenderTargetData::IsCacheable

Plugins/PCG/Source/PCG/Public/Data/PCGRenderTargetData.h, строка 33 · function

```
bool UPCGRenderTargetData::IsCacheable() const
```

AST · строки 33–33

```
33 Возвращает Super::IsCacheable() && !bOwnsRenderTarget
```

<a id="sym-574181"></a>

## UPCGRenderTargetData::ReleaseTransientResources

Plugins/PCG/Source/PCG/Public/Data/PCGRenderTargetData.h, строка 34 · prototype

```
void UPCGRenderTargetData::ReleaseTransientResources(const TCHAR * InReason=nullptr)
```

[Разбор связанной реализации](symbols-0565.md#sym-564605)

<a id="sym-574182"></a>

## UPCGRenderTargetData::GetTexture

Plugins/PCG/Source/PCG/Public/Data/PCGRenderTargetData.h, строка 38 · prototype

```
UTexture * UPCGRenderTargetData::GetTexture() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564607)

Комментарий исходника

```
~Begin UPCGTexture2DSingleBaseData interface
```

<a id="sym-574183"></a>

## UPCGRenderTargetData::GetTextureRHI

Plugins/PCG/Source/PCG/Public/Data/PCGRenderTargetData.h, строка 39 · prototype

```
FTextureRHIRef UPCGRenderTargetData::GetTextureRHI() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564608)

<a id="sym-574184"></a>

## UPCGRenderTargetData::GetTextureResourceType

Plugins/PCG/Source/PCG/Public/Data/PCGRenderTargetData.h, строка 40 · function

```
EPCGTextureResourceType UPCGRenderTargetData::GetTextureResourceType() const
```

AST · строки 40–40

```
40 Возвращает EPCGTextureResourceType::TextureObject
```

<a id="sym-574185"></a>

## UPCGRenderTargetData::RequestCPUReadback

Plugins/PCG/Source/PCG/Public/Data/PCGRenderTargetData.h, строка 41 · prototype

```
bool UPCGRenderTargetData::RequestCPUReadback()
```

[Разбор связанной реализации](symbols-0565.md#sym-564604)

<a id="sym-574186"></a>

## UPCGRenderTargetData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGRenderTargetData.h, строка 46 · prototype

```
UPCGSpatialData * UPCGRenderTargetData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564609)

<a id="sym-574187"></a>

## UPCGRenderTargetData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGRenderTargetData.h, строка 50 · prototype

```
void UPCGRenderTargetData::Initialize(UTextureRenderTarget2D * InRenderTarget,const FTransform & InTransform,bool bInTakeOwnershipOfRenderTarget=false)
```

[Разбор связанной реализации](symbols-0565.md#sym-564600)

<a id="sym-574188"></a>

## UPCGRenderTargetData::K2_Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGRenderTargetData.h, строка 53 · prototype

```
void UPCGRenderTargetData::K2_Initialize(UTextureRenderTarget2D * InRenderTarget,const FTransform & InTransform,bool bInReadbackToCPU,bool bInTakeOwnershipOfRenderTarget=false)
```

[Разбор связанной реализации](symbols-0565.md#sym-564601)

<a id="sym-574189"></a>

## UPCGRenderTargetData::InitializeInternal

Plugins/PCG/Source/PCG/Public/Data/PCGRenderTargetData.h, строка 62 · prototype

```
void UPCGRenderTargetData::InitializeInternal(UTextureRenderTarget2D * InRenderTarget,const FTransform & InTransform,bool bInReadbackToCPU,bool bInTakeOwnershipOfRenderTarget)
```

[Разбор связанной реализации](symbols-0565.md#sym-564602)

<a id="sym-574190"></a>

## UPCGRenderTargetData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGRenderTargetData.h, строка 68 · prototype

```
void UPCGRenderTargetData::Initialize(UTextureRenderTarget2D * InRenderTarget,const FTransform & InTransform,bool bInSkipReadbackToCPU,bool bInTakeOwnershipOfRenderTarget)
```

[Разбор связанной реализации](symbols-0565.md#sym-564603)

<a id="sym-574191"></a>

## FPCGDataTypeInfoResource::PCG_DECLARE_LEGACY_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGResourceData.h, строка 18 · function

```
FPCGDataTypeInfoResource::PCG_DECLARE_LEGACY_TYPE_INFO(EPCGDataType::Resource)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 18–21

```
21 Возвращает true
```

<a id="sym-574192"></a>

## UPCGResourceData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGResourceData.h, строка 33 · prototype

```
UPCGResourceData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoResource)
```

Явное объявление · строки 33–33

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-574193"></a>

## UPCGResourceData::RequestResourceLoad

Plugins/PCG/Source/PCG/Public/Data/PCGResourceData.h, строка 38 · prototype

```
UE_API TSharedPtr<FStreamableHandle> UPCGResourceData::RequestResourceLoad(bool bAsynchronous=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-574194"></a>

## FPCGInitializeFromDataParams::FPCGInitializeFromDataParams

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 38 · prototype

```
UE_API FPCGInitializeFromDataParams::FPCGInitializeFromDataParams()
```

[Разбор связанной реализации](symbols-0565.md#sym-564611)

<a id="sym-574195"></a>

## FPCGInitializeFromDataParams::FPCGInitializeFromDataParams

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 40 · prototype

```
UE_API FPCGInitializeFromDataParams::FPCGInitializeFromDataParams(const UPCGSpatialData * InSource)
```

[Разбор связанной реализации](symbols-0565.md#sym-564612)

<a id="sym-574196"></a>

## FPCGDataTypeInfoSpatial::PCG_DECLARE_LEGACY_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 70 · prototype

```
FPCGDataTypeInfoSpatial::PCG_DECLARE_LEGACY_TYPE_INFO(EPCGDataType::Spatial)
```

[Одноимённые определения макроса](macros.md#macro-1634)

<a id="sym-574197"></a>

## FPCGDataTypeInfoConcrete::PCG_DECLARE_LEGACY_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 81 · prototype

```
FPCGDataTypeInfoConcrete::PCG_DECLARE_LEGACY_TYPE_INFO(EPCGDataType::Concrete)
```

[Одноимённые определения макроса](macros.md#macro-1634)

<a id="sym-574198"></a>

## FPCGDataTypeInfoComposite::PCG_DECLARE_LEGACY_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 91 · function

```
FPCGDataTypeInfoComposite::PCG_DECLARE_LEGACY_TYPE_INFO(EPCGDataType::Composite)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 91–94

```
94 Возвращает true
```

<a id="sym-574199"></a>

## UPCGSpatialData::UPCGSpatialData

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 113 · prototype

```
UE_API UPCGSpatialData::UPCGSpatialData(const FObjectInitializer & ObjectInitializer)
```

Реализация для этой записи пока не установлена.

<a id="sym-574200"></a>

## UPCGSpatialData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 116 · prototype

```
UPCGSpatialData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoSpatial)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-574201"></a>

## UPCGSpatialData::HasCachedLastSelector

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 120 · prototype

```
UE_API bool UPCGSpatialData::HasCachedLastSelector() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564650)

<a id="sym-574202"></a>

## UPCGSpatialData::GetCachedLastSelector

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 121 · prototype

```
UE_API FPCGAttributePropertyInputSelector UPCGSpatialData::GetCachedLastSelector() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564651)

<a id="sym-574203"></a>

## UPCGSpatialData::SetLastSelector

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 122 · prototype

```
UE_API void UPCGSpatialData::SetLastSelector(const FPCGAttributePropertySelector & InSelector)
```

[Разбор связанной реализации](symbols-0565.md#sym-564652)

<a id="sym-574204"></a>

## UPCGSpatialData::DuplicateData

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 132 · prototype

```
UE_API UPCGSpatialData * UPCGSpatialData::DuplicateData(FPCGContext * Context,bool bInitializeMetadata=true) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564648)

Комментарий исходника

```
Virtual call to allocate a new spacial data object, duplicate this spatial data into
  and parent the new metadata with this class metadata (if asked).
  Should be way cheaper than DuplicateObject, since we avoid duplicating metadata.
  It will not deep copy references.
  Some data are marked mutable and therefore are not threadsafe to copy, so they are not copied.
  They are mainly cached values (and octree for points).
  TODO: If we want to also copy those values (can be an optimization), we need to guard the copy.
```

<a id="sym-574205"></a>

## UPCGSpatialData::GetDimension

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 137 · prototype

```
int UPCGSpatialData::GetDimension() const
```

Явное объявление · строки 137–137

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-574206"></a>

## UPCGSpatialData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 141 · prototype

```
FBox UPCGSpatialData::GetBounds() const
```

Явное объявление · строки 141–141

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-574207"></a>

## UPCGSpatialData::IsBounded

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 144 · function

```
bool UPCGSpatialData::IsBounded() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 144–144

```
144 Возвращает true
```

<a id="sym-574208"></a>

## UPCGSpatialData::GetStrictBounds

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 148 · function

```
FBox UPCGSpatialData::GetStrictBounds() const
```

Возвращает результат FBox с аргументами EForceInit::ForceInit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает FBox(EForceInit::ForceInit)
```

<a id="sym-574209"></a>

## UPCGSpatialData::GetNormal

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 152 · function

```
FVector UPCGSpatialData::GetNormal() const
```

Возвращает результат FVector::UnitZ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает FVector::UnitZ()
```

<a id="sym-574210"></a>

## UPCGSpatialData::GetDensityAtPosition

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 156 · prototype

```
UE_API float UPCGSpatialData::GetDensityAtPosition(const FVector & InPosition) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564627)

Комментарий исходника

```
Computes the density at a given location
```

<a id="sym-574211"></a>

## UPCGSpatialData::ToPointData

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 160 · function

```
const UPCGPointData * UPCGSpatialData::ToPointData() const
```

Возвращает результат ToPointData с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает ToPointData(nullptr)
```

<a id="sym-574212"></a>

## UPCGSpatialData::ToPointDataWithContext

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 164 · function

```
const UPCGPointData * UPCGSpatialData::ToPointDataWithContext(FPCGContext & Context) const
```

Возвращает результат ToPointData с аргументами &Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает ToPointData(&Context)
```

<a id="sym-574213"></a>

## UPCGSpatialData::ToBasePointDataWithContext

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 167 · prototype

```
const UPCGBasePointData * UPCGSpatialData::ToBasePointDataWithContext(const FPCGBlueprintContextHandle & ContextHandle) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564617)

<a id="sym-574214"></a>

## UPCGSpatialData::ToPointData

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 169 · prototype

```
const UPCGPointData * UPCGSpatialData::ToPointData(FPCGContext * Context,const FBox & InBounds=FBox (EForceInit::ForceInit)) const
```

Явное объявление · строки 169–169

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-574215"></a>

## UPCGSpatialData::ToPointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 171 · prototype

```
UE_API const UPCGPointArrayData * UPCGSpatialData::ToPointArrayData(FPCGContext * Context,const FBox & InBounds=FBox (EForceInit::ForceInit)) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564618)

<a id="sym-574216"></a>

## UPCGSpatialData::ToBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 173 · prototype

```
UE_API const UPCGBasePointData * UPCGSpatialData::ToBasePointData(FPCGContext * Context,const FBox & InBounds=FBox (EForceInit::ForceInit)) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564616)

<a id="sym-574217"></a>

## UPCGSpatialData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 176 · prototype

```
bool UPCGSpatialData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

Явное объявление · строки 176–176

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-574218"></a>

## UPCGSpatialData::SamplePoints

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 182 · prototype

```
UE_API void UPCGSpatialData::SamplePoints(const TArrayView<const TPair<FTransform,FBox>> & Samples,const TArrayView<FPCGPoint> & OutPoints,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564630)

Комментарий исходника

```
Performs multiple samples at the same time.
Contrary to the single SamplePoint call, this is expected to set the density to 0 for points that were not overlapping - but the other properties can be anything.
The OutPoints arrays is expected pre-allocated to the size of the Samples.
```

<a id="sym-574219"></a>

## UPCGSpatialData::K2_SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 186 · prototype

```
UE_API bool UPCGSpatialData::K2_SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564628)

Комментарий исходника

```
Sample rotation, scale and other attributes from this data at the query position. Returns true if Transform location and Bounds overlaps this data.
```

<a id="sym-574220"></a>

## UPCGSpatialData::ProjectPoint

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 189 · prototype

```
UE_API bool UPCGSpatialData::ProjectPoint(const FTransform & InTransform,const FBox & InBounds,const FPCGProjectionParams & InParams,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564631)

Комментарий исходника

```
Project the query point onto this data, and sample point and metadata information at the projected position. Returns true if successful.
```

<a id="sym-574221"></a>

## UPCGSpatialData::ProjectPoints

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 195 · prototype

```
UE_API void UPCGSpatialData::ProjectPoints(const TArrayView<const TPair<FTransform,FBox>> & Samples,const FPCGProjectionParams & InParams,const TArrayView<FPCGPoint> & OutPoints,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564632)

Комментарий исходника

```
Performs multiple projections of samples at the same time.
Contrary to the single ProjectPoint call, this is expected to set the density to 0 for points that were not overlapping - but the other properties can be anything.
The OutPoints arrays is expected pre-allocated to the size of the Samples.
```

<a id="sym-574222"></a>

## UPCGSpatialData::K2_ProjectPoint

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 198 · prototype

```
UE_API bool UPCGSpatialData::K2_ProjectPoint(const FTransform & InTransform,const FBox & InBounds,const FPCGProjectionParams & InParams,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564629)

<a id="sym-574223"></a>

## UPCGSpatialData::HasNonTrivialTransform

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 202 · function

```
bool UPCGSpatialData::HasNonTrivialTransform() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 202–202

```
202 Возвращает false
```

<a id="sym-574224"></a>

## UPCGSpatialData::K2_IntersectWith

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 206 · prototype

```
UE_API UPCGIntersectionData * UPCGSpatialData::K2_IntersectWith(const UPCGSpatialData * InOther) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564633)

Комментарий исходника

```
Returns a specialized data to intersect with another data
```

<a id="sym-574225"></a>

## UPCGSpatialData::IntersectWith

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 209 · function

```
UPCGIntersectionData * UPCGSpatialData::IntersectWith(const UPCGSpatialData * InOther) const
```

Возвращает результат IntersectWith с аргументами nullptr, InOther. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–209

```
209 Возвращает IntersectWith(nullptr, InOther)
```

<a id="sym-574226"></a>

## UPCGSpatialData::IntersectWith

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 211 · prototype

```
UE_API UPCGIntersectionData * UPCGSpatialData::IntersectWith(FPCGContext * InContext,const UPCGSpatialData * InOther) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564634)

<a id="sym-574227"></a>

## UPCGSpatialData::K2_ProjectOn

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 215 · prototype

```
UE_API UPCGSpatialData * UPCGSpatialData::K2_ProjectOn(const UPCGSpatialData * InOther,const FPCGProjectionParams & InParams=FPCGProjectionParams ()) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564635)

Комментарий исходника

```
Returns a specialized data to project this on another data of equal or higher dimension. Returns copy of this data if projection fails.
```

<a id="sym-574228"></a>

## UPCGSpatialData::ProjectOn

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 218 · function

```
UPCGSpatialData * UPCGSpatialData::ProjectOn(const UPCGSpatialData * InOther,const FPCGProjectionParams & InParams=FPCGProjectionParams ()) const
```

Возвращает результат ProjectOn с аргументами nullptr, InOther, InParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает ProjectOn(nullptr, InOther, InParams)
```

<a id="sym-574229"></a>

## UPCGSpatialData::ProjectOn

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 220 · prototype

```
UE_API UPCGSpatialData * UPCGSpatialData::ProjectOn(FPCGContext * InContext,const UPCGSpatialData * InOther,const FPCGProjectionParams & InParams=FPCGProjectionParams ()) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564636)

<a id="sym-574230"></a>

## UPCGSpatialData::K2_UnionWith

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 224 · prototype

```
UE_API UPCGUnionData * UPCGSpatialData::K2_UnionWith(const UPCGSpatialData * InOther) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564637)

Комментарий исходника

```
Returns a specialized data to union this with another data
```

<a id="sym-574231"></a>

## UPCGSpatialData::UnionWith

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 227 · function

```
UPCGUnionData * UPCGSpatialData::UnionWith(const UPCGSpatialData * InOther) const
```

Возвращает результат UnionWith с аргументами nullptr, InOther. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает UnionWith(nullptr, InOther)
```

<a id="sym-574232"></a>

## UPCGSpatialData::UnionWith

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 229 · prototype

```
UE_API UPCGUnionData * UPCGSpatialData::UnionWith(FPCGContext * InContext,const UPCGSpatialData * InOther) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564638)

<a id="sym-574233"></a>

## UPCGSpatialData::K2_Subtract

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 232 · prototype

```
UE_API UPCGDifferenceData * UPCGSpatialData::K2_Subtract(const UPCGSpatialData * InOther) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564639)

<a id="sym-574234"></a>

## UPCGSpatialData::Subtract

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 235 · function

```
UPCGDifferenceData * UPCGSpatialData::Subtract(const UPCGSpatialData * InOther) const
```

Возвращает результат Subtract с аргументами nullptr, InOther. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает Subtract(nullptr, InOther)
```

<a id="sym-574235"></a>

## UPCGSpatialData::Subtract

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 237 · prototype

```
UE_API UPCGDifferenceData * UPCGSpatialData::Subtract(FPCGContext * InContext,const UPCGSpatialData * InOther) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564640)

<a id="sym-574236"></a>

## UPCGSpatialData::CreateEmptyMetadata

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 240 · prototype

```
UE_API UPCGMetadata * UPCGSpatialData::CreateEmptyMetadata()
```

[Разбор связанной реализации](symbols-0565.md#sym-564641)

<a id="sym-574237"></a>

## UPCGSpatialData::InitializeFromData

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 244 · prototype

```
UE_API void UPCGSpatialData::InitializeFromData(const UPCGSpatialData * InSource,const UPCGMetadata * InMetadataParentOverride=nullptr,bool bInheritMetadata=true,bool bInheritAttributes=true)
```

[Разбор связанной реализации](symbols-0565.md#sym-564646)

Комментарий исходника

```
Prefer using InitializeFromDataWithParams instead. Note that InMetadataParentOverride is deprecated on the code side, and should not be used anymore.
```

<a id="sym-574238"></a>

## UPCGSpatialData::InitializeFromDataWithParams

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 247 · prototype

```
UE_API void UPCGSpatialData::InitializeFromDataWithParams(const FPCGInitializeFromDataParams & InParams)
```

[Разбор связанной реализации](symbols-0565.md#sym-564647)

<a id="sym-574239"></a>

## UPCGSpatialData::RequiresCollapseToSample

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 250 · function

```
bool UPCGSpatialData::RequiresCollapseToSample() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 250–250

```
250 Возвращает false
```

<a id="sym-574240"></a>

## UPCGSpatialData::FindFirstConcreteShapeFromNetwork

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 253 · function

```
const UPCGSpatialData * UPCGSpatialData::FindFirstConcreteShapeFromNetwork() const
```

AST · строки 253–253

```
253 Возвращает !!(GetDataType() & EPCGDataType::Concrete) ? this : nullptr
```

<a id="sym-574241"></a>

## UPCGSpatialData::SupportsSpatialDataInheritance

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 256 · function

```
bool UPCGSpatialData::SupportsSpatialDataInheritance() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 256–256

```
256 Возвращает false
```

<a id="sym-574242"></a>

## UPCGSpatialData::HasSpatialDataParent

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 259 · function

```
bool UPCGSpatialData::HasSpatialDataParent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 259–259

```
259 Возвращает false
```

<a id="sym-574243"></a>

## UPCGSpatialData::PrepareForSpatialQuery

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 262 · function

```
TArray<FPCGTaskId> UPCGSpatialData::PrepareForSpatialQuery(FPCGContext * InContext,const FBox & InBounds) const
```

AST · строки 262–262

```
262 Возвращает {}
```

<a id="sym-574244"></a>

## UPCGSpatialData::InitializeTargetMetadata

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 276 · prototype

```
UE_API void UPCGSpatialData::InitializeTargetMetadata(const FPCGInitializeFromDataParams & InParams,UPCGMetadata * MetadataToInitialize) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564644)

Комментарий исходника

```
Initialize another metadata from this data. By default, it will just initialize/add attributes to the metadata to initialize.
But it can also be overridden if there is specific logic when there is a cross domain boundary (like Surface -> Points).
If MetadataToInitialize is not yet initialized, will initialize it. If it is already initialized, will add the attributes.
```

<a id="sym-574245"></a>

## UPCGSpatialData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 280 · function

```
UPCGSpatialData * UPCGSpatialData::CopyInternal() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 280–280

```
280 Возвращает nullptr
```

<a id="sym-574246"></a>

## UPCGSpatialData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 282 · prototype

```
UPCGSpatialData * UPCGSpatialData::CopyInternal(FPCGContext * Context) const
```

Явное объявление · строки 282–282

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-574247"></a>

## UPCGSpatialData::InitializeSpatialDataInternal

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 283 · prototype

```
UE_API void UPCGSpatialData::InitializeSpatialDataInternal(const FPCGInitializeFromDataParams & InParams)
```

[Разбор связанной реализации](symbols-0565.md#sym-564645)

<a id="sym-574248"></a>

## UPCGSpatialData::InitializeMetadata

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 284 · prototype

```
UE_API void UPCGSpatialData::InitializeMetadata(const FPCGInitializeFromDataParams & InParams)
```

[Разбор связанной реализации](symbols-0565.md#sym-564642)

<a id="sym-574249"></a>

## UPCGSpatialData::InitializeMetadataInternal

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 285 · prototype

```
UE_API void UPCGSpatialData::InitializeMetadataInternal(const FPCGInitializeFromDataParams & InParams)
```

[Разбор связанной реализации](symbols-0565.md#sym-564643)

<a id="sym-574250"></a>

## FPCGPointDataCache::ToBasePointDataInternal

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 301 · prototype

```
const UPCGBasePointData * FPCGPointDataCache::ToBasePointDataInternal(FPCGContext * Context,const FBox & InBounds,bool bSupportsBoundedPointData,PCG::FLock & CacheLock,TFunctionRef<const UPCGBasePointData * (FPCGContext *,const FBox &)> CreatePointDataFunc)
```

[Разбор связанной реализации](symbols-0565.md#sym-564621)

<a id="sym-574251"></a>

## FPCGPointDataCache::GetResourceSizeEx

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 302 · prototype

```
void FPCGPointDataCache::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0565.md#sym-564619)

<a id="sym-574252"></a>

## UPCGSpatialDataWithPointCache::GetResourceSizeEx

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 321 · prototype

```
UE_API void UPCGSpatialDataWithPointCache::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0565.md#sym-564620)

Комментарий исходника

```
~Begin UObject Interface
```

<a id="sym-574253"></a>

## UPCGSpatialDataWithPointCache::ToPointData

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 325 · prototype

```
UE_API const UPCGPointData * UPCGSpatialDataWithPointCache::ToPointData(FPCGContext * Context,const FBox & InBounds=FBox (EForceInit::ForceInit)) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564622)

Комментарий исходника

```
~UPCGSpatialData implementation
```

<a id="sym-574254"></a>

## UPCGSpatialDataWithPointCache::ToPointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 326 · prototype

```
UE_API const UPCGPointArrayData * UPCGSpatialDataWithPointCache::ToPointArrayData(FPCGContext * Context,const FBox & InBounds=FBox (EForceInit::ForceInit)) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564624)

<a id="sym-574255"></a>

## UPCGSpatialDataWithPointCache::SupportsBoundedPointData

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 330 · function

```
bool UPCGSpatialDataWithPointCache::SupportsBoundedPointData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 330–330

```
330 Возвращает false
```

<a id="sym-574256"></a>

## UPCGSpatialDataWithPointCache::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 331 · prototype

```
const UPCGPointData * UPCGSpatialDataWithPointCache::CreatePointData(FPCGContext * Context) const
```

Явное объявление · строки 331–331

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-574257"></a>

## UPCGSpatialDataWithPointCache::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 332 · function

```
const UPCGPointData * UPCGSpatialDataWithPointCache::CreatePointData(FPCGContext * Context,const FBox & InBounds) const
```

Возвращает результат CreatePointData с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–332

```
332 Возвращает CreatePointData(Context)
```

<a id="sym-574258"></a>

## UPCGSpatialDataWithPointCache::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialData.h, строка 333 · prototype

```
UE_API const UPCGPointArrayData * UPCGSpatialDataWithPointCache::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564626)

<a id="sym-574259"></a>

## FPCGSpatialDataProcessing::SampleBasedRangeProcessing

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialDataTpl.h, строка 16 · function

```
void FPCGSpatialDataProcessing::SampleBasedRangeProcessing(FPCGAsyncState * AsyncState,ProcessRangeFunc && InProcessRange,const TArray<FPCGPoint> & SourcePoints,TArray<FPCGPoint> & OutPoints)
```

AST с фрагментами · строки 16–66

```
18 Объявляет — const int NumIterations = SourcePoints.Num();
20 Объявляет — auto Initialize = [&OutPoints, NumIterations]() { OutPoints.SetNumUninitialized(NumIterations); };
25 Объявляет — auto ProcessRange = [RangeFunc = MoveTemp(InProcessRange), &SourcePoints, &OutPoints](int32 StartReadIndex, int32 StartWriteIndex, int32 Count) -> int32 { ensure(Count >= 0 && Count <= ChunkSize); TArrayView<const FPCGPoint> IterationPoints(SourcePoints.GetData() + StartReadIndex, Count); TArray<TPair<FTransform, FBox>, TInlineAllocator<ChunkSize>> Samples; TArray<FPCGPoint, TInlineAllocator<ChunkSize>> RangeOutputPoints; { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSpatialDataProcessing::SamplePoints::PrepareSamples) Algo::Transform(IterationPoints, Samples, [](const FPCGPoint& Point) { return TPair<FTransform, FBox>(Point.Transform, Point.GetLocalBounds()); }); } { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSpatialDataProcessing::SamplePoints::RangeFunc) RangeFunc(Samples, IterationPoints, RangeOutputPoints); } { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSpatialDataProcessing::SamplePoints::RangeCopyResults) // Copy back the points FMemory::Memcpy((void*)(OutPoints.GetData() + StartWriteIndex), (void*)(RangeOutputPoints.GetData()), sizeof(FPCGPoint) * RangeOutputPoints.Num()); } return RangeOutputPoints.Num(); };
52 Объявляет — auto MoveDataRange = [&OutPoints](int32 ReadIndex, int32 WriteIndex, int32 Count) { // Implementation note: if the array is to be moved to a range partially overlapping itself, it's important not to use Memcpy here FMemory::Memmove((void*)(OutPoints.GetData() + WriteIndex), (void*)(OutPoints.GetData() + ReadIndex), sizeof(FPCGPoint) * Count); };
58 Объявляет — auto Finished = [&OutPoints](int32 Count) { // Shrinking can have a big impact on the performance, but without it, we can also hold a big chunk of wasted memory. // Might revisit later if the performance impact is too big. OutPoints.SetNum(Count); };
65 Вызывает ensure(FPCGAsync::AsyncProcessingRangeEx(AsyncState, NumIterations, Initialize, ProcessRange, MoveDataRange, Finished, /*bEnableTimeSlicing=*/false, ChunkSize, /*bAllowChunkSizeOverride=*/false))
```

<a id="sym-574260"></a>

## FPCGSpatialDataProcessing::SampleBasedRangeProcessing::__anon90ef48070102

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialDataTpl.h, строка 21 · function

```
FPCGSpatialDataProcessing::SampleBasedRangeProcessing::__anon90ef48070102()
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — [&OutPoints, NumIterations]
22 Вызывает OutPoints.SetNumUninitialized(NumIterations)
```

<a id="sym-574261"></a>

## FPCGSpatialDataProcessing::SampleBasedRangeProcessing::__anon90ef48070202

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialDataTpl.h, строка 26 · function

```
int32 FPCGSpatialDataProcessing::SampleBasedRangeProcessing::__anon90ef48070202(int32 StartReadIndex, int32 StartWriteIndex, int32 Count)
```

Лямбда AST с фрагментами · строки 26–50

```
25 Захват лямбды — [RangeFunc = MoveTemp(InProcessRange), &SourcePoints, &OutPoints]
27 Вызывает ensure(Count >= 0 && Count <= ChunkSize)
29 Объявляет — TArrayView<const FPCGPoint> IterationPoints(SourcePoints.GetData() + StartReadIndex, Count);
30 Объявляет — TArray<TPair<FTransform, FBox>, TInlineAllocator<ChunkSize>> Samples;
31 Объявляет — TArray<FPCGPoint, TInlineAllocator<ChunkSize>> RangeOutputPoints;
34 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSpatialDataProcessing::SamplePoints::PrepareSamples)
35 Вызывает Algo::Transform(IterationPoints, Samples, [](const FPCGPoint& Point) { return TPair<FTransform, FBox>(Point.Transform, Point.GetLocalBounds()); })
39 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSpatialDataProcessing::SamplePoints::RangeFunc)
40 Вызывает RangeFunc(Samples, IterationPoints, RangeOutputPoints)
44 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSpatialDataProcessing::SamplePoints::RangeCopyResults)
46 Вызывает FMemory::Memcpy((void*)(OutPoints.GetData() + StartWriteIndex), (void*)(RangeOutputPoints.GetData()), sizeof(FPCGPoint) * RangeOutputPoints.Num())
49 Возвращает RangeOutputPoints.Num()
```

<a id="sym-574262"></a>

## FPCGSpatialDataProcessing::SampleBasedRangeProcessing::__anon90ef48070202::__anon90ef48070302

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialDataTpl.h, строка 35 · function

```
FPCGSpatialDataProcessing::SampleBasedRangeProcessing::__anon90ef48070202::__anon90ef48070302(const FPCGPoint& Point)
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — []
35 Возвращает TPair<FTransform, FBox>(Point.Transform, Point.GetLocalBounds())
```

<a id="sym-574263"></a>

## FPCGSpatialDataProcessing::SampleBasedRangeProcessing::__anon90ef48070402

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialDataTpl.h, строка 53 · function

```
FPCGSpatialDataProcessing::SampleBasedRangeProcessing::__anon90ef48070402(int32 ReadIndex, int32 WriteIndex, int32 Count)
```

Лямбда AST · строки 53–56

```
52 Захват лямбды — [&OutPoints]
55 Вызывает FMemory::Memmove((void*)(OutPoints.GetData() + WriteIndex), (void*)(OutPoints.GetData() + ReadIndex), sizeof(FPCGPoint) * Count)
```

<a id="sym-574264"></a>

## FPCGSpatialDataProcessing::SampleBasedRangeProcessing::__anon90ef48070502

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialDataTpl.h, строка 59 · function

```
FPCGSpatialDataProcessing::SampleBasedRangeProcessing::__anon90ef48070502(int32 Count)
```

Лямбда AST · строки 59–63

```
58 Захват лямбды — [&OutPoints]
62 Вызывает OutPoints.SetNum(Count)
```

<a id="sym-574265"></a>

## FPCGSpatialDataProcessing::SampleBasedRangeProcessing

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialDataTpl.h, строка 69 · function

```
void FPCGSpatialDataProcessing::SampleBasedRangeProcessing(FPCGAsyncState * AsyncState,ProcessRangeFunc && InProcessRange,const UPCGBasePointData * SourceData,UPCGBasePointData * TargetData,EPCGPointNativeProperties PropertiesToAllocate)
```

AST с фрагментами · строки 69–117

```
71 Объявляет — const int NumIterations = SourceData->GetNumPoints();
73 Объявляет — auto Initialize = [TargetData, SourceData, NumIterations, PropertiesToAllocate]() { TargetData->SetNumPoints(NumIterations, /*bInitializeValues=*/false); TargetData->AllocateProperties(PropertiesToAllocate); TargetData->CopyUnallocatedPropertiesFrom(SourceData); };
80 Объявляет — auto ProcessRange = [RangeFunc = MoveTemp(InProcessRange), SourceData, TargetData](int32 StartReadIndex, int32 StartWriteIndex, int32 Count) -> int32 { ensure(Count >= 0 && Count <= ChunkSize); TArray<TPair<FTransform, FBox>, TInlineAllocator<ChunkSize>> Samples; { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSpatialDataProcessing::SamplePoints::PrepareSamples) const TConstPCGValueRange<FTransform> SourceTransformRange = SourceData->GetConstTransformValueRange(); const TConstPCGValueRange<FVector> SourceBoundsMinRange = SourceData->GetConstBoundsMinValueRange(); const TConstPCGValueRange<FVector> SourceBoundsMaxRange = SourceData->GetConstBoundsMaxValueRange(); Samples.Reserve(Count); for (int32 Index = 0; Index < Count; ++Index) { const int32 ReadIndex = StartReadIndex + Index; Samples.Add(TPair<FTransform, FBox>(SourceTransformRange[ReadIndex], PCGPointHelpers::GetLocalBounds(SourceBoundsMinRange[ReadIndex], SourceBoundsMaxRange[ReadIndex]))); } } { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSpatialDataProcessing::SamplePoints::RangeFunc) return RangeFunc(Samples, SourceData, StartReadIndex, TargetData, StartWriteIndex); } };
106 Объявляет — auto MoveDataRange = [TargetData](int32 ReadIndex, int32 WriteIndex, int32 Count) { TargetData->MoveRange(ReadIndex, WriteIndex, Count); };
111 Объявляет — auto Finished = [TargetData](int32 Count) { TargetData->SetNumPoints(Count); };
116 Вызывает ensure(FPCGAsync::AsyncProcessingRangeEx(AsyncState, NumIterations, Initialize, ProcessRange, MoveDataRange, Finished, /*bEnableTimeSlicing=*/false, ChunkSize, /*bAllowChunkSizeOverride=*/false))
```

<a id="sym-574266"></a>

## FPCGSpatialDataProcessing::SampleBasedRangeProcessing::__anon90ef48070602

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialDataTpl.h, строка 74 · function

```
FPCGSpatialDataProcessing::SampleBasedRangeProcessing::__anon90ef48070602()
```

Лямбда AST · строки 74–78

```
73 Захват лямбды — [TargetData, SourceData, NumIterations, PropertiesToAllocate]
75 Вызывает TargetData->SetNumPoints(NumIterations, /*bInitializeValues=*/false)
76 Вызывает TargetData->AllocateProperties(PropertiesToAllocate)
77 Вызывает TargetData->CopyUnallocatedPropertiesFrom(SourceData)
```

<a id="sym-574267"></a>

## FPCGSpatialDataProcessing::SampleBasedRangeProcessing::__anon90ef48070702

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialDataTpl.h, строка 81 · function

```
int32 FPCGSpatialDataProcessing::SampleBasedRangeProcessing::__anon90ef48070702(int32 StartReadIndex, int32 StartWriteIndex, int32 Count)
```

Лямбда AST с фрагментами · строки 81–104

```
80 Захват лямбды — [RangeFunc = MoveTemp(InProcessRange), SourceData, TargetData]
82 Вызывает ensure(Count >= 0 && Count <= ChunkSize)
84 Объявляет — TArray<TPair<FTransform, FBox>, TInlineAllocator<ChunkSize>> Samples;
87 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSpatialDataProcessing::SamplePoints::PrepareSamples) const
88 Объявляет — TConstPCGValueRange<FTransform> SourceTransformRange = SourceData->GetConstTransformValueRange();
89 Объявляет — const TConstPCGValueRange<FVector> SourceBoundsMinRange = SourceData->GetConstBoundsMinValueRange();
90 Объявляет — const TConstPCGValueRange<FVector> SourceBoundsMaxRange = SourceData->GetConstBoundsMaxValueRange();
92 Вызывает Samples.Reserve(Count)
93 Цикл — for (int32 Index = 0; Index < Count; ++Index)
95   Объявляет — const int32 ReadIndex = StartReadIndex + Index;
96   Вызывает Samples.Add(TPair<FTransform, FBox>(SourceTransformRange[ReadIndex], PCGPointHelpers::GetLocalBounds(SourceBoundsMinRange[ReadIndex], SourceBoundsMaxRange[ReadIndex])))
101 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSpatialDataProcessing::SamplePoints::RangeFunc)
102 Возвращает RangeFunc(Samples, SourceData, StartReadIndex, TargetData, StartWriteIndex)
```

<a id="sym-574268"></a>

## FPCGSpatialDataProcessing::SampleBasedRangeProcessing::__anon90ef48070802

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialDataTpl.h, строка 107 · function

```
FPCGSpatialDataProcessing::SampleBasedRangeProcessing::__anon90ef48070802(int32 ReadIndex, int32 WriteIndex, int32 Count)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [TargetData]
108 Вызывает TargetData->MoveRange(ReadIndex, WriteIndex, Count)
```

<a id="sym-574269"></a>

## FPCGSpatialDataProcessing::SampleBasedRangeProcessing::__anon90ef48070902

Plugins/PCG/Source/PCG/Public/Data/PCGSpatialDataTpl.h, строка 112 · function

```
FPCGSpatialDataProcessing::SampleBasedRangeProcessing::__anon90ef48070902(int32 Count)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [TargetData]
113 Вызывает TargetData->SetNumPoints(Count)
```

<a id="sym-574270"></a>

## FPCGDataTypeInfoSpline::PCG_DECLARE_LEGACY_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 30 · prototype

```
FPCGDataTypeInfoSpline::PCG_DECLARE_LEGACY_TYPE_INFO(EPCGDataType::Spline)
```

[Одноимённые определения макроса](macros.md#macro-1634)

<a id="sym-574271"></a>

## UPCGSplineData::UPCGSplineData

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 41 · prototype

```
UE_API UPCGSplineData::UPCGSplineData()
```

[Разбор связанной реализации](symbols-0565.md#sym-564654)

<a id="sym-574272"></a>

## UPCGSplineData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 43 · prototype

```
UE_API void UPCGSplineData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0565.md#sym-564655)

<a id="sym-574273"></a>

## UPCGSplineData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 49 · prototype

```
UE_API void UPCGSplineData::Initialize(const USplineComponent * InSpline)
```

[Разбор связанной реализации](symbols-0565.md#sym-564656)

Комментарий исходника

```
Initialize a spline data from a Spline Component.
```

<a id="sym-574274"></a>

## UPCGSplineData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 58 · prototype

```
UE_API void UPCGSplineData::Initialize(const TArray<FSplinePoint> & InSplinePoints,bool bInClosedLoop,const FTransform & InTransform,TArray<PCGMetadataEntryKey> InOptionalEntryKeys={})
```

[Разбор связанной реализации](symbols-0565.md#sym-564657)

Комментарий исходника

```
Initialize a spline data
@param InSplinePoints       List of control points.
@param bInClosedLoop        If the spline is closed or not.
@param InTransform          Transform of the spline
@param InOptionalEntryKeys  Optional list of metadata entry keys to setup for the control points. Need to the same size as the number of control points.
```

<a id="sym-574275"></a>

## UPCGSplineData::K2_Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 68 · prototype

```
UE_API void UPCGSplineData::K2_Initialize(const TArray<FSplinePoint> & InSplinePoints,bool bInClosedLoop,const FTransform & InTransform,TArray<int64> InOptionalEntryKeys)
```

[Разбор связанной реализации](symbols-0565.md#sym-564658)

Комментарий исходника

```
Initialize a spline data
@param InSplinePoints       List of control points.
@param bInClosedLoop        If the spline is closed or not.
@param InTransform          Transform of the spline
@param InOptionalEntryKeys  Optional list of metadata entry keys to setup for the control points. Need to the same size as the number of control points.
```

<a id="sym-574276"></a>

## UPCGSplineData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 70 · prototype

```
UE_API void UPCGSplineData::Initialize(const FPCGSplineStruct & InSplineStruct)
```

[Разбор связанной реализации](symbols-0565.md#sym-564659)

<a id="sym-574277"></a>

## UPCGSplineData::ApplyTo

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 71 · prototype

```
UE_API void UPCGSplineData::ApplyTo(USplineComponent * InSpline) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564660)

<a id="sym-574278"></a>

## UPCGSplineData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 74 · prototype

```
UPCGSplineData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoSpline)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-574279"></a>

## UPCGSplineData::GetAllSupportedMetadataDomainIDs

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 79 · function

```
TArray<FPCGMetadataDomainID> UPCGSplineData::GetAllSupportedMetadataDomainIDs() const
```

AST · строки 79–79

```
79 Возвращает {PCGMetadataDomainID::Data, PCGMetadataDomainID::Elements}
```

<a id="sym-574280"></a>

## UPCGSplineData::GetMetadataDomainIDFromSelector

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 80 · prototype

```
UE_API FPCGMetadataDomainID UPCGSplineData::GetMetadataDomainIDFromSelector(const FPCGAttributePropertySelector & InSelector) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564662)

<a id="sym-574281"></a>

## UPCGSplineData::SetDomainFromDomainID

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 81 · prototype

```
UE_API bool UPCGSplineData::SetDomainFromDomainID(const FPCGMetadataDomainID & InDomainID,FPCGAttributePropertySelector & InOutSelector) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564663)

<a id="sym-574282"></a>

## UPCGSplineData::SupportsFullDataCrc

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 84 · function

```
bool UPCGSplineData::SupportsFullDataCrc() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–84

```
84 Возвращает true
```

<a id="sym-574283"></a>

## UPCGSplineData::InitializeTargetMetadata

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 89 · prototype

```
UE_API void UPCGSplineData::InitializeTargetMetadata(const FPCGInitializeFromDataParams & InParams,UPCGMetadata * MetadataToInitialize) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564664)

Комментарий исходника

```
~UPCGSpatialData interface
```

<a id="sym-574284"></a>

## UPCGSplineData::GetTransform

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 93 · prototype

```
UE_API FTransform UPCGSplineData::GetTransform() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564665)

Комментарий исходника

```
~Begin UPCGPolyLineData interface
```

<a id="sym-574285"></a>

## UPCGSplineData::GetNumSegments

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 94 · prototype

```
UE_API int UPCGSplineData::GetNumSegments() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564666)

<a id="sym-574286"></a>

## UPCGSplineData::GetSegmentLength

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 95 · prototype

```
UE_API FVector::FReal UPCGSplineData::GetSegmentLength(int SegmentIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564667)

<a id="sym-574287"></a>

## UPCGSplineData::GetLocationAtDistance

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 96 · prototype

```
UE_API FVector UPCGSplineData::GetLocationAtDistance(int SegmentIndex,FVector::FReal Distance,bool bWorldSpace=true) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564668)

<a id="sym-574288"></a>

## UPCGSplineData::GetTransformAtDistance

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 97 · prototype

```
UE_API FTransform UPCGSplineData::GetTransformAtDistance(int SegmentIndex,FVector::FReal Distance,bool bWorldSpace=true,FBox * OutBounds=nullptr) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564669)

<a id="sym-574289"></a>

## UPCGSplineData::GetCurvatureAtDistance

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 98 · prototype

```
UE_API FVector::FReal UPCGSplineData::GetCurvatureAtDistance(int SegmentIndex,FVector::FReal Distance) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564670)

<a id="sym-574290"></a>

## UPCGSplineData::GetInputKeyAtDistance

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 99 · prototype

```
UE_API float UPCGSplineData::GetInputKeyAtDistance(int SegmentIndex,FVector::FReal Distance) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564671)

<a id="sym-574291"></a>

## UPCGSplineData::GetInputKeyAtAlpha

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 100 · prototype

```
UE_API float UPCGSplineData::GetInputKeyAtAlpha(float Alpha) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564672)

<a id="sym-574292"></a>

## UPCGSplineData::GetTangentsAtSegmentStart

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 101 · prototype

```
UE_API void UPCGSplineData::GetTangentsAtSegmentStart(int SegmentIndex,FVector & OutArriveTangent,FVector & OutLeaveTangent) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564673)

<a id="sym-574293"></a>

## UPCGSplineData::GetDistanceAtSegmentStart

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 102 · prototype

```
UE_API FVector::FReal UPCGSplineData::GetDistanceAtSegmentStart(int SegmentIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564674)

<a id="sym-574294"></a>

## UPCGSplineData::GetLocationAtAlpha

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 103 · prototype

```
UE_API FVector UPCGSplineData::GetLocationAtAlpha(float Alpha) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564675)

<a id="sym-574295"></a>

## UPCGSplineData::GetTransformAtAlpha

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 104 · prototype

```
UE_API FTransform UPCGSplineData::GetTransformAtAlpha(float Alpha) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564676)

<a id="sym-574296"></a>

## UPCGSplineData::IsClosed

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 105 · function

```
bool UPCGSplineData::IsClosed() const
```

AST · строки 105–105

```
105 Возвращает SplineStruct.bClosedLoop
```

<a id="sym-574297"></a>

## UPCGSplineData::GetLoopKeyOffset

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 106 · prototype

```
UE_API float UPCGSplineData::GetLoopKeyOffset() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564677)

<a id="sym-574298"></a>

## UPCGSplineData::WriteMetadataToPoint

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 107 · prototype

```
UE_API void UPCGSplineData::WriteMetadataToPoint(float InputKey,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564678)

<a id="sym-574299"></a>

## UPCGSplineData::AllocateMetadataEntries

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 109 · function

```
void UPCGSplineData::AllocateMetadataEntries()
```

Передаёт управление SplineStruct.AllocateMetadataEntries без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–109

```
109 Вызывает SplineStruct.AllocateMetadataEntries()
```

<a id="sym-574300"></a>

## UPCGSplineData::GetConstVerticesEntryKeys

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 110 · function

```
TConstArrayView<PCGMetadataEntryKey> UPCGSplineData::GetConstVerticesEntryKeys() const
```

Возвращает результат SplineStruct.GetConstControlPointsEntryKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает SplineStruct.GetConstControlPointsEntryKeys()
```

<a id="sym-574301"></a>

## UPCGSplineData::GetMutableVerticesEntryKeys

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 111 · function

```
TArrayView<PCGMetadataEntryKey> UPCGSplineData::GetMutableVerticesEntryKeys()
```

Возвращает результат SplineStruct.GetMutableControlPointsEntryKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает SplineStruct.GetMutableControlPointsEntryKeys()
```

<a id="sym-574302"></a>

## UPCGSplineData::CreateStaticAccessor

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 115 · prototype

```
UE_API TUniquePtr<IPCGAttributeAccessor> UPCGSplineData::CreateStaticAccessor(const FPCGAttributePropertySelector & InSelector,bool bQuiet=false)
```

[Разбор связанной реализации](symbols-0565.md#sym-564680)

Комментарий исходника

```
Static helper to create an accessor on a data that doesn't yet exist, as accessors for spline data don't rely on existing data.
```

<a id="sym-574303"></a>

## UPCGSplineData::CreateAccessorKeys

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 118 · prototype

```
UE_API TUniquePtr<IPCGAttributeAccessorKeys> UPCGSplineData::CreateAccessorKeys(const FPCGAttributePropertySelector & InSelector,bool bQuiet=false)
```

[Разбор связанной реализации](symbols-0565.md#sym-564681)

Комментарий исходника

```
Helper to create an accessor keys for data that doesn't yet exist.
```

<a id="sym-574304"></a>

## UPCGSplineData::CreateConstAccessorKeys

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 119 · prototype

```
UE_API TUniquePtr<const IPCGAttributeAccessorKeys> UPCGSplineData::CreateConstAccessorKeys(const FPCGAttributePropertySelector & InSelector,bool bQuiet=false) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564682)

<a id="sym-574305"></a>

## UPCGSplineData::GetSplineAccessorMethods

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 122 · prototype

```
UE_API FPCGAttributeAccessorMethods UPCGSplineData::GetSplineAccessorMethods()
```

[Разбор связанной реализации](symbols-0565.md#sym-564683)

Комментарий исходника

```
Get the functions to the accessor factory
```

<a id="sym-574306"></a>

## UPCGSplineData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 125 · prototype

```
UE_API const UPCGPointData * UPCGSplineData::CreatePointData(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564688)

Комментарий исходника

```
~Begin UPCGSpatialDataWithPointCache interface
```

<a id="sym-574307"></a>

## UPCGSplineData::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 126 · prototype

```
UE_API const UPCGPointArrayData * UPCGSplineData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564689)

<a id="sym-574308"></a>

## UPCGSplineData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 130 · prototype

```
UE_API FBox UPCGSplineData::GetBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564693)

Комментарий исходника

```
~Begin UPCGSpatialData interface
```

<a id="sym-574309"></a>

## UPCGSplineData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 131 · prototype

```
UE_API bool UPCGSplineData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564694)

<a id="sym-574310"></a>

## UPCGSplineData::ProjectOn

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 132 · prototype

```
UE_API UPCGSpatialData * UPCGSplineData::ProjectOn(FPCGContext * InContext,const UPCGSpatialData * InOther,const FPCGProjectionParams & InParams=FPCGProjectionParams ()) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564695)

<a id="sym-574311"></a>

## UPCGSplineData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 134 · prototype

```
UE_API UPCGSpatialData * UPCGSplineData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564696)

<a id="sym-574312"></a>

## UPCGSplineData::CopySplineData

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 137 · prototype

```
UE_API void UPCGSplineData::CopySplineData(UPCGSplineData * InCopy) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564697)

<a id="sym-574313"></a>

## UPCGSplineData::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 139 · prototype

```
UE_API const UPCGBasePointData * UPCGSplineData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564690)

<a id="sym-574314"></a>

## UPCGSplineData::GetSplinePoints

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 143 · prototype

```
UE_API TArray<FSplinePoint> UPCGSplineData::GetSplinePoints() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564691)

<a id="sym-574315"></a>

## UPCGSplineData::GetMetadataEntryKeysForSplinePoints

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 146 · prototype

```
UE_API TArray<int64> UPCGSplineData::GetMetadataEntryKeysForSplinePoints() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564692)

<a id="sym-574316"></a>

## UPCGSplineData::WriteMetadataToEntry

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 148 · prototype

```
UE_API void UPCGSplineData::WriteMetadataToEntry(float InputKey,PCGMetadataEntryKey & OutEntryKey,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564679)

<a id="sym-574317"></a>

## UPCGSplineProjectionData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 166 · prototype

```
void UPCGSplineProjectionData::Initialize(const UPCGSplineData * InSourceSpline,const UPCGSpatialData * InTargetSurface,const FPCGProjectionParams & InParams)
```

[Разбор связанной реализации](symbols-0565.md#sym-564700)

<a id="sym-574318"></a>

## UPCGSplineProjectionData::GetDataType

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 169 · function

```
EPCGDataType UPCGSplineProjectionData::GetDataType() const
```

AST · строки 169–169

```
169 Возвращает EPCGDataType::Spline
```

<a id="sym-574319"></a>

## UPCGSplineProjectionData::AddToCrc

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 170 · prototype

```
void UPCGSplineProjectionData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564701)

<a id="sym-574320"></a>

## UPCGSplineProjectionData::GetSpline

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 173 · prototype

```
const UPCGSplineData * UPCGSplineProjectionData::GetSpline() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564702)

<a id="sym-574321"></a>

## UPCGSplineProjectionData::GetSurface

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 174 · prototype

```
const UPCGSpatialData * UPCGSplineProjectionData::GetSurface() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564703)

<a id="sym-574322"></a>

## UPCGSplineProjectionData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 177 · prototype

```
bool UPCGSplineProjectionData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564698)

Комментарий исходника

```
~Begin UPCGSpatialData interface
```

<a id="sym-574323"></a>

## UPCGSplineProjectionData::Project

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 184 · prototype

```
FVector2D UPCGSplineProjectionData::Project(const FVector & InVector) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564699)

<a id="sym-574324"></a>

## UPCGSplineProjectionData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGSplineData.h, строка 187 · prototype

```
UPCGSpatialData * UPCGSplineProjectionData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564704)

Комментарий исходника

```
~Begin UPCGSpatialData interface
```

<a id="sym-574325"></a>

## UPCGSplineInteriorSurfaceData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGSplineInteriorSurfaceData.h, строка 26 · function

```
void UPCGSplineInteriorSurfaceData::Initialize(const UPCGSplineData * InSplineData)
```

Передаёт управление Initialize с аргументами nullptr, InSplineData. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает Initialize(nullptr, InSplineData)
```

<a id="sym-574326"></a>

## UPCGSplineInteriorSurfaceData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGSplineInteriorSurfaceData.h, строка 28 · prototype

```
void UPCGSplineInteriorSurfaceData::Initialize(FPCGContext * Context,const UPCGSplineData * InSplineData)
```

[Разбор связанной реализации](symbols-0565.md#sym-564705)

<a id="sym-574327"></a>

## UPCGSplineInteriorSurfaceData::PostLoad

Plugins/PCG/Source/PCG/Public/Data/PCGSplineInteriorSurfaceData.h, строка 31 · prototype

```
void UPCGSplineInteriorSurfaceData::PostLoad()
```

[Разбор связанной реализации](symbols-0565.md#sym-564706)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-574328"></a>

## UPCGSplineInteriorSurfaceData::AddToCrc

Plugins/PCG/Source/PCG/Public/Data/PCGSplineInteriorSurfaceData.h, строка 35 · prototype

```
void UPCGSplineInteriorSurfaceData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564707)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-574329"></a>

## UPCGSplineInteriorSurfaceData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGSplineInteriorSurfaceData.h, строка 39 · function

```
FBox UPCGSplineInteriorSurfaceData::GetBounds() const
```

AST · строки 39–39

```
39 Возвращает CachedBounds
```

<a id="sym-574330"></a>

## UPCGSplineInteriorSurfaceData::GetStrictBounds

Plugins/PCG/Source/PCG/Public/Data/PCGSplineInteriorSurfaceData.h, строка 40 · function

```
FBox UPCGSplineInteriorSurfaceData::GetStrictBounds() const
```

AST · строки 40–40

```
40 Возвращает CachedBounds
```

<a id="sym-574331"></a>

## UPCGSplineInteriorSurfaceData::IsBounded

Plugins/PCG/Source/PCG/Public/Data/PCGSplineInteriorSurfaceData.h, строка 41 · function

```
bool UPCGSplineInteriorSurfaceData::IsBounded() const
```

AST · строки 41–41

```
41 Возвращает !!CachedBounds.IsValid
```

<a id="sym-574332"></a>

## UPCGSplineInteriorSurfaceData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGSplineInteriorSurfaceData.h, строка 42 · prototype

```
bool UPCGSplineInteriorSurfaceData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564708)

<a id="sym-574333"></a>

## UPCGSplineInteriorSurfaceData::ProjectPoint

Plugins/PCG/Source/PCG/Public/Data/PCGSplineInteriorSurfaceData.h, строка 43 · prototype

```
bool UPCGSplineInteriorSurfaceData::ProjectPoint(const FTransform & InTransform,const FBox & InBounds,const FPCGProjectionParams & InParams,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564709)

<a id="sym-574334"></a>

## UPCGSplineInteriorSurfaceData::HasNonTrivialTransform

Plugins/PCG/Source/PCG/Public/Data/PCGSplineInteriorSurfaceData.h, строка 44 · function

```
bool UPCGSplineInteriorSurfaceData::HasNonTrivialTransform() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-574335"></a>

## UPCGSplineInteriorSurfaceData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGSplineInteriorSurfaceData.h, строка 46 · prototype

```
UPCGSpatialData * UPCGSplineInteriorSurfaceData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564713)

<a id="sym-574336"></a>

## UPCGSplineInteriorSurfaceData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGSplineInteriorSurfaceData.h, строка 51 · prototype

```
const UPCGPointData * UPCGSplineInteriorSurfaceData::CreatePointData(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564710)

Комментарий исходника

```
~Begin UPCGSpatialDataWithPointCache interface
```

<a id="sym-574337"></a>

## UPCGSplineInteriorSurfaceData::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGSplineInteriorSurfaceData.h, строка 52 · prototype

```
const UPCGPointArrayData * UPCGSplineInteriorSurfaceData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564711)

<a id="sym-574338"></a>

## UPCGSplineInteriorSurfaceData::CacheData

Plugins/PCG/Source/PCG/Public/Data/PCGSplineInteriorSurfaceData.h, строка 57 · prototype

```
void UPCGSplineInteriorSurfaceData::CacheData(FPCGContext * Context)
```

[Разбор связанной реализации](symbols-0565.md#sym-564714)

Комментарий исходника

```
Recompute cached data used for sampling.
```

<a id="sym-574339"></a>

## UPCGSplineInteriorSurfaceData::PointInsidePolygon

Plugins/PCG/Source/PCG/Public/Data/PCGSplineInteriorSurfaceData.h, строка 60 · prototype

```
bool UPCGSplineInteriorSurfaceData::PointInsidePolygon(const FTransform & InTransform,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564715)

Комментарий исходника

```
True if the given location falls in the top-down projection of the polygon given by our cached spline points.
```

<a id="sym-574340"></a>

## UPCGSplineInteriorSurfaceData::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGSplineInteriorSurfaceData.h, строка 62 · prototype

```
const UPCGBasePointData * UPCGSplineInteriorSurfaceData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564712)

<a id="sym-574341"></a>

## FPCGSplineStruct::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 57 · prototype

```
UE_API void FPCGSplineStruct::Initialize(const USplineComponent * InSplineComponent)
```

[Разбор связанной реализации](symbols-0565.md#sym-564719)

<a id="sym-574342"></a>

## FPCGSplineStruct::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 58 · prototype

```
UE_API void FPCGSplineStruct::Initialize(const TArray<FSplinePoint> & InSplinePoints,bool bIsClosedLoop,const FTransform & InTransform,TArray<PCGMetadataEntryKey> InOptionalEntryKeys={})
```

[Разбор связанной реализации](symbols-0565.md#sym-564720)

<a id="sym-574343"></a>

## FPCGSplineStruct::ApplyTo

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 59 · prototype

```
UE_API void FPCGSplineStruct::ApplyTo(USplineComponent * InSplineComponent) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564721)

<a id="sym-574344"></a>

## FPCGSplineStruct::FPCGSplineStruct

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 61 · prototype

```
FPCGSplineStruct::FPCGSplineStruct()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-574345"></a>

## FPCGSplineStruct::FPCGSplineStruct

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 62 · prototype

```
UE_API FPCGSplineStruct::FPCGSplineStruct(const FPCGSplineStruct & Other)
```

[Разбор связанной реализации](symbols-0565.md#sym-564722)

<a id="sym-574346"></a>

## FPCGSplineStruct::FPCGSplineStruct

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 63 · prototype

```
UE_API FPCGSplineStruct::FPCGSplineStruct(FPCGSplineStruct && Other)
```

[Разбор связанной реализации](symbols-0565.md#sym-564723)

<a id="sym-574347"></a>

## FPCGSplineStruct::operator =

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 64 · prototype

```
UE_API FPCGSplineStruct & FPCGSplineStruct::operator =(const FPCGSplineStruct & Other)
```

[Разбор связанной реализации](symbols-0565.md#sym-564724)

<a id="sym-574348"></a>

## FPCGSplineStruct::operator =

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 65 · prototype

```
UE_API FPCGSplineStruct & FPCGSplineStruct::operator =(FPCGSplineStruct && Other)
```

[Разбор связанной реализации](symbols-0565.md#sym-564725)

<a id="sym-574349"></a>

## FPCGSplineStruct::GetTransform

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 67 · function

```
FTransform FPCGSplineStruct::GetTransform() const
```

AST · строки 67–67

```
67 Возвращает Transform
```

<a id="sym-574350"></a>

## FPCGSplineStruct::AddPoint

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 70 · prototype

```
UE_API void FPCGSplineStruct::AddPoint(const FSplinePoint & InSplinePoint,bool bUpdateSpline,const int64 * InOptionalEntryKey=nullptr)
```

[Разбор связанной реализации](symbols-0565.md#sym-564726)

Комментарий исходника

```
Spline-related methods
```

<a id="sym-574351"></a>

## FPCGSplineStruct::AddPoints

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 71 · prototype

```
UE_API void FPCGSplineStruct::AddPoints(const TArray<FSplinePoint> & InSplinePoints,bool bUpdateSpline,const TArray<int64> * InOptionalEntryKeys=nullptr)
```

[Разбор связанной реализации](symbols-0565.md#sym-564727)

<a id="sym-574352"></a>

## FPCGSplineStruct::SetLocation

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 73 · prototype

```
UE_API void FPCGSplineStruct::SetLocation(int32 Index,const FVector & InLocation)
```

[Разбор связанной реализации](symbols-0565.md#sym-564728)

<a id="sym-574353"></a>

## FPCGSplineStruct::GetLocation

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 74 · prototype

```
UE_API FVector FPCGSplineStruct::GetLocation(const int32 Index) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564729)

<a id="sym-574354"></a>

## FPCGSplineStruct::SetArriveTangent

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 76 · prototype

```
UE_API void FPCGSplineStruct::SetArriveTangent(const int32 Index,const FVector & InArriveTangent)
```

[Разбор связанной реализации](symbols-0565.md#sym-564730)

<a id="sym-574355"></a>

## FPCGSplineStruct::GetArriveTangent

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 77 · prototype

```
UE_API FVector FPCGSplineStruct::GetArriveTangent(const int32 Index) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564731)

<a id="sym-574356"></a>

## FPCGSplineStruct::SetLeaveTangent

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 79 · prototype

```
UE_API void FPCGSplineStruct::SetLeaveTangent(const int32 Index,const FVector & LeaveTangent)
```

[Разбор связанной реализации](symbols-0565.md#sym-564732)

<a id="sym-574357"></a>

## FPCGSplineStruct::GetLeaveTangent

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 80 · prototype

```
UE_API FVector FPCGSplineStruct::GetLeaveTangent(const int32 Index) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564733)

<a id="sym-574358"></a>

## FPCGSplineStruct::SetRotation

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 82 · prototype

```
UE_API void FPCGSplineStruct::SetRotation(int32 Index,const FQuat & InRotation)
```

[Разбор связанной реализации](symbols-0565.md#sym-564734)

<a id="sym-574359"></a>

## FPCGSplineStruct::GetRotation

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 83 · prototype

```
UE_API FQuat FPCGSplineStruct::GetRotation(const int32 Index) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564735)

<a id="sym-574360"></a>

## FPCGSplineStruct::SetScale

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 85 · prototype

```
UE_API void FPCGSplineStruct::SetScale(int32 Index,const FVector & InScale)
```

[Разбор связанной реализации](symbols-0565.md#sym-564736)

<a id="sym-574361"></a>

## FPCGSplineStruct::GetScale

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 86 · prototype

```
UE_API FVector FPCGSplineStruct::GetScale(const int32 Index) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564737)

<a id="sym-574362"></a>

## FPCGSplineStruct::SetSplinePointType

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 88 · prototype

```
UE_API void FPCGSplineStruct::SetSplinePointType(int32 Index,EInterpCurveMode Type)
```

[Разбор связанной реализации](symbols-0565.md#sym-564738)

<a id="sym-574363"></a>

## FPCGSplineStruct::GetSplinePointType

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 89 · prototype

```
UE_API EInterpCurveMode FPCGSplineStruct::GetSplinePointType(int32 Index) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564739)

<a id="sym-574364"></a>

## FPCGSplineStruct::GetAttributeChannelNames

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 92 · prototype

```
UE_API const TArray<FName> & FPCGSplineStruct::GetAttributeChannelNames() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564740)

Комментарий исходника

```
Gets a lexicographically sorted list of channel names.
```

<a id="sym-574365"></a>

## FPCGSplineStruct::GetAttributeValue

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 95 · prototype

```
UE_API float FPCGSplineStruct::GetAttributeValue(float InputKey,FName ChannelName) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564742)

Комментарий исходника

```
Evaluate the specified attribute channel at the specified spline input key.
```

<a id="sym-574366"></a>

## FPCGSplineStruct::UpdateSpline

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 97 · prototype

```
UE_API void FPCGSplineStruct::UpdateSpline()
```

[Разбор связанной реализации](symbols-0565.md#sym-564743)

<a id="sym-574367"></a>

## FPCGSplineStruct::SetLoopKeyOffset

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 98 · prototype

```
UE_API void FPCGSplineStruct::SetLoopKeyOffset(float LoopKeyOffset)
```

[Разбор связанной реализации](symbols-0565.md#sym-564747)

<a id="sym-574368"></a>

## FPCGSplineStruct::GetNumberOfSplineSegments

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 100 · prototype

```
UE_API int FPCGSplineStruct::GetNumberOfSplineSegments() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564744)

<a id="sym-574369"></a>

## FPCGSplineStruct::GetNumberOfPoints

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 101 · prototype

```
UE_API int FPCGSplineStruct::GetNumberOfPoints() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564745)

<a id="sym-574370"></a>

## FPCGSplineStruct::IsClosedLoop

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 102 · function

```
bool FPCGSplineStruct::IsClosedLoop() const
```

AST · строки 102–102

```
102 Возвращает bClosedLoop
```

<a id="sym-574371"></a>

## FPCGSplineStruct::GetLoopKeyOffset

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 103 · prototype

```
UE_API float FPCGSplineStruct::GetLoopKeyOffset() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564746)

<a id="sym-574372"></a>

## FPCGSplineStruct::GetSplineLength

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 104 · prototype

```
UE_API FVector::FReal FPCGSplineStruct::GetSplineLength() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564748)

<a id="sym-574373"></a>

## FPCGSplineStruct::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 105 · prototype

```
UE_API FBox FPCGSplineStruct::GetBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564749)

<a id="sym-574374"></a>

## FPCGSplineStruct::GetSegmentBounds

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 106 · prototype

```
UE_API FBox FPCGSplineStruct::GetSegmentBounds(int32 Index) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564750)

<a id="sym-574375"></a>

## FPCGSplineStruct::GetSplinePointsScale

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 108 · prototype

```
UE_API const FInterpCurveVector & FPCGSplineStruct::GetSplinePointsScale() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564751)

<a id="sym-574376"></a>

## FPCGSplineStruct::GetSplinePointsRotation

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 109 · prototype

```
UE_API const FInterpCurveQuat & FPCGSplineStruct::GetSplinePointsRotation() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564753)

<a id="sym-574377"></a>

## FPCGSplineStruct::GetSplinePointsPosition

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 110 · prototype

```
UE_API const FInterpCurveVector & FPCGSplineStruct::GetSplinePointsPosition() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564752)

<a id="sym-574378"></a>

## FPCGSplineStruct::GetRightVectorAtSplineInputKey

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 112 · prototype

```
UE_API FVector FPCGSplineStruct::GetRightVectorAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564758)

<a id="sym-574379"></a>

## FPCGSplineStruct::GetTransformAtSplineInputKey

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 113 · prototype

```
UE_API FTransform FPCGSplineStruct::GetTransformAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseScale=false) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564759)

<a id="sym-574380"></a>

## FPCGSplineStruct::GetLocationAtSplineInputKey

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 114 · prototype

```
UE_API FVector FPCGSplineStruct::GetLocationAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564765)

<a id="sym-574381"></a>

## FPCGSplineStruct::GetQuaternionAtSplineInputKey

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 115 · prototype

```
UE_API FQuat FPCGSplineStruct::GetQuaternionAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564766)

<a id="sym-574382"></a>

## FPCGSplineStruct::GetScaleAtSplineInputKey

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 116 · prototype

```
UE_API FVector FPCGSplineStruct::GetScaleAtSplineInputKey(float InKey) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564767)

<a id="sym-574383"></a>

## FPCGSplineStruct::GetTangentAtSplineInputKey

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 117 · prototype

```
UE_API FVector FPCGSplineStruct::GetTangentAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564768)

<a id="sym-574384"></a>

## FPCGSplineStruct::GetDistanceAlongSplineAtSplinePoint

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 119 · prototype

```
UE_API FVector::FReal FPCGSplineStruct::GetDistanceAlongSplineAtSplinePoint(int32 PointIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564754)

<a id="sym-574385"></a>

## FPCGSplineStruct::GetLocationAtDistanceAlongSpline

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 120 · prototype

```
UE_API FVector FPCGSplineStruct::GetLocationAtDistanceAlongSpline(FVector::FReal Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564755)

<a id="sym-574386"></a>

## FPCGSplineStruct::GetTransformAtDistanceAlongSpline

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 121 · prototype

```
UE_API FTransform FPCGSplineStruct::GetTransformAtDistanceAlongSpline(FVector::FReal Distance,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseScale=false) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564756)

<a id="sym-574387"></a>

## FPCGSplineStruct::GetInputKeyAtDistanceAlongSpline

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 122 · prototype

```
UE_API float FPCGSplineStruct::GetInputKeyAtDistanceAlongSpline(FVector::FReal Distance) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564757)

<a id="sym-574388"></a>

## FPCGSplineStruct::ConvertSplineSegmentToPolyLine

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 125 · prototype

```
UE_API bool FPCGSplineStruct::ConvertSplineSegmentToPolyLine(int32 SplinePointStartIndex,ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564769)

Комментарий исходника

```
Given a threshold, returns a list of vertices along the spline segment that, treated as a list of segments (polyline), matches the spline shape. Taken from USplineComponent.
```

<a id="sym-574389"></a>

## FPCGSplineStruct::ConvertSplineToPolyLine

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 128 · prototype

```
UE_API bool FPCGSplineStruct::ConvertSplineToPolyLine(ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564770)

Комментарий исходника

```
Given a threshold, returns a list of vertices along the spline that, treated as a list of segments (polyline), matches the spline shape. Taken from USplineComponent.
```

<a id="sym-574390"></a>

## FPCGSplineStruct::FindInputKeyClosestToWorldLocation

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 130 · prototype

```
UE_API float FPCGSplineStruct::FindInputKeyClosestToWorldLocation(const FVector & WorldLocation) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564760)

<a id="sym-574391"></a>

## FPCGSplineStruct::FindInputKeyOnSegmentClosestToWorldLocation

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 131 · prototype

```
UE_API float FPCGSplineStruct::FindInputKeyOnSegmentClosestToWorldLocation(const FVector & WorldLocation,int32 Index) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564761)

<a id="sym-574392"></a>

## FPCGSplineStruct::GetSegmentStartIndexAndKeyAtInputKey

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 137 · prototype

```
UE_API TTuple<int,float> FPCGSplineStruct::GetSegmentStartIndexAndKeyAtInputKey(float InKey) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564762)

Комментарий исходника

```
Return the index of the segment for a given InputKey, and the input key at the segment start.
It's for future-proof-ness as even if there is no guarantee a segment start is at an integer input key, right now it is not well supported.
If the input key is invalid, returns {INDEX_NONE, 0}.
```

<a id="sym-574393"></a>

## FPCGSplineStruct::GetInputKeyAtSegmentStart

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 140 · prototype

```
UE_API float FPCGSplineStruct::GetInputKeyAtSegmentStart(int InSegmentIndex) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564763)

Комментарий исходника

```
Return the input key at segment start for the given segment. Takes into account if the spline is closed.
```

<a id="sym-574394"></a>

## FPCGSplineStruct::AllocateMetadataEntries

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 143 · prototype

```
UE_API void FPCGSplineStruct::AllocateMetadataEntries()
```

[Разбор связанной реализации](symbols-0565.md#sym-564764)

Комментарий исходника

```
To be called at any moment we want to access individual metadata, like with accessors. Does nothing if it was already allocated.
```

<a id="sym-574395"></a>

## FPCGSplineStruct::GetConstControlPointsEntryKeys

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 144 · function

```
TConstArrayView<PCGMetadataEntryKey> FPCGSplineStruct::GetConstControlPointsEntryKeys() const
```

AST · строки 144–144

```
144 Возвращает ControlPointsEntryKeys
```

<a id="sym-574396"></a>

## FPCGSplineStruct::GetMutableControlPointsEntryKeys

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 145 · function

```
TArrayView<PCGMetadataEntryKey> FPCGSplineStruct::GetMutableControlPointsEntryKeys()
```

AST · строки 145–145

```
145 Возвращает ControlPointsEntryKeys
```

<a id="sym-574397"></a>

## FPCGSplineStruct::PostSerialize

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 147 · prototype

```
UE_API void FPCGSplineStruct::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0565.md#sym-564772)

<a id="sym-574398"></a>

## FPCGSplineStruct::ShouldUseSplineCurves

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 185 · prototype

```
UE_API bool FPCGSplineStruct::ShouldUseSplineCurves() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564773)

<a id="sym-574399"></a>

## FPCGSplineStruct::WarninglessSplineCurves

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 188 · function

```
FSplineCurves & FPCGSplineStruct::WarninglessSplineCurves()
```

Границы Ctags с фрагментами · строки 188–193

```
190 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return SplineCurves;
192 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-574400"></a>

## FPCGSplineStruct::WarninglessSplineCurves

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 196 · function

```
const FSplineCurves & FPCGSplineStruct::WarninglessSplineCurves() const
```

Границы Ctags с фрагментами · строки 196–201

```
198 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return SplineCurves;
200 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-574401"></a>

## FPCGSplineStruct::DivideSplineIntoPolylineRecursiveWithDistancesHelper

Plugins/PCG/Source/PCG/Public/Data/PCGSplineStruct.h, строка 204 · prototype

```
UE_API bool FPCGSplineStruct::DivideSplineIntoPolylineRecursiveWithDistancesHelper(float StartDistanceAlongSpline,float EndDistanceAlongSpline,ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints,TArray<double> & OutDistancesAlongSpline) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564771)

Комментарий исходника

```
Internal helper function called by ConvertSplineSegmentToPolyLine -- assumes the input is within a half-segment, so testing the distance to midpoint will be an accurate guide to subdivision. Taken from USplineComponent.
```

<a id="sym-574402"></a>

## FPCGDataTypeInfoStaticMeshResource::PCG_DECLARE_LEGACY_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGStaticMeshResourceData.h, строка 18 · function

```
FPCGDataTypeInfoStaticMeshResource::PCG_DECLARE_LEGACY_TYPE_INFO(EPCGDataType::StaticMeshResource)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 18–21

```
21 Возвращает false
```

<a id="sym-574403"></a>

## UPCGStaticMeshResourceData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGStaticMeshResourceData.h, строка 32 · prototype

```
UE_API void UPCGStaticMeshResourceData::Initialize(TSoftObjectPtr<UStaticMesh> InStaticMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-574404"></a>

## UPCGStaticMeshResourceData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGStaticMeshResourceData.h, строка 35 · prototype

```
UPCGStaticMeshResourceData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoStaticMeshResource)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~ Begin UPCGData interface
```

<a id="sym-574405"></a>

## UPCGSurfaceData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGSurfaceData.h, строка 26 · function

```
UPCGSurfaceData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoSurface)
```

Границы Ctags · строки 26–30

```
30 Возвращает 2
```

<a id="sym-574406"></a>

## UPCGSurfaceData::HasNonTrivialTransform

Plugins/PCG/Source/PCG/Public/Data/PCGSurfaceData.h, строка 31 · function

```
bool UPCGSurfaceData::HasNonTrivialTransform() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-574407"></a>

## UPCGSurfaceData::GetTransform

Plugins/PCG/Source/PCG/Public/Data/PCGSurfaceData.h, строка 34 · function

```
const FTransform & UPCGSurfaceData::GetTransform() const
```

Границы Ctags · строки 34–34

```
34 Возвращает Transform
```

<a id="sym-574408"></a>

## UPCGSurfaceData::GetLocalBounds

Plugins/PCG/Source/PCG/Public/Data/PCGSurfaceData.h, строка 35 · function

```
const FBox & UPCGSurfaceData::GetLocalBounds() const
```

Границы Ctags · строки 35–35

```
35 Возвращает LocalBounds
```

<a id="sym-574409"></a>

## UPCGSurfaceData::CopyBaseSurfaceData

Plugins/PCG/Source/PCG/Public/Data/PCGSurfaceData.h, строка 38 · prototype

```
UE_API void UPCGSurfaceData::CopyBaseSurfaceData(UPCGSurfaceData * NewSurfaceData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-574410"></a>

## UPCGTexture2DArrayData::PCG_ASSIGN_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 44 · prototype

```
UPCGTexture2DArrayData::PCG_ASSIGN_TYPE_INFO(FPCGDataTypeInfoTexture2DArray)
```

[Одноимённые определения макроса](macros.md#macro-1633)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-574411"></a>

## UPCGTexture2DArrayData::IsCacheable

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 45 · function

```
bool UPCGTexture2DArrayData::IsCacheable() const
```

AST · строки 45–45

```
45 Возвращает Super::IsCacheable() && ResourceType != EPCGTextureResourceType::ExportedTexture
```

<a id="sym-574412"></a>

## UPCGTexture2DArrayData::ReleaseTransientResources

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 46 · function

```
void UPCGTexture2DArrayData::ReleaseTransientResources(const TCHAR * InReason=nullptr)
```

Выполняет присваивание TextureHandle из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в TextureHandle значение nullptr
```

<a id="sym-574413"></a>

## UPCGTexture2DArrayData::AddToCrc

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 47 · prototype

```
void UPCGTexture2DArrayData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-574414"></a>

## UPCGTexture2DArrayData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 51 · function

```
bool UPCGTexture2DArrayData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-574415"></a>

## UPCGTexture2DArrayData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 54 · prototype

```
UPCGSpatialData * UPCGTexture2DArrayData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564778)

<a id="sym-574416"></a>

## UPCGTexture2DArrayData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 59 · prototype

```
const UPCGPointData * UPCGTexture2DArrayData::CreatePointData(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564779)

Комментарий исходника

```
~Begin UPCGSpatialDataWithPointCache interface
```

<a id="sym-574417"></a>

## UPCGTexture2DArrayData::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 60 · prototype

```
const UPCGPointArrayData * UPCGTexture2DArrayData::CreatePointArrayData(FPCGContext * InContext,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564780)

<a id="sym-574418"></a>

## UPCGTexture2DArrayData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 63 · prototype

```
bool UPCGTexture2DArrayData::Initialize(UTexture * InTexture,const FPCGTexture2DArrayDataInitParams & InTransform)
```

[Разбор связанной реализации](symbols-0565.md#sym-564781)

<a id="sym-574419"></a>

## UPCGTexture2DArrayData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 64 · prototype

```
bool UPCGTexture2DArrayData::Initialize(TRefCountPtr<IPooledRenderTarget> InExportedTextureHandle,const FPCGTexture2DArrayDataInitParams & InTransform)
```

[Разбор связанной реализации](symbols-0565.md#sym-564782)

<a id="sym-574420"></a>

## UPCGTexture2DArrayData::GetTexture

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 65 · function

```
UTexture * UPCGTexture2DArrayData::GetTexture() const
```

Возвращает результат Texture.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает Texture.Get()
```

<a id="sym-574421"></a>

## UPCGTexture2DArrayData::GetRHI

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 66 · prototype

```
FTextureRHIRef UPCGTexture2DArrayData::GetRHI() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564783)

<a id="sym-574422"></a>

## UPCGTexture2DArrayData::GetResourceType

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 67 · function

```
EPCGTextureResourceType UPCGTexture2DArrayData::GetResourceType() const
```

AST · строки 67–67

```
67 Возвращает ResourceType
```

<a id="sym-574423"></a>

## UPCGTexture2DArrayData::GetResolution

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 68 · function

```
FIntPoint UPCGTexture2DArrayData::GetResolution() const
```

AST · строки 68–68

```
68 Возвращает Resolution
```

<a id="sym-574424"></a>

## UPCGTexture2DArrayData::GetArraySize

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 69 · function

```
uint16 UPCGTexture2DArrayData::GetArraySize() const
```

AST · строки 69–69

```
69 Возвращает ArraySize
```

<a id="sym-574425"></a>

## UPCGTexture2DArrayData::GetFilter

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 70 · function

```
EPCGTextureFilter UPCGTexture2DArrayData::GetFilter() const
```

AST · строки 70–70

```
70 Возвращает Filter
```

<a id="sym-574426"></a>

## UPCGTexture2DArrayData::InitializeInternal

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 73 · prototype

```
bool UPCGTexture2DArrayData::InitializeInternal(const FPCGTexture2DArrayDataInitParams & InParams)
```

[Разбор связанной реализации](symbols-0565.md#sym-564784)

<a id="sym-574427"></a>

## UPCGTexture2DArrayData::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 74 · prototype

```
const UPCGBasePointData * UPCGTexture2DArrayData::CreateBasePointData(FPCGContext * InContext,TSubclassOf<UPCGBasePointData> InPointDataClass) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564785)

<a id="sym-574428"></a>

## UPCGTexture2DArrayData::CopyTexture2DArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DArrayData.h, строка 75 · prototype

```
void UPCGTexture2DArrayData::CopyTexture2DArrayData(UPCGTexture2DArrayData * NewTextureData) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564786)

<a id="sym-574429"></a>

## UPCGTexture2DBaseData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DBaseData.h, строка 32 · prototype

```
void UPCGTexture2DBaseData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-574430"></a>

## UPCGTexture2DBaseData::PCG_ASSIGN_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DBaseData.h, строка 36 · function

```
UPCGTexture2DBaseData::PCG_ASSIGN_TYPE_INFO(FPCGDataTypeInfoTexture2DBase)
```

Границы Ctags · строки 36–40

```
40 Возвращает Bounds
```

<a id="sym-574431"></a>

## UPCGTexture2DBaseData::GetStrictBounds

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DBaseData.h, строка 41 · function

```
FBox UPCGTexture2DBaseData::GetStrictBounds() const
```

AST · строки 41–41

```
41 Возвращает Bounds
```

<a id="sym-574432"></a>

## UPCGTexture2DBaseData::GetFormat

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DBaseData.h, строка 44 · function

```
EPixelFormat UPCGTexture2DBaseData::GetFormat() const
```

AST · строки 44–44

```
44 Возвращает Format
```

<a id="sym-574433"></a>

## UPCGTexture2DBaseData::GetFilter

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DBaseData.h, строка 45 · function

```
EPCGTextureFilter UPCGTexture2DBaseData::GetFilter() const
```

AST · строки 45–45

```
45 Возвращает Filter
```

<a id="sym-574434"></a>

## UPCGTexture2DBaseData::GetArraySize

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DBaseData.h, строка 46 · function

```
uint16 UPCGTexture2DBaseData::GetArraySize() const
```

AST · строки 46–46

```
46 Возвращает 1
```

<a id="sym-574435"></a>

## UPCGTexture2DBaseData::GetNumMips

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DBaseData.h, строка 47 · function

```
uint8 UPCGTexture2DBaseData::GetNumMips() const
```

AST · строки 47–47

```
47 Возвращает NumMips
```

<a id="sym-574436"></a>

## UPCGTexture2DBaseData::GetResolution

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DBaseData.h, строка 48 · prototype

```
FIntPoint UPCGTexture2DBaseData::GetResolution() const
```

Явное объявление · строки 48–48

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-574437"></a>

## UPCGTexture2DBaseData::GetRefCountedTexture

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DBaseData.h, строка 49 · function

```
TRefCountPtr<IPooledRenderTarget> UPCGTexture2DBaseData::GetRefCountedTexture() const
```

AST · строки 49–49

```
49 Возвращает TextureHandle
```

<a id="sym-574438"></a>

## UPCGTexture2DBaseData::ComputeTransform

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DBaseData.h, строка 52 · prototype

```
FTransform UPCGTexture2DBaseData::ComputeTransform(const IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0565.md#sym-564789)

Комментарий исходника

```
Helper to compute the texture data transform based on the execution source transform and bounds.
```

<a id="sym-574439"></a>

## UPCGTexture2DBaseData::CopyTexture2DBaseData

Plugins/PCG/Source/PCG/Public/Data/PCGTexture2DBaseData.h, строка 55 · prototype

```
void UPCGTexture2DBaseData::CopyTexture2DBaseData(UPCGTexture2DBaseData * NewTextureData) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564788)

<a id="sym-574440"></a>

## PCGTextureSamplingHelpers::IsTextureCPUAccessible

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 49 · prototype

```
TOptional<bool> PCGTextureSamplingHelpers::IsTextureCPUAccessible(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0565.md#sym-564790)

Комментарий исходника

```
Returns true if a texture is CPU-accessible.
```

<a id="sym-574441"></a>

## PCGTextureSamplingHelpers::CanGPUTextureBeCPUAccessed

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 52 · prototype

```
TOptional<bool> PCGTextureSamplingHelpers::CanGPUTextureBeCPUAccessed(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0565.md#sym-564791)

Комментарий исходника

```
Returns true if a texture is both GPU-accessible and reachable from CPU memory.
```

<a id="sym-574442"></a>

## UPCGTexture2DSingleBaseData::PostLoad

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 72 · prototype

```
UE_API void UPCGTexture2DSingleBaseData::PostLoad()
```

[Разбор связанной реализации](symbols-0565.md#sym-564795)

Комментарий исходника

```
~Being UObject interface
```

<a id="sym-574443"></a>

## UPCGTexture2DSingleBaseData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 73 · prototype

```
UE_API void UPCGTexture2DSingleBaseData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0565.md#sym-564819)

<a id="sym-574444"></a>

## UPCGTexture2DSingleBaseData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 77 · prototype

```
UPCGTexture2DSingleBaseData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoTexture2DSingleBase)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-574445"></a>

## UPCGTexture2DSingleBaseData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 85 · prototype

```
UE_API const UPCGPointData * UPCGTexture2DSingleBaseData::CreatePointData(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564800)

Комментарий исходника

```
~Begin UPCGSpatialDataWithPointCache interface
```

<a id="sym-574446"></a>

## UPCGTexture2DSingleBaseData::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 86 · prototype

```
UE_API const UPCGPointArrayData * UPCGTexture2DSingleBaseData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564801)

<a id="sym-574447"></a>

## UPCGTexture2DSingleBaseData::GetResolution

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 90 · function

```
FIntPoint UPCGTexture2DSingleBaseData::GetResolution() const
```

Возвращает результат FIntPoint с аргументами Width, Height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает FIntPoint(Width, Height)
```

<a id="sym-574448"></a>

## UPCGTexture2DSingleBaseData::SamplePointLocal

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 94 · prototype

```
UE_API bool UPCGTexture2DSingleBaseData::SamplePointLocal(const FVector2D & LocalPosition,FVector4 & OutColor,float & OutDensity) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564809)

Комментарий исходника

```
Sample using a local space 'UV' position.
```

<a id="sym-574449"></a>

## UPCGTexture2DSingleBaseData::IsValid

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 96 · prototype

```
UE_API bool UPCGTexture2DSingleBaseData::IsValid() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564808)

<a id="sym-574450"></a>

## UPCGTexture2DSingleBaseData::IsReadbackComplete

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 99 · function

```
bool UPCGTexture2DSingleBaseData::IsReadbackComplete() const
```

AST · строки 99–99

```
99 Возвращает bIsReadbackComplete
```

<a id="sym-574451"></a>

## UPCGTexture2DSingleBaseData::RequestCPUReadback

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 102 · prototype

```
UE_API bool UPCGTexture2DSingleBaseData::RequestCPUReadback() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564812)

Комментарий исходника

```
Trigger async readback if needed. Returns true if CPU data is available now.
```

<a id="sym-574452"></a>

## UPCGTexture2DSingleBaseData::GetTexture

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 104 · prototype

```
UTexture * UPCGTexture2DSingleBaseData::GetTexture() const
```

Явное объявление · строки 104–104

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-574453"></a>

## UPCGTexture2DSingleBaseData::GetTextureResourceType

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 106 · prototype

```
EPCGTextureResourceType UPCGTexture2DSingleBaseData::GetTextureResourceType() const
```

Явное объявление · строки 106–106

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-574454"></a>

## UPCGTexture2DSingleBaseData::GetTextureSlice

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 107 · function

```
int UPCGTexture2DSingleBaseData::GetTextureSlice() const
```

AST · строки 107–107

```
107 Возвращает 0
```

<a id="sym-574455"></a>

## UPCGTexture2DSingleBaseData::RequestCPUReadback

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 110 · prototype

```
bool UPCGTexture2DSingleBaseData::RequestCPUReadback()
```

Явное объявление · строки 110–110

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-574456"></a>

## UPCGTexture2DSingleBaseData::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 111 · prototype

```
UE_API const UPCGBasePointData * UPCGTexture2DSingleBaseData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564802)

<a id="sym-574457"></a>

## UPCGTexture2DSingleBaseData::GetDensityFunctionEquivalent

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 115 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API EPCGTextureDensityFunction UPCGTexture2DSingleBaseData::GetDensityFunctionEquivalent() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564796)

<a id="sym-574458"></a>

## UPCGTexture2DSingleBaseData::SetDensityFunctionEquivalent

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 118 · prototype

```
UE_API void UPCGTexture2DSingleBaseData::SetDensityFunctionEquivalent(EPCGTextureDensityFunction DensityFunction)
```

[Разбор связанной реализации](symbols-0565.md#sym-564797)

<a id="sym-574459"></a>

## UPCGTexture2DSingleBaseData::CopyBaseTextureData

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 179 · prototype

```
UE_API void UPCGTexture2DSingleBaseData::CopyBaseTextureData(UPCGTexture2DSingleBaseData * NewTextureData) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564811)

<a id="sym-574460"></a>

## UPCGTexture2DSingleBaseData::GetTextureSize

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 184 · function

```
FIntPoint UPCGTexture2DSingleBaseData::GetTextureSize() const
```

Возвращает результат GetResolution без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает GetResolution()
```

<a id="sym-574461"></a>

## UPCGTexture2DSingleBaseData::GetTextureFormat

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 186 · function

```
EPixelFormat UPCGTexture2DSingleBaseData::GetTextureFormat() const
```

AST · строки 186–186

```
186 Возвращает Format
```

<a id="sym-574462"></a>

## UPCGTextureData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 212 · prototype

```
bool UPCGTextureData::Initialize(UTexture * InTexture,uint32 InTextureIndex,const FTransform & InTransform,bool bCreateCPUDuplicateEditorOnly=false)
```

[Разбор связанной реализации](symbols-0565.md#sym-564815)

Комментарий исходника

```
Initialize this data. CPU readback is always deferred, it will be triggered lazily when a downstream consumer needs CPU data.
Can depend on async texture operations. Should be polled until it returns true signaling completion,
and then IsSuccessfullyInitialized() is used to verify the initialization was successful and data is ready to use.
```

<a id="sym-574463"></a>

## UPCGTextureData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 213 · prototype

```
bool UPCGTextureData::Initialize(TRefCountPtr<IPooledRenderTarget> InTextureHandle,uint32 InTextureIndex,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0565.md#sym-564817)

<a id="sym-574464"></a>

## UPCGTextureData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 216 · prototype

```
bool UPCGTextureData::Initialize(UTexture * InTexture,uint32 InTextureIndex,const FTransform & InTransform,bool bCreateCPUDuplicateEditorOnly,bool bInSkipReadbackToCPU)
```

[Разбор связанной реализации](symbols-0565.md#sym-564816)

<a id="sym-574465"></a>

## UPCGTextureData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 218 · prototype

```
bool UPCGTextureData::Initialize(TRefCountPtr<IPooledRenderTarget> InTextureHandle,uint32 InTextureIndex,const FTransform & InTransform,bool bInSkipReadbackToCPU)
```

[Разбор связанной реализации](symbols-0565.md#sym-564818)

<a id="sym-574466"></a>

## UPCGTextureData::RequestCPUReadback

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 221 · prototype

```
UE_API bool UPCGTextureData::RequestCPUReadback()
```

[Разбор связанной реализации](symbols-0565.md#sym-564827)

Комментарий исходника

```
~Begin UPCGTexture2DSingleBaseData interface
```

<a id="sym-574467"></a>

## UPCGTextureData::IsSuccessfullyInitialized

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 225 · function

```
bool UPCGTextureData::IsSuccessfullyInitialized() const
```

AST · строки 225–225

```
225 Возвращает bSuccessfullyInitialized
```

<a id="sym-574468"></a>

## UPCGTextureData::GetTextureResourceType

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 227 · function

```
EPCGTextureResourceType UPCGTextureData::GetTextureResourceType() const
```

AST · строки 227–227

```
227 Возвращает ResourceType
```

<a id="sym-574469"></a>

## UPCGTextureData::GetResourceSizeEx

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 230 · prototype

```
void UPCGTextureData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0565.md#sym-564820)

Комментарий исходника

```
~Begin UObject Interface
```

<a id="sym-574470"></a>

## UPCGTextureData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 234 · prototype

```
UPCGTextureData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoTexture2D)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-574471"></a>

## UPCGTextureData::IsCacheable

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 236 · function

```
bool UPCGTextureData::IsCacheable() const
```

AST · строки 236–236

```
236 Возвращает Super::IsCacheable() && ResourceType != EPCGTextureResourceType::ExportedTexture
```

<a id="sym-574472"></a>

## UPCGTextureData::ReleaseTransientResources

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 237 · function

```
void UPCGTextureData::ReleaseTransientResources(const TCHAR * InReason=nullptr)
```

Выполняет присваивание TextureHandle из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 237–237

```
237 Записывает в TextureHandle значение nullptr
```

<a id="sym-574473"></a>

## UPCGTextureData::GetTexture

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 241 · function

```
UTexture * UPCGTextureData::GetTexture() const
```

AST · строки 241–241

```
241 Возвращает Texture.IsValid() ? Texture.Get() : nullptr
```

<a id="sym-574474"></a>

## UPCGTextureData::GetTextureRHI

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 242 · prototype

```
FTextureRHIRef UPCGTextureData::GetTextureRHI() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564822)

<a id="sym-574475"></a>

## UPCGTextureData::GetRefCountedTexture

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 243 · function

```
TRefCountPtr<IPooledRenderTarget> UPCGTextureData::GetRefCountedTexture() const
```

AST · строки 243–243

```
243 Возвращает TextureHandle
```

<a id="sym-574476"></a>

## UPCGTextureData::GetTextureSlice

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 244 · function

```
int UPCGTextureData::GetTextureSlice() const
```

AST · строки 244–244

```
244 Возвращает TextureIndex
```

<a id="sym-574477"></a>

## UPCGTextureData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 249 · prototype

```
UPCGSpatialData * UPCGTextureData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564823)

<a id="sym-574478"></a>

## UPCGTextureData::InitializeInternal

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 252 · prototype

```
void UPCGTextureData::InitializeInternal(UTexture * InTexture,uint32 InTextureIndex,const FTransform & InTransform,bool * bOutInitializeDone,bool bCreateCPUDuplicateEditorOnly)
```

[Разбор связанной реализации](symbols-0565.md#sym-564813)

<a id="sym-574479"></a>

## UPCGTextureData::TryReadbackFromCPUTexture

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 256 · prototype

```
TOptional<bool> UPCGTextureData::TryReadbackFromCPUTexture()
```

[Разбор связанной реализации](symbols-0565.md#sym-564824)

Комментарий исходника

```
Attempts to populate ColorData directly from a CPU-accessible texture. Unset while waiting, true on success, false if path does not apply.
```

<a id="sym-574480"></a>

## UPCGTextureData::DispatchReadbackFromGPU

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 259 · prototype

```
bool UPCGTextureData::DispatchReadbackFromGPU()
```

[Разбор связанной реализации](symbols-0565.md#sym-564825)

Комментарий исходника

```
Dispatch async GPU readback to populate ColorData. Returns false if readback is in-flight.
```

<a id="sym-574481"></a>

## UPCGTextureData::TryReadbackFromTextureBulkData

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 263 · prototype

```
TOptional<bool> UPCGTextureData::TryReadbackFromTextureBulkData()
```

[Разбор связанной реализации](symbols-0565.md#sym-564828)

Комментарий исходника

```
Attempts to populate ColorData from a CPU-accessible texture (or its duplicate) via direct BulkData access. Unset while waiting, true on success, false if path does not apply.
```

<a id="sym-574482"></a>

## UPCGTextureData::PrepareCPUDuplicateTexture

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 266 · prototype

```
bool UPCGTextureData::PrepareCPUDuplicateTexture()
```

[Разбор связанной реализации](symbols-0565.md#sym-564829)

Комментарий исходника

```
Sets up the CPU-accessible duplicate texture used by bCreateCPUDuplicateEditorOnly. Returns true when prep is complete.
```

<a id="sym-574483"></a>

## UPCGBaseTextureData::UPCGBaseTextureData

Plugins/PCG/Source/PCG/Public/Data/PCGTextureData.h, строка 306 · function

```
UPCGBaseTextureData::UPCGBaseTextureData()
```

AST · строки 306–306

```
306 Пустое тело функции.
```

<a id="sym-574484"></a>

## FPCGInteractiveToolWorkingBaseData::FPCGInteractiveToolWorkingBaseData

Plugins/PCG/Source/PCG/Public/Data/PCGToolData.h, строка 22 · prototype

```
FPCGInteractiveToolWorkingBaseData::FPCGInteractiveToolWorkingBaseData()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-574485"></a>

## FPCGInteractiveToolWorkingBaseData::~FPCGInteractiveToolWorkingBaseData

Plugins/PCG/Source/PCG/Public/Data/PCGToolData.h, строка 23 · prototype

```
FPCGInteractiveToolWorkingBaseData::~FPCGInteractiveToolWorkingBaseData()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-574486"></a>

## FPCGInteractiveToolWorkingBaseData::GetWorkingDataIdentifier

Plugins/PCG/Source/PCG/Public/Data/PCGToolData.h, строка 25 · prototype

```
FName FPCGInteractiveToolWorkingBaseData::GetWorkingDataIdentifier() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564830)

<a id="sym-574487"></a>

## FPCGGraphToolData::FPCGGraphToolData

Plugins/PCG/Source/PCG/Public/Data/PCGToolData.h, строка 56 · prototype

```
FPCGGraphToolData::FPCGGraphToolData()
```

[Разбор связанной реализации](symbols-0565.md#sym-564831)

<a id="sym-574488"></a>

## FPCGGraphToolData::~FPCGGraphToolData

Plugins/PCG/Source/PCG/Public/Data/PCGToolData.h, строка 57 · prototype

```
FPCGGraphToolData::~FPCGGraphToolData()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-574489"></a>

## FPCGGraphToolData::ApplyOverrides

Plugins/PCG/Source/PCG/Public/Data/PCGToolData.h, строка 77 · function

```
void FPCGGraphToolData::ApplyOverrides(const FPCGGraphInstanceToolDataOverrides & Overrides)
```

AST · строки 77–93

```
80 Если (Overrides.DisplayName.IsEmpty())
82   Записывает в DisplayName значение Overrides.DisplayName
86 Если (Overrides.Tooltip.IsEmpty())
88   Записывает в Tooltip значение Overrides.Tooltip
92 Записывает в bIsPreset значение Overrides.bIsPreset
```

<a id="sym-574490"></a>

## FPCGInteractiveToolDataContainer::FPCGInteractiveToolDataContainer

Plugins/PCG/Source/PCG/Public/Data/PCGToolData.h, строка 101 · prototype

```
FPCGInteractiveToolDataContainer::FPCGInteractiveToolDataContainer()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-574491"></a>

## FPCGInteractiveToolDataContainer::~FPCGInteractiveToolDataContainer

Plugins/PCG/Source/PCG/Public/Data/PCGToolData.h, строка 102 · prototype

```
FPCGInteractiveToolDataContainer::~FPCGInteractiveToolDataContainer()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-574492"></a>

## FPCGInteractiveToolDataContainer::FindToolDataStruct

Plugins/PCG/Source/PCG/Public/Data/PCGToolData.h, строка 104 · prototype

```
const TInstancedStruct<FPCGInteractiveToolWorkingBaseData> * FPCGInteractiveToolDataContainer::FindToolDataStruct(FName WorkingDataIdentifier) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564832)

<a id="sym-574493"></a>

## FPCGInteractiveToolDataContainer::FindMutableToolDataStruct

Plugins/PCG/Source/PCG/Public/Data/PCGToolData.h, строка 105 · prototype

```
TInstancedStruct<FPCGInteractiveToolWorkingBaseData> * FPCGInteractiveToolDataContainer::FindMutableToolDataStruct(FName WorkingDataIdentifier)
```

[Разбор связанной реализации](symbols-0565.md#sym-564833)

<a id="sym-574494"></a>

## FPCGInteractiveToolDataContainer::RemoveToolData

Plugins/PCG/Source/PCG/Public/Data/PCGToolData.h, строка 109 · prototype

```
int32 FPCGInteractiveToolDataContainer::RemoveToolData(FName WorkingDataIdentifier)
```

[Разбор связанной реализации](symbols-0565.md#sym-564834)

Комментарий исходника

```
Removes all Tool Data with a given Working Data Identifier.
 @returns number of elements removed. Should generally not be more than 1.
```

<a id="sym-574495"></a>

## FPCGInteractiveToolDataContainer::GetTypedWorkingData

Plugins/PCG/Source/PCG/Public/Data/PCGToolData.h, строка 112 · function

```
const T * FPCGInteractiveToolDataContainer::GetTypedWorkingData(FName WorkingDataIdentifier=NAME_None) const
```

AST · строки 112–125

```
114 Операция — static_assert(TIsDerivedFrom<T, FPCGInteractiveToolWorkingBaseData>::IsDerived, "T needs to be derived from FPCGInteractiveToolWorkingBaseData.");
116 Если (const TInstancedStruct<FPCGInteractiveToolWorkingBaseData>* Data = FindToolDataStruct(WorkingDataIdentifier))
118   Если (Data->IsValid() && Data->GetScriptStruct()->IsChildOf(T::StaticStruct()))
120     Возвращает Data->GetPtr<T>()
124 Возвращает nullptr
```

<a id="sym-574496"></a>

## FPCGInteractiveToolDataContainer::GetMutableTypedWorkingData

Plugins/PCG/Source/PCG/Public/Data/PCGToolData.h, строка 128 · function

```
T * FPCGInteractiveToolDataContainer::GetMutableTypedWorkingData(FName WorkingDataIdentifier=NAME_None)
```

AST · строки 128–141

```
130 Операция — static_assert(TIsDerivedFrom<T, FPCGInteractiveToolWorkingBaseData>::IsDerived, "T needs to be derived from FPCGInteractiveToolWorkingBaseData.");
132 Если (TInstancedStruct<FPCGInteractiveToolWorkingBaseData>* Data = FindMutableToolDataStruct(WorkingDataIdentifier))
134   Если (Data->IsValid() && Data->GetScriptStruct()->IsChildOf(T::StaticStruct()))
136     Возвращает Data->GetMutablePtr<T>()
140 Возвращает nullptr
```

<a id="sym-574497"></a>

## UPCGUnionData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 33 · prototype

```
UE_API void UPCGUnionData::Initialize(const UPCGSpatialData * InA,const UPCGSpatialData * InB)
```

[Разбор связанной реализации](symbols-0565.md#sym-564837)

<a id="sym-574498"></a>

## UPCGUnionData::AddData

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 36 · prototype

```
UE_API void UPCGUnionData::AddData(const UPCGSpatialData * InData)
```

[Разбор связанной реализации](symbols-0565.md#sym-564838)

<a id="sym-574499"></a>

## UPCGUnionData::SetType

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 38 · function

```
void UPCGUnionData::SetType(EPCGUnionType InUnionType)
```

Выполняет присваивание UnionType из InUnionType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в UnionType значение InUnionType
```

<a id="sym-574500"></a>

## UPCGUnionData::SetDensityFunction

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 39 · function

```
void UPCGUnionData::SetDensityFunction(EPCGUnionDensityFunction InDensityFunction)
```

Выполняет присваивание DensityFunction из InDensityFunction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в DensityFunction значение InDensityFunction
```

<a id="sym-574501"></a>

## UPCGUnionData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 42 · prototype

```
UPCGUnionData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoComposite)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-574502"></a>

## UPCGUnionData::ComputeCrc

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 46 · prototype

```
UE_API FPCGCrc UPCGUnionData::ComputeCrc(bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564840)

<a id="sym-574503"></a>

## UPCGUnionData::AddToCrc

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 47 · prototype

```
UE_API void UPCGUnionData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564841)

<a id="sym-574504"></a>

## UPCGUnionData::GetDimension

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 52 · prototype

```
UE_API int UPCGUnionData::GetDimension() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564842)

Комментарий исходника

```
~Begin UPCGSpatialData interface
```

<a id="sym-574505"></a>

## UPCGUnionData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 53 · prototype

```
UE_API FBox UPCGUnionData::GetBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564843)

<a id="sym-574506"></a>

## UPCGUnionData::GetStrictBounds

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 54 · prototype

```
UE_API FBox UPCGUnionData::GetStrictBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564844)

<a id="sym-574507"></a>

## UPCGUnionData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 55 · prototype

```
UE_API bool UPCGUnionData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564845)

<a id="sym-574508"></a>

## UPCGUnionData::HasNonTrivialTransform

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 56 · prototype

```
UE_API bool UPCGUnionData::HasNonTrivialTransform() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564846)

<a id="sym-574509"></a>

## UPCGUnionData::FindFirstConcreteShapeFromNetwork

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 57 · prototype

```
UE_API const UPCGSpatialData * UPCGUnionData::FindFirstConcreteShapeFromNetwork() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564847)

<a id="sym-574510"></a>

## UPCGUnionData::InitializeTargetMetadata

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 58 · prototype

```
UE_API void UPCGUnionData::InitializeTargetMetadata(const FPCGInitializeFromDataParams & InParams,UPCGMetadata * MetadataToInitialize) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564861)

<a id="sym-574511"></a>

## UPCGUnionData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 60 · prototype

```
UE_API UPCGSpatialData * UPCGUnionData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564860)

<a id="sym-574512"></a>

## UPCGUnionData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 65 · prototype

```
UE_API const UPCGPointData * UPCGUnionData::CreatePointData(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564848)

Комментарий исходника

```
~Begin UPCGSpatialDataWithPointCache interface
```

<a id="sym-574513"></a>

## UPCGUnionData::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 66 · prototype

```
UE_API const UPCGPointArrayData * UPCGUnionData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564850)

<a id="sym-574514"></a>

## UPCGUnionData::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 92 · prototype

```
UE_API const UPCGBasePointData * UPCGUnionData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass,TFunctionRef<const UPCGBasePointData * (FPCGContext *,const UPCGSpatialData *)> ToPointDataFunc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564852)

<a id="sym-574515"></a>

## UPCGUnionData::CreateSequentialPointData

Plugins/PCG/Source/PCG/Public/Data/PCGUnionData.h, строка 93 · prototype

```
UE_API void UPCGUnionData::CreateSequentialPointData(FPCGContext * Context,TArray<const UPCGSpatialData * > & DataRawPtr,TArray<const UPCGMetadata * > & InputMetadatas,UPCGBasePointData * PointData,UPCGMetadata * OutMetadata,bool bLeftToRight,TFunctionRef<const UPCGBasePointData * (FPCGContext *,const UPCGSpatialData *)> ToPointDataFunc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564853)

<a id="sym-574516"></a>

## UPCGUserParametersData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGUserParametersData.h, строка 26 · function

```
UPCGUserParametersData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoOther)
```

Передаёт управление AddUIDToCrc с аргументами Ar. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 26–29

```
29 Вызывает AddUIDToCrc(Ar)
```

<a id="sym-574517"></a>

## UPCGVirtualTextureData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGVirtualTextureData.h, строка 26 · prototype

```
void UPCGVirtualTextureData::Initialize(const URuntimeVirtualTextureComponent * InVirtualTextureComponent)
```

Реализация для этой записи пока не установлена.

<a id="sym-574518"></a>

## UPCGVirtualTextureData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGVirtualTextureData.h, строка 29 · function

```
UPCGVirtualTextureData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoVirtualTexture)
```

Возвращает результат FBox с аргументами EForceInit::ForceInit. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 29–33

```
33 Возвращает FBox(EForceInit::ForceInit)
```

<a id="sym-574519"></a>

## UPCGVirtualTextureData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGVirtualTextureData.h, строка 34 · function

```
bool UPCGVirtualTextureData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-574520"></a>

## UPCGVirtualTextureData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGVirtualTextureData.h, строка 36 · prototype

```
UPCGSpatialData * UPCGVirtualTextureData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564863)

<a id="sym-574521"></a>

## UPCGVirtualTextureData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGVirtualTextureData.h, строка 41 · prototype

```
const UPCGPointData * UPCGVirtualTextureData::CreatePointData(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564864)

Комментарий исходника

```
~Begin UPCGSpatialDataWithPointCache interface
```

<a id="sym-574522"></a>

## UPCGVirtualTextureData::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGVirtualTextureData.h, строка 42 · prototype

```
const UPCGPointArrayData * UPCGVirtualTextureData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564865)

<a id="sym-574523"></a>

## UPCGVirtualTextureData::GetRuntimeVirtualTexture

Plugins/PCG/Source/PCG/Public/Data/PCGVirtualTextureData.h, строка 45 · function

```
TObjectPtr<const URuntimeVirtualTexture> UPCGVirtualTextureData::GetRuntimeVirtualTexture() const
```

AST · строки 45–45

```
45 Возвращает RuntimeVirtualTexture
```

<a id="sym-574524"></a>

## UPCGVolumeData::~UPCGVolumeData

Plugins/PCG/Source/PCG/Public/Data/PCGVolumeData.h, строка 30 · prototype

```
UE_API UPCGVolumeData::~UPCGVolumeData()
```

Реализация для этой записи пока не установлена.

<a id="sym-574525"></a>

## UPCGVolumeData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGVolumeData.h, строка 31 · prototype

```
UE_API void UPCGVolumeData::Initialize(AVolume * InVolume)
```

[Разбор связанной реализации](symbols-0565.md#sym-564868)

<a id="sym-574526"></a>

## UPCGVolumeData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGVolumeData.h, строка 32 · prototype

```
UE_API void UPCGVolumeData::Initialize(const FBox & InBounds)
```

[Разбор связанной реализации](symbols-0565.md#sym-564870)

<a id="sym-574527"></a>

## UPCGVolumeData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/PCGVolumeData.h, строка 35 · prototype

```
UPCGVolumeData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoVolume)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-574528"></a>

## UPCGVolumeData::GetDimension

Plugins/PCG/Source/PCG/Public/Data/PCGVolumeData.h, строка 40 · function

```
int UPCGVolumeData::GetDimension() const
```

AST · строки 40–40

```
40 Возвращает 3
```

<a id="sym-574529"></a>

## UPCGVolumeData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGVolumeData.h, строка 41 · prototype

```
UE_API FBox UPCGVolumeData::GetBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564873)

<a id="sym-574530"></a>

## UPCGVolumeData::GetStrictBounds

Plugins/PCG/Source/PCG/Public/Data/PCGVolumeData.h, строка 42 · prototype

```
UE_API FBox UPCGVolumeData::GetStrictBounds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564874)

<a id="sym-574531"></a>

## UPCGVolumeData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGVolumeData.h, строка 43 · prototype

```
UE_API bool UPCGVolumeData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564878)

<a id="sym-574532"></a>

## UPCGVolumeData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGVolumeData.h, строка 47 · prototype

```
UE_API UPCGSpatialData * UPCGVolumeData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564880)

<a id="sym-574533"></a>

## UPCGVolumeData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGVolumeData.h, строка 52 · prototype

```
UE_API const UPCGPointData * UPCGVolumeData::CreatePointData(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564875)

Комментарий исходника

```
~Begin UPCGSpatialDataWithPointCache interface
```

<a id="sym-574534"></a>

## UPCGVolumeData::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGVolumeData.h, строка 53 · prototype

```
UE_API const UPCGPointArrayData * UPCGVolumeData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564876)

<a id="sym-574535"></a>

## UPCGVolumeData::GetVolumeActor

Plugins/PCG/Source/PCG/Public/Data/PCGVolumeData.h, строка 56 · function

```
TWeakObjectPtr<AVolume> UPCGVolumeData::GetVolumeActor() const
```

AST · строки 56–56

```
56 Возвращает Volume
```

<a id="sym-574536"></a>

## UPCGVolumeData::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGVolumeData.h, строка 62 · prototype

```
UE_API const UPCGBasePointData * UPCGVolumeData::CreateBasePointData(FPCGContext * Context,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564877)

<a id="sym-574537"></a>

## UPCGVolumeData::CopyBaseVolumeData

Plugins/PCG/Source/PCG/Public/Data/PCGVolumeData.h, строка 65 · prototype

```
UE_API void UPCGVolumeData::CopyBaseVolumeData(UPCGVolumeData * NewVolumeData) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564879)

<a id="sym-574538"></a>

## UPCGVolumeData::ReleaseInternalBodyInstance

Plugins/PCG/Source/PCG/Public/Data/PCGVolumeData.h, строка 66 · prototype

```
UE_API void UPCGVolumeData::ReleaseInternalBodyInstance()
```

[Разбор связанной реализации](symbols-0565.md#sym-564867)

<a id="sym-574539"></a>

## UPCGVolumeData::SetupVolumeBodyInstance

Plugins/PCG/Source/PCG/Public/Data/PCGVolumeData.h, строка 67 · prototype

```
UE_API void UPCGVolumeData::SetupVolumeBodyInstance()
```

[Разбор связанной реализации](symbols-0565.md#sym-564869)

<a id="sym-574540"></a>

## FPCGWorldCommonQueryParams::CommonPostLoad

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 66 · prototype

```
void FPCGWorldCommonQueryParams::CommonPostLoad()
```

[Разбор связанной реализации](symbols-0565.md#sym-564895)

<a id="sym-574541"></a>

## FPCGWorldCommonQueryParams::AddFilterPinIfNeeded

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 122 · prototype

```
void FPCGWorldCommonQueryParams::AddFilterPinIfNeeded(TArray<FPCGPinProperties> & PinProperties) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564883)

Комментарий исходника

```
Utility function to add a filter pin with the right label and tooltip to the pin properties.
```

<a id="sym-574542"></a>

## FPCGWorldCommonQueryParams::ExtractObjectFiltersIfNeeded

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 125 · prototype

```
bool FPCGWorldCommonQueryParams::ExtractObjectFiltersIfNeeded(const UPCGData * InData,TArray<FSoftObjectPath> & OutArray,FPCGContext * InContext=nullptr) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564888)

Комментарий исходника

```
Utility function to extract the Object Filters from the incoming data using the selector in this struct. Return true if the extraction succeeded.
```

<a id="sym-574543"></a>

## FPCGWorldCommonQueryParams::ExtractLoadedObjectFiltersIfNeeded

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 128 · prototype

```
bool FPCGWorldCommonQueryParams::ExtractLoadedObjectFiltersIfNeeded(const UPCGData * InData,TSet<FObjectKey> & OutSet,FPCGContext * InContext=nullptr) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564889)

Комментарий исходника

```
Utility function to extract the Object Filters (from loaded actors)  from the incoming data using the selector in this struct. Return true if the extraction succeeded.
```

<a id="sym-574544"></a>

## FPCGWorldCommonQueryParams::ExtractActorFiltersIfNeeded

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 131 · prototype

```
bool FPCGWorldCommonQueryParams::ExtractActorFiltersIfNeeded(const UPCGData * InData,TArray<TSoftObjectPtr<AActor>> & OutArray,FPCGContext * InContext=nullptr) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564884)

<a id="sym-574545"></a>

## FPCGWorldCommonQueryParams::ExtractLoadedActorFiltersIfNeeded

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 134 · prototype

```
bool FPCGWorldCommonQueryParams::ExtractLoadedActorFiltersIfNeeded(const UPCGData * InData,TSet<TObjectKey<AActor>> & OutSet,FPCGContext * InContext=nullptr) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564886)

<a id="sym-574546"></a>

## FPCGWorldCommonQueryParams::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 138 · prototype

```
void FPCGWorldCommonQueryParams::Initialize()
```

[Разбор связанной реализации](symbols-0565.md#sym-564891)

Комментарий исходника

```
Sets up the data we need to efficiently perform the queries
```

<a id="sym-574547"></a>

## FPCGWorldRaycastQueryParams::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 146 · prototype

```
void FPCGWorldRaycastQueryParams::Initialize()
```

[Разбор связанной реализации](symbols-0565.md#sym-564893)

<a id="sym-574548"></a>

## FPCGWorldRaycastQueryParams::PostSerialize

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 147 · prototype

```
void FPCGWorldRaycastQueryParams::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0565.md#sym-564896)

<a id="sym-574549"></a>

## FPCGWorldRaycastQueryParams::ToCollisionQuery

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 222 · function

```
FCollisionQueryParams FPCGWorldRaycastQueryParams::ToCollisionQuery() const
```

AST · строки 222–236

```
224 Объявляет — FCollisionQueryParams Params;
225 Записывает в Params.bTraceComplex значение bTraceComplex
226 Записывает в Params.bReturnPhysicalMaterial значение bGetReferenceToPhysicalMaterial
228 Записывает в Params.bReturnFaceIndex значение bGetFaceIndex || bGetUVCoords || bGetSectionIndex || bGetRenderMaterialIndex || bGetReferenceToRenderMaterial
235 Возвращает Params
```

<a id="sym-574550"></a>

## FPCGWorldVolumetricQueryParams::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 253 · prototype

```
void FPCGWorldVolumetricQueryParams::Initialize()
```

[Разбор связанной реализации](symbols-0565.md#sym-564892)

<a id="sym-574551"></a>

## FPCGWorldVolumetricQueryParams::PostSerialize

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 254 · prototype

```
void FPCGWorldVolumetricQueryParams::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0565.md#sym-564897)

<a id="sym-574552"></a>

## FPCGWorldRayHitQueryParams::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 275 · prototype

```
void FPCGWorldRayHitQueryParams::Initialize()
```

[Разбор связанной реализации](symbols-0565.md#sym-564894)

<a id="sym-574553"></a>

## FPCGWorldRayHitQueryParams::PostSerialize

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 276 · prototype

```
void FPCGWorldRayHitQueryParams::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0565.md#sym-564898)

<a id="sym-574554"></a>

## FPCGWorldQueryActorFilterCache::GetCachedFilterActors

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 311 · function

```
const TSet<TObjectKey<AActor>> & FPCGWorldQueryActorFilterCache::GetCachedFilterActors() const
```

Границы Ctags · строки 311–311

```
311 Возвращает CachedFilterActors
```

<a id="sym-574555"></a>

## FPCGWorldQueryActorFilterCache::GetFilterActorsMutable

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 312 · function

```
TArray<TSoftObjectPtr<AActor>> & FPCGWorldQueryActorFilterCache::GetFilterActorsMutable()
```

Границы Ctags · строки 312–312

```
312 Записывает в CachedFilterActorsDirty значение true
312 Возвращает FilterActors_DEPRECATED
```

<a id="sym-574556"></a>

## FPCGWorldQueryActorFilterCache::GetFilterActorsConst

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 313 · function

```
const TArray<TSoftObjectPtr<AActor>> & FPCGWorldQueryActorFilterCache::GetFilterActorsConst() const
```

Границы Ctags · строки 313–313

```
313 Возвращает FilterActors_DEPRECATED
```

<a id="sym-574557"></a>

## UPCGWorldVolumetricData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 345 · prototype

```
void UPCGWorldVolumetricData::Initialize(IPCGGraphExecutionSource * InOriginatingSource,const FBox & InBounds=FBox (EForceInit::ForceInit))
```

[Разбор связанной реализации](symbols-0565.md#sym-564899)

<a id="sym-574558"></a>

## UPCGWorldVolumetricData::GetOriginatingSource

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 347 · prototype

```
IPCGGraphExecutionSource * UPCGWorldVolumetricData::GetOriginatingSource() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564900)

<a id="sym-574559"></a>

## UPCGWorldVolumetricData::SetOriginatingSource

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 348 · prototype

```
void UPCGWorldVolumetricData::SetOriginatingSource(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0565.md#sym-564902)

<a id="sym-574560"></a>

## UPCGWorldVolumetricData::GetWorld

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 349 · prototype

```
UWorld * UPCGWorldVolumetricData::GetWorld() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564901)

<a id="sym-574561"></a>

## UPCGWorldVolumetricData::GetMutableFilteredObjects

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 351 · function

```
TArray<FSoftObjectPath> & UPCGWorldVolumetricData::GetMutableFilteredObjects()
```

Границы Ctags · строки 351–351

```
351 Записывает в CachedFilteredObjectsDirty значение true
351 Возвращает FilteredObjects
```

<a id="sym-574562"></a>

## UPCGWorldVolumetricData::GetConstFilteredObjects

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 352 · function

```
const TArray<FSoftObjectPath> & UPCGWorldVolumetricData::GetConstFilteredObjects() const
```

Границы Ctags · строки 352–352

```
352 Возвращает FilteredObjects
```

<a id="sym-574563"></a>

## UPCGWorldVolumetricData::GetCachedFilteredObjects

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 353 · prototype

```
const TSet<FObjectKey> & UPCGWorldVolumetricData::GetCachedFilteredObjects() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564903)

<a id="sym-574564"></a>

## UPCGWorldVolumetricData::PostLoad

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 356 · prototype

```
void UPCGWorldVolumetricData::PostLoad()
```

[Разбор связанной реализации](symbols-0565.md#sym-564905)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-574565"></a>

## UPCGWorldVolumetricData::IsBounded

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 360 · function

```
bool UPCGWorldVolumetricData::IsBounded() const
```

AST · строки 360–360

```
360 Возвращает !!Bounds.IsValid
```

<a id="sym-574566"></a>

## UPCGWorldVolumetricData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 361 · prototype

```
bool UPCGWorldVolumetricData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564907)

<a id="sym-574567"></a>

## UPCGWorldVolumetricData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 365 · prototype

```
UPCGSpatialData * UPCGWorldVolumetricData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564911)

<a id="sym-574568"></a>

## UPCGWorldVolumetricData::SupportsBoundedPointData

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 370 · function

```
bool UPCGWorldVolumetricData::SupportsBoundedPointData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 370–370

```
370 Возвращает true
```

<a id="sym-574569"></a>

## UPCGWorldVolumetricData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 371 · function

```
const UPCGPointData * UPCGWorldVolumetricData::CreatePointData(FPCGContext * Context) const
```

AST · строки 371–371

```
371 Возвращает CreatePointData(Context, FBox(EForceInit::ForceInit))
```

<a id="sym-574570"></a>

## UPCGWorldVolumetricData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 372 · prototype

```
const UPCGPointData * UPCGWorldVolumetricData::CreatePointData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564908)

<a id="sym-574571"></a>

## UPCGWorldVolumetricData::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 373 · prototype

```
const UPCGPointArrayData * UPCGWorldVolumetricData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564909)

<a id="sym-574572"></a>

## UPCGWorldVolumetricData::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 376 · prototype

```
const UPCGBasePointData * UPCGWorldVolumetricData::CreateBasePointData(FPCGContext * Context,const FBox & InBounds,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564910)

<a id="sym-574573"></a>

## UPCGWorldVolumetricData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 396 · function

```
void UPCGWorldVolumetricData::Initialize(UWorld * InWorld,const FBox & InBounds=FBox (EForceInit::ForceInit))
```

AST · строки 396–396

```
396 Пустое тело функции.
```

<a id="sym-574574"></a>

## UPCGWorldRayHitData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 420 · prototype

```
void UPCGWorldRayHitData::Initialize(IPCGGraphExecutionSource * InExecutionSource,const FTransform & InTransform,const FBox & InBounds=FBox (EForceInit::ForceInit),const FBox & InLocalBounds=FBox (EForceInit::ForceInit))
```

[Разбор связанной реализации](symbols-0565.md#sym-564912)

<a id="sym-574575"></a>

## UPCGWorldRayHitData::GetOriginatingSource

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 422 · prototype

```
IPCGGraphExecutionSource * UPCGWorldRayHitData::GetOriginatingSource() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564913)

<a id="sym-574576"></a>

## UPCGWorldRayHitData::SetOriginatingSource

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 423 · prototype

```
void UPCGWorldRayHitData::SetOriginatingSource(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0565.md#sym-564915)

<a id="sym-574577"></a>

## UPCGWorldRayHitData::GetWorld

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 424 · prototype

```
UWorld * UPCGWorldRayHitData::GetWorld() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564914)

<a id="sym-574578"></a>

## UPCGWorldRayHitData::GetMutableFilteredObjects

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 426 · function

```
TArray<FSoftObjectPath> & UPCGWorldRayHitData::GetMutableFilteredObjects()
```

Границы Ctags · строки 426–426

```
426 Записывает в CachedFilteredObjectsDirty значение true
426 Возвращает FilteredObjects
```

<a id="sym-574579"></a>

## UPCGWorldRayHitData::GetConstFilteredObjects

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 427 · function

```
const TArray<FSoftObjectPath> & UPCGWorldRayHitData::GetConstFilteredObjects() const
```

Границы Ctags · строки 427–427

```
427 Возвращает FilteredObjects
```

<a id="sym-574580"></a>

## UPCGWorldRayHitData::GetCachedFilteredObjects

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 428 · prototype

```
const TSet<FObjectKey> & UPCGWorldRayHitData::GetCachedFilteredObjects() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564916)

<a id="sym-574581"></a>

## UPCGWorldRayHitData::PostLoad

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 431 · prototype

```
void UPCGWorldRayHitData::PostLoad()
```

[Разбор связанной реализации](symbols-0565.md#sym-564918)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-574582"></a>

## UPCGWorldRayHitData::AddToCrc

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 435 · prototype

```
void UPCGWorldRayHitData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564920)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-574583"></a>

## UPCGWorldRayHitData::GetBounds

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 439 · function

```
FBox UPCGWorldRayHitData::GetBounds() const
```

AST · строки 439–439

```
439 Возвращает Bounds
```

<a id="sym-574584"></a>

## UPCGWorldRayHitData::GetStrictBounds

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 440 · function

```
FBox UPCGWorldRayHitData::GetStrictBounds() const
```

AST · строки 440–440

```
440 Возвращает Bounds
```

<a id="sym-574585"></a>

## UPCGWorldRayHitData::IsBounded

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 441 · function

```
bool UPCGWorldRayHitData::IsBounded() const
```

AST · строки 441–441

```
441 Возвращает !!Bounds.IsValid
```

<a id="sym-574586"></a>

## UPCGWorldRayHitData::SamplePoint

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 442 · prototype

```
bool UPCGWorldRayHitData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564921)

<a id="sym-574587"></a>

## UPCGWorldRayHitData::HasNonTrivialTransform

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 443 · function

```
bool UPCGWorldRayHitData::HasNonTrivialTransform() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 443–443

```
443 Возвращает true
```

<a id="sym-574588"></a>

## UPCGWorldRayHitData::GetNormal

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 444 · function

```
FVector UPCGWorldRayHitData::GetNormal() const
```

AST · строки 444–444

```
444 Возвращает Transform.GetRotation().GetUpVector()
```

<a id="sym-574589"></a>

## UPCGWorldRayHitData::InitializeTargetMetadata

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 445 · prototype

```
void UPCGWorldRayHitData::InitializeTargetMetadata(const FPCGInitializeFromDataParams & InParams,UPCGMetadata * MetadataToInitialize) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564925)

<a id="sym-574590"></a>

## UPCGWorldRayHitData::CopyInternal

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 447 · prototype

```
UPCGSpatialData * UPCGWorldRayHitData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564926)

<a id="sym-574591"></a>

## UPCGWorldRayHitData::CreateBasePointData

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 450 · prototype

```
const UPCGBasePointData * UPCGWorldRayHitData::CreateBasePointData(FPCGContext * Context,const FBox & InBounds,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564924)

<a id="sym-574592"></a>

## UPCGWorldRayHitData::SupportsBoundedPointData

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 453 · function

```
bool UPCGWorldRayHitData::SupportsBoundedPointData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 453–453

```
453 Возвращает true
```

<a id="sym-574593"></a>

## UPCGWorldRayHitData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 454 · function

```
const UPCGPointData * UPCGWorldRayHitData::CreatePointData(FPCGContext * Context) const
```

AST · строки 454–454

```
454 Возвращает CreatePointData(Context, FBox(EForceInit::ForceInit))
```

<a id="sym-574594"></a>

## UPCGWorldRayHitData::CreatePointData

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 455 · prototype

```
const UPCGPointData * UPCGWorldRayHitData::CreatePointData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564922)

<a id="sym-574595"></a>

## UPCGWorldRayHitData::CreatePointArrayData

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 456 · prototype

```
const UPCGPointArrayData * UPCGWorldRayHitData::CreatePointArrayData(FPCGContext * Context,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564923)

<a id="sym-574596"></a>

## UPCGWorldRayHitData::Initialize

Plugins/PCG/Source/PCG/Public/Data/PCGWorldData.h, строка 487 · function

```
void UPCGWorldRayHitData::Initialize(UWorld * InWorld,const FTransform & InTransform,const FBox & InBounds=FBox (EForceInit::ForceInit),const FBox & InLocalBounds=FBox (EForceInit::ForceInit))
```

AST · строки 487–487

```
487 Пустое тело функции.
```

<a id="sym-574597"></a>

## FPCGActorMeshParsingContext::CreateTagAttributes

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataFunctionRegistryHelpers.h, строка 57 · prototype

```
UE_API void FPCGActorMeshParsingContext::CreateTagAttributes(AActor * InActor)
```

[Разбор связанной реализации](symbols-0565.md#sym-564927)

Комментарий исходника

```
Creates metadata attributes on PointMetadata for any of the actor's tags that are not yet
tracked in TagToAttributeMap, skipping any that would collide with pre-existing attribute pointers.
No-op if TagToAttributeMap or SanitizedAttributeNames are null.
```

<a id="sym-574598"></a>

## FPCGActorMeshParsingContext::ParseActorComponents

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataFunctionRegistryHelpers.h, строка 66 · prototype

```
UE_API int FPCGActorMeshParsingContext::ParseActorComponents(AActor * InActor)
```

[Разбор связанной реализации](symbols-0565.md#sym-564928)

Комментарий исходника

```
Parses the primitive components of InActor and writes points into PointData.
For UStaticMeshComponent/UInstancedStaticMeshComponent/USkinnedMeshComponent/UInstancedSkinnedMeshComponent, creates one point per mesh instance.
For other UPrimitiveComponent types (when bOnlyMeshComponents is false), creates a single
point at the component transform using the component's local bounds.
Returns the number of points added.
```

<a id="sym-574599"></a>

## FPCGDataTypeInfo::~FPCGDataTypeInfo

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 67 · prototype

```
FPCGDataTypeInfo::~FPCGDataTypeInfo()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-574600"></a>

## FPCGDataTypeInfo::AsId

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 69 · prototype

```
const FPCGDataTypeBaseId & FPCGDataTypeInfo::AsId()
```

[Разбор связанной реализации](symbols-0575.md#sym-574625)

<a id="sym-574601"></a>

## FPCGDataTypeInfo::GetStaticAssociatedClass

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 71 · prototype

```
TSubclassOf<UPCGData> FPCGDataTypeInfo::GetStaticAssociatedClass()
```

Реализация для этой записи пока не установлена.

<a id="sym-574602"></a>

## FPCGDataTypeInfo::GetAssociatedClass

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 72 · prototype

```
TSubclassOf<UPCGData> FPCGDataTypeInfo::GetAssociatedClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-574603"></a>

## FPCGDataTypeInfo::GetAssociatedLegacyType

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 74 · function

```
EPCGDataType FPCGDataTypeInfo::GetAssociatedLegacyType() const
```

AST · строки 74–74

```
74 Возвращает EPCGDataType::Any
```

<a id="sym-574604"></a>

## FPCGDataTypeInfo::GetStaticAssociatedLegacyType

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 75 · function

```
EPCGDataType FPCGDataTypeInfo::GetStaticAssociatedLegacyType()
```

AST · строки 75–75

```
75 Возвращает EPCGDataType::Any
```

<a id="sym-574605"></a>

## FPCGDataTypeInfo::IsCompatibleForSubtype

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 82 · function

```
EPCGDataTypeCompatibilityResult FPCGDataTypeInfo::IsCompatibleForSubtype(const FPCGDataTypeIdentifier & InType,const FPCGDataTypeIdentifier & OutType,FText * OptionalOutCompatibilityMessage=nullptr) const
```

AST · строки 82–82

```
82 Возвращает EPCGDataTypeCompatibilityResult::Compatible
```

<a id="sym-574606"></a>

## FPCGDataTypeInfo::SupportsConversionFrom

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 90 · prototype

```
bool FPCGDataTypeInfo::SupportsConversionFrom(const FPCGDataTypeIdentifier & InputType,const FPCGDataTypeIdentifier & ThisType,TSubclassOf<UPCGSettings> * OptionalOutConversionSettings=nullptr,FText * OptionalOutCompatibilityMessage=nullptr) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564934)

Комментарий исходника

```
Can be overriden by a type info to indicate if we can convert from InputType to ThisType.
Since we have a hierarchy of type, ThisType is by construction a child of the current type info ; But it can be a child and not the same type.
Can also return an optional simple conversion settings if the conversion is valid.
Can also provide a custom message to provide the user more information.
```

<a id="sym-574607"></a>

## FPCGDataTypeInfo::SupportsConversionTo

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 98 · prototype

```
bool FPCGDataTypeInfo::SupportsConversionTo(const FPCGDataTypeIdentifier & ThisType,const FPCGDataTypeIdentifier & OutputType,TSubclassOf<UPCGSettings> * OptionalOutConversionSettings=nullptr,FText * OptionalOutCompatibilityMessage=nullptr) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564935)

Комментарий исходника

```
Can be overriden by a type info to indicate if we can convert from ThisType to OutputType.
Since we have a hierarchy of type, ThisType is by construction a child of the current type info ; But it can be a child and not the same type.
Can also return an optional simple conversion settings if the conversion is valid.
Can also provide a custom message to provide the user more information.
```

<a id="sym-574608"></a>

## FPCGDataTypeInfo::AddConversionNodesFrom

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 101 · prototype

```
TOptional<TArray<UPCGNode * >> FPCGDataTypeInfo::AddConversionNodesFrom(const FPCGDataTypeIdentifier & InputType,const FPCGDataTypeIdentifier & ThisType,UPCGGraph * InGraph,UPCGPin * InUpstreamPin,UPCGPin * InDownstreamPin) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564936)

Комментарий исходника

```
If SupportsConversionFrom returns true, can provide a function to add conversion nodes. Returns an optional array of added nodes.
```

<a id="sym-574609"></a>

## FPCGDataTypeInfo::AddConversionNodesTo

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 104 · prototype

```
TOptional<TArray<UPCGNode * >> FPCGDataTypeInfo::AddConversionNodesTo(const FPCGDataTypeIdentifier & ThisType,const FPCGDataTypeIdentifier & OutputType,UPCGGraph * InGraph,UPCGPin * InUpstreamPin,UPCGPin * InDownstreamPin) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564937)

Комментарий исходника

```
If SupportsConversionTo returns true, can provide a function to add conversion nodes. Returns an optional array of added nodes.
```

<a id="sym-574610"></a>

## FPCGDataTypeInfo::GetSubtypeTooltip

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 108 · prototype

```
TOptional<FText> FPCGDataTypeInfo::GetSubtypeTooltip(const FPCGDataTypeIdentifier & ThisType) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564938)

Комментарий исходника

```
Can provide a custom tooltip for subtype that will be shown when hovering a pin of this type.
```

<a id="sym-574611"></a>

## FPCGDataTypeInfo::GetExtraTooltip

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 111 · prototype

```
TOptional<FText> FPCGDataTypeInfo::GetExtraTooltip(const FPCGDataTypeIdentifier & ThisType) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564939)

Комментарий исходника

```
Can provide a custom extra tooltip that will be shown when hovering a pin of this type.
```

<a id="sym-574612"></a>

## FPCGDataTypeInfo::Hidden

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 114 · prototype

```
bool FPCGDataTypeInfo::Hidden() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564940)

Комментарий исходника

```
If the type should be hidden to the user.
```

<a id="sym-574613"></a>

## FPCGDataTypeBaseId::FPCGDataTypeBaseId

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 128 · prototype

```
FPCGDataTypeBaseId::FPCGDataTypeBaseId(const UScriptStruct * InStruct=nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 136](symbols-0575.md#sym-574616)

<a id="sym-574614"></a>

## FPCGDataTypeBaseId::MakeFromLegacyType

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 130 · prototype

```
FPCGDataTypeBaseId FPCGDataTypeBaseId::MakeFromLegacyType(EPCGDataType LegacyType)
```

[Разбор связанной реализации](symbols-0565.md#sym-564941)

<a id="sym-574615"></a>

## FPCGDataTypeBaseId::AsLegacyType

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 131 · prototype

```
EPCGDataType FPCGDataTypeBaseId::AsLegacyType() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564942)

<a id="sym-574616"></a>

## FPCGDataTypeBaseId::Construct

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 134 · function

```
requires std::is_base_of_v<FPCGDataTypeInfo,T> FPCGDataTypeBaseId FPCGDataTypeBaseId::Construct()
```

AST · строки 134–137

```
136 Возвращает FPCGDataTypeBaseId(T::StaticStruct())
```

<a id="sym-574617"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 139 · function

```
uint32 GetTypeHash(const FPCGDataTypeBaseId & This)
```

Возвращает результат GetTypeHash с аргументами This.Struct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает GetTypeHash(This.Struct)
```

<a id="sym-574618"></a>

## FPCGDataTypeBaseId::operator ==

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 144 · function

```
bool FPCGDataTypeBaseId::operator ==(const FPCGDataTypeBaseId & Other) const
```

Результат определяет оператор == для левого операнда Struct и правого операнда Other.Struct.

AST · строки 144–147

```
146 Возвращает Struct == Other.Struct
```

<a id="sym-574619"></a>

## FPCGDataTypeBaseId::IsValid

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 149 · prototype

```
bool FPCGDataTypeBaseId::IsValid() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564931)

<a id="sym-574620"></a>

## FPCGDataTypeBaseId::IsChildOf

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 150 · prototype

```
bool FPCGDataTypeBaseId::IsChildOf(const FPCGDataTypeBaseId & Other) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564932)

<a id="sym-574621"></a>

## FPCGDataTypeBaseId::IsChildOf

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 153 · function

```
requires std::is_base_of_v<FPCGDataTypeInfo,T> bool FPCGDataTypeBaseId::IsChildOf() const
```

AST · строки 153–156

```
155 Возвращает IsChildOf(FPCGDataTypeBaseId(T::StaticStruct()))
```

<a id="sym-574622"></a>

## FPCGDataTypeBaseId::ToString

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 158 · prototype

```
FString FPCGDataTypeBaseId::ToString() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564933)

<a id="sym-574623"></a>

## FPCGDataTypeBaseId::GetStruct

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 160 · function

```
const UScriptStruct * FPCGDataTypeBaseId::GetStruct() const
```

AST · строки 160–160

```
160 Возвращает Struct
```

<a id="sym-574624"></a>

## FPCGDataTypeInfoOther::PCG_DECLARE_LEGACY_TYPE_INFO

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 172 · prototype

```
FPCGDataTypeInfoOther::PCG_DECLARE_LEGACY_TYPE_INFO(EPCGDataType::Other)
```

[Одноимённые определения макроса](macros.md#macro-1634)

<a id="sym-574625"></a>

## FPCGDataTypeInfo::AsId

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataType.h, строка 175 · function

```
const FPCGDataTypeBaseId & FPCGDataTypeInfo::AsId()
```

Границы Ctags · строки 175–179

```
177 Объявляет — static FPCGDataTypeBaseId Id(StaticStruct());
178 Возвращает Id
```

<a id="sym-574626"></a>

## PCGDataTypeCompatibilityResult::IsValid

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeCommon.h, строка 32 · function

```
bool PCGDataTypeCompatibilityResult::IsValid(const EPCGDataTypeCompatibilityResult Result)
```

AST · строки 32–37

```
34 Возвращает Result != EPCGDataTypeCompatibilityResult::NotCompatible && Result != EPCGDataTypeCompatibilityResult::UnknownType && Result != EPCGDataTypeCompatibilityResult::TypeCompatibleSubtypeNotCompatible
```

<a id="sym-574627"></a>

## FPCGDataTypeIdentifier::FPCGDataTypeIdentifier

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 34 · prototype

```
FPCGDataTypeIdentifier::FPCGDataTypeIdentifier()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-574628"></a>

## FPCGDataTypeIdentifier::FPCGDataTypeIdentifier

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 35 · prototype

```
FPCGDataTypeIdentifier::FPCGDataTypeIdentifier(const FPCGDataTypeIdentifier &)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-574629"></a>

## FPCGDataTypeIdentifier::FPCGDataTypeIdentifier

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 36 · prototype

```
FPCGDataTypeIdentifier::FPCGDataTypeIdentifier(FPCGDataTypeIdentifier &&)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-574630"></a>

## FPCGDataTypeIdentifier::operator =

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 37 · prototype

```
FPCGDataTypeIdentifier & FPCGDataTypeIdentifier::operator =(const FPCGDataTypeIdentifier &)
```

Явное объявление · строки 37–37

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-574631"></a>

## FPCGDataTypeIdentifier::operator =

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 38 · prototype

```
FPCGDataTypeIdentifier & FPCGDataTypeIdentifier::operator =(FPCGDataTypeIdentifier &&)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-574632"></a>

## FPCGDataTypeIdentifier::FPCGDataTypeIdentifier

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 43 · prototype

```
FPCGDataTypeIdentifier::FPCGDataTypeIdentifier(EPCGDataType LegacyType)
```

[Разбор связанной реализации](symbols-0565.md#sym-564948)

Комментарий исходника

```
Implicit to facilitate deprecation
```

<a id="sym-574633"></a>

## FPCGDataTypeIdentifier::FPCGDataTypeIdentifier

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 46 · prototype

```
FPCGDataTypeIdentifier::FPCGDataTypeIdentifier(const FPCGDataTypeBaseId & BaseId)
```

[Разбор связанной реализации](symbols-0565.md#sym-564949)

Комментарий исходника

```
Implicit since it can be used interchangeably
```

<a id="sym-574634"></a>

## FPCGDataTypeIdentifier::FPCGDataTypeIdentifier

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 48 · prototype

```
FPCGDataTypeIdentifier::FPCGDataTypeIdentifier(const TSubclassOf<UPCGData> & DataClass)
```

[Разбор связанной реализации](symbols-0565.md#sym-564950)

<a id="sym-574635"></a>

## FPCGDataTypeIdentifier::Construct

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 54 · function

```
requires (CPCGDataTypeIdentifierConstructible<T> &&...)FPCGDataTypeIdentifier FPCGDataTypeIdentifier::Construct(T &&...InIds)
```

AST · строки 54–83

```
56 Объявляет — FPCGDataTypeIdentifier Result{};
58 Операция — ([&InIds, &Result]() { if constexpr (std::is_same_v<std::decay_t<T>, FPCGDataTypeIdentifier>) { Result |= std::forward<T>(InIds); } else if constexpr (std::is_same_v<std::decay_t<T>, FPCGDataTypeBaseId>) { Result.ComposeFromBaseId(std::forward<T>(InIds)); } else if constexpr (std::is_convertible_v<std::decay_t<T>, TSubclassOf<UPCGData>>) { Result.ComposeFromPCGDataSubclass(std::forward<T>(InIds)); } else if constexpr(std::is_same_v<std::decay_t<T>, EPCGDataType>) { Result.ComposeFromLegacyType(std::forward<T>(InIds)); } else { static_assert(!std::is_same_v<T, T>, "Incompatible argument"); } }(), ...)
82 Возвращает Result
```

<a id="sym-574636"></a>

## FPCGDataTypeIdentifier::Construct::__anon07b98a760102

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 59 · function

```
FPCGDataTypeIdentifier::Construct::__anon07b98a760102()
```

Лямбда AST · строки 59–80

```
58 Захват лямбды — [&InIds, &Result]
60 Если (std::is_same_v<std::decay_t<T>, FPCGDataTypeIdentifier>)
62   Обновляет Result операцией |= с std::forward<T>(InIds)
64 Иначе
64   Если (std::is_same_v<std::decay_t<T>, FPCGDataTypeBaseId>)
66     Вызывает Result.ComposeFromBaseId(std::forward<T>(InIds))
68   Иначе
68     Если (std::is_convertible_v<std::decay_t<T>, TSubclassOf<UPCGData>>)
70       Вызывает Result.ComposeFromPCGDataSubclass(std::forward<T>(InIds))
72     Иначе
72       Если (std::is_same_v<std::decay_t<T>, EPCGDataType>)
74         Вызывает Result.ComposeFromLegacyType(std::forward<T>(InIds))
76       Иначе
78         Операция — static_assert(!std::is_same_v<T, T>, "Incompatible argument");
```

<a id="sym-574637"></a>

## FPCGDataTypeIdentifier::Construct

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 85 · prototype

```
FPCGDataTypeIdentifier FPCGDataTypeIdentifier::Construct(TConstArrayView<FPCGDataTypeIdentifier> InIds)
```

[Разбор связанной реализации](symbols-0565.md#sym-564951)

<a id="sym-574638"></a>

## FPCGDataTypeIdentifier::Construct

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 86 · prototype

```
FPCGDataTypeIdentifier FPCGDataTypeIdentifier::Construct(TConstArrayView<TSubclassOf<UPCGData>> Classes)
```

[Разбор связанной реализации](symbols-0565.md#sym-564952)

<a id="sym-574639"></a>

## FPCGDataTypeIdentifier::Construct

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 89 · function

```
requires (std::is_base_of_v<UPCGData,T> &&...)FPCGDataTypeIdentifier FPCGDataTypeIdentifier::Construct()
```

AST · строки 89–92

```
91 Возвращает FPCGDataTypeIdentifier::Construct(T::StaticClass()...)
```

<a id="sym-574640"></a>

## FPCGDataTypeIdentifier::operator EPCGDataType

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 97 · prototype

```
FPCGDataTypeIdentifier::operator EPCGDataType() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564953)

Комментарий исходника

```
------- Begin deprecation with EPCGDataType --------
@todo_pcg: Implicit for now, should be explicit before next release with deprecation path
```

<a id="sym-574641"></a>

## FPCGDataTypeIdentifier::operator uint32

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 101 · function

```
FPCGDataTypeIdentifier::operator uint32() const
```

Границы Ctags с фрагментами · строки 101–106

```
103 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return static_cast<uint32>(static_cast<EPCGDataType>(*this));
105 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-574642"></a>

## FPCGDataTypeIdentifier::operator =

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 108 · function

```
FPCGDataTypeIdentifier & FPCGDataTypeIdentifier::operator =(EPCGDataType LegacyType)
```

Границы Ctags · строки 108–112

```
110 Записывает в *this значение FPCGDataTypeIdentifier(LegacyType)
111 Возвращает *this
```

<a id="sym-574643"></a>

## FPCGDataTypeIdentifier::operator ==

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 114 · function

```
bool FPCGDataTypeIdentifier::operator ==(EPCGDataType OtherLegacyType) const
```

AST · строки 114–117

```
116 Возвращает IsSameType(FPCGDataTypeIdentifier(OtherLegacyType))
```

<a id="sym-574644"></a>

## FPCGDataTypeIdentifier::operator !

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 119 · prototype

```
bool FPCGDataTypeIdentifier::operator !() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564967)

<a id="sym-574645"></a>

## FPCGDataTypeIdentifier::operator |=

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 121 · prototype

```
FPCGDataTypeIdentifier & FPCGDataTypeIdentifier::operator |=(EPCGDataType OtherLegacyType)
```

[Разбор связанной реализации](symbols-0565.md#sym-564954)

<a id="sym-574646"></a>

## FPCGDataTypeIdentifier::operator |

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 122 · prototype

```
FPCGDataTypeIdentifier FPCGDataTypeIdentifier::operator |(EPCGDataType OtherLegacyType) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564957)

<a id="sym-574647"></a>

## FPCGDataTypeIdentifier::operator &=

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 123 · prototype

```
FPCGDataTypeIdentifier & FPCGDataTypeIdentifier::operator &=(EPCGDataType OtherLegacyType)
```

[Разбор связанной реализации](symbols-0565.md#sym-564960)

<a id="sym-574648"></a>

## FPCGDataTypeIdentifier::operator &

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 124 · prototype

```
FPCGDataTypeIdentifier FPCGDataTypeIdentifier::operator &(EPCGDataType OtherLegacyType) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564962)

<a id="sym-574649"></a>

## FPCGDataTypeIdentifier::SupportsType

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 126 · prototype

```
bool FPCGDataTypeIdentifier::SupportsType(EPCGDataType OtherLegacyType) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564968)

<a id="sym-574650"></a>

## FPCGDataTypeIdentifier::operator ==

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 130 · function

```
bool FPCGDataTypeIdentifier::operator ==(const FPCGDataTypeIdentifier & Other) const
```

Возвращает результат IsIdentical с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает IsIdentical(Other)
```

<a id="sym-574651"></a>

## FPCGDataTypeIdentifier::operator |=

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 135 · prototype

```
FPCGDataTypeIdentifier & FPCGDataTypeIdentifier::operator |=(const FPCGDataTypeIdentifier & Other)
```

[Разбор связанной реализации](symbols-0565.md#sym-564955)

<a id="sym-574652"></a>

## FPCGDataTypeIdentifier::operator |=

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 136 · prototype

```
FPCGDataTypeIdentifier & FPCGDataTypeIdentifier::operator |=(FPCGDataTypeIdentifier && Other)
```

[Разбор связанной реализации](symbols-0565.md#sym-564956)

<a id="sym-574653"></a>

## FPCGDataTypeIdentifier::operator |

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 137 · prototype

```
FPCGDataTypeIdentifier FPCGDataTypeIdentifier::operator |(const FPCGDataTypeIdentifier & Other) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564958)

<a id="sym-574654"></a>

## FPCGDataTypeIdentifier::operator |

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 138 · prototype

```
FPCGDataTypeIdentifier FPCGDataTypeIdentifier::operator |(FPCGDataTypeIdentifier && Other) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564959)

<a id="sym-574655"></a>

## FPCGDataTypeIdentifier::operator &=

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 140 · prototype

```
FPCGDataTypeIdentifier & FPCGDataTypeIdentifier::operator &=(const FPCGDataTypeIdentifier & Other)
```

[Разбор связанной реализации](symbols-0565.md#sym-564961)

<a id="sym-574656"></a>

## FPCGDataTypeIdentifier::operator &

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 141 · prototype

```
FPCGDataTypeIdentifier FPCGDataTypeIdentifier::operator &(const FPCGDataTypeIdentifier & Other) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564963)

<a id="sym-574657"></a>

## FPCGDataTypeIdentifier::Intersects

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 144 · prototype

```
bool FPCGDataTypeIdentifier::Intersects(const FPCGDataTypeIdentifier & Other) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564964)

Комментарий исходника

```
Faster to determine if there is intersection instead of !!(A & B)
```

<a id="sym-574658"></a>

## FPCGDataTypeIdentifier::Compose

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 148 · prototype

```
FPCGDataTypeIdentifier FPCGDataTypeIdentifier::Compose(const FPCGDataTypeIdentifier & Other)
```

[Разбор связанной реализации](symbols-0565.md#sym-564965)

Комментарий исходника

```
Return the composition with other types, with reduction. (ie. if Data B and C are child of Data A, Composition of B and C gives A)
CAREFUL: This can't be used before the Data Type Registry is done initializing (so can't be used before the Engine Post Init).
```

<a id="sym-574659"></a>

## FPCGDataTypeIdentifier::Compose

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 149 · prototype

```
FPCGDataTypeIdentifier FPCGDataTypeIdentifier::Compose(TConstArrayView<FPCGDataTypeIdentifier> IDs)
```

[Разбор связанной реализации](symbols-0565.md#sym-564966)

<a id="sym-574660"></a>

## FPCGDataTypeIdentifier::GetId

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 152 · prototype

```
FPCGDataTypeBaseId FPCGDataTypeIdentifier::GetId() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564970)

Комментарий исходника

```
Can't be called when the identifier is a composition. Need to use GetIds in that case.
```

<a id="sym-574661"></a>

## FPCGDataTypeIdentifier::GetIds

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 154 · prototype

```
TConstArrayView<FPCGDataTypeBaseId> FPCGDataTypeIdentifier::GetIds() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564971)

<a id="sym-574662"></a>

## FPCGDataTypeIdentifier::IsComposition

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 157 · function

```
bool FPCGDataTypeIdentifier::IsComposition() const
```

AST · строки 157–157

```
157 Возвращает Ids.Num() > 1
```

<a id="sym-574663"></a>

## FPCGDataTypeIdentifier::IsValid

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 159 · function

```
bool FPCGDataTypeIdentifier::IsValid() const
```

AST · строки 159–159

```
159 Возвращает !Ids.IsEmpty() && Algo::AllOf(Ids, [](const FPCGDataTypeBaseId& Id) { return Id.IsValid(); })
```

<a id="sym-574664"></a>

## FPCGDataTypeIdentifier::IsValid::__anon07b98a760202

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 159 · function

```
FPCGDataTypeIdentifier::IsValid::__anon07b98a760202(const FPCGDataTypeBaseId& Id)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Возвращает Id.IsValid()
```

<a id="sym-574665"></a>

## FPCGDataTypeIdentifier::IsSameType

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 162 · prototype

```
bool FPCGDataTypeIdentifier::IsSameType(const FPCGDataTypeIdentifier & Other) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564972)

Комментарий исходника

```
Return true if the IDs are the same, but not necessary the subtype.
```

<a id="sym-574666"></a>

## FPCGDataTypeIdentifier::SupportsType

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 165 · prototype

```
bool FPCGDataTypeIdentifier::SupportsType(const FPCGDataTypeIdentifier & Other) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564973)

Комментарий исходника

```
Equivalent to IsSameType if it is not a composition. Otherwise, return true if the OtherId is in the Ids.
```

<a id="sym-574667"></a>

## FPCGDataTypeIdentifier::IsWider

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 168 · prototype

```
bool FPCGDataTypeIdentifier::IsWider(const FPCGDataTypeIdentifier & Other) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564975)

Комментарий исходника

```
Return true if this identifier supports different/more types than Other. Equivalent of !!(*this & ~Other) in bit flags form.
```

<a id="sym-574668"></a>

## FPCGDataTypeIdentifier::IsIdentical

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 171 · prototype

```
bool FPCGDataTypeIdentifier::IsIdentical(const FPCGDataTypeIdentifier & Other) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564976)

Комментарий исходника

```
Return true if the IDs and subtypes are the same.
```

<a id="sym-574669"></a>

## FPCGDataTypeIdentifier::IsChildOf

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 174 · prototype

```
bool FPCGDataTypeIdentifier::IsChildOf(const FPCGDataTypeIdentifier & Other) const
```

[Разбор связанной реализации](symbols-0565.md#sym-564977)

Комментарий исходника

```
A type is a child of another type if and only if their intersection gives self.
```

<a id="sym-574670"></a>

## FPCGDataTypeIdentifier::SerializeFromMismatchedTag

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 177 · prototype

```
bool FPCGDataTypeIdentifier::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0565.md#sym-564978)

Комментарий исходника

```
To support previously saved types, that used EPCGDataType, we need to define this function to de-serialize the new class using the old. And add a trait (see below).
```

<a id="sym-574671"></a>

## FPCGDataTypeIdentifier::ToString

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 181 · prototype

```
FString FPCGDataTypeIdentifier::ToString() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564979)

<a id="sym-574672"></a>

## FPCGDataTypeIdentifier::ToDisplayText

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 182 · prototype

```
FText FPCGDataTypeIdentifier::ToDisplayText() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564981)

<a id="sym-574673"></a>

## FPCGDataTypeIdentifier::GetSubtypeTooltip

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 191 · prototype

```
FText FPCGDataTypeIdentifier::GetSubtypeTooltip() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564982)

Комментарий исходника

```
Return a subtype tooltip associated with this type.
If it is a combination it will just return "ToDisplayText()".
If it is not a combination, it will query the Data Registry for the underlying FPCGDataTypeInfo, if it has anything.
If the FPCGDataTypeInfo doesn't provide a custom tooltip, it will just return "ToDisplayText()"
```

<a id="sym-574674"></a>

## FPCGDataTypeIdentifier::GetExtraTooltip

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 199 · prototype

```
FText FPCGDataTypeIdentifier::GetExtraTooltip() const
```

[Разбор связанной реализации](symbols-0565.md#sym-564983)

Комментарий исходника

```
Return an extra tooltip associated with this type.
If it is a combination it will return an empty text.
If it is not a combination, it will query the Data Registry for the underlying FPCGDataTypeInfo, if it has anything.
If the FPCGDataTypeInfo doesn't provide a custom tooltip, it will just return empty.
```

<a id="sym-574675"></a>

## FPCGDataTypeIdentifier::ComposeFromLegacyType

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 203 · prototype

```
void FPCGDataTypeIdentifier::ComposeFromLegacyType(EPCGDataType LegacyType)
```

[Разбор связанной реализации](symbols-0565.md#sym-564943)

<a id="sym-574676"></a>

## FPCGDataTypeIdentifier::ComposeFromPCGDataSubclass

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 204 · prototype

```
void FPCGDataTypeIdentifier::ComposeFromPCGDataSubclass(TSubclassOf<UPCGData> Subclass)
```

[Разбор связанной реализации](symbols-0565.md#sym-564944)

<a id="sym-574677"></a>

## FPCGDataTypeIdentifier::ComposeFromBaseId

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 205 · prototype

```
void FPCGDataTypeIdentifier::ComposeFromBaseId(const FPCGDataTypeBaseId & BaseId)
```

[Разбор связанной реализации](symbols-0565.md#sym-564946)

<a id="sym-574678"></a>

## FPCGDataTypeIdentifier::ComposeFromBaseId

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 206 · prototype

```
void FPCGDataTypeIdentifier::ComposeFromBaseId(FPCGDataTypeBaseId && BaseId)
```

[Разбор связанной реализации](symbols-0565.md#sym-564947)

<a id="sym-574679"></a>

## FPCGDataTypeIdentifier::PrepareForCompose

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 208 · prototype

```
bool FPCGDataTypeIdentifier::PrepareForCompose(const FPCGDataTypeBaseId & BaseId)
```

[Разбор связанной реализации](symbols-0565.md#sym-564945)

<a id="sym-574680"></a>

## UPCGDataTypeIdentifierHelpers::GetIdentifierFromClass

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 238 · function

```
FPCGDataTypeIdentifier UPCGDataTypeIdentifierHelpers::GetIdentifierFromClass(TSubclassOf<UPCGData> Class)
```

Возвращает результат FPCGDataTypeIdentifier с аргументами Class. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает FPCGDataTypeIdentifier(Class)
```

<a id="sym-574681"></a>

## UPCGDataTypeIdentifierHelpers::GetIdentifierFromLegacyType

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 241 · prototype

```
FPCGDataTypeIdentifier UPCGDataTypeIdentifierHelpers::GetIdentifierFromLegacyType(EPCGExclusiveDataType LegacyDataType)
```

[Разбор связанной реализации](symbols-0565.md#sym-564984)

<a id="sym-574682"></a>

## UPCGDataTypeIdentifierHelpers::IsValid

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 244 · function

```
bool UPCGDataTypeIdentifierHelpers::IsValid(const FPCGDataTypeIdentifier & This)
```

Возвращает результат This.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает This.IsValid()
```

<a id="sym-574683"></a>

## UPCGDataTypeIdentifierHelpers::IsComposition

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 247 · function

```
bool UPCGDataTypeIdentifierHelpers::IsComposition(const FPCGDataTypeIdentifier & This)
```

Возвращает результат This.IsComposition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает This.IsComposition()
```

<a id="sym-574684"></a>

## UPCGDataTypeIdentifierHelpers::IsSameType

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 251 · function

```
bool UPCGDataTypeIdentifierHelpers::IsSameType(const FPCGDataTypeIdentifier & This,const FPCGDataTypeIdentifier & Other)
```

Возвращает результат This.IsSameType с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–251

```
251 Возвращает This.IsSameType(Other)
```

<a id="sym-574685"></a>

## UPCGDataTypeIdentifierHelpers::IsIdentical

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeIdentifier.h, строка 255 · function

```
bool UPCGDataTypeIdentifierHelpers::IsIdentical(const FPCGDataTypeIdentifier & This,const FPCGDataTypeIdentifier & Other)
```

Возвращает результат This.IsIdentical с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–255

```
255 Возвращает This.IsIdentical(Other)
```

<a id="sym-574686"></a>

## FPCGDataTypeRegistry::FPCGDataTypeRegistry

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 35 · prototype

```
FPCGDataTypeRegistry::FPCGDataTypeRegistry()
```

[Разбор связанной реализации](symbols-0566.md#sym-565007)

Комментарий исходника

```
Moveable but not copyable
```

<a id="sym-574687"></a>

## FPCGDataTypeRegistry::FPCGDataTypeRegistry

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 36 · prototype

```
FPCGDataTypeRegistry::FPCGDataTypeRegistry(const FPCGDataTypeRegistry &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-574688"></a>

## FPCGDataTypeRegistry::FPCGDataTypeRegistry

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 37 · prototype

```
FPCGDataTypeRegistry::FPCGDataTypeRegistry(FPCGDataTypeRegistry &&)
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-574689"></a>

## FPCGDataTypeRegistry::operator =

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 38 · prototype

```
FPCGDataTypeRegistry & FPCGDataTypeRegistry::operator =(const FPCGDataTypeRegistry &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-574690"></a>

## FPCGDataTypeRegistry::operator =

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 39 · prototype

```
FPCGDataTypeRegistry & FPCGDataTypeRegistry::operator =(FPCGDataTypeRegistry &&)
```

Явное объявление · строки 39–39

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-574691"></a>

## FPCGDataTypeRegistry::~FPCGDataTypeRegistry

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 41 · prototype

```
FPCGDataTypeRegistry::~FPCGDataTypeRegistry()
```

[Разбор связанной реализации](symbols-0566.md#sym-565010)

<a id="sym-574692"></a>

## FPCGDataTypeRegistry::IsCompatible

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 44 · prototype

```
EPCGDataTypeCompatibilityResult FPCGDataTypeRegistry::IsCompatible(const FPCGDataTypeIdentifier & InType,const FPCGDataTypeIdentifier & OutType,FText * OptionalOutCompatibilityMessage=nullptr) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565011)

Комментарий исходника

```
Is it possible to connect the InType into a OutType. Can also provide an optional FText for a custom message.
```

<a id="sym-574693"></a>

## FPCGDataTypeRegistry::GetTypeInfo

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 47 · prototype

```
const FPCGDataTypeInfo * FPCGDataTypeRegistry::GetTypeInfo(const FPCGDataTypeBaseId & ID) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565013)

Комментарий исходника

```
Return the type info, to allow to call virtual functions.
```

<a id="sym-574694"></a>

## FPCGDataTypeRegistry::GetIdentifiersUnion

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 50 · prototype

```
FPCGDataTypeIdentifier FPCGDataTypeRegistry::GetIdentifiersUnion(TConstArrayView<FPCGDataTypeIdentifier> Identifiers) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565014)

Комментарий исходника

```
Returns the data type for the union of all the identifiers passed as input. It is the common ancestor of all of them.
```

<a id="sym-574695"></a>

## FPCGDataTypeRegistry::GetIdentifiersComposition

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 53 · prototype

```
FPCGDataTypeIdentifier FPCGDataTypeRegistry::GetIdentifiersComposition(TConstArrayView<FPCGDataTypeIdentifier> Identifiers) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565015)

Комментарий исходника

```
Returns the data type for the composition of all the identifiers passed as input. It will be simplified if possible (like composition of spline and landscape spline gives a polyline).
```

<a id="sym-574696"></a>

## FPCGDataTypeRegistry::GetIdentifiersDifference

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 71 · prototype

```
FPCGDataTypeIdentifier FPCGDataTypeRegistry::GetIdentifiersDifference(const FGetIdentifiersDifferenceParams & Params) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565018)

Комментарий исходника

```
Returns the data type for the difference between the Source and all the differences. Example: Difference(Spatial, Composite) gives Concrete. If there is no intersection between both, it returns SourceIdentifier.
```

<a id="sym-574697"></a>

## FPCGDataTypeRegistry::HierarchyDepthSearch

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 81 · prototype

```
void FPCGDataTypeRegistry::HierarchyDepthSearch(TFunctionRef<ESearchCommand (const FPCGDataTypeBaseId & Id,int32 Depth)> Callback) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565022)

Комментарий исходника

```
Do a depth search in the hierarchy tree. Functor should return ESearchCommand to continue/stop. ExpandAndContinue will continue searching deeper in a branch.
```

<a id="sym-574698"></a>

## FPCGDataTypeRegistry::RegisterPinColorFunction

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 86 · prototype

```
void FPCGDataTypeRegistry::RegisterPinColorFunction(const FPCGDataTypeIdentifier & InId,FPCGPinColorQueryFunction InFunction)
```

[Разбор связанной реализации](symbols-0566.md#sym-565030)

Комментарий исходника

```
Can register a custom pin color for a given Id. Can be a composition or a single type. Custom Types will be ignored.
```

<a id="sym-574699"></a>

## FPCGDataTypeRegistry::UnregisterPinColorFunction

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 87 · prototype

```
void FPCGDataTypeRegistry::UnregisterPinColorFunction(const FPCGDataTypeIdentifier & InId)
```

[Разбор связанной реализации](symbols-0566.md#sym-565031)

<a id="sym-574700"></a>

## FPCGDataTypeRegistry::GetPinColor

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 89 · prototype

```
FLinearColor FPCGDataTypeRegistry::GetPinColor(const FPCGDataTypeIdentifier & InId) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565032)

<a id="sym-574701"></a>

## FPCGDataTypeRegistry::RegisterPinIconsFunction

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 93 · prototype

```
void FPCGDataTypeRegistry::RegisterPinIconsFunction(const FPCGDataTypeIdentifier & InId,FPCGPinIconsQueryFunction InFunction)
```

[Разбор связанной реализации](symbols-0566.md#sym-565033)

Комментарий исходника

```
Can register a custom pin icon for a given Id. Can be a composition or a single type. Custom Types will be ignored. Callback should return Slate Brush for connected and disconnected pins.
```

<a id="sym-574702"></a>

## FPCGDataTypeRegistry::UnregisterPinIconsFunction

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 94 · prototype

```
void FPCGDataTypeRegistry::UnregisterPinIconsFunction(const FPCGDataTypeIdentifier & InId)
```

[Разбор связанной реализации](symbols-0566.md#sym-565034)

<a id="sym-574703"></a>

## FPCGDataTypeRegistry::GetPinIcons

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 96 · prototype

```
TTuple<const FSlateBrush *,const FSlateBrush * > FPCGDataTypeRegistry::GetPinIcons(const FPCGDataTypeIdentifier & InId,const FPCGPinProperties & InProperties,bool bIsInput) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565035)

<a id="sym-574704"></a>

## FPCGDataTypeRegistry::RegisterKnownTypes

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 104 · prototype

```
void FPCGDataTypeRegistry::RegisterKnownTypes()
```

[Разбор связанной реализации](symbols-0566.md#sym-565036)

<a id="sym-574705"></a>

## FPCGDataTypeRegistry::RegisterEntry

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 105 · prototype

```
void FPCGDataTypeRegistry::RegisterEntry(const FPCGDataTypeBaseId & BaseID)
```

[Разбор связанной реализации](symbols-0566.md#sym-565008)

<a id="sym-574706"></a>

## FPCGDataTypeRegistry::IsRegistered

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 107 · function

```
bool FPCGDataTypeRegistry::IsRegistered(const FPCGDataTypeBaseId & BaseID) const
```

Возвращает результат Mapping.Contains с аргументами BaseID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает Mapping.Contains(BaseID)
```

<a id="sym-574707"></a>

## FPCGDataTypeRegistry::Shutdown

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataTypeRegistry.h, строка 110 · prototype

```
void FPCGDataTypeRegistry::Shutdown()
```

[Разбор связанной реализации](symbols-0566.md#sym-565009)

Комментарий исходника

```
To be called by the FPCGModule on PreExit as we have to make sure the structs FPCGDataTypeInfo are still alive.
```

<a id="sym-574708"></a>

## FPCGDataViewRegistry::FPCGDataViewRegistry

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataViewRegistry.h, строка 15 · prototype

```
FPCGDataViewRegistry::FPCGDataViewRegistry()
```

[Разбор связанной реализации](symbols-0566.md#sym-565038)

<a id="sym-574709"></a>

## FPCGDataViewRegistry::FPCGDataViewRegistry

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataViewRegistry.h, строка 17 · prototype

```
FPCGDataViewRegistry::FPCGDataViewRegistry(FPCGDataViewRegistry &&)
```

[Разбор связанной реализации](symbols-0566.md#sym-565039)

<a id="sym-574710"></a>

## FPCGDataViewRegistry::operator =

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataViewRegistry.h, строка 18 · prototype

```
FPCGDataViewRegistry & FPCGDataViewRegistry::operator =(FPCGDataViewRegistry &&)
```

[Разбор связанной реализации](symbols-0566.md#sym-565040)

<a id="sym-574711"></a>

## FPCGDataViewRegistry::FPCGDataViewRegistry

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataViewRegistry.h, строка 20 · prototype

```
FPCGDataViewRegistry::FPCGDataViewRegistry(const FPCGDataViewRegistry &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-574712"></a>

## FPCGDataViewRegistry::operator =

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataViewRegistry.h, строка 21 · prototype

```
FPCGDataViewRegistry & FPCGDataViewRegistry::operator =(const FPCGDataViewRegistry &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-574713"></a>

## FPCGDataViewRegistry::~FPCGDataViewRegistry

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataViewRegistry.h, строка 23 · prototype

```
FPCGDataViewRegistry::~FPCGDataViewRegistry()
```

[Разбор связанной реализации](symbols-0566.md#sym-565041)

<a id="sym-574714"></a>

## FPCGDataViewRegistry::RegisterPropertySelector

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataViewRegistry.h, строка 25 · prototype

```
void FPCGDataViewRegistry::RegisterPropertySelector(const TSubclassOf<UPCGData> InDataClass,TUniquePtr<const IPCGDataViewPropertySelector> PropertySelector)
```

[Разбор связанной реализации](symbols-0566.md#sym-565042)

<a id="sym-574715"></a>

## FPCGDataViewRegistry::UnregisterPropertySelector

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataViewRegistry.h, строка 26 · prototype

```
void FPCGDataViewRegistry::UnregisterPropertySelector(const TSubclassOf<UPCGData> InDataClass)
```

[Разбор связанной реализации](symbols-0566.md#sym-565043)

<a id="sym-574716"></a>

## FPCGDataViewRegistry::RegisterConverter

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataViewRegistry.h, строка 28 · prototype

```
void FPCGDataViewRegistry::RegisterConverter(const TSubclassOf<UPCGData> InDataClass,TSubclassOf<UPCGDataViewConverterBase> InConverterClass)
```

[Разбор связанной реализации](symbols-0566.md#sym-565044)

<a id="sym-574717"></a>

## FPCGDataViewRegistry::UnregisterConverter

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataViewRegistry.h, строка 29 · prototype

```
void FPCGDataViewRegistry::UnregisterConverter(const TSubclassOf<UPCGData> InDataClass,const TSubclassOf<UPCGDataViewConverterBase> InConverterClass)
```

[Разбор связанной реализации](symbols-0566.md#sym-565045)

<a id="sym-574718"></a>

## FPCGDataViewRegistry::GetPropertySelector

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataViewRegistry.h, строка 31 · prototype

```
const IPCGDataViewPropertySelector * FPCGDataViewRegistry::GetPropertySelector(const FPCGDataView & InDataView) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565046)

<a id="sym-574719"></a>

## FPCGDataViewRegistry::GetConverter

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGDataViewRegistry.h, строка 32 · prototype

```
const UPCGDataViewConverterBase * FPCGDataViewRegistry::GetConverter(const FPCGDataView & InDataView,TSubclassOf<UPCGDataViewConverterBase> InConverterClass) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565047)

<a id="sym-574720"></a>

## FPCGGetDataFunctionRegistry::FPCGGetDataFunctionRegistry

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGGetDataFunctionRegistry.h, строка 43 · prototype

```
FPCGGetDataFunctionRegistry::FPCGGetDataFunctionRegistry()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-574721"></a>

## FPCGGetDataFunctionRegistry::FPCGGetDataFunctionRegistry

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGGetDataFunctionRegistry.h, строка 44 · prototype

```
FPCGGetDataFunctionRegistry::FPCGGetDataFunctionRegistry(const FPCGGetDataFunctionRegistry &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-574722"></a>

## FPCGGetDataFunctionRegistry::FPCGGetDataFunctionRegistry

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGGetDataFunctionRegistry.h, строка 45 · prototype

```
FPCGGetDataFunctionRegistry::FPCGGetDataFunctionRegistry(FPCGGetDataFunctionRegistry &&)
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-574723"></a>

## FPCGGetDataFunctionRegistry::operator =

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGGetDataFunctionRegistry.h, строка 46 · prototype

```
FPCGGetDataFunctionRegistry & FPCGGetDataFunctionRegistry::operator =(const FPCGGetDataFunctionRegistry &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-574724"></a>

## FPCGGetDataFunctionRegistry::operator =

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGGetDataFunctionRegistry.h, строка 47 · prototype

```
FPCGGetDataFunctionRegistry & FPCGGetDataFunctionRegistry::operator =(FPCGGetDataFunctionRegistry &&)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-574725"></a>

## FPCGGetDataFunctionRegistry::~FPCGGetDataFunctionRegistry

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGGetDataFunctionRegistry.h, строка 48 · prototype

```
FPCGGetDataFunctionRegistry::~FPCGGetDataFunctionRegistry()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-574726"></a>

## FPCGGetDataFunctionRegistry::RegisterDataFromActorFunction

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGGetDataFunctionRegistry.h, строка 51 · prototype

```
UE_API FFunctionHandle FPCGGetDataFunctionRegistry::RegisterDataFromActorFunction(const FDataFromActorFunction & InFunction)
```

Комментарий исходника

```
Register an actor to PCG data function.
```

<a id="sym-574727"></a>

## FPCGGetDataFunctionRegistry::UnregisterDataFromActorFunction

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGGetDataFunctionRegistry.h, строка 54 · prototype

```
UE_API void FPCGGetDataFunctionRegistry::UnregisterDataFromActorFunction(FFunctionHandle InFunctionHandle)
```

Комментарий исходника

```
Unregisters an actor to PCG data function.
```

<a id="sym-574728"></a>

## FPCGGetDataFunctionRegistry::GetDataFromActor

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGGetDataFunctionRegistry.h, строка 57 · prototype

```
UE_API int FPCGGetDataFunctionRegistry::GetDataFromActor(FPCGContext * InContext,const FPCGGetDataFunctionRegistryParams & InParams,AActor * InActor,FPCGGetDataFunctionRegistryOutput & OutDataCollection) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565054)

Комментарий исходника

```
Appends actor data to the given collection and returns the number of data added.
```

<a id="sym-574729"></a>

## FPCGGetDataFunctionRegistry::RegisterDataFromComponentFunction

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGGetDataFunctionRegistry.h, строка 60 · prototype

```
UE_API FFunctionHandle FPCGGetDataFunctionRegistry::RegisterDataFromComponentFunction(const FDataFromComponentFunction & InFunction)
```

Комментарий исходника

```
Register a component to PCG data function.
```

<a id="sym-574730"></a>

## FPCGGetDataFunctionRegistry::UnregisterDataFromComponentFunction

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGGetDataFunctionRegistry.h, строка 63 · prototype

```
UE_API void FPCGGetDataFunctionRegistry::UnregisterDataFromComponentFunction(FFunctionHandle InFunctionHandle)
```

Комментарий исходника

```
Unregisters a component to PCG data function.
```

<a id="sym-574731"></a>

## FPCGGetDataFunctionRegistry::GetDataFromComponent

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGGetDataFunctionRegistry.h, строка 66 · prototype

```
UE_API int FPCGGetDataFunctionRegistry::GetDataFromComponent(FPCGContext * InContext,const FPCGGetDataFunctionRegistryParams & InParams,UActorComponent * InComponent,FPCGGetDataFunctionRegistryOutput & OutDataCollection) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565057)

Комментарий исходника

```
Append component data to the given collection, returns the number of data added.
```

<a id="sym-574732"></a>

## FPCGGetDataFunctionRegistry::DefaultDataFromActor

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGGetDataFunctionRegistry.h, строка 69 · prototype

```
UE_API int FPCGGetDataFunctionRegistry::DefaultDataFromActor(FPCGContext * InContext,const FPCGGetDataFunctionRegistryParams & InParams,AActor * InActor,FPCGGetDataFunctionRegistryOutput & OutDataCollection) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565055)

<a id="sym-574733"></a>

## FPCGGetDataFunctionRegistry::DefaultDataFromComponent

Plugins/PCG/Source/PCG/Public/Data/Registry/PCGGetDataFunctionRegistry.h, строка 70 · prototype

```
UE_API int FPCGGetDataFunctionRegistry::DefaultDataFromComponent(FPCGContext * InContext,const FPCGGetDataFunctionRegistryParams & InParams,UActorComponent * InComponent,FPCGGetDataFunctionRegistryOutput & OutDataCollection) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565058)

<a id="sym-574734"></a>

## IPCGEditorModule::Get

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 28 · prototype

```
IPCGEditorModule * IPCGEditorModule::Get()
```

[Разбор связанной реализации](symbols-0566.md#sym-565111)

<a id="sym-574735"></a>

## IPCGEditorModule::CreateProgressNotification

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 30 · prototype

```
TWeakPtr<IPCGEditorProgressNotification> IPCGEditorModule::CreateProgressNotification(const FTextFormat & TextFormat,bool bCanCancel)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574736"></a>

## IPCGEditorModule::ReleaseProgressNotification

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 31 · prototype

```
void IPCGEditorModule::ReleaseProgressNotification(TWeakPtr<IPCGEditorProgressNotification> InNotification)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574737"></a>

## IPCGEditorModule::SetOutlinerUIRefreshDelay

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 32 · prototype

```
void IPCGEditorModule::SetOutlinerUIRefreshDelay(float InDelay)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574738"></a>

## IPCGEditorModule::GetNodeVisualLogs

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 35 · prototype

```
const FPCGNodeVisualLogs & IPCGEditorModule::GetNodeVisualLogs() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574739"></a>

## IPCGEditorModule::GetNodeVisualLogsMutable

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 36 · prototype

```
FPCGNodeVisualLogs & IPCGEditorModule::GetNodeVisualLogsMutable()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574740"></a>

## IPCGEditorModule::CanSelectPartitionActors

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 37 · prototype

```
bool IPCGEditorModule::CanSelectPartitionActors() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574741"></a>

## IPCGEditorModule::SetPermissionMode

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 38 · prototype

```
void IPCGEditorModule::SetPermissionMode(EPCGEditorPermissionMode InPermissionMode)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574742"></a>

## IPCGEditorModule::GetPermissionMode

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 39 · prototype

```
EPCGEditorPermissionMode IPCGEditorModule::GetPermissionMode() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574743"></a>

## IPCGEditorModule::TransferPropertyBagMetadataIntoHierarchy

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 40 · prototype

```
void IPCGEditorModule::TransferPropertyBagMetadataIntoHierarchy(UPCGGraph * Graph) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574744"></a>

## IPCGEditorModule::CreatePropertyBagHierarchyRootObject

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 41 · prototype

```
UObject * IPCGEditorModule::CreatePropertyBagHierarchyRootObject(UPCGGraph * Graph) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574745"></a>

## IPCGEditorModule::ConnectPropertyBagHierarchyRootObjectModifyDelegate

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 42 · prototype

```
void IPCGEditorModule::ConnectPropertyBagHierarchyRootObjectModifyDelegate(UPCGGraph * Graph) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574746"></a>

## IPCGEditorModule::GraphIsBeingDestroyed

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 43 · prototype

```
void IPCGEditorModule::GraphIsBeingDestroyed(UPCGGraph * Graph) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574747"></a>

## IPCGEditorModule::DECLARE_EVENT_OneParam

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 45 · prototype

```
IPCGEditorModule::DECLARE_EVENT_OneParam(IPCGEditorModule,FPermissionModeChanged,EPCGEditorPermissionMode)
```

Явное объявление · строки 45–45

```
Объявляет событие. Аргументы объявления — (IPCGEditorModule,FPermissionModeChanged,EPCGEditorPermissionMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-574748"></a>

## IPCGEditorModule::OnPermissionModeChanged

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 46 · prototype

```
FPermissionModeChanged & IPCGEditorModule::OnPermissionModeChanged()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574749"></a>

## IPCGEditorModule::ShouldTreatViewportAsGenerationSource

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 48 · prototype

```
bool IPCGEditorModule::ShouldTreatViewportAsGenerationSource(const APCGWorldActor * InPCGWorldActor)
```

[Разбор связанной реализации](symbols-0566.md#sym-565113)

<a id="sym-574750"></a>

## IPCGEditorModule::OnScheduleGraph

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 61 · prototype

```
void IPCGEditorModule::OnScheduleGraph(const FPCGStackContext & StackContext)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574751"></a>

## IPCGEditorModule::OnGraphPreSave

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 62 · prototype

```
void IPCGEditorModule::OnGraphPreSave(UPCGGraph * Graph,FObjectPreSaveContext ObjectSaveContext)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574752"></a>

## IPCGEditorModule::ClearExecutionMetadata

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 65 · prototype

```
void IPCGEditorModule::ClearExecutionMetadata(IPCGGraphExecutionSource * InSource)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574753"></a>

## IPCGEditorModule::ClearExecutedStacks

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 67 · prototype

```
void IPCGEditorModule::ClearExecutedStacks(const IPCGGraphExecutionSource * InRootSource)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574754"></a>

## IPCGEditorModule::ClearExecutedStacks

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 68 · prototype

```
void IPCGEditorModule::ClearExecutedStacks(const UPCGGraph * InContainingGraph)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574755"></a>

## IPCGEditorModule::GetExecutedStacksPtrs

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 71 · prototype

```
TArray<FPCGStackSharedPtr> IPCGEditorModule::GetExecutedStacksPtrs(const FPCGStack & BeginningWithStack)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574756"></a>

## IPCGEditorModule::GetExecutedStacksPtrs

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 72 · prototype

```
TArray<FPCGStackSharedPtr> IPCGEditorModule::GetExecutedStacksPtrs(const IPCGGraphExecutionSource * InSource,const UPCGGraph * InSubgraph,bool bOnlyWithSubgraphAsCurrentFrame=true)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574757"></a>

## IPCGEditorModule::NotifyGraphChanged

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 74 · prototype

```
void IPCGEditorModule::NotifyGraphChanged(UPCGGraph * InGraph,EPCGChangeType ChangeType)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574758"></a>

## IPCGEditorModule::ShouldTreatViewportAsGenerationSourceInternal

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 77 · prototype

```
bool IPCGEditorModule::ShouldTreatViewportAsGenerationSourceInternal(const APCGWorldActor * InPCGWorldActor) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574759"></a>

## IPCGEditorModule::SetEditorModule

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorModule.h, строка 80 · prototype

```
void IPCGEditorModule::SetEditorModule(IPCGEditorModule * InModule)
```

[Разбор связанной реализации](symbols-0566.md#sym-565112)

<a id="sym-574760"></a>

## IPCGEditorProgressNotification::~IPCGEditorProgressNotification

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorProgressNotification.h, строка 11 · prototype

```
IPCGEditorProgressNotification::~IPCGEditorProgressNotification()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-574761"></a>

## IPCGEditorProgressNotification::Update

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorProgressNotification.h, строка 13 · prototype

```
void IPCGEditorProgressNotification::Update(uint32 NumRemainingTasks)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574762"></a>

## IPCGEditorProgressNotification::GetNumTasks

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorProgressNotification.h, строка 15 · prototype

```
uint32 IPCGEditorProgressNotification::GetNumTasks() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574763"></a>

## IPCGEditorProgressNotification::GetNumTasksDone

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorProgressNotification.h, строка 16 · prototype

```
uint32 IPCGEditorProgressNotification::GetNumTasksDone() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574764"></a>

## IPCGEditorProgressNotification::GetTextFormat

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorProgressNotification.h, строка 17 · prototype

```
const FTextFormat & IPCGEditorProgressNotification::GetTextFormat() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574765"></a>

## IPCGEditorProgressNotification::Cancel

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorProgressNotification.h, строка 19 · prototype

```
void IPCGEditorProgressNotification::Cancel()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574766"></a>

## IPCGEditorProgressNotification::CanCancel

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorProgressNotification.h, строка 20 · prototype

```
bool IPCGEditorProgressNotification::CanCancel() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574767"></a>

## IPCGEditorProgressNotification::DECLARE_EVENT

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorProgressNotification.h, строка 22 · prototype

```
IPCGEditorProgressNotification::DECLARE_EVENT(IPCGEditorNotification,FCancelTasksEvent)
```

Явное объявление · строки 22–22

```
Объявляет событие. Аргументы объявления — (IPCGEditorNotification,FCancelTasksEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-574768"></a>

## IPCGEditorProgressNotification::OnCancelTasks

Plugins/PCG/Source/PCG/Public/Editor/IPCGEditorProgressNotification.h, строка 23 · prototype

```
FCancelTasksEvent & IPCGEditorProgressNotification::OnCancelTasks()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-574769"></a>

## FPCGGraphCommentNodeData::InitializeFromCommentNode

Plugins/PCG/Source/PCG/Public/Editor/PCGGraphComment.h, строка 22 · prototype

```
void FPCGGraphCommentNodeData::InitializeFromCommentNode(const UEdGraphNode_Comment & CommentNode)
```

[Разбор связанной реализации](symbols-0566.md#sym-565114)

<a id="sym-574770"></a>

## FPCGGraphEditorCustomization::Accepts

Plugins/PCG/Source/PCG/Public/Editor/PCGGraphCustomization.h, строка 58 · prototype

```
UE_API bool FPCGGraphEditorCustomization::Accepts(const FText & InCategory) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565116)

<a id="sym-574771"></a>

## FPCGGraphEditorCustomization::FiltersSubgraphs

Plugins/PCG/Source/PCG/Public/Editor/PCGGraphCustomization.h, строка 59 · prototype

```
UE_API bool FPCGGraphEditorCustomization::FiltersSubgraphs() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565117)

<a id="sym-574772"></a>

## FPCGGraphEditorCustomization::FilterSubgraph

Plugins/PCG/Source/PCG/Public/Editor/PCGGraphCustomization.h, строка 61 · prototype

```
UE_API bool FPCGGraphEditorCustomization::FilterSubgraph(const FSoftObjectPath & InSubgraphPath) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565118)

Комментарий исходника

```
Returns false if path is accepted by the customization
```

<a id="sym-574773"></a>

## FPCGGraphEditorCustomization::FiltersSettings

Plugins/PCG/Source/PCG/Public/Editor/PCGGraphCustomization.h, строка 63 · prototype

```
UE_API bool FPCGGraphEditorCustomization::FiltersSettings() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565119)

<a id="sym-574774"></a>

## FPCGGraphEditorCustomization::FilterSettings

Plugins/PCG/Source/PCG/Public/Editor/PCGGraphCustomization.h, строка 65 · prototype

```
UE_API bool FPCGGraphEditorCustomization::FilterSettings(const TSubclassOf<UPCGSettings> & InSettingsClass) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565120)

Комментарий исходника

```
Returns false if settings is accepted by the customization
```

<a id="sym-574775"></a>

## FPCGGraphEditorCustomization::GetParent

Plugins/PCG/Source/PCG/Public/Editor/PCGGraphCustomization.h, строка 68 · prototype

```
const FPCGGraphEditorCustomization * FPCGGraphEditorCustomization::GetParent() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565115)

<a id="sym-574776"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPCGBlueprintElementChanged,UPCGBlueprintBaseElement *)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCGBlueprintElementChanged,UPCGBlueprintBaseElement *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-574777"></a>

## PCGBlueprintHelper::GetDataDependencies

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 20 · prototype

```
TSet<TObjectPtr<UObject>> PCGBlueprintHelper::GetDataDependencies(UPCGBlueprintBaseElement * InElement)
```

Реализация для этой записи пока не установлена.

<a id="sym-574778"></a>

## UPCGBlueprintBaseElement::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 35 · prototype

```
void UPCGBlueprintBaseElement::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565125)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-574779"></a>

## UPCGBlueprintBaseElement::BeginDestroy

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 36 · prototype

```
void UPCGBlueprintBaseElement::BeginDestroy()
```

[Разбор связанной реализации](symbols-0566.md#sym-565126)

<a id="sym-574780"></a>

## UPCGBlueprintBaseElement::PreSave

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 38 · prototype

```
void UPCGBlueprintBaseElement::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0566.md#sym-565128)

<a id="sym-574781"></a>

## UPCGBlueprintBaseElement::Execute

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 48 · prototype

```
void UPCGBlueprintBaseElement::Execute(const FPCGDataCollection & Input,FPCGDataCollection & Output)
```

Явное объявление · строки 48–48

```
48 Событие UPCGBlueprintBaseElement::Execute допускает переопределение в Blueprint. Нативная точка реализации — Execute_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0566.md#sym-565129)

<a id="sym-574782"></a>

## UPCGBlueprintBaseElement::NodeTitleOverride

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 52 · prototype

```
FName UPCGBlueprintBaseElement::NodeTitleOverride() const
```

Явное объявление · строки 52–52

```
52 Событие UPCGBlueprintBaseElement::NodeTitleOverride допускает переопределение в Blueprint. Нативная точка реализации — NodeTitleOverride_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0566.md#sym-565140)

<a id="sym-574783"></a>

## UPCGBlueprintBaseElement::NodeColorOverride

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 56 · prototype

```
FLinearColor UPCGBlueprintBaseElement::NodeColorOverride() const
```

Явное объявление · строки 56–56

```
56 Событие UPCGBlueprintBaseElement::NodeColorOverride допускает переопределение в Blueprint. Нативная точка реализации — NodeColorOverride_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0566.md#sym-565141)

<a id="sym-574784"></a>

## UPCGBlueprintBaseElement::NodeTypeOverride

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 60 · prototype

```
EPCGSettingsType UPCGBlueprintBaseElement::NodeTypeOverride() const
```

Явное объявление · строки 60–60

```
60 Событие UPCGBlueprintBaseElement::NodeTypeOverride допускает переопределение в Blueprint. Нативная точка реализации — NodeTypeOverride_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0566.md#sym-565142)

<a id="sym-574785"></a>

## UPCGBlueprintBaseElement::DynamicPinTypesOverride

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 64 · prototype

```
int32 UPCGBlueprintBaseElement::DynamicPinTypesOverride(const UPCGSettings * InSettings,const UPCGPin * InPin) const
```

Явное объявление · строки 64–64

```
64 Событие UPCGBlueprintBaseElement::DynamicPinTypesOverride допускает переопределение в Blueprint. Нативная точка реализации — DynamicPinTypesOverride_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0566.md#sym-565144)

<a id="sym-574786"></a>

## UPCGBlueprintBaseElement::IsCacheableOverride

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 68 · prototype

```
bool UPCGBlueprintBaseElement::IsCacheableOverride() const
```

Явное объявление · строки 68–68

```
68 Событие UPCGBlueprintBaseElement::IsCacheableOverride допускает переопределение в Blueprint. Нативная точка реализации — IsCacheableOverride_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0566.md#sym-565143)

<a id="sym-574787"></a>

## UPCGBlueprintBaseElement::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 72 · prototype

```
void UPCGBlueprintBaseElement::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & InPreconfigureInfo)
```

Явное объявление · строки 72–72

```
72 Объявляет событие UPCGBlueprintBaseElement::ApplyPreconfiguredSettings для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-574788"></a>

## UPCGBlueprintBaseElement::CustomInputLabels

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 76 · prototype

```
TSet<FName> UPCGBlueprintBaseElement::CustomInputLabels() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565145)

Комментарий исходника

```
Returns the labels of custom input pins only
```

<a id="sym-574789"></a>

## UPCGBlueprintBaseElement::CustomOutputLabels

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 80 · prototype

```
TSet<FName> UPCGBlueprintBaseElement::CustomOutputLabels() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565146)

Комментарий исходника

```
Returns the labels of custom output pins only
```

<a id="sym-574790"></a>

## UPCGBlueprintBaseElement::GetInputPins

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 83 · prototype

```
TArray<FPCGPinProperties> UPCGBlueprintBaseElement::GetInputPins() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565147)

<a id="sym-574791"></a>

## UPCGBlueprintBaseElement::GetOutputPins

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 86 · prototype

```
TArray<FPCGPinProperties> UPCGBlueprintBaseElement::GetOutputPins() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565148)

<a id="sym-574792"></a>

## UPCGBlueprintBaseElement::GetInputPinByLabel

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 90 · prototype

```
bool UPCGBlueprintBaseElement::GetInputPinByLabel(FName InPinLabel,FPCGPinProperties & OutFoundPin) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565149)

Комментарий исходника

```
Returns true if there is an input pin with the matching label. If found, will copy the pin properties in OutFoundPin
```

<a id="sym-574793"></a>

## UPCGBlueprintBaseElement::GetOutputPinByLabel

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 94 · prototype

```
bool UPCGBlueprintBaseElement::GetOutputPinByLabel(FName InPinLabel,FPCGPinProperties & OutFoundPin) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565150)

Комментарий исходника

```
Returns true if there is an output pin with the matching label. If found, will copy the pin properties in OutFoundPin
```

<a id="sym-574794"></a>

## UPCGBlueprintBaseElement::GetSeedWithContext

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 98 · prototype

```
int32 UPCGBlueprintBaseElement::GetSeedWithContext(const FPCGBlueprintContextHandle & InContextHandle) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565132)

Комментарий исходника

```
Gets the seed from the associated settings & source component
```

<a id="sym-574795"></a>

## UPCGBlueprintBaseElement::GetRandomStreamWithContext

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 102 · prototype

```
FRandomStream UPCGBlueprintBaseElement::GetRandomStreamWithContext(const FPCGBlueprintContextHandle & InContextHandle) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565133)

Комментарий исходника

```
Creates a random stream from the settings & source component
```

<a id="sym-574796"></a>

## UPCGBlueprintBaseElement::Initialize

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 105 · prototype

```
void UPCGBlueprintBaseElement::Initialize()
```

[Разбор связанной реализации](symbols-0566.md#sym-565130)

Комментарий исходника

```
Called after object creation to setup the object callbacks
```

<a id="sym-574797"></a>

## UPCGBlueprintBaseElement::GetContextHandle

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 108 · prototype

```
FPCGBlueprintContextHandle UPCGBlueprintBaseElement::GetContextHandle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565131)

<a id="sym-574798"></a>

## UPCGBlueprintBaseElement::SetCurrentContext

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 111 · prototype

```
void UPCGBlueprintBaseElement::SetCurrentContext(FPCGContext * InCurrentContext)
```

[Разбор связанной реализации](symbols-0566.md#sym-565134)

Комментарий исходника

```
Called after the element duplication during execution to be able to get the context easily - internal call only
```

<a id="sym-574799"></a>

## UPCGBlueprintBaseElement::ResolveContext

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 114 · prototype

```
FPCGContext * UPCGBlueprintBaseElement::ResolveContext()
```

[Разбор связанной реализации](symbols-0566.md#sym-565135)

Комментарий исходника

```
Tries to resolve current Context from thread local BP stack
```

<a id="sym-574800"></a>

## UPCGBlueprintBaseElement::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 118 · prototype

```
void UPCGBlueprintBaseElement::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0566.md#sym-565136)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-574801"></a>

## UPCGBlueprintBaseElement::GetParentClassName

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 122 · prototype

```
FString UPCGBlueprintBaseElement::GetParentClassName()
```

[Разбор связанной реализации](symbols-0566.md#sym-565139)

Комментарий исходника

```
Used for filtering
```

<a id="sym-574802"></a>

## UPCGBlueprintBaseElement::GetWorld

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 126 · prototype

```
UWorld * UPCGBlueprintBaseElement::GetWorld() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565124)

Комментарий исходника

```
Needed to be able to call certain blueprint functions
```

<a id="sym-574803"></a>

## UPCGBlueprintBaseElement::SetInstanceWorld

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 129 · function

```
void UPCGBlueprintBaseElement::SetInstanceWorld(UWorld * World)
```

Выполняет присваивание InstanceWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–129

```
129 Записывает в InstanceWorld значение World
```

<a id="sym-574804"></a>

## UPCGBlueprintBaseElement::BuildCachedPins

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 196 · prototype

```
FPCGAssetCachedPins UPCGBlueprintBaseElement::BuildCachedPins() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565127)

Комментарий исходника

```
Builds and returns list of pins as visible for graph creation purposes.
```

<a id="sym-574805"></a>

## UPCGBlueprintBaseElement::ThrowRequiresGameThreadException

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 200 · prototype

```
void UPCGBlueprintBaseElement::ThrowRequiresGameThreadException(FPCGContext * InContext,const FString & InFunctionName) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565151)

<a id="sym-574806"></a>

## UPCGBlueprintBaseElement::OnDependencyChanged

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 203 · prototype

```
void UPCGBlueprintBaseElement::OnDependencyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0566.md#sym-565138)

<a id="sym-574807"></a>

## UPCGBlueprintBaseElement::UpdateDependencies

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintBaseElement.h, строка 204 · prototype

```
void UPCGBlueprintBaseElement::UpdateDependencies()
```

[Разбор связанной реализации](symbols-0566.md#sym-565137)

<a id="sym-574808"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintDeprecatedElement.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPCGBlueprintChanged,UPCGBlueprintElement *)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCGBlueprintChanged,UPCGBlueprintElement *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-574809"></a>

## UPCGBlueprintElement::ExecuteWithContext

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintDeprecatedElement.h, строка 50 · prototype

```
void UPCGBlueprintElement::ExecuteWithContext(FPCGContext & InContext,const FPCGDataCollection & Input,FPCGDataCollection & Output)
```

Явное объявление · строки 50–50

```
50 Событие UPCGBlueprintElement::ExecuteWithContext допускает переопределение в Blueprint. Нативная точка реализации — ExecuteWithContext_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0563.md#sym-562410)

<a id="sym-574810"></a>

## UPCGBlueprintElement::PointLoopBody

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintDeprecatedElement.h, строка 63 · prototype

```
bool UPCGBlueprintElement::PointLoopBody(const FPCGContext & InContext,const UPCGPointData * InData,const FPCGPoint & InPoint,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata,int64 Iteration) const
```

Явное объявление · строки 63–63

```
63 Объявляет событие UPCGBlueprintElement::PointLoopBody для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-574811"></a>

## UPCGBlueprintElement::VariableLoopBody

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintDeprecatedElement.h, строка 76 · prototype

```
TArray<FPCGPoint> UPCGBlueprintElement::VariableLoopBody(const FPCGContext & InContext,const UPCGPointData * InData,const FPCGPoint & InPoint,UPCGMetadata * OutMetadata,int64 Iteration) const
```

Явное объявление · строки 76–76

```
76 Объявляет событие UPCGBlueprintElement::VariableLoopBody для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-574812"></a>

## UPCGBlueprintElement::NestedLoopBody

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintDeprecatedElement.h, строка 93 · prototype

```
bool UPCGBlueprintElement::NestedLoopBody(const FPCGContext & InContext,const UPCGPointData * InOuterData,const UPCGPointData * InInnerData,const FPCGPoint & InOuterPoint,const FPCGPoint & InInnerPoint,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata,int64 OuterIteration,int64 InnerIteration) const
```

Явное объявление · строки 93–93

```
93 Объявляет событие UPCGBlueprintElement::NestedLoopBody для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-574813"></a>

## UPCGBlueprintElement::IterationLoopBody

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintDeprecatedElement.h, строка 107 · prototype

```
bool UPCGBlueprintElement::IterationLoopBody(const FPCGContext & InContext,int64 Iteration,const UPCGSpatialData * InA,const UPCGSpatialData * InB,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

Явное объявление · строки 107–107

```
107 Объявляет событие UPCGBlueprintElement::IterationLoopBody для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-574814"></a>

## UPCGBlueprintElement::PointLoop

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintDeprecatedElement.h, строка 111 · prototype

```
void UPCGBlueprintElement::PointLoop(FPCGContext & InContext,const UPCGPointData * InData,UPCGPointData * & OutData,UPCGPointData * OptionalOutData=nullptr,bool bGameThread=false) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562411)

Комментарий исходника

```
Calls the PointLoopBody function on all points
```

<a id="sym-574815"></a>

## UPCGBlueprintElement::VariableLoop

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintDeprecatedElement.h, строка 115 · prototype

```
void UPCGBlueprintElement::VariableLoop(FPCGContext & InContext,const UPCGPointData * InData,UPCGPointData * & OutData,UPCGPointData * OptionalOutData=nullptr,bool bGameThread=false) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562413)

Комментарий исходника

```
Calls the VariableLoopBody function on all points, each call can return a variable number of points
```

<a id="sym-574816"></a>

## UPCGBlueprintElement::NestedLoop

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintDeprecatedElement.h, строка 119 · prototype

```
void UPCGBlueprintElement::NestedLoop(FPCGContext & InContext,const UPCGPointData * InOuterData,const UPCGPointData * InInnerData,UPCGPointData * & OutData,UPCGPointData * OptionalOutData=nullptr,bool bGameThread=false) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562415)

Комментарий исходника

```
Calls the NestedLoopBody function on all nested loop pairs (e.g. (o, i) for all o in Outer, i in Inner)
```

<a id="sym-574817"></a>

## UPCGBlueprintElement::IterationLoop

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintDeprecatedElement.h, строка 123 · prototype

```
void UPCGBlueprintElement::IterationLoop(FPCGContext & InContext,int64 NumIterations,UPCGPointData * & OutData,const UPCGSpatialData * OptionalA=nullptr,const UPCGSpatialData * OptionalB=nullptr,UPCGPointData * OptionalOutData=nullptr,bool bGameThread=false) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562417)

Комментарий исходника

```
Calls the IterationLoopBody a fixed number of times, optional parameters are used to potentially initialized the Out Data, but otherwise are used to remove the need to have variables
```

<a id="sym-574818"></a>

## UPCGBlueprintElement::GetRandomStream

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintDeprecatedElement.h, строка 127 · prototype

```
FRandomStream UPCGBlueprintElement::GetRandomStream(FPCGContext & InContext) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562421)

Комментарий исходника

```
Creates a random stream from the settings & source component
```

<a id="sym-574819"></a>

## UPCGBlueprintElement::GetSeed

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintDeprecatedElement.h, строка 131 · prototype

```
int UPCGBlueprintElement::GetSeed(FPCGContext & InContext) const
```

[Разбор связанной реализации](symbols-0563.md#sym-562420)

Комментарий исходника

```
Gets the seed from the associated settings & source component
```

<a id="sym-574820"></a>

## UPCGBlueprintElement::GetContext

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintDeprecatedElement.h, строка 135 · prototype

```
FPCGContext & UPCGBlueprintElement::GetContext() const
```

[Разбор связанной реализации](symbols-0563.md#sym-562419)

Комментарий исходника

```
Retrieves the execution context - note that this will not be valid outside of the Execute functions
```

<a id="sym-574821"></a>

## UPCGBlueprintPointProcessorElement::PointLoop

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintPointProcessorElement.h, строка 31 · prototype

```
void UPCGBlueprintPointProcessorElement::PointLoop(const UPCGBasePointData * InputPointData,UPCGBasePointData * & OutputPointData,bool bGameThread=false)
```

[Разбор связанной реализации](symbols-0566.md#sym-565153)

Комментарий исходника

```
Calls the PointLoopInitialize once and PointLoopBody a fixed number of times.
@param InputPointData	Input point data. Constant, must not be modified.
@param OutputPointData	PointLoop output point data. Can be modified.
@param bGameThread		If true, loop will run single-thread on the game thread.
```

<a id="sym-574822"></a>

## UPCGBlueprintPointProcessorElement::PointLoopInitialize

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintPointProcessorElement.h, строка 41 · prototype

```
void UPCGBlueprintPointProcessorElement::PointLoopInitialize(const UPCGBasePointData * InputPointData,UPCGBasePointData * OutputPointData)
```

Явное объявление · строки 41–41

```
41 Событие UPCGBlueprintPointProcessorElement::PointLoopInitialize допускает переопределение в Blueprint. Нативная точка реализации — PointLoopInitialize_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0566.md#sym-565152)

<a id="sym-574823"></a>

## UPCGBlueprintPointProcessorElement::PointLoopBody

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintPointProcessorElement.h, строка 50 · prototype

```
int32 UPCGBlueprintPointProcessorElement::PointLoopBody(const FPCGPointInputRange & InputRange,FPCGPointOutputRange & OutputRange)
```

Явное объявление · строки 50–50

```
50 Объявляет событие UPCGBlueprintPointProcessorElement::PointLoopBody для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-574824"></a>

## UPCGBlueprintPointProcessorElement::IterationLoop

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintPointProcessorElement.h, строка 61 · prototype

```
void UPCGBlueprintPointProcessorElement::IterationLoop(int32 NumIterations,const UPCGBasePointData * InputPointDataA,const UPCGBasePointData * InputPointDataB,UPCGBasePointData * & OutputPointData,bool bGameThread=false)
```

[Разбор связанной реализации](symbols-0566.md#sym-565159)

Комментарий исходника

```
Calls the IterationLoopInitialize once and IterationLoopBody a fixed number of times. 
@param NumIteration		Number of iterations.
@param InputPointDataA	Optional input point data, can be null. Constant, must not be modified.
@param InputPointDataB	Optional input point data, can be null. Constant, must not be modified.
@param OutputPointData	IterationLoop output point data. Can be modified.
@param bGameThread		If true, loop will run single-thread on the game thread.
```

<a id="sym-574825"></a>

## UPCGBlueprintPointProcessorElement::IterationLoopInitialize

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintPointProcessorElement.h, строка 73 · prototype

```
void UPCGBlueprintPointProcessorElement::IterationLoopInitialize(int32 NumIterations,const UPCGBasePointData * InputPointDataA,const UPCGBasePointData * InputPointDataB,UPCGBasePointData * OutputPointData)
```

Явное объявление · строки 73–73

```
73 Событие UPCGBlueprintPointProcessorElement::IterationLoopInitialize допускает переопределение в Blueprint. Нативная точка реализации — IterationLoopInitialize_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0566.md#sym-565158)

<a id="sym-574826"></a>

## UPCGBlueprintPointProcessorElement::IterationLoopBody

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintPointProcessorElement.h, строка 85 · prototype

```
int32 UPCGBlueprintPointProcessorElement::IterationLoopBody(int32 IterationIndex,const FPCGPointInputRange & InputRangeA,const FPCGPointInputRange & InputRangeB,FPCGPointOutputRange & OutputRange)
```

Явное объявление · строки 85–85

```
85 Объявляет событие UPCGBlueprintPointProcessorElement::IterationLoopBody для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-574827"></a>

## UPCGBlueprintPointProcessorSimpleElement::UPCGBlueprintPointProcessorSimpleElement

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintPointProcessorSimpleElement.h, строка 23 · prototype

```
UPCGBlueprintPointProcessorSimpleElement::UPCGBlueprintPointProcessorSimpleElement()
```

[Разбор связанной реализации](symbols-0566.md#sym-565164)

<a id="sym-574828"></a>

## UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintPointProcessorSimpleElement.h, строка 26 · prototype

```
void UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation(const FPCGDataCollection & Input,FPCGDataCollection & Output)
```

[Разбор связанной реализации](symbols-0566.md#sym-565165)

Комментарий исходника

```
Execute implementation will call the proper loop body based on which is implemented
```

<a id="sym-574829"></a>

## UPCGBlueprintPointProcessorSimpleElement::Initialize

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintPointProcessorSimpleElement.h, строка 30 · prototype

```
void UPCGBlueprintPointProcessorSimpleElement::Initialize(const UPCGBasePointData * InputPointData,UPCGBasePointData * OutputPointData)
```

Явное объявление · строки 30–30

```
30 Объявляет событие UPCGBlueprintPointProcessorSimpleElement::Initialize для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-574830"></a>

## UPCGBlueprintPointProcessorSimpleElement::PointLoopBody

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintPointProcessorSimpleElement.h, строка 42 · prototype

```
bool UPCGBlueprintPointProcessorSimpleElement::PointLoopBody(const UPCGBasePointData * InPointData,const FPCGPoint & InPoint,UPCGBasePointData * OutPointData,FPCGPoint & OutPoint,int64 PointIndex)
```

Явное объявление · строки 42–42

```
42 Объявляет событие UPCGBlueprintPointProcessorSimpleElement::PointLoopBody для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-574831"></a>

## UPCGBlueprintPointProcessorSimpleElement::RangePointLoopBody

Plugins/PCG/Source/PCG/Public/Elements/Blueprint/PCGBlueprintPointProcessorSimpleElement.h, строка 52 · prototype

```
int32 UPCGBlueprintPointProcessorSimpleElement::RangePointLoopBody(const FPCGPointInputRange & InputRange,FPCGPointOutputRange & OutputRange)
```

Явное объявление · строки 52–52

```
52 Объявляет событие UPCGBlueprintPointProcessorSimpleElement::RangePointLoopBody для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-574832"></a>

## UPCGBooleanSelectSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBooleanSelect.h, строка 19 · function

```
FName UPCGBooleanSelectSettings::GetDefaultNodeName() const
```

AST · строки 19–19

```
19 Возвращает FName(TEXT("Select"))
```

<a id="sym-574833"></a>

## UPCGBooleanSelectSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBooleanSelect.h, строка 20 · prototype

```
FText UPCGBooleanSelectSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565174)

<a id="sym-574834"></a>

## UPCGBooleanSelectSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBooleanSelect.h, строка 21 · prototype

```
FText UPCGBooleanSelectSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565175)

<a id="sym-574835"></a>

## UPCGBooleanSelectSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBooleanSelect.h, строка 22 · function

```
EPCGSettingsType UPCGBooleanSelectSettings::GetType() const
```

AST · строки 22–22

```
22 Возвращает EPCGSettingsType::ControlFlow
```

<a id="sym-574836"></a>

## UPCGBooleanSelectSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBooleanSelect.h, строка 25 · function

```
bool UPCGBooleanSelectSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-574837"></a>

## UPCGBooleanSelectSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBooleanSelect.h, строка 26 · prototype

```
FPCGDataTypeIdentifier UPCGBooleanSelectSettings::GetCurrentPinTypesID(const UPCGPin * Pin) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565176)

<a id="sym-574838"></a>

## UPCGBooleanSelectSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBooleanSelect.h, строка 29 · prototype

```
TArray<FPCGPinProperties> UPCGBooleanSelectSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565177)

<a id="sym-574839"></a>

## UPCGBooleanSelectSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBooleanSelect.h, строка 30 · prototype

```
TArray<FPCGPinProperties> UPCGBooleanSelectSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565178)

<a id="sym-574840"></a>

## UPCGBooleanSelectSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBooleanSelect.h, строка 31 · prototype

```
FPCGElementPtr UPCGBooleanSelectSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565179)

<a id="sym-574841"></a>

## UPCGBooleanSelectSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBooleanSelect.h, строка 33 · function

```
bool UPCGBooleanSelectSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-574842"></a>

## FPCGBooleanSelectElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBooleanSelect.h, строка 45 · prototype

```
bool FPCGBooleanSelectElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565180)

<a id="sym-574843"></a>

## FPCGBooleanSelectElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBooleanSelect.h, строка 46 · function

```
bool FPCGBooleanSelectElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-574844"></a>

## FPCGBooleanSelectElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBooleanSelect.h, строка 47 · function

```
bool FPCGBooleanSelectElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-574845"></a>

## UPCGBranchSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBranch.h, строка 25 · function

```
FName UPCGBranchSettings::GetDefaultNodeName() const
```

AST · строки 25–25

```
25 Возвращает FName(TEXT("Branch"))
```

<a id="sym-574846"></a>

## UPCGBranchSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBranch.h, строка 26 · prototype

```
FText UPCGBranchSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565181)

<a id="sym-574847"></a>

## UPCGBranchSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBranch.h, строка 27 · prototype

```
FText UPCGBranchSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565182)

<a id="sym-574848"></a>

## UPCGBranchSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBranch.h, строка 28 · function

```
EPCGSettingsType UPCGBranchSettings::GetType() const
```

AST · строки 28–28

```
28 Возвращает EPCGSettingsType::ControlFlow
```

<a id="sym-574849"></a>

## UPCGBranchSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBranch.h, строка 30 · function

```
bool UPCGBranchSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-574850"></a>

## UPCGBranchSettings::OutputPinsCanBeDeactivated

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBranch.h, строка 31 · function

```
bool UPCGBranchSettings::OutputPinsCanBeDeactivated() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-574851"></a>

## UPCGBranchSettings::IsPinStaticallyActive

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBranch.h, строка 32 · prototype

```
bool UPCGBranchSettings::IsPinStaticallyActive(const FName & PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565186)

<a id="sym-574852"></a>

## UPCGBranchSettings::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBranch.h, строка 34 · prototype

```
bool UPCGBranchSettings::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565187)

<a id="sym-574853"></a>

## UPCGBranchSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBranch.h, строка 38 · prototype

```
EPCGChangeType UPCGBranchSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565183)

<a id="sym-574854"></a>

## UPCGBranchSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBranch.h, строка 39 · function

```
bool UPCGBranchSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-574855"></a>

## UPCGBranchSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBranch.h, строка 41 · prototype

```
TArray<FPCGPinProperties> UPCGBranchSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565184)

<a id="sym-574856"></a>

## UPCGBranchSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBranch.h, строка 42 · prototype

```
FPCGElementPtr UPCGBranchSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565185)

<a id="sym-574857"></a>

## FPCGBranchElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBranch.h, строка 53 · prototype

```
bool FPCGBranchElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565188)

<a id="sym-574858"></a>

## FPCGBranchElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBranch.h, строка 54 · function

```
bool FPCGBranchElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-574859"></a>

## FPCGBranchElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGBranch.h, строка 55 · function

```
bool FPCGBranchElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-574860"></a>

## UPCGControlFlowSettings::HasExecutionDependencyPin

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGControlFlow.h, строка 18 · function

```
bool UPCGControlFlowSettings::HasExecutionDependencyPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–18

```
18 Возвращает false
```

<a id="sym-574861"></a>

## FEnumSelector::GetDisplayName

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGControlFlow.h, строка 33 · prototype

```
UE_API FText FEnumSelector::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565189)

<a id="sym-574862"></a>

## FEnumSelector::GetCultureInvariantDisplayName

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGControlFlow.h, строка 34 · prototype

```
UE_API FString FEnumSelector::GetCultureInvariantDisplayName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565190)

<a id="sym-574863"></a>

## UPCGMultiSelectSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 23 · prototype

```
void UPCGMultiSelectSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565191)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-574864"></a>

## UPCGMultiSelectSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 26 · prototype

```
void UPCGMultiSelectSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0566.md#sym-565195)

<a id="sym-574865"></a>

## UPCGMultiSelectSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 30 · function

```
FName UPCGMultiSelectSettings::GetDefaultNodeName() const
```

AST · строки 30–30

```
30 Возвращает FName(TEXT("Select (Multi)"))
```

<a id="sym-574866"></a>

## UPCGMultiSelectSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 31 · prototype

```
FText UPCGMultiSelectSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565196)

<a id="sym-574867"></a>

## UPCGMultiSelectSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 32 · prototype

```
FText UPCGMultiSelectSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565197)

<a id="sym-574868"></a>

## UPCGMultiSelectSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 33 · function

```
EPCGSettingsType UPCGMultiSelectSettings::GetType() const
```

AST · строки 33–33

```
33 Возвращает EPCGSettingsType::ControlFlow
```

<a id="sym-574869"></a>

## UPCGMultiSelectSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 36 · function

```
bool UPCGMultiSelectSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-574870"></a>

## UPCGMultiSelectSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 37 · prototype

```
FPCGDataTypeIdentifier UPCGMultiSelectSettings::GetCurrentPinTypesID(const UPCGPin * Pin) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565198)

<a id="sym-574871"></a>

## UPCGMultiSelectSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 38 · prototype

```
FString UPCGMultiSelectSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565201)

<a id="sym-574872"></a>

## UPCGMultiSelectSettings::HasFlippedTitleLines

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 39 · function

```
bool UPCGMultiSelectSettings::HasFlippedTitleLines() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-574873"></a>

## UPCGMultiSelectSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 42 · prototype

```
TArray<FPCGPinProperties> UPCGMultiSelectSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565202)

<a id="sym-574874"></a>

## UPCGMultiSelectSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 43 · prototype

```
TArray<FPCGPinProperties> UPCGMultiSelectSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565203)

<a id="sym-574875"></a>

## UPCGMultiSelectSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 44 · prototype

```
FPCGElementPtr UPCGMultiSelectSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565204)

<a id="sym-574876"></a>

## UPCGMultiSelectSettings::OnOverrideSettingsDuplicatedInternal

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 45 · prototype

```
void UPCGMultiSelectSettings::OnOverrideSettingsDuplicatedInternal(bool bSkippedPostLoad)
```

[Разбор связанной реализации](symbols-0566.md#sym-565194)

<a id="sym-574877"></a>

## UPCGMultiSelectSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 47 · function

```
bool UPCGMultiSelectSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-574878"></a>

## UPCGMultiSelectSettings::UpdateSettings

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 85 · prototype

```
void UPCGMultiSelectSettings::UpdateSettings()
```

[Разбор связанной реализации](symbols-0566.md#sym-565193)

Комментарий исходника

```
To be called after the settings are modified directly in native code.
```

<a id="sym-574879"></a>

## UPCGMultiSelectSettings::IsValuePresent

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 89 · prototype

```
bool UPCGMultiSelectSettings::IsValuePresent(int32 Value) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565205)

Комментарий исходника

```
Returns true if the integer value exists in the user defined array.
```

<a id="sym-574880"></a>

## UPCGMultiSelectSettings::IsValuePresent

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 92 · prototype

```
bool UPCGMultiSelectSettings::IsValuePresent(const FString & Value) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565206)

Комментарий исходника

```
Returns true if the string value exists in the user defined array.
```

<a id="sym-574881"></a>

## UPCGMultiSelectSettings::IsValuePresent

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 95 · prototype

```
bool UPCGMultiSelectSettings::IsValuePresent(int64 Value) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565207)

Комментарий исходника

```
Returns true if the enum value exists within the enum class.
```

<a id="sym-574882"></a>

## UPCGMultiSelectSettings::GetSelectedPinLabel

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 98 · prototype

```
bool UPCGMultiSelectSettings::GetSelectedPinLabel(FName & OutSelectedPinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565208)

Комментарий исходника

```
Helper function to use the appropriate selection value to determine the current selection. Returns true if it succeeds or false if the value is invalid.
```

<a id="sym-574883"></a>

## UPCGMultiSelectSettings::CachePinLabels

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 100 · prototype

```
void UPCGMultiSelectSettings::CachePinLabels()
```

[Разбор связанной реализации](symbols-0566.md#sym-565209)

<a id="sym-574884"></a>

## UPCGMultiSelectSettings::CacheEnumValueToPinLabelsMapping

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 102 · prototype

```
void UPCGMultiSelectSettings::CacheEnumValueToPinLabelsMapping() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565211)

<a id="sym-574885"></a>

## FPCGMultiSelectElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 108 · prototype

```
bool FPCGMultiSelectElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565212)

<a id="sym-574886"></a>

## FPCGMultiSelectElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 109 · function

```
bool FPCGMultiSelectElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–109

```
109 Возвращает true
```

<a id="sym-574887"></a>

## FPCGMultiSelectElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGMultiSelect.h, строка 110 · function

```
bool FPCGMultiSelectElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 110–110

```
110 Возвращает true
```

<a id="sym-574888"></a>

## UPCGPlatformSwitchSettings::PreSave

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 18 · prototype

```
void UPCGPlatformSwitchSettings::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0566.md#sym-565216)

<a id="sym-574889"></a>

## UPCGPlatformSwitchSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 24 · function

```
FName UPCGPlatformSwitchSettings::GetDefaultNodeName() const
```

AST · строки 24–24

```
24 Возвращает FName(TEXT("PlatformSwitch"))
```

<a id="sym-574890"></a>

## UPCGPlatformSwitchSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 25 · function

```
FText UPCGPlatformSwitchSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "FPCGPlatformSwitchElement", "NodeTitle", "Platform Switch". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает NSLOCTEXT("FPCGPlatformSwitchElement", "NodeTitle", "Platform Switch")
```

<a id="sym-574891"></a>

## UPCGPlatformSwitchSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 26 · prototype

```
FText UPCGPlatformSwitchSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565217)

<a id="sym-574892"></a>

## UPCGPlatformSwitchSettings::IsPinStaticallyActive

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 28 · prototype

```
bool UPCGPlatformSwitchSettings::IsPinStaticallyActive(const FName & PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565214)

<a id="sym-574893"></a>

## UPCGPlatformSwitchSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 29 · prototype

```
FString UPCGPlatformSwitchSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565215)

<a id="sym-574894"></a>

## UPCGPlatformSwitchSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 33 · prototype

```
EPCGChangeType UPCGPlatformSwitchSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565218)

<a id="sym-574895"></a>

## UPCGPlatformSwitchSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 34 · function

```
bool UPCGPlatformSwitchSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-574896"></a>

## UPCGPlatformSwitchSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 36 · prototype

```
TArray<FPCGPinProperties> UPCGPlatformSwitchSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565220)

<a id="sym-574897"></a>

## UPCGPlatformSwitchSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 37 · prototype

```
TArray<FPCGPinProperties> UPCGPlatformSwitchSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565221)

<a id="sym-574898"></a>

## UPCGPlatformSwitchSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 38 · prototype

```
FPCGElementPtr UPCGPlatformSwitchSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565222)

<a id="sym-574899"></a>

## UPCGPlatformSwitchSettings::GetSanitizedPlatforms

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 43 · prototype

```
TArray<FName> UPCGPlatformSwitchSettings::GetSanitizedPlatforms() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565226)

Комментарий исходника

```
Get the users selection, sanitized to remove None and duplicates.
```

<a id="sym-574900"></a>

## UPCGPlatformSwitchSettings::GetCurrentPlatformInfo

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 46 · prototype

```
bool UPCGPlatformSwitchSettings::GetCurrentPlatformInfo(FName & OutPlatform,FName & OutPlatformGroup) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565225)

Комментарий исходника

```
Returns current platform and platform group, either by querying from editor or by using cooked values.
```

<a id="sym-574901"></a>

## UPCGPlatformSwitchSettings::IsPlatformSelected

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 49 · prototype

```
bool UPCGPlatformSwitchSettings::IsPlatformSelected(FName InPlatform) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565223)

Комментарий исходника

```
Returns true if platform or platform group included in user's selection.
```

<a id="sym-574902"></a>

## UPCGPlatformSwitchSettings::IsPlatformSelected

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 50 · prototype

```
bool UPCGPlatformSwitchSettings::IsPlatformSelected(FName InPlatform,FName InCurrentPlatform,FName InCurrentPlatformGroup) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565224)

<a id="sym-574903"></a>

## UPCGPlatformSwitchSettings::GetPlatformOptions

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 55 · prototype

```
TArray<FName> UPCGPlatformSwitchSettings::GetPlatformOptions() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565219)

<a id="sym-574904"></a>

## FPCGPlatformSwitchElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 74 · prototype

```
bool FPCGPlatformSwitchElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565227)

<a id="sym-574905"></a>

## FPCGPlatformSwitchElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 75 · function

```
bool FPCGPlatformSwitchElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-574906"></a>

## FPCGPlatformSwitchElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitch.h, строка 76 · function

```
bool FPCGPlatformSwitchElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–76

```
76 Возвращает true
```

<a id="sym-574907"></a>

## UPCGPlatformSwitchSettingsBase::PostInitProperties

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitchBase.h, строка 18 · prototype

```
void UPCGPlatformSwitchSettingsBase::PostInitProperties()
```

[Разбор связанной реализации](symbols-0566.md#sym-565228)

<a id="sym-574908"></a>

## UPCGPlatformSwitchSettingsBase::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitchBase.h, строка 19 · prototype

```
void UPCGPlatformSwitchSettingsBase::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565229)

<a id="sym-574909"></a>

## UPCGPlatformSwitchSettingsBase::PostDuplicate

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitchBase.h, строка 20 · prototype

```
void UPCGPlatformSwitchSettingsBase::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0566.md#sym-565230)

<a id="sym-574910"></a>

## UPCGPlatformSwitchSettingsBase::PostEditImport

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitchBase.h, строка 21 · prototype

```
void UPCGPlatformSwitchSettingsBase::PostEditImport()
```

[Разбор связанной реализации](symbols-0566.md#sym-565231)

<a id="sym-574911"></a>

## UPCGPlatformSwitchSettingsBase::BeginDestroy

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitchBase.h, строка 22 · prototype

```
void UPCGPlatformSwitchSettingsBase::BeginDestroy()
```

[Разбор связанной реализации](symbols-0566.md#sym-565232)

<a id="sym-574912"></a>

## UPCGPlatformSwitchSettingsBase::GetType

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitchBase.h, строка 28 · function

```
EPCGSettingsType UPCGPlatformSwitchSettingsBase::GetType() const
```

AST · строки 28–28

```
28 Возвращает EPCGSettingsType::ControlFlow
```

<a id="sym-574913"></a>

## UPCGPlatformSwitchSettingsBase::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitchBase.h, строка 30 · function

```
bool UPCGPlatformSwitchSettingsBase::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-574914"></a>

## UPCGPlatformSwitchSettingsBase::HasFlippedTitleLines

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitchBase.h, строка 31 · function

```
bool UPCGPlatformSwitchSettingsBase::HasFlippedTitleLines() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-574915"></a>

## UPCGPlatformSwitchSettingsBase::CanCullTaskIfUnwired

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitchBase.h, строка 32 · function

```
bool UPCGPlatformSwitchSettingsBase::CanCullTaskIfUnwired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-574916"></a>

## UPCGPlatformSwitchSettingsBase::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitchBase.h, строка 33 · prototype

```
bool UPCGPlatformSwitchSettingsBase::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565236)

<a id="sym-574917"></a>

## UPCGPlatformSwitchSettingsBase::SetupPreviewPlatformChangeEvents

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitchBase.h, строка 38 · prototype

```
void UPCGPlatformSwitchSettingsBase::SetupPreviewPlatformChangeEvents()
```

[Разбор связанной реализации](symbols-0566.md#sym-565233)

<a id="sym-574918"></a>

## UPCGPlatformSwitchSettingsBase::TearDownPreviewPlatformChangeEvents

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitchBase.h, строка 39 · prototype

```
void UPCGPlatformSwitchSettingsBase::TearDownPreviewPlatformChangeEvents()
```

[Разбор связанной реализации](symbols-0566.md#sym-565234)

<a id="sym-574919"></a>

## UPCGPlatformSwitchSettingsBase::OnPreviewPlatformChanged

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGPlatformSwitchBase.h, строка 40 · prototype

```
void UPCGPlatformSwitchSettingsBase::OnPreviewPlatformChanged(EShaderPlatform NewShaderPlatform)
```

[Разбор связанной реализации](symbols-0566.md#sym-565235)

<a id="sym-574920"></a>

## UPCGQualityBranchSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualityBranch.h, строка 20 · function

```
FName UPCGQualityBranchSettings::GetDefaultNodeName() const
```

AST · строки 20–20

```
20 Возвращает FName(TEXT("RuntimeQualityBranch"))
```

<a id="sym-574921"></a>

## UPCGQualityBranchSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualityBranch.h, строка 21 · function

```
FText UPCGQualityBranchSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "FPCGQualityBranchElement", "NodeTitle", "Runtime Quality Branch". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("FPCGQualityBranchElement", "NodeTitle", "Runtime Quality Branch")
```

<a id="sym-574922"></a>

## UPCGQualityBranchSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualityBranch.h, строка 22 · prototype

```
FText UPCGQualityBranchSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565237)

<a id="sym-574923"></a>

## UPCGQualityBranchSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualityBranch.h, строка 23 · function

```
EPCGSettingsType UPCGQualityBranchSettings::GetType() const
```

AST · строки 23–23

```
23 Возвращает EPCGSettingsType::ControlFlow
```

<a id="sym-574924"></a>

## UPCGQualityBranchSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualityBranch.h, строка 25 · prototype

```
FString UPCGQualityBranchSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565238)

<a id="sym-574925"></a>

## UPCGQualityBranchSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualityBranch.h, строка 26 · function

```
bool UPCGQualityBranchSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-574926"></a>

## UPCGQualityBranchSettings::OutputPinsCanBeDeactivated

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualityBranch.h, строка 27 · function

```
bool UPCGQualityBranchSettings::OutputPinsCanBeDeactivated() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-574927"></a>

## UPCGQualityBranchSettings::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualityBranch.h, строка 28 · prototype

```
bool UPCGQualityBranchSettings::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565239)

<a id="sym-574928"></a>

## UPCGQualityBranchSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualityBranch.h, строка 31 · prototype

```
TArray<FPCGPinProperties> UPCGQualityBranchSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565240)

<a id="sym-574929"></a>

## UPCGQualityBranchSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualityBranch.h, строка 32 · prototype

```
FPCGElementPtr UPCGQualityBranchSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565241)

<a id="sym-574930"></a>

## UPCGQualityBranchSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualityBranch.h, строка 34 · function

```
bool UPCGQualityBranchSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-574931"></a>

## FPCGQualityBranchElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualityBranch.h, строка 58 · prototype

```
void FPCGQualityBranchElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565242)

<a id="sym-574932"></a>

## FPCGQualityBranchElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualityBranch.h, строка 61 · prototype

```
bool FPCGQualityBranchElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565243)

<a id="sym-574933"></a>

## FPCGQualityBranchElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualityBranch.h, строка 62 · function

```
bool FPCGQualityBranchElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-574934"></a>

## FPCGQualityBranchElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualityBranch.h, строка 63 · function

```
bool FPCGQualityBranchElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-574935"></a>

## UPCGQualitySelectSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualitySelect.h, строка 20 · function

```
FName UPCGQualitySelectSettings::GetDefaultNodeName() const
```

AST · строки 20–20

```
20 Возвращает FName(TEXT("RuntimeQualitySelect"))
```

<a id="sym-574936"></a>

## UPCGQualitySelectSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualitySelect.h, строка 21 · function

```
FText UPCGQualitySelectSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "FPCGQualitySelectElement", "NodeTitle", "Runtime Quality Select". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("FPCGQualitySelectElement", "NodeTitle", "Runtime Quality Select")
```

<a id="sym-574937"></a>

## UPCGQualitySelectSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualitySelect.h, строка 22 · prototype

```
FText UPCGQualitySelectSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565245)

<a id="sym-574938"></a>

## UPCGQualitySelectSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualitySelect.h, строка 23 · function

```
EPCGSettingsType UPCGQualitySelectSettings::GetType() const
```

AST · строки 23–23

```
23 Возвращает EPCGSettingsType::ControlFlow
```

<a id="sym-574939"></a>

## UPCGQualitySelectSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualitySelect.h, строка 25 · prototype

```
FString UPCGQualitySelectSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565246)

<a id="sym-574940"></a>

## UPCGQualitySelectSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualitySelect.h, строка 26 · function

```
bool UPCGQualitySelectSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-574941"></a>

## UPCGQualitySelectSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualitySelect.h, строка 27 · prototype

```
FPCGDataTypeIdentifier UPCGQualitySelectSettings::GetCurrentPinTypesID(const UPCGPin * Pin) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565247)

<a id="sym-574942"></a>

## UPCGQualitySelectSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualitySelect.h, строка 30 · prototype

```
TArray<FPCGPinProperties> UPCGQualitySelectSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565250)

<a id="sym-574943"></a>

## UPCGQualitySelectSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualitySelect.h, строка 31 · prototype

```
TArray<FPCGPinProperties> UPCGQualitySelectSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565251)

<a id="sym-574944"></a>

## UPCGQualitySelectSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualitySelect.h, строка 32 · prototype

```
FPCGElementPtr UPCGQualitySelectSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565252)

<a id="sym-574945"></a>

## UPCGQualitySelectSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualitySelect.h, строка 34 · function

```
bool UPCGQualitySelectSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-574946"></a>

## FPCGQualitySelectElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualitySelect.h, строка 58 · prototype

```
void FPCGQualitySelectElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565253)

<a id="sym-574947"></a>

## FPCGQualitySelectElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualitySelect.h, строка 61 · prototype

```
bool FPCGQualitySelectElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565254)

<a id="sym-574948"></a>

## FPCGQualitySelectElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualitySelect.h, строка 62 · function

```
bool FPCGQualitySelectElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-574949"></a>

## FPCGQualitySelectElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGQualitySelect.h, строка 63 · function

```
bool FPCGQualitySelectElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–63

```
63 Возвращает true
```

<a id="sym-574950"></a>

## UPCGShaderFeatureLevelSwitchSettings::PreSave

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 20 · prototype

```
void UPCGShaderFeatureLevelSwitchSettings::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0566.md#sym-565260)

<a id="sym-574951"></a>

## UPCGShaderFeatureLevelSwitchSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 26 · function

```
FName UPCGShaderFeatureLevelSwitchSettings::GetDefaultNodeName() const
```

AST · строки 26–26

```
26 Возвращает FName(TEXT("ShaderFeatureLevelSwitch"))
```

<a id="sym-574952"></a>

## UPCGShaderFeatureLevelSwitchSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 27 · function

```
FText UPCGShaderFeatureLevelSwitchSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGShaderFeatureLevelSwitchElement", "NodeTitle", "Max Shader Feature Level Switch". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает NSLOCTEXT("PCGShaderFeatureLevelSwitchElement", "NodeTitle", "Max Shader Feature Level Switch")
```

<a id="sym-574953"></a>

## UPCGShaderFeatureLevelSwitchSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 28 · prototype

```
FText UPCGShaderFeatureLevelSwitchSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565261)

<a id="sym-574954"></a>

## UPCGShaderFeatureLevelSwitchSettings::IsPinStaticallyActive

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 30 · prototype

```
bool UPCGShaderFeatureLevelSwitchSettings::IsPinStaticallyActive(const FName & PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565258)

<a id="sym-574955"></a>

## UPCGShaderFeatureLevelSwitchSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 31 · prototype

```
FString UPCGShaderFeatureLevelSwitchSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565259)

<a id="sym-574956"></a>

## UPCGShaderFeatureLevelSwitchSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 35 · prototype

```
EPCGChangeType UPCGShaderFeatureLevelSwitchSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565262)

<a id="sym-574957"></a>

## UPCGShaderFeatureLevelSwitchSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 36 · function

```
bool UPCGShaderFeatureLevelSwitchSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-574958"></a>

## UPCGShaderFeatureLevelSwitchSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 38 · prototype

```
TArray<FPCGPinProperties> UPCGShaderFeatureLevelSwitchSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565264)

<a id="sym-574959"></a>

## UPCGShaderFeatureLevelSwitchSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 39 · prototype

```
TArray<FPCGPinProperties> UPCGShaderFeatureLevelSwitchSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565265)

<a id="sym-574960"></a>

## UPCGShaderFeatureLevelSwitchSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 40 · prototype

```
FPCGElementPtr UPCGShaderFeatureLevelSwitchSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565266)

<a id="sym-574961"></a>

## UPCGShaderFeatureLevelSwitchSettings::GetSanitizedRHIFeatureLevels

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 45 · prototype

```
TArray<ERHIFeatureLevel::Type> UPCGShaderFeatureLevelSwitchSettings::GetSanitizedRHIFeatureLevels() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565270)

Комментарий исходника

```
Get the users selection, sanitized to remove None and duplicates.
```

<a id="sym-574962"></a>

## UPCGShaderFeatureLevelSwitchSettings::GetSanitizedRHIFeatureLevelNames

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 46 · prototype

```
TArray<FName> UPCGShaderFeatureLevelSwitchSettings::GetSanitizedRHIFeatureLevelNames() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565271)

<a id="sym-574963"></a>

## UPCGShaderFeatureLevelSwitchSettings::GetCurrentShaderFeatureLevel

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 49 · prototype

```
ERHIFeatureLevel::Type UPCGShaderFeatureLevelSwitchSettings::GetCurrentShaderFeatureLevel() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565269)

Комментарий исходника

```
Returns current platform and platform group, either by querying from editor or by using cooked values.
```

<a id="sym-574964"></a>

## UPCGShaderFeatureLevelSwitchSettings::IsRHIFeatureLevelSelected

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 52 · prototype

```
bool UPCGShaderFeatureLevelSwitchSettings::IsRHIFeatureLevelSelected(ERHIFeatureLevel::Type InFeatureLevel,ERHIFeatureLevel::Type InCurrentFeatureLevel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565267)

Комментарий исходника

```
Returns true if given shader feature level included in users selection.
```

<a id="sym-574965"></a>

## UPCGShaderFeatureLevelSwitchSettings::IsRHIFeatureLevelSelected

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 53 · prototype

```
bool UPCGShaderFeatureLevelSwitchSettings::IsRHIFeatureLevelSelected(FName InFeatureLevelName,ERHIFeatureLevel::Type InCurrentFeatureLevel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565268)

<a id="sym-574966"></a>

## UPCGShaderFeatureLevelSwitchSettings::GetRHIFeatureLevelOptions

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 58 · prototype

```
TArray<FName> UPCGShaderFeatureLevelSwitchSettings::GetRHIFeatureLevelOptions() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565263)

<a id="sym-574967"></a>

## FPCGShaderFeatureLevelSwitchElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 73 · prototype

```
bool FPCGShaderFeatureLevelSwitchElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565272)

<a id="sym-574968"></a>

## FPCGShaderFeatureLevelSwitchElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 74 · function

```
bool FPCGShaderFeatureLevelSwitchElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-574969"></a>

## FPCGShaderFeatureLevelSwitchElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.h, строка 75 · function

```
bool FPCGShaderFeatureLevelSwitchElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-574970"></a>

## UPCGSwitchSettings::PostLoad

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 23 · prototype

```
void UPCGSwitchSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0566.md#sym-565273)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-574971"></a>

## UPCGSwitchSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 26 · prototype

```
void UPCGSwitchSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0566.md#sym-565276)

<a id="sym-574972"></a>

## UPCGSwitchSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 30 · function

```
FName UPCGSwitchSettings::GetDefaultNodeName() const
```

AST · строки 30–30

```
30 Возвращает FName(TEXT("Switch"))
```

<a id="sym-574973"></a>

## UPCGSwitchSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 31 · prototype

```
FText UPCGSwitchSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565277)

<a id="sym-574974"></a>

## UPCGSwitchSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 32 · prototype

```
FText UPCGSwitchSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565278)

<a id="sym-574975"></a>

## UPCGSwitchSettings::GetType

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 33 · function

```
EPCGSettingsType UPCGSwitchSettings::GetType() const
```

AST · строки 33–33

```
33 Возвращает EPCGSettingsType::ControlFlow
```

<a id="sym-574976"></a>

## UPCGSwitchSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 35 · function

```
bool UPCGSwitchSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-574977"></a>

## UPCGSwitchSettings::OutputPinsCanBeDeactivated

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 36 · function

```
bool UPCGSwitchSettings::OutputPinsCanBeDeactivated() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-574978"></a>

## UPCGSwitchSettings::IsPinStaticallyActive

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 37 · prototype

```
bool UPCGSwitchSettings::IsPinStaticallyActive(const FName & PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565279)

<a id="sym-574979"></a>

## UPCGSwitchSettings::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 38 · prototype

```
bool UPCGSwitchSettings::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565294)

<a id="sym-574980"></a>

## UPCGSwitchSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 40 · prototype

```
FString UPCGSwitchSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565280)

<a id="sym-574981"></a>

## UPCGSwitchSettings::HasFlippedTitleLines

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 41 · function

```
bool UPCGSwitchSettings::HasFlippedTitleLines() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-574982"></a>

## UPCGSwitchSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 45 · prototype

```
EPCGChangeType UPCGSwitchSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565281)

<a id="sym-574983"></a>

## UPCGSwitchSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 46 · function

```
bool UPCGSwitchSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-574984"></a>

## UPCGSwitchSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 48 · prototype

```
TArray<FPCGPinProperties> UPCGSwitchSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565282)

<a id="sym-574985"></a>

## UPCGSwitchSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 49 · prototype

```
TArray<FPCGPinProperties> UPCGSwitchSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565283)

<a id="sym-574986"></a>

## UPCGSwitchSettings::CreateElement

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 50 · prototype

```
FPCGElementPtr UPCGSwitchSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565284)

<a id="sym-574987"></a>

## UPCGSwitchSettings::OnOverrideSettingsDuplicatedInternal

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 51 · prototype

```
void UPCGSwitchSettings::OnOverrideSettingsDuplicatedInternal(bool bSkippedPostLoad)
```

[Разбор связанной реализации](symbols-0566.md#sym-565275)

<a id="sym-574988"></a>

## UPCGSwitchSettings::IsSwitchDynamic

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 55 · prototype

```
bool UPCGSwitchSettings::IsSwitchDynamic() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565285)

Комментарий исходника

```
Switch is dynamic if selection value is overridden / cannot be determined prior to execution.
```

<a id="sym-574989"></a>

## UPCGSwitchSettings::UpdateSettings

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 91 · prototype

```
void UPCGSwitchSettings::UpdateSettings()
```

[Разбор связанной реализации](symbols-0566.md#sym-565274)

Комментарий исходника

```
To be called after the settings are modified directly in native code.
```

<a id="sym-574990"></a>

## UPCGSwitchSettings::IsValuePresent

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 95 · prototype

```
bool UPCGSwitchSettings::IsValuePresent(int32 Value) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565286)

Комментарий исходника

```
Returns true if the integer value exists in the user defined options.
```

<a id="sym-574991"></a>

## UPCGSwitchSettings::IsValuePresent

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 98 · prototype

```
bool UPCGSwitchSettings::IsValuePresent(const FString & Value) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565287)

Комментарий исходника

```
Returns true if the string value exists in the user defined options.
```

<a id="sym-574992"></a>

## UPCGSwitchSettings::IsValuePresent

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 101 · prototype

```
bool UPCGSwitchSettings::IsValuePresent(int64 Value) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565288)

Комментарий исходника

```
Returns true if the enum value exists within the selected enum class.
```

<a id="sym-574993"></a>

## UPCGSwitchSettings::GetSelectedOutputPinIndex

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 104 · prototype

```
int UPCGSwitchSettings::GetSelectedOutputPinIndex() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565289)

Комментарий исходника

```
Returns the index of the currently selected pin.
```

<a id="sym-574994"></a>

## UPCGSwitchSettings::GetSelectedPinLabel

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 107 · prototype

```
bool UPCGSwitchSettings::GetSelectedPinLabel(FName & OutSelectedPinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565290)

Комментарий исходника

```
Helper function to use the appropriate selection value to determine the current selection. Returns true if it succeeds or false if the value is invalid.
```

<a id="sym-574995"></a>

## UPCGSwitchSettings::CachePinLabels

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 109 · prototype

```
void UPCGSwitchSettings::CachePinLabels()
```

[Разбор связанной реализации](symbols-0566.md#sym-565291)

<a id="sym-574996"></a>

## UPCGSwitchSettings::CacheEnumValueToPinLabelsMapping

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 111 · prototype

```
void UPCGSwitchSettings::CacheEnumValueToPinLabelsMapping() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565293)

<a id="sym-574997"></a>

## FPCGSwitchElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 117 · prototype

```
bool FPCGSwitchElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565295)

<a id="sym-574998"></a>

## FPCGSwitchElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 118 · function

```
bool FPCGSwitchElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–118

```
118 Возвращает true
```

<a id="sym-574999"></a>

## FPCGSwitchElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGSwitch.h, строка 119 · function

```
bool FPCGSwitchElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 119–119

```
119 Возвращает true
```

<a id="sym-575000"></a>

## UPCGWaitSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/Elements/ControlFlow/PCGWait.h, строка 22 · function

```
FName UPCGWaitSettings::GetDefaultNodeName() const
```

AST · строки 22–22

```
22 Возвращает FName(TEXT("Wait"))
```

