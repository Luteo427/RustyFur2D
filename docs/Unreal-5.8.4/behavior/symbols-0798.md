# Записи 797001–798000

[По модулям](README.md) · [Предыдущий том](symbols-0797.md) · [Следующий том](symbols-0799.md)

<a id="sym-797001"></a>

## UZoneShapeComponent::CreateSceneProxy

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 64 · prototype

```
UE_API FPrimitiveSceneProxy * UZoneShapeComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0797.md#sym-796637)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-797002"></a>

## UZoneShapeComponent::UpdateShape

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 69 · prototype

```
UE_API void UZoneShapeComponent::UpdateShape()
```

[Разбор связанной реализации](symbols-0797.md#sym-796619)

Комментарий исходника

```
Updates shape, calculates auto tangents, and adjusts lane points to match the lane templates, updates connectors and connections.
```

<a id="sym-797003"></a>

## UZoneShapeComponent::UpdateShapeConnectors

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 72 · prototype

```
UE_API void UZoneShapeComponent::UpdateShapeConnectors()
```

[Разбор связанной реализации](symbols-0797.md#sym-796621)

Комментарий исходника

```
Updates shape connectors from the points.
```

<a id="sym-797004"></a>

## UZoneShapeComponent::UpdateConnectedShapes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 75 · prototype

```
UE_API void UZoneShapeComponent::UpdateConnectedShapes()
```

[Разбор связанной реализации](symbols-0797.md#sym-796622)

Комментарий исходника

```
Updates how shape connectors are connected to other shapes.
```

<a id="sym-797005"></a>

## UZoneShapeComponent::UpdateMatingConnectedShapes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 78 · prototype

```
UE_API void UZoneShapeComponent::UpdateMatingConnectedShapes()
```

[Разбор связанной реализации](symbols-0797.md#sym-796620)

Комментарий исходника

```
Updates how shape connectors are connected to other shapes. In case a connection is found, the mating shape is updated too.
```

<a id="sym-797006"></a>

## UZoneShapeComponent::UpdatePointRotationAndTangent

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 83 · prototype

```
UE_API void UZoneShapeComponent::UpdatePointRotationAndTangent(int32 PointIndex)
```

[Разбор связанной реализации](symbols-0797.md#sym-796623)

Комментарий исходника

```
Calculates rotation and tangent for a specific point.
@param PointIndex index of the point to update
```

<a id="sym-797007"></a>

## UZoneShapeComponent::IsShapeClosed

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 86 · prototype

```
UE_API bool UZoneShapeComponent::IsShapeClosed() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796624)

Комментарий исходника

```
Returns true if the shape is closed form.
```

<a id="sym-797008"></a>

## UZoneShapeComponent::AddUniquePerPointLaneProfile

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 92 · prototype

```
UE_API int32 UZoneShapeComponent::AddUniquePerPointLaneProfile(const FZoneLaneProfileRef & NewLaneProfileRef)
```

[Разбор связанной реализации](symbols-0797.md#sym-796625)

Комментарий исходника

```
Adds new one if one does not exists
@param NewLaneProfileRef New profile to add.
@return index to the lane profile, or INDEX_NONE if new lane template could not be added.
```

<a id="sym-797009"></a>

## UZoneShapeComponent::CompactPerPointLaneProfiles

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 95 · prototype

```
UE_API void UZoneShapeComponent::CompactPerPointLaneProfiles()
```

[Разбор связанной реализации](symbols-0797.md#sym-796627)

Комментарий исходника

```
Removes unused items from the per point lane template array.
```

<a id="sym-797010"></a>

## UZoneShapeComponent::ClearPerPointLaneProfiles

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 98 · prototype

```
UE_API void UZoneShapeComponent::ClearPerPointLaneProfiles()
```

[Разбор связанной реализации](symbols-0797.md#sym-796628)

Комментарий исходника

```
Removes per point lane templates.
```

<a id="sym-797011"></a>

## UZoneShapeComponent::GetSplineLaneProfile

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 101 · prototype

```
UE_API void UZoneShapeComponent::GetSplineLaneProfile(FZoneLaneProfile & OutLaneProfile) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796631)

Комментарий исходника

```
@return The shape template used for the spline shape.
```

<a id="sym-797012"></a>

## UZoneShapeComponent::GetPolygonLaneProfiles

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 104 · prototype

```
UE_API void UZoneShapeComponent::GetPolygonLaneProfiles(TArray<FZoneLaneProfile> & OutLaneProfiles) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796632)

Комментарий исходника

```
@return Lane template for each point in the polygon shape.
```

<a id="sym-797013"></a>

## UZoneShapeComponent::GetCommonLaneProfile

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 107 · function

```
const FZoneLaneProfileRef & UZoneShapeComponent::GetCommonLaneProfile()
```

Границы Ctags · строки 107–107

```
107 Возвращает LaneProfile
```

<a id="sym-797014"></a>

## UZoneShapeComponent::SetCommonLaneProfile

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 112 · function

```
void UZoneShapeComponent::SetCommonLaneProfile(const FZoneLaneProfileRef & LaneProfileRef)
```

Выполняет присваивание LaneProfile из LaneProfileRef. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–112

```
112 Записывает в LaneProfile значение LaneProfileRef
```

<a id="sym-797015"></a>

## UZoneShapeComponent::GetNumPoints

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 115 · function

```
int32 UZoneShapeComponent::GetNumPoints() const
```

Возвращает результат Points.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает Points.Num()
```

<a id="sym-797016"></a>

## UZoneShapeComponent::GetNumSegments

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 118 · function

```
int32 UZoneShapeComponent::GetNumSegments() const
```

AST · строки 118–118

```
118 Возвращает Points.Num() - (IsShapeClosed() ? 0 : 1)
```

<a id="sym-797017"></a>

## UZoneShapeComponent::GetPoints

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 121 · function

```
TConstArrayView<FZoneShapePoint> UZoneShapeComponent::GetPoints() const
```

AST · строки 121–121

```
121 Возвращает Points
```

<a id="sym-797018"></a>

## UZoneShapeComponent::GetMutablePoints

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 124 · function

```
TArray<FZoneShapePoint> & UZoneShapeComponent::GetMutablePoints()
```

Границы Ctags · строки 124–124

```
124 Возвращает Points
```

<a id="sym-797019"></a>

## UZoneShapeComponent::GetPerPointLaneProfiles

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 127 · function

```
TConstArrayView<FZoneLaneProfileRef> UZoneShapeComponent::GetPerPointLaneProfiles() const
```

AST · строки 127–127

```
127 Возвращает PerPointLaneProfiles
```

<a id="sym-797020"></a>

## UZoneShapeComponent::GetShapeConnectors

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 130 · function

```
TConstArrayView<FZoneShapeConnector> UZoneShapeComponent::GetShapeConnectors() const
```

AST · строки 130–130

```
130 Возвращает ShapeConnectors
```

<a id="sym-797021"></a>

## UZoneShapeComponent::GetConnectedShapes

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 133 · function

```
TConstArrayView<FZoneShapeConnection> UZoneShapeComponent::GetConnectedShapes() const
```

AST · строки 133–133

```
133 Возвращает ConnectedShapes
```

<a id="sym-797022"></a>

## UZoneShapeComponent::GetShapeConnectorByPointIndex

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 136 · prototype

```
UE_API const FZoneShapeConnector * UZoneShapeComponent::GetShapeConnectorByPointIndex(int32 PointIndex) const
```

[Разбор связанной реализации](symbols-0797.md#sym-796629)

Комментарий исходника

```
@return Connector at the given point.
```

<a id="sym-797023"></a>

## UZoneShapeComponent::GetShapeType

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 140 · function

```
FZoneShapeType UZoneShapeComponent::GetShapeType() const
```

AST · строки 140–140

```
140 Возвращает ShapeType
```

<a id="sym-797024"></a>

## UZoneShapeComponent::SetShapeType

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 146 · function

```
void UZoneShapeComponent::SetShapeType(FZoneShapeType Type)
```

Выполняет присваивание ShapeType из Type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–146

```
146 Записывает в ShapeType значение Type
```

<a id="sym-797025"></a>

## UZoneShapeComponent::GetTags

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 150 · function

```
FZoneGraphTagMask UZoneShapeComponent::GetTags() const
```

AST · строки 150–150

```
150 Возвращает Tags
```

<a id="sym-797026"></a>

## UZoneShapeComponent::GetMutableTags

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 153 · function

```
FZoneGraphTagMask & UZoneShapeComponent::GetMutableTags()
```

Границы Ctags · строки 153–153

```
153 Возвращает Tags
```

<a id="sym-797027"></a>

## UZoneShapeComponent::SetTags

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 159 · function

```
void UZoneShapeComponent::SetTags(const FZoneGraphTagMask NewTags)
```

Выполняет присваивание Tags из NewTags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–159

```
159 Записывает в Tags значение NewTags
```

<a id="sym-797028"></a>

## UZoneShapeComponent::IsLaneProfileReversed

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 163 · function

```
bool UZoneShapeComponent::IsLaneProfileReversed() const
```

AST · строки 163–163

```
163 Возвращает bReverseLaneProfile
```

<a id="sym-797029"></a>

## UZoneShapeComponent::SetReverseLaneProfile

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 170 · function

```
bool UZoneShapeComponent::SetReverseLaneProfile(bool bReverse)
```

AST · строки 170–170

```
170 Возвращает bReverseLaneProfile = bReverse
```

<a id="sym-797030"></a>

## UZoneShapeComponent::GetPolygonRoutingType

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 173 · function

```
EZoneShapePolygonRoutingType UZoneShapeComponent::GetPolygonRoutingType() const
```

AST · строки 173–173

```
173 Возвращает PolygonRoutingType
```

<a id="sym-797031"></a>

## UZoneShapeComponent::SetPolygonRoutingType

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 177 · function

```
void UZoneShapeComponent::SetPolygonRoutingType(const EZoneShapePolygonRoutingType NewType)
```

Выполняет присваивание PolygonRoutingType из NewType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–177

```
177 Записывает в PolygonRoutingType значение NewType
```

<a id="sym-797032"></a>

## UZoneShapeComponent::GetShapeHash

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 181 · prototype

```
UE_API uint32 UZoneShapeComponent::GetShapeHash() const
```

[Разбор связанной реализации](symbols-0797.md#sym-796630)

Комментарий исходника

```
@return Hash value of the shape data. Can be used to determine if the shape has changed.
```

<a id="sym-797033"></a>

## UZoneShapeComponent::OnLaneProfileChanged

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeComponent.h, строка 223 · prototype

```
UE_API void UZoneShapeComponent::OnLaneProfileChanged(const FZoneLaneProfileRef & ChangedLaneProfileRef)
```

[Разбор связанной реализации](symbols-0797.md#sym-796636)

<a id="sym-797034"></a>

## FZoneShapeLaneInternalLink::FZoneShapeLaneInternalLink

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeUtilities.h, строка 14 · prototype

```
FZoneShapeLaneInternalLink::FZoneShapeLaneInternalLink()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-797035"></a>

## FZoneShapeLaneInternalLink::FZoneShapeLaneInternalLink

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeUtilities.h, строка 15 · function

```
FZoneShapeLaneInternalLink::FZoneShapeLaneInternalLink(const int32 InLaneIdex,const FZoneLaneLinkData InLinkData)
```

AST · строки 15–15

```
15 Инициализирует — : LaneIndex(InLaneIdex), LinkData(InLinkData)
15 Пустое тело функции.
```

<a id="sym-797036"></a>

## FZoneShapeLaneInternalLink::operator <

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeUtilities.h, строка 17 · function

```
bool FZoneShapeLaneInternalLink::operator <(const FZoneShapeLaneInternalLink & RHS) const
```

Результат определяет оператор < для левого операнда LaneIndex и правого операнда RHS.LaneIndex.

AST · строки 17–17

```
17 Возвращает LaneIndex < RHS.LaneIndex
```

<a id="sym-797037"></a>

## UE::ZoneShape::Utilities::TessellateSplineShape

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeUtilities.h, строка 32 · prototype

```
void UE::ZoneShape::Utilities::TessellateSplineShape(TConstArrayView<FZoneShapePoint> Points,const FZoneLaneProfile & LaneProfile,const FZoneGraphTagMask ZoneTags,const FMatrix & LocalToWorld,FZoneGraphStorage & OutZoneStorage,TArray<FZoneShapeLaneInternalLink> & OutInternalLinks)
```

[Разбор связанной реализации](symbols-0797.md#sym-796671)

Комментарий исходника

```
Converts spline shape to a zone data.
```

<a id="sym-797038"></a>

## UE::ZoneShape::Utilities::TessellatePolygonShape

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeUtilities.h, строка 36 · prototype

```
void UE::ZoneShape::Utilities::TessellatePolygonShape(TConstArrayView<FZoneShapePoint> Points,const EZoneShapePolygonRoutingType RoutingType,TConstArrayView<FZoneLaneProfile> LaneProfiles,const FZoneGraphTagMask ZoneTags,const FMatrix & LocalToWorld,FZoneGraphStorage & OutZoneStorage,TArray<FZoneShapeLaneInternalLink> & OutInternalLinks)
```

[Разбор связанной реализации](symbols-0797.md#sym-796685)

Комментарий исходника

```
Converts polygon shape to a zone data.
```

<a id="sym-797039"></a>

## UE::ZoneShape::Utilities::GetCubicBezierPointsFromShapeSegment

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/Public/ZoneShapeUtilities.h, строка 40 · prototype

```
void UE::ZoneShape::Utilities::GetCubicBezierPointsFromShapeSegment(const FZoneShapePoint & StartShapePoint,const FZoneShapePoint & EndShapePoint,const FMatrix & LocalToWorld,FVector & OutStartPoint,FVector & OutStartControlPoint,FVector & OutEndControlPoint,FVector & OutEndPoint)
```

[Разбор связанной реализации](symbols-0797.md#sym-796663)

Комментарий исходника

```
Returns cubic bezier points for give shape segment. Adjusts end points based on shape point types.
```

<a id="sym-797040"></a>

## FZoneGraphDebug::StartupModule

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphDebug.cpp, строка 11 · prototype

```
void FZoneGraphDebug::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-797041"></a>

## FZoneGraphDebug::ShutdownModule

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphDebug.cpp, строка 12 · prototype

```
void FZoneGraphDebug::ShutdownModule()
```

[Разбор связанной реализации](symbols-0798.md#sym-797043)

<a id="sym-797042"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphDebug.cpp, строка 15 · function

```
IMPLEMENT_MODULE(FZoneGraphDebug,ZoneGraphDebug)
```

Границы Ctags · строки 15–22

```
20 Пустое тело функции.
```

<a id="sym-797043"></a>

## FZoneGraphDebug::ShutdownModule

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphDebug.cpp, строка 25 · function

```
void FZoneGraphDebug::ShutdownModule()
```

AST · строки 25–29

```
26 Пустое тело функции.
```

<a id="sym-797044"></a>

## UZoneGraphTestingComponent::UZoneGraphTestingComponent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 16 · function

```
UZoneGraphTestingComponent::UZoneGraphTestingComponent(const FObjectInitializer & ObjectInitialize)
```

AST · строки 16–23

```
17 Инициализирует — : Super(ObjectInitialize)
19 Записывает в SearchExtent значение FVector(150.0f)
20 Записывает в AdvanceDistance значение 300.0f
22 Записывает в NearestTestOffset значение FVector(300, 0, 0)
```

<a id="sym-797045"></a>

## UZoneGraphTestingComponent::PostEditChangeProperty

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 26 · function

```
void UZoneGraphTestingComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 26–30

```
28 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
29 Вызывает UpdateTests()
```

<a id="sym-797046"></a>

## UZoneGraphTestingComponent::OnRegister

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 33 · function

```
void UZoneGraphTestingComponent::OnRegister()
```

AST · строки 33–48

```
35 Вызывает Super::OnRegister()
36 Ветка препроцессора — #if WITH_EDITOR
38   Записывает в OnDataChangedHandle значение UE::ZoneGraphDelegates::OnZoneGraphDataBuildDone.AddUObject(this, &UZoneGraphTestingComponent::OnZoneGraphDataBuildDone)
40 Записывает в OnDataAddedHandle значение UE::ZoneGraphDelegates::OnPostZoneGraphDataAdded.AddUObject(this, &UZoneGraphTestingComponent::OnZoneGraphDataChanged)
41 Записывает в OnDataRemovedHandle значение UE::ZoneGraphDelegates::OnPreZoneGraphDataRemoved.AddUObject(this, &UZoneGraphTestingComponent::OnZoneGraphDataChanged)
43 Записывает в ZoneGraph значение UWorld::GetSubsystem<UZoneGraphSubsystem>(GetWorld())
45 Вызывает ExecuteOnEachCustomTest([this](UZoneLaneTest& Test) { Test.SetOwner(this); })
47 Вызывает UpdateTests()
```

<a id="sym-797047"></a>

## UZoneGraphTestingComponent::OnRegister::__anon716e53ca0102

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 45 · function

```
UZoneGraphTestingComponent::OnRegister::__anon716e53ca0102(UZoneLaneTest& Test)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [this]
45 Вызывает Test.SetOwner(this)
```

<a id="sym-797048"></a>

## UZoneGraphTestingComponent::OnUnregister

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 50 · function

```
void UZoneGraphTestingComponent::OnUnregister()
```

AST · строки 50–58

```
52 Вызывает Super::OnUnregister()
53 Ветка препроцессора — #if WITH_EDITOR
54   Вызывает UE::ZoneGraphDelegates::OnZoneGraphDataBuildDone.Remove(OnDataChangedHandle)
56 Вызывает UE::ZoneGraphDelegates::OnPostZoneGraphDataAdded.Remove(OnDataAddedHandle)
57 Вызывает UE::ZoneGraphDelegates::OnPreZoneGraphDataRemoved.Remove(OnDataRemovedHandle)
```

<a id="sym-797049"></a>

## UZoneGraphTestingComponent::OnZoneGraphDataChanged

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 60 · function

```
void UZoneGraphTestingComponent::OnZoneGraphDataChanged(const AZoneGraphData * ZoneGraphData)
```

AST · строки 60–69

```
63 Если (ZoneGraphData == nullptr || ZoneGraphData->GetWorld() != GetWorld())
65   Завершает вызов без значения
68 Вызывает UpdateTests()
```

<a id="sym-797050"></a>

## UZoneGraphTestingComponent::GetZoneGraphStorage

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 71 · function

```
const FZoneGraphStorage * UZoneGraphTestingComponent::GetZoneGraphStorage(const FZoneGraphLaneHandle & LaneHandle) const
```

AST · строки 71–80

```
73 Если (ZoneGraph == nullptr)
75   Возвращает nullptr
78 Объявляет — const AZoneGraphData* ZoneGraphData = ZoneGraph->GetZoneGraphData(LaneHandle.DataHandle);
79 Возвращает (ZoneGraphData != nullptr) ? &(ZoneGraphData->GetStorage()) : nullptr
```

<a id="sym-797051"></a>

## UZoneGraphTestingComponent::EnableCustomTests

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 82 · function

```
void UZoneGraphTestingComponent::EnableCustomTests()
```

AST · строки 82–86

```
84 Записывает в bCustomTestsDisabled значение false
85 Вызывает ExecuteOnEachCustomTest([this](UZoneLaneTest& Test) { Test.OnLaneLocationUpdated(FZoneGraphLaneLocation(), LaneLocation); })
```

<a id="sym-797052"></a>

## UZoneGraphTestingComponent::EnableCustomTests::__anon716e53ca0202

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 85 · function

```
UZoneGraphTestingComponent::EnableCustomTests::__anon716e53ca0202(UZoneLaneTest& Test)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [this]
85 Вызывает Test.OnLaneLocationUpdated(FZoneGraphLaneLocation(), LaneLocation)
```

<a id="sym-797053"></a>

## UZoneGraphTestingComponent::DisableCustomTests

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 88 · function

```
void UZoneGraphTestingComponent::DisableCustomTests()
```

AST · строки 88–92

```
90 Записывает в bCustomTestsDisabled значение true
91 Вызывает ExecuteOnEachCustomTest([this](UZoneLaneTest& Test) { Test.OnLaneLocationUpdated(LaneLocation, FZoneGraphLaneLocation()); })
```

<a id="sym-797054"></a>

## UZoneGraphTestingComponent::DisableCustomTests::__anon716e53ca0302

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 91 · function

```
UZoneGraphTestingComponent::DisableCustomTests::__anon716e53ca0302(UZoneLaneTest& Test)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — [this]
91 Вызывает Test.OnLaneLocationUpdated(LaneLocation, FZoneGraphLaneLocation())
```

<a id="sym-797055"></a>

## UZoneGraphTestingComponent::OnZoneGraphDataBuildDone

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 95 · function

```
void UZoneGraphTestingComponent::OnZoneGraphDataBuildDone(const struct FZoneGraphBuildData & BuildData)
```

Передаёт управление UpdateTests без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает UpdateTests()
```

<a id="sym-797056"></a>

## UZoneGraphTestingComponent::CalcBounds

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 101 · function

```
FBoxSphereBounds UZoneGraphTestingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 101–105

```
103 Объявляет — const FVector ActorPosition = LocalToWorld.GetTranslation();
104 Возвращает FBox(ActorPosition - SearchExtent, ActorPosition + SearchExtent)
```

<a id="sym-797057"></a>

## UZoneGraphTestingComponent::UpdateTests

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 107 · function

```
void UZoneGraphTestingComponent::UpdateTests()
```

AST · строки 107–198

```
109 Если (!ZoneGraph)
111   Завершает вызов без значения
114 Объявляет — const FVector ActorPosition = GetOwner()->GetActorLocation();
117 Объявляет — float DistanceSqr = 0.0f;
118 Объявляет — const FZoneGraphLaneLocation PrevLaneLocation = LaneLocation;
119 Вызывает ZoneGraph->FindNearestLane(FBox(ActorPosition - SearchExtent, ActorPosition + SearchExtent), QueryFilter, LaneLocation, DistanceSqr)
121 Если (!bCustomTestsDisabled)
123   Вызывает ExecuteOnEachCustomTest([PrevLaneLocation, this](UZoneLaneTest& Test) { Test.OnLaneLocationUpdated(PrevLaneLocation, LaneLocation); })
127 Вызывает NextLaneLocation.Reset()
128 Объявляет — float DistanceToGo = AdvanceDistance;
129 Если (ZoneGraph->AdvanceLaneLocation(LaneLocation, DistanceToGo, NextLaneLocation))
131   Обновляет DistanceToGo операцией -= с (NextLaneLocation.DistanceAlongLane - LaneLocation.DistanceAlongLane)
133   Цикл с условием — while (DistanceToGo > KINDA_SMALL_NUMBER)
135     Объявляет — TArray<FZoneGraphLinkedLane> NextLanes;
136     Если (ZoneGraph->GetLinkedLanes(NextLaneLocation.LaneHandle, EZoneLaneLinkType::Outgoing, EZoneLaneLinkFlags::All, EZoneLaneLinkFlags::None, NextLanes) && NextLanes.Num() > 0)
139       Вызывает ZoneGraph->CalculateLocationAlongLane(NextLanes[0].DestLane, DistanceToGo, NextLaneLocation)
140       Обновляет DistanceToGo операцией -= с NextLaneLocation.DistanceAlongLane
142     Иначе
144       Выходит из ближайшего цикла или switch — break;
150 Вызывает ZoneGraph->FindNearestLocationOnLane(LaneLocation.LaneHandle, FBox(ActorPosition + NearestTestOffset - SearchExtent, ActorPosition + NearestTestOffset + SearchExtent), NearestLaneLocation, DistanceSqr)
152 Если (bDrawLinkedLanes)
155   Вызывает LinkedLanes.Reset()
156   Вызывает ZoneGraph->GetLinkedLanes(LaneLocation.LaneHandle, EZoneLaneLinkType::All, EZoneLaneLinkFlags::All, EZoneLaneLinkFlags::None, LinkedLanes)
159 Если (bDrawLanePath)
162   Объявляет — UZoneGraphTestingComponent* OtherTestingComp = OtherActor ? Cast<UZoneGraphTestingComponent>(OtherActor->GetComponentByClass(UZoneGraphTestingComponent::StaticClass())) : nullptr;
163   Если (NearestLaneLocation.IsValid() && OtherTestingComp && OtherTestingComp->NearestLaneLocation.IsValid() && NearestLaneLocation.LaneHandle.DataHandle == OtherTestingComp->NearestLaneLocation.LaneHandle.DataHandle)
167     Объявляет — const AZoneGraphData* Data = ZoneGraph->GetZoneGraphData(NearestLaneLocation.LaneHandle.DataHandle);
168     Если (Data)
170       Объявляет — const FZoneGraphStorage& ZoneGraphStorage = Data->GetStorage();
171       Объявляет — FZoneGraphAStarWrapper Graph(ZoneGraphStorage);
172       Объявляет — FZoneGraphAStar Pathfinder(Graph);
174       Объявляет — FZoneGraphAStarNode StartNode(NearestLaneLocation.LaneHandle.Index, NearestLaneLocation.Position);
175       Объявляет — FZoneGraphAStarNode EndNode(OtherTestingComp->NearestLaneLocation.LaneHandle.Index, OtherTestingComp->NearestLaneLocation.Position);
176       Объявляет — FZoneGraphPathFilter PathFilter(ZoneGraphStorage, NearestLaneLocation, OtherTestingComp->NearestLaneLocation, QueryFilter);
179       Объявляет — TArray<FZoneGraphAStarWrapper::FNodeRef> ResultPath;
180       Объявляет — EGraphAStarResult Result = Pathfinder.FindPath(StartNode, EndNode, PathFilter, ResultPath);
181       Если (Result == SearchSuccess)
184         Вызывает LanePath.Reset(ResultPath.Num())
186         Записывает в LanePath.StartLaneLocation значение NearestLaneLocation
187         Записывает в LanePath.EndLaneLocation значение OtherTestingComp->NearestLaneLocation
188         Перебор — for (FZoneGraphAStarWrapper::FNodeRef Node : ResultPath)
190           Вызывает LanePath.Add(FZoneGraphLaneHandle(Node, NearestLaneLocation.LaneHandle.DataHandle))
197 Вызывает MarkRenderStateDirty()
```

<a id="sym-797058"></a>

## UZoneGraphTestingComponent::UpdateTests::__anon716e53ca0402

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 123 · function

```
UZoneGraphTestingComponent::UpdateTests::__anon716e53ca0402(UZoneLaneTest& Test)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — [PrevLaneLocation, this]
123 Вызывает Test.OnLaneLocationUpdated(PrevLaneLocation, LaneLocation)
```

<a id="sym-797059"></a>

## UZoneGraphTestingComponent::CreateSceneProxy

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 203 · function

```
FPrimitiveSceneProxy * UZoneGraphTestingComponent::CreateSceneProxy()
```

AST · строки 203–365

```
205 Операция — class FZoneGraphTestingSceneProxy final : public FPrimitiveSceneProxy { public: friend class UZoneGraphTestingComponent; virtual SIZE_T GetTypeHash() const override { static size_t UniquePointer; return reinterpret_cast<size_t>(&UniquePointer); } FZoneGraphTestingSceneProxy(const UZoneGraphTestingComponent& InComponent) : FPrimitiveSceneProxy(&InComponent) , Component(&InComponent) { } virtual void GetDynamicMeshElements(const TArray<const FSceneView*>& Views, const FSceneViewFamily& ViewFamily, uint32 VisibilityMap, FMeshElementCollector& Collector) const override { QUICK_SCOPE_CYCLE_COUNTER(STAT_ShapeSceneProxy_GetDynamicMeshElements); for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++) { if (VisibilityMap & (1 << ViewIndex)) { const FSceneView* View = Views[ViewIndex]; FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex); const FMatrix& LocalToWorld = GetLocalToWorld(); // Taking into account the min and maximum drawing distance const double DistanceSqr = (View->ViewMatrices.GetViewOrigin() - LocalToWorld.GetOrigin()).SizeSquared(); if (DistanceSqr < FMath::Square(GetMinDrawDistance()) || DistanceSqr > FMath::Square(GetMaxDrawDistance())) { continue; } // Draw DrawView(PDI); } } } virtual FPrimitiveViewRelevance GetViewRelevance(const FSceneView* View) const override { FPrimitiveViewRelevance Result; Result.bDrawRelevance = IsShown(View); Result.bDynamicRelevance = true; Result.bShadowRelevance = IsShadowCast(View); Result.bEditorPrimitiveRelevance = UseEditorCompositing(View); return Result; } virtual uint32 GetMemoryFootprint(void) const override { return sizeof(*this) + GetAllocatedSize(); } uint32 GetAllocatedSize(void) const { return (uint32)FPrimitiveSceneProxy::GetAllocatedSize(); } void DrawView(FPrimitiveDrawInterface* PDI) const { const FZoneGraphLaneLocation& LaneLoc = Component->LaneLocation; const FZoneGraphLaneLocation& NextLaneLoc = Component->NextLaneLocation; const FZoneGraphLaneLocation& NearestLaneLoc = Component->NearestLaneLocation; const FMatrix& LocalToWorld = GetLocalToWorld(); const FVector Center = LocalToWorld.GetOrigin(); const FVector Offset(0, 0, 10.0f); static constexpr float TickSize = 25.0f; static constexpr FColor QueryBoxColor(0, 255, 192); static constexpr FColor NearestColor(255, 64, 0); static constexpr FColor AdvanceColor(64, 255, 0); static constexpr FColor NearestLaneColor(0, 64, 255); DrawWireBox(PDI, FBox(Center - Component->SearchExtent, Center + Component->SearchExtent), FColor::Blue, SDPG_World); PDI->DrawLine(Center - FVector(TickSize, 0, 0), Center + FVector(25.0f, 0, 0), QueryBoxColor, SDPG_World); PDI->DrawLine(Center - FVector(0, TickSize, 0), Center + FVector(0, 25.0f, 0), QueryBoxColor, SDPG_World); PDI->DrawLine(Center - FVector(0, 0, TickSize), Center + FVector(0, 0, 25.0f), QueryBoxColor, SDPG_World); if (LaneLoc.IsValid()) { PDI->DrawLine(Offset + LaneLoc.Position - LaneLoc.Up * TickSize, Offset + LaneLoc.Position + LaneLoc.Up * TickSize * 3.0f, NearestColor, SDPG_World, 2.0f, 0.01f); PDI->DrawLine(Center, Offset + LaneLoc.Position, NearestColor, SDPG_World, 2.0f, 0.01f); } if (LaneLoc.IsValid() && NextLaneLoc.IsValid()) { PDI->DrawLine(Offset + NextLaneLoc.Position - NextLaneLoc.Up * TickSize, Offset + NextLaneLoc.Position + NextLaneLoc.Up * TickSize * 3.0f, AdvanceColor, SDPG_World, 2.0f, 0.01f); PDI->DrawLine(Offset + LaneLoc.Position, Offset + NextLaneLoc.Position, AdvanceColor, SDPG_World, 2.0f, 0.01f); } PDI->DrawLine(Center, Center + Component->NearestTestOffset, FColor::Black, SDPG_World, 0.0f, 0.01f); if (NearestLaneLoc.IsValid()) { PDI->DrawLine(Offset + NearestLaneLoc.Position - NearestLaneLoc.Up * TickSize, Offset + NearestLaneLoc.Position + NearestLaneLoc.Up * TickSize * 3.0f, NearestLaneColor, SDPG_World, 2.0f, 0.01f); PDI->DrawLine(Center + Component->NearestTestOffset, Offset + NearestLaneLoc.Position, NearestLaneColor, SDPG_World, 2.0f, 0.01f); } if (LaneLoc.IsValid()) { const FZoneGraphStorage* Storage = Component->GetZoneGraphStorage(LaneLoc.LaneHandle); if (Storage != nullptr) { // Drawing linked lanes from LaneLocation if (Component->bDrawLinkedLanes) { UE::ZoneGraph::RenderingUtilities::DrawLinkedLanes(*Storage, PDI, LaneLoc.LaneHandle, Component->LinkedLanes); } // Draw lanes from the resulting path (starting from LaneLocation) if (Component->bDrawLanePath) { UE::ZoneGraph::RenderingUtilities::DrawLanePath(*Storage, PDI, Component->LanePath, FColor::Orange, /*thickness=*/12.f); } Component->ExecuteOnEachCustomTest([&PDI](const UZoneLaneTest& Test) { Test.Draw(PDI); }); if (Component->bDrawLaneTangentVectors) { UE::ZoneGraph::RenderingUtilities::DrawLaneDirections(*Storage, PDI, LaneLoc.LaneHandle, FColor(128,16,0)); } if (Component->bDrawLaneSmoothing) { UE::ZoneGraph::RenderingUtilities::DrawLaneSmoothing(*Storage, PDI, LaneLoc.LaneHandle, FColor(64,8,0)); } } } if (Component->bDrawBVTreeQuery) { UZoneGraphSubsystem* ZoneGraphSubsystem = UWorld::GetSubsystem<UZoneGraphSubsystem>(Component->GetWorld()); check(ZoneGraphSubsystem); const FBox QueryBox(Center - Component->SearchExtent, Center + Component->SearchExtent); for (const FRegisteredZoneGraphData& Registered : ZoneGraphSubsystem->GetRegisteredZoneGraphData()) { if (Registered.bInUse && Registered.ZoneGraphData != nullptr) { const FZoneGraphStorage& Storage = Registered.ZoneGraphData->GetStorage(); if (Storage.Bounds.Intersect(QueryBox)) { // Draw quantized query box FZoneGraphBVNode QueryNode = Storage.ZoneBVTree.CalcNodeBounds(QueryBox); DrawWireBox(PDI, Storage.ZoneBVTree.CalcWorldBounds(QueryNode), FColor::Orange, SDPG_World); // Draw query results Storage.ZoneBVTree.Query(QueryBox, [PDI, Storage](const FZoneGraphBVNode& Node) { const FBox Bounds = Storage.ZoneBVTree.CalcWorldBounds(Node); DrawWireBox(PDI, Bounds, FColor::Red, SDPG_World); }); } } } } } private: const UZoneGraphTestingComponent* Component; }
364 Возвращает new FZoneGraphTestingSceneProxy(*this)
```

<a id="sym-797060"></a>

## UZoneGraphTestingComponent::CreateSceneProxy::FZoneGraphTestingSceneProxy::GetTypeHash

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 210 · function

```
SIZE_T UZoneGraphTestingComponent::CreateSceneProxy::FZoneGraphTestingSceneProxy::GetTypeHash() const
```

AST · строки 210–214

```
212 Объявляет — static size_t UniquePointer;
213 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-797061"></a>

## UZoneGraphTestingComponent::CreateSceneProxy::FZoneGraphTestingSceneProxy::FZoneGraphTestingSceneProxy

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 216 · function

```
UZoneGraphTestingComponent::CreateSceneProxy::FZoneGraphTestingSceneProxy::FZoneGraphTestingSceneProxy(const UZoneGraphTestingComponent & InComponent)
```

AST · строки 216–220

```
217 Инициализирует — : FPrimitiveSceneProxy(&InComponent) , Component(&InComponent)
219 Пустое тело функции.
```

<a id="sym-797062"></a>

## UZoneGraphTestingComponent::CreateSceneProxy::FZoneGraphTestingSceneProxy::GetDynamicMeshElements

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 222 · function

```
void UZoneGraphTestingComponent::CreateSceneProxy::FZoneGraphTestingSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 222–246

```
224 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_ShapeSceneProxy_GetDynamicMeshElements)
226 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
228   Если (VisibilityMap & (1 << ViewIndex))
230     Объявляет — const FSceneView* View = Views[ViewIndex];
231     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
233     Объявляет — const FMatrix& LocalToWorld = GetLocalToWorld();
236     Объявляет — const double DistanceSqr = (View->ViewMatrices.GetViewOrigin() - LocalToWorld.GetOrigin()).SizeSquared();
237     Если (DistanceSqr < FMath::Square(GetMinDrawDistance()) || DistanceSqr > FMath::Square(GetMaxDrawDistance()))
239       Переходит к следующей итерации — continue;
243     Вызывает DrawView(PDI)
```

<a id="sym-797063"></a>

## UZoneGraphTestingComponent::CreateSceneProxy::FZoneGraphTestingSceneProxy::GetViewRelevance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 248 · function

```
FPrimitiveViewRelevance UZoneGraphTestingComponent::CreateSceneProxy::FZoneGraphTestingSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 248–256

```
250 Объявляет — FPrimitiveViewRelevance Result;
251 Записывает в Result.bDrawRelevance значение IsShown(View)
252 Записывает в Result.bDynamicRelevance значение true
253 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
254 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
255 Возвращает Result
```

<a id="sym-797064"></a>

## UZoneGraphTestingComponent::CreateSceneProxy::FZoneGraphTestingSceneProxy::GetMemoryFootprint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 258 · function

```
uint32 UZoneGraphTestingComponent::CreateSceneProxy::FZoneGraphTestingSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 258–258

```
258 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-797065"></a>

## UZoneGraphTestingComponent::CreateSceneProxy::FZoneGraphTestingSceneProxy::GetAllocatedSize

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 259 · function

```
uint32 UZoneGraphTestingComponent::CreateSceneProxy::FZoneGraphTestingSceneProxy::GetAllocatedSize(void) const
```

AST · строки 259–259

```
259 Возвращает (uint32)FPrimitiveSceneProxy::GetAllocatedSize()
```

<a id="sym-797066"></a>

## UZoneGraphTestingComponent::CreateSceneProxy::FZoneGraphTestingSceneProxy::DrawView

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 261 · function

```
void UZoneGraphTestingComponent::CreateSceneProxy::FZoneGraphTestingSceneProxy::DrawView(FPrimitiveDrawInterface * PDI) const
```

AST · строки 261–358

```
263 Объявляет — const FZoneGraphLaneLocation& LaneLoc = Component->LaneLocation;
264 Объявляет — const FZoneGraphLaneLocation& NextLaneLoc = Component->NextLaneLocation;
265 Объявляет — const FZoneGraphLaneLocation& NearestLaneLoc = Component->NearestLaneLocation;
267 Объявляет — const FMatrix& LocalToWorld = GetLocalToWorld();
268 Объявляет — const FVector Center = LocalToWorld.GetOrigin();
269 Объявляет — const FVector Offset(0, 0, 10.0f);
270 Объявляет — static constexpr float TickSize = 25.0f;
271 Объявляет — static constexpr FColor QueryBoxColor(0, 255, 192);
272 Объявляет — static constexpr FColor NearestColor(255, 64, 0);
273 Объявляет — static constexpr FColor AdvanceColor(64, 255, 0);
274 Объявляет — static constexpr FColor NearestLaneColor(0, 64, 255);
276 Вызывает DrawWireBox(PDI, FBox(Center - Component->SearchExtent, Center + Component->SearchExtent), FColor::Blue, SDPG_World)
277 Вызывает PDI->DrawLine(Center - FVector(TickSize, 0, 0), Center + FVector(25.0f, 0, 0), QueryBoxColor, SDPG_World)
278 Вызывает PDI->DrawLine(Center - FVector(0, TickSize, 0), Center + FVector(0, 25.0f, 0), QueryBoxColor, SDPG_World)
279 Вызывает PDI->DrawLine(Center - FVector(0, 0, TickSize), Center + FVector(0, 0, 25.0f), QueryBoxColor, SDPG_World)
281 Если (LaneLoc.IsValid())
283   Вызывает PDI->DrawLine(Offset + LaneLoc.Position - LaneLoc.Up * TickSize, Offset + LaneLoc.Position + LaneLoc.Up * TickSize * 3.0f, NearestColor, SDPG_World, 2.0f, 0.01f)
284   Вызывает PDI->DrawLine(Center, Offset + LaneLoc.Position, NearestColor, SDPG_World, 2.0f, 0.01f)
286 Если (LaneLoc.IsValid() && NextLaneLoc.IsValid())
288   Вызывает PDI->DrawLine(Offset + NextLaneLoc.Position - NextLaneLoc.Up * TickSize, Offset + NextLaneLoc.Position + NextLaneLoc.Up * TickSize * 3.0f, AdvanceColor, SDPG_World, 2.0f, 0.01f)
289   Вызывает PDI->DrawLine(Offset + LaneLoc.Position, Offset + NextLaneLoc.Position, AdvanceColor, SDPG_World, 2.0f, 0.01f)
292 Вызывает PDI->DrawLine(Center, Center + Component->NearestTestOffset, FColor::Black, SDPG_World, 0.0f, 0.01f)
293 Если (NearestLaneLoc.IsValid())
295   Вызывает PDI->DrawLine(Offset + NearestLaneLoc.Position - NearestLaneLoc.Up * TickSize, Offset + NearestLaneLoc.Position + NearestLaneLoc.Up * TickSize * 3.0f, NearestLaneColor, SDPG_World, 2.0f, 0.01f)
296   Вызывает PDI->DrawLine(Center + Component->NearestTestOffset, Offset + NearestLaneLoc.Position, NearestLaneColor, SDPG_World, 2.0f, 0.01f)
299 Если (LaneLoc.IsValid())
301   Объявляет — const FZoneGraphStorage* Storage = Component->GetZoneGraphStorage(LaneLoc.LaneHandle);
302   Если (Storage != nullptr)
305     Если (Component->bDrawLinkedLanes)
307       Вызывает UE::ZoneGraph::RenderingUtilities::DrawLinkedLanes(*Storage, PDI, LaneLoc.LaneHandle, Component->LinkedLanes)
311     Если (Component->bDrawLanePath)
313       Вызывает UE::ZoneGraph::RenderingUtilities::DrawLanePath(*Storage, PDI, Component->LanePath, FColor::Orange, /*thickness=*/12.f)
316     Вызывает Component->ExecuteOnEachCustomTest([&PDI](const UZoneLaneTest& Test) { Test.Draw(PDI); })
318     Если (Component->bDrawLaneTangentVectors)
320       Вызывает UE::ZoneGraph::RenderingUtilities::DrawLaneDirections(*Storage, PDI, LaneLoc.LaneHandle, FColor(128,16,0))
323     Если (Component->bDrawLaneSmoothing)
325       Вызывает UE::ZoneGraph::RenderingUtilities::DrawLaneSmoothing(*Storage, PDI, LaneLoc.LaneHandle, FColor(64,8,0))
330 Если (Component->bDrawBVTreeQuery)
332   Объявляет — UZoneGraphSubsystem* ZoneGraphSubsystem = UWorld::GetSubsystem<UZoneGraphSubsystem>(Component->GetWorld());
333   Вызывает check(ZoneGraphSubsystem)
335   Объявляет — const FBox QueryBox(Center - Component->SearchExtent, Center + Component->SearchExtent);
337   Перебор — for (const FRegisteredZoneGraphData& Registered : ZoneGraphSubsystem->GetRegisteredZoneGraphData())
339     Если (Registered.bInUse && Registered.ZoneGraphData != nullptr)
341       Объявляет — const FZoneGraphStorage& Storage = Registered.ZoneGraphData->GetStorage();
342       Если (Storage.Bounds.Intersect(QueryBox))
345         Объявляет — FZoneGraphBVNode QueryNode = Storage.ZoneBVTree.CalcNodeBounds(QueryBox);
346         Вызывает DrawWireBox(PDI, Storage.ZoneBVTree.CalcWorldBounds(QueryNode), FColor::Orange, SDPG_World)
349         Вызывает Storage.ZoneBVTree.Query(QueryBox, [PDI, Storage](const FZoneGraphBVNode& Node) { const FBox Bounds = Storage.ZoneBVTree.CalcWorldBounds(Node); DrawWireBox(PDI, Bounds, FColor::Red, SDPG_World); })
```

<a id="sym-797067"></a>

## UZoneGraphTestingComponent::CreateSceneProxy::FZoneGraphTestingSceneProxy::DrawView::__anon716e53ca0502

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 316 · function

```
UZoneGraphTestingComponent::CreateSceneProxy::FZoneGraphTestingSceneProxy::DrawView::__anon716e53ca0502(const UZoneLaneTest& Test)
```

Лямбда AST · строки 316–316

```
316 Захват лямбды — [&PDI]
316 Вызывает Test.Draw(PDI)
```

<a id="sym-797068"></a>

## UZoneGraphTestingComponent::CreateSceneProxy::FZoneGraphTestingSceneProxy::DrawView::__anon716e53ca0602

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 350 · function

```
UZoneGraphTestingComponent::CreateSceneProxy::FZoneGraphTestingSceneProxy::DrawView::__anon716e53ca0602(const FZoneGraphBVNode& Node)
```

Лямбда AST · строки 350–353

```
349 Захват лямбды — [PDI, Storage]
351 Объявляет — const FBox Bounds = Storage.ZoneBVTree.CalcWorldBounds(Node);
352 Вызывает DrawWireBox(PDI, Bounds, FColor::Red, SDPG_World)
```

<a id="sym-797069"></a>

## UZoneGraphTestingComponent::ExecuteOnEachCustomTest

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 368 · function

```
void UZoneGraphTestingComponent::ExecuteOnEachCustomTest(TFunctionRef<void (UZoneLaneTest &)> ExecFunc)
```

AST · строки 368–377

```
370 Перебор — for (UZoneLaneTest* Test : CustomTests)
372   Если (Test != nullptr)
374     Вызывает ExecFunc(*Test)
```

<a id="sym-797070"></a>

## UZoneGraphTestingComponent::ExecuteOnEachCustomTest

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 379 · function

```
void UZoneGraphTestingComponent::ExecuteOnEachCustomTest(TFunctionRef<void (const UZoneLaneTest &)> ExecFunc) const
```

AST · строки 379–388

```
381 Перебор — for (const UZoneLaneTest* Test : CustomTests)
383   Если (Test != nullptr)
385     Вызывает ExecFunc(*Test)
```

<a id="sym-797071"></a>

## AZoneGraphTestingActor::AZoneGraphTestingActor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 391 · function

```
AZoneGraphTestingActor::AZoneGraphTestingActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 391–398

```
392 Инициализирует — : Super(ObjectInitializer)
394 Записывает в DebugComp значение CreateDefaultSubobject<UZoneGraphTestingComponent>(TEXT("DebugComp"))
395 Записывает в RootComponent значение DebugComp
397 Вызывает SetCanBeDamaged(false)
```

<a id="sym-797072"></a>

## AZoneGraphTestingActor::PostEditMove

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 401 · function

```
void AZoneGraphTestingActor::PostEditMove(bool bFinished)
```

AST · строки 401–407

```
403 Если (DebugComp)
405   Вызывает DebugComp->UpdateTests()
```

<a id="sym-797073"></a>

## AZoneGraphTestingActor::EnableCustomTests

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 410 · function

```
void AZoneGraphTestingActor::EnableCustomTests()
```

AST · строки 410–416

```
412 Если (DebugComp)
414   Вызывает DebugComp->EnableCustomTests()
```

<a id="sym-797074"></a>

## AZoneGraphTestingActor::DisableCustomTests

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Private/ZoneGraphTestingActor.cpp, строка 418 · function

```
void AZoneGraphTestingActor::DisableCustomTests()
```

AST · строки 418–424

```
420 Если (DebugComp)
422   Вызывает DebugComp->DisableCustomTests()
```

<a id="sym-797075"></a>

## IZoneGraphDebug::Get

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/IZoneGraphDebug.h, строка 25 · function

```
IZoneGraphDebug & IZoneGraphDebug::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IZoneGraphDebug>( "ZoneGraphDebug" )
```

<a id="sym-797076"></a>

## IZoneGraphDebug::IsAvailable

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/IZoneGraphDebug.h, строка 35 · function

```
bool IZoneGraphDebug::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "ZoneGraphDebug" )
```

<a id="sym-797077"></a>

## UZoneLaneTest::OnLaneLocationUpdated

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 26 · prototype

```
void UZoneLaneTest::OnLaneLocationUpdated(const FZoneGraphLaneLocation & PrevLaneLocation,const FZoneGraphLaneLocation & NextLaneLocation)
```

Явное объявление · строки 26–26

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-797078"></a>

## UZoneLaneTest::Draw

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 27 · function

```
void UZoneLaneTest::Draw(FPrimitiveDrawInterface * PDI) const
```

Границы Ctags · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-797079"></a>

## UZoneLaneTest::SetOwner

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 29 · function

```
void UZoneLaneTest::SetOwner(UZoneGraphTestingComponent * Owner)
```

AST · строки 29–29

```
29 Записывает в OwnerComponent значение Owner
29 Вызывает OnOwnerSet()
```

<a id="sym-797080"></a>

## UZoneLaneTest::GetOwner

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 30 · function

```
const UZoneGraphTestingComponent * UZoneLaneTest::GetOwner() const
```

AST · строки 30–30

```
30 Возвращает OwnerComponent
```

<a id="sym-797081"></a>

## UZoneLaneTest::OnOwnerSet

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 33 · function

```
void UZoneLaneTest::OnOwnerSet()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-797082"></a>

## UZoneGraphTestingComponent::UZoneGraphTestingComponent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 45 · prototype

```
UE_API UZoneGraphTestingComponent::UZoneGraphTestingComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0798.md#sym-797044)

<a id="sym-797083"></a>

## UZoneGraphTestingComponent::PostEditChangeProperty

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 48 · prototype

```
UE_API void UZoneGraphTestingComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0798.md#sym-797045)

<a id="sym-797084"></a>

## UZoneGraphTestingComponent::OnRegister

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 51 · prototype

```
UE_API void UZoneGraphTestingComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0798.md#sym-797046)

<a id="sym-797085"></a>

## UZoneGraphTestingComponent::OnUnregister

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 52 · prototype

```
UE_API void UZoneGraphTestingComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0798.md#sym-797048)

<a id="sym-797086"></a>

## UZoneGraphTestingComponent::CalcBounds

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 54 · prototype

```
UE_API FBoxSphereBounds UZoneGraphTestingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797056)

<a id="sym-797087"></a>

## UZoneGraphTestingComponent::UpdateTests

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 56 · prototype

```
UE_API void UZoneGraphTestingComponent::UpdateTests()
```

[Разбор связанной реализации](symbols-0798.md#sym-797057)

<a id="sym-797088"></a>

## UZoneGraphTestingComponent::CreateSceneProxy

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 60 · prototype

```
UE_API FPrimitiveSceneProxy * UZoneGraphTestingComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0798.md#sym-797059)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-797089"></a>

## UZoneGraphTestingComponent::GetZoneGraphStorage

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 65 · prototype

```
UE_API const FZoneGraphStorage * UZoneGraphTestingComponent::GetZoneGraphStorage(const FZoneGraphLaneHandle & LaneHandle) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797050)

Комментарий исходника

```
Returns the graph storage corresponding to the provided lane handle, if any.
```

<a id="sym-797090"></a>

## UZoneGraphTestingComponent::EnableCustomTests

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 69 · prototype

```
UE_API void UZoneGraphTestingComponent::EnableCustomTests()
```

[Разбор связанной реализации](symbols-0798.md#sym-797051)

Комментарий исходника

```
Allow custom tests to be notified when lane location is updated.
```

<a id="sym-797091"></a>

## UZoneGraphTestingComponent::DisableCustomTests

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 73 · prototype

```
UE_API void UZoneGraphTestingComponent::DisableCustomTests()
```

[Разбор связанной реализации](symbols-0798.md#sym-797053)

Комментарий исходника

```
Prevent custom tests to be notified when lane location is updated. Currently active tests will get notified with an invalid location.
```

<a id="sym-797092"></a>

## UZoneGraphTestingComponent::OnZoneGraphDataBuildDone

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 78 · prototype

```
UE_API void UZoneGraphTestingComponent::OnZoneGraphDataBuildDone(const struct FZoneGraphBuildData & BuildData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797055)

<a id="sym-797093"></a>

## UZoneGraphTestingComponent::OnZoneGraphDataChanged

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 80 · prototype

```
UE_API void UZoneGraphTestingComponent::OnZoneGraphDataChanged(const AZoneGraphData * ZoneGraphData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797049)

<a id="sym-797094"></a>

## UZoneGraphTestingComponent::ExecuteOnEachCustomTest

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 138 · prototype

```
void UZoneGraphTestingComponent::ExecuteOnEachCustomTest(TFunctionRef<void (UZoneLaneTest &)> ExecFunc)
```

[Разбор связанной реализации](symbols-0798.md#sym-797069)

<a id="sym-797095"></a>

## UZoneGraphTestingComponent::ExecuteOnEachCustomTest

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 139 · prototype

```
void UZoneGraphTestingComponent::ExecuteOnEachCustomTest(TFunctionRef<void (const UZoneLaneTest &)> ExecFunc) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797070)

<a id="sym-797096"></a>

## AZoneGraphTestingActor::AZoneGraphTestingActor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 150 · prototype

```
AZoneGraphTestingActor::AZoneGraphTestingActor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0798.md#sym-797071)

<a id="sym-797097"></a>

## AZoneGraphTestingActor::PostEditMove

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 153 · prototype

```
void AZoneGraphTestingActor::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-0798.md#sym-797072)

<a id="sym-797098"></a>

## AZoneGraphTestingActor::EnableCustomTests

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 158 · prototype

```
void AZoneGraphTestingActor::EnableCustomTests()
```

[Разбор связанной реализации](symbols-0798.md#sym-797073)

Комментарий исходника

```
Allow custom tests to be notified when lane location is updated.
```

<a id="sym-797099"></a>

## AZoneGraphTestingActor::DisableCustomTests

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/Public/ZoneGraphTestingActor.h, строка 162 · prototype

```
void AZoneGraphTestingActor::DisableCustomTests()
```

[Разбор связанной реализации](symbols-0798.md#sym-797074)

Комментарий исходника

```
Prevent custom tests to be notified when lane location is updated. Currently active tests will get notified with an invalid location.
```

<a id="sym-797100"></a>

## FZoneGraphEditorCommands::FZoneGraphEditorCommands

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphEditorModule.cpp, строка 35 · function

```
FZoneGraphEditorCommands::FZoneGraphEditorCommands()
```

AST · строки 35–38

```
36 Инициализирует — : TCommands<FZoneGraphEditorCommands>(TEXT("ZoneGraphEditorCommands"), NSLOCTEXT("Contexts", "FZoneGraphEditorModule", "Zone Graph Editor Plugin"), FName(), FAppStyle::GetAppStyleSetName())
37 Пустое тело функции.
```

<a id="sym-797101"></a>

## FZoneGraphEditorCommands::RegisterCommands

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphEditorModule.cpp, строка 41 · function

```
void FZoneGraphEditorCommands::RegisterCommands()
```

AST · строки 41–44

```
43 Вызывает UI_COMMAND(BuildZoneGraph, "Build ZoneGraph", "Builds ZoneGraph data", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-797102"></a>

## FZoneGraphEditorModule::StartupModule

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphEditorModule.cpp, строка 51 · function

```
void FZoneGraphEditorModule::StartupModule()
```

AST · строки 51–78

```
53 Вызывает FZoneGraphEditorCommands::Register()
55 Вызывает FZoneGraphEditorStyle::Initialize()
57 Записывает в PluginCommands значение MakeShareable(new FUICommandList)
58 Вызывает PluginCommands->MapAction( FZoneGraphEditorCommands::Get().BuildZoneGraph, FExecuteAction::CreateRaw(this, &FZoneGraphEditorModule::OnBuildZoneGraph), FCanExecuteAction())
64 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
65 Вызывает PropertyModule.RegisterCustomClassLayout(TEXT("ZoneShapeComponent"), FOnGetDetailCustomizationInstance::CreateStatic(&FZoneShapeComponentDetails::MakeInstance))
66 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(TEXT("ZoneLaneProfileRef"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FZoneLaneProfileRefDetails::MakeInstance))
67 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(TEXT("ZoneLaneProfile"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FZoneLaneProfileDetails::MakeInstance))
68 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(TEXT("ZoneLaneDesc"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FZoneLaneDescDetails::MakeInstance))
69 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(TEXT("ZoneGraphTag"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FZoneGraphTagDetails::MakeInstance))
70 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(TEXT("ZoneGraphTagMask"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FZoneGraphTagMaskDetails::MakeInstance))
71 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(TEXT("ZoneGraphTagInfo"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FZoneGraphTagInfoDetails::MakeInstance))
72 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(TEXT("ZoneGraphTagFilter"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FZoneGraphTagFilterDetails::MakeInstance))
73 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(TEXT("ZoneGraphTessellationSettings"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FZoneGraphTessellationSettingsDetails::MakeInstance))
75 Вызывает RegisterComponentVisualizer(UZoneShapeComponent::StaticClass()->GetFName(), MakeShareable(new FZoneShapeComponentVisualizer))
77 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FZoneGraphEditorModule::RegisterMenus))
```

<a id="sym-797103"></a>

## FZoneGraphEditorModule::ShutdownModule

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphEditorModule.cpp, строка 80 · function

```
void FZoneGraphEditorModule::ShutdownModule()
```

AST · строки 80–115

```
82 Вызывает UToolMenus::UnRegisterStartupCallback(this)
83 Вызывает UToolMenus::UnregisterOwner(this)
85 Вызывает PluginCommands.Reset()
86 Вызывает FZoneGraphEditorCommands::Unregister()
89 Если (FModuleManager::Get().IsModuleLoaded("AssetTools"))
93 Если (FModuleManager::Get().IsModuleLoaded(TEXT("PropertyEditor")))
95   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
96   Вызывает PropertyModule.UnregisterCustomClassLayout(TEXT("ZoneShapeComponent"))
97   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("ZoneLaneProfileRef"))
98   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("ZoneLaneProfile"))
99   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("ZoneLane"))
100   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("ZoneGraphTag"))
101   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("ZoneGraphTagMask"))
102   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("ZoneGraphTagInfo"))
103   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("ZoneGraphTagFilter"))
104   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("ZoneGraphTessellationSettings"))
107 Если (GEngine)
110   Перебор — for (FName ClassName : RegisteredComponentClassNames)
112     Вызывает GUnrealEd->UnregisterComponentVisualizer(ClassName)
```

<a id="sym-797104"></a>

## FZoneGraphEditorModule::RegisterComponentVisualizer

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphEditorModule.cpp, строка 117 · function

```
void FZoneGraphEditorModule::RegisterComponentVisualizer(FName ComponentClassName,TSharedPtr<FComponentVisualizer> Visualizer)
```

AST · строки 117–130

```
119 Если (GUnrealEd != NULL)
121   Вызывает GUnrealEd->RegisterComponentVisualizer(ComponentClassName, Visualizer)
124 Вызывает RegisteredComponentClassNames.Add(ComponentClassName)
126 Если (Visualizer.IsValid())
128   Вызывает Visualizer->OnRegister()
```

<a id="sym-797105"></a>

## FZoneGraphEditorModule::RegisterMenus

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphEditorModule.cpp, строка 132 · function

```
void FZoneGraphEditorModule::RegisterMenus()
```

AST · строки 132–142

```
135 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
137 Если (UToolMenu* BuildMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Build"))
139   Объявляет — FToolMenuSection& Section = BuildMenu->FindOrAddSection("LevelEditorNavigation");
140   Вызывает Section.AddMenuEntryWithCommandList(FZoneGraphEditorCommands::Get().BuildZoneGraph, PluginCommands)
```

<a id="sym-797106"></a>

## FZoneGraphEditorModule::OnBuildZoneGraph

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphEditorModule.cpp, строка 144 · function

```
void FZoneGraphEditorModule::OnBuildZoneGraph()
```

AST · строки 144–149

```
146 Ветка препроцессора — #if WITH_EDITOR
147   Вызывает UE::ZoneGraphDelegates::OnZoneGraphRequestRebuild.Broadcast()
```

<a id="sym-797107"></a>

## FZoneGraphEditorStyle::InContent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphEditorStyle.cpp, строка 16 · function

```
FString FZoneGraphEditorStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 16–20

```
18 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("ZoneGraphEditor"))->GetContentDir() / TEXT("Slate");
19 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-797108"></a>

## FZoneGraphEditorStyle::Initialize

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphEditorStyle.cpp, строка 22 · function

```
void FZoneGraphEditorStyle::Initialize()
```

AST · строки 22–39

```
24 Если (StyleSet.IsValid())
26   Завершает вызов без значения
29 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(GetStyleSetName())
31 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
32 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
34 Объявляет — const FTextBlockStyle& NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
36 Вызывает StyleSet->Set("ZoneGraph.Tag.Label", FTextBlockStyle(NormalText).SetFont(DEFAULT_FONT("Bold", 7)))
38 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-797109"></a>

## FZoneGraphEditorStyle::Shutdown

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphEditorStyle.cpp, строка 44 · function

```
void FZoneGraphEditorStyle::Shutdown()
```

AST · строки 44–52

```
46 Если (StyleSet.IsValid())
48   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
49   Вызывает ensure(StyleSet.IsUnique())
50   Вызывает StyleSet.Reset()
```

<a id="sym-797110"></a>

## FZoneGraphEditorStyle::GetStyleSetName

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphEditorStyle.cpp, строка 54 · function

```
FName FZoneGraphEditorStyle::GetStyleSetName()
```

AST · строки 54–58

```
56 Объявляет — static FName StyleName("ZoneGraphEditorStyle");
57 Возвращает StyleName
```

<a id="sym-797111"></a>

## FZoneGraphEditorStyle::Initialize

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphEditorStyle.h, строка 11 · prototype

```
void FZoneGraphEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0798.md#sym-797108)

<a id="sym-797112"></a>

## FZoneGraphEditorStyle::Shutdown

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphEditorStyle.h, строка 12 · prototype

```
void FZoneGraphEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0798.md#sym-797109)

<a id="sym-797113"></a>

## FZoneGraphEditorStyle::Get

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphEditorStyle.h, строка 13 · function

```
TSharedPtr<ISlateStyle> FZoneGraphEditorStyle::Get()
```

AST · строки 13–13

```
13 Возвращает StyleSet
```

<a id="sym-797114"></a>

## FZoneGraphEditorStyle::GetStyleSetName

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphEditorStyle.h, строка 14 · prototype

```
FName FZoneGraphEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0798.md#sym-797110)

<a id="sym-797115"></a>

## FZoneGraphEditorStyle::GetBrush

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphEditorStyle.h, строка 16 · function

```
const FSlateBrush * FZoneGraphEditorStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

Возвращает результат StyleSet->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает StyleSet->GetBrush(PropertyName, Specifier)
```

<a id="sym-797116"></a>

## FZoneGraphEditorStyle::InContent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphEditorStyle.h, строка 21 · prototype

```
FString FZoneGraphEditorStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0798.md#sym-797107)

<a id="sym-797117"></a>

## UE::ZoneGraph::PropertyUtils::GetMaskColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphPropertyUtils.cpp, строка 11 · function

```
FLinearColor UE::ZoneGraph::PropertyUtils::GetMaskColor(TSharedPtr<IPropertyHandle> MaskProperty)
```

AST · строки 11–42

```
13 Если (!MaskProperty.IsValid())
15   Возвращает FLinearColor::Transparent
18 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
19 Вызывает check(ZoneGraphSettings)
20 Объявляет — TConstArrayView<FZoneGraphTagInfo> TagInfos = ZoneGraphSettings->GetTagInfos();
22 Объявляет — TOptional<FZoneGraphTagMask> TagsOpt = UE::ZoneGraph::PropertyUtils::GetValue<FZoneGraphTagMask>(MaskProperty);
23 Если (TagsOpt.IsSet())
25   Объявляет — FZoneGraphTagMask Tags = TagsOpt.GetValue();
27   Объявляет — FLinearColor Color = FLinearColor::Black;
28   Перебор — for (const FZoneGraphTagInfo& Info : TagInfos)
30     Если (Tags.Contains(Info.Tag))
32       Если (Info.IsValid())
34         Записывает в Color значение FLinearColor(Info.Color)
35         Выходит из ближайшего цикла или switch — break;
39   Возвращает Color
41 Возвращает FLinearColor::Transparent
```

<a id="sym-797118"></a>

## UE::ZoneGraph::PropertyUtils::GetMaskDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphPropertyUtils.cpp, строка 44 · function

```
FText UE::ZoneGraph::PropertyUtils::GetMaskDescription(TSharedPtr<IPropertyHandle> MaskProperty)
```

AST · строки 44–87

```
46 Если (!MaskProperty.IsValid())
48   Возвращает FText::GetEmpty()
51 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
52 Вызывает check(ZoneGraphSettings)
53 Объявляет — TConstArrayView<FZoneGraphTagInfo> TagInfos = ZoneGraphSettings->GetTagInfos();
55 Объявляет — TOptional<FZoneGraphTagMask> TagsOpt = UE::ZoneGraph::PropertyUtils::GetValue<FZoneGraphTagMask>(MaskProperty);
56 Если (TagsOpt.IsSet())
58   Объявляет — FZoneGraphTagMask Tags = TagsOpt.GetValue();
60   Объявляет — TArray<FText> Names;
61   Перебор — for (const FZoneGraphTagInfo& Info : TagInfos)
63     Если (Tags.Contains(Info.Tag))
65       Если (Info.IsValid())
67         Вызывает Names.Add(FText::FromName(Info.Name))
71   Если (Names.Num() == 0)
73     Возвращает LOCTEXT("EmptyMask", "(Empty)")
75   Иначе
77     Если (Names.Num() > 2)
79       Вызывает Names.SetNum(2)
80       Вызывает Names.Add(FText::FromString(TEXT("...")))
83   Возвращает FText::Join(FText::FromString(TEXT(", ")), Names)
86 Возвращает LOCTEXT("MultipleSelected", "(Multiple Selected)")
```

<a id="sym-797119"></a>

## UE::ZoneGraph::PropertyUtils::GetValue

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphPropertyUtils.h, строка 19 · function

```
TOptional<T> UE::ZoneGraph::PropertyUtils::GetValue(const TSharedPtr<IPropertyHandle> & ValueProperty)
```

AST · строки 19–60

```
21 Если (!ValueProperty)
23   Возвращает TOptional<T>()
26 Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(ValueProperty->GetProperty());
27 Если (!StructProperty)
29   Возвращает TOptional<T>()
31 Если (StructProperty->Struct != TBaseStructure<T>::Get())
33   Возвращает TOptional<T>()
36 Объявляет — T Value = T();
37 Объявляет — bool bValueSet = false;
39 Объявляет — TArray<void*> RawData;
40 Вызывает ValueProperty->AccessRawData(RawData)
41 Перебор — for (void* Data : RawData)
43   Если (Data)
45     Объявляет — T CurValue = *reinterpret_cast<T*>(Data);
46     Если (!bValueSet)
48       Записывает в bValueSet значение true
49       Записывает в Value значение CurValue
51     Иначе
51       Если (CurValue != Value)
54         Возвращает TOptional<T>()
59 Возвращает TOptional<T>(Value)
```

<a id="sym-797120"></a>

## UE::ZoneGraph::PropertyUtils::SetValue

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphPropertyUtils.h, строка 64 · function

```
void UE::ZoneGraph::PropertyUtils::SetValue(TSharedPtr<IPropertyHandle> & ValueProperty,T NewValue,EPropertyValueSetFlags::Type Flags=0)
```

AST · строки 64–114

```
66 Если (!ValueProperty)
68   Завершает вызов без значения
71 Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(ValueProperty->GetProperty());
72 Если (!StructProperty)
74   Завершает вызов без значения
76 Если (StructProperty->Struct != TBaseStructure<T>::Get())
78   Завершает вызов без значения
81 Объявляет — const bool bTransactable = (Flags & EPropertyValueSetFlags::NotTransactable) == 0;
82 Объявляет — bool bNotifiedPreChange = false;
83 Объявляет — TArray<void*> RawData;
84 Вызывает ValueProperty->AccessRawData(RawData)
85 Перебор — for (void* Data : RawData)
87   Если (Data)
89     Если (!bNotifiedPreChange)
91       Если (bTransactable && GEditor)
93         Вызывает GEditor->BeginTransaction(FText::Format(LOCTEXT("SetPropertyValue", "Set {0}"), ValueProperty->GetPropertyDisplayName()))
95       Вызывает ValueProperty->NotifyPreChange()
96       Записывает в bNotifiedPreChange значение true
99     Объявляет — T* Value = reinterpret_cast<T*>(Data);
100     Записывает в *Value значение NewValue
104 Если (bNotifiedPreChange)
106   Вызывает ValueProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
107   Если (bTransactable && GEditor)
109     Вызывает GEditor->EndTransaction()
113 Вызывает ValueProperty->NotifyFinishedChangingProperties()
```

<a id="sym-797121"></a>

## UE::ZoneGraph::PropertyUtils::GetMaskColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphPropertyUtils.h, строка 116 · prototype

```
FLinearColor UE::ZoneGraph::PropertyUtils::GetMaskColor(TSharedPtr<IPropertyHandle> MaskProperty)
```

[Разбор связанной реализации](symbols-0798.md#sym-797117)

<a id="sym-797122"></a>

## UE::ZoneGraph::PropertyUtils::GetMaskDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphPropertyUtils.h, строка 117 · prototype

```
FText UE::ZoneGraph::PropertyUtils::GetMaskDescription(TSharedPtr<IPropertyHandle> MaskProperty)
```

[Разбор связанной реализации](symbols-0798.md#sym-797118)

<a id="sym-797123"></a>

## FZoneGraphTagDetails::MakeInstance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagDetails.cpp, строка 22 · function

```
TSharedRef<IPropertyTypeCustomization> FZoneGraphTagDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FZoneGraphTagDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает MakeShareable(new FZoneGraphTagDetails)
```

<a id="sym-797124"></a>

## FZoneGraphTagDetails::CustomizeHeader

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagDetails.cpp, строка 27 · function

```
void FZoneGraphTagDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 27–71

```
29 Записывает в StructProperty значение StructPropertyHandle
30 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities().Get()
31 Записывает в BitProperty значение StructProperty->GetChildHandle(TEXT("Bit"))
33 Вызывает UE::ZoneGraphDelegates::OnZoneGraphTagsChanged.AddSP(this, &FZoneGraphTagDetails::CacheTagInfos)
34 Вызывает CacheTagInfos()
36 Операция — HeaderRow .NameContent() [ StructProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.0f) [ SNew(SComboButton) .OnGetMenuContent(this, &FZoneGraphTagDetails::OnGetComboContent) .ContentPadding(FMargin(2.0f, 0.0f)) .ButtonContent() [ SNew(SHorizontalBox) // Color + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(25) .VAlign(VAlign_Center) [ SNew(SColorBlock) .Color(this, &FZoneGraphTagDetails::GetColor) .Size(FVector2D(16.0f, 16.0f)) ] // Description + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(this, &FZoneGraphTagDetails::GetDescription) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ] ]
```

<a id="sym-797125"></a>

## FZoneGraphTagDetails::CustomizeChildren

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagDetails.cpp, строка 73 · function

```
void FZoneGraphTagDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-797126"></a>

## FZoneGraphTagDetails::CacheTagInfos

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagDetails.cpp, строка 77 · function

```
void FZoneGraphTagDetails::CacheTagInfos()
```

AST · строки 77–84

```
79 Вызывает TagInfos.Reset()
80 Если (const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>())
82   Вызывает ZoneGraphSettings->GetValidTagInfos(TagInfos)
```

<a id="sym-797127"></a>

## FZoneGraphTagDetails::GetColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagDetails.cpp, строка 87 · function

```
FLinearColor FZoneGraphTagDetails::GetColor() const
```

AST · строки 87–105

```
89 Объявляет — uint8 Bit = 0;
90 Если (BitProperty->GetValue(Bit) == FPropertyAccess::Success)
93   Объявляет — FLinearColor Color = FLinearColor::Black;
94   Перебор — for (const FZoneGraphTagInfo& Info : TagInfos)
96     Если (Info.Tag.Get() == Bit)
98       Записывает в Color значение FLinearColor(Info.Color)
99       Выходит из ближайшего цикла или switch — break;
102   Возвращает Color
104 Возвращает FLinearColor::Transparent
```

<a id="sym-797128"></a>

## FZoneGraphTagDetails::GetDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagDetails.cpp, строка 107 · function

```
FText FZoneGraphTagDetails::GetDescription() const
```

AST · строки 107–130

```
109 Объявляет — uint8 Bit = 0;
110 Объявляет — FPropertyAccess::Result Result = BitProperty->GetValue(Bit);
111 Если (Result == FPropertyAccess::Success)
113   Объявляет — FText Name = LOCTEXT("NameEmpty", "(Empty)");
114   Перебор — for (const FZoneGraphTagInfo& Info : TagInfos)
116     Если (Info.Tag.Get() == Bit)
118       Записывает в Name значение FText::FromName(Info.Name)
119       Выходит из ближайшего цикла или switch — break;
122   Возвращает Name
124 Иначе
124   Если (Result == FPropertyAccess::MultipleValues)
126     Возвращает LOCTEXT("MultipleSelected", "(Multiple Selected)")
129 Возвращает FText::GetEmpty()
```

<a id="sym-797129"></a>

## FZoneGraphTagDetails::OnGetComboContent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagDetails.cpp, строка 132 · function

```
TSharedRef<SWidget> FZoneGraphTagDetails::OnGetComboContent() const
```

AST · строки 132–169

```
134 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
136 Объявляет — FUIAction EditTagsItemAction(FExecuteAction::CreateSP(const_cast<FZoneGraphTagDetails*>(this), &FZoneGraphTagDetails::OnEditTags));
137 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("EditTags", "Edit Tags..."), TAttribute<FText>(), FSlateIcon(), EditTagsItemAction)
138 Вызывает MenuBuilder.AddMenuSeparator()
140 Перебор — for (const FZoneGraphTagInfo& Info : TagInfos)
142   Объявляет — const uint8 Bit = Info.Tag.Get();
143   Объявляет — FUIAction BitItemAction(FExecuteAction::CreateSP(const_cast<FZoneGraphTagDetails*>(this), &FZoneGraphTagDetails::OnSetBit, Bit));
145   Объявляет — TSharedRef<SWidget> Widgets = SNew(SHorizontalBox) // Color + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(25) .VAlign(VAlign_Center) [ SNew(SColorBlock) .Color(Info.Color) .Size(FVector2D(16.0f, 16.0f)) ] // Description + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(FText::FromName(Info.Name)) ];
165   Вызывает MenuBuilder.AddMenuEntry(BitItemAction, Widgets)
168 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-797130"></a>

## FZoneGraphTagDetails::OnEditTags

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagDetails.cpp, строка 171 · function

```
void FZoneGraphTagDetails::OnEditTags()
```

AST · строки 171–176

```
173 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
175 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer(ZoneGraphSettings->GetContainerName(), ZoneGraphSettings->GetCategoryName(), ZoneGraphSettings->GetSectionName())
```

<a id="sym-797131"></a>

## FZoneGraphTagDetails::OnSetBit

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagDetails.cpp, строка 178 · function

```
void FZoneGraphTagDetails::OnSetBit(uint8 Bit)
```

Передаёт управление BitProperty->SetValue с аргументами Bit. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает BitProperty->SetValue(Bit)
```

<a id="sym-797132"></a>

## FZoneGraphTagDetails::MakeInstance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagDetails.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FZoneGraphTagDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0798.md#sym-797123)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-797133"></a>

## FZoneGraphTagDetails::CustomizeHeader

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagDetails.h, строка 21 · prototype

```
void FZoneGraphTagDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0798.md#sym-797124)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-797134"></a>

## FZoneGraphTagDetails::CustomizeChildren

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagDetails.h, строка 22 · prototype

```
void FZoneGraphTagDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0798.md#sym-797125)

<a id="sym-797135"></a>

## FZoneGraphTagDetails::GetColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagDetails.h, строка 26 · prototype

```
FLinearColor FZoneGraphTagDetails::GetColor() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797127)

<a id="sym-797136"></a>

## FZoneGraphTagDetails::GetDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagDetails.h, строка 27 · prototype

```
FText FZoneGraphTagDetails::GetDescription() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797128)

<a id="sym-797137"></a>

## FZoneGraphTagDetails::OnGetComboContent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagDetails.h, строка 28 · prototype

```
TSharedRef<SWidget> FZoneGraphTagDetails::OnGetComboContent() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797129)

<a id="sym-797138"></a>

## FZoneGraphTagDetails::OnEditTags

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagDetails.h, строка 30 · prototype

```
void FZoneGraphTagDetails::OnEditTags()
```

[Разбор связанной реализации](symbols-0798.md#sym-797130)

<a id="sym-797139"></a>

## FZoneGraphTagDetails::OnSetBit

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagDetails.h, строка 31 · prototype

```
void FZoneGraphTagDetails::OnSetBit(uint8 Bit)
```

[Разбор связанной реализации](symbols-0798.md#sym-797131)

<a id="sym-797140"></a>

## FZoneGraphTagDetails::CacheTagInfos

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagDetails.h, строка 33 · prototype

```
void FZoneGraphTagDetails::CacheTagInfos()
```

[Разбор связанной реализации](symbols-0798.md#sym-797126)

<a id="sym-797141"></a>

## FZoneGraphTagFilterDetails::MakeInstance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.cpp, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> FZoneGraphTagFilterDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FZoneGraphTagFilterDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает MakeShareable(new FZoneGraphTagFilterDetails)
```

<a id="sym-797142"></a>

## FZoneGraphTagFilterDetails::CustomizeHeader

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.cpp, строка 19 · function

```
void FZoneGraphTagFilterDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 19–143

```
21 Записывает в StructProperty значение StructPropertyHandle
22 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities().Get()
23 Записывает в AnyTagsProperty значение StructProperty->GetChildHandle(TEXT("AnyTags"))
24 Записывает в AllTagsProperty значение StructProperty->GetChildHandle(TEXT("AllTags"))
25 Записывает в NotTagsProperty значение StructProperty->GetChildHandle(TEXT("NotTags"))
26 Записывает в AnyTagsMaskProperty значение AnyTagsProperty->GetChildHandle(TEXT("Mask"))
27 Записывает в AllTagsMaskProperty значение AllTagsProperty->GetChildHandle(TEXT("Mask"))
28 Записывает в NotTagsMaskProperty значение NotTagsProperty->GetChildHandle(TEXT("Mask"))
30 Операция — HeaderRow .NameContent() [ StructProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(400.0f) [ SNew(SHorizontalBox) // Any Tags + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(LOCTEXT("ANY", "ANY")) .TextStyle(FZoneGraphEditorStyle::Get(), "ZoneGraph.Tag.Label") .Visibility(this, &FZoneGraphTagFilterDetails::IsAnyTagsVisible) ] // Color + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(25) .VAlign(VAlign_Center) [ SNew(SColorBlock) .Color(this, &FZoneGraphTagFilterDetails::GetAnyTagsColor) .Size(FVector2D(16.0f, 16.0f)) .Visibility(this, &FZoneGraphTagFilterDetails::IsAnyTagsVisible) ] // Description + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(this, &FZoneGraphTagFilterDetails::GetAnyTagsDescription) .Font(IDetailLayoutBuilder::GetDetailFont()) .Visibility(this, &FZoneGraphTagFilterDetails::IsAnyTagsVisible) ] // All Tags + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(LOCTEXT("ALL", "ALL")) .TextStyle(FZoneGraphEditorStyle::Get(), "ZoneGraph.Tag.Label") .Visibility(this, &FZoneGraphTagFilterDetails::IsAllTagsVisible) ] // Color + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(25) .VAlign(VAlign_Center) [ SNew(SColorBlock) .Color(this, &FZoneGraphTagFilterDetails::GetAllTagsColor) .Size(FVector2D(16.0f, 16.0f)) .Visibility(this, &FZoneGraphTagFilterDetails::IsAllTagsVisible) ] // Description + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(this, &FZoneGraphTagFilterDetails::GetAllTagsDescription) .Font(IDetailLayoutBuilder::GetDetailFont()) .Visibility(this, &FZoneGraphTagFilterDetails::IsAllTagsVisible) ] // Not Tags + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(12.0f, 2.0f, 6.0f, 2.0f)) [ SNew(STextBlock) .Text(LOCTEXT("NOT", "NOT")) .TextStyle(FZoneGraphEditorStyle::Get(), "ZoneGraph.Tag.Label") .Visibility(this, &FZoneGraphTagFilterDetails::IsNotTagsVisible) ] // Color + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(25) .VAlign(VAlign_Center) [ SNew(SColorBlock) .Color(this, &FZoneGraphTagFilterDetails::GetNotTagsColor) .Size(FVector2D(16.0f, 16.0f)) .Visibility(this, &FZoneGraphTagFilterDetails::IsNotTagsVisible) ] // Description + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(this, &FZoneGraphTagFilterDetails::GetNotTagsDescription) .Font(IDetailLayoutBuilder::GetDetailFont()) .Visibility(this, &FZoneGraphTagFilterDetails::IsNotTagsVisible) ] ]
```

<a id="sym-797143"></a>

## FZoneGraphTagFilterDetails::CustomizeChildren

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.cpp, строка 145 · function

```
void FZoneGraphTagFilterDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 145–159

```
147 Объявляет — uint32 ChildNum = 0;
148 Если (StructPropertyHandle->GetNumChildren(ChildNum) == FPropertyAccess::Success)
150   Цикл — for (uint32 ChildIndex = 0; ChildIndex < ChildNum; ++ChildIndex)
152     Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = StructPropertyHandle->GetChildHandle(ChildIndex);
153     Если (ChildProperty)
155       Вызывает StructBuilder.AddProperty(ChildProperty.ToSharedRef())
```

<a id="sym-797144"></a>

## FZoneGraphTagFilterDetails::GetAnyTagsColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.cpp, строка 161 · function

```
FLinearColor FZoneGraphTagFilterDetails::GetAnyTagsColor() const
```

Возвращает результат UE::ZoneGraph::PropertyUtils::GetMaskColor с аргументами AnyTagsProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает UE::ZoneGraph::PropertyUtils::GetMaskColor(AnyTagsProperty)
```

<a id="sym-797145"></a>

## FZoneGraphTagFilterDetails::GetAnyTagsDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.cpp, строка 166 · function

```
FText FZoneGraphTagFilterDetails::GetAnyTagsDescription() const
```

Возвращает результат UE::ZoneGraph::PropertyUtils::GetMaskDescription с аргументами AnyTagsProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает UE::ZoneGraph::PropertyUtils::GetMaskDescription(AnyTagsProperty)
```

<a id="sym-797146"></a>

## FZoneGraphTagFilterDetails::IsAnyTagsVisible

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.cpp, строка 171 · function

```
EVisibility FZoneGraphTagFilterDetails::IsAnyTagsVisible() const
```

AST · строки 171–176

```
173 Объявляет — uint32 Mask = 0;
174 Объявляет — FPropertyAccess::Result Result = AnyTagsMaskProperty->GetValue(Mask);
175 Возвращает Mask != 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-797147"></a>

## FZoneGraphTagFilterDetails::GetAllTagsColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.cpp, строка 179 · function

```
FLinearColor FZoneGraphTagFilterDetails::GetAllTagsColor() const
```

Возвращает результат UE::ZoneGraph::PropertyUtils::GetMaskColor с аргументами AllTagsProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает UE::ZoneGraph::PropertyUtils::GetMaskColor(AllTagsProperty)
```

<a id="sym-797148"></a>

## FZoneGraphTagFilterDetails::GetAllTagsDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.cpp, строка 184 · function

```
FText FZoneGraphTagFilterDetails::GetAllTagsDescription() const
```

Возвращает результат UE::ZoneGraph::PropertyUtils::GetMaskDescription с аргументами AllTagsProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает UE::ZoneGraph::PropertyUtils::GetMaskDescription(AllTagsProperty)
```

<a id="sym-797149"></a>

## FZoneGraphTagFilterDetails::IsAllTagsVisible

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.cpp, строка 189 · function

```
EVisibility FZoneGraphTagFilterDetails::IsAllTagsVisible() const
```

AST · строки 189–194

```
191 Объявляет — uint32 Mask = 0;
192 Объявляет — FPropertyAccess::Result Result = AllTagsMaskProperty->GetValue(Mask);
193 Возвращает Mask != 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-797150"></a>

## FZoneGraphTagFilterDetails::GetNotTagsColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.cpp, строка 197 · function

```
FLinearColor FZoneGraphTagFilterDetails::GetNotTagsColor() const
```

Возвращает результат UE::ZoneGraph::PropertyUtils::GetMaskColor с аргументами NotTagsProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает UE::ZoneGraph::PropertyUtils::GetMaskColor(NotTagsProperty)
```

<a id="sym-797151"></a>

## FZoneGraphTagFilterDetails::GetNotTagsDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.cpp, строка 202 · function

```
FText FZoneGraphTagFilterDetails::GetNotTagsDescription() const
```

Возвращает результат UE::ZoneGraph::PropertyUtils::GetMaskDescription с аргументами NotTagsProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает UE::ZoneGraph::PropertyUtils::GetMaskDescription(NotTagsProperty)
```

<a id="sym-797152"></a>

## FZoneGraphTagFilterDetails::IsNotTagsVisible

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.cpp, строка 207 · function

```
EVisibility FZoneGraphTagFilterDetails::IsNotTagsVisible() const
```

AST · строки 207–212

```
209 Объявляет — uint32 Mask = 0;
210 Объявляет — FPropertyAccess::Result Result = NotTagsMaskProperty->GetValue(Mask);
211 Возвращает Mask != 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-797153"></a>

## FZoneGraphTagFilterDetails::MakeInstance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FZoneGraphTagFilterDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0798.md#sym-797141)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-797154"></a>

## FZoneGraphTagFilterDetails::CustomizeHeader

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.h, строка 21 · prototype

```
void FZoneGraphTagFilterDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0798.md#sym-797142)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-797155"></a>

## FZoneGraphTagFilterDetails::CustomizeChildren

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.h, строка 22 · prototype

```
void FZoneGraphTagFilterDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0798.md#sym-797143)

<a id="sym-797156"></a>

## FZoneGraphTagFilterDetails::GetAnyTagsColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.h, строка 26 · prototype

```
FLinearColor FZoneGraphTagFilterDetails::GetAnyTagsColor() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797144)

<a id="sym-797157"></a>

## FZoneGraphTagFilterDetails::GetAnyTagsDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.h, строка 27 · prototype

```
FText FZoneGraphTagFilterDetails::GetAnyTagsDescription() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797145)

<a id="sym-797158"></a>

## FZoneGraphTagFilterDetails::IsAnyTagsVisible

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.h, строка 28 · prototype

```
EVisibility FZoneGraphTagFilterDetails::IsAnyTagsVisible() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797146)

<a id="sym-797159"></a>

## FZoneGraphTagFilterDetails::GetAllTagsColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.h, строка 30 · prototype

```
FLinearColor FZoneGraphTagFilterDetails::GetAllTagsColor() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797147)

<a id="sym-797160"></a>

## FZoneGraphTagFilterDetails::GetAllTagsDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.h, строка 31 · prototype

```
FText FZoneGraphTagFilterDetails::GetAllTagsDescription() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797148)

<a id="sym-797161"></a>

## FZoneGraphTagFilterDetails::IsAllTagsVisible

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.h, строка 32 · prototype

```
EVisibility FZoneGraphTagFilterDetails::IsAllTagsVisible() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797149)

<a id="sym-797162"></a>

## FZoneGraphTagFilterDetails::GetNotTagsColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.h, строка 34 · prototype

```
FLinearColor FZoneGraphTagFilterDetails::GetNotTagsColor() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797150)

<a id="sym-797163"></a>

## FZoneGraphTagFilterDetails::GetNotTagsDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.h, строка 35 · prototype

```
FText FZoneGraphTagFilterDetails::GetNotTagsDescription() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797151)

<a id="sym-797164"></a>

## FZoneGraphTagFilterDetails::IsNotTagsVisible

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagFilterDetails.h, строка 36 · prototype

```
EVisibility FZoneGraphTagFilterDetails::IsNotTagsVisible() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797152)

<a id="sym-797165"></a>

## FZoneGraphTagInfoDetails::MakeInstance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagInfoDetails.cpp, строка 25 · function

```
TSharedRef<IPropertyTypeCustomization> FZoneGraphTagInfoDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FZoneGraphTagInfoDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает MakeShareable(new FZoneGraphTagInfoDetails)
```

<a id="sym-797166"></a>

## FZoneGraphTagInfoDetails::CustomizeHeader

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagInfoDetails.cpp, строка 30 · function

```
void FZoneGraphTagInfoDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 30–79

```
32 Записывает в StructProperty значение StructPropertyHandle
33 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities().Get()
35 Записывает в NameProperty значение StructProperty->GetChildHandle(TEXT("Name"))
36 Записывает в ColorProperty значение StructProperty->GetChildHandle(TEXT("Color"))
37 Записывает в TagProperty значение StructProperty->GetChildHandle(TEXT("Tag"))
39 Операция — HeaderRow .WholeRowContent() [ SNew(SHorizontalBox) // Tag Number + SHorizontalBox::Slot() .FillWidth(0.1f) .MaxWidth(30.0f) .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(this, &FZoneGraphTagInfoDetails::GetTagDescription) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(25) .VAlign(VAlign_Center) [ SAssignNew(ColorWidget, SColorBlock) .Color(this, &FZoneGraphTagInfoDetails::GetColor) .Size(FVector2D(16.0f, 16.0f)) .OnMouseButtonDown(this, &FZoneGraphTagInfoDetails::OnColorPressed) ] // Description + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ NameProperty->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .Padding(FMargin(12.0f, 0.0f)) .HAlign(HAlign_Right) [ StructPropertyHandle->CreateDefaultPropertyButtonWidgets() ] ]
```

<a id="sym-797167"></a>

## FZoneGraphTagInfoDetails::OnColorPressed

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagInfoDetails.cpp, строка 81 · function

```
FReply FZoneGraphTagInfoDetails::OnColorPressed(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 81–102

```
83 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
85   Возвращает FReply::Unhandled()
88 Объявляет — TOptional<FColor> Color = UE::ZoneGraph::PropertyUtils::GetValue<FColor>(ColorProperty);
90 Объявляет — FColorPickerArgs PickerArgs;
91 Записывает в PickerArgs.bOnlyRefreshOnMouseUp значение true
92 Записывает в PickerArgs.ParentWidget значение ColorWidget
93 Записывает в PickerArgs.bUseAlpha значение false
94 Записывает в PickerArgs.bOnlyRefreshOnOk значение true
95 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
96 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &FZoneGraphTagInfoDetails::SetColor)
97 Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP(this, &FZoneGraphTagInfoDetails::OnColorPickerCancelled)
98 Записывает в PickerArgs.InitialColor значение Color.Get(FColor(128, 128, 128))
99 Вызывает OpenColorPicker(PickerArgs)
101 Возвращает FReply::Handled()
```

<a id="sym-797168"></a>

## FZoneGraphTagInfoDetails::SetColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagInfoDetails.cpp, строка 104 · function

```
void FZoneGraphTagInfoDetails::SetColor(FLinearColor NewColor)
```

AST · строки 104–107

```
106 Вызывает UE::ZoneGraph::PropertyUtils::SetValue<FColor>(ColorProperty, NewColor.ToFColor(true /*bSRGB*/))
```

<a id="sym-797169"></a>

## FZoneGraphTagInfoDetails::OnColorPickerCancelled

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagInfoDetails.cpp, строка 109 · function

```
void FZoneGraphTagInfoDetails::OnColorPickerCancelled(FLinearColor OriginalColor)
```

AST · строки 109–112

```
111 Вызывает UE::ZoneGraph::PropertyUtils::SetValue<FColor>(ColorProperty, OriginalColor.ToFColor(true /*bSRGB*/))
```

<a id="sym-797170"></a>

## FZoneGraphTagInfoDetails::CustomizeChildren

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagInfoDetails.cpp, строка 114 · function

```
void FZoneGraphTagInfoDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 114–116

```
115 Пустое тело функции.
```

<a id="sym-797171"></a>

## FZoneGraphTagInfoDetails::GetTagDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagInfoDetails.cpp, строка 118 · function

```
FText FZoneGraphTagInfoDetails::GetTagDescription() const
```

AST · строки 118–126

```
120 Объявляет — FZoneGraphTag Tag = UE::ZoneGraph::PropertyUtils::GetValue<FZoneGraphTag>(TagProperty).Get(FZoneGraphTag());
121 Если (Tag.IsValid())
123   Возвращает FText::AsNumber(Tag.Get())
125 Возвращает FText::GetEmpty()
```

<a id="sym-797172"></a>

## FZoneGraphTagInfoDetails::GetColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagInfoDetails.cpp, строка 128 · function

```
FLinearColor FZoneGraphTagInfoDetails::GetColor() const
```

AST · строки 128–132

```
130 Объявляет — TOptional<FColor> Color = UE::ZoneGraph::PropertyUtils::GetValue<FColor>(ColorProperty);
131 Возвращает Color.Get(FColor(128, 128, 128))
```

<a id="sym-797173"></a>

## FZoneGraphTagInfoDetails::MakeInstance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagInfoDetails.h, строка 21 · prototype

```
TSharedRef<IPropertyTypeCustomization> FZoneGraphTagInfoDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0798.md#sym-797165)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-797174"></a>

## FZoneGraphTagInfoDetails::CustomizeHeader

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagInfoDetails.h, строка 24 · prototype

```
void FZoneGraphTagInfoDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0798.md#sym-797166)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-797175"></a>

## FZoneGraphTagInfoDetails::CustomizeChildren

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagInfoDetails.h, строка 25 · prototype

```
void FZoneGraphTagInfoDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0798.md#sym-797170)

<a id="sym-797176"></a>

## FZoneGraphTagInfoDetails::GetColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagInfoDetails.h, строка 29 · prototype

```
FLinearColor FZoneGraphTagInfoDetails::GetColor() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797172)

<a id="sym-797177"></a>

## FZoneGraphTagInfoDetails::GetTagDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagInfoDetails.h, строка 30 · prototype

```
FText FZoneGraphTagInfoDetails::GetTagDescription() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797171)

<a id="sym-797178"></a>

## FZoneGraphTagInfoDetails::OnColorPressed

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagInfoDetails.h, строка 32 · prototype

```
FReply FZoneGraphTagInfoDetails::OnColorPressed(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0798.md#sym-797167)

<a id="sym-797179"></a>

## FZoneGraphTagInfoDetails::SetColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagInfoDetails.h, строка 33 · prototype

```
void FZoneGraphTagInfoDetails::SetColor(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-0798.md#sym-797168)

<a id="sym-797180"></a>

## FZoneGraphTagInfoDetails::OnColorPickerCancelled

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagInfoDetails.h, строка 34 · prototype

```
void FZoneGraphTagInfoDetails::OnColorPickerCancelled(FLinearColor OriginalColor)
```

[Разбор связанной реализации](symbols-0798.md#sym-797169)

<a id="sym-797181"></a>

## FZoneGraphTagMaskDetails::MakeInstance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.cpp, строка 23 · function

```
TSharedRef<IPropertyTypeCustomization> FZoneGraphTagMaskDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FZoneGraphTagMaskDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает MakeShareable(new FZoneGraphTagMaskDetails)
```

<a id="sym-797182"></a>

## FZoneGraphTagMaskDetails::CustomizeHeader

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.cpp, строка 28 · function

```
void FZoneGraphTagMaskDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 28–71

```
30 Записывает в StructProperty значение StructPropertyHandle
31 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities().Get()
32 Записывает в MaskProperty значение StructProperty->GetChildHandle(TEXT("Mask"))
33 Вызывает check(MaskProperty.IsValid())
35 Операция — HeaderRow .NameContent() [ StructProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.0f) [ SNew(SComboButton) .OnGetMenuContent(this, &FZoneGraphTagMaskDetails::OnGetComboContent) .MenuPlacement(MenuPlacement_BelowAnchor) // To prevent popup flickering when content changes. .ContentPadding(FMargin(2.0f, 0.0f)) .ButtonContent() [ SNew(SHorizontalBox) // Color + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(25) .VAlign(VAlign_Center) [ SNew(SColorBlock) .Color(this, &FZoneGraphTagMaskDetails::GetColor) .Size(FVector2D(16.0f, 16.0f)) ] // Description + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(this, &FZoneGraphTagMaskDetails::GetDescription) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
```

<a id="sym-797183"></a>

## FZoneGraphTagMaskDetails::CustomizeChildren

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.cpp, строка 73 · function

```
void FZoneGraphTagMaskDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-797184"></a>

## FZoneGraphTagMaskDetails::GetColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.cpp, строка 78 · function

```
FLinearColor FZoneGraphTagMaskDetails::GetColor() const
```

Возвращает результат UE::ZoneGraph::PropertyUtils::GetMaskColor с аргументами StructProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает UE::ZoneGraph::PropertyUtils::GetMaskColor(StructProperty)
```

<a id="sym-797185"></a>

## FZoneGraphTagMaskDetails::GetDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.cpp, строка 83 · function

```
FText FZoneGraphTagMaskDetails::GetDescription() const
```

Возвращает результат UE::ZoneGraph::PropertyUtils::GetMaskDescription с аргументами StructProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает UE::ZoneGraph::PropertyUtils::GetMaskDescription(StructProperty)
```

<a id="sym-797186"></a>

## FZoneGraphTagMaskDetails::OnGetComboContent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.cpp, строка 88 · function

```
TSharedRef<SWidget> FZoneGraphTagMaskDetails::OnGetComboContent() const
```

AST · строки 88–148

```
90 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
92 Объявляет — TConstArrayView<FZoneGraphTagInfo> TagInfos;
93 Если (const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>())
95   Записывает в TagInfos значение ZoneGraphSettings->GetTagInfos()
98 Объявляет — FUIAction EditTagsItemAction(FExecuteAction::CreateSP(const_cast<FZoneGraphTagMaskDetails*>(this), &FZoneGraphTagMaskDetails::OnEditTags));
99 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("EditTags", "Edit Tags..."), TAttribute<FText>(), FSlateIcon(), EditTagsItemAction)
100 Вызывает MenuBuilder.AddMenuSeparator()
102 Объявляет — FUIAction SetAllItemAction(FExecuteAction::CreateSP(const_cast<FZoneGraphTagMaskDetails*>(this), &FZoneGraphTagMaskDetails::OnSetMask, FZoneGraphTagMask::All));
103 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("SetAll", "All"), TAttribute<FText>(), FSlateIcon(), SetAllItemAction)
104 Объявляет — FUIAction SetNoneItemAction(FExecuteAction::CreateSP(const_cast<FZoneGraphTagMaskDetails*>(this), &FZoneGraphTagMaskDetails::OnSetMask, FZoneGraphTagMask::None));
105 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("SetNone", "None"), TAttribute<FText>(), FSlateIcon(), SetNoneItemAction)
106 Вызывает MenuBuilder.AddMenuSeparator()
108 Перебор — for (const FZoneGraphTagInfo& Info : TagInfos)
110   Объявляет — const uint32 BitMask = uint32(1) << Info.Tag.Get();
111   Если (Info.IsValid())
113     Объявляет — FUIAction BitItemAction ( FExecuteAction::CreateSP(const_cast<FZoneGraphTagMaskDetails*>(this), &FZoneGraphTagMaskDetails::OnToggleBit, BitMask), FCanExecuteAction(), FIsActionChecked::CreateSP(const_cast<FZoneGraphTagMaskDetails*>(this), &FZoneGraphTagMaskDetails::OnIsBitSet, BitMask) );
120     Объявляет — FText BitName = FText::FromName(Info.Name);
122     Объявляет — TSharedRef<SWidget> Widgets = SNew(SHorizontalBox) // Color + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(25) .VAlign(VAlign_Center) [ SNew(SColorBlock) .Color(Info.Color) .Size(FVector2D(16.0f, 16.0f)) ] // Description + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(BitName) ];
142     Вызывает MenuBuilder.AddMenuEntry(BitItemAction, Widgets, FName(), TAttribute<FText>(), EUserInterfaceActionType::Check)
147 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-797187"></a>

## FZoneGraphTagMaskDetails::OnEditTags

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.cpp, строка 150 · function

```
void FZoneGraphTagMaskDetails::OnEditTags()
```

AST · строки 150–155

```
152 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
154 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer(ZoneGraphSettings->GetContainerName(), ZoneGraphSettings->GetCategoryName(), ZoneGraphSettings->GetSectionName())
```

<a id="sym-797188"></a>

## FZoneGraphTagMaskDetails::OnToggleBit

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.cpp, строка 157 · function

```
void FZoneGraphTagMaskDetails::OnToggleBit(uint32 BitMask)
```

AST · строки 157–165

```
159 Объявляет — uint32 Mask = 0;
160 Если (MaskProperty->GetValue(Mask) == FPropertyAccess::Success)
162   Обновляет Mask операцией ^= с BitMask
163   Вызывает MaskProperty->SetValue(Mask)
```

<a id="sym-797189"></a>

## FZoneGraphTagMaskDetails::OnSetMask

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.cpp, строка 167 · function

```
void FZoneGraphTagMaskDetails::OnSetMask(FZoneGraphTagMask Mask)
```

AST · строки 167–170

```
169 Вызывает MaskProperty->SetValue(Mask.GetValue())
```

<a id="sym-797190"></a>

## FZoneGraphTagMaskDetails::OnIsBitSet

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.cpp, строка 172 · function

```
bool FZoneGraphTagMaskDetails::OnIsBitSet(uint32 BitMask) const
```

AST · строки 172–180

```
174 Объявляет — uint32 Mask = 0;
175 Если (MaskProperty->GetValue(Mask) == FPropertyAccess::Success)
177   Возвращает (Mask & BitMask) != 0
179 Возвращает false
```

<a id="sym-797191"></a>

## FZoneGraphTagMaskDetails::MakeInstance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FZoneGraphTagMaskDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0798.md#sym-797181)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-797192"></a>

## FZoneGraphTagMaskDetails::CustomizeHeader

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.h, строка 21 · prototype

```
void FZoneGraphTagMaskDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0798.md#sym-797182)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-797193"></a>

## FZoneGraphTagMaskDetails::CustomizeChildren

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.h, строка 22 · prototype

```
void FZoneGraphTagMaskDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0798.md#sym-797183)

<a id="sym-797194"></a>

## FZoneGraphTagMaskDetails::GetColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.h, строка 26 · prototype

```
FLinearColor FZoneGraphTagMaskDetails::GetColor() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797184)

<a id="sym-797195"></a>

## FZoneGraphTagMaskDetails::GetDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.h, строка 27 · prototype

```
FText FZoneGraphTagMaskDetails::GetDescription() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797185)

<a id="sym-797196"></a>

## FZoneGraphTagMaskDetails::OnGetComboContent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.h, строка 28 · prototype

```
TSharedRef<SWidget> FZoneGraphTagMaskDetails::OnGetComboContent() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797186)

<a id="sym-797197"></a>

## FZoneGraphTagMaskDetails::OnEditTags

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.h, строка 30 · prototype

```
void FZoneGraphTagMaskDetails::OnEditTags()
```

[Разбор связанной реализации](symbols-0798.md#sym-797187)

<a id="sym-797198"></a>

## FZoneGraphTagMaskDetails::OnToggleBit

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.h, строка 31 · prototype

```
void FZoneGraphTagMaskDetails::OnToggleBit(uint32 BitMask)
```

[Разбор связанной реализации](symbols-0798.md#sym-797188)

<a id="sym-797199"></a>

## FZoneGraphTagMaskDetails::OnSetMask

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.h, строка 32 · prototype

```
void FZoneGraphTagMaskDetails::OnSetMask(FZoneGraphTagMask Mask)
```

[Разбор связанной реализации](symbols-0798.md#sym-797189)

<a id="sym-797200"></a>

## FZoneGraphTagMaskDetails::OnIsBitSet

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTagMaskDetails.h, строка 33 · prototype

```
bool FZoneGraphTagMaskDetails::OnIsBitSet(uint32 BitMask) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797190)

<a id="sym-797201"></a>

## FZoneGraphTessellationSettingsDetails::MakeInstance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.cpp, строка 15 · function

```
TSharedRef<IPropertyTypeCustomization> FZoneGraphTessellationSettingsDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FZoneGraphTessellationSettingsDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает MakeShareable(new FZoneGraphTessellationSettingsDetails)
```

<a id="sym-797202"></a>

## FZoneGraphTessellationSettingsDetails::CustomizeHeader

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.cpp, строка 20 · function

```
void FZoneGraphTessellationSettingsDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 20–159

```
22 Записывает в StructProperty значение StructPropertyHandle
23 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities().Get()
25 Объявляет — TSharedPtr<class IPropertyHandle> LaneFilterProperty = StructProperty->GetChildHandle(TEXT("LaneFilter"));
26 Вызывает check(LaneFilterProperty.IsValid())
27 Записывает в AnyTagsProperty значение LaneFilterProperty->GetChildHandle(TEXT("AnyTags"))
28 Записывает в AllTagsProperty значение LaneFilterProperty->GetChildHandle(TEXT("AllTags"))
29 Записывает в NotTagsProperty значение LaneFilterProperty->GetChildHandle(TEXT("NotTags"))
30 Записывает в AnyTagsMaskProperty значение AnyTagsProperty->GetChildHandle(TEXT("Mask"))
31 Записывает в AllTagsMaskProperty значение AllTagsProperty->GetChildHandle(TEXT("Mask"))
32 Записывает в NotTagsMaskProperty значение NotTagsProperty->GetChildHandle(TEXT("Mask"))
33 Записывает в ToleranceProperty значение StructProperty->GetChildHandle(TEXT("TessellationTolerance"))
35 Операция — HeaderRow .WholeRowContent() [ SNew(SHorizontalBox) // Any Tags + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(LOCTEXT("ANY", "ANY")) .TextStyle(FZoneGraphEditorStyle::Get(), "ZoneGraph.Tag.Label") .Visibility(this, &FZoneGraphTessellationSettingsDetails::IsAnyTagsVisible) ] // Color + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(25) .VAlign(VAlign_Center) [ SNew(SColorBlock) .Color(this, &FZoneGraphTessellationSettingsDetails::GetAnyTagsColor) .Size(FVector2D(16.0f, 16.0f)) .Visibility(this, &FZoneGraphTessellationSettingsDetails::IsAnyTagsVisible) ] // Description + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(this, &FZoneGraphTessellationSettingsDetails::GetAnyTagsDescription) .Font(IDetailLayoutBuilder::GetDetailFont()) .Visibility(this, &FZoneGraphTessellationSettingsDetails::IsAnyTagsVisible) ] // All Tags + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(LOCTEXT("ALL", "ALL")) .TextStyle(FZoneGraphEditorStyle::Get(), "ZoneGraph.Tag.Label") .Visibility(this, &FZoneGraphTessellationSettingsDetails::IsAllTagsVisible) ] // Color + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(25) .VAlign(VAlign_Center) [ SNew(SColorBlock) .Color(this, &FZoneGraphTessellationSettingsDetails::GetAllTagsColor) .Size(FVector2D(16.0f, 16.0f)) .Visibility(this, &FZoneGraphTessellationSettingsDetails::IsAllTagsVisible) ] // Description + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(this, &FZoneGraphTessellationSettingsDetails::GetAllTagsDescription) .Font(IDetailLayoutBuilder::GetDetailFont()) .Visibility(this, &FZoneGraphTessellationSettingsDetails::IsAllTagsVisible) ] // Not Tags + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(12.0f, 2.0f, 6.0f, 2.0f)) [ SNew(STextBlock) .Text(LOCTEXT("NOT", "NOT")) .TextStyle(FZoneGraphEditorStyle::Get(), "ZoneGraph.Tag.Label") .Visibility(this, &FZoneGraphTessellationSettingsDetails::IsNotTagsVisible) ] // Color + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(25) .VAlign(VAlign_Center) [ SNew(SColorBlock) .Color(this, &FZoneGraphTessellationSettingsDetails::GetNotTagsColor) .Size(FVector2D(16.0f, 16.0f)) .Visibility(this, &FZoneGraphTessellationSettingsDetails::IsNotTagsVisible) ] // Description + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(this, &FZoneGraphTessellationSettingsDetails::GetNotTagsDescription) .Font(IDetailLayoutBuilder::GetDetailFont()) .Visibility(this, &FZoneGraphTessellationSettingsDetails::IsNotTagsVisible) ] // Tolerance + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(6.0f, 2.0f, 20.0f, 2.0f)) [ SNew(STextBlock) .Text(this, &FZoneGraphTessellationSettingsDetails::GetToleranceDescription) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .Padding(FMargin(12.0f, 0.0f)) .HAlign(HAlign_Right) [ StructPropertyHandle->CreateDefaultPropertyButtonWidgets() ] ]
```

<a id="sym-797203"></a>

## FZoneGraphTessellationSettingsDetails::CustomizeChildren

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.cpp, строка 161 · function

```
void FZoneGraphTessellationSettingsDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 161–175

```
163 Объявляет — uint32 ChildNum = 0;
164 Если (StructPropertyHandle->GetNumChildren(ChildNum) == FPropertyAccess::Success)
166   Цикл — for (uint32 ChildIndex = 0; ChildIndex < ChildNum; ++ChildIndex)
168     Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = StructPropertyHandle->GetChildHandle(ChildIndex);
169     Если (ChildProperty)
171       Вызывает StructBuilder.AddProperty(ChildProperty.ToSharedRef())
```

<a id="sym-797204"></a>

## FZoneGraphTessellationSettingsDetails::GetAnyTagsColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.cpp, строка 177 · function

```
FLinearColor FZoneGraphTessellationSettingsDetails::GetAnyTagsColor() const
```

Возвращает результат UE::ZoneGraph::PropertyUtils::GetMaskColor с аргументами AnyTagsProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает UE::ZoneGraph::PropertyUtils::GetMaskColor(AnyTagsProperty)
```

<a id="sym-797205"></a>

## FZoneGraphTessellationSettingsDetails::GetAnyTagsDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.cpp, строка 182 · function

```
FText FZoneGraphTessellationSettingsDetails::GetAnyTagsDescription() const
```

Возвращает результат UE::ZoneGraph::PropertyUtils::GetMaskDescription с аргументами AnyTagsProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает UE::ZoneGraph::PropertyUtils::GetMaskDescription(AnyTagsProperty)
```

<a id="sym-797206"></a>

## FZoneGraphTessellationSettingsDetails::IsAnyTagsVisible

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.cpp, строка 187 · function

```
EVisibility FZoneGraphTessellationSettingsDetails::IsAnyTagsVisible() const
```

AST · строки 187–192

```
189 Объявляет — uint32 Mask = 0;
190 Объявляет — FPropertyAccess::Result Result = AnyTagsMaskProperty->GetValue(Mask);
191 Возвращает Mask != 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-797207"></a>

## FZoneGraphTessellationSettingsDetails::GetAllTagsColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.cpp, строка 195 · function

```
FLinearColor FZoneGraphTessellationSettingsDetails::GetAllTagsColor() const
```

Возвращает результат UE::ZoneGraph::PropertyUtils::GetMaskColor с аргументами AllTagsProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает UE::ZoneGraph::PropertyUtils::GetMaskColor(AllTagsProperty)
```

<a id="sym-797208"></a>

## FZoneGraphTessellationSettingsDetails::GetAllTagsDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.cpp, строка 200 · function

```
FText FZoneGraphTessellationSettingsDetails::GetAllTagsDescription() const
```

Возвращает результат UE::ZoneGraph::PropertyUtils::GetMaskDescription с аргументами AllTagsProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает UE::ZoneGraph::PropertyUtils::GetMaskDescription(AllTagsProperty)
```

<a id="sym-797209"></a>

## FZoneGraphTessellationSettingsDetails::IsAllTagsVisible

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.cpp, строка 205 · function

```
EVisibility FZoneGraphTessellationSettingsDetails::IsAllTagsVisible() const
```

AST · строки 205–210

```
207 Объявляет — uint32 Mask = 0;
208 Объявляет — FPropertyAccess::Result Result = AllTagsMaskProperty->GetValue(Mask);
209 Возвращает Mask != 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-797210"></a>

## FZoneGraphTessellationSettingsDetails::GetNotTagsColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.cpp, строка 213 · function

```
FLinearColor FZoneGraphTessellationSettingsDetails::GetNotTagsColor() const
```

Возвращает результат UE::ZoneGraph::PropertyUtils::GetMaskColor с аргументами NotTagsProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает UE::ZoneGraph::PropertyUtils::GetMaskColor(NotTagsProperty)
```

<a id="sym-797211"></a>

## FZoneGraphTessellationSettingsDetails::GetNotTagsDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.cpp, строка 218 · function

```
FText FZoneGraphTessellationSettingsDetails::GetNotTagsDescription() const
```

Возвращает результат UE::ZoneGraph::PropertyUtils::GetMaskDescription с аргументами NotTagsProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает UE::ZoneGraph::PropertyUtils::GetMaskDescription(NotTagsProperty)
```

<a id="sym-797212"></a>

## FZoneGraphTessellationSettingsDetails::IsNotTagsVisible

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.cpp, строка 223 · function

```
EVisibility FZoneGraphTessellationSettingsDetails::IsNotTagsVisible() const
```

AST · строки 223–228

```
225 Объявляет — uint32 Mask = 0;
226 Объявляет — FPropertyAccess::Result Result = NotTagsMaskProperty->GetValue(Mask);
227 Возвращает Mask != 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-797213"></a>

## FZoneGraphTessellationSettingsDetails::GetToleranceDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.cpp, строка 230 · function

```
FText FZoneGraphTessellationSettingsDetails::GetToleranceDescription() const
```

AST · строки 230–235

```
232 Объявляет — float Tolerance = 0.0f;
233 Вызывает ToleranceProperty->GetValue(Tolerance)
234 Возвращает FText::AsNumber(Tolerance)
```

<a id="sym-797214"></a>

## FZoneGraphTessellationSettingsDetails::MakeInstance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FZoneGraphTessellationSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0798.md#sym-797201)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-797215"></a>

## FZoneGraphTessellationSettingsDetails::CustomizeHeader

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.h, строка 21 · prototype

```
void FZoneGraphTessellationSettingsDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0798.md#sym-797202)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-797216"></a>

## FZoneGraphTessellationSettingsDetails::CustomizeChildren

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.h, строка 22 · prototype

```
void FZoneGraphTessellationSettingsDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0798.md#sym-797203)

<a id="sym-797217"></a>

## FZoneGraphTessellationSettingsDetails::GetAnyTagsColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.h, строка 26 · prototype

```
FLinearColor FZoneGraphTessellationSettingsDetails::GetAnyTagsColor() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797204)

<a id="sym-797218"></a>

## FZoneGraphTessellationSettingsDetails::GetAnyTagsDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.h, строка 27 · prototype

```
FText FZoneGraphTessellationSettingsDetails::GetAnyTagsDescription() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797205)

<a id="sym-797219"></a>

## FZoneGraphTessellationSettingsDetails::IsAnyTagsVisible

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.h, строка 28 · prototype

```
EVisibility FZoneGraphTessellationSettingsDetails::IsAnyTagsVisible() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797206)

<a id="sym-797220"></a>

## FZoneGraphTessellationSettingsDetails::GetAllTagsColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.h, строка 30 · prototype

```
FLinearColor FZoneGraphTessellationSettingsDetails::GetAllTagsColor() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797207)

<a id="sym-797221"></a>

## FZoneGraphTessellationSettingsDetails::GetAllTagsDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.h, строка 31 · prototype

```
FText FZoneGraphTessellationSettingsDetails::GetAllTagsDescription() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797208)

<a id="sym-797222"></a>

## FZoneGraphTessellationSettingsDetails::IsAllTagsVisible

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.h, строка 32 · prototype

```
EVisibility FZoneGraphTessellationSettingsDetails::IsAllTagsVisible() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797209)

<a id="sym-797223"></a>

## FZoneGraphTessellationSettingsDetails::GetNotTagsColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.h, строка 34 · prototype

```
FLinearColor FZoneGraphTessellationSettingsDetails::GetNotTagsColor() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797210)

<a id="sym-797224"></a>

## FZoneGraphTessellationSettingsDetails::GetNotTagsDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.h, строка 35 · prototype

```
FText FZoneGraphTessellationSettingsDetails::GetNotTagsDescription() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797211)

<a id="sym-797225"></a>

## FZoneGraphTessellationSettingsDetails::IsNotTagsVisible

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.h, строка 36 · prototype

```
EVisibility FZoneGraphTessellationSettingsDetails::IsNotTagsVisible() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797212)

<a id="sym-797226"></a>

## FZoneGraphTessellationSettingsDetails::GetToleranceDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneGraphTessellationSettingsDetails.h, строка 38 · prototype

```
FText FZoneGraphTessellationSettingsDetails::GetToleranceDescription() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797213)

<a id="sym-797227"></a>

## FZoneLaneDescDetails::MakeInstance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneDescDetails.cpp, строка 22 · function

```
TSharedRef<IPropertyTypeCustomization> FZoneLaneDescDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FZoneLaneDescDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает MakeShareable(new FZoneLaneDescDetails)
```

<a id="sym-797228"></a>

## FZoneLaneDescDetails::CustomizeHeader

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneDescDetails.cpp, строка 27 · function

```
void FZoneLaneDescDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 27–77

```
29 Записывает в StructProperty значение StructPropertyHandle
30 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities().Get()
32 Записывает в WidthProperty значение StructProperty->GetChildHandle(TEXT("Width"))
33 Записывает в DirectionProperty значение StructProperty->GetChildHandle(TEXT("Direction"))
34 Записывает в TagsProperty значение StructProperty->GetChildHandle(TEXT("Tags"))
36 Операция — HeaderRow .WholeRowContent() [ SNew(SHorizontalBox) // Tags Color + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(25) .VAlign(VAlign_Center) [ SNew(SColorBlock) .Color(this, &FZoneLaneDescDetails::GetTagColor) .Size(FVector2D(16.0f, 16.0f)) ] // Tags Description + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(this, &FZoneLaneDescDetails::GetTagDescription) .Font(IDetailLayoutBuilder::GetDetailFont()) ] // Description + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(FMargin(12.0f, 2.0f, 6.0f, 2.0f)) [ SNew(STextBlock) .Text(this, &FZoneLaneDescDetails::GetDescription) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .Padding(FMargin(12.0f, 0.0f)) .HAlign(HAlign_Right) [ StructPropertyHandle->CreateDefaultPropertyButtonWidgets() ] ]
```

<a id="sym-797229"></a>

## FZoneLaneDescDetails::CustomizeChildren

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneDescDetails.cpp, строка 79 · function

```
void FZoneLaneDescDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 79–93

```
81 Объявляет — uint32 ChildNum = 0;
82 Если (StructPropertyHandle->GetNumChildren(ChildNum) == FPropertyAccess::Success)
84   Цикл — for (uint32 ChildIndex = 0; ChildIndex < ChildNum; ++ChildIndex)
86     Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = StructPropertyHandle->GetChildHandle(ChildIndex);
87     Если (ChildProperty)
89       Вызывает StructBuilder.AddProperty(ChildProperty.ToSharedRef())
```

<a id="sym-797230"></a>

## FZoneLaneDescDetails::GetTagColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneDescDetails.cpp, строка 95 · function

```
FLinearColor FZoneLaneDescDetails::GetTagColor() const
```

Возвращает результат UE::ZoneGraph::PropertyUtils::GetMaskColor с аргументами TagsProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает UE::ZoneGraph::PropertyUtils::GetMaskColor(TagsProperty)
```

<a id="sym-797231"></a>

## FZoneLaneDescDetails::GetTagDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneDescDetails.cpp, строка 100 · function

```
FText FZoneLaneDescDetails::GetTagDescription() const
```

Возвращает результат UE::ZoneGraph::PropertyUtils::GetMaskDescription с аргументами TagsProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает UE::ZoneGraph::PropertyUtils::GetMaskDescription(TagsProperty)
```

<a id="sym-797232"></a>

## FZoneLaneDescDetails::GetDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneDescDetails.cpp, строка 105 · function

```
FText FZoneLaneDescDetails::GetDescription() const
```

AST · строки 105–129

```
107 Объявляет — FText Desc;
108 Объявляет — FText Delimiter = FText::FromString(", ");
110 Объявляет — float Width = 0.0f;
111 Если (WidthProperty && WidthProperty->GetValue(Width) == FPropertyAccess::Success)
113   Объявляет — FText WidthDesc = FText::AsNumber(Width);
114   Записывает в Desc значение Desc.IsEmpty() ? WidthDesc : FText::Join(Delimiter, Desc, WidthDesc)
117 Объявляет — uint8 Direction = 0;
118 Если (DirectionProperty && DirectionProperty->GetValue(Direction) == FPropertyAccess::Success)
120   Объявляет — UEnum* Enum = StaticEnum<EZoneLaneDirection>();
121   Если (Enum)
123     Объявляет — FText DirectionDesc = Enum->GetDisplayNameTextByValue(Direction);
124     Записывает в Desc значение Desc.IsEmpty() ? DirectionDesc : FText::Join(Delimiter, Desc, DirectionDesc)
128 Возвращает Desc
```

<a id="sym-797233"></a>

## FZoneLaneDescDetails::MakeInstance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneDescDetails.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> FZoneLaneDescDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0798.md#sym-797227)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-797234"></a>

## FZoneLaneDescDetails::CustomizeHeader

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneDescDetails.h, строка 19 · prototype

```
void FZoneLaneDescDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0798.md#sym-797228)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-797235"></a>

## FZoneLaneDescDetails::CustomizeChildren

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneDescDetails.h, строка 20 · prototype

```
void FZoneLaneDescDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0798.md#sym-797229)

<a id="sym-797236"></a>

## FZoneLaneDescDetails::GetTagColor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneDescDetails.h, строка 24 · prototype

```
FLinearColor FZoneLaneDescDetails::GetTagColor() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797230)

<a id="sym-797237"></a>

## FZoneLaneDescDetails::GetTagDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneDescDetails.h, строка 25 · prototype

```
FText FZoneLaneDescDetails::GetTagDescription() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797231)

<a id="sym-797238"></a>

## FZoneLaneDescDetails::GetDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneDescDetails.h, строка 26 · prototype

```
FText FZoneLaneDescDetails::GetDescription() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797232)

<a id="sym-797239"></a>

## FZoneLaneProfileDetails::MakeInstance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileDetails.cpp, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FZoneLaneProfileDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FZoneLaneProfileDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает MakeShareable(new FZoneLaneProfileDetails)
```

<a id="sym-797240"></a>

## FZoneLaneProfileDetails::CustomizeHeader

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileDetails.cpp, строка 25 · function

```
void FZoneLaneProfileDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 25–54

```
27 Записывает в StructProperty значение StructPropertyHandle
28 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities().Get()
30 Записывает в NameProperty значение StructProperty->GetChildHandle(TEXT("Name"))
31 Записывает в LanesProperty значение StructProperty->GetChildHandle(TEXT("Lanes"))
33 Операция — HeaderRow .WholeRowContent() [ SNew(SHorizontalBox) // Description + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(this, &FZoneLaneProfileDetails::GetDescription) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] + SHorizontalBox::Slot() .Padding(FMargin(12.0f, 0.0f)) .HAlign(HAlign_Right) [ StructPropertyHandle->CreateDefaultPropertyButtonWidgets() ] ]
```

<a id="sym-797241"></a>

## FZoneLaneProfileDetails::CustomizeChildren

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileDetails.cpp, строка 56 · function

```
void FZoneLaneProfileDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 56–70

```
58 Объявляет — uint32 ChildNum = 0;
59 Если (StructPropertyHandle->GetNumChildren(ChildNum) == FPropertyAccess::Success)
61   Цикл — for (uint32 ChildIndex = 0; ChildIndex < ChildNum; ++ChildIndex)
63     Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = StructPropertyHandle->GetChildHandle(ChildIndex);
64     Если (ChildProperty)
66       Вызывает StructBuilder.AddProperty(ChildProperty.ToSharedRef())
```

<a id="sym-797242"></a>

## FZoneLaneProfileDetails::GetDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileDetails.cpp, строка 72 · function

```
FText FZoneLaneProfileDetails::GetDescription() const
```

AST · строки 72–80

```
74 Объявляет — FName Name;
75 Если (NameProperty && NameProperty->GetValue(Name) == FPropertyAccess::Success)
77   Возвращает FText::FromName(Name)
79 Возвращает FText::GetEmpty()
```

<a id="sym-797243"></a>

## FZoneLaneProfileDetails::MakeInstance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileDetails.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> FZoneLaneProfileDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0798.md#sym-797239)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-797244"></a>

## FZoneLaneProfileDetails::CustomizeHeader

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileDetails.h, строка 19 · prototype

```
void FZoneLaneProfileDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0798.md#sym-797240)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-797245"></a>

## FZoneLaneProfileDetails::CustomizeChildren

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileDetails.h, строка 20 · prototype

```
void FZoneLaneProfileDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0798.md#sym-797241)

<a id="sym-797246"></a>

## FZoneLaneProfileDetails::GetDescription

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileDetails.h, строка 24 · prototype

```
FText FZoneLaneProfileDetails::GetDescription() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797242)

<a id="sym-797247"></a>

## FZoneLaneProfileRefDetails::MakeInstance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileRefDetails.cpp, строка 22 · function

```
TSharedRef<IPropertyTypeCustomization> FZoneLaneProfileRefDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FZoneLaneProfileRefDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает MakeShareable(new FZoneLaneProfileRefDetails)
```

<a id="sym-797248"></a>

## FZoneLaneProfileRefDetails::CustomizeHeader

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileRefDetails.cpp, строка 27 · function

```
void FZoneLaneProfileRefDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 27–52

```
29 Записывает в StructProperty значение StructPropertyHandle
30 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities().Get()
32 Записывает в NameProperty значение StructProperty->GetChildHandle(TEXT("Name"))
33 Записывает в IDProperty значение StructProperty->GetChildHandle(TEXT("ID"))
35 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboButton) .OnGetMenuContent(this, &FZoneLaneProfileRefDetails::OnGetProfileContent) .ContentPadding(FMargin(6.0f, 2.0f)) .ButtonContent() [ SNew(STextBlock) .Text(this, &FZoneLaneProfileRefDetails::GetCurrentProfileDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-797249"></a>

## FZoneLaneProfileRefDetails::CustomizeChildren

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileRefDetails.cpp, строка 54 · function

```
void FZoneLaneProfileRefDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-797250"></a>

## FZoneLaneProfileRefDetails::OnProfileComboChange

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileRefDetails.cpp, строка 58 · function

```
void FZoneLaneProfileRefDetails::OnProfileComboChange(int32 Idx)
```

AST · строки 58–91

```
60 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
61 Если (Idx == -1)
64   Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer(ZoneGraphSettings->GetContainerName(), ZoneGraphSettings->GetCategoryName(), ZoneGraphSettings->GetSectionName())
65   Завершает вызов без значения
68 Объявляет — const TArray<FZoneLaneProfile>& LaneProfiles = ZoneGraphSettings->GetLaneProfiles();
70 Если (Idx >= 0 && Idx < LaneProfiles.Num())
72   Объявляет — const FZoneLaneProfile& LaneProfile = LaneProfiles[Idx];
74   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("SetPropertyValue", "Set {0}"), StructProperty->GetPropertyDisplayName()));
76   Если (NameProperty)
78     Вызывает NameProperty->SetValue(LaneProfile.Name, EPropertyValueSetFlags::NotTransactable)
81   Если (IDProperty)
83     Вызывает UE::ZoneGraph::PropertyUtils::SetValue<FGuid>(IDProperty, LaneProfile.ID, EPropertyValueSetFlags::NotTransactable)
86   Если (PropUtils)
88     Вызывает PropUtils->ForceRefresh()
```

<a id="sym-797251"></a>

## FZoneLaneProfileRefDetails::OnGetProfileContent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileRefDetails.cpp, строка 93 · function

```
TSharedRef<SWidget> FZoneLaneProfileRefDetails::OnGetProfileContent() const
```

AST · строки 93–110

```
95 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
96 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
98 Объявляет — FUIAction NewItemAction(FExecuteAction::CreateSP(const_cast<FZoneLaneProfileRefDetails*>(this), &FZoneLaneProfileRefDetails::OnProfileComboChange, -1));
99 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("CreateOrEditLaneProfile", "Create or Edit Lane Profile..."), TAttribute<FText>(), FSlateIcon(), NewItemAction)
100 Вызывает MenuBuilder.AddMenuSeparator()
102 Объявляет — const TArray<FZoneLaneProfile>& LaneProfiles = ZoneGraphSettings->GetLaneProfiles();
103 Цикл — for (int32 Index = 0; Index < LaneProfiles.Num(); Index++)
105   Объявляет — const FZoneLaneProfile& LaneProfile = LaneProfiles[Index];
106   Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(const_cast<FZoneLaneProfileRefDetails*>(this), &FZoneLaneProfileRefDetails::OnProfileComboChange, (int)Index));
107   Вызывает MenuBuilder.AddMenuEntry(FText::FromName(LaneProfile.Name), TAttribute<FText>(), FSlateIcon(), ItemAction)
109 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-797252"></a>

## FZoneLaneProfileRefDetails::GetCurrentProfileDesc

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileRefDetails.cpp, строка 112 · function

```
FText FZoneLaneProfileRefDetails::GetCurrentProfileDesc() const
```

AST · строки 112–144

```
114 Объявляет — TOptional<FGuid> ProfileIDOpt = UE::ZoneGraph::PropertyUtils::GetValue<FGuid>(IDProperty);
115 Если (ProfileIDOpt.IsSet())
117   Объявляет — const FGuid ProfileID = ProfileIDOpt.GetValue();
118   Если (ProfileID.IsValid())
120     Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
121     Объявляет — const FZoneLaneProfile* LaneProfile = ZoneGraphSettings->GetLaneProfileByID(ProfileID);
122     Если (LaneProfile)
124       Возвращает FText::FromName(LaneProfile->Name)
126     Иначе
128       Объявляет — FName OldProfileName;
129       Если (NameProperty && NameProperty->GetValue(OldProfileName) == FPropertyAccess::Success)
131         Объявляет — FFormatNamedArguments Args;
132         Вызывает Args.Add(TEXT("Identifier"), FText::FromName(OldProfileName))
133         Возвращает FText::Format(LOCTEXT("InvalidProfile", "Invalid Profile {Identifier}"), Args)
137   Иначе
139     Возвращает LOCTEXT("Invalid", "Invalid")
143 Возвращает FText()
```

<a id="sym-797253"></a>

## FZoneLaneProfileRefDetails::MakeInstance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileRefDetails.h, строка 17 · prototype

```
TSharedRef<IPropertyTypeCustomization> FZoneLaneProfileRefDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0798.md#sym-797247)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-797254"></a>

## FZoneLaneProfileRefDetails::CustomizeHeader

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileRefDetails.h, строка 20 · prototype

```
void FZoneLaneProfileRefDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0798.md#sym-797248)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-797255"></a>

## FZoneLaneProfileRefDetails::CustomizeChildren

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileRefDetails.h, строка 21 · prototype

```
void FZoneLaneProfileRefDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0798.md#sym-797249)

<a id="sym-797256"></a>

## FZoneLaneProfileRefDetails::OnProfileComboChange

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileRefDetails.h, строка 25 · prototype

```
void FZoneLaneProfileRefDetails::OnProfileComboChange(int32 Idx)
```

[Разбор связанной реализации](symbols-0798.md#sym-797250)

<a id="sym-797257"></a>

## FZoneLaneProfileRefDetails::OnGetProfileContent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileRefDetails.h, строка 26 · prototype

```
TSharedRef<SWidget> FZoneLaneProfileRefDetails::OnGetProfileContent() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797251)

<a id="sym-797258"></a>

## FZoneLaneProfileRefDetails::GetCurrentProfileDesc

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneLaneProfileRefDetails.h, строка 27 · prototype

```
FText FZoneLaneProfileRefDetails::GetCurrentProfileDesc() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797252)

<a id="sym-797259"></a>

## FZoneShapePointDetails::FZoneShapePointDetails

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 38 · prototype

```
FZoneShapePointDetails::FZoneShapePointDetails(UZoneShapeComponent & InOwningComponent)
```

[Разбор связанной реализации](symbols-0798.md#sym-797308)

<a id="sym-797260"></a>

## FZoneShapePointDetails::SetOnRebuildChildren

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 41 · prototype

```
void FZoneShapePointDetails::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

[Разбор связанной реализации](symbols-0798.md#sym-797309)

Комментарий исходника

```
~ Begin IDetailCustomNodeBuilder interface
```

<a id="sym-797261"></a>

## FZoneShapePointDetails::GenerateHeaderRowContent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 42 · prototype

```
void FZoneShapePointDetails::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-0798.md#sym-797310)

<a id="sym-797262"></a>

## FZoneShapePointDetails::GenerateChildContent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 43 · prototype

```
void FZoneShapePointDetails::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0798.md#sym-797311)

<a id="sym-797263"></a>

## FZoneShapePointDetails::Tick

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 44 · prototype

```
void FZoneShapePointDetails::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0798.md#sym-797312)

<a id="sym-797264"></a>

## FZoneShapePointDetails::RequiresTick

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 45 · function

```
bool FZoneShapePointDetails::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-797265"></a>

## FZoneShapePointDetails::InitiallyCollapsed

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 46 · function

```
bool FZoneShapePointDetails::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-797266"></a>

## FZoneShapePointDetails::GetName

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 47 · prototype

```
FName FZoneShapePointDetails::GetName() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797314)

<a id="sym-797267"></a>

## FZoneShapePointDetails::TSharedValue::TSharedValue

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 55 · function

```
FZoneShapePointDetails::TSharedValue::TSharedValue()
```

AST · строки 55–55

```
55 Инициализирует — : bInitialized(false)
55 Пустое тело функции.
```

<a id="sym-797268"></a>

## FZoneShapePointDetails::TSharedValue::Reset

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 57 · function

```
void FZoneShapePointDetails::TSharedValue::Reset()
```

Выполняет присваивание bInitialized из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в bInitialized значение false
```

<a id="sym-797269"></a>

## FZoneShapePointDetails::TSharedValue::Add

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 62 · function

```
void FZoneShapePointDetails::TSharedValue::Add(T InValue)
```

AST · строки 62–73

```
64 Если (!bInitialized)
66   Записывает в Value значение InValue
67   Записывает в bInitialized значение true
69 Иначе
71   Если (Value.IsSet() && InValue != Value.GetValue())
71     Вызывает Value.Reset()
```

<a id="sym-797270"></a>

## FZoneShapePointDetails::FSharedVectorValue::FSharedVectorValue

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 81 · function

```
FZoneShapePointDetails::FSharedVectorValue::FSharedVectorValue()
```

AST · строки 81–81

```
81 Инициализирует — : bInitialized(false)
81 Пустое тело функции.
```

<a id="sym-797271"></a>

## FZoneShapePointDetails::FSharedVectorValue::Reset

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 83 · function

```
void FZoneShapePointDetails::FSharedVectorValue::Reset()
```

Выполняет присваивание bInitialized из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в bInitialized значение false
```

<a id="sym-797272"></a>

## FZoneShapePointDetails::FSharedVectorValue::IsValid

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 88 · function

```
bool FZoneShapePointDetails::FSharedVectorValue::IsValid() const
```

AST · строки 88–88

```
88 Возвращает bInitialized
```

<a id="sym-797273"></a>

## FZoneShapePointDetails::FSharedVectorValue::Add

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 90 · function

```
void FZoneShapePointDetails::FSharedVectorValue::Add(const FVector & V)
```

AST · строки 90–105

```
92 Если (!bInitialized)
94   Записывает в X значение V.X
95   Записывает в Y значение V.Y
96   Записывает в Z значение V.Z
97   Записывает в bInitialized значение true
99 Иначе
101   Если (X.IsSet() && V.X != X.GetValue())
101     Вызывает X.Reset()
102   Если (Y.IsSet() && V.Y != Y.GetValue())
102     Вызывает Y.Reset()
103   Если (Z.IsSet() && V.Z != Z.GetValue())
103     Вызывает Z.Reset()
```

<a id="sym-797274"></a>

## FZoneShapePointDetails::IsVisible

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 113 · function

```
EVisibility FZoneShapePointDetails::IsVisible() const
```

AST · строки 113–113

```
113 Возвращает (SelectedPoints.Num() > 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-797275"></a>

## FZoneShapePointDetails::IsLaneProfileVisible

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 114 · prototype

```
EVisibility FZoneShapePointDetails::IsLaneProfileVisible() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797315)

<a id="sym-797276"></a>

## FZoneShapePointDetails::IsInnerTurnRadiusVisible

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 115 · prototype

```
EVisibility FZoneShapePointDetails::IsInnerTurnRadiusVisible() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797321)

<a id="sym-797277"></a>

## FZoneShapePointDetails::IsHidden

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 116 · function

```
EVisibility FZoneShapePointDetails::IsHidden() const
```

AST · строки 116–116

```
116 Возвращает (SelectedPoints.Num() == 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-797278"></a>

## FZoneShapePointDetails::IsOnePointSelected

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 117 · function

```
bool FZoneShapePointDetails::IsOnePointSelected() const
```

AST · строки 117–117

```
117 Возвращает SelectedPoints.Num() == 1
```

<a id="sym-797279"></a>

## FZoneShapePointDetails::GetPositionX

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 118 · function

```
TOptional<float> FZoneShapePointDetails::GetPositionX() const
```

AST · строки 118–118

```
118 Возвращает Position.X
```

<a id="sym-797280"></a>

## FZoneShapePointDetails::GetPositionY

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 119 · function

```
TOptional<float> FZoneShapePointDetails::GetPositionY() const
```

AST · строки 119–119

```
119 Возвращает Position.Y
```

<a id="sym-797281"></a>

## FZoneShapePointDetails::GetPositionZ

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 120 · function

```
TOptional<float> FZoneShapePointDetails::GetPositionZ() const
```

AST · строки 120–120

```
120 Возвращает Position.Z
```

<a id="sym-797282"></a>

## FZoneShapePointDetails::GetInControlPointX

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 121 · function

```
TOptional<float> FZoneShapePointDetails::GetInControlPointX() const
```

AST · строки 121–121

```
121 Возвращает InControlPoint.X
```

<a id="sym-797283"></a>

## FZoneShapePointDetails::GetInControlPointY

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 122 · function

```
TOptional<float> FZoneShapePointDetails::GetInControlPointY() const
```

AST · строки 122–122

```
122 Возвращает InControlPoint.Y
```

<a id="sym-797284"></a>

## FZoneShapePointDetails::GetInControlPointZ

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 123 · function

```
TOptional<float> FZoneShapePointDetails::GetInControlPointZ() const
```

AST · строки 123–123

```
123 Возвращает InControlPoint.Z
```

<a id="sym-797285"></a>

## FZoneShapePointDetails::GetOutControlPointX

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 124 · function

```
TOptional<float> FZoneShapePointDetails::GetOutControlPointX() const
```

AST · строки 124–124

```
124 Возвращает OutControlPoint.X
```

<a id="sym-797286"></a>

## FZoneShapePointDetails::GetOutControlPointY

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 125 · function

```
TOptional<float> FZoneShapePointDetails::GetOutControlPointY() const
```

AST · строки 125–125

```
125 Возвращает OutControlPoint.Y
```

<a id="sym-797287"></a>

## FZoneShapePointDetails::GetOutControlPointZ

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 126 · function

```
TOptional<float> FZoneShapePointDetails::GetOutControlPointZ() const
```

AST · строки 126–126

```
126 Возвращает OutControlPoint.Z
```

<a id="sym-797288"></a>

## FZoneShapePointDetails::GetRotationRoll

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 127 · function

```
TOptional<float> FZoneShapePointDetails::GetRotationRoll() const
```

AST · строки 127–127

```
127 Возвращает RotationRoll.Value
```

<a id="sym-797289"></a>

## FZoneShapePointDetails::OnSetPosition

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 128 · prototype

```
void FZoneShapePointDetails::OnSetPosition(float NewValue,ETextCommit::Type CommitInfo,int32 Axis)
```

[Разбор связанной реализации](symbols-0798.md#sym-797316)

<a id="sym-797290"></a>

## FZoneShapePointDetails::OnSetInControlPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 129 · prototype

```
void FZoneShapePointDetails::OnSetInControlPoint(float NewValue,ETextCommit::Type CommitInfo,int32 Axis)
```

[Разбор связанной реализации](symbols-0798.md#sym-797317)

<a id="sym-797291"></a>

## FZoneShapePointDetails::OnSetOutControlPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 130 · prototype

```
void FZoneShapePointDetails::OnSetOutControlPoint(float NewValue,ETextCommit::Type CommitInfo,int32 Axis)
```

[Разбор связанной реализации](symbols-0798.md#sym-797318)

<a id="sym-797292"></a>

## FZoneShapePointDetails::OnSetRotationRoll

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 131 · prototype

```
void FZoneShapePointDetails::OnSetRotationRoll(float NewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0798.md#sym-797319)

<a id="sym-797293"></a>

## FZoneShapePointDetails::GetPointType

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 132 · prototype

```
FText FZoneShapePointDetails::GetPointType() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797322)

<a id="sym-797294"></a>

## FZoneShapePointDetails::OnPointTypeChange

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 133 · prototype

```
void FZoneShapePointDetails::OnPointTypeChange(FZoneShapePointType NewType)
```

[Разбор связанной реализации](symbols-0798.md#sym-797323)

<a id="sym-797295"></a>

## FZoneShapePointDetails::OnGetPointTypeContent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 134 · prototype

```
TSharedRef<SWidget> FZoneShapePointDetails::OnGetPointTypeContent() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797324)

<a id="sym-797296"></a>

## FZoneShapePointDetails::OnLaneProfileComboChange

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 135 · prototype

```
void FZoneShapePointDetails::OnLaneProfileComboChange(int32 Idx)
```

[Разбор связанной реализации](symbols-0798.md#sym-797325)

<a id="sym-797297"></a>

## FZoneShapePointDetails::OnGetLaneProfileContent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 136 · prototype

```
TSharedRef<SWidget> FZoneShapePointDetails::OnGetLaneProfileContent() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797326)

<a id="sym-797298"></a>

## FZoneShapePointDetails::GetLaneProfile

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 137 · prototype

```
FText FZoneShapePointDetails::GetLaneProfile() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797327)

<a id="sym-797299"></a>

## FZoneShapePointDetails::GetReverseLaneProfile

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 138 · prototype

```
ECheckBoxState FZoneShapePointDetails::GetReverseLaneProfile() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797328)

<a id="sym-797300"></a>

## FZoneShapePointDetails::SetReverseLaneProfile

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 139 · prototype

```
void FZoneShapePointDetails::SetReverseLaneProfile(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0798.md#sym-797329)

<a id="sym-797301"></a>

## FZoneShapePointDetails::GetInnerTurnRadius

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 140 · function

```
TOptional<float> FZoneShapePointDetails::GetInnerTurnRadius() const
```

AST · строки 140–140

```
140 Возвращает InnerTurnRadius.Value
```

<a id="sym-797302"></a>

## FZoneShapePointDetails::OnSetInnerTurnRadius

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 141 · prototype

```
void FZoneShapePointDetails::OnSetInnerTurnRadius(float NewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0798.md#sym-797320)

<a id="sym-797303"></a>

## FZoneShapePointDetails::OnLaneConnectionRestrictionsComboChange

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 143 · prototype

```
void FZoneShapePointDetails::OnLaneConnectionRestrictionsComboChange(const EZoneShapeLaneConnectionRestrictions Value)
```

[Разбор связанной реализации](symbols-0798.md#sym-797330)

<a id="sym-797304"></a>

## FZoneShapePointDetails::OnGetLaneConnectionRestrictionsContent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 144 · prototype

```
TSharedRef<SWidget> FZoneShapePointDetails::OnGetLaneConnectionRestrictionsContent() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797331)

<a id="sym-797305"></a>

## FZoneShapePointDetails::GetLaneConnectionRestrictions

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 145 · prototype

```
FText FZoneShapePointDetails::GetLaneConnectionRestrictions() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797333)

<a id="sym-797306"></a>

## FZoneShapePointDetails::OnIsLaneConnectionRestrictionsSet

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 146 · prototype

```
bool FZoneShapePointDetails::OnIsLaneConnectionRestrictionsSet(const EZoneShapeLaneConnectionRestrictions Value) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797332)

<a id="sym-797307"></a>

## FZoneShapePointDetails::UpdateValues

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 148 · prototype

```
void FZoneShapePointDetails::UpdateValues()
```

[Разбор связанной реализации](symbols-0798.md#sym-797313)

<a id="sym-797308"></a>

## FZoneShapePointDetails::FZoneShapePointDetails

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 170 · function

```
FZoneShapePointDetails::FZoneShapePointDetails(UZoneShapeComponent & InOwningComponent)
```

AST · строки 170–182

```
171 Инициализирует — : ShapeComp(nullptr) , LanePointCount(0)
174 Объявляет — TSharedPtr<FComponentVisualizer> Visualizer = GUnrealEd->FindComponentVisualizer(InOwningComponent.GetClass());
175 Записывает в ShapeCompVisualizer значение StaticCastSharedPtr<FZoneShapeComponentVisualizer>(Visualizer)
176 Вызывает check(ShapeCompVisualizer.IsValid())
178 Записывает в ShapePointsProperty значение FindFProperty<FProperty>(UZoneShapeComponent::StaticClass(), TEXT("Points"))
179 Записывает в ShapePerPointLaneProfilesProperty значение FindFProperty<FProperty>(UZoneShapeComponent::StaticClass(), TEXT("PerPointLaneProfiles"))
181 Записывает в ShapeComp значение &InOwningComponent
```

<a id="sym-797309"></a>

## FZoneShapePointDetails::SetOnRebuildChildren

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 184 · function

```
void FZoneShapePointDetails::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRegenerateChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–187

```
186 Записывает в OnRegenerateChildren значение InOnRegenerateChildren
```

<a id="sym-797310"></a>

## FZoneShapePointDetails::GenerateHeaderRowContent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 189 · function

```
void FZoneShapePointDetails::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 189–191

```
190 Пустое тело функции.
```

<a id="sym-797311"></a>

## FZoneShapePointDetails::GenerateChildContent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 193 · function

```
void FZoneShapePointDetails::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 193–426

```
196 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("NoneSelected", "None selected")) .Visibility(TAttribute<EVisibility>(this, &FZoneShapePointDetails::IsHidden)) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoPointsSelected", "No points are selected.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
210 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("Position", "Position")) .Visibility(TAttribute<EVisibility>(this, &FZoneShapePointDetails::IsVisible)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Position", "Position")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SVectorInputBox) .X(this, &FZoneShapePointDetails::GetPositionX) .Y(this, &FZoneShapePointDetails::GetPositionY) .Z(this, &FZoneShapePointDetails::GetPositionZ) .AllowSpin(false) .OnXCommitted(this, &FZoneShapePointDetails::OnSetPosition, 0) .OnYCommitted(this, &FZoneShapePointDetails::OnSetPosition, 1) .OnZCommitted(this, &FZoneShapePointDetails::OnSetPosition, 2) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
236 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("InControlPoint", "In Control Point")) .Visibility(TAttribute<EVisibility>(this, &FZoneShapePointDetails::IsVisible)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("InControlPoint", "In Control Point")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SVectorInputBox) .X(this, &FZoneShapePointDetails::GetInControlPointX) .Y(this, &FZoneShapePointDetails::GetInControlPointY) .Z(this, &FZoneShapePointDetails::GetInControlPointZ) .AllowSpin(false) .OnXCommitted(this, &FZoneShapePointDetails::OnSetInControlPoint, 0) .OnYCommitted(this, &FZoneShapePointDetails::OnSetInControlPoint, 1) .OnZCommitted(this, &FZoneShapePointDetails::OnSetInControlPoint, 2) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
262 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("OutControlPoint", "Out Control Point")) .Visibility(TAttribute<EVisibility>(this, &FZoneShapePointDetails::IsVisible)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("OutControlPoint", "Out Control Point")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SVectorInputBox) .X(this, &FZoneShapePointDetails::GetOutControlPointX) .Y(this, &FZoneShapePointDetails::GetOutControlPointY) .Z(this, &FZoneShapePointDetails::GetOutControlPointZ) .AllowSpin(false) .OnXCommitted(this, &FZoneShapePointDetails::OnSetOutControlPoint, 0) .OnYCommitted(this, &FZoneShapePointDetails::OnSetOutControlPoint, 1) .OnZCommitted(this, &FZoneShapePointDetails::OnSetOutControlPoint, 2) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
288 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("RotationRoll", "Roll")) .Visibility(TAttribute<EVisibility>(this, &FZoneShapePointDetails::IsVisible)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("RotationRoll", "Roll")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SNumericEntryBox<float>) .Value(this, &FZoneShapePointDetails::GetRotationRoll) .OnValueCommitted(this, &FZoneShapePointDetails::OnSetRotationRoll) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
309 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("InnerTurnRadius", "Inner Turn Radius")) .Visibility(TAttribute<EVisibility>(this, &FZoneShapePointDetails::IsInnerTurnRadiusVisible)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("InnerTurnRadius", "Inner Turn Radius")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(375.0f) .MaxDesiredWidth(375.0f) [ SNew(SNumericEntryBox<float>) .Value(this, &FZoneShapePointDetails::GetInnerTurnRadius) .OnValueCommitted(this, &FZoneShapePointDetails::OnSetInnerTurnRadius) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
330 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("Type", "Type")) .Visibility(TAttribute<EVisibility>(this, &FZoneShapePointDetails::IsVisible)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Type", "Type")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(125.0f) [ SNew(SComboButton) .OnGetMenuContent(this, &FZoneShapePointDetails::OnGetPointTypeContent) .ContentPadding(FMargin(6.0f, 2.0f)) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FZoneShapePointDetails::GetPointType) ] ]
356 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("LaneProfile", "Lane Profile")) .Visibility(TAttribute<EVisibility>(this, &FZoneShapePointDetails::IsLaneProfileVisible)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("LaneProfile", "Lane Profile")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(250.0f) [ SNew(SComboButton) .OnGetMenuContent(this, &FZoneShapePointDetails::OnGetLaneProfileContent) .ContentPadding(FMargin(6.0f, 2.0f)) .ButtonContent() [ SNew(STextBlock) .Text(this, &FZoneShapePointDetails::GetLaneProfile) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
382 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("ReverseLaneProfile", "Reverse Lane Profile")) .Visibility(TAttribute<EVisibility>(this, &FZoneShapePointDetails::IsLaneProfileVisible)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ReverseLaneProfile", "Reverse Lane Profile")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(250.0f) [ SNew(SCheckBox) .IsChecked(this, &FZoneShapePointDetails::GetReverseLaneProfile) .OnCheckStateChanged(this, &FZoneShapePointDetails::SetReverseLaneProfile) ]
402 Операция — ChildrenBuilder.AddCustomRow(LOCTEXT("LaneConnectionRestrictions", "Connection Restrictions")) .Visibility(TAttribute<EVisibility>(this, &FZoneShapePointDetails::IsLaneProfileVisible)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("LaneConnectionRestrictions", "Connection Restrictions")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(250.0f) [ SNew(SComboButton) .OnGetMenuContent(this, &FZoneShapePointDetails::OnGetLaneConnectionRestrictionsContent) .ContentPadding(FMargin(6.0f, 2.0f)) .ButtonContent() [ SNew(STextBlock) .Text(this, &FZoneShapePointDetails::GetLaneConnectionRestrictions) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-797312"></a>

## FZoneShapePointDetails::Tick

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 428 · function

```
void FZoneShapePointDetails::Tick(float DeltaTime)
```

Передаёт управление UpdateValues без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 428–431

```
430 Вызывает UpdateValues()
```

<a id="sym-797313"></a>

## FZoneShapePointDetails::UpdateValues

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 433 · function

```
void FZoneShapePointDetails::UpdateValues()
```

AST · строки 433–491

```
435 Вызывает check(ShapeCompVisualizer.IsValid())
437 Объявляет — bool bNeedsRebuild = false;
441 Объявляет — const TSet<int32>& NewSelectedPoints = ShapeCompVisualizer->GetSelectedPoints();
442 Если (NewSelectedPoints.Num() != SelectedPoints.Num())
444   Записывает в bNeedsRebuild значение true
446 Записывает в SelectedPoints значение NewSelectedPoints
450 Вызывает Position.Reset()
451 Вызывает InControlPoint.Reset()
452 Вызывает OutControlPoint.Reset()
453 Вызывает RotationRoll.Reset()
454 Вызывает InnerTurnRadius.Reset()
455 Вызывает PointType.Reset()
456 Вызывает LaneProfile.Reset()
457 Вызывает ReverseLaneProfile.Reset()
458 Вызывает LaneConnectionRestrictions.Reset()
460 Если (ShapeComp)
462   Объявляет — TConstArrayView<FZoneShapePoint> ShapePoints = ShapeComp->GetPoints();
464   Записывает в LanePointCount значение 0
465   Перебор — for (int32 Index : SelectedPoints)
467     Если (Index >= 0 && Index < ShapePoints.Num())
469       Объявляет — const FZoneShapePoint& Point = ShapePoints[Index];
470       Вызывает Position.Add(Point.Position)
471       Вызывает InControlPoint.Add(Point.GetInControlPoint())
472       Вызывает OutControlPoint.Add(Point.GetOutControlPoint())
473       Вызывает RotationRoll.Add(Point.Rotation.Roll)
474       Вызывает InnerTurnRadius.Add(Point.InnerTurnRadius)
475       Вызывает PointType.Add(Point.Type)
476       Вызывает LaneProfile.Add(Point.LaneProfile)
477       Если (Point.Type == FZoneShapePointType::LaneProfile)
479         Операция — LanePointCount++
481       Вызывает ReverseLaneProfile.Add(Point.bReverseLaneProfile)
482       Вызывает LaneConnectionRestrictions.Add(int32(Point.LaneConnectionRestrictions))
487 Если (bNeedsRebuild)
489   Вызывает OnRegenerateChildren.ExecuteIfBound()
```

<a id="sym-797314"></a>

## FZoneShapePointDetails::GetName

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 493 · function

```
FName FZoneShapePointDetails::GetName() const
```

AST · строки 493–497

```
495 Объявляет — static const FName Name("ZoneShapePointDetails");
496 Возвращает Name
```

<a id="sym-797315"></a>

## FZoneShapePointDetails::IsLaneProfileVisible

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 499 · function

```
EVisibility FZoneShapePointDetails::IsLaneProfileVisible() const
```

AST · строки 499–512

```
501 Если (!ShapeComp || ShapeComp->GetShapeType() != FZoneShapeType::Polygon)
503   Возвращает EVisibility::Collapsed
506 Если (SelectedPoints.Num() > 0 && LanePointCount > 0)
508   Возвращает EVisibility::Visible
511 Возвращает EVisibility::Collapsed
```

<a id="sym-797316"></a>

## FZoneShapePointDetails::OnSetPosition

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 514 · function

```
void FZoneShapePointDetails::OnSetPosition(float NewValue,ETextCommit::Type CommitInfo,int32 Axis)
```

AST · строки 514–537

```
516 Если (!ShapeComp)
518   Завершает вызов без значения
521 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetZoneShapePointPosition", "Set Zone Shape point position"));
522 Вызывает ShapeComp->Modify()
524 Объявляет — TArray<FZoneShapePoint>& ShapePoints = ShapeComp->GetMutablePoints();
526 Перебор — for (int32 Index : SelectedPoints)
528   Объявляет — FZoneShapePoint& Point = ShapePoints[Index];
529   Объявляет — const float Delta = NewValue - Point.Position[Axis];
530   Записывает в Point.Position[Axis] значение NewValue
533 Вызывает ShapeComp->UpdateShape()
534 Вызывает FComponentVisualizer::NotifyPropertyModified(ShapeComp, ShapePointsProperty)
535 Вызывает UpdateValues()
536 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-797317"></a>

## FZoneShapePointDetails::OnSetInControlPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 539 · function

```
void FZoneShapePointDetails::OnSetInControlPoint(float NewValue,ETextCommit::Type CommitInfo,int32 Axis)
```

AST · строки 539–566

```
541 Если (!ShapeComp)
543   Завершает вызов без значения
546 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetControlPoint", "Set Zone Shape control point position"));
547 Вызывает ShapeComp->Modify()
549 Объявляет — TArray<FZoneShapePoint>& ShapePoints = ShapeComp->GetMutablePoints();
551 Перебор — for (int32 Index : SelectedPoints)
553   Объявляет — FZoneShapePoint& Point = ShapePoints[Index];
554   Если (Point.Type == FZoneShapePointType::Bezier || Point.Type == FZoneShapePointType::LaneProfile)
556     Объявляет — FVector ControlPoint = Point.GetInControlPoint();
557     Записывает в ControlPoint[Axis] значение NewValue
558     Вызывает Point.SetInControlPoint(ControlPoint)
562 Вызывает ShapeComp->UpdateShape()
563 Вызывает FComponentVisualizer::NotifyPropertyModified(ShapeComp, ShapePointsProperty)
564 Вызывает UpdateValues()
565 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-797318"></a>

## FZoneShapePointDetails::OnSetOutControlPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 568 · function

```
void FZoneShapePointDetails::OnSetOutControlPoint(float NewValue,ETextCommit::Type CommitInfo,int32 Axis)
```

AST · строки 568–595

```
570 Если (!ShapeComp)
572   Завершает вызов без значения
575 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetControlPoint", "Set Zone Shape control point position"));
576 Вызывает ShapeComp->Modify()
578 Объявляет — TArray<FZoneShapePoint>& ShapePoints = ShapeComp->GetMutablePoints();
580 Перебор — for (int32 Index : SelectedPoints)
582   Объявляет — FZoneShapePoint& Point = ShapePoints[Index];
583   Если (Point.Type == FZoneShapePointType::Bezier || Point.Type == FZoneShapePointType::LaneProfile)
585     Объявляет — FVector ControlPoint = Point.GetInControlPoint();
586     Записывает в ControlPoint[Axis] значение NewValue
587     Вызывает Point.SetOutControlPoint(ControlPoint)
591 Вызывает ShapeComp->UpdateShape()
592 Вызывает FComponentVisualizer::NotifyPropertyModified(ShapeComp, ShapePointsProperty)
593 Вызывает UpdateValues()
594 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-797319"></a>

## FZoneShapePointDetails::OnSetRotationRoll

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 597 · function

```
void FZoneShapePointDetails::OnSetRotationRoll(float NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 597–619

```
599 Если (!ShapeComp)
601   Завершает вызов без значения
604 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetRotationRoll", "Set Zone Shape rotation roll"));
605 Вызывает ShapeComp->Modify()
607 Объявляет — TArray<FZoneShapePoint>& ShapePoints = ShapeComp->GetMutablePoints();
609 Перебор — for (int32 Index : SelectedPoints)
611   Объявляет — FZoneShapePoint& Point = ShapePoints[Index];
612   Записывает в Point.Rotation.Roll значение NewValue
615 Вызывает ShapeComp->UpdateShape()
616 Вызывает FComponentVisualizer::NotifyPropertyModified(ShapeComp, ShapePointsProperty)
617 Вызывает UpdateValues()
618 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-797320"></a>

## FZoneShapePointDetails::OnSetInnerTurnRadius

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 621 · function

```
void FZoneShapePointDetails::OnSetInnerTurnRadius(float NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 621–643

```
623 Если (!ShapeComp)
625   Завершает вызов без значения
628 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetInnerTurnRadius", "Set Zone Shape inner turn radius"));
629 Вызывает ShapeComp->Modify()
631 Объявляет — TArray<FZoneShapePoint>& ShapePoints = ShapeComp->GetMutablePoints();
633 Перебор — for (int32 Index : SelectedPoints)
635   Объявляет — FZoneShapePoint& Point = ShapePoints[Index];
636   Записывает в Point.InnerTurnRadius значение NewValue
639 Вызывает ShapeComp->UpdateShape()
640 Вызывает FComponentVisualizer::NotifyPropertyModified(ShapeComp, ShapePointsProperty)
641 Вызывает UpdateValues()
642 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-797321"></a>

## FZoneShapePointDetails::IsInnerTurnRadiusVisible

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 645 · function

```
EVisibility FZoneShapePointDetails::IsInnerTurnRadiusVisible() const
```

AST · строки 645–657

```
647 Если (ShapeComp && SelectedPoints.Num() > 0 && ShapeComp->GetShapeType() == FZoneShapeType::Polygon && ShapeComp->GetPolygonRoutingType() == EZoneShapePolygonRoutingType::Arcs && PointType.Value.Get(FZoneShapePointType::Sharp) == FZoneShapePointType::LaneProfile)
653   Возвращает EVisibility::Visible
656 Возвращает EVisibility::Collapsed
```

<a id="sym-797322"></a>

## FZoneShapePointDetails::GetPointType

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 659 · function

```
FText FZoneShapePointDetails::GetPointType() const
```

AST · строки 659–669

```
661 Если (PointType.Value.IsSet())
663   Объявляет — UEnum* ShapePointTypeEnum = StaticEnum<FZoneShapePointType>();
664   Объявляет — FZoneShapePointType Type = PointType.Value.Get(FZoneShapePointType::Sharp);
665   Возвращает ShapePointTypeEnum->GetDisplayNameTextByValue((int64)Type)
668 Возвращает LOCTEXT("MultipleTypes", "Multiple Types")
```

<a id="sym-797323"></a>

## FZoneShapePointDetails::OnPointTypeChange

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 672 · function

```
void FZoneShapePointDetails::OnPointTypeChange(FZoneShapePointType NewType)
```

AST · строки 672–720

```
674 Если (!ShapeComp)
676   Завершает вызов без значения
679 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetPointType", "Set Zone Shape point type"));
680 Вызывает ShapeComp->Modify()
682 Объявляет — TArray<FZoneShapePoint>& ShapePoints = ShapeComp->GetMutablePoints();
684 Перебор — for (int32 Index : SelectedPoints)
686   Объявляет — FZoneShapePoint& Point = ShapePoints[Index];
687   Если (Point.Type != NewType)
689     Объявляет — FZoneShapePointType OldType = Point.Type;
690     Записывает в Point.Type значение NewType
691     Если (Point.Type == FZoneShapePointType::Sharp)
693       Записывает в Point.TangentLength значение 0.0f
695     Иначе
695       Если (OldType == FZoneShapePointType::Sharp)
697         Если (Point.Type == FZoneShapePointType::Bezier || Point.Type == FZoneShapePointType::LaneProfile)
700           Вызывает ShapeComp->UpdatePointRotationAndTangent(Index)
703       Иначе
703         Если (OldType == FZoneShapePointType::LaneProfile && Point.Type != FZoneShapePointType::LaneProfile)
706           Обновляет Point.Rotation.Yaw операцией -= с 90.0f
708         Иначе
708           Если (OldType != FZoneShapePointType::LaneProfile && Point.Type == FZoneShapePointType::LaneProfile)
711             Обновляет Point.Rotation.Yaw операцией += с 90.0f
716 Вызывает ShapeComp->UpdateShape()
717 Вызывает FComponentVisualizer::NotifyPropertyModified(ShapeComp, ShapePointsProperty)
718 Вызывает UpdateValues()
719 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-797324"></a>

## FZoneShapePointDetails::OnGetPointTypeContent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 722 · function

```
TSharedRef<SWidget> FZoneShapePointDetails::OnGetPointTypeContent() const
```

AST · строки 722–743

```
724 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
726 Объявляет — UEnum* ShapePointTypeEnum = StaticEnum<FZoneShapePointType>();
727 Вызывает check(ShapePointTypeEnum)
728 Цикл — for (int32 EnumIndex = 0; EnumIndex < ShapePointTypeEnum->NumEnums() - 1; EnumIndex++)
730   Объявляет — FZoneShapePointType Value = (FZoneShapePointType)ShapePointTypeEnum->GetValueByIndex(EnumIndex);
731   Если (ShapeComp && ShapeComp->GetShapeType() != FZoneShapeType::Polygon && Value == FZoneShapePointType::LaneProfile)
734     Переходит к следующей итерации — continue;
737   Объявляет — FUIAction SetTypeAction(FExecuteAction::CreateSP(const_cast<FZoneShapePointDetails*>(this), &FZoneShapePointDetails::OnPointTypeChange, Value));
738   Вызывает MenuBuilder.AddMenuEntry(ShapePointTypeEnum->GetDisplayNameTextByIndex(EnumIndex), TAttribute<FText>(), FSlateIcon(), SetTypeAction)
739   Вызывает MenuBuilder.AddMenuSeparator()
742 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-797325"></a>

## FZoneShapePointDetails::OnLaneProfileComboChange

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 745 · function

```
void FZoneShapePointDetails::OnLaneProfileComboChange(int32 Idx)
```

AST · строки 745–799

```
747 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
748 Если (Idx == -1)
751   Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer(ZoneGraphSettings->GetContainerName(), ZoneGraphSettings->GetCategoryName(), ZoneGraphSettings->GetSectionName())
752   Завершает вызов без значения
755 Если (!ShapeComp)
757   Завершает вызов без значения
760 Объявляет — const TArray<FZoneLaneProfile>& LaneProfiles = ZoneGraphSettings->GetLaneProfiles();
762 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetLaneProfile", "Set Zone Shape lane profile"));
763 Вызывает ShapeComp->Modify()
765 Объявляет — TArray<FZoneShapePoint>& ShapePoints = ShapeComp->GetMutablePoints();
767 Если (Idx == -2)
770   Перебор — for (int32 Index : SelectedPoints)
772     Объявляет — FZoneShapePoint& Point = ShapePoints[Index];
773     Записывает в Point.LaneProfile значение FZoneShapePoint::InheritLaneProfile
776 Иначе
776   Если (Idx >= 0 && Idx < LaneProfiles.Num())
778     Объявляет — const FZoneLaneProfile& NewLaneProfile = LaneProfiles[Idx];
779     Объявляет — int32 ProfileIndex = ShapeComp->AddUniquePerPointLaneProfile(FZoneLaneProfileRef(NewLaneProfile));
780     Если (ProfileIndex != INDEX_NONE)
782       Перебор — for (int32 Index : SelectedPoints)
784         Объявляет — FZoneShapePoint& Point = ShapePoints[Index];
785         Если (Point.Type == FZoneShapePointType::LaneProfile)
787           Записывает в Point.LaneProfile значение (uint8)ProfileIndex
793 Вызывает ShapeComp->CompactPerPointLaneProfiles()
795 Вызывает ShapeComp->UpdateShape()
796 Вызывает FComponentVisualizer::NotifyPropertyModified(ShapeComp, ShapePointsProperty)
797 Вызывает UpdateValues()
798 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-797326"></a>

## FZoneShapePointDetails::OnGetLaneProfileContent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 801 · function

```
TSharedRef<SWidget> FZoneShapePointDetails::OnGetLaneProfileContent() const
```

AST · строки 801–822

```
803 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
804 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
806 Объявляет — FUIAction NewItemAction(FExecuteAction::CreateSP(const_cast<FZoneShapePointDetails*>(this), &FZoneShapePointDetails::OnLaneProfileComboChange, -1));
807 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("CreateOrEditLaneProfile", "Create or Edit Lane Profile..."), TAttribute<FText>(), FSlateIcon(), NewItemAction)
808 Вызывает MenuBuilder.AddMenuSeparator()
810 Объявляет — FUIAction CustomAction(FExecuteAction::CreateSP(const_cast<FZoneShapePointDetails*>(this), &FZoneShapePointDetails::OnLaneProfileComboChange, -2));
811 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("InheritFromShape", "Inherit from Shape"), TAttribute<FText>(), FSlateIcon(), CustomAction)
812 Вызывает MenuBuilder.AddMenuSeparator()
814 Объявляет — const TArray<FZoneLaneProfile>& LaneProfiles = ZoneGraphSettings->GetLaneProfiles();
815 Цикл — for (int32 Index = 0; Index < LaneProfiles.Num(); Index++)
817   Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(const_cast<FZoneShapePointDetails*>(this), &FZoneShapePointDetails::OnLaneProfileComboChange, (int)Index));
818   Вызывает MenuBuilder.AddMenuEntry(FText::FromName(LaneProfiles[Index].Name), TAttribute<FText>(), FSlateIcon(), ItemAction)
821 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-797327"></a>

## FZoneShapePointDetails::GetLaneProfile

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 824 · function

```
FText FZoneShapePointDetails::GetLaneProfile() const
```

AST · строки 824–863

```
826 Если (!ShapeComp)
828   Возвращает LOCTEXT("Invalid", "Invalid")
831 Если (LaneProfile.Value.IsSet())
833   Объявляет — const uint8 LaneProfileIndex = LaneProfile.Value.Get(FZoneShapePoint::InheritLaneProfile);
835   Если (LaneProfileIndex == FZoneShapePoint::InheritLaneProfile)
837     Возвращает LOCTEXT("InheritFromShape", "Inherit from Shape")
839   Иначе
841     Объявляет — FZoneLaneProfileRef ProfileRef;
842     Объявляет — TConstArrayView<FZoneLaneProfileRef> PerPointLaneProfiles = ShapeComp->GetPerPointLaneProfiles();
843     Если (ensure(LaneProfileIndex < PerPointLaneProfiles.Num()))
845       Записывает в ProfileRef значение PerPointLaneProfiles[LaneProfileIndex]
848     Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
849     Если (const FZoneLaneProfile* Profile = ZoneGraphSettings->GetLaneProfileByRef(ProfileRef))
851       Возвращает FText::FromName(Profile->Name)
853     Иначе
855       Объявляет — FFormatNamedArguments Args;
856       Вызывает Args.Add(TEXT("Identifier"), FText::FromName(ProfileRef.Name))
857       Возвращает FText::Format(LOCTEXT("InvalidProfile", "Invalid Profile {Identifier}"), Args)
862 Возвращает LOCTEXT("MultipleValues", "Multiple Values")
```

<a id="sym-797328"></a>

## FZoneShapePointDetails::GetReverseLaneProfile

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 865 · function

```
ECheckBoxState FZoneShapePointDetails::GetReverseLaneProfile() const
```

AST · строки 865–873

```
867 Если (ReverseLaneProfile.Value.IsSet())
869   Объявляет — static const bool bDefaultReverseLaneProfile = false;
870   Возвращает ReverseLaneProfile.Value.Get(bDefaultReverseLaneProfile) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
872 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-797329"></a>

## FZoneShapePointDetails::SetReverseLaneProfile

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 875 · function

```
void FZoneShapePointDetails::SetReverseLaneProfile(ECheckBoxState NewCheckedState)
```

AST · строки 875–900

```
877 Объявляет — const bool bState = NewCheckedState == ECheckBoxState::Checked;
879 Если (!ShapeComp)
881   Завершает вызов без значения
884 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetReverLaneProfile", "Set Zone Shape reverse lane profile"));
885 Вызывает ShapeComp->Modify()
887 Объявляет — TArray<FZoneShapePoint>& ShapePoints = ShapeComp->GetMutablePoints();
890 Перебор — for (int32 Index : SelectedPoints)
892   Объявляет — FZoneShapePoint& Point = ShapePoints[Index];
893   Записывает в Point.bReverseLaneProfile значение bState
896 Вызывает ShapeComp->UpdateShape()
897 Вызывает FComponentVisualizer::NotifyPropertyModified(ShapeComp, ShapePointsProperty)
898 Вызывает UpdateValues()
899 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-797330"></a>

## FZoneShapePointDetails::OnLaneConnectionRestrictionsComboChange

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 902 · function

```
void FZoneShapePointDetails::OnLaneConnectionRestrictionsComboChange(const EZoneShapeLaneConnectionRestrictions Value)
```

AST · строки 902–937

```
904 Если (!ShapeComp)
906   Завершает вызов без значения
909 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetLaneConnectionRestrictions", "Set Zone Shape generation flags"));
910 Вызывает ShapeComp->Modify()
912 Объявляет — TArray<FZoneShapePoint>& ShapePoints = ShapeComp->GetMutablePoints();
914 Если (Value == EZoneShapeLaneConnectionRestrictions::None)
917   Перебор — for (int32 Index : SelectedPoints)
919     Объявляет — FZoneShapePoint& Point = ShapePoints[Index];
920     Записывает в Point.LaneConnectionRestrictions значение int32(EZoneShapeLaneConnectionRestrictions::None)
923 Иначе
926   Перебор — for (int32 Index : SelectedPoints)
928     Объявляет — FZoneShapePoint& Point = ShapePoints[Index];
929     Обновляет Point.LaneConnectionRestrictions операцией ^= с int32(Value)
933 Вызывает ShapeComp->UpdateShape()
934 Вызывает FComponentVisualizer::NotifyPropertyModified(ShapeComp, ShapePointsProperty)
935 Вызывает UpdateValues()
936 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-797331"></a>

## FZoneShapePointDetails::OnGetLaneConnectionRestrictionsContent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 939 · function

```
TSharedRef<SWidget> FZoneShapePointDetails::OnGetLaneConnectionRestrictionsContent() const
```

AST · строки 939–969

```
941 Объявляет — UEnum* Enum = StaticEnum<EZoneShapeLaneConnectionRestrictions>();
942 Вызывает check(Enum)
944 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection*/false, /*commnadlist*/nullptr);
946 Цикл — for (int32 Index = 0; Index < Enum->NumEnums() - 1; Index++) // -1 to prevent MAX from showing up.
948   Если (Enum->HasMetaData(TEXT("Hidden"), Index))
950     Переходит к следующей итерации — continue;
953   Объявляет — const EZoneShapeLaneConnectionRestrictions Value = (EZoneShapeLaneConnectionRestrictions)Enum->GetValueByIndex(Index);
954   Если (Value == EZoneShapeLaneConnectionRestrictions::None)
956     Переходит к следующей итерации — continue;
959   Объявляет — FUIAction ValueAction ( FExecuteAction::CreateSP(const_cast<FZoneShapePointDetails*>(this), &FZoneShapePointDetails::OnLaneConnectionRestrictionsComboChange, Value), FCanExecuteAction(), FIsActionChecked::CreateSP(const_cast<FZoneShapePointDetails*>(this), &FZoneShapePointDetails::OnIsLaneConnectionRestrictionsSet, Value) );
965   Вызывает MenuBuilder.AddMenuEntry(Enum->GetDisplayNameTextByIndex(Index), TAttribute<FText>(), FSlateIcon(), ValueAction, FName(), EUserInterfaceActionType::Check)
968 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-797332"></a>

## FZoneShapePointDetails::OnIsLaneConnectionRestrictionsSet

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 971 · function

```
bool FZoneShapePointDetails::OnIsLaneConnectionRestrictionsSet(const EZoneShapeLaneConnectionRestrictions Value) const
```

AST · строки 971–975

```
973 Объявляет — const int32 Flags = LaneConnectionRestrictions.Value.Get(0);
974 Возвращает (Flags & int32(Value)) != 0
```

<a id="sym-797333"></a>

## FZoneShapePointDetails::GetLaneConnectionRestrictions

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 977 · function

```
FText FZoneShapePointDetails::GetLaneConnectionRestrictions() const
```

AST · строки 977–1020

```
979 Если (!ShapeComp)
981   Возвращает LOCTEXT("Invalid", "Invalid")
984 Объявляет — UEnum* Enum = StaticEnum<EZoneShapeLaneConnectionRestrictions>();
985 Вызывает check(Enum)
987 Если (LaneConnectionRestrictions.Value.IsSet())
989   Объявляет — const int32 Flags = LaneConnectionRestrictions.Value.Get(0);
991   Объявляет — TArray<FText> Names;
992   Цикл — for (int32 Index = 0; Index < Enum->NumEnums() - 1; Index++) // -1 to prevent MAX from showing up.
994     Если (Enum->HasMetaData(TEXT("Hidden"), Index))
996       Переходит к следующей итерации — continue;
998     Объявляет — const int32 Value = (int32)Enum->GetValueByIndex(Index);
999     Если ((Flags & Value) != 0)
1001       Вызывает Names.Add(Enum->GetDisplayNameTextByValue((int64)Value))
1004   Если (Names.Num() == 0)
1006     Возвращает LOCTEXT("None", "None")
1008   Иначе
1010     Если (Names.Num() > 2)
1012       Вызывает Names.SetNum(2)
1013       Вызывает Names.Add(FText::FromString(TEXT("...")))
1015     Возвращает FText::Join(FText::FromString(TEXT(", ")), Names)
1019 Возвращает LOCTEXT("MultipleValues", "Multiple Values")
```

<a id="sym-797334"></a>

## FZoneShapeComponentDetails::MakeInstance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 1024 · function

```
TSharedRef<IDetailCustomization> FZoneShapeComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FZoneShapeComponentDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1024–1027

```
1026 Возвращает MakeShareable(new FZoneShapeComponentDetails)
```

<a id="sym-797335"></a>

## FZoneShapeComponentDetails::CustomizeDetails

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.cpp, строка 1029 · function

```
void FZoneShapeComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 1029–1048

```
1032 Объявляет — TSharedPtr<IPropertyHandle> PointsProperty = DetailBuilder.GetProperty(TEXT("Points"));
1033 Вызывает PointsProperty->MarkHiddenByCustomization()
1035 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
1036 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
1038 Если (ObjectsBeingCustomized.Num() == 1)
1040   Если (UZoneShapeComponent* ShapeComp = Cast<UZoneShapeComponent>(ObjectsBeingCustomized[0]))
1043     Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory("Selected Points", FText::GetEmpty(), ECategoryPriority::Important);
1044     Объявляет — TSharedRef<FZoneShapePointDetails> PointDetails = MakeShareable(new FZoneShapePointDetails(*ShapeComp));
1045     Вызывает Category.AddCustomBuilder(PointDetails)
```

<a id="sym-797336"></a>

## FZoneShapeComponentDetails::MakeInstance

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FZoneShapeComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0798.md#sym-797334)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-797337"></a>

## FZoneShapeComponentDetails::CustomizeDetails

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentDetails.h, строка 17 · prototype

```
void FZoneShapeComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0798.md#sym-797335)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-797338"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 38 · prototype

```
IMPLEMENT_HIT_PROXY(HZoneShapeVisProxy,HComponentVisProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-797339"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 39 · prototype

```
IMPLEMENT_HIT_PROXY(HZoneShapePointProxy,HZoneShapeVisProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-797340"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 40 · prototype

```
IMPLEMENT_HIT_PROXY(HZoneShapeSegmentProxy,HZoneShapeVisProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-797341"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 41 · prototype

```
IMPLEMENT_HIT_PROXY(HZoneShapeControlPointProxy,HZoneShapeVisProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-797342"></a>

## UE::ZoneGraph::Editor::Private::GetClockwiseAngle

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 49 · function

```
double UE::ZoneGraph::Editor::Private::GetClockwiseAngle(const FVector & P)
```

AST · строки 49–52

```
51 Возвращает -FMath::Atan2(P.X, -P.Y)
```

<a id="sym-797343"></a>

## UE::ZoneGraph::Editor::Private::ComparePoints

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 54 · function

```
bool UE::ZoneGraph::Editor::Private::ComparePoints(const FVector & P1,const FVector & P2)
```

AST · строки 54–57

```
56 Возвращает GetClockwiseAngle(P1) > GetClockwiseAngle(P2)
```

<a id="sym-797344"></a>

## UE::ZoneGraph::Editor::Private::SortPolygonPointsCounterclockwise

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 59 · function

```
void UE::ZoneGraph::Editor::Private::SortPolygonPointsCounterclockwise(UZoneShapeComponent * PolygonShapeComp)
```

AST · строки 59–79

```
61 Если (PolygonShapeComp->GetShapeType() != FZoneShapeType::Polygon)
63   Завершает вызов без значения
66 Объявляет — TArray<FZoneShapePoint>& Points = PolygonShapeComp->GetMutablePoints();
69 Объявляет — FVector Center = FVector::ZeroVector;
70 Перебор — for (const FZoneShapePoint& Point : Points)
72   Обновляет Center операцией += с Point.Position
74 Обновляет Center операцией /= с Points.Num()
76 Вызывает Points.Sort([Center](const FZoneShapePoint& Point1, const FZoneShapePoint& Point2) { return ComparePoints(Point1.Position - Center, Point2.Position - Center); })
```

<a id="sym-797345"></a>

## UE::ZoneGraph::Editor::Private::SortPolygonPointsCounterclockwise::__anone4d798930102

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 76 · function

```
UE::ZoneGraph::Editor::Private::SortPolygonPointsCounterclockwise::__anone4d798930102(const FZoneShapePoint& Point1, const FZoneShapePoint& Point2)
```

Лямбда AST · строки 76–78

```
76 Захват лямбды — [Center]
77 Возвращает ComparePoints(Point1.Position - Center, Point2.Position - Center)
```

<a id="sym-797346"></a>

## UE::ZoneGraph::Editor::Private::GetPositionOnSegment

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 81 · function

```
FVector UE::ZoneGraph::Editor::Private::GetPositionOnSegment(const TArray<FZoneShapePoint> & Points,int32 SegmentIndex,float SegmentT)
```

AST · строки 81–93

```
83 Объявляет — const int32 NumPoints = Points.Num();
84 Объявляет — const int32 StartPointIdx = SegmentIndex;
85 Объявляет — const int32 EndPointIdx = (SegmentIndex + 1) % NumPoints;
86 Объявляет — const FZoneShapePoint& StartPoint = Points[StartPointIdx];
87 Объявляет — const FZoneShapePoint& EndPoint = Points[EndPointIdx];
89 Объявляет — FVector StartPosition(ForceInitToZero), StartControlPoint(ForceInitToZero), EndControlPoint(ForceInitToZero), EndPosition(ForceInitToZero);
90 Вызывает UE::ZoneShape::Utilities::GetCubicBezierPointsFromShapeSegment(StartPoint, EndPoint, FMatrix::Identity, StartPosition, StartControlPoint, EndControlPoint, EndPosition)
92 Возвращает UE::CubicBezier::Eval(StartPosition, StartControlPoint, EndControlPoint, EndPosition, SegmentT)
```

<a id="sym-797347"></a>

## UE::ZoneGraph::Editor::Private::SetPolygonPointLaneProfileToMatchSpline

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 95 · function

```
void UE::ZoneGraph::Editor::Private::SetPolygonPointLaneProfileToMatchSpline(FZoneShapePoint & Point,UZoneShapeComponent * Polygon,UZoneShapeComponent * Spline)
```

AST · строки 95–104

```
97 Записывает в Point.Type значение FZoneShapePointType::LaneProfile
98 Объявляет — const FZoneLaneProfileRef ShapeComponent0LaneProfileRef = Spline->GetCommonLaneProfile();
99 Объявляет — const int32 ProfileIndex = Polygon->AddUniquePerPointLaneProfile(ShapeComponent0LaneProfileRef);
100 Если (ProfileIndex != INDEX_NONE)
102   Записывает в Point.LaneProfile значение (uint8)ProfileIndex
```

<a id="sym-797348"></a>

## UE::ZoneGraph::Editor::Private::SetPointPositionRotation

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 106 · function

```
void UE::ZoneGraph::Editor::Private::SetPointPositionRotation(FZoneShapePoint & Point,const FTransform & SourceTransform,const FVector & TargetPointWorldPosition,const FVector & TargetPointWorldNormal)
```

AST · строки 106–115

```
112 Записывает в Point.Position значение SourceTransform.InverseTransformPosition(TargetPointWorldPosition)
113 Объявляет — FVector Normal = SourceTransform.InverseTransformVector(TargetPointWorldNormal);
114 Записывает в Point.Rotation значение FRotationMatrix::MakeFromX(Normal).Rotator()
```

<a id="sym-797349"></a>

## UE::ZoneGraph::Editor::Private::SnapConnect

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 117 · function

```
void UE::ZoneGraph::Editor::Private::SnapConnect(UZoneShapeComponent * ShapeComp,FZoneShapePoint & DraggedPoint,const FTransform & SourceTransform,const FVector & SourceWorldNormal,const FVector & TargetPointWorldPosition,const FVector & TargetPointWorldNormal,double ConnectionSnapAngleCos,double HalfLanesTotalWidth)
```

AST · строки 117–146

```
128 Вызывает UE::ZoneGraph::Editor::Private::SetPointPositionRotation(DraggedPoint, SourceTransform, TargetPointWorldPosition, TargetPointWorldNormal)
132 Если (ShapeComp->GetShapeType() == FZoneShapeType::Spline && DraggedPoint.Type != FZoneShapePointType::Bezier && FVector::DotProduct(SourceWorldNormal, -TargetPointWorldNormal) <= ConnectionSnapAngleCos)
137   Объявляет — TArray<FZoneShapePoint>& Points = ShapeComp->GetMutablePoints();
138   Объявляет — FZoneShapePoint ExtraPoint = DraggedPoint;
139   Обновляет ExtraPoint.Position операцией += с SourceTransform.InverseTransformVector(TargetPointWorldNormal) * HalfLanesTotalWidth
140   Записывает в ExtraPoint.Rotation значение DraggedPoint.Rotation
141   Вызывает Points.Insert(ExtraPoint, ShapeComp->GetNumPoints() - 1)
145 Вызывает ShapeComp->UpdateShape()
```

<a id="sym-797350"></a>

## FZoneShapeComponentVisualizerCommands::FZoneShapeComponentVisualizerCommands

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 154 · function

```
FZoneShapeComponentVisualizerCommands::FZoneShapeComponentVisualizerCommands()
```

AST · строки 154–162

```
154 Инициализирует — : TCommands <FZoneShapeComponentVisualizerCommands> ( "ZoneShapeComponentVisualizer", // Context name for fast lookup LOCTEXT("ZoneShapeComponentVisualizer", "Zone Shape Component Visualizer"), // Localized context name for displaying FName(), // Parent FAppStyle::GetAppStyleSetName() )
161 Пустое тело функции.
```

<a id="sym-797351"></a>

## FZoneShapeComponentVisualizerCommands::RegisterCommands

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 164 · function

```
void FZoneShapeComponentVisualizerCommands::RegisterCommands()
```

AST · строки 164–179

```
166 Вызывает UI_COMMAND(DeletePoint, "Delete Point(s)", "Delete the currently selected shape points.", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete))
167 Вызывает UI_COMMAND(DuplicatePoint, "Duplicate Point(s)", "Duplicate the currently selected shape points.", EUserInterfaceActionType::Button, FInputChord())
168 Вызывает UI_COMMAND(AddPoint, "Add Point Here", "Add a new shape point at the cursor location.", EUserInterfaceActionType::Button, FInputChord())
169 Вызывает UI_COMMAND(SelectAll, "Select All Points", "Select all shape points.", EUserInterfaceActionType::Button, FInputChord())
170 Вызывает UI_COMMAND(SetPointToSharp, "Sharp", "Set point to Sharp type", EUserInterfaceActionType::RadioButton, FInputChord())
171 Вызывает UI_COMMAND(SetPointToBezier, "Bezier", "Set point to Bezier type", EUserInterfaceActionType::RadioButton, FInputChord())
172 Вызывает UI_COMMAND(SetPointToAutoBezier, "Auto Bezier", "Set point to Auto Bezier type", EUserInterfaceActionType::RadioButton, FInputChord())
173 Вызывает UI_COMMAND(SetPointToLaneSegment, "Lane Segment", "Set point to Lane Segment type", EUserInterfaceActionType::RadioButton, FInputChord())
174 Вызывает UI_COMMAND(FocusViewportToSelection, "Focus Selected", "Moves the camera in front of the selection", EUserInterfaceActionType::Button, FInputChord(EKeys::F))
175 Вызывает UI_COMMAND(BreakAtPointNewActors, "Break Into Shape Actors At Point(s)", "Break the shape into multiple shape actors at the currently selected points.", EUserInterfaceActionType::Button, FInputChord())
176 Вызывает UI_COMMAND(BreakAtPointNewComponents, "Break Into Shape Components At Point(s)", "Break the shape into multiple shape components at the currently selected points.", EUserInterfaceActionType::Button, FInputChord())
177 Вызывает UI_COMMAND(BreakAtSegmentNewActors, "Break Into Shape Actors Here", "Break the shape into multiple shape actors at the cursor location.", EUserInterfaceActionType::Button, FInputChord())
178 Вызывает UI_COMMAND(BreakAtSegmentNewComponents, "Break Into Shape Components Here", "Break the shape into multiple shape components at the cursor location.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-797352"></a>

## FZoneShapeComponentVisualizer::FZoneShapeComponentVisualizer

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 197 · function

```
FZoneShapeComponentVisualizer::FZoneShapeComponentVisualizer()
```

AST · строки 197–211

```
198 Инициализирует — : FComponentVisualizer() , bAllowDuplication(true) , DuplicateAccumulatedDrag(FVector::ZeroVector) , bControlPointPositionCaptured(false) , ControlPointPosition(FVector::ZeroVector)
204 Вызывает FZoneShapeComponentVisualizerCommands::Register()
206 Записывает в ShapeComponentVisualizerActions значение MakeShareable(new FUICommandList)
208 Записывает в ShapePointsProperty значение FindFProperty<FProperty>(UZoneShapeComponent::StaticClass(), TEXT("Points"))
210 Записывает в SelectionState значение NewObject<UZoneShapeComponentVisualizerSelectionState>(GetTransientPackage(), TEXT("ZoneShapeSelectionState"), RF_Transactional)
```

<a id="sym-797353"></a>

## FZoneShapeComponentVisualizer::OnRegister

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 213 · function

```
void FZoneShapeComponentVisualizer::OnRegister()
```

AST · строки 213–305

```
215 Объявляет — const auto& Commands = FZoneShapeComponentVisualizerCommands::Get();
217 Вызывает ShapeComponentVisualizerActions->MapAction( Commands.DeletePoint, FExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::OnDeletePoint), FCanExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::CanDeletePoint))
222 Вызывает ShapeComponentVisualizerActions->MapAction( Commands.DuplicatePoint, FExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::OnDuplicatePoint), FCanExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::IsPointSelectionValid))
227 Вызывает ShapeComponentVisualizerActions->MapAction( Commands.AddPoint, FExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::OnAddPointToSegment), FCanExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::CanAddPointToSegment))
232 Вызывает ShapeComponentVisualizerActions->MapAction( Commands.SelectAll, FExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::OnSelectAllPoints), FCanExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::CanSelectAllPoints))
237 Вызывает ShapeComponentVisualizerActions->MapAction( Commands.SetPointToSharp, FExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::OnSetPointType, FZoneShapePointType::Sharp), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FZoneShapeComponentVisualizer::IsPointTypeSet, FZoneShapePointType::Sharp))
243 Вызывает ShapeComponentVisualizerActions->MapAction( Commands.SetPointToBezier, FExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::OnSetPointType, FZoneShapePointType::Bezier), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FZoneShapeComponentVisualizer::IsPointTypeSet, FZoneShapePointType::Bezier))
249 Вызывает ShapeComponentVisualizerActions->MapAction( Commands.SetPointToAutoBezier, FExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::OnSetPointType, FZoneShapePointType::AutoBezier), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FZoneShapeComponentVisualizer::IsPointTypeSet, FZoneShapePointType::AutoBezier))
255 Вызывает ShapeComponentVisualizerActions->MapAction( Commands.SetPointToLaneSegment, FExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::OnSetPointType, FZoneShapePointType::LaneProfile), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FZoneShapeComponentVisualizer::IsPointTypeSet, FZoneShapePointType::LaneProfile))
261 Вызывает ShapeComponentVisualizerActions->MapAction( Commands.FocusViewportToSelection, FExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::ExecuteExecCommand, FString(TEXT("CAMERA ALIGN ACTIVEVIEWPORTONLY"))) )
266 Вызывает ShapeComponentVisualizerActions->MapAction( Commands.BreakAtPointNewActors, FExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::OnBreakAtPointNewActors), FCanExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::CanBreakAtPoint))
271 Вызывает ShapeComponentVisualizerActions->MapAction( Commands.BreakAtPointNewComponents, FExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::OnBreakAtPointNewComponents), FCanExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::CanBreakAtPoint))
276 Вызывает ShapeComponentVisualizerActions->MapAction( Commands.BreakAtSegmentNewActors, FExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::OnBreakAtSegmentNewActors), FCanExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::CanBreakAtSegment))
281 Вызывает ShapeComponentVisualizerActions->MapAction( Commands.BreakAtSegmentNewComponents, FExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::OnBreakAtSegmentNewComponents), FCanExecuteAction::CreateSP(this, &FZoneShapeComponentVisualizer::CanBreakAtSegment))
286 Объявляет — bool bAlign = false;
287 Объявляет — bool bUseLineTrace = false;
288 Объявляет — bool bUseBounds = false;
289 Объявляет — bool bUsePivot = false;
290 Вызывает ShapeComponentVisualizerActions->MapAction( FLevelEditorCommands::Get().SnapToFloor, FExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::SnapToFloor_Clicked, bAlign, bUseLineTrace, bUseBounds, bUsePivot), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::ActorSelected_CanExecute) )
296 Записывает в bAlign значение true
297 Записывает в bUseLineTrace значение false
298 Записывает в bUseBounds значение false
299 Записывает в bUsePivot значение false
300 Вызывает ShapeComponentVisualizerActions->MapAction( FLevelEditorCommands::Get().AlignToFloor, FExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::SnapToFloor_Clicked, bAlign, bUseLineTrace, bUseBounds, bUsePivot), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::ActorSelected_CanExecute) )
```

<a id="sym-797354"></a>

## FZoneShapeComponentVisualizer::~FZoneShapeComponentVisualizer

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 307 · function

```
FZoneShapeComponentVisualizer::~FZoneShapeComponentVisualizer()
```

Передаёт управление FZoneShapeComponentVisualizerCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 307–310

```
309 Вызывает FZoneShapeComponentVisualizerCommands::Unregister()
```

<a id="sym-797355"></a>

## FZoneShapeComponentVisualizer::AddReferencedObjects

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 312 · function

```
void FZoneShapeComponentVisualizer::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 312–318

```
314 Если (SelectionState)
316   Вызывает Collector.AddReferencedObject(SelectionState)
```

<a id="sym-797356"></a>

## FZoneShapeComponentVisualizer::DrawVisualization

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 319 · function

```
void FZoneShapeComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 319–611

```
321 Объявляет — const UZoneShapeComponent* ShapeComp = Cast<const UZoneShapeComponent>(Component);
322 Если (!ShapeComp)
324   Завершает вызов без значения
326 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
327 Если (!ZoneGraphSettings)
329   Завершает вызов без значения
332 Объявляет — const FZoneGraphBuildSettings& BuildSettings = ZoneGraphSettings->GetBuildSettings();
334 Объявляет — const FMatrix LocalToWorld = ShapeComp->GetComponentTransform().ToMatrixWithScale();
337 Объявляет — float ShapeMaxDrawDistance = MAX_flt;
338 Записывает в ShapeMaxDrawDistance значение ZoneGraphSettings->GetShapeMaxDrawDistance()
340 Объявляет — const float MaxDrawDistanceSqr = FMath::Square(ShapeMaxDrawDistance);
343 Объявляет — const FBoxSphereBounds ShapeBounds = ShapeComp->CalcBounds(ShapeComp->GetComponentTransform());
344 Объявляет — const float DistanceSqr = FVector::DistSquared(ShapeBounds.Origin, View->ViewMatrices.GetViewOrigin());
345 Если (DistanceSqr > MaxDrawDistanceSqr)
347   Завершает вызов без значения
350 Объявляет — const UZoneShapeComponent* EditedShapeComp = GetEditedShapeComponent();
351 Объявляет — const bool bIsActiveComponent = Component == EditedShapeComp;
353 Объявляет — constexpr FColor NormalColor = FColor(255, 255, 255, 255);
354 Объявляет — constexpr FColor SelectedColor = FColor(211, 93, 0, 255);
355 Объявляет — constexpr FColor TangentColor = SelectedColor;
357 Объявляет — const float GrabHandleSize = GetDefault<ULevelEditorViewportSettings>()->SelectedSplinePointSizeAdjustment + (bIsActiveComponent ? 10.0f : 0.0f);
359 Объявляет — static constexpr float DepthBias = 0.0001f;
360 Объявляет — static constexpr float HandlesDepthBias = 0.0002f;
361 Объявляет — static constexpr float LaneLineThickness = 2.0f;
362 Объявляет — static constexpr float BoundaryLineThickness = 0.0f;
364 Объявляет — TConstArrayView<FZoneShapePoint> ShapePoints = ShapeComp->GetPoints();
365 Вызывает check(SelectionState)
368 Объявляет — FZoneGraphStorage Zone;
369 Если (UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(ShapeComp->GetWorld()))
371   Вызывает ZoneGraph->GetBuilder().BuildSingleShape(*ShapeComp, FMatrix::Identity, Zone)
372   Записывает в Zone.DataHandle значение FZoneGraphDataHandle(0xffff, 0xffff)
375 Объявляет — TConstArrayView<FZoneShapeConnector> Connectors = ShapeComp->GetShapeConnectors();
376 Объявляет — TConstArrayView<FZoneShapeConnection> Connections = ShapeComp->GetConnectedShapes();
378 Вызывает PDI->SetHitProxy(nullptr)
380 Объявляет — constexpr int32 ZoneIndex = 0;
381 Объявляет — constexpr bool bDrawDetails = true;
382 Объявляет — const float ShapeAlpha = bIsActiveComponent ? 1.0f : 0.5f;
383 Объявляет — UE::ZoneGraph::RenderingUtilities::FLaneHighlight LaneHighlight;
386 Если (bIsActiveComponent && ShapePoints.Num() > 0 && SelectionState->GetSelectedPoints().Num() > 0)
388   Объявляет — const int32 LastPointIndex = SelectionState->GetLastPointIndexSelected();
389   Если (ShapePoints.IsValidIndex(LastPointIndex))
391     Объявляет — const FZoneShapePoint& Point = ShapePoints[LastPointIndex];
392     Если (Point.Type == FZoneShapePointType::LaneProfile)
394       Записывает в LaneHighlight.Position значение LocalToWorld.TransformPosition(Point.Position)
395       Записывает в LaneHighlight.Rotation значение LocalToWorld.ToQuat() * Point.Rotation.Quaternion()
396       Записывает в LaneHighlight.Width значение Point.TangentLength
402 Вызывает UE::ZoneGraph::RenderingUtilities::DrawZoneBoundary(Zone, ZoneIndex, PDI, LocalToWorld, BoundaryLineThickness, DepthBias, ShapeAlpha)
405 Вызывает PDI->SetHitProxy(new HZoneShapeVisProxy(Component))
406 Вызывает UE::ZoneGraph::RenderingUtilities::DrawZoneLanes(Zone, ZoneIndex, PDI, LocalToWorld, LaneLineThickness, DepthBias, ShapeAlpha, bDrawDetails, LaneHighlight)
409 Цикл — for (int32 i = 0; i < Connectors.Num(); i++)
411   Объявляет — const FZoneShapeConnector& Connector = Connectors[i];
412   Объявляет — const FZoneShapeConnection* Connection = i < Connections.Num() ? &Connections[i] : nullptr;
413   Вызывает PDI->SetHitProxy(new HZoneShapePointProxy(Component, Connector.PointIndex))
414   Вызывает UE::ZoneGraph::RenderingUtilities::DrawZoneShapeConnector(Connector, Connection, PDI, LocalToWorld, DepthBias)
418 Если (ShapePoints.Num() > 1)
420   Объявляет — const int32 NumPoints = ShapePoints.Num();
421   Объявляет — int32 StartIdx = ShapeComp->IsShapeClosed() ? (NumPoints - 1) : 0;
422   Объявляет — int32 Idx = ShapeComp->IsShapeClosed() ? 0 : 1;
424   Объявляет — TArray<FVector> CurvePoints;
426   Цикл с условием — while (Idx < NumPoints)
428     Объявляет — const FZoneShapePoint& StartPoint = ShapePoints[StartIdx];
429     Объявляет — const FZoneShapePoint& EndPoint = ShapePoints[Idx];
431     Объявляет — FVector StartPosition(ForceInitToZero), StartControlPoint(ForceInitToZero), EndControlPoint(ForceInitToZero), EndPosition(ForceInitToZero);
432     Вызывает UE::ZoneShape::Utilities::GetCubicBezierPointsFromShapeSegment(StartPoint, EndPoint, LocalToWorld, StartPosition, StartControlPoint, EndControlPoint, EndPosition)
434     Вызывает PDI->SetHitProxy(new HZoneShapeSegmentProxy(Component, StartIdx))
435     Объявляет — const FColor Color = (ShapeComp == EditedShapeComp && StartIdx == SelectionState->GetSelectedSegmentIndex()) ? SelectedColor : NormalColor;
438     Объявляет — static constexpr float TessTolerance = 5.0f;
439     Вызывает CurvePoints.Reset()
441     Если (StartPoint.Type == FZoneShapePointType::LaneProfile)
443       Вызывает CurvePoints.Add(LocalToWorld.TransformPosition(StartPoint.Position))
446     Вызывает CurvePoints.Add(StartPosition)
447     Вызывает UE::CubicBezier::Tessellate(CurvePoints, StartPosition, StartControlPoint, EndControlPoint, EndPosition, TessTolerance)
449     Если (EndPoint.Type == FZoneShapePointType::LaneProfile)
451       Вызывает CurvePoints.Add(LocalToWorld.TransformPosition(EndPoint.Position))
454     Цикл — for (int32 i = 0; i < CurvePoints.Num() - 1; i++)
456       Вызывает PDI->DrawLine(CurvePoints[i], CurvePoints[i + 1], Color, SDPG_Foreground, BoundaryLineThickness, HandlesDepthBias, true)
459     Записывает в StartIdx значение Idx
460     Операция — Idx++
465 Если (bIsActiveComponent)
467   Объявляет — const int32 NumPoints = ShapePoints.Num();
469   Если (NumPoints == 0 && SelectionState->GetSelectedPoints().Num() > 0)
471     Вызывает ChangeSelectionState(INDEX_NONE, false)
473   Иначе
475     Объявляет — const TSet<int32> SelectedPointsCopy = SelectionState->GetSelectedPoints();
476     Перебор — for (int32 SelectedPoint : SelectedPointsCopy)
478       Вызывает check(SelectedPoint >= 0)
479       Если (SelectedPoint >= NumPoints)
482         Вызывает ChangeSelectionState(SelectedPoint, true)
483         Переходит к следующей итерации — continue;
486       Объявляет — const FZoneShapePoint& Point = ShapePoints[SelectedPoint];
488       Если (Point.Type == FZoneShapePointType::Bezier || Point.Type == FZoneShapePointType::LaneProfile)
490         Объявляет — const float TangentHandleSize = 8.0f + GetDefault<ULevelEditorViewportSettings>()->SplineTangentHandleSizeAdjustment;
492         Объявляет — const FVector Position = LocalToWorld.TransformPosition(Point.Position);
493         Объявляет — const FVector InControlPoint = LocalToWorld.TransformPosition(Point.GetInControlPoint());
494         Объявляет — const FVector OutControlPoint = LocalToWorld.TransformPosition(Point.GetOutControlPoint());
496         Вызывает PDI->SetHitProxy(nullptr)
498         Вызывает PDI->DrawLine(Position, InControlPoint, TangentColor, SDPG_Foreground, 0.0, HandlesDepthBias)
499         Вызывает PDI->DrawLine(Position, OutControlPoint, TangentColor, SDPG_Foreground, 0.0, HandlesDepthBias)
501         Вызывает PDI->SetHitProxy(new HZoneShapeControlPointProxy(Component, SelectedPoint, true))
502         Вызывает PDI->DrawPoint(InControlPoint, TangentColor, TangentHandleSize, SDPG_Foreground)
504         Вызывает PDI->SetHitProxy(new HZoneShapeControlPointProxy(Component, SelectedPoint, false))
505         Вызывает PDI->DrawPoint(OutControlPoint, TangentColor, TangentHandleSize, SDPG_Foreground)
507         Вызывает PDI->SetHitProxy(nullptr)
514 Цикл — for (int32 i = 0; i < ShapePoints.Num(); i++)
516   Объявляет — const FVector Point = LocalToWorld.TransformPosition(ShapePoints[i].Position);
517   Объявляет — const FColor Color = (ShapeComp == EditedShapeComp && SelectionState->GetSelectedPoints().Contains(i)) ? SelectedColor : NormalColor;
518   Вызывает PDI->SetHitProxy(new HZoneShapePointProxy(Component, i))
519   Вызывает PDI->DrawPoint(Point, Color, GrabHandleSize, SDPG_Foreground)
521   Ветка препроцессора — #ifdef ZONEGRAPH_DEBUG_ROTATIONS
522     Объявляет — const FRotator& Rot = ShapePoints[i].Rotation;
523     Объявляет — const FVector Forward = LocalToWorld.TransformVector(Rot.RotateVector(FVector::ForwardVector));
524     Объявляет — const FVector Side = LocalToWorld.TransformVector(Rot.RotateVector(FVector::RightVector));
525     Объявляет — const FVector Up = LocalToWorld.TransformVector(Rot.RotateVector(FVector::UpVector));
526     Вызывает PDI->DrawLine(Point, Point + Forward * 40.0f, FColor::Red, SDPG_Foreground, 4.0f, HandlesDepthBias, true)
527     Вызывает PDI->DrawLine(Point, Point + Side * 40.0f, FColor::Green, SDPG_Foreground, 4.0f, HandlesDepthBias, true)
528     Вызывает PDI->DrawLine(Point, Point + Up * 40.0f, FColor::Blue, SDPG_Foreground, 4.0f, HandlesDepthBias, true)
532 Если (bIsActiveComponent && (bIsAutoConnecting || bIsCreatingIntersection) && ShapePoints.IsValidIndex(SelectedPointForConnecting))
534   Объявляет — const FZoneShapePoint& DraggedPoint = ShapePoints[SelectedPointForConnecting];
535   Объявляет — const FVector Center = ShapeComp->GetComponentTransform().TransformPosition(DraggedPoint.Position);
536   Объявляет — const FTransform Transform(FQuat::Identity, Center);
537   Объявляет — constexpr FColor IndicatorColor = FColor(255, 192, 32, 255);
538   Объявляет — constexpr FColor InnerIndicatorColor = FColor(192, 128, 16, 255);
540   Объявляет — double IndicatorRadius = 0.0;
541   Объявляет — double IndicatorInnerRadius = 0.0;
543   Если (bIsCreatingIntersection)
545     Если (UZoneShapeComponent* TargetShapeComponent = CreateIntersectionState.WeakTargetShapeComponent.Get())
547       Объявляет — const FTransform& TargetShapeTransform = TargetShapeComponent->GetComponentTransform();
550       Объявляет — constexpr double MarkerHalfSize = 10.0;
551       Объявляет — const FVector AxisX = TargetShapeTransform.GetUnitAxis(EAxis::X);
552       Объявляет — const FVector AxisY = TargetShapeTransform.GetUnitAxis(EAxis::Y);
554       Вызывает PDI->DrawLine( CreateIntersectionState.PreviewLocation - AxisX * MarkerHalfSize - AxisY * MarkerHalfSize, CreateIntersectionState.PreviewLocation + AxisX * MarkerHalfSize + AxisY * MarkerHalfSize, FColor::Red, SDPG_World, 4.0f)
558       Вызывает PDI->DrawLine( CreateIntersectionState.PreviewLocation - AxisX * MarkerHalfSize + AxisY * MarkerHalfSize, CreateIntersectionState.PreviewLocation + AxisX * MarkerHalfSize - AxisY * MarkerHalfSize, FColor::Red, SDPG_World, 4.0f)
564     Записывает в IndicatorRadius значение BuildSettings.DragEndpointAutoIntersectionRange
565     Записывает в IndicatorInnerRadius значение BuildSettings.SnapAutoIntersectionToClosestPointTolerance
568   Если (bIsAutoConnecting)
570     Цикл — for (int32 Index = 0; Index < AutoConnectState.DestShapeConnectorInfos.Num(); Index++)
572       Объявляет — const bool bIsClosest = (Index == AutoConnectState.ClosestShapeConnectorInfoIndex);
575       Объявляет — const ZoneShapeConnectorRenderInfo& Info = AutoConnectState.DestShapeConnectorInfos[Index];
576       Объявляет — const FColor& ChevronColor = bIsClosest ? FColor::Red : FColor::Silver;
577       Объявляет — const FVector AxisX = Info.Foward.RotateAngleAxis(-45, Info.Up);
578       Объявляет — const FVector AxisY = Info.Foward.RotateAngleAxis(45, Info.Up);
579       Вызывает DrawRectangle(PDI, Info.Position, AxisX, AxisY, ChevronColor, 20.f, 20.f, SDPG_World, 4.f)
581     Записывает в IndicatorRadius значение BuildSettings.DragEndpointAutoConnectRange
585   Если (IndicatorRadius > 0.0)
587     Если (BuildSettings.bShow3DRadiusForAutoConnectionAndIntersection)
589       Вызывает DrawWireSphere(PDI, Transform, IndicatorColor, IndicatorRadius, 32, SDPG_World, 0.0f, 0.001f, false)
591     Иначе
593       Вызывает DrawCircle(PDI, Center, FVector::XAxisVector, FVector::YAxisVector, IndicatorColor, IndicatorRadius, 32, SDPG_World)
597   Если (IndicatorInnerRadius > 0.0)
599     Если (BuildSettings.bShow3DRadiusForAutoConnectionAndIntersection)
601       Вызывает DrawWireSphere(PDI, Transform, InnerIndicatorColor, IndicatorInnerRadius, 24, SDPG_World, 0.0f, 0.001f, false)
603     Иначе
605       Вызывает DrawCircle(PDI, Center, FVector::XAxisVector, FVector::YAxisVector, InnerIndicatorColor, IndicatorInnerRadius, 24, SDPG_World)
610 Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-797357"></a>

## FZoneShapeComponentVisualizer::DrawVisualizationHUD

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 613 · function

```
void FZoneShapeComponentVisualizer::DrawVisualizationHUD(const UActorComponent * Component,const FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST с фрагментами · строки 613–650

```
615 Объявляет — const UZoneShapeComponent* ShapeComp = Cast<const UZoneShapeComponent>(Component);
617 Если (ShapeComp != nullptr && ShapeComp == GetEditedComponent())
619   Вызывает check(SelectionState)
620   Объявляет — int32 SelectedControlPoint = SelectionState->GetSelectedControlPoint();
621   Объявляет — int32 LastPointIndexSelected = SelectionState->GetLastPointIndexSelected();
622   Если (SelectionState->GetSelectedPoints().Num() == 1 && (LastPointIndexSelected == 0 || LastPointIndexSelected == (ShapeComp->GetNumPoints() - 1)))
625     Объявляет — const FIntRect CanvasRect = Canvas->GetViewRect();
627     Объявляет — static const FText AutoConnectionHelp = LOCTEXT("ZoneShapeAutoConnectionMessage", "Auto Zone Shape Connection: Hold C and drag zone shape end point close to another shape connector to connect.");
628     Объявляет — static const FText AutoIntersectionHelp = LOCTEXT("ZoneShapeAutoIntersectionMessage", "Auto Zone Shape Intersection: Hold X and drag zone shape end point close to another shape to create an intersection.");
630     Объявляет — auto DisplaySnapToActorHelpText = [&](const FText& SnapHelpText, double YOffset) { int32 XL; int32 YL; StringSize(GEngine->GetLargeFont(), XL, YL, *SnapHelpText.ToString()); const double DrawPositionX = FMath::FloorToDouble(CanvasRect.Min.X + (CanvasRect.Width() - XL) * 0.5); const double DrawPositionY = CanvasRect.Min.Y + 50.0 + YOffset; Canvas->DrawShadowedString(DrawPositionX, DrawPositionY, *SnapHelpText.ToString(), GEngine->GetLargeFont(), FLinearColor::Yellow); };
639     Если (CanAutoConnect(ShapeComp))
641       Вызывает DisplaySnapToActorHelpText(AutoConnectionHelp, 0.0)
643     Если (CanAutoCreateIntersection(ShapeComp))
645       Вызывает DisplaySnapToActorHelpText(AutoIntersectionHelp, 20.0)
```

<a id="sym-797358"></a>

## FZoneShapeComponentVisualizer::DrawVisualizationHUD::__anone4d798930202

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 631 · function

```
FZoneShapeComponentVisualizer::DrawVisualizationHUD::__anone4d798930202(const FText& SnapHelpText, double YOffset)
```

Лямбда AST · строки 631–638

```
630 Захват лямбды — [&]
632 Объявляет — int32 XL;
633 Объявляет — int32 YL;
634 Вызывает StringSize(GEngine->GetLargeFont(), XL, YL, *SnapHelpText.ToString())
635 Объявляет — const double DrawPositionX = FMath::FloorToDouble(CanvasRect.Min.X + (CanvasRect.Width() - XL) * 0.5);
636 Объявляет — const double DrawPositionY = CanvasRect.Min.Y + 50.0 + YOffset;
637 Вызывает Canvas->DrawShadowedString(DrawPositionX, DrawPositionY, *SnapHelpText.ToString(), GEngine->GetLargeFont(), FLinearColor::Yellow)
```

<a id="sym-797359"></a>

## FZoneShapeComponentVisualizer::ChangeSelectionState

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 652 · function

```
void FZoneShapeComponentVisualizer::ChangeSelectionState(int32 Index,bool bIsCtrlHeld) const
```

AST · строки 652–698

```
654 Вызывает check(SelectionState)
655 Вызывает SelectionState->Modify()
657 Объявляет — TSet<int32>& SelectedPoints = SelectionState->ModifySelectedPoints();
658 Если (Index == INDEX_NONE)
660   Вызывает SelectedPoints.Empty()
661   Вызывает SelectionState->SetLastPointIndexSelected(INDEX_NONE)
663 Иначе
663   Если (!bIsCtrlHeld)
665     Вызывает SelectedPoints.Empty()
666     Вызывает SelectedPoints.Add(Index)
667     Вызывает SelectionState->SetLastPointIndexSelected(Index)
669   Иначе
672     Если (SelectedPoints.Contains(Index))
675       Вызывает SelectedPoints.Remove(Index)
677       Если (SelectionState->GetLastPointIndexSelected() == Index)
679         Если (SelectedPoints.Num() == 0)
682           Вызывает SelectionState->SetLastPointIndexSelected(INDEX_NONE)
684         Иначе
687           Вызывает SelectionState->SetLastPointIndexSelected(*SelectedPoints.CreateConstIterator())
691     Иначе
694       Вызывает SelectedPoints.Add(Index)
695       Вызывает SelectionState->SetLastPointIndexSelected(Index)
```

<a id="sym-797360"></a>

## FZoneShapeComponentVisualizer::UpdateSelectedShapeComponent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 700 · function

```
const UZoneShapeComponent * FZoneShapeComponentVisualizer::UpdateSelectedShapeComponent(const HComponentVisProxy * VisProxy)
```

AST · строки 700–739

```
702 Вызывает check(SelectionState)
703 Объявляет — const UZoneShapeComponent* NewShapeComp = CastChecked<const UZoneShapeComponent>(VisProxy->Component.Get());
704 Вызывает check(NewShapeComp)
706 Объявляет — AActor* OldShapeOwningActor = SelectionState->GetShapePropertyPath().GetParentOwningActor();
707 Объявляет — UZoneShapeComponent* OldShapeComp = GetEditedShapeComponent();
709 Объявляет — const FComponentPropertyPath NewShapePropertyPath(NewShapeComp);
710 Вызывает SelectionState->SetShapePropertyPath(NewShapePropertyPath)
712 Объявляет — AActor* NewShapeOwningActor = NewShapePropertyPath.GetParentOwningActor();
714 Если (NewShapePropertyPath.IsValid())
716   Если (OldShapeOwningActor != NewShapeOwningActor || OldShapeComp != NewShapeComp)
719     Вызывает ChangeSelectionState(INDEX_NONE, false)
720     Вызывает SelectionState->SetSelectedSegmentIndex(INDEX_NONE)
721     Вызывает SelectionState->SetSelectedControlPoint(INDEX_NONE)
722     Вызывает SelectionState->SetSelectedControlPointType(FZoneShapeControlPointType::None)
725   Если (OldShapeComp != NewShapeComp)
727     Записывает в bIsSelectingComponent значение true
728     Вызывает GEditor->SelectNone(/*bNoteSelectionChange*/true, /*bDeselectBSPSurfs*/true)
729     Вызывает GEditor->SelectActor(NewShapeOwningActor, /*bInSelected*/false, /*bNotify*/true)
730     Вызывает GEditor->SelectComponent(const_cast<UZoneShapeComponent*>(NewShapeComp), /*bInSelected*/true, /*bNotify*/true)
731     Записывает в bIsSelectingComponent значение false
734   Возвращает NewShapeComp
736 Вызывает SelectionState->SetShapePropertyPath(FComponentPropertyPath())
738 Возвращает nullptr
```

<a id="sym-797361"></a>

## FZoneShapeComponentVisualizer::GetLastSelectedPointRotation

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 742 · function

```
bool FZoneShapeComponentVisualizer::GetLastSelectedPointRotation(FQuat & OutRotation) const
```

AST · строки 742–758

```
744 Объявляет — bool bResult = false;
745 Если (const UZoneShapeComponent* ShapeComp = GetEditedShapeComponent())
747   Вызывает check(SelectionState)
748   Объявляет — const TConstArrayView<FZoneShapePoint> ShapePoints = ShapeComp->GetPoints();
749   Объявляет — const int32 LastPointIndexSelected = SelectionState->GetLastPointIndexSelected();
750   Если (ShapePoints.IsValidIndex(LastPointIndexSelected))
752     Вызывает check(SelectionState->GetSelectedPoints().Contains(LastPointIndexSelected))
753     Записывает в OutRotation значение ShapeComp->GetComponentTransform().GetRotation() * ShapePoints[LastPointIndexSelected].Rotation.Quaternion()
754     Записывает в bResult значение true
757 Возвращает bResult
```

<a id="sym-797362"></a>

## FZoneShapeComponentVisualizer::VisProxyHandleClick

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 760 · function

```
bool FZoneShapeComponentVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * VisProxy,const FViewportClick & Click)
```

AST · строки 760–872

```
762 Если (VisProxy && VisProxy->Component.IsValid())
764   Если (VisProxy->IsA(HZoneShapePointProxy::StaticGetType()))
767     Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectShapePoint", "Select Shape Point"));
769     Вызывает SelectionState->Modify()
771     Если (UpdateSelectedShapeComponent(VisProxy))
773       Объявляет — const HZoneShapePointProxy* PointProxy = static_cast<HZoneShapePointProxy*>(VisProxy);
775       Объявляет — const TSet<int32>& SelectedPoints = SelectionState->GetSelectedPoints();
776       Если (Click.GetKey() != EKeys::RightMouseButton || !SelectedPoints.Contains(PointProxy->PointIndex))
778         Вызывает ChangeSelectionState(PointProxy->PointIndex, InViewportClient->IsCtrlPressed())
780       Вызывает SelectionState->SetSelectedSegmentIndex(INDEX_NONE)
781       Вызывает SelectionState->SetSelectedControlPoint(INDEX_NONE)
782       Вызывает SelectionState->SetSelectedControlPointType(FZoneShapeControlPointType::None)
784       Если (SelectionState->GetLastPointIndexSelected() == INDEX_NONE)
786         Вызывает SelectionState->SetShapePropertyPath(FComponentPropertyPath())
787         Возвращает false
790       Возвращает true
793   Иначе
793     Если (VisProxy->IsA(HZoneShapeSegmentProxy::StaticGetType()))
796       Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectShapeSegment", "Select Shape Segment"));
797       Вызывает SelectionState->Modify()
799       Если (const UZoneShapeComponent* ShapeComp = UpdateSelectedShapeComponent(VisProxy))
801         Объявляет — const FTransform& LocalToWorld = ShapeComp->GetComponentTransform();
802         Объявляет — const HZoneShapeSegmentProxy* SegmentProxy = static_cast<HZoneShapeSegmentProxy*>(VisProxy);
805         Вызывает ChangeSelectionState(INDEX_NONE, false)
806         Вызывает SelectionState->SetSelectedSegmentIndex(SegmentProxy->SegmentIndex)
807         Вызывает SelectionState->SetSelectedControlPoint(INDEX_NONE)
808         Вызывает SelectionState->SetSelectedControlPointType(FZoneShapeControlPointType::None)
810         Объявляет — const int32 NumPoints = ShapeComp->GetNumPoints();
811         Объявляет — const int32 StartIndex = SegmentProxy->SegmentIndex;
812         Объявляет — const int32 EndIndex = (SegmentProxy->SegmentIndex + 1) % NumPoints;
814         Объявляет — const TConstArrayView<FZoneShapePoint> ShapePoints = ShapeComp->GetPoints();
816         Объявляет — FVector StartPosition(0), StartControlPoint(0), EndControlPoint(0), EndPosition(0);
817         Вызывает UE::ZoneShape::Utilities::GetCubicBezierPointsFromShapeSegment(ShapePoints[StartIndex], ShapePoints[EndIndex], LocalToWorld.ToMatrixWithScale(), StartPosition, StartControlPoint, EndControlPoint, EndPosition)
819         Объявляет — const FVector RaySegStart = Click.GetOrigin();
820         Объявляет — const FVector RaySegEnd = Click.GetOrigin() + Click.GetDirection() * 50000.0f;
822         Объявляет — FVector ClosestPoint;
823         Объявляет — float ClosestT = 0.0f;
825         Вызывает UE::CubicBezier::SegmentClosestPointApproximate(RaySegStart, RaySegEnd, StartPosition, StartControlPoint, EndControlPoint, EndPosition, ClosestPoint, ClosestT)
827         Вызывает SelectionState->SetSelectedSegmentPoint(ClosestPoint)
828         Вызывает SelectionState->SetSelectedSegmentT(ClosestT)
830         Возвращает true
833     Иначе
833       Если (VisProxy->IsA(HZoneShapeControlPointProxy::StaticGetType()))
836         Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectShapeSegment", "Select Shape Segment"));
837         Вызывает SelectionState->Modify()
839         Если (UpdateSelectedShapeComponent(VisProxy))
842           Объявляет — const HZoneShapeControlPointProxy* ControlPointProxy = static_cast<HZoneShapeControlPointProxy*>(VisProxy);
845           Вызывает SelectionState->SetSelectedSegmentIndex(INDEX_NONE)
846           Вызывает SelectionState->SetSelectedControlPoint(ControlPointProxy->PointIndex)
847           Вызывает SelectionState->SetSelectedControlPointType(ControlPointProxy->bInControlPoint ? FZoneShapeControlPointType::In : FZoneShapeControlPointType::Out)
849           Возвращает true
852       Иначе
852         Если (VisProxy->IsA(HZoneShapeVisProxy::StaticGetType()))
855           Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectShape", "Select Shape"));
857           Вызывает SelectionState->Modify()
859           Если (UpdateSelectedShapeComponent(VisProxy))
861             Вызывает ChangeSelectionState(INDEX_NONE, false)
862             Вызывает SelectionState->SetSelectedSegmentIndex(INDEX_NONE)
863             Вызывает SelectionState->SetSelectedControlPoint(INDEX_NONE)
864             Вызывает SelectionState->SetSelectedControlPointType(FZoneShapeControlPointType::None)
866             Возвращает true
871 Возвращает false
```

<a id="sym-797363"></a>

## FZoneShapeComponentVisualizer::GetEditedShapeComponent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 875 · function

```
UZoneShapeComponent * FZoneShapeComponentVisualizer::GetEditedShapeComponent() const
```

AST · строки 875–879

```
877 Вызывает check(SelectionState)
878 Возвращает Cast<UZoneShapeComponent>(SelectionState->GetShapePropertyPath().GetComponent())
```

<a id="sym-797364"></a>

## FZoneShapeComponentVisualizer::GetEditedComponent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 881 · function

```
UActorComponent * FZoneShapeComponentVisualizer::GetEditedComponent() const
```

AST · строки 881–884

```
883 Возвращает Cast<UActorComponent>(GetEditedShapeComponent())
```

<a id="sym-797365"></a>

## FZoneShapeComponentVisualizer::GetWidgetLocation

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 886 · function

```
bool FZoneShapeComponentVisualizer::GetWidgetLocation(const FEditorViewportClient * ViewportClient,FVector & OutLocation) const
```

AST · строки 886–937

```
888 Если (const UZoneShapeComponent* ShapeComp = GetEditedShapeComponent())
890   Вызывает check(SelectionState)
891   Объявляет — const TConstArrayView<FZoneShapePoint> ShapePoints = ShapeComp->GetPoints();
893   Если (SelectionState->GetSelectedControlPoint() != INDEX_NONE)
896     Если (bControlPointPositionCaptured)
898       Записывает в OutLocation значение ShapeComp->GetComponentTransform().TransformPosition(ControlPointPosition)
900     Иначе
902       Вызывает check(SelectionState->GetSelectedControlPoint() < ShapePoints.Num())
903       Объявляет — const FZoneShapePoint& Point = ShapePoints[SelectionState->GetSelectedControlPoint()];
904       Если (SelectionState->GetSelectedControlPointType() == FZoneShapeControlPointType::Out)
906         Записывает в OutLocation значение ShapeComp->GetComponentTransform().TransformPosition(Point.GetOutControlPoint())
908       Иначе
910         Записывает в OutLocation значение ShapeComp->GetComponentTransform().TransformPosition(Point.GetInControlPoint())
914     Возвращает true
916   Иначе
916     Если (SelectionState->GetSelectedSegmentIndex() != INDEX_NONE)
918       Возвращает false
920     Иначе
920       Если (SelectionState->GetLastPointIndexSelected() != INDEX_NONE)
923         Объявляет — const int32 LastPointIndexSelected = SelectionState->GetLastPointIndexSelected();
924         Вызывает check(LastPointIndexSelected >= 0)
925         Если (LastPointIndexSelected < ShapePoints.Num())
927           Вызывает check(SelectionState->GetSelectedPoints().Contains(LastPointIndexSelected))
928           Объявляет — const FZoneShapePoint& Point = ShapePoints[LastPointIndexSelected];
929           Записывает в OutLocation значение ShapeComp->GetComponentTransform().TransformPosition(Point.Position)
930           Обновляет OutLocation операцией += с DuplicateAccumulatedDrag
931           Возвращает true
936 Возвращает false
```

<a id="sym-797366"></a>

## FZoneShapeComponentVisualizer::GetCustomInputCoordinateSystem

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 939 · function

```
bool FZoneShapeComponentVisualizer::GetCustomInputCoordinateSystem(const FEditorViewportClient * ViewportClient,FMatrix & OutMatrix) const
```

AST · строки 939–961

```
941 Объявляет — bool bResult = false;
942 Если (bHasCachedRotation)
944   Записывает в OutMatrix значение FRotationMatrix::Make(CachedRotation)
945   Записывает в bResult значение true
947 Иначе
949   Если (ViewportClient->GetWidgetCoordSystemSpace() == COORD_Local || ViewportClient->GetWidgetMode() == UE::Widget::WM_Rotate)
951     Объявляет — FQuat Rotation = FQuat::Identity;
952     Если (GetLastSelectedPointRotation(Rotation))
954       Записывает в OutMatrix значение FRotationMatrix::Make(Rotation)
955       Записывает в bResult значение true
960 Возвращает bResult
```

<a id="sym-797367"></a>

## FZoneShapeComponentVisualizer::IsVisualizingArchetype

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 963 · function

```
bool FZoneShapeComponentVisualizer::IsVisualizingArchetype() const
```

AST · строки 963–967

```
965 Объявляет — UZoneShapeComponent* ShapeComp = GetEditedShapeComponent();
966 Возвращает (ShapeComp && ShapeComp->GetOwner() && FActorEditorUtils::IsAPreviewOrInactiveActor(ShapeComp->GetOwner()))
```

<a id="sym-797368"></a>

## FZoneShapeComponentVisualizer::IsAnySelectedPointIndexOutOfRange

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 970 · function

```
bool FZoneShapeComponentVisualizer::IsAnySelectedPointIndexOutOfRange(const UZoneShapeComponent & Comp) const
```

AST · строки 970–976

```
972 Вызывает check(SelectionState)
973 Объявляет — const TSet<int32>& SelectedPoints = SelectionState->GetSelectedPoints();
974 Объявляет — const int32 NumPoints = Comp.GetNumPoints();
975 Возвращает Algo::AnyOf(SelectedPoints, [NumPoints](int32 Index) { return Index >= NumPoints; })
```

<a id="sym-797369"></a>

## FZoneShapeComponentVisualizer::IsAnySelectedPointIndexOutOfRange::__anone4d798930302

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 975 · function

```
FZoneShapeComponentVisualizer::IsAnySelectedPointIndexOutOfRange::__anone4d798930302(int32 Index)
```

Лямбда AST · строки 975–975

```
975 Захват лямбды — [NumPoints]
975 Возвращает Index >= NumPoints
```

<a id="sym-797370"></a>

## FZoneShapeComponentVisualizer::IsSinglePointSelected

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 978 · function

```
bool FZoneShapeComponentVisualizer::IsSinglePointSelected() const
```

AST · строки 978–986

```
980 Объявляет — UZoneShapeComponent* ShapeComp = GetEditedShapeComponent();
981 Вызывает check(SelectionState)
982 Объявляет — const TSet<int32>& SelectedPoints = SelectionState->GetSelectedPoints();
983 Возвращает (ShapeComp != nullptr && SelectedPoints.Num() == 1 && SelectionState->GetLastPointIndexSelected() != INDEX_NONE)
```

<a id="sym-797371"></a>

## FZoneShapeComponentVisualizer::HandleInputDelta

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 988 · function

```
bool FZoneShapeComponentVisualizer::HandleInputDelta(FEditorViewportClient * ViewportClient,FViewport * Viewport,FVector & DeltaTranslate,FRotator & DeltaRotate,FVector & DeltaScale)
```

AST · строки 988–1060

```
990 Если (const UZoneShapeComponent* ShapeComp = GetEditedShapeComponent())
992   Вызывает check(SelectionState)
994   Если (IsAnySelectedPointIndexOutOfRange(*ShapeComp))
997     Вызывает EndEditing()
998     Возвращает false
1001   Объявляет — const int32 LastPointIndexSelected = SelectionState->GetLastPointIndexSelected();
1002   Если (SelectionState->GetSelectedControlPoint() != INDEX_NONE)
1004     Возвращает TransformSelectedControlPoint(DeltaTranslate)
1006   Иначе
1006     Если (SelectionState->GetSelectedPoints().Num() > 0)
1008       Если (!ViewportClient->IsAltPressed() && SelectionState->GetSelectedPoints().Num() == 1 && (LastPointIndexSelected == 0 || LastPointIndexSelected == (ShapeComp->GetNumPoints() - 1)))
1013         Записывает в SelectedPointForConnecting значение LastPointIndexSelected
1014         Объявляет — const FZoneShapePoint& DraggedPoint = ShapeComp->GetPoints()[SelectedPointForConnecting];
1016         Ветка препроцессора — #if WITH_EDITOR
1017           Если (ViewportClient->Viewport->KeyState(EKeys::C))
1019             Вызывает DetectCloseByShapeForAutoConnection(ShapeComp, DraggedPoint)
1021           Иначе
1021             Если (ViewportClient->Viewport->KeyState(EKeys::X) && CanAutoCreateIntersection(ShapeComp))
1023               Вызывает DetectCloseByShapeForAutoIntersectionCreation(ShapeComp, DraggedPoint)
1028       Если (ViewportClient->IsAltPressed())
1030         Если (ViewportClient->GetWidgetMode() == UE::Widget::WM_Translate && ViewportClient->GetCurrentWidgetAxis() != EAxisList::None)
1032           Если (bAllowDuplication)
1034             Объявляет — static const float DuplicationDeadZoneSqr = FMath::Square(10.0f);
1036             Обновляет DuplicateAccumulatedDrag операцией += с DeltaTranslate
1037             Если (DuplicateAccumulatedDrag.SizeSquared() >= DuplicationDeadZoneSqr)
1039               Вызывает DuplicatePointForAltDrag(DuplicateAccumulatedDrag)
1040               Записывает в DuplicateAccumulatedDrag значение FVector::ZeroVector
1041               Записывает в bAllowDuplication значение false
1044             Возвращает true
1046           Иначе
1048             Возвращает TransformSelectedPoints(ViewportClient, DeltaTranslate, DeltaRotate, DeltaScale)
1052       Иначе
1054         Возвращает TransformSelectedPoints(ViewportClient, DeltaTranslate, DeltaRotate, DeltaScale)
1059 Возвращает false
```

<a id="sym-797372"></a>

## FZoneShapeComponentVisualizer::DetectCloseByShapeForAutoConnection

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 1062 · function

```
void FZoneShapeComponentVisualizer::DetectCloseByShapeForAutoConnection(const UZoneShapeComponent * ShapeComp,const FZoneShapePoint & DraggedPoint)
```

AST · строки 1062–1152

```
1064 Вызывает ClearAutoConnectingStatus()
1065 Записывает в bIsAutoConnecting значение true
1067 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
1068 Если (!ZoneGraphSettings)
1070   Завершает вызов без значения
1072 Объявляет — UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(ShapeComp->GetWorld());
1073 Если (!ZoneGraph)
1075   Завершает вызов без значения
1078 Объявляет — const FZoneShapeConnector* SourceConnector = ShapeComp->GetShapeConnectorByPointIndex(SelectedPointForConnecting);
1079 Если (!SourceConnector)
1081   Завершает вызов без значения
1084 Объявляет — const FZoneGraphBuildSettings& BuildSettings = ZoneGraphSettings->GetBuildSettings();
1085 Объявляет — const TArray<FZoneGraphBuilderRegisteredComponent>& RegisteredShapeComponents = ZoneGraph->GetBuilder().GetRegisteredZoneShapeComponents();
1087 Объявляет — const FTransform& SourceTransform = ShapeComp->GetComponentTransform();
1088 Объявляет — const FVector SourceWorldPosition = SourceTransform.TransformPosition(SourceConnector->Position);
1089 Объявляет — const FVector DraggedPointWorldPosition = SourceTransform.TransformPosition(DraggedPoint.Position);
1091 Объявляет — TArray<uint32> QueryResults;
1092 Объявляет — const FBox Bounds = FBox::BuildAABB(DraggedPointWorldPosition, FVector(BuildSettings.DragEndpointAutoConnectRange));
1093 Вызывает ZoneGraph->GetBuilder().QueryHashGrid(Bounds, QueryResults)
1095 Объявляет — double ShortestDistance = BuildSettings.DragEndpointAutoConnectRange;
1096 Перебор — for (const uint32 ComponentIndex : QueryResults)
1098   Вызывает check(RegisteredShapeComponents.IsValidIndex(int32(ComponentIndex)))
1099   Объявляет — const UZoneShapeComponent* DestShapeComp = RegisteredShapeComponents[ComponentIndex].Component;
1100   Если (!DestShapeComp || DestShapeComp == ShapeComp || ShapeComp->GetComponentLevel() != DestShapeComp->GetComponentLevel())
1104     Переходит к следующей итерации — continue;
1107   Объявляет — const FTransform& DestTransform = DestShapeComp->GetComponentTransform();
1108   Объявляет — TConstArrayView<FZoneShapeConnector> DestConnectors = DestShapeComp->GetShapeConnectors();
1109   Объявляет — TConstArrayView<FZoneShapeConnection> DestConnections = DestShapeComp->GetConnectedShapes();
1111   Цикл — for (int32 ConIndex = 0; ConIndex < DestConnectors.Num(); ConIndex++)
1113     Объявляет — const FZoneShapeConnector& DestConnector = DestConnectors[ConIndex];
1114     Если (SourceConnector == &DestConnector || SourceConnector->LaneProfile != DestConnector.LaneProfile)
1117       Переходит к следующей итерации — continue;
1117       Операция — ;
1120     Объявляет — const bool bOccupied = ConIndex < DestConnections.Num() && DestConnections[ConIndex].ShapeComponent.IsValid();
1121     Если (bOccupied)
1123       Переходит к следующей итерации — continue;
1127     Объявляет — const FZoneLaneProfile* LaneProfile = ZoneGraphSettings->GetLaneProfileByRef(SourceConnector->LaneProfile);
1128     Если (LaneProfile && (LaneProfile->IsSymmetrical() || SourceConnector->bReverseLaneProfile != DestConnector.bReverseLaneProfile))
1131       Объявляет — const FVector DestWorldPosition = DestTransform.TransformPosition(DestConnector.Position);
1132       Объявляет — const double Distance = FVector::Dist(SourceWorldPosition, DestWorldPosition);
1134       Если (Distance < BuildSettings.DragEndpointAutoConnectRange)
1136         Объявляет — const FVector DestWorldNormal = DestTransform.TransformVector(DestConnector.Normal);
1137         Объявляет — const FVector DestWorldUp = DestTransform.TransformVector(DestConnector.Up);
1138         Объявляет — const int32 InfoIndex = AutoConnectState.DestShapeConnectorInfos.Add({ DestWorldPosition, DestWorldNormal, DestWorldUp });
1140         Если (Distance < ShortestDistance)
1142           Записывает в ShortestDistance значение Distance
1143           Записывает в AutoConnectState.ClosestShapeConnectorInfoIndex значение InfoIndex
1144           Записывает в AutoConnectState.NearestPointWorldPosition значение DestWorldPosition
1145           Записывает в AutoConnectState.NearestPointWorldNormal значение DestWorldNormal
```

<a id="sym-797373"></a>

## FZoneShapeComponentVisualizer::DetectCloseByShapeForAutoIntersectionCreation

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 1154 · function

```
void FZoneShapeComponentVisualizer::DetectCloseByShapeForAutoIntersectionCreation(const UZoneShapeComponent * ShapeComp,const FZoneShapePoint & DraggedPoint)
```

AST · строки 1154–1334

```
1156 Вызывает ClearAutoIntersectionStatus()
1157 Записывает в bIsCreatingIntersection значение true
1159 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
1160 Если (!ZoneGraphSettings)
1162   Завершает вызов без значения
1164 Объявляет — UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(ShapeComp->GetWorld());
1165 Если (!ZoneGraph)
1167   Завершает вызов без значения
1170 Объявляет — const FZoneGraphBuildSettings& BuildSettings = ZoneGraphSettings->GetBuildSettings();
1171 Объявляет — const TArray<FZoneGraphBuilderRegisteredComponent>& RegisteredShapeComponents = ZoneGraph->GetBuilder().GetRegisteredZoneShapeComponents();
1173 Объявляет — const FTransform& SourceTransform = ShapeComp->GetComponentTransform();
1174 Объявляет — FVector DraggedPointWorldPosition = SourceTransform.TransformPosition(DraggedPoint.Position);
1176 Объявляет — TArray<uint32> QueryResults;
1177 Объявляет — const FBox Bounds = FBox::BuildAABB(DraggedPointWorldPosition, FVector(BuildSettings.DragEndpointAutoIntersectionRange));
1178 Вызывает ZoneGraph->GetBuilder().QueryHashGrid(Bounds, QueryResults)
1180 Объявляет — double ClosestDistanceToSegment = std::numeric_limits<double>::infinity();
1181 Перебор — for (uint32 ComponentIndex : QueryResults)
1183   Вызывает check(RegisteredShapeComponents.IsValidIndex(int32(ComponentIndex)))
1184   Объявляет — UZoneShapeComponent* DestShapeComp = RegisteredShapeComponents[ComponentIndex].Component;
1185   Если (!DestShapeComp || DestShapeComp == ShapeComp || ShapeComp->GetComponentLevel() != DestShapeComp->GetComponentLevel())
1189     Переходит к следующей итерации — continue;
1192   Объявляет — const FTransform& DestTransform = DestShapeComp->GetComponentTransform();
1193   Объявляет — TConstArrayView<FZoneShapePoint> DestPoints = DestShapeComp->GetPoints();
1195   Объявляет — FVector DraggedPointRelativePosition = DestTransform.InverseTransformPosition(DraggedPointWorldPosition);
1197   Если (DestShapeComp->GetShapeType() == FZoneShapeType::Spline)
1200     Объявляет — const FZoneLaneProfile* LaneProfile = ZoneGraphSettings->GetLaneProfileByRef(DestShapeComp->GetCommonLaneProfile());
1201     Объявляет — const double HalfLanesTotalWidth = LaneProfile ? LaneProfile->GetLanesTotalWidth() * 0.5 : 0.0;
1204     Цикл — for (int32 Index = 0; Index < DestPoints.Num() - 1; Index++)
1206       Объявляет — const FZoneShapePoint& CurrPoint = DestPoints[Index];
1207       Объявляет — const FZoneShapePoint& NextPoint = DestPoints[Index + 1];
1209       Объявляет — FVector ClosestPoint;
1210       Объявляет — float ClosestT = 0.0f;
1211       Вызывает UE::CubicBezier::ClosestPointApproximate( DraggedPointRelativePosition, CurrPoint.Position, CurrPoint.GetOutControlPoint(), NextPoint.Position, NextPoint.GetInControlPoint(), ClosestPoint, ClosestT)
1220       Объявляет — const double Dist = FVector::Dist(DraggedPointRelativePosition, ClosestPoint);
1221       Если (Dist < (BuildSettings.DragEndpointAutoIntersectionRange + HalfLanesTotalWidth) && Dist < ClosestDistanceToSegment)
1224         Записывает в ClosestDistanceToSegment значение Dist
1225         Записывает в CreateIntersectionState.WeakTargetShapeComponent значение DestShapeComp
1226         Записывает в CreateIntersectionState.OverlappingSegmentIndex значение Index
1227         Записывает в CreateIntersectionState.OverlappingSegmentT значение ClosestT
1228         Записывает в CreateIntersectionState.PreviewLocation значение DestTransform.TransformPosition(ClosestPoint)
1232   Иначе
1237     Объявляет — TArray<FZoneLaneProfile> PolyLaneProfiles;
1238     Вызывает DestShapeComp->GetPolygonLaneProfiles(PolyLaneProfiles)
1239     Вызывает check(DestPoints.Num() == PolyLaneProfiles.Num())
1241     Объявляет — int32 PrevLaneProfilePointIndex = INDEX_NONE;
1242     Если (!DestPoints.IsEmpty() && DestPoints.Last().Type == FZoneShapePointType::LaneProfile)
1244       Записывает в PrevLaneProfilePointIndex значение DestPoints.Num() - 1
1247     Цикл — for (int32 Index = 0; Index < DestPoints.Num(); Index++)
1249       Объявляет — const FZoneShapePoint& CurrPoint = DestPoints[Index];
1250       Если (CurrPoint.Type == FZoneShapePointType::LaneProfile)
1252         Если (PrevLaneProfilePointIndex != INDEX_NONE)
1254           Объявляет — const FZoneShapePoint& PrevPoint = DestPoints[PrevLaneProfilePointIndex];
1255           Объявляет — const FVector ClosestPoint = FMath::ClosestPointOnSegment(DraggedPointRelativePosition, PrevPoint.Position, CurrPoint.Position);
1257           Объявляет — const double PrevHalfLanesTotalWidth = PolyLaneProfiles[PrevLaneProfilePointIndex].GetLanesTotalWidth();
1258           Объявляет — const double CurrHalfLanesTotalWidth = PolyLaneProfiles[Index].GetLanesTotalWidth();
1259           Объявляет — const double HalfLanesTotalWidth = FMath::Min(PrevHalfLanesTotalWidth, CurrHalfLanesTotalWidth) * 0.5;
1261           Объявляет — const double Dist = FVector::Dist(DraggedPointRelativePosition, ClosestPoint);
1262           Если (Dist < (BuildSettings.DragEndpointAutoIntersectionRange + HalfLanesTotalWidth) && Dist < ClosestDistanceToSegment)
1265             Записывает в ClosestDistanceToSegment значение Dist
1266             Записывает в CreateIntersectionState.WeakTargetShapeComponent значение DestShapeComp
1267             Записывает в CreateIntersectionState.OverlappingSegmentIndex значение -1
1268             Записывает в CreateIntersectionState.OverlappingSegmentT значение 0.0
1269             Записывает в CreateIntersectionState.PreviewLocation значение DestTransform.TransformPosition(ClosestPoint)
1272         Записывает в PrevLaneProfilePointIndex значение Index
1279 Если (UZoneShapeComponent* TargetShapeComponent = CreateIntersectionState.WeakTargetShapeComponent.Get())
1281   Объявляет — const FTransform& TargetShapeCompTransform = TargetShapeComponent->GetComponentTransform();
1282   Записывает в CreateIntersectionState.ClosePointIndex значение INDEX_NONE
1284   Объявляет — TArray<FZoneShapePoint>& TargetShapePoints = TargetShapeComponent->GetMutablePoints();
1285   Объявляет — const int32 NumPoints = TargetShapePoints.Num();
1287   Объявляет — TConstArrayView<FZoneShapeConnector> DestConnectors = TargetShapeComponent->GetShapeConnectors();
1288   Объявляет — TConstArrayView<FZoneShapeConnection> DestConnections = TargetShapeComponent->GetConnectedShapes();
1290   Объявляет — static const double SnapToleranceSqr = FMath::Square(BuildSettings.SnapAutoIntersectionToClosestPointTolerance);
1291   Объявляет — double ShortestDistanceSqr = SnapToleranceSqr;
1293   Цикл — for (int32 PointIndex = 0; PointIndex < NumPoints; PointIndex++)
1295     Объявляет — const FZoneShapePoint& CurrTargetPoint = TargetShapePoints[PointIndex];
1298     Если (TargetShapeComponent->GetShapeType() == FZoneShapeType::Polygon && CurrTargetPoint.Type != FZoneShapePointType::LaneProfile)
1301       Переходит к следующей итерации — continue;
1305     Объявляет — bool bOccupied = false;
1306     Цикл — for (int ConIndex = 0; ConIndex < DestConnectors.Num(); ConIndex++)
1308       Если (DestConnectors[ConIndex].PointIndex == PointIndex)
1310         Записывает в bOccupied значение ConIndex < DestConnections.Num() && DestConnections[ConIndex].ShapeComponent.IsValid()
1311         Если (bOccupied)
1313           Выходит из ближайшего цикла или switch — break;
1317     Если (bOccupied)
1319       Переходит к следующей итерации — continue;
1322     Объявляет — const FVector TargetPointWorldPosition = TargetShapeCompTransform.TransformPosition(CurrTargetPoint.Position);
1323     Объявляет — const double DistSqr = FVector::DistSquared(DraggedPointWorldPosition, TargetPointWorldPosition);
1325     Если (DistSqr < SnapToleranceSqr && DistSqr < ShortestDistanceSqr)
1328       Записывает в ShortestDistanceSqr значение DistSqr
1329       Записывает в CreateIntersectionState.ClosePointIndex значение PointIndex
1330       Записывает в CreateIntersectionState.PreviewLocation значение TargetPointWorldPosition
```

<a id="sym-797374"></a>

## FZoneShapeComponentVisualizer::TransformSelectedControlPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 1336 · function

```
bool FZoneShapeComponentVisualizer::TransformSelectedControlPoint(const FVector & DeltaTranslate)
```

AST · строки 1336–1396

```
1338 Если (UZoneShapeComponent* ShapeComp = GetEditedShapeComponent())
1340   Вызывает check(SelectionState)
1341   Вызывает check(SelectionState->GetSelectedControlPoint() != INDEX_NONE)
1343   Объявляет — TArray<FZoneShapePoint>& ShapePoints = ShapeComp->GetMutablePoints();
1344   Объявляет — const int32 NumPoints = ShapePoints.Num();
1345   Вызывает check(SelectionState->GetSelectedControlPoint() < NumPoints)
1347   Если (!DeltaTranslate.IsZero())
1349     Вызывает ShapeComp->Modify()
1351     Если (!bControlPointPositionCaptured)
1355       Записывает в bControlPointPositionCaptured значение true
1357       Объявляет — const FZoneShapePoint& EditedPoint = ShapePoints[SelectionState->GetSelectedControlPoint()];
1358       Если (EditedPoint.Type == FZoneShapePointType::Bezier || EditedPoint.Type == FZoneShapePointType::LaneProfile)
1360         Если (SelectionState->GetSelectedControlPointType() == FZoneShapeControlPointType::Out)
1362           Записывает в ControlPointPosition значение EditedPoint.GetOutControlPoint()
1364         Иначе
1366           Записывает в ControlPointPosition значение EditedPoint.GetInControlPoint()
1371     Обновляет ControlPointPosition операцией += с ShapeComp->GetComponentTransform().InverseTransformVector(DeltaTranslate)
1373     Объявляет — FZoneShapePoint& EditedPoint = ShapePoints[SelectionState->GetSelectedControlPoint()];
1375     Если (EditedPoint.Type == FZoneShapePointType::Bezier || EditedPoint.Type == FZoneShapePointType::LaneProfile)
1378       Если (SelectionState->GetSelectedControlPointType() == FZoneShapeControlPointType::Out)
1380         Вызывает EditedPoint.SetOutControlPoint(ControlPointPosition)
1382       Иначе
1384         Вызывает EditedPoint.SetInControlPoint(ControlPointPosition)
1389   Вызывает ShapeComp->UpdateShape()
1390   Вызывает NotifyPropertyModified(ShapeComp, ShapePointsProperty)
1392   Возвращает true
1395 Возвращает false
```

<a id="sym-797375"></a>

## FZoneShapeComponentVisualizer::TransformSelectedPoints

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 1398 · function

```
bool FZoneShapeComponentVisualizer::TransformSelectedPoints(const FEditorViewportClient * ViewportClient,const FVector & DeltaTranslate,const FRotator & DeltaRotate,const FVector & DeltaScale) const
```

AST · строки 1398–1453

```
1400 Если (UZoneShapeComponent* ShapeComp = GetEditedShapeComponent())
1402   Вызывает check(SelectionState)
1403   Объявляет — TArray<FZoneShapePoint>& ShapePoints = ShapeComp->GetMutablePoints();
1404   Объявляет — const int32 NumPoints = ShapePoints.Num();
1405   Вызывает check(SelectionState->GetLastPointIndexSelected() != INDEX_NONE)
1406   Вызывает check(SelectionState->GetLastPointIndexSelected() >= 0)
1407   Вызывает check(SelectionState->GetLastPointIndexSelected() < NumPoints)
1408   Объявляет — const TSet<int32>& SelectedPoints = SelectionState->GetSelectedPoints();
1409   Объявляет — const int32 LastPointIndexSelected = SelectionState->GetLastPointIndexSelected();
1410   Вызывает check(SelectedPoints.Num() > 0)
1411   Вызывает check(SelectedPoints.Contains(LastPointIndexSelected))
1413   Вызывает ShapeComp->Modify()
1415   Перебор — for (const int32 SelectedIndex : SelectedPoints)
1417     Вызывает check(SelectedIndex >= 0)
1418     Вызывает check(SelectedIndex < NumPoints)
1420     Объявляет — FZoneShapePoint& EditedPoint = ShapePoints[SelectedIndex];
1422     Если (!DeltaTranslate.IsZero())
1424       Объявляет — const FVector LocalDelta = ShapeComp->GetComponentTransform().InverseTransformVector(DeltaTranslate);
1425       Обновляет EditedPoint.Position операцией += с LocalDelta
1428     Если (!DeltaRotate.IsZero())
1430       Объявляет — FQuat NewRot = ShapeComp->GetComponentTransform().GetRotation() * EditedPoint.Rotation.Quaternion();
1431       Записывает в NewRot значение DeltaRotate.Quaternion() * NewRot
1432       Записывает в NewRot значение ShapeComp->GetComponentTransform().GetRotation().Inverse() * NewRot
1433       Записывает в EditedPoint.Rotation значение NewRot.Rotator()
1436     Если (DeltaScale.X != 0.0f)
1438       Если (EditedPoint.Type == FZoneShapePointType::Bezier)
1440         Обновляет EditedPoint.TangentLength операцией *= с (1.0f + DeltaScale.X)
1445   Вызывает ShapeComp->UpdateShape()
1446   Вызывает NotifyPropertyModified(ShapeComp, ShapePointsProperty)
1447   Вызывает GEditor->RedrawLevelEditingViewports(true)
1449   Возвращает true
1452 Возвращает false
```

<a id="sym-797376"></a>

## FZoneShapeComponentVisualizer::HandleInputKey

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 1455 · function

```
bool FZoneShapeComponentVisualizer::HandleInputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

AST · строки 1455–1596

```
1457 Объявляет — bool bHandled = false;
1459 Объявляет — UZoneShapeComponent* ShapeComp = GetEditedShapeComponent();
1460 Если (!ShapeComp)
1462   Возвращает false
1465 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
1466 Если (!ZoneGraphSettings)
1468   Возвращает false
1470 Объявляет — const FZoneGraphBuildSettings& BuildSettings = ZoneGraphSettings->GetBuildSettings();
1472 Если (IsAnySelectedPointIndexOutOfRange(*ShapeComp))
1475   Вызывает EndEditing()
1476   Возвращает false
1479 Если (Key == EKeys::LeftMouseButton && Event == IE_Released)
1482   Записывает в bAllowDuplication значение true
1483   Записывает в DuplicateAccumulatedDrag значение FVector::ZeroVector
1485   Записывает в bControlPointPositionCaptured значение false
1486   Записывает в ControlPointPosition значение FVector::ZeroVector
1488   Записывает в bHasCachedRotation значение false
1489   Записывает в CachedRotation значение FQuat::Identity
1491   Объявляет — TArray<FZoneShapePoint>& ShapePoints = ShapeComp->GetMutablePoints();
1492   Если (ShapePoints.IsValidIndex(SelectedPointForConnecting))
1494     Если (bIsAutoConnecting)
1496       Объявляет — const FZoneLaneProfile* LaneProfile = ZoneGraphSettings->GetLaneProfileByRef(ShapeComp->GetCommonLaneProfile());
1497       Объявляет — double HalfLanesTotalWidth = LaneProfile ? LaneProfile->GetLanesTotalWidth() * 0.5 : 0.0;
1499       Объявляет — FZoneShapePoint& DraggedPoint = ShapePoints[SelectedPointForConnecting];
1500       Объявляет — const FZoneShapeConnector* SourceConnector = ShapeComp->GetShapeConnectorByPointIndex(SelectedPointForConnecting);
1502       Если (SourceConnector && AutoConnectState.ClosestShapeConnectorInfoIndex != INDEX_NONE)
1504         Объявляет — const FTransform& SourceTransform = ShapeComp->GetComponentTransform();
1505         Объявляет — const FVector SourceWorldNormal = SourceTransform.TransformVector(SourceConnector->Normal);
1507         Объявляет — const double ConnectionSnapAngleCos = FMath::Cos(FMath::DegreesToRadians(BuildSettings.ConnectionSnapAngle));
1509         Вызывает UE::ZoneGraph::Editor::Private::SnapConnect( ShapeComp, DraggedPoint, SourceTransform, SourceWorldNormal, AutoConnectState.NearestPointWorldPosition, AutoConnectState.NearestPointWorldNormal, ConnectionSnapAngleCos, HalfLanesTotalWidth)
1521     Если (bIsCreatingIntersection)
1523       Вызывает CreateIntersection(ShapeComp)
1527   Вызывает ClearAutoConnectingStatus()
1528   Вызывает ClearAutoIntersectionStatus()
1531 Если (Key == EKeys::C && Event == IE_Released)
1533   Вызывает ClearAutoConnectingStatus()
1536 Если (Key == EKeys::X && Event == IE_Released)
1538   Вызывает ClearAutoIntersectionStatus()
1541 Если (Key == EKeys::LeftMouseButton && Event == IE_Pressed)
1543   Записывает в bHasCachedRotation значение false
1544   Записывает в CachedRotation значение FQuat::Identity
1547   Если (ViewportClient->GetWidgetCoordSystemSpace() == COORD_Local || ViewportClient->GetWidgetMode() == UE::Widget::WM_Rotate)
1549     Записывает в bHasCachedRotation значение GetLastSelectedPointRotation(CachedRotation)
1553 Если (Event == IE_Pressed)
1555   Объявляет — const int32 SelectedIndex = SelectionState->GetLastPointIndexSelected();
1558   Если (ShapeComp && Key == EKeys::LeftMouseButton && Viewport->KeyState(EKeys::V) && SelectedIndex != INDEX_NONE)
1561     Объявляет — UWorld* World = ViewportClient->GetWorld();
1562     Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamilyContext::ConstructionValues(ViewportClient->Viewport, ViewportClient->GetScene(), ViewportClient->EngineShowFlags) .SetRealtimeUpdate(ViewportClient->IsRealtime()));
1564     Объявляет — FSceneView* View = ViewportClient->CalcSceneView(&ViewFamily);
1565     Объявляет — int32 MouseX = ViewportClient->Viewport->GetMouseX();
1566     Объявляет — int32 MouseY = ViewportClient->Viewport->GetMouseY();
1567     Объявляет — FViewportCursorLocation MouseViewportRay(View, ViewportClient, MouseX, MouseY);
1568     Объявляет — FVector MouseViewportRayDirection = MouseViewportRay.GetDirection();
1570     Объявляет — FVector Start = MouseViewportRay.GetOrigin();
1571     Объявляет — FVector End = Start + WORLD_MAX * MouseViewportRayDirection;
1572     Если (ViewportClient->IsOrtho())
1574       Обновляет Start операцией -= с WORLD_MAX * MouseViewportRayDirection
1576     Объявляет — FHitResult Hit;
1577     Объявляет — FCollisionQueryParams QueryParams;
1578     Записывает в QueryParams.bTraceComplex значение true
1579     Если (World->LineTraceSingleByChannel(Hit, Start, End, ECollisionChannel::ECC_WorldStatic, QueryParams))
1582       Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddShapePointAndSnap", "Add Shape Point And Snap To Floor"));
1583       Вызывает AddSegment(Hit.Location, SelectedIndex, ShapeComp)
1585     Иначе
1587       Вызывает UE_LOGF(LogZoneShapeComponentVisualizer, Warning, "No hit found on click.")
1589     Возвращает true
1592   Записывает в bHandled значение ShapeComponentVisualizerActions->ProcessCommandBindings(Key, FSlateApplication::Get().GetModifierKeys(), false)
1595 Возвращает bHandled
```

<a id="sym-797377"></a>

## FZoneShapeComponentVisualizer::HandleBoxSelect

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 1598 · function

```
bool FZoneShapeComponentVisualizer::HandleBoxSelect(const FBox & InBox,FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 1598–1632

```
1600 Объявляет — const FScopedTransaction Transaction(LOCTEXT("HandleBoxSelect", "Box Select Shape Points"));
1601 Вызывает check(SelectionState)
1602 Вызывает SelectionState->Modify()
1604 Если (const UZoneShapeComponent* ShapeComp = GetEditedShapeComponent())
1606   Объявляет — bool bSelectionChanged = false;
1608   Объявляет — const TConstArrayView<FZoneShapePoint> ShapePoints = ShapeComp->GetPoints();
1609   Объявляет — const int32 NumPoints = ShapePoints.Num();
1610   Объявляет — const FTransform& LocalToWorld = ShapeComp->GetComponentTransform();
1613   Цикл — for (int32 Idx = 0; Idx < NumPoints; Idx++)
1615     Объявляет — const FVector WorldPos = LocalToWorld.TransformPosition(ShapePoints[Idx].Position);
1616     Если (InBox.IsInside(WorldPos))
1618       Вызывает ChangeSelectionState(Idx, true)
1619       Записывает в bSelectionChanged значение true
1623   Если (bSelectionChanged)
1625     Вызывает SelectionState->SetSelectedSegmentIndex(INDEX_NONE)
1626     Вызывает SelectionState->SetSelectedControlPoint(INDEX_NONE)
1627     Вызывает SelectionState->SetSelectedControlPointType(FZoneShapeControlPointType::None)
1631 Возвращает true
```

<a id="sym-797378"></a>

## FZoneShapeComponentVisualizer::HandleFrustumSelect

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 1634 · function

```
bool FZoneShapeComponentVisualizer::HandleFrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 1634–1668

```
1636 Объявляет — const FScopedTransaction Transaction(LOCTEXT("HandleFrustumSelect", "Frustum Select Shape Points"));
1637 Вызывает check(SelectionState)
1638 Вызывает SelectionState->Modify()
1640 Если (const UZoneShapeComponent* ShapeComp = GetEditedShapeComponent())
1642   Объявляет — bool bSelectionChanged = false;
1644   Объявляет — const TConstArrayView<FZoneShapePoint> ShapePoints = ShapeComp->GetPoints();
1645   Объявляет — const int32 NumPoints = ShapePoints.Num();
1646   Объявляет — const FTransform& LocalToWorld = ShapeComp->GetComponentTransform();
1649   Цикл — for (int32 Idx = 0; Idx < NumPoints; Idx++)
1651     Объявляет — const FVector WorldPos = LocalToWorld.TransformPosition(ShapePoints[Idx].Position);
1652     Если (InFrustum.IntersectPoint(WorldPos))
1654       Вызывает ChangeSelectionState(Idx, true)
1655       Записывает в bSelectionChanged значение true
1659   Если (bSelectionChanged)
1661     Вызывает SelectionState->SetSelectedSegmentIndex(INDEX_NONE)
1662     Вызывает SelectionState->SetSelectedControlPoint(INDEX_NONE)
1663     Вызывает SelectionState->SetSelectedControlPointType(FZoneShapeControlPointType::None)
1667 Возвращает true
```

<a id="sym-797379"></a>

## FZoneShapeComponentVisualizer::HasFocusOnSelectionBoundingBox

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 1670 · function

```
bool FZoneShapeComponentVisualizer::HasFocusOnSelectionBoundingBox(FBox & OutBoundingBox)
```

AST · строки 1670–1700

```
1672 Вызывает OutBoundingBox.Init()
1674 Если (const UZoneShapeComponent* ShapeComp = GetEditedShapeComponent())
1676   Вызывает check(SelectionState)
1677   Объявляет — const TSet<int32>& SelectedPoints = SelectionState->GetSelectedPoints();
1679   Если (SelectedPoints.Num() > 0)
1681     Объявляет — const TConstArrayView<FZoneShapePoint> ShapePoints = ShapeComp->GetPoints();
1682     Объявляет — const int32 NumPoints = ShapePoints.Num();
1683     Объявляет — const FTransform& LocalToWorld = ShapeComp->GetComponentTransform();
1686     Перебор — for (const int32 Idx : SelectedPoints)
1688       Вызывает check(Idx >= 0)
1689       Вызывает check(Idx < NumPoints)
1690       Объявляет — const FVector WorldPos = LocalToWorld.TransformPosition(ShapePoints[Idx].Position);
1691       Обновляет OutBoundingBox операцией += с WorldPos
1694     Записывает в OutBoundingBox значение OutBoundingBox.ExpandBy(50.f)
1695     Возвращает true
1699 Возвращает false
```

<a id="sym-797380"></a>

## FZoneShapeComponentVisualizer::HandleSnapTo

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 1702 · function

```
bool FZoneShapeComponentVisualizer::HandleSnapTo(const bool bInAlign,const bool bInUseLineTrace,const bool bInUseBounds,const bool bInUsePivot,AActor * InDestination)
```

AST · строки 1702–1780

```
1705 Если (bInUsePivot || bInUseBounds || InDestination)
1707   Возвращает false
1711 Если (UZoneShapeComponent* ShapeComp = GetEditedShapeComponent())
1713   Вызывает check(SelectionState)
1714   Объявляет — const TSet<int32>& SelectedPoints = SelectionState->GetSelectedPoints();
1715   Если (SelectedPoints.Num() > 0)
1717     Объявляет — TArray<FZoneShapePoint>& ShapePoints = ShapeComp->GetMutablePoints();
1718     Объявляет — const int32 NumPoints = ShapePoints.Num();
1720     Вызывает check(SelectionState->GetLastPointIndexSelected() != INDEX_NONE)
1721     Вызывает check(SelectionState->GetLastPointIndexSelected() >= 0)
1722     Вызывает check(SelectionState->GetLastPointIndexSelected() < NumPoints)
1723     Вызывает check(SelectedPoints.Contains(SelectionState->GetLastPointIndexSelected()))
1725     Вызывает ShapeComp->Modify()
1727     Объявляет — bool bMovedKey = false;
1730     Перебор — for (int32 Idx : SelectedPoints)
1732       Вызывает check(Idx >= 0)
1733       Вызывает check(Idx < NumPoints)
1735       Объявляет — FVector Direction = FVector(0.f, 0.f, -1.f);
1737       Объявляет — FZoneShapePoint& EditedPoint = ShapePoints[Idx];
1739       Объявляет — FHitResult Hit(1.0f);
1740       Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(MoveShapePointToTrace), true);
1743       Объявляет — const FVector CurrentWorldPos = ShapeComp->GetComponentTransform().TransformPosition(EditedPoint.Position);
1745       Если (ShapeComp->GetWorld()->LineTraceSingleByChannel(Hit, CurrentWorldPos, CurrentWorldPos + Direction * WORLD_MAX, ECC_WorldStatic, Params))
1748         Записывает в EditedPoint.Position значение ShapeComp->GetComponentTransform().InverseTransformPosition(Hit.Location)
1750         Если (bInAlign && EditedPoint.Type == FZoneShapePointType::Bezier)
1753           Объявляет — FQuat DeltaRotate = FQuat::FindBetweenNormals(FVector::UpVector, Hit.Normal);
1756           Объявляет — const FVector WorldPosition = ShapeComp->GetComponentTransform().TransformPosition(EditedPoint.Position);
1757           Объявляет — const FVector WorldInControlPoint = ShapeComp->GetComponentTransform().TransformPosition(EditedPoint.GetInControlPoint());
1758           Объявляет — const FVector WorldTangent = WorldInControlPoint - WorldPosition;
1759           Объявляет — FVector NewTangent = DeltaRotate.RotateVector(WorldTangent);
1760           Записывает в NewTangent значение ShapeComp->GetComponentTransform().InverseTransformVector(NewTangent)
1761           Вызывает EditedPoint.SetInControlPoint(EditedPoint.Position + NewTangent)
1764         Записывает в bMovedKey значение true
1768     Если (bMovedKey)
1770       Вызывает ShapeComp->UpdateShape()
1771       Вызывает NotifyPropertyModified(ShapeComp, ShapePointsProperty)
1772       Вызывает GEditor->RedrawLevelEditingViewports(true)
1775     Возвращает true
1779 Возвращает false
```

<a id="sym-797381"></a>

## FZoneShapeComponentVisualizer::EndEditing

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 1782 · function

```
void FZoneShapeComponentVisualizer::EndEditing()
```

AST · строки 1782–1806

```
1785 Если (GIsTransacting)
1787   Завершает вызов без значения
1791 Если (bIsSelectingComponent)
1793   Завершает вызов без значения
1796 Вызывает check(SelectionState)
1797 Вызывает SelectionState->Modify()
1798 Если (GetEditedShapeComponent())
1800   Вызывает ChangeSelectionState(INDEX_NONE, false)
1801   Вызывает SelectionState->SetSelectedSegmentIndex(INDEX_NONE)
1802   Вызывает SelectionState->SetSelectedControlPoint(INDEX_NONE)
1803   Вызывает SelectionState->SetSelectedControlPointType(FZoneShapeControlPointType::None)
1805 Вызывает SelectionState->SetShapePropertyPath(FComponentPropertyPath())
```

<a id="sym-797382"></a>

## FZoneShapeComponentVisualizer::OnDuplicatePoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 1808 · function

```
void FZoneShapeComponentVisualizer::OnDuplicatePoint() const
```

Передаёт управление DuplicateSelectedPoints без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1808–1811

```
1810 Вызывает DuplicateSelectedPoints()
```

<a id="sym-797383"></a>

## FZoneShapeComponentVisualizer::CanAddPointToSegment

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 1813 · function

```
bool FZoneShapeComponentVisualizer::CanAddPointToSegment() const
```

AST · строки 1813–1822

```
1815 Если (const UZoneShapeComponent* ShapeComp = GetEditedShapeComponent())
1817   Вызывает check(SelectionState)
1818   Объявляет — const int32 SelectedSegmentIndex = SelectionState->GetSelectedSegmentIndex();
1819   Возвращает (SelectedSegmentIndex != INDEX_NONE && SelectedSegmentIndex >= 0 && SelectedSegmentIndex < ShapeComp->GetNumPoints())
1821 Возвращает false
```

<a id="sym-797384"></a>

## FZoneShapeComponentVisualizer::OnAddPointToSegment

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 1824 · function

```
void FZoneShapeComponentVisualizer::OnAddPointToSegment() const
```

AST · строки 1824–1841

```
1826 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddShapePoint", "Add Shape Point"));
1827 Объявляет — UZoneShapeComponent* ShapeComp = GetEditedShapeComponent();
1828 Вызывает check(ShapeComp != nullptr)
1829 Объявляет — const int32 SelectedSegmentIndex = SelectionState->GetSelectedSegmentIndex();
1830 Вызывает check(SelectionState)
1831 Вызывает check(SelectedSegmentIndex != INDEX_NONE)
1832 Вызывает check(SelectedSegmentIndex >= 0)
1833 Вызывает check(SelectedSegmentIndex < ShapeComp->GetNumSegments())
1835 Вызывает SelectionState->Modify()
1837 Вызывает SplitSegment(SelectionState->GetSelectedSegmentIndex(), SelectionState->GetSelectedSegmentT())
1839 Вызывает SelectionState->SetSelectedSegmentPoint(FVector::ZeroVector)
1840 Вызывает SelectionState->SetSelectedSegmentIndex(INDEX_NONE)
```

<a id="sym-797385"></a>

## FZoneShapeComponentVisualizer::DuplicateSelectedPoints

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 1843 · function

```
void FZoneShapeComponentVisualizer::DuplicateSelectedPoints(const FVector & WorldOffset,bool bInsertAfter) const
```

AST · строки 1843–1916

```
1845 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DuplicatePoint", "Duplicate Point"));
1847 Объявляет — UZoneShapeComponent* ShapeComp = GetEditedShapeComponent();
1848 Вызывает check(ShapeComp != nullptr)
1849 Вызывает check(SelectionState)
1850 Объявляет — TSet<int32>& SelectedPoints = SelectionState->ModifySelectedPoints();
1851 Объявляет — const int32 LastPointIndexSelected = SelectionState->GetLastPointIndexSelected();
1852 Вызывает check(LastPointIndexSelected != INDEX_NONE)
1853 Вызывает check(LastPointIndexSelected >= 0)
1854 Вызывает check(LastPointIndexSelected < ShapeComp->GetNumPoints())
1855 Вызывает check(SelectedPoints.Num() > 0)
1856 Вызывает check(SelectedPoints.Contains(LastPointIndexSelected))
1858 Вызывает SelectionState->Modify()
1860 Вызывает ShapeComp->Modify()
1861 Если (AActor* Owner = ShapeComp->GetOwner())
1863   Вызывает Owner->Modify()
1866 Объявляет — TArray<int32> SelectedPointsSorted;
1867 Перебор — for (int32 SelectedIndex : SelectedPoints)
1869   Вызывает SelectedPointsSorted.Add(SelectedIndex)
1871 Вызывает SelectedPointsSorted.Sort([](int32 A, int32 B) { return A < B; })
1873 Объявляет — TArray<FZoneShapePoint>& ShapePoints = ShapeComp->GetMutablePoints();
1876 Объявляет — const FVector LocalOffset = ShapeComp->GetComponentTransform().InverseTransformVector(WorldOffset);
1877 Объявляет — TArray<FZoneShapePoint> SelectedPointsCopy;
1878 Перебор — for (const int32 SelectedIndex : SelectedPointsSorted)
1880   Объявляет — FZoneShapePoint& Point = SelectedPointsCopy.Add_GetRef(ShapePoints[SelectedIndex]);
1881   Обновляет Point.Position операцией += с LocalOffset
1884 Вызывает SelectedPoints.Empty()
1887 Объявляет — int32 Offset = bInsertAfter ? 1 : 0;
1888 Цикл — for (int32 i = 0; i < SelectedPointsSorted.Num(); i++)
1891   Объявляет — const int32 SelectedIndex = SelectedPointsSorted[i];
1892   Объявляет — const FZoneShapePoint& Point = SelectedPointsCopy[i];
1893   Объявляет — const int32 InsertIndex = SelectedIndex + Offset;
1894   Вызывает check(InsertIndex <= ShapePoints.Num())
1895   Вызывает ShapePoints.Insert(Point, InsertIndex)
1898   Если (LastPointIndexSelected == SelectedIndex)
1900     Вызывает SelectionState->SetLastPointIndexSelected(InsertIndex)
1902   Вызывает SelectedPoints.Add(InsertIndex)
1904   Операция — Offset++
1907 Вызывает ShapeComp->UpdateShape()
1910 Вызывает SelectionState->SetSelectedControlPoint(INDEX_NONE)
1911 Вызывает SelectionState->SetSelectedControlPointType(FZoneShapeControlPointType::None)
1913 Вызывает NotifyPropertyModified(ShapeComp, ShapePointsProperty)
1915 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-797386"></a>

## FZoneShapeComponentVisualizer::DuplicateSelectedPoints::__anone4d798930402

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 1871 · function

```
FZoneShapeComponentVisualizer::DuplicateSelectedPoints::__anone4d798930402(int32 A, int32 B)
```

Лямбда AST · строки 1871–1871

```
1871 Захват лямбды — []
1871 Возвращает A < B
```

<a id="sym-797387"></a>

## FZoneShapeComponentVisualizer::DuplicatePointForAltDrag

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 1918 · function

```
bool FZoneShapeComponentVisualizer::DuplicatePointForAltDrag(const FVector & InDrag) const
```

AST · строки 1918–1956

```
1920 Объявляет — UZoneShapeComponent* ShapeComp = GetEditedShapeComponent();
1921 Вызывает check(ShapeComp != nullptr)
1922 Вызывает check(SelectionState)
1923 Объявляет — const TSet<int32>& SelectedPoints = SelectionState->GetSelectedPoints();
1924 Объявляет — const int32 LastPointIndexSelected = SelectionState->GetLastPointIndexSelected();
1925 Объявляет — const int32 NumPoints = ShapeComp->GetNumPoints();
1926 Вызывает check(LastPointIndexSelected != INDEX_NONE)
1927 Вызывает check(LastPointIndexSelected >= 0)
1928 Вызывает check(LastPointIndexSelected < NumPoints)
1929 Вызывает check(SelectedPoints.Contains(LastPointIndexSelected))
1932 Объявляет — int32 PrevIndex = 0;
1933 Объявляет — int32 NextIndex = 0;
1934 Если (ShapeComp->IsShapeClosed())
1936   Записывает в PrevIndex значение (LastPointIndexSelected + NumPoints - 1) % NumPoints
1937   Записывает в NextIndex значение (LastPointIndexSelected + 1) % NumPoints
1939 Иначе
1941   Записывает в PrevIndex значение FMath::Max(0, LastPointIndexSelected - 1)
1942   Записывает в NextIndex значение FMath::Min(LastPointIndexSelected + 1, NumPoints - 1)
1945 Объявляет — const TConstArrayView<FZoneShapePoint> ShapePoints = ShapeComp->GetPoints();
1946 Объявляет — const FVector PrevPoint = ShapePoints[PrevIndex].Position;
1947 Объявляет — const FVector NextPoint = ShapePoints[NextIndex].Position;
1948 Объявляет — const FVector TangentDir = (NextPoint - PrevPoint).GetSafeNormal();
1951 Объявляет — const bool bInsertAfter = FVector::DotProduct(TangentDir, InDrag) > 0.0f;
1953 Вызывает DuplicateSelectedPoints(InDrag, bInsertAfter)
1955 Возвращает true
```

<a id="sym-797388"></a>

## FZoneShapeComponentVisualizer::SplitSegment

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 1958 · function

```
void FZoneShapeComponentVisualizer::SplitSegment(const int32 InSegmentIndex,const float SegmentSplitT,UZoneShapeComponent * ShapeComp) const
```

AST · строки 1958–2024

```
1960 Если (!ShapeComp)
1962   Записывает в ShapeComp значение GetEditedShapeComponent()
1965 Вызывает check(ShapeComp != nullptr)
1966 Вызывает check(InSegmentIndex != INDEX_NONE)
1967 Вызывает check(InSegmentIndex >= 0)
1968 Вызывает check(InSegmentIndex < ShapeComp->GetNumSegments())
1970 Вызывает ShapeComp->Modify()
1971 Если (AActor* Owner = ShapeComp->GetOwner())
1973   Вызывает Owner->Modify()
1976 Объявляет — TArray<FZoneShapePoint>& ShapePoints = ShapeComp->GetMutablePoints();
1977 Объявляет — const int32 NumPoints = ShapePoints.Num();
1978 Объявляет — const int32 StartPointIdx = InSegmentIndex;
1979 Объявляет — const int32 EndPointIdx = (InSegmentIndex + 1) % NumPoints;
1980 Объявляет — const FZoneShapePoint& StartPoint = ShapePoints[StartPointIdx];
1981 Объявляет — const FZoneShapePoint& EndPoint = ShapePoints[EndPointIdx];
1983 Объявляет — FVector StartPosition(ForceInitToZero), StartControlPoint(ForceInitToZero), EndControlPoint(ForceInitToZero), EndPosition(ForceInitToZero);
1984 Вызывает UE::ZoneShape::Utilities::GetCubicBezierPointsFromShapeSegment(StartPoint, EndPoint, FMatrix::Identity, StartPosition, StartControlPoint, EndControlPoint, EndPosition)
1986 Объявляет — FZoneShapePoint NewPoint;
1987 Записывает в NewPoint.Position значение UE::CubicBezier::Eval(StartPosition, StartControlPoint, EndControlPoint, EndPosition, SegmentSplitT)
1991 Если (StartPoint.Type == FZoneShapePointType::AutoBezier || EndPoint.Type == FZoneShapePointType::AutoBezier)
1994   Записывает в NewPoint.Type значение FZoneShapePointType::AutoBezier
1996 Иначе
1996   Если (StartPoint.Type == FZoneShapePointType::Bezier || EndPoint.Type == FZoneShapePointType::Bezier)
1999     Записывает в NewPoint.Type значение FZoneShapePointType::Bezier
2001   Иначе
2003     Записывает в NewPoint.Type значение FZoneShapePointType::Sharp
2004     Записывает в NewPoint.TangentLength значение 0.0f
2007 Объявляет — const int32 NewPointIndex = InSegmentIndex + 1;
2009 Вызывает ShapePoints.Insert(NewPoint, NewPointIndex)
2012 Если (NewPoint.Type == FZoneShapePointType::Bezier)
2014   Вызывает ShapeComp->UpdatePointRotationAndTangent(NewPointIndex)
2018 Вызывает ChangeSelectionState(NewPointIndex, false)
2020 Вызывает ShapeComp->UpdateShape()
2021 Вызывает NotifyPropertyModified(ShapeComp, ShapePointsProperty)
2023 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-797389"></a>

## FZoneShapeComponentVisualizer::AddSegment

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2026 · function

```
void FZoneShapeComponentVisualizer::AddSegment(const FVector & InWorldPos,const int32 InSelectedIndex,UZoneShapeComponent * InShapeComp) const
```

AST · строки 2026–2116

```
2028 Если (!InShapeComp)
2030   Записывает в InShapeComp значение GetEditedShapeComponent()
2033 Вызывает check(InShapeComp != nullptr)
2034 Вызывает check(InSelectedIndex != INDEX_NONE)
2035 Вызывает check(InSelectedIndex >= 0)
2037 Вызывает InShapeComp->Modify()
2038 Если (AActor* Owner = InShapeComp->GetOwner())
2040   Вызывает Owner->Modify()
2043 Объявляет — TArray<FZoneShapePoint>& ShapePoints = InShapeComp->GetMutablePoints();
2044 Объявляет — const int32 NumPoints = ShapePoints.Num();
2046 Объявляет — const int32 PrevPointIdx = InShapeComp->IsShapeClosed() ? (InSelectedIndex + NumPoints - 1) % NumPoints : InSelectedIndex - 1;
2047 Объявляет — const int32 NextPointIdx = InShapeComp->IsShapeClosed() ? (InSelectedIndex + 1) % NumPoints : InSelectedIndex + 1;
2049 Объявляет — FZoneShapePoint NewPoint;
2050 Записывает в NewPoint.Position значение InShapeComp->GetComponentTransform().InverseTransformPosition(InWorldPos)
2052 Объявляет — const FZoneShapePoint& SelectedPoint = ShapePoints[InSelectedIndex];
2053 Объявляет — int32 NewPointIndex = InSelectedIndex + 1;
2055 Если (PrevPointIdx >= 0 && NextPointIdx < NumPoints)
2059   Объявляет — const FZoneShapePoint& PrevPoint = ShapePoints[PrevPointIdx];
2060   Объявляет — FVector ClosestPointToPrevSegment;
2061   Объявляет — float PrevSegmentT = 0.0f;
2062   Вызывает UE::CubicBezier::ClosestPointApproximate( NewPoint.Position, SelectedPoint.Position, SelectedPoint.GetOutControlPoint(), PrevPoint.Position, PrevPoint.GetInControlPoint(), ClosestPointToPrevSegment, PrevSegmentT)
2071   Объявляет — const FZoneShapePoint& NextPoint = ShapePoints[NextPointIdx];
2072   Объявляет — FVector ClosestPointToNextSegment;
2073   Объявляет — float NextSegmentT = 0.0f;
2074   Вызывает UE::CubicBezier::ClosestPointApproximate( NewPoint.Position, SelectedPoint.Position, SelectedPoint.GetOutControlPoint(), NextPoint.Position, NextPoint.GetInControlPoint(), ClosestPointToNextSegment, NextSegmentT)
2084   Если (FVector::Dist(ClosestPointToPrevSegment, NewPoint.Position) < FVector::Dist(ClosestPointToNextSegment, NewPoint.Position))
2086     Записывает в NewPointIndex значение InSelectedIndex
2089 Иначе
2089   Если (PrevPointIdx < 0)
2092     Записывает в NewPointIndex значение InSelectedIndex
2096 Если (SelectedPoint.Type == FZoneShapePointType::AutoBezier || SelectedPoint.Type == FZoneShapePointType::Bezier)
2098   Записывает в NewPoint.Type значение SelectedPoint.Type
2101 Вызывает ShapePoints.Insert(NewPoint, NewPointIndex)
2104 Если (NewPoint.Type == FZoneShapePointType::Bezier)
2106   Вызывает InShapeComp->UpdatePointRotationAndTangent(NewPointIndex)
2110 Вызывает ChangeSelectionState(NewPointIndex, /*bIsCtrlHeld=*/ false)
2112 Вызывает InShapeComp->UpdateShape()
2113 Вызывает NotifyPropertyModified(InShapeComp, ShapePointsProperty)
2115 Вызывает GEditor->RedrawLevelEditingViewports(/*bInvalidateHitProxies=*/ true)
```

<a id="sym-797390"></a>

## FZoneShapeComponentVisualizer::OnDeletePoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2118 · function

```
void FZoneShapeComponentVisualizer::OnDeletePoint() const
```

AST · строки 2118–2169

```
2120 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeletePoint", "Delete Points"));
2121 Объявляет — UZoneShapeComponent* ShapeComp = GetEditedShapeComponent();
2122 Вызывает check(ShapeComp != nullptr)
2123 Вызывает check(SelectionState)
2124 Объявляет — const TSet<int32>& SelectedPoints = SelectionState->GetSelectedPoints();
2125 Объявляет — const int32 LastPointIndexSelected = SelectionState->GetLastPointIndexSelected();
2126 Вызывает check(LastPointIndexSelected != INDEX_NONE)
2127 Вызывает check(LastPointIndexSelected >= 0)
2128 Вызывает check(LastPointIndexSelected < ShapeComp->GetNumPoints())
2129 Вызывает check(SelectedPoints.Num() > 0)
2130 Вызывает check(SelectedPoints.Contains(LastPointIndexSelected))
2132 Вызывает ShapeComp->Modify()
2133 Если (AActor* Owner = ShapeComp->GetOwner())
2135   Вызывает Owner->Modify()
2139 Объявляет — TArray<int32> SelectedPointsSorted;
2140 Перебор — for (int32 SelectedIndex : SelectedPoints)
2142   Вызывает SelectedPointsSorted.Add(SelectedIndex)
2144 Вызывает SelectedPointsSorted.Sort([](int32 A, int32 B) { return A > B; })
2147 Объявляет — TArray<FZoneShapePoint>& ShapePoints = ShapeComp->GetMutablePoints();
2148 Перебор — for (const int32 SelectedIndex : SelectedPointsSorted)
2150   Если (ShapePoints.Num() <= 2)
2153     Выходит из ближайшего цикла или switch — break;
2156   Вызывает ShapePoints.RemoveAt(SelectedIndex)
2160 Вызывает ChangeSelectionState(INDEX_NONE, false)
2161 Вызывает SelectionState->SetSelectedSegmentIndex(INDEX_NONE)
2162 Вызывает SelectionState->SetSelectedControlPoint(INDEX_NONE)
2163 Вызывает SelectionState->SetSelectedControlPointType(FZoneShapeControlPointType::None)
2165 Вызывает ShapeComp->UpdateShape()
2166 Вызывает NotifyPropertyModified(ShapeComp, ShapePointsProperty)
2168 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-797391"></a>

## FZoneShapeComponentVisualizer::OnDeletePoint::__anone4d798930502

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2144 · function

```
FZoneShapeComponentVisualizer::OnDeletePoint::__anone4d798930502(int32 A, int32 B)
```

Лямбда AST · строки 2144–2144

```
2144 Захват лямбды — []
2144 Возвращает A > B
```

<a id="sym-797392"></a>

## FZoneShapeComponentVisualizer::CanDeletePoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2172 · function

```
bool FZoneShapeComponentVisualizer::CanDeletePoint() const
```

AST · строки 2172–2182

```
2174 Вызывает check(SelectionState)
2175 Объявляет — const TSet<int32>& SelectedPoints = SelectionState->GetSelectedPoints();
2176 Объявляет — const int32 LastPointIndexSelected = SelectionState->GetLastPointIndexSelected();
2177 Объявляет — UZoneShapeComponent* ShapeComp = GetEditedShapeComponent();
2178 Возвращает (ShapeComp != nullptr && SelectedPoints.Num() > 0 && SelectedPoints.Num() != ShapeComp->GetNumPoints() && LastPointIndexSelected != INDEX_NONE)
```

<a id="sym-797393"></a>

## FZoneShapeComponentVisualizer::IsPointSelectionValid

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2185 · function

```
bool FZoneShapeComponentVisualizer::IsPointSelectionValid() const
```

AST · строки 2185–2194

```
2187 Вызывает check(SelectionState)
2188 Объявляет — const TSet<int32>& SelectedPoints = SelectionState->GetSelectedPoints();
2189 Объявляет — const int32 LastPointIndexSelected = SelectionState->GetLastPointIndexSelected();
2190 Объявляет — UZoneShapeComponent* ShapeComp = GetEditedShapeComponent();
2191 Возвращает (ShapeComp != nullptr && SelectedPoints.Num() > 0 && LastPointIndexSelected != INDEX_NONE)
```

<a id="sym-797394"></a>

## FZoneShapeComponentVisualizer::OnSetPointType

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2196 · function

```
void FZoneShapeComponentVisualizer::OnSetPointType(FZoneShapePointType NewType) const
```

AST · строки 2196–2252

```
2198 Объявляет — UZoneShapeComponent* ShapeComp = GetEditedShapeComponent();
2199 Вызывает check(ShapeComp != nullptr)
2200 Вызывает check(SelectionState)
2201 Объявляет — const TSet<int32>& SelectedPoints = SelectionState->GetSelectedPoints();
2203 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetPointType", "Set Point Type"));
2205 Вызывает ShapeComp->Modify()
2206 Если (AActor* Owner = ShapeComp->GetOwner())
2208   Вызывает Owner->Modify()
2211 Объявляет — TArray<FZoneShapePoint>& ShapePoints = ShapeComp->GetMutablePoints();
2213 Перебор — for (const int32 SelectedIndex : SelectedPoints)
2215   Вызывает check(SelectedIndex >= 0)
2216   Вызывает check(SelectedIndex < ShapePoints.Num())
2218   Объявляет — FZoneShapePoint& Point = ShapePoints[SelectedIndex];
2219   Если (Point.Type != NewType)
2221     Объявляет — const FZoneShapePointType OldType = Point.Type;
2222     Записывает в Point.Type значение NewType
2223     Если (Point.Type == FZoneShapePointType::Sharp)
2225       Записывает в Point.TangentLength значение 0.0f
2227     Иначе
2227       Если (OldType == FZoneShapePointType::Sharp)
2229         Если (Point.Type == FZoneShapePointType::Bezier || Point.Type == FZoneShapePointType::LaneProfile)
2232           Вызывает ShapeComp->UpdatePointRotationAndTangent(SelectedIndex)
2235       Иначе
2235         Если (OldType == FZoneShapePointType::LaneProfile && Point.Type != FZoneShapePointType::LaneProfile)
2238           Обновляет Point.Rotation.Yaw операцией -= с 90.0f
2240         Иначе
2240           Если (OldType != FZoneShapePointType::LaneProfile && Point.Type == FZoneShapePointType::LaneProfile)
2243             Обновляет Point.Rotation.Yaw операцией += с 90.0f
2248 Вызывает ShapeComp->UpdateShape()
2249 Вызывает NotifyPropertyModified(ShapeComp, ShapePointsProperty)
2251 Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-797395"></a>

## FZoneShapeComponentVisualizer::IsPointTypeSet

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2255 · function

```
bool FZoneShapeComponentVisualizer::IsPointTypeSet(FZoneShapePointType Type) const
```

AST · строки 2255–2278

```
2257 Если (IsPointSelectionValid())
2259   Объявляет — UZoneShapeComponent* ShapeComp = GetEditedShapeComponent();
2260   Вызывает check(ShapeComp != nullptr)
2261   Вызывает check(SelectionState)
2262   Объявляет — const TSet<int32>& SelectedPoints = SelectionState->GetSelectedPoints();
2264   Объявляет — const TConstArrayView<FZoneShapePoint> ShapePoints = ShapeComp->GetPoints();
2266   Перебор — for (const int32 SelectedIndex : SelectedPoints)
2268     Вызывает check(SelectedIndex >= 0)
2269     Вызывает check(SelectedIndex < ShapePoints.Num())
2270     Если (ShapePoints[SelectedIndex].Type == Type)
2272       Возвращает true
2277 Возвращает false
```

<a id="sym-797396"></a>

## FZoneShapeComponentVisualizer::OnSelectAllPoints

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2280 · function

```
void FZoneShapeComponentVisualizer::OnSelectAllPoints() const
```

AST · строки 2280–2304

```
2282 Если (const UZoneShapeComponent* ShapeComp = GetEditedShapeComponent())
2284   Вызывает check(SelectionState)
2285   Объявляет — TSet<int32>& SelectedPoints = SelectionState->ModifySelectedPoints();
2287   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SelectAllPoints", "Select All Points"));
2289   Вызывает SelectionState->Modify()
2290   Вызывает SelectedPoints.Empty()
2293   Объявляет — const int32 NumPoints = ShapeComp->GetNumPoints();
2294   Цикл — for (int32 Idx = 0; Idx < NumPoints; Idx++)
2296     Вызывает SelectedPoints.Add(Idx)
2299   Вызывает SelectionState->SetLastPointIndexSelected(NumPoints - 1)
2300   Вызывает SelectionState->SetSelectedSegmentIndex(INDEX_NONE)
2301   Вызывает SelectionState->SetSelectedControlPoint(INDEX_NONE)
2302   Вызывает SelectionState->SetSelectedControlPointType(FZoneShapeControlPointType::None)
```

<a id="sym-797397"></a>

## FZoneShapeComponentVisualizer::CanSelectAllPoints

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2306 · function

```
bool FZoneShapeComponentVisualizer::CanSelectAllPoints() const
```

AST · строки 2306–2310

```
2308 Объявляет — UZoneShapeComponent* ShapeComp = GetEditedShapeComponent();
2309 Возвращает (ShapeComp != nullptr)
```

<a id="sym-797398"></a>

## FZoneShapeComponentVisualizer::OnBreakAtPointNewActors

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2312 · function

```
void FZoneShapeComponentVisualizer::OnBreakAtPointNewActors() const
```

AST · строки 2312–2316

```
2314 Объявляет — const FScopedTransaction Transaction(LOCTEXT("BreakAtPointNewActors", "Break Shape Into New Actors At Points"));
2315 Вызывает BreakAtPoint(true)
```

<a id="sym-797399"></a>

## FZoneShapeComponentVisualizer::OnBreakAtPointNewComponents

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2318 · function

```
void FZoneShapeComponentVisualizer::OnBreakAtPointNewComponents() const
```

AST · строки 2318–2322

```
2320 Объявляет — const FScopedTransaction Transaction(LOCTEXT("BreakAtPointNewComponents", "Break Shape Into New Components At Points"));
2321 Вызывает BreakAtPoint(false)
```

<a id="sym-797400"></a>

## FZoneShapeComponentVisualizer::BreakAtPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2324 · function

```
TArray<UZoneShapeComponent * > FZoneShapeComponentVisualizer::BreakAtPoint(bool bCreateNewActor,UZoneShapeComponent * ShapeComp) const
```

AST · строки 2324–2443

```
2326 Если (!ShapeComp)
2328   Записывает в ShapeComp значение GetEditedShapeComponent()
2330 Вызывает check(ShapeComp != nullptr)
2331 Вызывает check(SelectionState)
2332 Объявляет — const TSet<int32>& SelectedPoints = SelectionState->GetSelectedPoints();
2333 Объявляет — const int32 LastPointIndexSelected = SelectionState->GetLastPointIndexSelected();
2334 Вызывает check(LastPointIndexSelected != INDEX_NONE)
2335 Вызывает check(LastPointIndexSelected >= 0)
2336 Вызывает check(LastPointIndexSelected < ShapeComp->GetNumPoints())
2337 Вызывает check(SelectedPoints.Num() > 0)
2338 Вызывает check(SelectedPoints.Contains(LastPointIndexSelected))
2340 Объявляет — TArray<UZoneShapeComponent*> ShapeComponents;
2341 Вызывает ShapeComponents.Add(ShapeComp)
2343 Вызывает ShapeComp->Modify()
2344 Если (AActor* Owner = ShapeComp->GetOwner())
2346   Вызывает Owner->Modify()
2350 Объявляет — TArray<int32> SelectedPointsSorted;
2351 Перебор — for (int32 SelectedIndex : SelectedPoints)
2353   Вызывает SelectedPointsSorted.Add(SelectedIndex)
2355 Вызывает SelectedPointsSorted.Sort([](int32 A, int32 B) { return A < B; })
2359 Объявляет — FActorSpawnParameters SpawnParams;
2360 Объявляет — TArray<FZoneShapePoint>& ShapePoints = ShapeComp->GetMutablePoints();
2361 Объявляет — int32 EndIndex = ShapePoints.Num() - 1;
2362 Цикл — for (int32 i = SelectedPointsSorted.Num() - 1; i >= 0; i--)
2364   Если (ShapePoints.Num() <= 2)
2367     Выходит из ближайшего цикла или switch — break;
2370   Объявляет — const int32 SelectedIndex = SelectedPointsSorted[i];
2371   Если (SelectedIndex == (ShapePoints.Num() - 1) || SelectedIndex == 0)
2373     Переходит к следующей итерации — continue;
2377   Объявляет — UZoneShapeComponent* NewShapeComponent = nullptr;
2378   Объявляет — AActor* ShapeOwner = ShapeComp->GetOwner();
2379   Если (bCreateNewActor)
2381     Объявляет — AZoneShape* NewShapeActor = ShapeComp->GetWorld()->SpawnActor<AZoneShape>(AZoneShape::StaticClass(), ShapeComp->GetComponentTransform(), SpawnParams);
2382     Если (!NewShapeActor)
2384       Переходит к следующей итерации — continue;
2386     Записывает в NewShapeComponent значение NewShapeActor->GetComponentByClass<UZoneShapeComponent>()
2387     Вызывает NewShapeActor->Modify()
2389   Иначе
2391     Записывает в NewShapeComponent значение NewObject<UZoneShapeComponent>(ShapeComp->GetOuter(), NAME_None, RF_Transactional)
2392     Если (!NewShapeComponent)
2394       Переходит к следующей итерации — continue;
2396     Вызывает NewShapeComponent->SetWorldTransform(ShapeComp->GetComponentTransform())
2397     Вызывает ShapeOwner->AddInstanceComponent(NewShapeComponent)
2398     Вызывает NewShapeComponent->RegisterComponent()
2399     Вызывает NewShapeComponent->AttachToComponent(ShapeComp, FAttachmentTransformRules::KeepWorldTransform)
2400     Вызывает NewShapeComponent->Modify()
2402   Вызывает NewShapeComponent->SetCommonLaneProfile(ShapeComp->GetCommonLaneProfile())
2403   Вызывает ShapeComponents.Add(NewShapeComponent)
2406   Объявляет — TArray<FZoneShapePoint>& NewShapePoints = NewShapeComponent->GetMutablePoints();
2407   Вызывает NewShapePoints.SetNum(EndIndex - SelectedIndex + 1)
2408   Объявляет — int32 SrcIndex = SelectedIndex;
2409   Цикл — for (int32 Index = 0; Index < NewShapePoints.Num(); Index++, SrcIndex++)
2411     Записывает в NewShapePoints[Index] значение ShapePoints[SrcIndex]
2413   Вызывает NewShapeComponent->UpdateShape()
2416   Цикл — for (int32 Index = EndIndex; Index > SelectedIndex; Index--)
2418     Если (Index <= 1)
2421       Выходит из ближайшего цикла или switch — break;
2423     Вызывает ShapePoints.RemoveAt(Index)
2425   Записывает в EndIndex значение SelectedIndex
2429 Вызывает ChangeSelectionState(INDEX_NONE, false)
2430 Вызывает SelectionState->SetSelectedSegmentIndex(INDEX_NONE)
2431 Вызывает SelectionState->SetSelectedControlPoint(INDEX_NONE)
2432 Вызывает SelectionState->SetSelectedControlPointType(FZoneShapeControlPointType::None)
2434 Вызывает ShapeComp->UpdateShape()
2435 Вызывает NotifyPropertyModified(ShapeComp, ShapePointsProperty)
2437 Вызывает GEditor->RedrawLevelEditingViewports(true)
2438 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
2439 Вызывает LevelEditor.BroadcastComponentsEdited()
2440 Вызывает LevelEditor.BroadcastRedrawViewports(false)
2442 Возвращает ShapeComponents
```

<a id="sym-797401"></a>

## FZoneShapeComponentVisualizer::BreakAtPoint::__anone4d798930602

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2356 · function

```
FZoneShapeComponentVisualizer::BreakAtPoint::__anone4d798930602(int32 A, int32 B)
```

Лямбда AST · строки 2356–2356

```
2355 Захват лямбды — []
2356 Возвращает A < B
```

<a id="sym-797402"></a>

## FZoneShapeComponentVisualizer::CanBreakAtPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2445 · function

```
bool FZoneShapeComponentVisualizer::CanBreakAtPoint() const
```

AST · строки 2445–2452

```
2447 Вызывает check(SelectionState)
2448 Объявляет — const TSet<int32>& SelectedPoints = SelectionState->GetSelectedPoints();
2449 Объявляет — const int32 LastPointIndexSelected = SelectionState->GetLastPointIndexSelected();
2450 Объявляет — UZoneShapeComponent* ShapeComp = GetEditedShapeComponent();
2451 Возвращает (ShapeComp != nullptr && ShapeComp->GetShapeType() == FZoneShapeType::Spline && SelectedPoints.Num() > 0 && LastPointIndexSelected != INDEX_NONE)
```

<a id="sym-797403"></a>

## FZoneShapeComponentVisualizer::OnBreakAtSegmentNewActors

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2454 · function

```
void FZoneShapeComponentVisualizer::OnBreakAtSegmentNewActors() const
```

AST · строки 2454–2458

```
2456 Объявляет — const FScopedTransaction Transaction(LOCTEXT("BreakAtSegmentNewActors", "Break Shape Into New Actors At The Cursor Location"));
2457 Вызывает BreakAtSegment(true)
```

<a id="sym-797404"></a>

## FZoneShapeComponentVisualizer::OnBreakAtSegmentNewComponents

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2460 · function

```
void FZoneShapeComponentVisualizer::OnBreakAtSegmentNewComponents() const
```

AST · строки 2460–2464

```
2462 Объявляет — const FScopedTransaction Transaction(LOCTEXT("BreakAtSegmentNewComponents", "Break Shape Into New Components At The Cursor Location"));
2463 Вызывает BreakAtSegment(false)
```

<a id="sym-797405"></a>

## FZoneShapeComponentVisualizer::BreakAtSegment

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2466 · function

```
void FZoneShapeComponentVisualizer::BreakAtSegment(bool bCreateNewActor) const
```

AST · строки 2466–2483

```
2468 Объявляет — UZoneShapeComponent* ShapeComp = GetEditedShapeComponent();
2469 Вызывает check(ShapeComp != nullptr)
2470 Объявляет — const int32 SelectedSegmentIndex = SelectionState->GetSelectedSegmentIndex();
2471 Вызывает check(SelectionState)
2472 Вызывает check(SelectedSegmentIndex != INDEX_NONE)
2473 Вызывает check(SelectedSegmentIndex >= 0)
2474 Вызывает check(SelectedSegmentIndex < ShapeComp->GetNumSegments())
2475 Вызывает SelectionState->Modify()
2476 Объявляет — int32 SegmentIndex = SelectionState->GetSelectedSegmentIndex();
2477 Вызывает SplitSegment(SegmentIndex, SelectionState->GetSelectedSegmentT())
2478 Объявляет — const int32 NewPointIndex = SegmentIndex + 1;
2479 Вызывает ChangeSelectionState(NewPointIndex, false)
2480 Вызывает BreakAtPoint(bCreateNewActor)
2481 Вызывает SelectionState->SetSelectedSegmentPoint(FVector::ZeroVector)
2482 Вызывает SelectionState->SetSelectedSegmentIndex(INDEX_NONE)
```

<a id="sym-797406"></a>

## FZoneShapeComponentVisualizer::CanBreakAtSegment

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2485 · function

```
bool FZoneShapeComponentVisualizer::CanBreakAtSegment() const
```

AST · строки 2485–2495

```
2487 Объявляет — const UZoneShapeComponent* ShapeComp = GetEditedShapeComponent();
2488 Если (ShapeComp != nullptr && ShapeComp->GetShapeType() == FZoneShapeType::Spline)
2490   Вызывает check(SelectionState)
2491   Объявляет — const int32 SelectedSegmentIndex = SelectionState->GetSelectedSegmentIndex();
2492   Возвращает (SelectedSegmentIndex != INDEX_NONE && SelectedSegmentIndex >= 0 && SelectedSegmentIndex < ShapeComp->GetNumPoints())
2494 Возвращает false
```

<a id="sym-797407"></a>

## FZoneShapeComponentVisualizer::GenerateContextMenu

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2497 · function

```
TSharedPtr<SWidget> FZoneShapeComponentVisualizer::GenerateContextMenu() const
```

AST · строки 2497–2552

```
2499 Вызывает check(SelectionState)
2501 Объявляет — FMenuBuilder MenuBuilder(true, ShapeComponentVisualizerActions);
2503 Вызывает MenuBuilder.BeginSection("ShapePointEdit", LOCTEXT("ShapePoint", "Shape Point"))
2505 Если (SelectionState->GetSelectedSegmentIndex() != INDEX_NONE)
2507   Вызывает MenuBuilder.AddMenuEntry(FZoneShapeComponentVisualizerCommands::Get().AddPoint)
2509   Если (CanBreakAtSegment())
2511     Вызывает MenuBuilder.AddSubMenu( LOCTEXT("BreakAtPoint", "Break At Point"), LOCTEXT("BreakAtPointTooltip", "Break the shape into pieces at the currently selected points."), FNewMenuDelegate::CreateSP(this, &FZoneShapeComponentVisualizer::GenerateBreakAtSegmentSubMenu))
2517 Иначе
2517   Если (SelectionState->GetLastPointIndexSelected() != INDEX_NONE)
2519     Вызывает MenuBuilder.AddMenuEntry(FZoneShapeComponentVisualizerCommands::Get().DeletePoint)
2520     Вызывает MenuBuilder.AddMenuEntry(FZoneShapeComponentVisualizerCommands::Get().DuplicatePoint)
2521     Вызывает MenuBuilder.AddMenuEntry(FZoneShapeComponentVisualizerCommands::Get().SelectAll)
2523     Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ShapePointType", "Point Type"), LOCTEXT("ShapePointTypeTooltip", "Define the type of the point."), FNewMenuDelegate::CreateSP(this, &FZoneShapeComponentVisualizer::GenerateShapePointTypeSubMenu))
2528     Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SplineSnapAlign", "Snap/Align"), LOCTEXT("SplineSnapAlignTooltip", "Snap align options."), FNewMenuDelegate::CreateSP(this, &FZoneShapeComponentVisualizer::GenerateSnapAlignSubMenu))
2533     Если (CanBreakAtPoint())
2535       Вызывает MenuBuilder.AddSubMenu( LOCTEXT("BreakAtPoint", "Break At Point"), LOCTEXT("BreakAtPointTooltip", "Break the shape into pieces at the currently selected points."), FNewMenuDelegate::CreateSP(this, &FZoneShapeComponentVisualizer::GenerateBreakAtPointSubMenu))
2542 Вызывает MenuBuilder.EndSection()
2544 Вызывает MenuBuilder.BeginSection("Transform")
2546 Вызывает MenuBuilder.AddMenuEntry(FZoneShapeComponentVisualizerCommands::Get().FocusViewportToSelection)
2548 Вызывает MenuBuilder.EndSection()
2550 Объявляет — TSharedPtr<SWidget> MenuWidget = MenuBuilder.MakeWidget();
2551 Возвращает MenuWidget
```

<a id="sym-797408"></a>

## FZoneShapeComponentVisualizer::GenerateShapePointTypeSubMenu

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2554 · function

```
void FZoneShapeComponentVisualizer::GenerateShapePointTypeSubMenu(FMenuBuilder & MenuBuilder) const
```

AST · строки 2554–2565

```
2556 Объявляет — UZoneShapeComponent* ShapeComp = GetEditedShapeComponent();
2558 Вызывает MenuBuilder.AddMenuEntry(FZoneShapeComponentVisualizerCommands::Get().SetPointToSharp)
2559 Вызывает MenuBuilder.AddMenuEntry(FZoneShapeComponentVisualizerCommands::Get().SetPointToBezier)
2560 Вызывает MenuBuilder.AddMenuEntry(FZoneShapeComponentVisualizerCommands::Get().SetPointToAutoBezier)
2561 Если (ShapeComp && ShapeComp->GetShapeType() == FZoneShapeType::Polygon)
2563   Вызывает MenuBuilder.AddMenuEntry(FZoneShapeComponentVisualizerCommands::Get().SetPointToLaneSegment)
```

<a id="sym-797409"></a>

## FZoneShapeComponentVisualizer::GenerateSnapAlignSubMenu

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2567 · function

```
void FZoneShapeComponentVisualizer::GenerateSnapAlignSubMenu(FMenuBuilder & MenuBuilder) const
```

AST · строки 2567–2571

```
2569 Вызывает MenuBuilder.AddMenuEntry(FLevelEditorCommands::Get().SnapToFloor)
2570 Вызывает MenuBuilder.AddMenuEntry(FLevelEditorCommands::Get().AlignToFloor)
```

<a id="sym-797410"></a>

## FZoneShapeComponentVisualizer::GenerateBreakAtPointSubMenu

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2573 · function

```
void FZoneShapeComponentVisualizer::GenerateBreakAtPointSubMenu(FMenuBuilder & MenuBuilder) const
```

AST · строки 2573–2577

```
2575 Вызывает MenuBuilder.AddMenuEntry(FZoneShapeComponentVisualizerCommands::Get().BreakAtPointNewActors)
2576 Вызывает MenuBuilder.AddMenuEntry(FZoneShapeComponentVisualizerCommands::Get().BreakAtPointNewComponents)
```

<a id="sym-797411"></a>

## FZoneShapeComponentVisualizer::GenerateBreakAtSegmentSubMenu

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2579 · function

```
void FZoneShapeComponentVisualizer::GenerateBreakAtSegmentSubMenu(FMenuBuilder & MenuBuilder) const
```

AST · строки 2579–2587

```
2581 Объявляет — UZoneShapeComponent* ShapeComp = GetEditedShapeComponent();
2582 Если (ShapeComp && ShapeComp->GetShapeType() == FZoneShapeType::Spline)
2584   Вызывает MenuBuilder.AddMenuEntry(FZoneShapeComponentVisualizerCommands::Get().BreakAtSegmentNewActors)
2585   Вызывает MenuBuilder.AddMenuEntry(FZoneShapeComponentVisualizerCommands::Get().BreakAtSegmentNewComponents)
```

<a id="sym-797412"></a>

## FZoneShapeComponentVisualizer::CreateIntersection

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2589 · function

```
void FZoneShapeComponentVisualizer::CreateIntersection(UZoneShapeComponent * ShapeComp)
```

AST · строки 2589–2605

```
2591 Если (UZoneShapeComponent* TargetShapeComponent = CreateIntersectionState.WeakTargetShapeComponent.Get())
2593   Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateIntersection", "Create an Intersection With The Dragged Point and Overlapped Shape"));
2594   Вызывает TargetShapeComponent->Modify()
2595   Объявляет — FZoneShapePoint& DraggedPoint = ShapeComp->GetMutablePoints()[SelectedPointForConnecting];
2596   Если (TargetShapeComponent->GetShapeType() == FZoneShapeType::Spline)
2598     Вызывает CreateIntersectionForSplineShape(ShapeComp, DraggedPoint)
2600   Иначе
2602     Вызывает CreateIntersectionForPolygonShape(ShapeComp, DraggedPoint)
```

<a id="sym-797413"></a>

## FZoneShapeComponentVisualizer::CreateIntersectionForSplineShape

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2607 · function

```
void FZoneShapeComponentVisualizer::CreateIntersectionForSplineShape(UZoneShapeComponent * ShapeComp,FZoneShapePoint & DraggedPoint,bool DestroyCoveredShape)
```

AST · строки 2607–2813

```
2609 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
2610 Если (!ZoneGraphSettings)
2612   Завершает вызов без значения
2615 Объявляет — UZoneShapeComponent* TargetShapeComponent = CreateIntersectionState.WeakTargetShapeComponent.Get();
2616 Если (!TargetShapeComponent)
2618   Завершает вызов без значения
2621 Если (CreateIntersectionState.OverlappingSegmentIndex == INDEX_NONE)
2623   Завершает вызов без значения
2626 Объявляет — const FZoneLaneProfile* LaneProfile = ZoneGraphSettings->GetLaneProfileByRef(ShapeComp->GetCommonLaneProfile());
2627 Объявляет — double const HalfLanesTotalWidth = LaneProfile ? LaneProfile->GetLanesTotalWidth() * 0.5 : 0.0;
2630 Объявляет — FVector NewPointPosition = UE::ZoneGraph::Editor::Private::GetPositionOnSegment(TargetShapeComponent->GetMutablePoints(), CreateIntersectionState.OverlappingSegmentIndex, CreateIntersectionState.OverlappingSegmentT);
2632 Объявляет — bool bCloseToPoint = CreateIntersectionState.ClosePointIndex != INDEX_NONE;
2633 Если (bCloseToPoint)
2636   Вызывает ChangeSelectionState(CreateIntersectionState.ClosePointIndex, false)
2638 Иначе
2641   Вызывает SplitSegment(CreateIntersectionState.OverlappingSegmentIndex, CreateIntersectionState.OverlappingSegmentT, TargetShapeComponent)
2645 Объявляет — const FTransform& ShapeCompTransform = ShapeComp->GetComponentTransform();
2646 Объявляет — TArray<UZoneShapeComponent*> ShapeComponents = BreakAtPoint(true, TargetShapeComponent);
2649 Объявляет — FActorSpawnParameters SpawnParams;
2650 Объявляет — AZoneShape* IntersectionShapeActor = ShapeComp->GetWorld()->SpawnActor<AZoneShape>(AZoneShape::StaticClass(), ShapeCompTransform, SpawnParams);
2651 Объявляет — UZoneShapeComponent* IntersectionShapeComponent = IntersectionShapeActor->GetComponentByClass<UZoneShapeComponent>();
2652 Вызывает IntersectionShapeComponent->SetShapeType(FZoneShapeType::Polygon)
2653 Объявляет — const FTransform& IntersectionTransform = IntersectionShapeComponent->GetComponentTransform();
2655 Объявляет — FVector Normal = ShapeComp->GetShapeConnectorByPointIndex(SelectedPointForConnecting)->Normal;
2656 Если (ShapeComponents.Num() == 1 && bCloseToPoint)
2661   Объявляет — int32 PointIndex = CreateIntersectionState.OverlappingSegmentT < 0.5f ? CreateIntersectionState.OverlappingSegmentIndex : CreateIntersectionState.OverlappingSegmentIndex + 1;
2662   Объявляет — const FZoneShapeConnector* TargetConnector = TargetShapeComponent->GetShapeConnectorByPointIndex(PointIndex);
2665   Объявляет — FVector TargetNormal = TargetConnector->Normal;
2666   Объявляет — FVector TargetWorldNormal = TargetShapeComponent->GetComponentTransform().TransformVector(TargetConnector->Normal);
2667   Вызывает IntersectionShapeActor->SetActorLocation(NewPointPosition + TargetWorldNormal * HalfLanesTotalWidth)
2671   Объявляет — TArray<FZoneShapePoint>& Points0 = ShapeComponents[0]->GetMutablePoints();
2672   Объявляет — int32 Index0 = Points0.Num() - 1;
2673   Объявляет — FVector Normal0 = ShapeComponents[0]->GetShapeConnectorByPointIndex(Index0)->Normal;
2674   Обновляет Points0.Last().Position операцией -= с Normal0 * HalfLanesTotalWidth
2675   Вызывает ShapeComponents[0]->UpdateShape()
2677   Объявляет — TArray<FZoneShapePoint>& Points = IntersectionShapeComponent->GetMutablePoints();
2678   Вызывает UE::ZoneGraph::Editor::Private::SetPolygonPointLaneProfileToMatchSpline(Points[0], IntersectionShapeComponent, ShapeComponents[0])
2679   Объявляет — TConstArrayView<FZoneShapePoint> TargetPoints = TargetShapeComponent->GetPoints();
2680   Объявляет — const FTransform Shape0Transform = ShapeComponents[0]->GetComponentTransform();
2681   Объявляет — const FVector Point0WorldPosition = Shape0Transform.TransformPosition(TargetPoints[PointIndex].Position);
2682   Объявляет — const FVector Point0WorldNormal = Shape0Transform.TransformVector(TargetNormal);
2683   Вызывает UE::ZoneGraph::Editor::Private::SetPointPositionRotation(Points[0], IntersectionTransform, Point0WorldPosition, Point0WorldNormal)
2685   Вызывает UE::ZoneGraph::Editor::Private::SetPolygonPointLaneProfileToMatchSpline(Points[1], IntersectionShapeComponent, ShapeComp)
2686   Обновляет DraggedPoint.Position операцией -= с Normal * HalfLanesTotalWidth
2687   Объявляет — const FVector Point1WorldPosition = ShapeCompTransform.TransformPosition(DraggedPoint.Position);
2688   Объявляет — const FVector Point1WorldNormal = ShapeCompTransform.TransformVector(Normal);
2689   Вызывает UE::ZoneGraph::Editor::Private::SetPointPositionRotation(Points[1], IntersectionTransform, Point1WorldPosition, Point1WorldNormal)
2692   Вызывает ShapeComp->UpdateShape()
2695   Вызывает IntersectionShapeComponent->UpdateShape()
2697 Иначе
2697   Если (ShapeComponents.Num() == 2)
2700     Объявляет — FVector DraggedPointWorldPosition = ShapeCompTransform.TransformPosition(DraggedPoint.Position);
2701     Объявляет — const FTransform& TargetTransform = TargetShapeComponent->GetComponentTransform();
2702     Объявляет — FBox Bounds = FBox::BuildAABB(TargetTransform.TransformPosition(NewPointPosition), FVector(HalfLanesTotalWidth));
2704     Объявляет — const FTransform& ShapeTransform0 = ShapeComponents[0]->GetComponentTransform();
2705     Объявляет — const FTransform& ShapeTransform1 = ShapeComponents[1]->GetComponentTransform();
2706     Объявляет — TArray<FZoneShapePoint>& Points0 = ShapeComponents[0]->GetMutablePoints();
2707     Объявляет — int32 Index0 = Points0.Num() - 1;
2708     Цикл — for (int32 i = Index0 - 1; i > 1; i--)
2710       Если (!Bounds.IsInside(ShapeTransform0.TransformPosition(Points0[i].Position)))
2712         Переходит к следующей итерации — continue;
2714       Вызывает Points0.RemoveAt(i)
2716     Записывает в Index0 значение Points0.Num() - 1
2717     Если (ShapeComponents[0])
2721       Вызывает ShapeComponents[0]->UpdateShape()
2723       Объявляет — FVector Normal0 = ShapeComponents[0]->GetShapeConnectorByPointIndex(Index0)->Normal;
2724       Объявляет — FVector Offset = Normal0 * HalfLanesTotalWidth;
2725       Если (Points0.Num() == 2)
2727         Объявляет — double Length = FVector::Dist(Points0[0].Position, Points0[1].Position);
2728         Если (Length < HalfLanesTotalWidth * 2)
2730           Записывает в Offset значение Normal0 * Length * 0.5
2733       Обновляет Points0.Last().Position операцией -= с Offset
2734       Вызывает ShapeComponents[0]->UpdateShape()
2737     Объявляет — TArray<FZoneShapePoint>& Points1 = ShapeComponents[1]->GetMutablePoints();
2738     Объявляет — int32 Index1 = 0;
2739     Цикл — for (int32 i = Index1 + 1; i < (Points1.Num() - 2); i++)
2741       Если (!Bounds.IsInside(ShapeTransform1.TransformPosition(Points1[i].Position)))
2743         Переходит к следующей итерации — continue;
2745       Вызывает Points1.RemoveAt(i)
2747     Если (ShapeComponents[1])
2751       Вызывает ShapeComponents[1]->UpdateShape()
2753       Объявляет — FVector Normal1 = ShapeComponents[1]->GetShapeConnectorByPointIndex(Index1)->Normal;
2754       Объявляет — FVector Offset = Normal1 * HalfLanesTotalWidth;
2755       Если (Points1.Num() == 2)
2757         Объявляет — double Length = FVector::Dist(Points1[0].Position, Points1[1].Position);
2758         Если (Length < HalfLanesTotalWidth * 2)
2760           Записывает в Offset значение Normal1 * Length * 0.5
2763       Обновляет Points1[Index1].Position операцией -= с Offset
2764       Вызывает ShapeComponents[1]->UpdateShape()
2768     Вызывает IntersectionShapeActor->SetActorLocation(DraggedPointWorldPosition)
2771     Объявляет — TArray<FZoneShapePoint>& Points = IntersectionShapeComponent->GetMutablePoints();
2772     Если (ShapeComponents[0] && ShapeComponents[1])
2774       Вызывает Points.Add(FZoneShapePoint(Points[1]))
2778     Объявляет — int32 IntersectionPointIndex = 0;
2779     Если (ShapeComponents[0])
2781       Вызывает UE::ZoneGraph::Editor::Private::SetPolygonPointLaneProfileToMatchSpline(Points[IntersectionPointIndex], IntersectionShapeComponent, ShapeComponents[0])
2783       Объявляет — const FVector PointWorldPosition = ShapeTransform0.TransformPosition(Points0.Last().Position);
2784       Объявляет — const FZoneShapeConnector* Connector0 = ShapeComponents[0]->GetShapeConnectorByPointIndex(Points0.Num() - 1);
2785       Объявляет — const FVector PointWorldNormal = ShapeTransform0.TransformVector(Connector0->Normal);
2786       Вызывает UE::ZoneGraph::Editor::Private::SetPointPositionRotation(Points[IntersectionPointIndex], IntersectionTransform, PointWorldPosition, PointWorldNormal)
2787       Операция — IntersectionPointIndex++
2790     Если (ShapeComponents[1])
2792       Вызывает UE::ZoneGraph::Editor::Private::SetPolygonPointLaneProfileToMatchSpline(Points[IntersectionPointIndex], IntersectionShapeComponent, ShapeComponents[1])
2794       Объявляет — const FVector PointWorldPosition = ShapeTransform1.TransformPosition(Points1[0].Position);
2795       Объявляет — const FZoneShapeConnector* Connector1 = ShapeComponents[1]->GetShapeConnectorByPointIndex(0);
2796       Объявляет — const FVector PointWorldNormal = ShapeTransform1.TransformVector(Connector1->Normal);
2797       Вызывает UE::ZoneGraph::Editor::Private::SetPointPositionRotation(Points[IntersectionPointIndex], IntersectionTransform, PointWorldPosition, PointWorldNormal)
2798       Операция — IntersectionPointIndex++
2801     Вызывает UE::ZoneGraph::Editor::Private::SetPolygonPointLaneProfileToMatchSpline(Points[IntersectionPointIndex], IntersectionShapeComponent, ShapeComp)
2802     Обновляет DraggedPoint.Position операцией -= с Normal * HalfLanesTotalWidth
2803     Вызывает ShapeComp->UpdateShape()
2804     Записывает в DraggedPointWorldPosition значение ShapeCompTransform.TransformPosition(DraggedPoint.Position)
2805     Объявляет — const FVector WorldNormal = ShapeCompTransform.TransformVector(Normal);
2806     Вызывает UE::ZoneGraph::Editor::Private::SetPointPositionRotation(Points[IntersectionPointIndex], IntersectionTransform, DraggedPointWorldPosition, WorldNormal)
2808     Вызывает UE::ZoneGraph::Editor::Private::SortPolygonPointsCounterclockwise(IntersectionShapeComponent)
2811     Вызывает IntersectionShapeComponent->UpdateShape()
```

<a id="sym-797414"></a>

## FZoneShapeComponentVisualizer::CreateIntersectionForPolygonShape

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2815 · function

```
void FZoneShapeComponentVisualizer::CreateIntersectionForPolygonShape(UZoneShapeComponent * ShapeComp,FZoneShapePoint & DraggedPoint)
```

AST · строки 2815–2873

```
2817 Объявляет — UZoneShapeComponent* TargetShapeComponent = CreateIntersectionState.WeakTargetShapeComponent.Get();
2818 Если (!TargetShapeComponent)
2820   Завершает вызов без значения
2823 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
2824 Если (!ZoneGraphSettings)
2826   Завершает вызов без значения
2829 Объявляет — const FTransform& TargetShapeCompTransform = TargetShapeComponent->GetComponentTransform();
2830 Объявляет — const FZoneGraphBuildSettings& BuildSettings = ZoneGraphSettings->GetBuildSettings();
2831 Объявляет — TArray<FZoneShapePoint>& TargetShapePoints = TargetShapeComponent->GetMutablePoints();
2833 Объявляет — const FTransform& SourceTransform = ShapeComp->GetComponentTransform();
2834 Объявляет — const FZoneShapeConnector* SourceConnector = ShapeComp->GetShapeConnectorByPointIndex(SelectedPointForConnecting);
2835 Если (CreateIntersectionState.ClosePointIndex != INDEX_NONE)
2838   Объявляет — const FVector TargetPointWorldPosition = TargetShapeCompTransform.TransformPosition(TargetShapePoints[CreateIntersectionState.ClosePointIndex].Position);
2839   Объявляет — const FZoneShapeConnector* TargetConnector = TargetShapeComponent->GetShapeConnectorByPointIndex(CreateIntersectionState.ClosePointIndex);
2840   Объявляет — const FVector TargetPointWorldNormal = TargetShapeComponent->GetComponentTransform().TransformVector(TargetConnector->Normal);
2842   Объявляет — const double ConnectionSnapAngleCos = FMath::Cos(FMath::DegreesToRadians(BuildSettings.ConnectionSnapAngle));
2843   Объявляет — const FZoneLaneProfile* LaneProfile = ZoneGraphSettings->GetLaneProfileByRef(ShapeComp->GetCommonLaneProfile());
2844   Объявляет — const double HalfLanesTotalWidth = LaneProfile ? LaneProfile->GetLanesTotalWidth() * 0.5 : 0.0;
2845   Вызывает UE::ZoneGraph::Editor::Private::SnapConnect( ShapeComp, DraggedPoint, SourceTransform, SourceTransform.TransformVector(SourceConnector->Normal), TargetPointWorldPosition, TargetPointWorldNormal, ConnectionSnapAngleCos, HalfLanesTotalWidth)
2855 Иначе
2858   Объявляет — FZoneShapePoint NewPoint = FZoneShapePoint(TargetShapePoints[0]);
2860   Вызывает UE::ZoneGraph::Editor::Private::SetPolygonPointLaneProfileToMatchSpline(NewPoint, TargetShapeComponent, ShapeComp)
2861   Вызывает TargetShapePoints.Add(NewPoint)
2863   Вызывает UE::ZoneGraph::Editor::Private::SetPointPositionRotation( TargetShapePoints.Last(0), TargetShapeCompTransform, SourceTransform.TransformPosition(DraggedPoint.Position), SourceTransform.TransformVector(SourceConnector->Normal))
2869   Вызывает UE::ZoneGraph::Editor::Private::SortPolygonPointsCounterclockwise(TargetShapeComponent)
2871   Вызывает TargetShapeComponent->UpdateShape()
```

<a id="sym-797415"></a>

## FZoneShapeComponentVisualizer::ClearAutoConnectingStatus

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2875 · function

```
void FZoneShapeComponentVisualizer::ClearAutoConnectingStatus()
```

AST · строки 2875–2879

```
2877 Записывает в bIsAutoConnecting значение false
2878 Записывает в AutoConnectState значение {}
```

<a id="sym-797416"></a>

## FZoneShapeComponentVisualizer::ClearAutoIntersectionStatus

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2881 · function

```
void FZoneShapeComponentVisualizer::ClearAutoIntersectionStatus()
```

AST · строки 2881–2885

```
2883 Записывает в bIsCreatingIntersection значение false
2884 Записывает в CreateIntersectionState значение {}
```

<a id="sym-797417"></a>

## FZoneShapeComponentVisualizer::CanAutoConnect

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2887 · function

```
bool FZoneShapeComponentVisualizer::CanAutoConnect(const UZoneShapeComponent * ShapeComp) const
```

AST · строки 2887–2890

```
2889 Возвращает ShapeComp->GetShapeType() == FZoneShapeType::Spline
```

<a id="sym-797418"></a>

## FZoneShapeComponentVisualizer::CanAutoCreateIntersection

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.cpp, строка 2892 · function

```
bool FZoneShapeComponentVisualizer::CanAutoCreateIntersection(const UZoneShapeComponent * ShapeComp) const
```

AST · строки 2892–2895

```
2894 Возвращает ShapeComp->GetShapeType() == FZoneShapeType::Spline
```

<a id="sym-797419"></a>

## UZoneShapeComponentVisualizerSelectionState::GetShapePropertyPath

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 41 · function

```
FComponentPropertyPath UZoneShapeComponentVisualizerSelectionState::GetShapePropertyPath() const
```

AST · строки 41–41

```
41 Возвращает ShapePropertyPath
```

<a id="sym-797420"></a>

## UZoneShapeComponentVisualizerSelectionState::SetShapePropertyPath

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 42 · function

```
void UZoneShapeComponentVisualizerSelectionState::SetShapePropertyPath(const FComponentPropertyPath & InShapePropertyPath)
```

Выполняет присваивание ShapePropertyPath из InShapePropertyPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в ShapePropertyPath значение InShapePropertyPath
```

<a id="sym-797421"></a>

## UZoneShapeComponentVisualizerSelectionState::GetSelectedPoints

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 43 · function

```
const TSet<int32> & UZoneShapeComponentVisualizerSelectionState::GetSelectedPoints() const
```

Границы Ctags · строки 43–43

```
43 Возвращает SelectedPoints
```

<a id="sym-797422"></a>

## UZoneShapeComponentVisualizerSelectionState::ModifySelectedPoints

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 44 · function

```
TSet<int32> & UZoneShapeComponentVisualizerSelectionState::ModifySelectedPoints()
```

Границы Ctags · строки 44–44

```
44 Возвращает SelectedPoints
```

<a id="sym-797423"></a>

## UZoneShapeComponentVisualizerSelectionState::GetLastPointIndexSelected

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 45 · function

```
int32 UZoneShapeComponentVisualizerSelectionState::GetLastPointIndexSelected() const
```

AST · строки 45–45

```
45 Возвращает LastPointIndexSelected
```

<a id="sym-797424"></a>

## UZoneShapeComponentVisualizerSelectionState::SetLastPointIndexSelected

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 46 · function

```
void UZoneShapeComponentVisualizerSelectionState::SetLastPointIndexSelected(const int32 InLastPointIndexSelected)
```

Выполняет присваивание LastPointIndexSelected из InLastPointIndexSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в LastPointIndexSelected значение InLastPointIndexSelected
```

<a id="sym-797425"></a>

## UZoneShapeComponentVisualizerSelectionState::GetSelectedSegmentIndex

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 47 · function

```
int32 UZoneShapeComponentVisualizerSelectionState::GetSelectedSegmentIndex() const
```

AST · строки 47–47

```
47 Возвращает SelectedSegmentIndex
```

<a id="sym-797426"></a>

## UZoneShapeComponentVisualizerSelectionState::SetSelectedSegmentIndex

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 48 · function

```
void UZoneShapeComponentVisualizerSelectionState::SetSelectedSegmentIndex(const int32 InSelectedSegmentIndex)
```

Выполняет присваивание SelectedSegmentIndex из InSelectedSegmentIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в SelectedSegmentIndex значение InSelectedSegmentIndex
```

<a id="sym-797427"></a>

## UZoneShapeComponentVisualizerSelectionState::GetSelectedSegmentPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 49 · function

```
FVector UZoneShapeComponentVisualizerSelectionState::GetSelectedSegmentPoint() const
```

AST · строки 49–49

```
49 Возвращает SelectedSegmentPoint
```

<a id="sym-797428"></a>

## UZoneShapeComponentVisualizerSelectionState::SetSelectedSegmentPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 50 · function

```
void UZoneShapeComponentVisualizerSelectionState::SetSelectedSegmentPoint(const FVector & InSelectedSegmentPoint)
```

Выполняет присваивание SelectedSegmentPoint из InSelectedSegmentPoint. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в SelectedSegmentPoint значение InSelectedSegmentPoint
```

<a id="sym-797429"></a>

## UZoneShapeComponentVisualizerSelectionState::GetSelectedSegmentT

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 51 · function

```
float UZoneShapeComponentVisualizerSelectionState::GetSelectedSegmentT() const
```

AST · строки 51–51

```
51 Возвращает SelectedSegmentT
```

<a id="sym-797430"></a>

## UZoneShapeComponentVisualizerSelectionState::SetSelectedSegmentT

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 52 · function

```
void UZoneShapeComponentVisualizerSelectionState::SetSelectedSegmentT(const float InSelectedSegmentT)
```

Выполняет присваивание SelectedSegmentT из InSelectedSegmentT. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в SelectedSegmentT значение InSelectedSegmentT
```

<a id="sym-797431"></a>

## UZoneShapeComponentVisualizerSelectionState::GetSelectedControlPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 53 · function

```
int32 UZoneShapeComponentVisualizerSelectionState::GetSelectedControlPoint() const
```

AST · строки 53–53

```
53 Возвращает SelectedControlPoint
```

<a id="sym-797432"></a>

## UZoneShapeComponentVisualizerSelectionState::SetSelectedControlPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 54 · function

```
void UZoneShapeComponentVisualizerSelectionState::SetSelectedControlPoint(const int32 InSelectedControlPoint)
```

Выполняет присваивание SelectedControlPoint из InSelectedControlPoint. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–54

```
54 Записывает в SelectedControlPoint значение InSelectedControlPoint
```

<a id="sym-797433"></a>

## UZoneShapeComponentVisualizerSelectionState::GetSelectedControlPointType

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 55 · function

```
FZoneShapeControlPointType UZoneShapeComponentVisualizerSelectionState::GetSelectedControlPointType() const
```

AST · строки 55–55

```
55 Возвращает SelectedControlPointType
```

<a id="sym-797434"></a>

## UZoneShapeComponentVisualizerSelectionState::SetSelectedControlPointType

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 56 · function

```
void UZoneShapeComponentVisualizerSelectionState::SetSelectedControlPointType(const FZoneShapeControlPointType InSelectedControlPointType)
```

Выполняет присваивание SelectedControlPointType из InSelectedControlPointType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в SelectedControlPointType значение InSelectedControlPointType
```

<a id="sym-797435"></a>

## HZoneShapeVisProxy::DECLARE_HIT_PROXY

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 88 · prototype

```
HZoneShapeVisProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-797436"></a>

## HZoneShapeVisProxy::HZoneShapeVisProxy

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 90 · function

```
HZoneShapeVisProxy::HZoneShapeVisProxy(const UActorComponent * InComponent,EHitProxyPriority InPriority=HPP_Wireframe)
```

AST · строки 90–92

```
91 Инициализирует — : HComponentVisProxy(InComponent, InPriority)
92 Пустое тело функции.
```

<a id="sym-797437"></a>

## HZoneShapeVisProxy::GetMouseCursor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 94 · function

```
EMouseCursor::Type HZoneShapeVisProxy::GetMouseCursor()
```

AST · строки 94–97

```
96 Возвращает EMouseCursor::CardinalCross
```

<a id="sym-797438"></a>

## HZoneShapePointProxy::DECLARE_HIT_PROXY

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 103 · prototype

```
HZoneShapePointProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-797439"></a>

## HZoneShapePointProxy::HZoneShapePointProxy

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 105 · function

```
HZoneShapePointProxy::HZoneShapePointProxy(const UActorComponent * InComponent,int32 InPointIndex)
```

AST · строки 105–108

```
106 Инициализирует — : HZoneShapeVisProxy(InComponent, HPP_Foreground) , PointIndex(InPointIndex)
108 Пустое тело функции.
```

<a id="sym-797440"></a>

## HZoneShapePointProxy::GetMouseCursor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 110 · function

```
EMouseCursor::Type HZoneShapePointProxy::GetMouseCursor()
```

AST · строки 110–113

```
112 Возвращает EMouseCursor::CardinalCross
```

<a id="sym-797441"></a>

## HZoneShapeSegmentProxy::DECLARE_HIT_PROXY

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 121 · prototype

```
HZoneShapeSegmentProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-797442"></a>

## HZoneShapeSegmentProxy::HZoneShapeSegmentProxy

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 123 · function

```
HZoneShapeSegmentProxy::HZoneShapeSegmentProxy(const UActorComponent * InComponent,int32 InSegmentIndex)
```

AST · строки 123–126

```
124 Инициализирует — : HZoneShapeVisProxy(InComponent) , SegmentIndex(InSegmentIndex)
126 Пустое тело функции.
```

<a id="sym-797443"></a>

## HZoneShapeSegmentProxy::GetMouseCursor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 128 · function

```
EMouseCursor::Type HZoneShapeSegmentProxy::GetMouseCursor()
```

AST · строки 128–131

```
130 Возвращает EMouseCursor::CardinalCross
```

<a id="sym-797444"></a>

## HZoneShapeControlPointProxy::DECLARE_HIT_PROXY

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 139 · prototype

```
HZoneShapeControlPointProxy::DECLARE_HIT_PROXY(UE_API)
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-797445"></a>

## HZoneShapeControlPointProxy::HZoneShapeControlPointProxy

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 141 · function

```
HZoneShapeControlPointProxy::HZoneShapeControlPointProxy(const UActorComponent * InComponent,int32 InPointIndex,bool bInInControlPoint)
```

AST · строки 141–145

```
142 Инициализирует — : HZoneShapeVisProxy(InComponent, HPP_Foreground) , PointIndex(InPointIndex) , bInControlPoint(bInInControlPoint)
145 Пустое тело функции.
```

<a id="sym-797446"></a>

## HZoneShapeControlPointProxy::GetMouseCursor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 147 · function

```
EMouseCursor::Type HZoneShapeControlPointProxy::GetMouseCursor()
```

AST · строки 147–150

```
149 Возвращает EMouseCursor::CardinalCross
```

<a id="sym-797447"></a>

## FZoneShapeComponentVisualizer::FZoneShapeComponentVisualizer

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 160 · prototype

```
UE_API FZoneShapeComponentVisualizer::FZoneShapeComponentVisualizer()
```

[Разбор связанной реализации](symbols-0798.md#sym-797352)

<a id="sym-797448"></a>

## FZoneShapeComponentVisualizer::~FZoneShapeComponentVisualizer

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 161 · prototype

```
UE_API FZoneShapeComponentVisualizer::~FZoneShapeComponentVisualizer()
```

[Разбор связанной реализации](symbols-0798.md#sym-797354)

<a id="sym-797449"></a>

## FZoneShapeComponentVisualizer::OnRegister

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 164 · prototype

```
UE_API void FZoneShapeComponentVisualizer::OnRegister()
```

[Разбор связанной реализации](symbols-0798.md#sym-797353)

Комментарий исходника

```
~ Begin FComponentVisualizer Interface
```

<a id="sym-797450"></a>

## FZoneShapeComponentVisualizer::DrawVisualization

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 165 · prototype

```
UE_API void FZoneShapeComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0798.md#sym-797356)

<a id="sym-797451"></a>

## FZoneShapeComponentVisualizer::VisProxyHandleClick

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 166 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * VisProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0798.md#sym-797362)

<a id="sym-797452"></a>

## FZoneShapeComponentVisualizer::DrawVisualizationHUD

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 167 · prototype

```
UE_API void FZoneShapeComponentVisualizer::DrawVisualizationHUD(const UActorComponent * Component,const FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0798.md#sym-797357)

<a id="sym-797453"></a>

## FZoneShapeComponentVisualizer::EndEditing

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 168 · prototype

```
UE_API void FZoneShapeComponentVisualizer::EndEditing()
```

[Разбор связанной реализации](symbols-0798.md#sym-797381)

<a id="sym-797454"></a>

## FZoneShapeComponentVisualizer::GetWidgetLocation

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 169 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::GetWidgetLocation(const FEditorViewportClient * ViewportClient,FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797365)

<a id="sym-797455"></a>

## FZoneShapeComponentVisualizer::GetCustomInputCoordinateSystem

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 170 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::GetCustomInputCoordinateSystem(const FEditorViewportClient * ViewportClient,FMatrix & OutMatrix) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797366)

<a id="sym-797456"></a>

## FZoneShapeComponentVisualizer::HandleInputDelta

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 171 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::HandleInputDelta(FEditorViewportClient * ViewportClient,FViewport * Viewport,FVector & DeltaTranslate,FRotator & DeltaRotate,FVector & DeltaScale)
```

[Разбор связанной реализации](symbols-0798.md#sym-797371)

<a id="sym-797457"></a>

## FZoneShapeComponentVisualizer::HandleInputKey

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 172 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::HandleInputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-0798.md#sym-797376)

<a id="sym-797458"></a>

## FZoneShapeComponentVisualizer::HandleBoxSelect

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 174 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::HandleBoxSelect(const FBox & InBox,FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0798.md#sym-797377)

Комментарий исходника

```
Handle box select input
```

<a id="sym-797459"></a>

## FZoneShapeComponentVisualizer::HandleFrustumSelect

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 176 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::HandleFrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0798.md#sym-797378)

Комментарий исходника

```
Handle frustum select input
```

<a id="sym-797460"></a>

## FZoneShapeComponentVisualizer::HasFocusOnSelectionBoundingBox

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 178 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::HasFocusOnSelectionBoundingBox(FBox & OutBoundingBox)
```

[Разбор связанной реализации](symbols-0798.md#sym-797379)

Комментарий исходника

```
Return whether focus on selection should focus on bounding box defined by active visualizer
```

<a id="sym-797461"></a>

## FZoneShapeComponentVisualizer::HandleSnapTo

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 180 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::HandleSnapTo(const bool bInAlign,const bool bInUseLineTrace,const bool bInUseBounds,const bool bInUsePivot,AActor * InDestination)
```

[Разбор связанной реализации](symbols-0798.md#sym-797380)

Комментарий исходника

```
Pass snap input to active visualizer
```

<a id="sym-797462"></a>

## FZoneShapeComponentVisualizer::GetEditedComponent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 182 · prototype

```
UE_API UActorComponent * FZoneShapeComponentVisualizer::GetEditedComponent() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797364)

Комментарий исходника

```
Get currently edited component, this is needed to reset the active visualizer after undo/redo
```

<a id="sym-797463"></a>

## FZoneShapeComponentVisualizer::GenerateContextMenu

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 183 · prototype

```
UE_API TSharedPtr<SWidget> FZoneShapeComponentVisualizer::GenerateContextMenu() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797407)

<a id="sym-797464"></a>

## FZoneShapeComponentVisualizer::IsVisualizingArchetype

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 184 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::IsVisualizingArchetype() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797367)

<a id="sym-797465"></a>

## FZoneShapeComponentVisualizer::GetEditedShapeComponent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 188 · prototype

```
UE_API UZoneShapeComponent * FZoneShapeComponentVisualizer::GetEditedShapeComponent() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797363)

Комментарий исходника

```
Get the shape component we are currently editing
```

<a id="sym-797466"></a>

## FZoneShapeComponentVisualizer::GetSelectedPoints

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 190 · function

```
const TSet<int32> & FZoneShapeComponentVisualizer::GetSelectedPoints() const
```

Границы Ctags · строки 190–194

```
192 Вызывает check(SelectionState)
193 Возвращает SelectionState->GetSelectedPoints()
```

<a id="sym-797467"></a>

## FZoneShapeComponentVisualizer::ZoneShapeConnectorRenderInfo::ZoneShapeConnectorRenderInfo

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 200 · function

```
FZoneShapeComponentVisualizer::ZoneShapeConnectorRenderInfo::ZoneShapeConnectorRenderInfo(FVector InPosition,FVector InFoward,FVector InUp)
```

AST · строки 200–206

```
201 Инициализирует — : Position(InPosition) , Foward(InFoward) , Up(InUp)
204 Пустое тело функции.
```

<a id="sym-797468"></a>

## FZoneShapeComponentVisualizer::IsAnySelectedPointIndexOutOfRange

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 219 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::IsAnySelectedPointIndexOutOfRange(const UZoneShapeComponent & Comp) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797368)

Комментарий исходника

```
Determine if any selected key index is out of range (perhaps because something external has modified the shape)
```

<a id="sym-797469"></a>

## FZoneShapeComponentVisualizer::IsSinglePointSelected

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 222 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::IsSinglePointSelected() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797370)

Комментарий исходника

```
Whether a single point is currently selected
```

<a id="sym-797470"></a>

## FZoneShapeComponentVisualizer::TransformSelectedControlPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 225 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::TransformSelectedControlPoint(const FVector & DeltaTranslate)
```

[Разбор связанной реализации](symbols-0798.md#sym-797374)

Комментарий исходника

```
Transforms selected control point by given translation
```

<a id="sym-797471"></a>

## FZoneShapeComponentVisualizer::TransformSelectedPoints

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 228 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::TransformSelectedPoints(const FEditorViewportClient * ViewportClient,const FVector & DeltaTranslate,const FRotator & DeltaRotate,const FVector & DeltaScale) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797375)

Комментарий исходника

```
Transforms selected points by given delta translation, rotation and scale.
```

<a id="sym-797472"></a>

## FZoneShapeComponentVisualizer::ChangeSelectionState

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 231 · prototype

```
UE_API void FZoneShapeComponentVisualizer::ChangeSelectionState(int32 Index,bool bIsCtrlHeld) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797359)

Комментарий исходника

```
Update the key selection state of the visualizer
```

<a id="sym-797473"></a>

## FZoneShapeComponentVisualizer::DuplicatePointForAltDrag

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 234 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::DuplicatePointForAltDrag(const FVector & InDrag) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797387)

Комментарий исходника

```
Alt-drag: duplicates the selected point
```

<a id="sym-797474"></a>

## FZoneShapeComponentVisualizer::SplitSegment

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 237 · prototype

```
UE_API void FZoneShapeComponentVisualizer::SplitSegment(const int32 InSegmentIndex,const float SegmentSplitT,UZoneShapeComponent * ShapeComp=nullptr) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797388)

Комментарий исходника

```
Split segment using given interpolation value, selects the new point
```

<a id="sym-797475"></a>

## FZoneShapeComponentVisualizer::AddSegment

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 240 · prototype

```
UE_API void FZoneShapeComponentVisualizer::AddSegment(const FVector & InWorldPos,const int32 InSelectedIndex,UZoneShapeComponent * InShapeComp=nullptr) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797389)

Комментарий исходника

```
Add segment using given position and index, selects the new point
```

<a id="sym-797476"></a>

## FZoneShapeComponentVisualizer::DuplicateSelectedPoints

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 243 · prototype

```
UE_API void FZoneShapeComponentVisualizer::DuplicateSelectedPoints(const FVector & WorldOffset=FVector::ZeroVector,bool bInsertAfter=true) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797385)

Комментарий исходника

```
Duplicates selected points and selects them.
```

<a id="sym-797477"></a>

## FZoneShapeComponentVisualizer::UpdateSelectedShapeComponent

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 246 · prototype

```
UE_API const UZoneShapeComponent * FZoneShapeComponentVisualizer::UpdateSelectedShapeComponent(const HComponentVisProxy * VisProxy)
```

[Разбор связанной реализации](symbols-0798.md#sym-797360)

Комментарий исходника

```
Updates the component and selected properties if the component has changed
```

<a id="sym-797478"></a>

## FZoneShapeComponentVisualizer::GetLastSelectedPointRotation

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 249 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::GetLastSelectedPointRotation(FQuat & OutRotation) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797361)

Комментарий исходника

```
Returns the rotation of last selected point, or false if last selection is not valid.
```

<a id="sym-797479"></a>

## FZoneShapeComponentVisualizer::OnDeletePoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 251 · prototype

```
UE_API void FZoneShapeComponentVisualizer::OnDeletePoint() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797390)

<a id="sym-797480"></a>

## FZoneShapeComponentVisualizer::CanDeletePoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 252 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::CanDeletePoint() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797392)

<a id="sym-797481"></a>

## FZoneShapeComponentVisualizer::OnDuplicatePoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 255 · prototype

```
UE_API void FZoneShapeComponentVisualizer::OnDuplicatePoint() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797382)

Комментарий исходника

```
Duplicates selected points in place
```

<a id="sym-797482"></a>

## FZoneShapeComponentVisualizer::IsPointSelectionValid

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 256 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::IsPointSelectionValid() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797393)

<a id="sym-797483"></a>

## FZoneShapeComponentVisualizer::OnAddPointToSegment

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 258 · prototype

```
UE_API void FZoneShapeComponentVisualizer::OnAddPointToSegment() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797384)

<a id="sym-797484"></a>

## FZoneShapeComponentVisualizer::CanAddPointToSegment

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 259 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::CanAddPointToSegment() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797383)

<a id="sym-797485"></a>

## FZoneShapeComponentVisualizer::OnSetPointType

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 261 · prototype

```
UE_API void FZoneShapeComponentVisualizer::OnSetPointType(FZoneShapePointType Type) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797394)

<a id="sym-797486"></a>

## FZoneShapeComponentVisualizer::IsPointTypeSet

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 262 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::IsPointTypeSet(FZoneShapePointType Type) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797395)

<a id="sym-797487"></a>

## FZoneShapeComponentVisualizer::OnSelectAllPoints

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 264 · prototype

```
UE_API void FZoneShapeComponentVisualizer::OnSelectAllPoints() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797396)

<a id="sym-797488"></a>

## FZoneShapeComponentVisualizer::CanSelectAllPoints

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 265 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::CanSelectAllPoints() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797397)

<a id="sym-797489"></a>

## FZoneShapeComponentVisualizer::OnBreakAtPointNewActors

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 267 · prototype

```
UE_API void FZoneShapeComponentVisualizer::OnBreakAtPointNewActors() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797398)

<a id="sym-797490"></a>

## FZoneShapeComponentVisualizer::OnBreakAtPointNewComponents

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 268 · prototype

```
UE_API void FZoneShapeComponentVisualizer::OnBreakAtPointNewComponents() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797399)

<a id="sym-797491"></a>

## FZoneShapeComponentVisualizer::CanBreakAtPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 269 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::CanBreakAtPoint() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797402)

<a id="sym-797492"></a>

## FZoneShapeComponentVisualizer::OnBreakAtSegmentNewActors

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 271 · prototype

```
UE_API void FZoneShapeComponentVisualizer::OnBreakAtSegmentNewActors() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797403)

<a id="sym-797493"></a>

## FZoneShapeComponentVisualizer::OnBreakAtSegmentNewComponents

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 272 · prototype

```
UE_API void FZoneShapeComponentVisualizer::OnBreakAtSegmentNewComponents() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797404)

<a id="sym-797494"></a>

## FZoneShapeComponentVisualizer::CanBreakAtSegment

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 273 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::CanBreakAtSegment() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797406)

<a id="sym-797495"></a>

## FZoneShapeComponentVisualizer::GenerateShapePointTypeSubMenu

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 275 · prototype

```
UE_API void FZoneShapeComponentVisualizer::GenerateShapePointTypeSubMenu(FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797408)

<a id="sym-797496"></a>

## FZoneShapeComponentVisualizer::GenerateSnapAlignSubMenu

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 277 · prototype

```
UE_API void FZoneShapeComponentVisualizer::GenerateSnapAlignSubMenu(FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797409)

<a id="sym-797497"></a>

## FZoneShapeComponentVisualizer::GenerateBreakAtPointSubMenu

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 278 · prototype

```
UE_API void FZoneShapeComponentVisualizer::GenerateBreakAtPointSubMenu(FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797410)

<a id="sym-797498"></a>

## FZoneShapeComponentVisualizer::GenerateBreakAtSegmentSubMenu

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 279 · prototype

```
UE_API void FZoneShapeComponentVisualizer::GenerateBreakAtSegmentSubMenu(FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797411)

<a id="sym-797499"></a>

## FZoneShapeComponentVisualizer::AddReferencedObjects

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 282 · prototype

```
UE_API void FZoneShapeComponentVisualizer::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0798.md#sym-797355)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-797500"></a>

## FZoneShapeComponentVisualizer::GetReferencerName

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 283 · function

```
FString FZoneShapeComponentVisualizer::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FZoneShapeComponentVisualizer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает TEXT("FZoneShapeComponentVisualizer")
```

<a id="sym-797501"></a>

## FZoneShapeComponentVisualizer::BreakAtPoint

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 344 · prototype

```
UE_API TArray<UZoneShapeComponent * > FZoneShapeComponentVisualizer::BreakAtPoint(bool bCreateNewActor,UZoneShapeComponent * ShapeComp=nullptr) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797400)

<a id="sym-797502"></a>

## FZoneShapeComponentVisualizer::BreakAtSegment

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 345 · prototype

```
UE_API void FZoneShapeComponentVisualizer::BreakAtSegment(bool bCreateNewActor) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797405)

<a id="sym-797503"></a>

## FZoneShapeComponentVisualizer::DetectCloseByShapeForAutoConnection

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 347 · prototype

```
UE_API void FZoneShapeComponentVisualizer::DetectCloseByShapeForAutoConnection(const UZoneShapeComponent * ShapeComp,const FZoneShapePoint & DraggedPoint)
```

[Разбор связанной реализации](symbols-0798.md#sym-797372)

<a id="sym-797504"></a>

## FZoneShapeComponentVisualizer::DetectCloseByShapeForAutoIntersectionCreation

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 348 · prototype

```
UE_API void FZoneShapeComponentVisualizer::DetectCloseByShapeForAutoIntersectionCreation(const UZoneShapeComponent * ShapeComp,const FZoneShapePoint & DraggedPoint)
```

[Разбор связанной реализации](symbols-0798.md#sym-797373)

<a id="sym-797505"></a>

## FZoneShapeComponentVisualizer::CreateIntersection

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 350 · prototype

```
UE_API void FZoneShapeComponentVisualizer::CreateIntersection(UZoneShapeComponent * ShapeComp)
```

[Разбор связанной реализации](symbols-0798.md#sym-797412)

<a id="sym-797506"></a>

## FZoneShapeComponentVisualizer::CreateIntersectionForSplineShape

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 351 · prototype

```
UE_API void FZoneShapeComponentVisualizer::CreateIntersectionForSplineShape(UZoneShapeComponent * ShapeComp,FZoneShapePoint & DraggedPoint,bool DestroyCoveredShape=true)
```

[Разбор связанной реализации](symbols-0798.md#sym-797413)

<a id="sym-797507"></a>

## FZoneShapeComponentVisualizer::CreateIntersectionForPolygonShape

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 352 · prototype

```
UE_API void FZoneShapeComponentVisualizer::CreateIntersectionForPolygonShape(UZoneShapeComponent * ShapeComp,FZoneShapePoint & DraggedPoint)
```

[Разбор связанной реализации](symbols-0798.md#sym-797414)

<a id="sym-797508"></a>

## FZoneShapeComponentVisualizer::ClearAutoConnectingStatus

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 354 · prototype

```
UE_API void FZoneShapeComponentVisualizer::ClearAutoConnectingStatus()
```

[Разбор связанной реализации](symbols-0798.md#sym-797415)

<a id="sym-797509"></a>

## FZoneShapeComponentVisualizer::ClearAutoIntersectionStatus

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 355 · prototype

```
UE_API void FZoneShapeComponentVisualizer::ClearAutoIntersectionStatus()
```

[Разбор связанной реализации](symbols-0798.md#sym-797416)

<a id="sym-797510"></a>

## FZoneShapeComponentVisualizer::CanAutoConnect

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 357 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::CanAutoConnect(const UZoneShapeComponent * ShapeComp) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797417)

<a id="sym-797511"></a>

## FZoneShapeComponentVisualizer::CanAutoCreateIntersection

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Private/ZoneShapeComponentVisualizer.h, строка 358 · prototype

```
UE_API bool FZoneShapeComponentVisualizer::CanAutoCreateIntersection(const UZoneShapeComponent * ShapeComp) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797418)

<a id="sym-797512"></a>

## FZoneGraphEditorModule::StartupModule

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Public/ZoneGraphEditorModule.h, строка 19 · prototype

```
void FZoneGraphEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0798.md#sym-797102)

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-797513"></a>

## FZoneGraphEditorModule::ShutdownModule

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Public/ZoneGraphEditorModule.h, строка 20 · prototype

```
void FZoneGraphEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0798.md#sym-797103)

<a id="sym-797514"></a>

## FZoneGraphEditorModule::RegisterComponentVisualizer

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Public/ZoneGraphEditorModule.h, строка 23 · prototype

```
void FZoneGraphEditorModule::RegisterComponentVisualizer(FName ComponentClassName,TSharedPtr<FComponentVisualizer> Visualizer)
```

[Разбор связанной реализации](symbols-0798.md#sym-797104)

<a id="sym-797515"></a>

## FZoneGraphEditorModule::RegisterMenus

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Public/ZoneGraphEditorModule.h, строка 24 · prototype

```
void FZoneGraphEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0798.md#sym-797105)

<a id="sym-797516"></a>

## FZoneGraphEditorModule::OnBuildZoneGraph

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/Public/ZoneGraphEditorModule.h, строка 26 · prototype

```
void FZoneGraphEditorModule::OnBuildZoneGraph()
```

[Разбор связанной реализации](symbols-0798.md#sym-797106)

<a id="sym-797517"></a>

## IZoneGraphTestSuite::Get

Plugins/Runtime/ZoneGraph/Source/ZoneGraphTestSuite/Public/ZoneGraphTestSuite.h, строка 22 · function

```
IZoneGraphTestSuite & IZoneGraphTestSuite::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked<IZoneGraphTestSuite>("ZoneGraphTestSuite")
```

<a id="sym-797518"></a>

## IZoneGraphTestSuite::IsAvailable

Plugins/Runtime/ZoneGraph/Source/ZoneGraphTestSuite/Public/ZoneGraphTestSuite.h, строка 32 · function

```
bool IZoneGraphTestSuite::IsAvailable()
```

AST · строки 32–35

```
34 Возвращает FModuleManager::Get().IsModuleLoaded("ZoneGraphTestSuite")
```

<a id="sym-797519"></a>

## UE::ZoneGraphAnnotations::CalculateCost

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 24 · function

```
float UE::ZoneGraphAnnotations::CalculateCost(const float CurrentCost,const float Distance,const float DangerCost)
```

AST · строки 24–32

```
27 Если (FMath::IsNearlyZero(CurrentCost) && FMath::IsNearlyZero(DangerCost))
29   Возвращает 0.0f
31 Возвращает CurrentCost + Distance * (1.0f + DangerCost)
```

<a id="sym-797520"></a>

## UZoneGraphDisturbanceAnnotation::UZoneGraphDisturbanceAnnotation

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 38 · function

```
UZoneGraphDisturbanceAnnotation::UZoneGraphDisturbanceAnnotation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 38–41

```
39 Инициализирует — : UZoneGraphAnnotationComponent(ObjectInitializer)
40 Пустое тело функции.
```

<a id="sym-797521"></a>

## UZoneGraphDisturbanceAnnotation::PostSubsystemsInitialized

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 43 · function

```
void UZoneGraphDisturbanceAnnotation::PostSubsystemsInitialized()
```

AST · строки 43–49

```
45 Вызывает Super::PostSubsystemsInitialized()
47 Записывает в ZoneGraphSubsystem значение UWorld::GetSubsystem<UZoneGraphSubsystem>(GetWorld())
48 Вызывает checkf(ZoneGraphSubsystem, TEXT("Expecting ZoneGraphSubsystem to be present."))
```

<a id="sym-797522"></a>

## UZoneGraphDisturbanceAnnotation::TickAnnotation

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 51 · function

```
void UZoneGraphDisturbanceAnnotation::TickAnnotation(const float DeltaTime,FZoneGraphAnnotationTagContainer & AnnotationTagContainer)
```

AST · строки 51–91

```
54 Цикл — for (int32 Index = 0; Index < Dangers.Num(); Index++)
56   Объявляет — FZoneGraphDisturbanceArea& Danger = Dangers[Index];
57   Обновляет Danger.Duration операцией -= с DeltaTime
58   Если (Danger.Duration < 0.0f)
60     Вызывает Dangers.RemoveAtSwap(Index)
61     Операция — Index--
62     Записывает в bDisturbancesChanged значение true
67 Если (bDisturbancesChanged)
69   Вызывает UpdateDangerLanes()
70   Записывает в bDisturbancesChanged значение false
72   Вызывает UpdateAnnotationTags(AnnotationTagContainer)
75 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
76   Если (bEnableDebugDrawing)
78     Объявляет — FVector ViewLocation = FVector::ZeroVector;
79     Объявляет — FRotator ViewRotation = FRotator::ZeroRotator;
80     Вызывает GetFirstViewPoint(ViewLocation, ViewRotation)
83     Объявляет — const float UpdateThreshold = GetMaxDebugDrawDistance() * 0.25f;
84     Если (FVector::DistSquared(LastDebugDrawLocation, ViewLocation) > FMath::Square(UpdateThreshold))
86       Вызывает MarkRenderStateDirty()
```

<a id="sym-797523"></a>

## UZoneGraphDisturbanceAnnotation::UpdateDangerLanes

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 93 · function

```
void UZoneGraphDisturbanceAnnotation::UpdateDangerLanes()
```

AST · строки 93–159

```
95 Вызывает checkf(ZoneGraphSubsystem, TEXT("Expecting ZoneGraphSubsystem to be present."))
97 Перебор — for (FZoneGraphDataEscapeGraph& EscapeGraph : EscapeGraphs)
99   Если (EscapeGraph.bInUse)
101     Вызывает EscapeGraph.LanesToEscapeLookup.Reset()
102     Вызывает EscapeGraph.LanesToEscape.Reset()
107 Объявляет — auto FindOverlappingLambda = [this](const FVector& Position, const float Radius, const FZoneGraphTag Tag) { const FBox QueryBounds = FBox::BuildAABB(Position, FVector(Radius)); TArray<FZoneGraphLaneHandle> OverlappingLanes; if (ZoneGraphSubsystem->FindOverlappingLanes(QueryBounds, AffectedLaneTags, OverlappingLanes)) { for (const FZoneGraphLaneHandle& LaneHandle : OverlappingLanes) { if (!EscapeGraphs.IsValidIndex(LaneHandle.DataHandle.Index)) { continue; } FZoneGraphDataEscapeGraph& EscapeGraph = EscapeGraphs[LaneHandle.DataHandle.Index]; check(EscapeGraph.bInUse); // Add new lane if not added already. if (const int32* EscapeLaneIndex = EscapeGraph.LanesToEscapeLookup.Find(LaneHandle.Index)) { // Update existing EscapeGraph.LanesToEscape[*EscapeLaneIndex].Tags.Add(Tag); } else { // Add new const int32 Index = EscapeGraph.LanesToEscape.Emplace(LaneHandle.Index); EscapeGraph.LanesToEscapeLookup.Add(LaneHandle.Index, Index); EscapeGraph.LanesToEscape[Index].Tags.Add(Tag); } } } };
140 Перебор — for (const FZoneGraphDisturbanceArea& Danger : Dangers)
142   Вызывает FindOverlappingLambda(Danger.Position, Danger.Radius, DangerAnnotationTag)
145 Перебор — for (const FZoneGraphObstacleDisturbanceArea& Obstacle : Obstacles)
147   Вызывает FindOverlappingLambda(Obstacle.Position, Obstacle.Radius, ObstacleAnnotationTag)
150 Перебор — for (FZoneGraphDataEscapeGraph& EscapeGraph : EscapeGraphs)
152   Если (EscapeGraph.bInUse)
154     Вызывает CalculateEscapeGraph(EscapeGraph)
158 Вызывает MarkRenderStateDirty()
```

<a id="sym-797524"></a>

## UZoneGraphDisturbanceAnnotation::UpdateDangerLanes::__anonbe5a47540102

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 108 · function

```
UZoneGraphDisturbanceAnnotation::UpdateDangerLanes::__anonbe5a47540102(const FVector& Position, const float Radius, const FZoneGraphTag Tag)
```

Лямбда AST · строки 108–138

```
107 Захват лямбды — [this]
109 Объявляет — const FBox QueryBounds = FBox::BuildAABB(Position, FVector(Radius));
111 Объявляет — TArray<FZoneGraphLaneHandle> OverlappingLanes;
112 Если (ZoneGraphSubsystem->FindOverlappingLanes(QueryBounds, AffectedLaneTags, OverlappingLanes))
114   Перебор — for (const FZoneGraphLaneHandle& LaneHandle : OverlappingLanes)
116     Если (!EscapeGraphs.IsValidIndex(LaneHandle.DataHandle.Index))
118       Переходит к следующей итерации — continue;
120     Объявляет — FZoneGraphDataEscapeGraph& EscapeGraph = EscapeGraphs[LaneHandle.DataHandle.Index];
121     Вызывает check(EscapeGraph.bInUse)
124     Если (const int32* EscapeLaneIndex = EscapeGraph.LanesToEscapeLookup.Find(LaneHandle.Index))
127       Вызывает EscapeGraph.LanesToEscape[*EscapeLaneIndex].Tags.Add(Tag)
129     Иначе
132       Объявляет — const int32 Index = EscapeGraph.LanesToEscape.Emplace(LaneHandle.Index);
133       Вызывает EscapeGraph.LanesToEscapeLookup.Add(LaneHandle.Index, Index)
134       Вызывает EscapeGraph.LanesToEscape[Index].Tags.Add(Tag)
```

<a id="sym-797525"></a>

## UZoneGraphDisturbanceAnnotation::CalculateEscapeGraph

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 161 · function

```
void UZoneGraphDisturbanceAnnotation::CalculateEscapeGraph(FZoneGraphDataEscapeGraph & EscapeGraph)
```

AST · строки 161–525

```
163 Вызывает checkf(ZoneGraphSubsystem, TEXT("Expecting ZoneGraphSubsystem to be present."))
164 Объявляет — const FZoneGraphStorage* ZoneStorage = ZoneGraphSubsystem->GetZoneGraphStorage(EscapeGraph.DataHandle);
165 Если (!ZoneStorage)
167   Вызывает UE_LOGF(LogZoneGraphAnnotations, Error, "%ls: %ls Could not find ZoneStorage.", ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(this))
168   Завершает вызов без значения
171 Операция — struct FEscapeNode { FEscapeNode() = default; FEscapeNode(const int32 InLaneIndex, const float InEscapeCost, const uint8 InSpanIndex, const int32 InExitLaneIndex, const EZoneLaneLinkType InExitLinkType) : EscapeLaneIndex(InLaneIndex), ExitLaneIndex(InExitLaneIndex), EscapeCost(InEscapeCost), SpanIndex(InSpanIndex), ExitLinkType(InExitLinkType) {} bool operator<(const FEscapeNode& Other) const { return EscapeCost < Other.EscapeCost; } // Lane index in FZoneGraphDataEscapeGraph::LanesToEscape int32 EscapeLaneIndex = 0; // Exit lane index in ZoneGraph data. int32 ExitLaneIndex = INDEX_NONE; // Cumulative cost of reaching this node. float EscapeCost = 0.0f; // Disturbance lane span index (start/end) uint8 SpanIndex = 0; EZoneLaneLinkType ExitLinkType = EZoneLaneLinkType::None; }
191 Объявляет — TArray<FEscapeNode> DisturbanceHeap;
192 Объявляет — TArray<FZoneGraphLinkedLane> LinkedLanes;
195 Объявляет — auto AddSearchStart = [this, ZoneStorage, &LinkedLanes, &EscapeGraph, &DisturbanceHeap](const int32 EscapeLaneIndex) { FZoneGraphEscapeLaneAction& EscapeLane = EscapeGraph.LanesToEscape[EscapeLaneIndex]; const FZoneGraphLaneHandle LaneHandle(EscapeLane.LaneIndex, EscapeGraph.DataHandle); // Check if the lane leads out of the danger zone, and add as a starting point for the search. for (uint8 SpanIndex = 0; SpanIndex < EscapeLane.SpanCount; SpanIndex += (EscapeLane.SpanCount - 1)) { FZoneGraphEscapeLaneSpan& Span = EscapeLane.Spans[SpanIndex]; const EZoneLaneLinkType ExitLinkType = SpanIndex == 0 ? EZoneLaneLinkType::Incoming : EZoneLaneLinkType::Outgoing; UE::ZoneGraph::Query::GetLinkedLanes(*ZoneStorage, LaneHandle, ExitLinkType, EZoneLaneLinkFlags::All, EZoneLaneLinkFlags::None, LinkedLanes); for (const FZoneGraphLinkedLane& LinkedLane : LinkedLanes) { // If the linked lane is not part of the lanes to escape and passes the escape lanes filter, add this avoided lane as start for the search. if (!EscapeGraph.LanesToEscapeLookup.Contains(LinkedLane.DestLane.Index)) { const FZoneLaneData& DestLane = ZoneStorage->Lanes[LinkedLane.DestLane.Index]; if (EscapeLaneTags.Pass(DestLane.Tags)) { DisturbanceHeap.Emplace(EscapeLaneIndex, /*EscapeCost*/0.0f, SpanIndex, LinkedLane.DestLane.Index, ExitLinkType); Span.bLeadsToExit = true; Span.ExitLinkType = ExitLinkType; Span.EscapeCost = 0.0f; Span.ExitLaneIndex = LinkedLane.DestLane.Index; Span.bReverseLaneDirection = ExitLinkType == EZoneLaneLinkType::Incoming; break; } } } } };
230 Объявляет — const float InvIdealSpanLength = 1.0f / FMath::Max(1.0f, IdealSpanLength);
231 Объявляет — float LowestLaneDanger = MAX_flt;
233 Цикл — for (int32 EscapeLaneIndex = 0; EscapeLaneIndex < EscapeGraph.LanesToEscape.Num(); EscapeLaneIndex++)
235   Объявляет — FZoneGraphEscapeLaneAction& EscapeLane = EscapeGraph.LanesToEscape[EscapeLaneIndex];
236   Объявляет — const FZoneGraphLaneHandle LaneHandle(EscapeLane.LaneIndex, EscapeGraph.DataHandle);
237   Объявляет — const FZoneLaneData& Lane = ZoneStorage->Lanes[EscapeLane.LaneIndex];
239   Объявляет — float LaneLength = 0.0f;
240   Вызывает UE::ZoneGraph::Query::GetLaneLength(*ZoneStorage, LaneHandle, LaneLength)
243   Записывает в EscapeLane.SpanCount значение FMath::Clamp((uint8)FMath::CeilToInt(LaneLength * InvIdealSpanLength), (uint8)2, FZoneGraphEscapeLaneAction::MaxSpans)
245   Объявляет — FVector PrevPosition = ZoneStorage->LanePoints[Lane.PointsBegin];
246   Объявляет — float PrevDistance = 0.0f;
248   Объявляет — float AccumulatedDanger = 0.0f;
250   Цикл — for (uint8 SpanIndex = 0; SpanIndex < EscapeLane.SpanCount; SpanIndex++)
252     Объявляет — FZoneGraphEscapeLaneSpan& Span = EscapeLane.Spans[SpanIndex];
254     Объявляет — const float SpanEndFraction = (float)(SpanIndex + 1) / (float)EscapeLane.SpanCount;
255     Объявляет — const float Distance = LaneLength * SpanEndFraction;
258     Объявляет — FZoneGraphLaneLocation LaneLocation;
259     Вызывает UE::ZoneGraph::Query::CalculateLocationAlongLane(*ZoneStorage, EscapeLane.LaneIndex, Distance, LaneLocation)
262     Объявляет — FZoneGraphLaneLocation MidLaneLocation;
263     Вызывает UE::ZoneGraph::Query::CalculateLocationAlongLane(*ZoneStorage, EscapeLane.LaneIndex, (PrevDistance + Distance) * 0.5f, MidLaneLocation)
265     Записывает в Span.Position значение MidLaneLocation.Position
266     Записывает в Span.Direction значение MidLaneLocation.Tangent
267     Записывает в Span.SplitDistance значение Distance
268     Записывает в Span.EscapeCost значение MAX_flt
269     Записывает в Span.bReverseLaneDirection значение false
270     Записывает в Span.bLeadsToExit значение false
273     Записывает в Span.Danger значение 0.0f
274     Перебор — for (const FZoneGraphDisturbanceArea& Danger : Dangers)
276       Объявляет — const FVector ClosestPoint = FMath::ClosestPointOnSegment(Danger.Position, PrevPosition, LaneLocation.Position);
277       Объявляет — const float DangerCost = FloatCastChecked<float>(1. - FMath::Min(FVector::Dist2D(Danger.Position, ClosestPoint) / Danger.Radius, 1.), UE::LWC::DefaultFloatPrecision);
278       Записывает в Span.Danger значение FMath::Max(Span.Danger, DangerCost)
281     Перебор — for (const FZoneGraphObstacleDisturbanceArea& Obstacle : Obstacles)
283       Объявляет — const FVector ClosestPoint = FMath::ClosestPointOnSegment(Obstacle.Position, PrevPosition, LaneLocation.Position);
284       Объявляет — const float DangerCost = FloatCastChecked<float>(1. - FMath::Min(FVector::Dist2D(Obstacle.Position, ClosestPoint) / Obstacle.Radius, 1.), UE::LWC::DefaultFloatPrecision);
285       Записывает в Span.Danger значение FMath::Max(Span.Danger, DangerCost)
288     Обновляет AccumulatedDanger операцией += с Span.Danger
290     Записывает в PrevPosition значение LaneLocation.Position
291     Записывает в PrevDistance значение Distance
294   Записывает в LowestLaneDanger значение FMath::Min(LowestLaneDanger, AccumulatedDanger)
296   Записывает в EscapeLane.LaneLength значение LaneLength
298   Вызывает AddSearchStart(EscapeLaneIndex)
303 Если (DisturbanceHeap.IsEmpty() && EscapeGraph.LanesToEscape.Num() > 0)
306   Объявляет — const float ExitDangerThreshold = LowestLaneDanger + KINDA_SMALL_NUMBER;
307   Цикл — for (int32 EscapeLaneIndex = 0; EscapeLaneIndex < EscapeGraph.LanesToEscape.Num(); EscapeLaneIndex++)
309     Объявляет — FZoneGraphEscapeLaneAction& EscapeLane = EscapeGraph.LanesToEscape[EscapeLaneIndex];
311     Объявляет — float AccumulatedDanger = 0.0f;
312     Цикл — for (uint8 SpanIndex = 0; SpanIndex < EscapeLane.SpanCount; SpanIndex++)
314       Объявляет — FZoneGraphEscapeLaneSpan& Span = EscapeLane.Spans[SpanIndex];
315       Обновляет AccumulatedDanger операцией += с Span.Danger
318     Если (AccumulatedDanger < ExitDangerThreshold)
320       Вызывает EscapeGraph.LanesToEscape.RemoveAt(EscapeLaneIndex)
321       Операция — EscapeLaneIndex--
326   Вызывает EscapeGraph.LanesToEscapeLookup.Reset()
327   Цикл — for (int32 EscapeLaneIndex = 0; EscapeLaneIndex < EscapeGraph.LanesToEscape.Num(); EscapeLaneIndex++)
329     Объявляет — const FZoneGraphEscapeLaneAction& EscapeLane = EscapeGraph.LanesToEscape[EscapeLaneIndex];
330     Вызывает EscapeGraph.LanesToEscapeLookup.Add(EscapeLane.LaneIndex, EscapeLaneIndex)
334   Цикл — for (int32 EscapeLaneIndex = 0; EscapeLaneIndex < EscapeGraph.LanesToEscape.Num(); EscapeLaneIndex++)
336     Вызывает AddSearchStart(EscapeLaneIndex)
345 Объявляет — static constexpr float DangerPenalty = 10.0f;
346 Объявляет — static constexpr float AdjacentPenalty = 2.0f;
348 Вызывает DisturbanceHeap.Heapify()
350 Цикл с условием — while (DisturbanceHeap.Num() > 0)
352   Объявляет — FEscapeNode Node = DisturbanceHeap.HeapTop();
353   Вызывает DisturbanceHeap.HeapPopDiscard()
355   Объявляет — FZoneGraphEscapeLaneAction& EscapeLane = EscapeGraph.LanesToEscape[Node.EscapeLaneIndex];
356   Объявляет — FZoneGraphEscapeLaneSpan& Span = EscapeLane.Spans[Node.SpanIndex];
357   Объявляет — const FZoneLaneData& CurrentLane = ZoneStorage->Lanes[EscapeLane.LaneIndex];
358   Объявляет — const bool bIsCurrentEscapeLane = EscapeLaneTags.Pass(CurrentLane.Tags);
360   Объявляет — bool bAdvanceToNextLane = false;
362   Если (Node.ExitLinkType == EZoneLaneLinkType::Incoming || Node.ExitLinkType == EZoneLaneLinkType::Outgoing)
364     Объявляет — const uint8 LastSpan = Node.ExitLinkType == EZoneLaneLinkType::Incoming ? (EscapeLane.SpanCount - 1) : 0;
366     Если (Node.SpanIndex != LastSpan)
369       Объявляет — const uint8 NextSpanIndex = Node.ExitLinkType == EZoneLaneLinkType::Incoming ? (Node.SpanIndex + 1) : (Node.SpanIndex - 1);
370       Объявляет — FZoneGraphEscapeLaneSpan& NextSpan = EscapeLane.Spans[NextSpanIndex];
371       Объявляет — const float Danger = (Span.Danger + NextSpan.Danger) * 0.5f;
372       Объявляет — const float Distance = FloatCastChecked<float>(FVector::Distance(Span.Position, NextSpan.Position), UE::LWC::DefaultFloatPrecision);
373       Объявляет — const float NextCost = UE::ZoneGraphAnnotations::CalculateCost(Node.EscapeCost, Distance, Danger * DangerPenalty);
374       Если (NextCost < NextSpan.EscapeCost)
376         Записывает в NextSpan.EscapeCost значение NextCost
377         Записывает в NextSpan.bReverseLaneDirection значение Node.ExitLinkType == EZoneLaneLinkType::Incoming
378         Записывает в NextSpan.ExitLinkType значение Node.ExitLinkType
379         Записывает в NextSpan.ExitLaneIndex значение Node.ExitLaneIndex
380         Вызывает DisturbanceHeap.HeapPush(FEscapeNode(Node.EscapeLaneIndex, NextCost, NextSpanIndex, Node.ExitLaneIndex, Node.ExitLinkType))
383     Иначе
386       Записывает в bAdvanceToNextLane значение true
389   Иначе
389     Если (Node.ExitLinkType == EZoneLaneLinkType::Adjacent)
392       Если (Node.SpanIndex > 0)
394         Объявляет — const uint8 NextSpanIndex = Node.SpanIndex - 1;
395         Объявляет — FZoneGraphEscapeLaneSpan& NextSpan = EscapeLane.Spans[NextSpanIndex];
396         Объявляет — const float Danger = (Span.Danger + NextSpan.Danger) * 0.5f;
397         Объявляет — const float Distance = FloatCastChecked<float>(FVector::Distance(Span.Position, NextSpan.Position), UE::LWC::DefaultFloatPrecision);
398         Объявляет — const float NextCost = UE::ZoneGraphAnnotations::CalculateCost(Node.EscapeCost, Distance, Danger * DangerPenalty);
399         Если (NextCost < NextSpan.EscapeCost)
401           Записывает в NextSpan.EscapeCost значение NextCost
402           Записывает в NextSpan.bReverseLaneDirection значение true
403           Записывает в NextSpan.ExitLinkType значение Node.ExitLinkType
404           Записывает в NextSpan.ExitLaneIndex значение Node.ExitLaneIndex
405           Вызывает DisturbanceHeap.HeapPush(FEscapeNode(Node.EscapeLaneIndex, NextCost, NextSpanIndex, Node.ExitLaneIndex, Node.ExitLinkType))
409       Если (Node.SpanIndex < (EscapeLane.SpanCount - 1))
411         Объявляет — const uint8 NextSpanIndex = Node.SpanIndex + 1;
412         Объявляет — FZoneGraphEscapeLaneSpan& NextSpan = EscapeLane.Spans[NextSpanIndex];
413         Объявляет — const float Danger = (Span.Danger + NextSpan.Danger) * 0.5f;
414         Объявляет — const float Distance = FloatCastChecked<float>(FVector::Distance(Span.Position, NextSpan.Position), UE::LWC::DefaultFloatPrecision);
415         Объявляет — const float NextCost = UE::ZoneGraphAnnotations::CalculateCost(Node.EscapeCost, Distance, Danger * DangerPenalty);
416         Если (NextCost < NextSpan.EscapeCost)
418           Записывает в NextSpan.EscapeCost значение NextCost
419           Записывает в NextSpan.bReverseLaneDirection значение false
420           Записывает в NextSpan.ExitLinkType значение Node.ExitLinkType
421           Записывает в NextSpan.ExitLaneIndex значение Node.ExitLaneIndex
422           Вызывает DisturbanceHeap.HeapPush(FEscapeNode(Node.EscapeLaneIndex, NextCost, NextSpanIndex, Node.ExitLaneIndex, Node.ExitLinkType))
426       Если (Node.SpanIndex == 0 || Node.SpanIndex == (EscapeLane.SpanCount - 1))
429         Записывает в bAdvanceToNextLane значение true
433   Если (bAdvanceToNextLane)
436     Объявляет — EZoneLaneLinkType ExitLinkType = Node.ExitLinkType;
437     Если (ExitLinkType == EZoneLaneLinkType::Adjacent)
439       Записывает в ExitLinkType значение Node.SpanIndex == 0 ? EZoneLaneLinkType::Incoming : EZoneLaneLinkType::Outgoing
441     Объявляет — const EZoneLaneLinkType QueryLinkType = ExitLinkType == EZoneLaneLinkType::Incoming ? EZoneLaneLinkType::Outgoing : EZoneLaneLinkType::Incoming;
443     Вызывает UE::ZoneGraph::Query::GetLinkedLanes(*ZoneStorage, EscapeLane.LaneIndex, QueryLinkType, EZoneLaneLinkFlags::All, EZoneLaneLinkFlags::None, LinkedLanes)
445     Перебор — for (const FZoneGraphLinkedLane& LinkedLane : LinkedLanes)
447       Объявляет — const int32 DestLaneIndex = LinkedLane.DestLane.Index;
449       Если (const int32* DestEscapeLaneIndex = EscapeGraph.LanesToEscapeLookup.Find(DestLaneIndex))
451         Объявляет — const FZoneLaneData& DestLane = ZoneStorage->Lanes[DestLaneIndex];
452         Объявляет — const bool bIsDestEscapeLane = EscapeLaneTags.Pass(DestLane.Tags);
456         Если (bIsCurrentEscapeLane || !bIsDestEscapeLane)
459           Объявляет — FZoneGraphEscapeLaneAction& DestEscapeLane = EscapeGraph.LanesToEscape[*DestEscapeLaneIndex];
460           Объявляет — const uint8 NextSpanIndex = ExitLinkType == EZoneLaneLinkType::Incoming ? 0 : (DestEscapeLane.SpanCount - 1);
461           Объявляет — FZoneGraphEscapeLaneSpan& NextSpan = DestEscapeLane.Spans[NextSpanIndex];
463           Объявляет — const float Danger = (Span.Danger + NextSpan.Danger) * 0.5f;
464           Объявляет — const float Distance = FloatCastChecked<float>(FVector::Distance(Span.Position, NextSpan.Position), UE::LWC::DefaultFloatPrecision);
465           Объявляет — const float NextCost = UE::ZoneGraphAnnotations::CalculateCost(Node.EscapeCost, Distance, Danger * DangerPenalty);
466           Если (NextCost < NextSpan.EscapeCost)
468             Записывает в NextSpan.EscapeCost значение NextCost
469             Записывает в NextSpan.bReverseLaneDirection значение ExitLinkType == EZoneLaneLinkType::Incoming
470             Записывает в NextSpan.ExitLinkType значение ExitLinkType
471             Записывает в NextSpan.ExitLaneIndex значение EscapeLane.LaneIndex
472             Вызывает DisturbanceHeap.HeapPush(FEscapeNode(*DestEscapeLaneIndex, NextCost, NextSpanIndex, EscapeLane.LaneIndex, ExitLinkType))
479     Вызывает UE::ZoneGraph::Query::GetLinkedLanes(*ZoneStorage, EscapeLane.LaneIndex, EZoneLaneLinkType::Adjacent, EZoneLaneLinkFlags::All, EZoneLaneLinkFlags::None, LinkedLanes)
480     Перебор — for (const FZoneGraphLinkedLane& LinkedLane : LinkedLanes)
482       Объявляет — const int32 DestLaneIndex = LinkedLane.DestLane.Index;
484       Если (const int32* DestEscapeLaneIndex = EscapeGraph.LanesToEscapeLookup.Find(DestLaneIndex))
486         Объявляет — const FZoneLaneData& DestLane = ZoneStorage->Lanes[DestLaneIndex];
487         Объявляет — const bool bIsDestEscapeLane = EscapeLaneTags.Pass(DestLane.Tags);
491         Если (bIsCurrentEscapeLane || !bIsDestEscapeLane)
494           Объявляет — FZoneGraphEscapeLaneAction& DestEscapeLane = EscapeGraph.LanesToEscape[*DestEscapeLaneIndex];
495           Объявляет — const uint8 NextSpanIndex = Node.ExitLinkType == EZoneLaneLinkType::Incoming ? (DestEscapeLane.SpanCount - 1) : 0;
496           Объявляет — FZoneGraphEscapeLaneSpan& NextSpan = DestEscapeLane.Spans[NextSpanIndex];
498           Объявляет — const float Danger = (Span.Danger + NextSpan.Danger) * 0.5f;
499           Объявляет — const float Distance = FloatCastChecked<float>(FVector::Distance(Span.Position, NextSpan.Position), UE::LWC::DefaultFloatPrecision);
500           Объявляет — const float NextCost = UE::ZoneGraphAnnotations::CalculateCost(Node.EscapeCost, Distance, Danger * DangerPenalty + AdjacentPenalty);
501           Если (NextCost < NextSpan.EscapeCost)
503             Записывает в NextSpan.EscapeCost значение NextCost
504             Записывает в NextSpan.bReverseLaneDirection значение false
505             Записывает в NextSpan.ExitLinkType значение EZoneLaneLinkType::Adjacent
506             Записывает в NextSpan.ExitLaneIndex значение EscapeLane.LaneIndex
507             Вызывает DisturbanceHeap.HeapPush(FEscapeNode(*DestEscapeLaneIndex, NextCost, NextSpanIndex, EscapeLane.LaneIndex, EZoneLaneLinkType::Adjacent))
516 Записывает в EscapeGraph.MaxEscapeCost значение 0.0f
517 Перебор — for (FZoneGraphEscapeLaneAction& EscapeLane : EscapeGraph.LanesToEscape)
519   Цикл — for (uint8 SpanIndex = 0; SpanIndex < EscapeLane.SpanCount; SpanIndex++)
521     Объявляет — const FZoneGraphEscapeLaneSpan& Span = EscapeLane.Spans[SpanIndex];
522     Записывает в EscapeGraph.MaxEscapeCost значение FMath::Max(EscapeGraph.MaxEscapeCost, Span.EscapeCost)
```

<a id="sym-797526"></a>

## UZoneGraphDisturbanceAnnotation::CalculateEscapeGraph::FEscapeNode::FEscapeNode

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 173 · prototype

```
UZoneGraphDisturbanceAnnotation::CalculateEscapeGraph::FEscapeNode::FEscapeNode()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-797527"></a>

## UZoneGraphDisturbanceAnnotation::CalculateEscapeGraph::FEscapeNode::FEscapeNode

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 174 · function

```
UZoneGraphDisturbanceAnnotation::CalculateEscapeGraph::FEscapeNode::FEscapeNode(const int32 InLaneIndex,const float InEscapeCost,const uint8 InSpanIndex,const int32 InExitLaneIndex,const EZoneLaneLinkType InExitLinkType)
```

AST · строки 174–176

```
175 Инициализирует — : EscapeLaneIndex(InLaneIndex), ExitLaneIndex(InExitLaneIndex), EscapeCost(InEscapeCost), SpanIndex(InSpanIndex), ExitLinkType(InExitLinkType)
176 Пустое тело функции.
```

<a id="sym-797528"></a>

## UZoneGraphDisturbanceAnnotation::CalculateEscapeGraph::FEscapeNode::operator <

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 178 · function

```
bool UZoneGraphDisturbanceAnnotation::CalculateEscapeGraph::FEscapeNode::operator <(const FEscapeNode & Other) const
```

Результат определяет оператор < для левого операнда EscapeCost и правого операнда Other.EscapeCost.

AST · строки 178–178

```
178 Возвращает EscapeCost < Other.EscapeCost
```

<a id="sym-797529"></a>

## UZoneGraphDisturbanceAnnotation::CalculateEscapeGraph::__anonbe5a47540202

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 196 · function

```
UZoneGraphDisturbanceAnnotation::CalculateEscapeGraph::__anonbe5a47540202(const int32 EscapeLaneIndex)
```

Лямбда AST · строки 196–227

```
195 Захват лямбды — [this, ZoneStorage, &LinkedLanes, &EscapeGraph, &DisturbanceHeap]
197 Объявляет — FZoneGraphEscapeLaneAction& EscapeLane = EscapeGraph.LanesToEscape[EscapeLaneIndex];
198 Объявляет — const FZoneGraphLaneHandle LaneHandle(EscapeLane.LaneIndex, EscapeGraph.DataHandle);
201 Цикл — for (uint8 SpanIndex = 0; SpanIndex < EscapeLane.SpanCount; SpanIndex += (EscapeLane.SpanCount - 1))
203   Объявляет — FZoneGraphEscapeLaneSpan& Span = EscapeLane.Spans[SpanIndex];
205   Объявляет — const EZoneLaneLinkType ExitLinkType = SpanIndex == 0 ? EZoneLaneLinkType::Incoming : EZoneLaneLinkType::Outgoing;
206   Вызывает UE::ZoneGraph::Query::GetLinkedLanes(*ZoneStorage, LaneHandle, ExitLinkType, EZoneLaneLinkFlags::All, EZoneLaneLinkFlags::None, LinkedLanes)
208   Перебор — for (const FZoneGraphLinkedLane& LinkedLane : LinkedLanes)
211     Если (!EscapeGraph.LanesToEscapeLookup.Contains(LinkedLane.DestLane.Index))
213       Объявляет — const FZoneLaneData& DestLane = ZoneStorage->Lanes[LinkedLane.DestLane.Index];
214       Если (EscapeLaneTags.Pass(DestLane.Tags))
216         Вызывает DisturbanceHeap.Emplace(EscapeLaneIndex, /*EscapeCost*/0.0f, SpanIndex, LinkedLane.DestLane.Index, ExitLinkType)
217         Записывает в Span.bLeadsToExit значение true
218         Записывает в Span.ExitLinkType значение ExitLinkType
219         Записывает в Span.EscapeCost значение 0.0f
220         Записывает в Span.ExitLaneIndex значение LinkedLane.DestLane.Index
221         Записывает в Span.bReverseLaneDirection значение ExitLinkType == EZoneLaneLinkType::Incoming
222         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-797530"></a>

## UZoneGraphDisturbanceAnnotation::UpdateAnnotationTags

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 527 · function

```
void UZoneGraphDisturbanceAnnotation::UpdateAnnotationTags(FZoneGraphAnnotationTagContainer & AnnotationTagContainer)
```

AST · строки 527–571

```
530 Перебор — for (FZoneGraphDataEscapeGraph& EscapeGraph : EscapeGraphs)
532   Если (!EscapeGraph.PreviousLanes.IsEmpty())
534     Объявляет — TArrayView<FZoneGraphTagMask> LaneTags = AnnotationTagContainer.GetMutableAnnotationTagsForData(EscapeGraph.DataHandle);
535     Перебор — for (const int32 LaneIndex : EscapeGraph.PreviousLanes)
537       Вызывает LaneTags[LaneIndex].Remove(PreviouslyAppliedTags)
540   Вызывает EscapeGraph.PreviousLanes.Reset()
542 Записывает в PreviouslyAppliedTags значение FZoneGraphTagMask::None
544 Если (DangerAnnotationTag.IsValid() || ObstacleAnnotationTag.IsValid())
546   Перебор — for (FZoneGraphDataEscapeGraph& EscapeGraph : EscapeGraphs)
548     Если (EscapeGraph.bInUse && !EscapeGraph.LanesToEscape.IsEmpty())
550       Объявляет — FZoneGraphTagMask TagsAdded;
553       Объявляет — TArrayView<FZoneGraphTagMask> LaneTags = AnnotationTagContainer.GetMutableAnnotationTagsForData(EscapeGraph.DataHandle);
554       Перебор — for (const FZoneGraphEscapeLaneAction& EscapeLane : EscapeGraph.LanesToEscape)
556         Вызывает LaneTags[EscapeLane.LaneIndex].Add(EscapeLane.Tags)
557         Вызывает TagsAdded.Add(EscapeLane.Tags)
561       Вызывает EscapeGraph.PreviousLanes.Reserve(EscapeGraph.LanesToEscape.Num())
562       Перебор — for (const FZoneGraphEscapeLaneAction& EscapeLane : EscapeGraph.LanesToEscape)
564         Вызывает EscapeGraph.PreviousLanes.Add(EscapeLane.LaneIndex)
567       Вызывает PreviouslyAppliedTags.Add(TagsAdded)
```

<a id="sym-797531"></a>

## UZoneGraphDisturbanceAnnotation::HandleEvents

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 573 · function

```
void UZoneGraphDisturbanceAnnotation::HandleEvents(const FInstancedStructContainer & Events)
```

AST · строки 573–611

```
575 Перебор — for (FConstStructView Event : Events)
577   Если (const FZoneGraphDisturbanceArea* Danger = Event.GetPtr<const FZoneGraphDisturbanceArea>())
579     Объявляет — FZoneGraphDisturbanceArea* ExistingDanger = Dangers.FindByPredicate([Danger](const FZoneGraphDisturbanceArea& Area) { return Area.InstigatorID == Danger->InstigatorID; });
580     Если (ExistingDanger)
582       Записывает в *ExistingDanger значение *Danger
584     Иначе
586       Вызывает Dangers.Add(*Danger)
588     Записывает в bDisturbancesChanged значение true
590   Иначе
590     Если (const FZoneGraphObstacleDisturbanceArea* Obstacle = Event.GetPtr<const FZoneGraphObstacleDisturbanceArea>())
592       Если (Obstacle->Action == EZoneGraphObstacleDisturbanceAreaAction::Add)
594         Объявляет — FZoneGraphObstacleDisturbanceArea* ExistingObstacle = Obstacles.FindByPredicate([Obstacle](const FZoneGraphObstacleDisturbanceArea& Area) { return Area.ObstacleID == Obstacle->ObstacleID; });
595         Если (ExistingObstacle)
597           Записывает в *ExistingObstacle значение *Obstacle
599         Иначе
601           Вызывает Obstacles.Add(*Obstacle)
604       Иначе
604         Если (Obstacle->Action == EZoneGraphObstacleDisturbanceAreaAction::Remove)
606           Вызывает Obstacles.Remove(*Obstacle)
608       Записывает в bDisturbancesChanged значение true
```

<a id="sym-797532"></a>

## UZoneGraphDisturbanceAnnotation::HandleEvents::__anonbe5a47540302

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 579 · function

```
UZoneGraphDisturbanceAnnotation::HandleEvents::__anonbe5a47540302(const FZoneGraphDisturbanceArea& Area)
```

Лямбда AST · строки 579–579

```
579 Захват лямбды — [Danger]
579 Возвращает Area.InstigatorID == Danger->InstigatorID
```

<a id="sym-797533"></a>

## UZoneGraphDisturbanceAnnotation::HandleEvents::__anonbe5a47540402

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 594 · function

```
UZoneGraphDisturbanceAnnotation::HandleEvents::__anonbe5a47540402(const FZoneGraphObstacleDisturbanceArea& Area)
```

Лямбда AST · строки 594–594

```
594 Захват лямбды — [Obstacle]
594 Возвращает Area.ObstacleID == Obstacle->ObstacleID
```

<a id="sym-797534"></a>

## UZoneGraphDisturbanceAnnotation::PostZoneGraphDataAdded

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 613 · function

```
void UZoneGraphDisturbanceAnnotation::PostZoneGraphDataAdded(const AZoneGraphData & ZoneGraphData)
```

AST · строки 613–631

```
615 Объявляет — const FZoneGraphStorage& Storage = ZoneGraphData.GetStorage();
616 Объявляет — const int32 Index = Storage.DataHandle.Index;
618 Если (Index >= EscapeGraphs.Num())
620   Вызывает EscapeGraphs.SetNum(Index + 1)
623 Объявляет — FZoneGraphDataEscapeGraph& EscapeGraph = EscapeGraphs[Index];
624 Если (!EscapeGraph.bInUse)
626   Вызывает EscapeGraph.LanesToEscape.Reset()
627   Вызывает EscapeGraph.PreviousLanes.Reset()
628   Записывает в EscapeGraph.DataHandle значение Storage.DataHandle
629   Записывает в EscapeGraph.bInUse значение true
```

<a id="sym-797535"></a>

## UZoneGraphDisturbanceAnnotation::PreZoneGraphDataRemoved

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 633 · function

```
void UZoneGraphDisturbanceAnnotation::PreZoneGraphDataRemoved(const AZoneGraphData & ZoneGraphData)
```

AST · строки 633–650

```
635 Объявляет — const FZoneGraphStorage& Storage = ZoneGraphData.GetStorage();
636 Объявляет — const int32 Index = Storage.DataHandle.Index;
638 Если (!EscapeGraphs.IsValidIndex(Index))
640   Завершает вызов без значения
644 Объявляет — FZoneGraphDataEscapeGraph& EscapeGraph = EscapeGraphs[Index];
645 Вызывает EscapeGraph.LanesToEscape.Empty()
646 Вызывает EscapeGraph.PreviousLanes.Empty()
647 Вызывает EscapeGraph.LanesToEscapeLookup.Empty()
648 Записывает в EscapeGraph.DataHandle значение FZoneGraphDataHandle()
649 Записывает в EscapeGraph.bInUse значение false
```

<a id="sym-797536"></a>

## UZoneGraphDisturbanceAnnotation::GetAnnotationTags

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 652 · function

```
FZoneGraphTagMask UZoneGraphDisturbanceAnnotation::GetAnnotationTags() const
```

AST · строки 652–660

```
654 Объявляет — FZoneGraphTagMask AnnotationTags;
656 Вызывает AnnotationTags.Add(DangerAnnotationTag)
657 Вызывает AnnotationTags.Add(ObstacleAnnotationTag)
659 Возвращает AnnotationTags
```

<a id="sym-797537"></a>

## UZoneGraphDisturbanceAnnotation::DebugDraw

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 663 · function

```
void UZoneGraphDisturbanceAnnotation::DebugDraw(FZoneGraphAnnotationSceneProxy * DebugProxy)
```

AST · строки 663–821

```
665 Объявляет — const UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(GetWorld());
666 Объявляет — const UZoneGraphAnnotationSubsystem* ZoneGraphAnnotationSubsystem = UWorld::GetSubsystem<UZoneGraphAnnotationSubsystem>(GetWorld());
668 Если (!ZoneGraph || !ZoneGraphAnnotationSubsystem)
670   Завершает вызов без значения
673 Объявляет — static const FVector ZOffset(0, 0, 25.0f);
674 Объявляет — static const FLinearColor EscapeCostLowColor(FColor(170, 235, 239));
675 Объявляет — static const FLinearColor EscapeCostHighColor(FColor(255, 61, 0));
676 Объявляет — static constexpr float ArrowSize = 15.0f;
678 Объявляет — FVector ViewLocation = FVector::ZeroVector;
679 Объявляет — FRotator ViewRotation = FRotator::ZeroRotator;
680 Вызывает GetFirstViewPoint(ViewLocation, ViewRotation)
682 Записывает в LastDebugDrawLocation значение ViewLocation
684 Объявляет — const float DrawDistance = GetMaxDebugDrawDistance();
685 Объявляет — const float DrawDistanceSq = FMath::Square(DrawDistance);
686 Объявляет — const float LabelDrawDistanceSq = FMath::Square(DrawDistance * 0.15f);
688 Перебор — for (const FZoneGraphDataEscapeGraph& EscapeGraph : EscapeGraphs)
690   Если (!EscapeGraph.bInUse)
692     Переходит к следующей итерации — continue;
695   Если (const FZoneGraphStorage* ZoneStorage = ZoneGraph->GetZoneGraphStorage(EscapeGraph.DataHandle))
697     Перебор — for (const FZoneGraphEscapeLaneAction& EscapeLane : EscapeGraph.LanesToEscape)
699       Если (EscapeLane.SpanCount == 0)
701         Переходит к следующей итерации — continue;
703       Объявляет — const float DistanceSq = FloatCastChecked<float>(FVector::DistSquared(ViewLocation, EscapeLane.Spans[EscapeLane.SpanCount/2].Position), UE::LWC::DefaultFloatPrecision);
704       Если (DistanceSq > DrawDistanceSq)
706         Переходит к следующей итерации — continue;
709       Объявляет — const bool bAddLabel = DistanceSq < LabelDrawDistanceSq;
711       Объявляет — const FZoneGraphLaneHandle LaneHandle(EscapeLane.LaneIndex, EscapeGraph.DataHandle);
714       Объявляет — FZoneGraphLaneLocation PrevLocation;
715       Вызывает UE::ZoneGraph::Query::CalculateLocationAlongLane(*ZoneStorage, LaneHandle, 0, PrevLocation)
717       Объявляет — const FZoneGraphTagMask TagsOnLane = ZoneGraphAnnotationSubsystem->GetAnnotationTags(LaneHandle);
719       Объявляет — FString TagString;
720       Если (TagsOnLane.Contains(DangerAnnotationTag) )
722         Обновляет TagString операцией += с "Danger "
725       Если (TagsOnLane.Contains(ObstacleAnnotationTag))
727         Обновляет TagString операцией += с "Obstacle "
730       Цикл — for (uint8 SpanIndex = 0; SpanIndex < EscapeLane.SpanCount; SpanIndex++)
732         Объявляет — const FZoneGraphEscapeLaneSpan& Span = EscapeLane.Spans[SpanIndex];
733         Объявляет — FZoneGraphLaneLocation SplitLocation;
734         Вызывает UE::ZoneGraph::Query::CalculateLocationAlongLane(*ZoneStorage, LaneHandle, Span.SplitDistance, SplitLocation)
736         Объявляет — const FLinearColor DangerColor = FMath::Lerp(EscapeCostLowColor, EscapeCostHighColor, FMath::Square(Span.Danger));
737         Объявляет — const FLinearColor MarkerColor = DangerColor * 0.5f;
740         Вызывает UE::ZoneGraph::RenderingUtilities::AppendLane(DebugProxy, *ZoneStorage, PrevLocation, SplitLocation, DangerColor.ToFColor(/*sRGB*/true), 4.0f, ZOffset)
742         Если (SpanIndex < EscapeLane.SpanCount - 1)
745           Вызывает DebugProxy->Lines.Emplace(SplitLocation.Position + ZOffset, SplitLocation.Position + FVector::UpVector * ArrowSize + ZOffset, MarkerColor.ToFColor(/*sRGB*/true), 2.0f)
749         Объявляет — const FVector ArrowPosition = Span.Position + ZOffset * 1.1f;
750         Объявляет — const FVector ArrowDirection = Span.bReverseLaneDirection ? -Span.Direction : Span.Direction;
751         Объявляет — const FVector ArrowSide = FVector::CrossProduct(Span.Direction, FVector::UpVector);
752         Если (Span.ExitLinkType == EZoneLaneLinkType::Adjacent)
754           Вызывает DebugProxy->Lines.Emplace(ArrowPosition - ArrowSide * ArrowSize, ArrowPosition + ArrowSide * ArrowSize, MarkerColor.ToFColor(/*sRGB*/true), 2.0f)
756         Иначе
758           Вызывает DebugProxy->Lines.Emplace(ArrowPosition - ArrowDirection * ArrowSize - ArrowSide * ArrowSize, ArrowPosition + ArrowDirection * ArrowSize, MarkerColor.ToFColor(/*sRGB*/true), 2.0f)
759           Вызывает DebugProxy->Lines.Emplace(ArrowPosition - ArrowDirection * ArrowSize + ArrowSide * ArrowSize, ArrowPosition + ArrowDirection * ArrowSize, MarkerColor.ToFColor(/*sRGB*/true), 2.0f)
762         Если (bAddLabel)
764           Если (Span.ExitLaneIndex == INDEX_NONE)
766             Вызывает DebugProxy->Texts.Emplace(FString::Printf(TEXT("ERROR!")), ArrowPosition + FVector::UpVector * ArrowSize, FColor::Red)
768           Иначе
770             Вызывает DebugProxy->Texts.Emplace(FString::Printf(TEXT("%d->%d\nescapeCost: %.1f\ndanger: %.1f\ntags: %s"), EscapeLane.LaneIndex, Span.ExitLaneIndex, Span.EscapeCost, Span.Danger, *TagString), ArrowPosition + FVector::UpVector * ArrowSize, FColor::Red)
774         Если (Span.bLeadsToExit)
776           Объявляет — const FVector Point = SpanIndex == 0 ? PrevLocation.Position : SplitLocation.Position + ZOffset;
777           Вызывает DebugProxy->Lines.Emplace(Point, Point + FVector::UpVector * ArrowSize, FColor::Blue, 2.0f)
778           Если (bAddLabel)
780             Вызывает DebugProxy->Texts.Emplace(FString(TEXT("EXIT")), Point + FVector::UpVector * ArrowSize, FColor::Blue)
784         Записывает в PrevLocation значение SplitLocation
790 Перебор — for (const FZoneGraphDisturbanceArea& Danger : Dangers)
792   Объявляет — const float DistanceSq = FloatCastChecked<float>(FVector::DistSquared(ViewLocation, Danger.Position), UE::LWC::DefaultFloatPrecision);
793   Если (DistanceSq > DrawDistanceSq)
795     Переходит к следующей итерации — continue;
798   Объявляет — const FBox QueryBounds = FBox::BuildAABB(Danger.Position, FVector(Danger.Radius));
799   Вызывает DebugProxy->Boxes.Emplace(QueryBounds, FColor::Red)
800   Вызывает DebugProxy->Lines.Emplace(Danger.Position - FVector(ArrowSize, 0, 0), Danger.Position + FVector(ArrowSize, 0, 0), FColor::Red, 2.0f)
801   Вызывает DebugProxy->Lines.Emplace(Danger.Position - FVector(0, ArrowSize, 0), Danger.Position + FVector(0, ArrowSize, 0), FColor::Red, 2.0f)
802   Вызывает DebugProxy->Texts.Emplace(FString(TEXT("DANGER!")), Danger.Position, FColor::Red)
805 Перебор — for (const FZoneGraphObstacleDisturbanceArea& Obstacle : Obstacles)
807   Объявляет — const float DistanceSq = FloatCastChecked<float>(FVector::DistSquared(ViewLocation, Obstacle.Position), UE::LWC::DefaultFloatPrecision);
808   Если (DistanceSq > DrawDistanceSq)
810     Переходит к следующей итерации — continue;
813   Объявляет — const FColor ObstacleColor = FColor::Blue;
814   Объявляет — const FBox QueryBounds = FBox::BuildAABB(Obstacle.Position, FVector(Obstacle.Radius));
815   Вызывает DebugProxy->Boxes.Emplace(QueryBounds, ObstacleColor)
816   Вызывает DebugProxy->Lines.Emplace(Obstacle.Position - FVector(ArrowSize, 0, 0), Obstacle.Position + FVector(ArrowSize, 0, 0), ObstacleColor, 2.0f)
817   Вызывает DebugProxy->Lines.Emplace(Obstacle.Position - FVector(0, ArrowSize, 0), Obstacle.Position + FVector(0, ArrowSize, 0), ObstacleColor, 2.0f)
818   Вызывает DebugProxy->Texts.Emplace(FString(TEXT("OBSTACLE")), Obstacle.Position, ObstacleColor)
819   Вызывает DebugProxy->Spheres.Emplace(Obstacle.ObstacleRadius, Obstacle.Position, ObstacleColor)
```

<a id="sym-797538"></a>

## UZoneGraphDisturbanceAnnotation::DebugDrawCanvas

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 823 · function

```
void UZoneGraphDisturbanceAnnotation::DebugDrawCanvas(UCanvas * Canvas,APlayerController *)
```

AST · строки 823–856

```
825 Объявляет — const FColor OldDrawColor = Canvas->DrawColor;
826 Объявляет — const FFontRenderInfo FontInfo = Canvas->CreateFontRenderInfo(true, true);
827 Объявляет — const UFont* RenderFont = GEngine->GetSmallFont();
828 Объявляет — const float LineHeight = RenderFont->GetMaxCharHeight() * 1.2f;
830 Вызывает Canvas->SetDrawColor(FColor::White)
832 Объявляет — constexpr float PosX = 40;
833 Объявляет — float PosY = 200;
835 Объявляет — const int32 NumLines = FMath::Min(Dangers.Num(), 15);
837 Цикл — for (int32 Index = 0; Index < NumLines; Index++)
839   Объявляет — const FZoneGraphDisturbanceArea& Danger = Dangers[Index];
840   Объявляет — FString Text = FString::Printf(TEXT("Danger %.1f"), Danger.Duration);
842   Вызывает Canvas->SetDrawColor(FColor::Red)
843   Вызывает Canvas->DrawText(RenderFont, Text, PosX, PosY, 1, 1, FontInfo)
845   Обновляет PosY операцией -= с LineHeight
848 Если (NumLines < Dangers.Num())
850   Объявляет — FString Text = FString::Printf(TEXT("%d more dangers..."), Dangers.Num() - NumLines);
851   Вызывает Canvas->SetDrawColor(FColor::Red)
852   Вызывает Canvas->DrawText(RenderFont, Text, PosX, PosY, 1, 1, FontInfo)
855 Вызывает Canvas->SetDrawColor(OldDrawColor)
```

<a id="sym-797539"></a>

## UZoneGraphDisturbanceAnnotationTest::CalcBounds

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 864 · function

```
FBox UZoneGraphDisturbanceAnnotationTest::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 864–869

```
866 Объявляет — const FVector Size(DangerRadius);
867 Объявляет — const FBox CompBounds(-Size, Size);
868 Возвращает CompBounds.TransformBy(LocalToWorld)
```

<a id="sym-797540"></a>

## UZoneGraphDisturbanceAnnotationTest::DebugDraw

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 871 · function

```
void UZoneGraphDisturbanceAnnotationTest::DebugDraw(FDebugRenderSceneProxy * DebugProxy)
```

AST · строки 871–881

```
873 Вызывает check(OwnerComponent)
875 Объявляет — const FVector CenterSize(10);
876 Объявляет — const FVector DangerSize(DangerRadius);
877 Объявляет — const FVector Position = OwnerComponent->GetComponentTransform().GetLocation() + Offset;
879 Вызывает DebugProxy->Boxes.Emplace(FBox(Position - CenterSize, Position + CenterSize), FColor::Red)
880 Вызывает DebugProxy->Boxes.Emplace(FBox(Position - DangerSize, Position + DangerSize), FColor::Red)
```

<a id="sym-797541"></a>

## UZoneGraphDisturbanceAnnotationTest::Trigger

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotation.cpp, строка 884 · function

```
void UZoneGraphDisturbanceAnnotationTest::Trigger()
```

AST · строки 884–901

```
886 Объявляет — UZoneGraphAnnotationSubsystem* ZoneGraphAnnotation = UWorld::GetSubsystem<UZoneGraphAnnotationSubsystem>(GetWorld());
887 Если (!ZoneGraphAnnotation)
889   Завершает вызов без значения
891 Вызывает check(OwnerComponent)
894 Объявляет — FZoneGraphDisturbanceArea Danger;
895 Записывает в Danger.Position значение OwnerComponent->GetComponentTransform().GetLocation() + Offset
896 Записывает в Danger.Radius значение DangerRadius
897 Записывает в Danger.Duration значение Duration
898 Записывает в Danger.InstigatorID значение PointerHash(this)
900 Вызывает ZoneGraphAnnotation->SendEvent(Danger)
```

<a id="sym-797542"></a>

## UZoneGraphDisturbanceAnnotationBPLibrary::TriggerDanger

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/Annotations/ZoneGraphDisturbanceAnnotationBPLibrary.cpp, строка 9 · function

```
void UZoneGraphDisturbanceAnnotationBPLibrary::TriggerDanger(UObject * WorldContextObject,const AActor * Instigator,const FVector Position,const float Radius,const float Duration)
```

AST · строки 9–32

```
11 Если (!WorldContextObject)
13   Вызывает UE_LOGF(LogZoneGraphAnnotations, Error, "%ls: WorldContextObject not set.", ANSI_TO_TCHAR(__FUNCTION__))
14   Завершает вызов без значения
17 Объявляет — UZoneGraphAnnotationSubsystem* ZoneGraphAnnotation = UWorld::GetSubsystem<UZoneGraphAnnotationSubsystem>(WorldContextObject->GetWorld());
18 Если (!ZoneGraphAnnotation)
20   Вызывает UE_LOGF(LogZoneGraphAnnotations, Error, "%ls: Expecting ZoneGraphAnnotationSubsystem to be present.", ANSI_TO_TCHAR(__FUNCTION__))
21   Завершает вызов без значения
25 Объявляет — FZoneGraphDisturbanceArea Danger;
26 Записывает в Danger.Position значение Position
27 Записывает в Danger.Radius значение Radius
28 Записывает в Danger.Duration значение Duration
29 Записывает в Danger.InstigatorID значение Instigator != nullptr ? PointerHash(Instigator) : 0
31 Вызывает ZoneGraphAnnotation->SendEvent(Danger)
```

<a id="sym-797543"></a>

## FZoneGraphAnnotationSceneProxy::FZoneGraphAnnotationSceneProxy

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationComponent.cpp, строка 20 · function

```
FZoneGraphAnnotationSceneProxy::FZoneGraphAnnotationSceneProxy(const UPrimitiveComponent & InComponent,const EDrawType InDrawType)
```

AST · строки 20–26

```
21 Инициализирует — : FDebugRenderSceneProxy(&InComponent)
23 Записывает в DrawType значение InDrawType
24 Записывает в ViewFlagName значение TEXT("ZoneGraph")
25 Записывает в ViewFlagIndex значение uint32(FEngineShowFlags::FindIndexByName(*ViewFlagName))
```

<a id="sym-797544"></a>

## FZoneGraphAnnotationSceneProxy::GetTypeHash

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationComponent.cpp, строка 28 · function

```
SIZE_T FZoneGraphAnnotationSceneProxy::GetTypeHash() const
```

AST · строки 28–32

```
30 Объявляет — static size_t UniquePointer;
31 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-797545"></a>

## FZoneGraphAnnotationSceneProxy::GetViewRelevance

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationComponent.cpp, строка 34 · function

```
FPrimitiveViewRelevance FZoneGraphAnnotationSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 34–42

```
36 Объявляет — FPrimitiveViewRelevance Result;
37 Записывает в Result.bDrawRelevance значение IsShown(View) && ViewFlagIndex != INDEX_NONE && View->Family->EngineShowFlags.GetSingleFlag(ViewFlagIndex)
38 Записывает в Result.bDynamicRelevance значение true
40 Записывает в Result.bSeparateTranslucency значение Result.bNormalTranslucency = true
41 Возвращает Result
```

<a id="sym-797546"></a>

## FZoneGraphAnnotationSceneProxy::GetMemoryFootprint

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationComponent.cpp, строка 44 · function

```
uint32 FZoneGraphAnnotationSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 44–47

```
46 Возвращает sizeof(*this) + FDebugRenderSceneProxy::GetAllocatedSize()
```

<a id="sym-797547"></a>

## UZoneGraphAnnotationComponent::UZoneGraphAnnotationComponent

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationComponent.cpp, строка 54 · function

```
UZoneGraphAnnotationComponent::UZoneGraphAnnotationComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 54–62

```
55 Инициализирует — : Super(ObjectInitializer)
57 Вызывает SetCollisionEnabled(ECollisionEnabled::NoCollision)
59 Ветка препроцессора — #if WITH_EDITORONLY_DATA
60   Записывает в HitProxyPriority значение HPP_Wireframe
```

<a id="sym-797548"></a>

## UZoneGraphAnnotationComponent::PostEditChangeChainProperty

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationComponent.cpp, строка 65 · function

```
void UZoneGraphAnnotationComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 65–80

```
67 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
70 Объявляет — UWorld* World = GetWorld();
71 Если (World == nullptr)
73   Завершает вызов без значения
76 Если (UZoneGraphAnnotationSubsystem* ZoneGraphAnnotation = UWorld::GetSubsystem<UZoneGraphAnnotationSubsystem>(World))
78   Вызывает ZoneGraphAnnotation->ReregisterTagsInEditor()
```

<a id="sym-797549"></a>

## UZoneGraphAnnotationComponent::OnRegister

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationComponent.cpp, строка 83 · function

```
void UZoneGraphAnnotationComponent::OnRegister()
```

AST · строки 83–114

```
85 Вызывает Super::OnRegister()
87 Если (HasAnyFlags(RF_ClassDefaultObject))
89   Завершает вызов без значения
92 Объявляет — UWorld* World = GetWorld();
94 Ветка препроцессора — #if WITH_EDITOR
96   Если (World && World->WorldType == EWorldType::EditorPreview)
98     Завершает вызов без значения
102 Если (UWorld::GetSubsystem<UZoneGraphAnnotationSubsystem>(World))
104   Вызывает PostSubsystemsInitialized()
106 Иначе
108   Записывает в OnPostWorldInitDelegateHandle значение FWorldDelegates::OnPostWorldInitialization.AddUObject(this, &UZoneGraphAnnotationComponent::OnPostWorldInit)
111 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
112   Записывает в CanvasDebugDrawDelegateHandle значение UDebugDrawService::Register(TEXT("ZoneGraph"), FDebugDrawDelegate::CreateUObject(this, &UZoneGraphAnnotationComponent::DebugDrawCanvas))
```

<a id="sym-797550"></a>

## UZoneGraphAnnotationComponent::OnPostWorldInit

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationComponent.cpp, строка 116 · function

```
void UZoneGraphAnnotationComponent::OnPostWorldInit(UWorld * World,const UWorld::InitializationValues)
```

AST · строки 116–124

```
118 Если (World == GetWorld())
120   Вызывает PostSubsystemsInitialized()
123 Вызывает FWorldDelegates::OnPostWorldInitialization.Remove(OnPostWorldInitDelegateHandle)
```

<a id="sym-797551"></a>

## UZoneGraphAnnotationComponent::PostSubsystemsInitialized

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationComponent.cpp, строка 126 · function

```
void UZoneGraphAnnotationComponent::PostSubsystemsInitialized()
```

AST · строки 126–150

```
128 Объявляет — UWorld* World = GetWorld();
129 Вызывает check(World)
131 Если (UZoneGraphAnnotationSubsystem* ZoneGraphAnnotation = UWorld::GetSubsystem<UZoneGraphAnnotationSubsystem>(World))
133   Вызывает ZoneGraphAnnotation->RegisterAnnotationComponent(*this)
137 Если (const UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(World))
139   Перебор — for (const FRegisteredZoneGraphData& Registered : ZoneGraph->GetRegisteredZoneGraphData())
141     Если (Registered.bInUse && Registered.ZoneGraphData)
143       Вызывает PostZoneGraphDataAdded(*Registered.ZoneGraphData)
147   Записывает в OnPostZoneGraphDataAddedHandle значение UE::ZoneGraphDelegates::OnPostZoneGraphDataAdded.AddUObject(this, &UZoneGraphAnnotationComponent::OnPostZoneGraphDataAdded)
148   Записывает в OnPreZoneGraphDataRemovedHandle значение UE::ZoneGraphDelegates::OnPreZoneGraphDataRemoved.AddUObject(this, &UZoneGraphAnnotationComponent::OnPreZoneGraphDataRemoved)
```

<a id="sym-797552"></a>

## UZoneGraphAnnotationComponent::OnUnregister

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationComponent.cpp, строка 152 · function

```
void UZoneGraphAnnotationComponent::OnUnregister()
```

AST · строки 152–186

```
154 Вызывает Super::OnUnregister()
156 Объявляет — UWorld* World = GetWorld();
157 Если (World == nullptr)
159   Завершает вызов без значения
162 Ветка препроцессора — #if WITH_EDITOR
164   Если (World->WorldType == EWorldType::EditorPreview)
166     Завершает вызов без значения
170 Если (HasAnyFlags(RF_ClassDefaultObject))
172   Завершает вызов без значения
175 Если (UZoneGraphAnnotationSubsystem* ZoneGraphAnnotation = UWorld::GetSubsystem<UZoneGraphAnnotationSubsystem>(World))
177   Вызывает ZoneGraphAnnotation->UnregisterAnnotationComponent(*this)
180 Вызывает UE::ZoneGraphDelegates::OnPostZoneGraphDataAdded.Remove(OnPostZoneGraphDataAddedHandle)
181 Вызывает UE::ZoneGraphDelegates::OnPreZoneGraphDataRemoved.Remove(OnPreZoneGraphDataRemovedHandle)
183 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
184   Вызывает UDebugDrawService::Unregister(CanvasDebugDrawDelegateHandle)
```

<a id="sym-797553"></a>

## UZoneGraphAnnotationComponent::OnPostZoneGraphDataAdded

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationComponent.cpp, строка 188 · function

```
void UZoneGraphAnnotationComponent::OnPostZoneGraphDataAdded(const AZoneGraphData * ZoneGraphData)
```

AST · строки 188–197

```
191 Если (ZoneGraphData == nullptr || ZoneGraphData->GetWorld() != GetWorld())
193   Завершает вызов без значения
196 Вызывает PostZoneGraphDataAdded(*ZoneGraphData)
```

<a id="sym-797554"></a>

## UZoneGraphAnnotationComponent::OnPreZoneGraphDataRemoved

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationComponent.cpp, строка 199 · function

```
void UZoneGraphAnnotationComponent::OnPreZoneGraphDataRemoved(const AZoneGraphData * ZoneGraphData)
```

AST · строки 199–208

```
202 Если (ZoneGraphData == nullptr || ZoneGraphData->GetWorld() != GetWorld())
204   Завершает вызов без значения
207 Вызывает PreZoneGraphDataRemoved(*ZoneGraphData)
```

<a id="sym-797555"></a>

## UZoneGraphAnnotationComponent::GetFirstViewPoint

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationComponent.cpp, строка 211 · function

```
void UZoneGraphAnnotationComponent::GetFirstViewPoint(FVector & ViewLocation,FRotator & ViewRotation) const
```

AST · строки 211–247

```
213 Записывает в ViewLocation значение FVector::ZeroVector
214 Записывает в ViewRotation значение FRotator::ZeroRotator
216 Объявляет — bool bFound = false;
218 Если (const UWorld* World = GetWorld())
221   Цикл — for (FConstPlayerControllerIterator PlayerIterator = World->GetPlayerControllerIterator(); PlayerIterator; ++PlayerIterator)
223     Если (const APlayerController* PlayerController = (*PlayerIterator).Get())
225       Вызывает PlayerController->GetPlayerViewPoint(ViewLocation, ViewRotation)
226       Записывает в bFound значение true
227       Выходит из ближайшего цикла или switch — break;
232   Если (!bFound)
234     Цикл — for (FLocalPlayerIterator It(GEngine, const_cast<UWorld*>(World)); It; ++It)
236       Объявляет — ADebugCameraController* SpectatorPC = Cast<ADebugCameraController>(It->PlayerController);
237       Если (SpectatorPC)
239         Вызывает SpectatorPC->GetPlayerViewPoint(ViewLocation, ViewRotation)
240         Записывает в bFound значение true
241         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-797556"></a>

## UZoneGraphAnnotationComponent::GetMaxDebugDrawDistance

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationComponent.cpp, строка 249 · function

```
float UZoneGraphAnnotationComponent::GetMaxDebugDrawDistance() const
```

AST · строки 249–253

```
251 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
252 Возвращает ZoneGraphSettings ? ZoneGraphSettings->GetShapeMaxDrawDistance() : 0.0f
```

<a id="sym-797557"></a>

## UZoneGraphAnnotationComponent::CreateDebugSceneProxy

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationComponent.cpp, строка 255 · function

```
FDebugRenderSceneProxy * UZoneGraphAnnotationComponent::CreateDebugSceneProxy()
```

AST · строки 255–263

```
257 Объявляет — FZoneGraphAnnotationSceneProxy* DebugProxy = new FZoneGraphAnnotationSceneProxy(*this);
258 Если (bEnableDebugDrawing)
260   Вызывает DebugDraw(DebugProxy)
262 Возвращает DebugProxy
```

<a id="sym-797558"></a>

## UZoneGraphAnnotationComponent::CalcBounds

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationComponent.cpp, строка 266 · function

```
FBoxSphereBounds UZoneGraphAnnotationComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 266–276

```
268 Объявляет — FBox BoundingBox(ForceInit);
270 Если (const UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(GetWorld()))
272   Записывает в BoundingBox значение ZoneGraph->GetCombinedBounds()
275 Возвращает FBoxSphereBounds(BoundingBox)
```

<a id="sym-797559"></a>

## UZoneGraphAnnotationSubsystem::UZoneGraphAnnotationSubsystem

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationSubsystem.cpp, строка 13 · function

```
UZoneGraphAnnotationSubsystem::UZoneGraphAnnotationSubsystem()
```

AST · строки 13–16

```
15 Вызывает TagToAnnotationLookup.Init(nullptr, static_cast<int32>(EZoneGraphTags::MaxTags))
```

<a id="sym-797560"></a>

## UZoneGraphAnnotationSubsystem::Initialize

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationSubsystem.cpp, строка 18 · function

```
void UZoneGraphAnnotationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 18–45

```
20 Вызывает Super::Initialize(Collection)
22 Объявляет — constexpr int32 InitialEventBufferSize = 1024;
23 Вызывает Events[0].ReserveBytes(InitialEventBufferSize)
24 Вызывает Events[1].ReserveBytes(InitialEventBufferSize)
26 Объявляет — const UZoneGraphSubsystem* ZoneGraph = Collection.InitializeDependency<UZoneGraphSubsystem>();
29 Объявляет — int32 Index = 0;
30 Перебор — for (const FRegisteredZoneGraphData& Registered : ZoneGraph->GetRegisteredZoneGraphData())
32   Если (Registered.bInUse && Registered.ZoneGraphData)
34     Вызывает PostZoneGraphDataAdded(Registered.ZoneGraphData)
36   Операция — Index++
39 Записывает в OnPostZoneGraphDataAddedHandle значение UE::ZoneGraphDelegates::OnPostZoneGraphDataAdded.AddUObject(this, &UZoneGraphAnnotationSubsystem::PostZoneGraphDataAdded)
40 Записывает в OnPreZoneGraphDataRemovedHandle значение UE::ZoneGraphDelegates::OnPreZoneGraphDataRemoved.AddUObject(this, &UZoneGraphAnnotationSubsystem::PreZoneGraphDataRemoved)
44 Вызывает UE::Mass::Subsystems::RegisterSubsystemType(Collection, GetClass(), UE::Mass::FSubsystemTypeTraits::Make<UZoneGraphAnnotationSubsystem>())
```

<a id="sym-797561"></a>

## UZoneGraphAnnotationSubsystem::RegisterAnnotationComponent

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationSubsystem.cpp, строка 47 · function

```
void UZoneGraphAnnotationSubsystem::RegisterAnnotationComponent(UZoneGraphAnnotationComponent & Component)
```

AST · строки 47–53

```
49 Объявляет — FRegisteredZoneGraphAnnotation& Registered = RegisteredComponents.AddDefaulted_GetRef();
50 Записывает в Registered.AnnotationComponent значение &Component
51 Записывает в Registered.AnnotationTags значение Component.GetAnnotationTags()
52 Вызывает AddToAnnotationLookup(Component, Registered.AnnotationTags)
```

<a id="sym-797562"></a>

## UZoneGraphAnnotationSubsystem::UnregisterAnnotationComponent

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationSubsystem.cpp, строка 55 · function

```
void UZoneGraphAnnotationSubsystem::UnregisterAnnotationComponent(UZoneGraphAnnotationComponent & Component)
```

AST · строки 55–59

```
57 Вызывает RemoveFromAnnotationLookup(Component)
58 Вызывает RegisteredComponents.RemoveAll([&Component](const FRegisteredZoneGraphAnnotation& Registered) { return Registered.AnnotationComponent == &Component; })
```

<a id="sym-797563"></a>

## UZoneGraphAnnotationSubsystem::UnregisterAnnotationComponent::__anon8ca7ea120102

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationSubsystem.cpp, строка 58 · function

```
UZoneGraphAnnotationSubsystem::UnregisterAnnotationComponent::__anon8ca7ea120102(const FRegisteredZoneGraphAnnotation& Registered)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — [&Component]
58 Возвращает Registered.AnnotationComponent == &Component
```

<a id="sym-797564"></a>

## UZoneGraphAnnotationSubsystem::Deinitialize

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationSubsystem.cpp, строка 61 · function

```
void UZoneGraphAnnotationSubsystem::Deinitialize()
```

AST · строки 61–67

```
63 Вызывает UE::ZoneGraphDelegates::OnPostZoneGraphDataAdded.Remove(OnPostZoneGraphDataAddedHandle)
64 Вызывает UE::ZoneGraphDelegates::OnPreZoneGraphDataRemoved.Remove(OnPreZoneGraphDataRemovedHandle)
66 Вызывает Super::Deinitialize()
```

<a id="sym-797565"></a>

## UZoneGraphAnnotationSubsystem::AddToAnnotationLookup

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationSubsystem.cpp, строка 69 · function

```
void UZoneGraphAnnotationSubsystem::AddToAnnotationLookup(UZoneGraphAnnotationComponent & Annotation,const FZoneGraphTagMask AnnotationTags)
```

AST · строки 69–87

```
71 Объявляет — const uint32 Start = FMath::CountTrailingZeros(AnnotationTags.GetValue());
72 Объявляет — const uint32 End = 32 - FMath::CountLeadingZeros(AnnotationTags.GetValue());
73 Цикл — for (uint32 Index = Start; Index < End; Index++)
75   Вызывает check(Index <= (uint32)MAX_uint8)
76   Объявляет — const FZoneGraphTag BitTag((uint8)Index);
77   Если (AnnotationTags.Contains(BitTag))
79     Если (ensureMsgf(TagToAnnotationLookup[Index] == nullptr, TEXT("Annotation at index %d is already set to %s."), Index, *GetNameSafe(TagToAnnotationLookup[Index])) && ensureMsgf(!AnnotationTagContainer.CombinedStaticTags.Contains(BitTag), TEXT("Annotation %s at index %d is using tag '%s' 'reserved for static lane data."), *GetNameSafe(TagToAnnotationLookup[Index]), Index,*UE::ZoneGraph::Helpers::GetTagName(BitTag).ToString()))
83       Записывает в TagToAnnotationLookup[Index] значение &Annotation
```

<a id="sym-797566"></a>

## UZoneGraphAnnotationSubsystem::RemoveFromAnnotationLookup

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationSubsystem.cpp, строка 89 · function

```
void UZoneGraphAnnotationSubsystem::RemoveFromAnnotationLookup(UZoneGraphAnnotationComponent & Annotation)
```

AST · строки 89–98

```
91 Цикл — for (int32 Index = 0; Index < TagToAnnotationLookup.Num(); Index++)
93   Если (TagToAnnotationLookup[Index] == &Annotation)
95     Записывает в TagToAnnotationLookup[Index] значение nullptr
```

<a id="sym-797567"></a>

## UZoneGraphAnnotationSubsystem::ReregisterTagsInEditor

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationSubsystem.cpp, строка 101 · function

```
void UZoneGraphAnnotationSubsystem::ReregisterTagsInEditor()
```

AST · строки 101–114

```
104 Вызывает TagToAnnotationLookup.Init(nullptr, static_cast<int32>(EZoneGraphTags::MaxTags))
106 Перебор — for (FRegisteredZoneGraphAnnotation& Registered : RegisteredComponents)
108   Если (Registered.AnnotationComponent != nullptr)
110     Записывает в Registered.AnnotationTags значение Registered.AnnotationComponent->GetAnnotationTags()
111     Вызывает AddToAnnotationLookup(*Registered.AnnotationComponent, Registered.AnnotationTags)
```

<a id="sym-797568"></a>

## UZoneGraphAnnotationSubsystem::PostZoneGraphDataAdded

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationSubsystem.cpp, строка 117 · function

```
void UZoneGraphAnnotationSubsystem::PostZoneGraphDataAdded(const AZoneGraphData * ZoneGraphData)
```

AST · строки 117–146

```
120 Если (ZoneGraphData == nullptr || ZoneGraphData->GetWorld() != GetWorld())
122   Завершает вызов без значения
125 Объявляет — const FZoneGraphStorage& Storage = ZoneGraphData->GetStorage();
126 Объявляет — const int32 Index = Storage.DataHandle.Index;
128 Если (Index >= AnnotationTagContainer.DataAnnotationTags.Num())
130   Вызывает AnnotationTagContainer.DataAnnotationTags.SetNum(Index + 1)
133 Объявляет — FZoneGraphDataAnnotationTags& AnnotationTags = AnnotationTagContainer.DataAnnotationTags[Index];
134 Вызывает AnnotationTags.LaneTags.Init(FZoneGraphTagMask::None, Storage.Lanes.Num())
135 Цикл — for (int32 LaneIndex = 0; LaneIndex < Storage.Lanes.Num(); LaneIndex++)
138   Объявляет — const FZoneGraphTagMask LaneTags = Storage.Lanes[LaneIndex].Tags;
139   Записывает в AnnotationTags.LaneTags[LaneIndex] значение LaneTags
142   Вызывает AnnotationTagContainer.CombinedStaticTags.Add(LaneTags)
144 Записывает в AnnotationTags.DataHandle значение Storage.DataHandle
145 Записывает в AnnotationTags.bInUse значение true
```

<a id="sym-797569"></a>

## UZoneGraphAnnotationSubsystem::PreZoneGraphDataRemoved

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationSubsystem.cpp, строка 148 · function

```
void UZoneGraphAnnotationSubsystem::PreZoneGraphDataRemoved(const AZoneGraphData * ZoneGraphData)
```

AST · строки 148–168

```
151 Если (ZoneGraphData == nullptr || ZoneGraphData->GetWorld() != GetWorld())
153   Завершает вызов без значения
156 Объявляет — const FZoneGraphStorage& Storage = ZoneGraphData->GetStorage();
157 Объявляет — const int32 DataIndex = Storage.DataHandle.Index;
159 Если (!AnnotationTagContainer.DataAnnotationTags.IsValidIndex(DataIndex))
161   Завершает вызов без значения
164 Объявляет — FZoneGraphDataAnnotationTags& AnnotationTags = AnnotationTagContainer.DataAnnotationTags[DataIndex];
165 Вызывает AnnotationTags.LaneTags.Empty()
166 Записывает в AnnotationTags.DataHandle значение FZoneGraphDataHandle()
167 Записывает в AnnotationTags.bInUse значение false
```

<a id="sym-797570"></a>

## UZoneGraphAnnotationSubsystem::Tick

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationSubsystem.cpp, строка 170 · function

```
void UZoneGraphAnnotationSubsystem::Tick(float DeltaTime)
```

AST · строки 170–207

```
172 Вызывает Super::Tick(DeltaTime)
175 Объявляет — const int32 PrevEventStream = CurrentEventStream;
178 Объявляет — UE::TScopeLock ScopeLock(EventsLock);
181 Обновляет CurrentEventStream операцией ^= с 1
184 Объявляет — FInstancedStructContainer& CurrentEvents = Events[PrevEventStream];
185 Если (CurrentEvents.Num() > 0)
188   Перебор — for (const FRegisteredZoneGraphAnnotation& Registered : RegisteredComponents)
190     Если (Registered.AnnotationComponent != nullptr)
192       Вызывает Registered.AnnotationComponent->HandleEvents(CurrentEvents)
196   Вызывает CurrentEvents.Reset()
200 Перебор — for (const FRegisteredZoneGraphAnnotation& Registered : RegisteredComponents)
202   Если (Registered.AnnotationComponent != nullptr)
204     Вызывает Registered.AnnotationComponent->TickAnnotation(DeltaTime, AnnotationTagContainer)
```

<a id="sym-797571"></a>

## UZoneGraphAnnotationSubsystem::GetStatId

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationSubsystem.cpp, строка 209 · function

```
TStatId UZoneGraphAnnotationSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UZoneGraphAnnotationSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UZoneGraphAnnotationSubsystem, STATGROUP_Tickables)
```

<a id="sym-797572"></a>

## UZoneGraphAnnotationTestingComponent::UZoneGraphAnnotationTestingComponent

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationTestingActor.cpp, строка 12 · function

```
UZoneGraphAnnotationTestingComponent::UZoneGraphAnnotationTestingComponent(const FObjectInitializer & ObjectInitialize)
```

AST · строки 12–20

```
13 Инициализирует — : Super(ObjectInitialize)
15 Вызывает SetCollisionEnabled(ECollisionEnabled::NoCollision)
17 Ветка препроцессора — #if WITH_EDITORONLY_DATA
18   Записывает в HitProxyPriority значение HPP_Wireframe
```

<a id="sym-797573"></a>

## UZoneGraphAnnotationTestingComponent::CalcBounds

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationTestingActor.cpp, строка 22 · function

```
FBoxSphereBounds UZoneGraphAnnotationTestingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 22–37

```
24 Объявляет — FBox CombinedBounds(ForceInit);
26 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
27   Перебор — for (const UZoneGraphAnnotationTest* Test : Tests)
29     Если (Test != nullptr)
31       Обновляет CombinedBounds операцией += с Test->CalcBounds(LocalToWorld)
36 Возвращает CombinedBounds
```

<a id="sym-797574"></a>

## UZoneGraphAnnotationTestingComponent::Trigger

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationTestingActor.cpp, строка 39 · function

```
void UZoneGraphAnnotationTestingComponent::Trigger()
```

AST · строки 39–48

```
41 Перебор — for (UZoneGraphAnnotationTest* Test : Tests)
43   Если (Test != nullptr)
45     Вызывает Test->Trigger()
```

<a id="sym-797575"></a>

## UZoneGraphAnnotationTestingComponent::PostEditChangeChainProperty

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationTestingActor.cpp, строка 51 · function

```
void UZoneGraphAnnotationTestingComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 51–55

```
53 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
54 Вызывает MarkRenderStateDirty()
```

<a id="sym-797576"></a>

## UZoneGraphAnnotationTestingComponent::OnRegister

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationTestingActor.cpp, строка 58 · function

```
void UZoneGraphAnnotationTestingComponent::OnRegister()
```

AST · строки 58–76

```
60 Вызывает Super::OnRegister()
62 Если (!HasAnyFlags(RF_ClassDefaultObject))
64   Перебор — for (UZoneGraphAnnotationTest* Test : Tests)
66     Если (Test != nullptr)
68       Вызывает Test->SetOwner(this)
72   Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
73     Записывает в CanvasDebugDrawDelegateHandle значение UDebugDrawService::Register(TEXT("ZoneGraph"), FDebugDrawDelegate::CreateUObject(this, &UZoneGraphAnnotationTestingComponent::DebugDrawCanvas))
```

<a id="sym-797577"></a>

## UZoneGraphAnnotationTestingComponent::OnUnregister

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationTestingActor.cpp, строка 78 · function

```
void UZoneGraphAnnotationTestingComponent::OnUnregister()
```

AST · строки 78–88

```
80 Если (!HasAnyFlags(RF_ClassDefaultObject))
82   Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
83     Вызывает UDebugDrawService::Unregister(CanvasDebugDrawDelegateHandle)
87 Вызывает Super::OnUnregister()
```

<a id="sym-797578"></a>

## UZoneGraphAnnotationTestingComponent::CreateDebugSceneProxy

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationTestingActor.cpp, строка 91 · function

```
FDebugRenderSceneProxy * UZoneGraphAnnotationTestingComponent::CreateDebugSceneProxy()
```

AST · строки 91–96

```
93 Объявляет — FZoneGraphAnnotationSceneProxy* DebugProxy = new FZoneGraphAnnotationSceneProxy(*this, FZoneGraphAnnotationSceneProxy::WireMesh);
94 Вызывает DebugDraw(DebugProxy)
95 Возвращает DebugProxy
```

<a id="sym-797579"></a>

## UZoneGraphAnnotationTestingComponent::DebugDraw

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationTestingActor.cpp, строка 98 · function

```
void UZoneGraphAnnotationTestingComponent::DebugDraw(FDebugRenderSceneProxy * DebugProxy)
```

AST · строки 98–107

```
100 Перебор — for (UZoneGraphAnnotationTest* Test : Tests)
102   Если (Test != nullptr)
104     Вызывает Test->DebugDraw(DebugProxy)
```

<a id="sym-797580"></a>

## UZoneGraphAnnotationTestingComponent::DebugDrawCanvas

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationTestingActor.cpp, строка 109 · function

```
void UZoneGraphAnnotationTestingComponent::DebugDrawCanvas(UCanvas * Canvas,APlayerController * PlayerController)
```

AST · строки 109–118

```
111 Перебор — for (UZoneGraphAnnotationTest* Test : Tests)
113   Если (Test != nullptr)
115     Вызывает Test->DebugDrawCanvas(Canvas, PlayerController)
```

<a id="sym-797581"></a>

## AZoneGraphAnnotationTestingActor::AZoneGraphAnnotationTestingActor

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationTestingActor.cpp, строка 124 · function

```
AZoneGraphAnnotationTestingActor::AZoneGraphAnnotationTestingActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 124–132

```
125 Инициализирует — : Super(ObjectInitializer)
127 Записывает в TestingComp значение CreateDefaultSubobject<UZoneGraphAnnotationTestingComponent>(TEXT("TestingComp"))
128 Записывает в RootComponent значение TestingComp
130 Вызывает SetHidden(true)
131 Вызывает SetCanBeDamaged(false)
```

<a id="sym-797582"></a>

## AZoneGraphAnnotationTestingActor::Trigger

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationTestingActor.cpp, строка 134 · function

```
void AZoneGraphAnnotationTestingActor::Trigger()
```

AST · строки 134–140

```
136 Если (TestingComp != nullptr)
138   Вызывает TestingComp->Trigger()
```

<a id="sym-797583"></a>

## AZoneGraphAnnotationTestingActor::PostEditMove

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationTestingActor.cpp, строка 143 · function

```
void AZoneGraphAnnotationTestingActor::PostEditMove(bool bFinished)
```

AST · строки 143–149

```
145 Если (TestingComp != nullptr)
147   Вызывает TestingComp->MarkRenderStateDirty()
```

<a id="sym-797584"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationTypes.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogZoneGraphAnnotations)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-797585"></a>

## FZoneGraphAnnotationsModule::StartupModule

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationsModule.cpp, строка 8 · prototype

```
void FZoneGraphAnnotationsModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-797586"></a>

## FZoneGraphAnnotationsModule::ShutdownModule

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationsModule.cpp, строка 9 · prototype

```
void FZoneGraphAnnotationsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0798.md#sym-797588)

<a id="sym-797587"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationsModule.cpp, строка 12 · function

```
IMPLEMENT_MODULE(IZoneGraphAnnotationsModule,ZoneGraphAnnotations)
```

Границы Ctags · строки 12–17

```
15 Пустое тело функции.
```

<a id="sym-797588"></a>

## FZoneGraphAnnotationsModule::ShutdownModule

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Private/ZoneGraphAnnotationsModule.cpp, строка 19 · function

```
void FZoneGraphAnnotationsModule::ShutdownModule()
```

AST · строки 19–23

```
20 Пустое тело функции.
```

<a id="sym-797589"></a>

## FZoneGraphObstacleDisturbanceArea::operator ==

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 53 · function

```
bool FZoneGraphObstacleDisturbanceArea::operator ==(const FZoneGraphObstacleDisturbanceArea & Other) const
```

Результат определяет оператор == для левого операнда ObstacleID и правого операнда Other.ObstacleID.

AST · строки 53–53

```
53 Возвращает ObstacleID == Other.ObstacleID
```

<a id="sym-797590"></a>

## FZoneGraphEscapeLaneAction::FZoneGraphEscapeLaneAction

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 101 · prototype

```
FZoneGraphEscapeLaneAction::FZoneGraphEscapeLaneAction()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-797591"></a>

## FZoneGraphEscapeLaneAction::FZoneGraphEscapeLaneAction

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 102 · function

```
FZoneGraphEscapeLaneAction::FZoneGraphEscapeLaneAction(const int32 InLaneIndex)
```

AST · строки 102–102

```
102 Инициализирует — : LaneIndex(InLaneIndex)
102 Пустое тело функции.
```

<a id="sym-797592"></a>

## FZoneGraphEscapeLaneAction::FindSpanIndex

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 107 · function

```
uint8 FZoneGraphEscapeLaneAction::FindSpanIndex(const float Distance) const
```

AST · строки 107–117

```
109 Цикл — for (uint8 SpanIndex = 0; SpanIndex < SpanCount; SpanIndex++)
111   Если (Distance < Spans[SpanIndex].SplitDistance)
113     Возвращает SpanIndex
116 Возвращает SpanCount - 1
```

<a id="sym-797593"></a>

## UZoneGraphDisturbanceAnnotation::UZoneGraphDisturbanceAnnotation

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 159 · prototype

```
UE_API UZoneGraphDisturbanceAnnotation::UZoneGraphDisturbanceAnnotation(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0798.md#sym-797520)

<a id="sym-797594"></a>

## UZoneGraphDisturbanceAnnotation::GetEscapeAction

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 162 · function

```
const FZoneGraphEscapeLaneAction * UZoneGraphDisturbanceAnnotation::GetEscapeAction(const FZoneGraphLaneHandle LaneHandle) const
```

AST · строки 162–167

```
164 Объявляет — const FZoneGraphDataEscapeGraph& EscapeGraph = EscapeGraphs[LaneHandle.DataHandle.Index];
165 Объявляет — const int32* Index = EscapeGraph.LanesToEscapeLookup.Find(LaneHandle.Index);
166 Возвращает Index != nullptr ? &EscapeGraph.LanesToEscape[*Index] : nullptr
```

<a id="sym-797595"></a>

## UZoneGraphDisturbanceAnnotation::PostSubsystemsInitialized

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 171 · prototype

```
UE_API void UZoneGraphDisturbanceAnnotation::PostSubsystemsInitialized()
```

[Разбор связанной реализации](symbols-0798.md#sym-797521)

<a id="sym-797596"></a>

## UZoneGraphDisturbanceAnnotation::GetAnnotationTags

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 173 · prototype

```
UE_API FZoneGraphTagMask UZoneGraphDisturbanceAnnotation::GetAnnotationTags() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797536)

<a id="sym-797597"></a>

## UZoneGraphDisturbanceAnnotation::TickAnnotation

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 175 · prototype

```
UE_API void UZoneGraphDisturbanceAnnotation::TickAnnotation(const float DeltaTime,FZoneGraphAnnotationTagContainer & AnnotationTagContainer)
```

[Разбор связанной реализации](symbols-0798.md#sym-797522)

<a id="sym-797598"></a>

## UZoneGraphDisturbanceAnnotation::HandleEvents

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 176 · prototype

```
UE_API void UZoneGraphDisturbanceAnnotation::HandleEvents(const FInstancedStructContainer & Events)
```

[Разбор связанной реализации](symbols-0798.md#sym-797531)

<a id="sym-797599"></a>

## UZoneGraphDisturbanceAnnotation::PostZoneGraphDataAdded

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 178 · prototype

```
UE_API void UZoneGraphDisturbanceAnnotation::PostZoneGraphDataAdded(const AZoneGraphData & ZoneGraphData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797534)

<a id="sym-797600"></a>

## UZoneGraphDisturbanceAnnotation::PreZoneGraphDataRemoved

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 179 · prototype

```
UE_API void UZoneGraphDisturbanceAnnotation::PreZoneGraphDataRemoved(const AZoneGraphData & ZoneGraphData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797535)

<a id="sym-797601"></a>

## UZoneGraphDisturbanceAnnotation::UpdateDangerLanes

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 181 · prototype

```
UE_API void UZoneGraphDisturbanceAnnotation::UpdateDangerLanes()
```

[Разбор связанной реализации](symbols-0798.md#sym-797523)

<a id="sym-797602"></a>

## UZoneGraphDisturbanceAnnotation::UpdateAnnotationTags

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 182 · prototype

```
UE_API void UZoneGraphDisturbanceAnnotation::UpdateAnnotationTags(FZoneGraphAnnotationTagContainer & AnnotationTagContainer)
```

[Разбор связанной реализации](symbols-0798.md#sym-797530)

<a id="sym-797603"></a>

## UZoneGraphDisturbanceAnnotation::DebugDraw

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 185 · prototype

```
UE_API void UZoneGraphDisturbanceAnnotation::DebugDraw(FZoneGraphAnnotationSceneProxy * DebugProxy)
```

[Разбор связанной реализации](symbols-0798.md#sym-797537)

<a id="sym-797604"></a>

## UZoneGraphDisturbanceAnnotation::DebugDrawCanvas

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 186 · prototype

```
UE_API void UZoneGraphDisturbanceAnnotation::DebugDrawCanvas(UCanvas * Canvas,APlayerController *)
```

[Разбор связанной реализации](symbols-0798.md#sym-797538)

<a id="sym-797605"></a>

## UZoneGraphDisturbanceAnnotation::CalculateEscapeGraph

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 191 · prototype

```
UE_API void UZoneGraphDisturbanceAnnotation::CalculateEscapeGraph(FZoneGraphDataEscapeGraph & EscapeGraph)
```

[Разбор связанной реализации](symbols-0798.md#sym-797525)

<a id="sym-797606"></a>

## UZoneGraphDisturbanceAnnotationTest::CalcBounds

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 244 · prototype

```
UE_API FBox UZoneGraphDisturbanceAnnotationTest::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797539)

<a id="sym-797607"></a>

## UZoneGraphDisturbanceAnnotationTest::DebugDraw

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 245 · prototype

```
UE_API void UZoneGraphDisturbanceAnnotationTest::DebugDraw(FDebugRenderSceneProxy * DebugProxy)
```

[Разбор связанной реализации](symbols-0798.md#sym-797540)

<a id="sym-797608"></a>

## UZoneGraphDisturbanceAnnotationTest::Trigger

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotation.h, строка 249 · prototype

```
UE_API void UZoneGraphDisturbanceAnnotationTest::Trigger()
```

[Разбор связанной реализации](symbols-0798.md#sym-797541)

<a id="sym-797609"></a>

## UZoneGraphDisturbanceAnnotationBPLibrary::TriggerDanger

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/Annotations/ZoneGraphDisturbanceAnnotationBPLibrary.h, строка 30 · prototype

```
UE_API void UZoneGraphDisturbanceAnnotationBPLibrary::TriggerDanger(UObject * WorldContextObject,const AActor * Instigator,const FVector Position,const float Radius,const float Duration)
```

[Разбор связанной реализации](symbols-0798.md#sym-797542)

Комментарий исходника

```
Triggers Danger event at specific location.
@param Instigator (optional) identifies this event coming from specific Instigator, only one danger will persist per instigator.
@param Position Position of the danger.
@param Radius Radius of the danger.
@param Duration Duration of the danger.
```

<a id="sym-797610"></a>

## IZoneGraphAnnotationsModule::Get

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/IZoneGraphAnnotationsModule.h, строка 25 · function

```
IZoneGraphAnnotationsModule & IZoneGraphAnnotationsModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IZoneGraphAnnotationsModule>( "ZoneGraphAnnotations" )
```

<a id="sym-797611"></a>

## IZoneGraphAnnotationsModule::IsAvailable

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/IZoneGraphAnnotationsModule.h, строка 35 · function

```
bool IZoneGraphAnnotationsModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "ZoneGraphAnnotations" )
```

<a id="sym-797612"></a>

## FZoneGraphAnnotationSceneProxy::FZoneGraphAnnotationSceneProxy

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 25 · prototype

```
UE_API FZoneGraphAnnotationSceneProxy::FZoneGraphAnnotationSceneProxy(const UPrimitiveComponent & InComponent,const EDrawType InDrawType=EDrawType::WireMesh)
```

[Разбор связанной реализации](symbols-0798.md#sym-797543)

<a id="sym-797613"></a>

## FZoneGraphAnnotationSceneProxy::GetTypeHash

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 27 · prototype

```
UE_API SIZE_T FZoneGraphAnnotationSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797544)

<a id="sym-797614"></a>

## FZoneGraphAnnotationSceneProxy::GetViewRelevance

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 28 · prototype

```
UE_API FPrimitiveViewRelevance FZoneGraphAnnotationSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797545)

<a id="sym-797615"></a>

## FZoneGraphAnnotationSceneProxy::GetMemoryFootprint

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 29 · prototype

```
UE_API uint32 FZoneGraphAnnotationSceneProxy::GetMemoryFootprint(void) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797546)

<a id="sym-797616"></a>

## UZoneGraphAnnotationComponent::UZoneGraphAnnotationComponent

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 43 · prototype

```
UE_API UZoneGraphAnnotationComponent::UZoneGraphAnnotationComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0798.md#sym-797547)

<a id="sym-797617"></a>

## UZoneGraphAnnotationComponent::PostSubsystemsInitialized

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 46 · prototype

```
UE_API void UZoneGraphAnnotationComponent::PostSubsystemsInitialized()
```

[Разбор связанной реализации](symbols-0798.md#sym-797551)

Комментарий исходника

```
Called during OnRegister(), or after all subsystems have been initialized.
```

<a id="sym-797618"></a>

## UZoneGraphAnnotationComponent::TickAnnotation

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 49 · function

```
void UZoneGraphAnnotationComponent::TickAnnotation(const float DeltaTime,FZoneGraphAnnotationTagContainer & AnnotationTagContainer)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-797619"></a>

## UZoneGraphAnnotationComponent::HandleEvents

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 52 · function

```
void UZoneGraphAnnotationComponent::HandleEvents(const FInstancedStructContainer & Events)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-797620"></a>

## UZoneGraphAnnotationComponent::GetAnnotationTags

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 55 · function

```
FZoneGraphTagMask UZoneGraphAnnotationComponent::GetAnnotationTags() const
```

AST · строки 55–55

```
55 Возвращает FZoneGraphTagMask::None
```

<a id="sym-797621"></a>

## UZoneGraphAnnotationComponent::PostZoneGraphDataAdded

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 58 · function

```
void UZoneGraphAnnotationComponent::PostZoneGraphDataAdded(const AZoneGraphData & ZoneGraphData)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-797622"></a>

## UZoneGraphAnnotationComponent::PreZoneGraphDataRemoved

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 61 · function

```
void UZoneGraphAnnotationComponent::PreZoneGraphDataRemoved(const AZoneGraphData & ZoneGraphData)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-797623"></a>

## UZoneGraphAnnotationComponent::GetFirstViewPoint

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 65 · prototype

```
UE_API void UZoneGraphAnnotationComponent::GetFirstViewPoint(FVector & ViewLocation,FRotator & ViewRotation) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797555)

Комментарий исходника

```
Returns first view point (player controller or debug camera)
```

<a id="sym-797624"></a>

## UZoneGraphAnnotationComponent::GetMaxDebugDrawDistance

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 68 · prototype

```
UE_API float UZoneGraphAnnotationComponent::GetMaxDebugDrawDistance() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797556)

Комментарий исходника

```
Returns ZoneGraph max debug draw distance.
```

<a id="sym-797625"></a>

## UZoneGraphAnnotationComponent::DebugDraw

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 71 · function

```
void UZoneGraphAnnotationComponent::DebugDraw(FZoneGraphAnnotationSceneProxy * DebugProxy)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-797626"></a>

## UZoneGraphAnnotationComponent::DebugDrawCanvas

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 74 · function

```
void UZoneGraphAnnotationComponent::DebugDrawCanvas(UCanvas * Canvas,APlayerController *)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-797627"></a>

## UZoneGraphAnnotationComponent::OnPostZoneGraphDataAdded

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 79 · prototype

```
UE_API void UZoneGraphAnnotationComponent::OnPostZoneGraphDataAdded(const AZoneGraphData * ZoneGraphData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797553)

<a id="sym-797628"></a>

## UZoneGraphAnnotationComponent::OnPreZoneGraphDataRemoved

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 80 · prototype

```
UE_API void UZoneGraphAnnotationComponent::OnPreZoneGraphDataRemoved(const AZoneGraphData * ZoneGraphData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797554)

<a id="sym-797629"></a>

## UZoneGraphAnnotationComponent::OnPostWorldInit

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 81 · prototype

```
UE_API void UZoneGraphAnnotationComponent::OnPostWorldInit(UWorld * World,const UWorld::InitializationValues)
```

[Разбор связанной реализации](symbols-0798.md#sym-797550)

<a id="sym-797630"></a>

## UZoneGraphAnnotationComponent::PostEditChangeChainProperty

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 84 · prototype

```
UE_API void UZoneGraphAnnotationComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0798.md#sym-797548)

<a id="sym-797631"></a>

## UZoneGraphAnnotationComponent::OnRegister

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 87 · prototype

```
UE_API void UZoneGraphAnnotationComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0798.md#sym-797549)

<a id="sym-797632"></a>

## UZoneGraphAnnotationComponent::OnUnregister

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 88 · prototype

```
UE_API void UZoneGraphAnnotationComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0798.md#sym-797552)

<a id="sym-797633"></a>

## UZoneGraphAnnotationComponent::CalcBounds

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 90 · prototype

```
UE_API FBoxSphereBounds UZoneGraphAnnotationComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797558)

<a id="sym-797634"></a>

## UZoneGraphAnnotationComponent::CreateDebugSceneProxy

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationComponent.h, строка 97 · prototype

```
UE_API FDebugRenderSceneProxy * UZoneGraphAnnotationComponent::CreateDebugSceneProxy()
```

[Разбор связанной реализации](symbols-0798.md#sym-797557)

<a id="sym-797635"></a>

## FZoneGraphAnnotationTagContainer::GetMutableAnnotationTagsForData

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationSubsystem.h, строка 35 · function

```
TArrayView<FZoneGraphTagMask> FZoneGraphAnnotationTagContainer::GetMutableAnnotationTagsForData(const FZoneGraphDataHandle DataHandle)
```

AST · строки 35–39

```
37 Вызывает check(DataAnnotationTags[DataHandle.Index].DataHandle == DataHandle)
38 Возвращает DataAnnotationTags[DataHandle.Index].LaneTags
```

<a id="sym-797636"></a>

## FRegisteredZoneGraphAnnotation::Reset

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationSubsystem.h, строка 54 · function

```
void FRegisteredZoneGraphAnnotation::Reset()
```

AST · строки 54–58

```
56 Записывает в AnnotationComponent значение nullptr
57 Записывает в AnnotationTags значение FZoneGraphTagMask::None
```

<a id="sym-797637"></a>

## UZoneGraphAnnotationSubsystem::UZoneGraphAnnotationSubsystem

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationSubsystem.h, строка 76 · prototype

```
UE_API UZoneGraphAnnotationSubsystem::UZoneGraphAnnotationSubsystem()
```

[Разбор связанной реализации](symbols-0798.md#sym-797559)

<a id="sym-797638"></a>

## UZoneGraphAnnotationSubsystem::RegisterAnnotationComponent

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationSubsystem.h, строка 79 · prototype

```
UE_API void UZoneGraphAnnotationSubsystem::RegisterAnnotationComponent(UZoneGraphAnnotationComponent & Component)
```

[Разбор связанной реализации](symbols-0798.md#sym-797561)

Комментарий исходника

```
Registers Annotation component
```

<a id="sym-797639"></a>

## UZoneGraphAnnotationSubsystem::UnregisterAnnotationComponent

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationSubsystem.h, строка 82 · prototype

```
UE_API void UZoneGraphAnnotationSubsystem::UnregisterAnnotationComponent(UZoneGraphAnnotationComponent & Component)
```

[Разбор связанной реализации](symbols-0798.md#sym-797562)

Комментарий исходника

```
Unregisters Annotation component
```

<a id="sym-797640"></a>

## UZoneGraphAnnotationSubsystem::SendEvent

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationSubsystem.h, строка 86 · function

```
TEnableIf<TIsDerivedFrom<T,FZoneGraphAnnotationEventBase>::IsDerived,void>::Type UZoneGraphAnnotationSubsystem::SendEvent(const T & InRequest)
```

AST · строки 86–93

```
88 Объявляет — FConstStructView Event = FConstStructView::Make(InRequest);
91 Объявляет — UE::TScopeLock ScopeLock(EventsLock);
92 Вызывает Events[CurrentEventStream].Append(MakeArrayView(&Event, 1))
```

<a id="sym-797641"></a>

## UZoneGraphAnnotationSubsystem::GetAnnotationTags

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationSubsystem.h, строка 96 · function

```
FZoneGraphTagMask UZoneGraphAnnotationSubsystem::GetAnnotationTags(const FZoneGraphLaneHandle LaneHandle) const
```

AST · строки 96–101

```
98 Вызывает check(AnnotationTagContainer.DataAnnotationTags.IsValidIndex(LaneHandle.DataHandle.Index))
99 Объявляет — const FZoneGraphDataAnnotationTags& AnnotationTags = AnnotationTagContainer.DataAnnotationTags[LaneHandle.DataHandle.Index];
100 Возвращает AnnotationTags.LaneTags[LaneHandle.Index]
```

<a id="sym-797642"></a>

## UZoneGraphAnnotationSubsystem::GetFirstAnnotationForTag

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationSubsystem.h, строка 104 · function

```
UZoneGraphAnnotationComponent * UZoneGraphAnnotationSubsystem::GetFirstAnnotationForTag(const FZoneGraphTag AnnotationTag) const
```

AST · строки 104–107

```
106 Возвращает AnnotationTag.IsValid() ? TagToAnnotationLookup[AnnotationTag.Get()] : nullptr
```

<a id="sym-797643"></a>

## UZoneGraphAnnotationSubsystem::ReregisterTagsInEditor

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationSubsystem.h, строка 111 · prototype

```
UE_API void UZoneGraphAnnotationSubsystem::ReregisterTagsInEditor()
```

[Разбор связанной реализации](symbols-0798.md#sym-797567)

<a id="sym-797644"></a>

## UZoneGraphAnnotationSubsystem::PostZoneGraphDataAdded

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationSubsystem.h, строка 116 · prototype

```
UE_API void UZoneGraphAnnotationSubsystem::PostZoneGraphDataAdded(const AZoneGraphData * ZoneGraphData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797568)

<a id="sym-797645"></a>

## UZoneGraphAnnotationSubsystem::PreZoneGraphDataRemoved

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationSubsystem.h, строка 117 · prototype

```
UE_API void UZoneGraphAnnotationSubsystem::PreZoneGraphDataRemoved(const AZoneGraphData * ZoneGraphData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797569)

<a id="sym-797646"></a>

## UZoneGraphAnnotationSubsystem::AddToAnnotationLookup

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationSubsystem.h, строка 119 · prototype

```
UE_API void UZoneGraphAnnotationSubsystem::AddToAnnotationLookup(UZoneGraphAnnotationComponent & Annotation,const FZoneGraphTagMask AnnotationTags)
```

[Разбор связанной реализации](symbols-0798.md#sym-797565)

<a id="sym-797647"></a>

## UZoneGraphAnnotationSubsystem::RemoveFromAnnotationLookup

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationSubsystem.h, строка 120 · prototype

```
UE_API void UZoneGraphAnnotationSubsystem::RemoveFromAnnotationLookup(UZoneGraphAnnotationComponent & Annotation)
```

[Разбор связанной реализации](symbols-0798.md#sym-797566)

<a id="sym-797648"></a>

## UZoneGraphAnnotationSubsystem::Initialize

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationSubsystem.h, строка 122 · prototype

```
UE_API void UZoneGraphAnnotationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0798.md#sym-797560)

<a id="sym-797649"></a>

## UZoneGraphAnnotationSubsystem::Deinitialize

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationSubsystem.h, строка 123 · prototype

```
UE_API void UZoneGraphAnnotationSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0798.md#sym-797564)

<a id="sym-797650"></a>

## UZoneGraphAnnotationSubsystem::Tick

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationSubsystem.h, строка 124 · prototype

```
UE_API void UZoneGraphAnnotationSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0798.md#sym-797570)

<a id="sym-797651"></a>

## UZoneGraphAnnotationSubsystem::GetStatId

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationSubsystem.h, строка 125 · prototype

```
UE_API TStatId UZoneGraphAnnotationSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797571)

<a id="sym-797652"></a>

## UZoneGraphAnnotationSubsystem::UE_MT_DECLARE_RW_ACCESS_DETECTOR

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationSubsystem.h, строка 134 · prototype

```
UZoneGraphAnnotationSubsystem::UE_MT_DECLARE_RW_ACCESS_DETECTOR(EventsDetector)
```

[Одноимённые определения макроса](macros.md#macro-1949)

<a id="sym-797653"></a>

## UZoneGraphAnnotationTest::Trigger

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 22 · function

```
void UZoneGraphAnnotationTest::Trigger()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-797654"></a>

## UZoneGraphAnnotationTest::CalcBounds

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 25 · function

```
FBox UZoneGraphAnnotationTest::CalcBounds(const FTransform & LocalToWorld) const
```

Возвращает результат FBox с аргументами ForceInit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает FBox(ForceInit)
```

<a id="sym-797655"></a>

## UZoneGraphAnnotationTest::DebugDraw

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 26 · function

```
void UZoneGraphAnnotationTest::DebugDraw(FDebugRenderSceneProxy * DebugProxy)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-797656"></a>

## UZoneGraphAnnotationTest::DebugDrawCanvas

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 27 · function

```
void UZoneGraphAnnotationTest::DebugDrawCanvas(UCanvas * Canvas,APlayerController *)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-797657"></a>

## UZoneGraphAnnotationTest::SetOwner

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 30 · function

```
void UZoneGraphAnnotationTest::SetOwner(UZoneGraphAnnotationTestingComponent * Owner)
```

AST · строки 30–30

```
30 Записывает в OwnerComponent значение Owner
30 Вызывает OnOwnerSet()
```

<a id="sym-797658"></a>

## UZoneGraphAnnotationTest::GetOwner

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 31 · function

```
const UZoneGraphAnnotationTestingComponent * UZoneGraphAnnotationTest::GetOwner() const
```

AST · строки 31–31

```
31 Возвращает OwnerComponent
```

<a id="sym-797659"></a>

## UZoneGraphAnnotationTest::OnOwnerSet

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 34 · function

```
void UZoneGraphAnnotationTest::OnOwnerSet()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-797660"></a>

## UZoneGraphAnnotationTestingComponent::UZoneGraphAnnotationTestingComponent

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 47 · prototype

```
UE_API UZoneGraphAnnotationTestingComponent::UZoneGraphAnnotationTestingComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0798.md#sym-797572)

<a id="sym-797661"></a>

## UZoneGraphAnnotationTestingComponent::CalcBounds

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 49 · prototype

```
UE_API FBoxSphereBounds UZoneGraphAnnotationTestingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797573)

<a id="sym-797662"></a>

## UZoneGraphAnnotationTestingComponent::Trigger

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 51 · prototype

```
UE_API void UZoneGraphAnnotationTestingComponent::Trigger()
```

[Разбор связанной реализации](symbols-0798.md#sym-797574)

<a id="sym-797663"></a>

## UZoneGraphAnnotationTestingComponent::PostEditChangeChainProperty

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 56 · prototype

```
UE_API void UZoneGraphAnnotationTestingComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0798.md#sym-797575)

<a id="sym-797664"></a>

## UZoneGraphAnnotationTestingComponent::OnRegister

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 59 · prototype

```
UE_API void UZoneGraphAnnotationTestingComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0798.md#sym-797576)

<a id="sym-797665"></a>

## UZoneGraphAnnotationTestingComponent::OnUnregister

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 60 · prototype

```
UE_API void UZoneGraphAnnotationTestingComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0798.md#sym-797577)

<a id="sym-797666"></a>

## UZoneGraphAnnotationTestingComponent::CreateDebugSceneProxy

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 64 · prototype

```
UE_API FDebugRenderSceneProxy * UZoneGraphAnnotationTestingComponent::CreateDebugSceneProxy()
```

[Разбор связанной реализации](symbols-0798.md#sym-797578)

<a id="sym-797667"></a>

## UZoneGraphAnnotationTestingComponent::DebugDraw

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 65 · prototype

```
UE_API void UZoneGraphAnnotationTestingComponent::DebugDraw(FDebugRenderSceneProxy * DebugProxy)
```

[Разбор связанной реализации](symbols-0798.md#sym-797579)

<a id="sym-797668"></a>

## UZoneGraphAnnotationTestingComponent::DebugDrawCanvas

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 66 · prototype

```
UE_API void UZoneGraphAnnotationTestingComponent::DebugDrawCanvas(UCanvas * Canvas,APlayerController *)
```

[Разбор связанной реализации](symbols-0798.md#sym-797580)

<a id="sym-797669"></a>

## AZoneGraphAnnotationTestingActor::AZoneGraphAnnotationTestingActor

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 82 · prototype

```
UE_API AZoneGraphAnnotationTestingActor::AZoneGraphAnnotationTestingActor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0798.md#sym-797581)

<a id="sym-797670"></a>

## AZoneGraphAnnotationTestingActor::Trigger

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 89 · prototype

```
UE_API void AZoneGraphAnnotationTestingActor::Trigger()
```

[Разбор связанной реализации](symbols-0798.md#sym-797582)

Комментарий исходника

```
Simple trigger function to trigger something on the tests.
Ideally this would be part of each test, but it does not work there.
```

<a id="sym-797671"></a>

## AZoneGraphAnnotationTestingActor::PostEditMove

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTestingActor.h, строка 93 · prototype

```
UE_API void AZoneGraphAnnotationTestingActor::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-0798.md#sym-797583)

<a id="sym-797672"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTypes.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogZoneGraphAnnotations,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-797673"></a>

## FMassLaneObstacleID::FMassLaneObstacleID

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTypes.h, строка 22 · function

```
FMassLaneObstacleID::FMassLaneObstacleID()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-797674"></a>

## FMassLaneObstacleID::GetNextUniqueID

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTypes.h, строка 25 · function

```
FMassLaneObstacleID FMassLaneObstacleID::GetNextUniqueID()
```

AST · строки 25–29

```
27 Вызывает check(NextUniqueID < MAX_uint64)
28 Возвращает FMassLaneObstacleID(NextUniqueID++)
```

<a id="sym-797675"></a>

## FMassLaneObstacleID::operator ==

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTypes.h, строка 31 · function

```
bool FMassLaneObstacleID::operator ==(const FMassLaneObstacleID & Other) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Other.Value.

AST · строки 31–34

```
33 Возвращает Value == Other.Value
```

<a id="sym-797676"></a>

## FMassLaneObstacleID::GetValue

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTypes.h, строка 36 · function

```
uint64 FMassLaneObstacleID::GetValue() const
```

AST · строки 36–36

```
36 Возвращает Value
```

<a id="sym-797677"></a>

## FMassLaneObstacleID::IsValid

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTypes.h, строка 38 · function

```
bool FMassLaneObstacleID::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда MAX_uint64.

AST · строки 38–38

```
38 Возвращает Value != MAX_uint64
```

<a id="sym-797678"></a>

## FMassLaneObstacleID::FMassLaneObstacleID

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTypes.h, строка 43 · function

```
FMassLaneObstacleID::FMassLaneObstacleID(uint64 ID)
```

AST · строки 43–43

```
43 Инициализирует — : Value(ID)
43 Пустое тело функции.
```

<a id="sym-797679"></a>

## GetTypeHash

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/Public/ZoneGraphAnnotationTypes.h, строка 47 · function

```
uint32 GetTypeHash(const FMassLaneObstacleID & Obs)
```

AST · строки 47–50

```
49 Возвращает ::GetTypeHash(Obs.GetValue())
```

<a id="sym-797680"></a>

## DisplayGammaCorrection

Plugins/Runtime/nDisplay/Shaders/Private/DisplayClusterColorCorrection.ush, строка 14 · function

```
float3 DisplayGammaCorrection(precise float3 InColor,precise float InGamma)
```

AST · строки 14–17

```
16 Возвращает sign(InColor) * pow(abs(InColor), InGamma)
```

<a id="sym-797681"></a>

## SafeRcp

Plugins/Runtime/nDisplay/Shaders/Private/DisplayClusterColorCorrection.ush, строка 19 · function

```
float SafeRcp(float x)
```

AST · строки 19–22

```
21 Возвращает x > 0.0 ? rcp(x) : 0.0
```

<a id="sym-797682"></a>

## Unpremultiply

Plugins/Runtime/nDisplay/Shaders/Private/DisplayClusterColorCorrection.ush, строка 24 · function

```
float4 Unpremultiply(float4 InColor)
```

AST · строки 24–27

```
26 Возвращает float4(InColor.xyz * SafeRcp(InColor.w), InColor.w)
```

<a id="sym-797683"></a>

## Premultiply

Plugins/Runtime/nDisplay/Shaders/Private/DisplayClusterColorCorrection.ush, строка 29 · function

```
float4 Premultiply(float4 InColor)
```

Возвращает результат float4 с аргументами InColor.xyz * InColor.w, InColor.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает float4(InColor.xyz * InColor.w, InColor.w)
```

<a id="sym-797684"></a>

## InvertedUnpremultiply

Plugins/Runtime/nDisplay/Shaders/Private/DisplayClusterColorCorrection.ush, строка 34 · function

```
float4 InvertedUnpremultiply(float4 InColor)
```

AST · строки 34–37

```
36 Возвращает float4(InColor.xyz * SafeRcp(1.0f-InColor.w), InColor.w)
```

<a id="sym-797685"></a>

## InvertedPremultiply

Plugins/Runtime/nDisplay/Shaders/Private/DisplayClusterColorCorrection.ush, строка 39 · function

```
float4 InvertedPremultiply(float4 InColor)
```

AST · строки 39–42

```
41 Возвращает float4(InColor.xyz * (1.0f-InColor.w), InColor.w)
```

<a id="sym-797686"></a>

## PrintCharacterA

Plugins/Runtime/nDisplay/Shaders/Private/FrameStats.usf, строка 12 · function

```
void PrintCharacterA(int2 PixelPos,inout float4 OutColor,float4 FontColor,inout int2 LeftTop,int CharacterID)
```

AST с фрагментами · строки 12–28

```
14 Объявляет — uint2 Rel = (uint2)(PixelPos - LeftTop);
17 Объявляет — FLATTEN if (Rel.x < (NATIVE_CHARACTER_RES + 1) && Rel.y < (NATIVE_CHARACTER_RES + 1))
19 Записывает в OutColor значение lerp(OutColor, float4(0.0f, 0.0f, 0.0f, 0.0f), SampleMiniFont(CharacterID, Rel - uint2(1, 1)))
22 Объявляет — FLATTEN if (Rel.x < (NATIVE_CHARACTER_RES) && Rel.y < (NATIVE_CHARACTER_RES))
24 Записывает в OutColor значение lerp(OutColor, FontColor, SampleMiniFont(CharacterID, Rel))
27 Обновляет LeftTop.x операцией += с NATIVE_CHARACTER_RES
```

<a id="sym-797687"></a>

## PrintTwoDigitUintA

Plugins/Runtime/nDisplay/Shaders/Private/FrameStats.usf, строка 30 · function

```
void PrintTwoDigitUintA(int2 PixelPos,inout float4 OutColor,float4 FontColor,inout int2 Cursor,uint Number)
```

AST · строки 30–36

```
32 Объявляет — float FloatNumber = float(Number) + 0.05f;
34 Вызывает PrintCharacterA(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(FloatNumber, 10))
35 Вызывает PrintCharacterA(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(FloatNumber, 1))
```

<a id="sym-797688"></a>

## PrintLargeUintA

Plugins/Runtime/nDisplay/Shaders/Private/FrameStats.usf, строка 38 · function

```
void PrintLargeUintA(int2 PixelPos,inout float4 OutColor,float4 FontColor,inout int2 Cursor,uint Number)
```

AST · строки 38–50

```
40 Объявляет — float FloatNumber = float(Number) + 0.05f;
43 Вызывает PrintCharacterA(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(FloatNumber, 1000000))
44 Вызывает PrintCharacterA(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(FloatNumber, 100000))
45 Вызывает PrintCharacterA(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(FloatNumber, 10000))
46 Вызывает PrintCharacterA(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(FloatNumber, 1000))
47 Вызывает PrintCharacterA(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(FloatNumber, 100))
48 Вызывает PrintCharacterA(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(FloatNumber, 10))
49 Вызывает PrintCharacterA(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(FloatNumber, 1))
```

<a id="sym-797689"></a>

## PrintTwoDigitUintA

Plugins/Runtime/nDisplay/Shaders/Private/FrameStats.usf, строка 68 · prototype

```
PrintTwoDigitUintA(PixelPos,OutColor,FontColor,Cursor,HoursTC)
```

Вхождение вызова · строки 68–68

```
68 В теле другой функции вызывается PrintTwoDigitUintA(PixelPos, OutColor, FontColor, Cursor, HoursTC). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-797690"></a>

## PrintCharacterA

Plugins/Runtime/nDisplay/Shaders/Private/FrameStats.usf, строка 69 · prototype

```
PrintCharacterA(PixelPos,OutColor,FontColor,Cursor,Semicolon)
```

Вхождение вызова · строки 69–69

```
69 В теле другой функции вызывается PrintCharacterA(PixelPos, OutColor, FontColor, Cursor, Semicolon). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-797691"></a>

## PrintTwoDigitUintA

Plugins/Runtime/nDisplay/Shaders/Private/FrameStats.usf, строка 70 · prototype

```
PrintTwoDigitUintA(PixelPos,OutColor,FontColor,Cursor,MinutesTC)
```

Вхождение вызова · строки 70–70

```
70 В теле другой функции вызывается PrintTwoDigitUintA(PixelPos, OutColor, FontColor, Cursor, MinutesTC). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-797692"></a>

## PrintCharacterA

Plugins/Runtime/nDisplay/Shaders/Private/FrameStats.usf, строка 71 · prototype

```
PrintCharacterA(PixelPos,OutColor,FontColor,Cursor,Semicolon)
```

Вхождение вызова · строки 71–71

```
71 В теле другой функции вызывается PrintCharacterA(PixelPos, OutColor, FontColor, Cursor, Semicolon). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-797693"></a>

## PrintTwoDigitUintA

Plugins/Runtime/nDisplay/Shaders/Private/FrameStats.usf, строка 72 · prototype

```
PrintTwoDigitUintA(PixelPos,OutColor,FontColor,Cursor,SecondsTC)
```

Вхождение вызова · строки 72–72

```
72 В теле другой функции вызывается PrintTwoDigitUintA(PixelPos, OutColor, FontColor, Cursor, SecondsTC). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-797694"></a>

## PrintCharacterA

Plugins/Runtime/nDisplay/Shaders/Private/FrameStats.usf, строка 73 · prototype

```
PrintCharacterA(PixelPos,OutColor,FontColor,Cursor,Semicolon)
```

Вхождение вызова · строки 73–73

```
73 В теле другой функции вызывается PrintCharacterA(PixelPos, OutColor, FontColor, Cursor, Semicolon). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-797695"></a>

## PrintTwoDigitUintA

Plugins/Runtime/nDisplay/Shaders/Private/FrameStats.usf, строка 74 · prototype

```
PrintTwoDigitUintA(PixelPos,OutColor,FontColor,Cursor,FramesTC)
```

Вхождение вызова · строки 74–74

```
74 В теле другой функции вызывается PrintTwoDigitUintA(PixelPos, OutColor, FontColor, Cursor, FramesTC). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-797696"></a>

## PrintLargeUintA

Plugins/Runtime/nDisplay/Shaders/Private/FrameStats.usf, строка 79 · prototype

```
PrintLargeUintA(PixelPos,OutColor,FontColor,Cursor,FrameCount)
```

Вхождение вызова · строки 79–79

```
79 В теле другой функции вызывается PrintLargeUintA(PixelPos, OutColor, FontColor, Cursor, FrameCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-797697"></a>

## IcvfxWarpVS

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 6 · function

```
OutputVS IcvfxWarpVS(InputVS IN)
```

AST · строки 6–22

```
8 Объявляет — OutputVS OUT;
10 Ветка препроцессора — #if MESH_WARP
11   Записывает в OUT.PFMPosition значение mul(float4(IN.Position.xyz,1.f), MeshToStageProjectionMatrix).xyz
12   Записывает в OUT.UV_Chromakey значение float4(IN.UV_Chromakey, 0.f, 1.f)
13   Объявляет — float4 ScreenPosition = float4(IN.UV.xy, 0, 1);
14   Ветка препроцессора — #else
15     Объявляет — float4 ScreenPosition = IN.Position;
18 Вызывает DrawRectangle(ScreenPosition, IN.UV, OUT.Position, OUT.UV.xy)
19 Записывает в OUT.Position.zw значение float2(0.f, 1.f)
20 Записывает в OUT.UV значение float4(IN.UV, 0.f, 1.f)
21 Возвращает OUT
```

<a id="sym-797698"></a>

## Passthrough_PS

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 24 · function

```
OutputPS Passthrough_PS(OutputVS IN)
```

AST · строки 24–33

```
26 Объявляет — OutputPS OUT;
28 Объявляет — float4 ViewportUV = mul(IN.UV, ViewportTextureProjectionMatrix);
29 Объявляет — float4 ViewportColor = InputTexture.Sample(InputSampler, ViewportUV.xy);
31 Записывает в OUT.Color значение ViewportColor
32 Возвращает OUT
```

<a id="sym-797699"></a>

## ComposeOverlayColor

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 35 · function

```
float3 ComposeOverlayColor(float4 InColor,float4 InOverlayColor)
```

AST · строки 35–38

```
37 Возвращает InOverlayColor.xyz + InColor.xyz * InOverlayColor.w
```

<a id="sym-797700"></a>

## GetFinalLightcardColor

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 41 · function

```
float4 GetFinalLightcardColor(float4 InColor)
```

AST · строки 41–46

```
45 Возвращает InColor
```

<a id="sym-797701"></a>

## ComposeRenderPassTwoOverlays

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 51 · function

```
float4 ComposeRenderPassTwoOverlays(float4 InOverlay1,float4 InOverlay2)
```

AST · строки 51–54

```
53 Возвращает float4(ComposeOverlayColor(InOverlay1, InOverlay2), InOverlay1.w * InOverlay2.w)
```

<a id="sym-797702"></a>

## GetLightCardUnderTextureColor

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 59 · function

```
float4 GetLightCardUnderTextureColor(float2 InUV)
```

Возвращает результат LightCardUnderTexture.Sample с аргументами LightCardUnderSampler, InUV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает LightCardUnderTexture.Sample(LightCardUnderSampler, InUV)
```

<a id="sym-797703"></a>

## GetLightCardOverTextureColor

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 64 · function

```
float4 GetLightCardOverTextureColor(float2 InUV)
```

Возвращает результат LightCardOverTexture.Sample с аргументами LightCardOverSampler, InUV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает LightCardOverTexture.Sample(LightCardOverSampler, InUV)
```

<a id="sym-797704"></a>

## GetUVLightCardUnderTextureColor

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 69 · function

```
float4 GetUVLightCardUnderTextureColor(float2 InUV)
```

AST · строки 69–84

```
71 Объявляет — float4 UVLightCardUnderColor = UVLightCardUnderTexture.Sample(UVLightCardUnderSampler, InUV);
73 Если (LightCardMode & UVLIGHTCARD_MERGE)
78   Объявляет — float4 UVLightCardOverColor= UVLightCardOverTexture.Sample(UVLightCardOverSampler, InUV);
80   Возвращает ComposeRenderPassTwoOverlays(UVLightCardUnderColor, UVLightCardOverColor)
83 Возвращает UVLightCardUnderColor
```

<a id="sym-797705"></a>

## GetUVLightCardOverTextureColor

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 86 · function

```
float4 GetUVLightCardOverTextureColor(float2 InUV)
```

AST · строки 86–101

```
88 Объявляет — float4 UVLightCardOverColor = UVLightCardOverTexture.Sample(UVLightCardOverSampler, InUV);
90 Если (LightCardMode & UVLIGHTCARD_MERGE)
95   Объявляет — float4 UVLightCardUnderColor = UVLightCardUnderTexture.Sample(UVLightCardUnderSampler, InUV);
97   Возвращает ComposeRenderPassTwoOverlays(UVLightCardUnderColor, UVLightCardOverColor)
100 Возвращает UVLightCardOverColor
```

<a id="sym-797706"></a>

## GetLightCardUnderColor

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 104 · function

```
float4 GetLightCardUnderColor(OutputVS IN,float2 OverlayUV)
```

AST · строки 104–120

```
107 Ветка препроцессора — #if MESH_WARP
108   Если ( (LightCardMode & (LIGHTCARD_UNDER | UVLIGHTCARD_UNDER)) == (LIGHTCARD_UNDER | UVLIGHTCARD_UNDER))
110     Возвращает ComposeRenderPassTwoOverlays(GetLightCardUnderTextureColor(OverlayUV), GetUVLightCardUnderTextureColor(IN.UV_Chromakey.xy))
113   Если (LightCardMode & UVLIGHTCARD_UNDER)
115     Возвращает GetUVLightCardUnderTextureColor(IN.UV_Chromakey.xy)
119 Возвращает GetLightCardUnderTextureColor(OverlayUV)
```

<a id="sym-797707"></a>

## GetLightCardOverColor

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 124 · function

```
float4 GetLightCardOverColor(OutputVS IN,float2 OverlayUV)
```

AST · строки 124–140

```
127 Ветка препроцессора — #if MESH_WARP
128   Если ( (LightCardMode & (LIGHTCARD_OVER | UVLIGHTCARD_OVER)) == (LIGHTCARD_OVER | UVLIGHTCARD_OVER))
130     Возвращает ComposeRenderPassTwoOverlays(GetLightCardOverTextureColor(OverlayUV), GetUVLightCardOverTextureColor(IN.UV_Chromakey.xy))
133   Если (LightCardMode & UVLIGHTCARD_OVER)
135     Возвращает GetUVLightCardOverTextureColor(IN.UV_Chromakey.xy)
139 Возвращает GetLightCardOverTextureColor(OverlayUV)
```

<a id="sym-797708"></a>

## ComposeLightCardUnderColor

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 142 · function

```
float3 ComposeLightCardUnderColor(float4 InColor,OutputVS IN,float2 OverlayUV)
```

AST · строки 142–155

```
144 Если ( LightCardMode & (LIGHTCARD_UNDER | UVLIGHTCARD_UNDER))
146   Объявляет — float4 LightCardUnderColor = GetLightCardUnderColor(IN, OverlayUV);
149   Записывает в LightCardUnderColor значение GetFinalLightcardColor(LightCardUnderColor)
151   Возвращает ComposeOverlayColor(InColor, LightCardUnderColor)
154 Возвращает InColor.xyz
```

<a id="sym-797709"></a>

## ComposeLightCardOverColor

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 157 · function

```
float3 ComposeLightCardOverColor(float4 InColor,OutputVS IN,float2 OverlayUV)
```

AST · строки 157–170

```
159 Если ( LightCardMode & (LIGHTCARD_OVER | UVLIGHTCARD_OVER))
161   Объявляет — float4 LightCardOverColor = GetLightCardOverColor(IN, OverlayUV);
164   Записывает в LightCardOverColor значение GetFinalLightcardColor(LightCardOverColor)
166   Возвращает ComposeOverlayColor(InColor, LightCardOverColor)
169 Возвращает InColor.xyz
```

<a id="sym-797710"></a>

## TileUV

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 173 · function

```
float2 TileUV(float2 InUV,float InScale)
```

Возвращает результат frac с аргументами InUV * InScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает frac(InUV * InScale)
```

<a id="sym-797711"></a>

## GetFeatherAlpha

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 178 · function

```
float GetFeatherAlpha(float2 EdgeOffset,float Feather)
```

AST · строки 178–195

```
180 Объявляет — float Alpha = 1;
183 Если (EdgeOffset.x < 1)
185   Обновляет Alpha операцией *= с smoothstep(0, Feather, EdgeOffset.x)
189 Если (EdgeOffset.y < 1)
191   Обновляет Alpha операцией *= с smoothstep(0, Feather, EdgeOffset.y)
194 Возвращает Alpha
```

<a id="sym-797712"></a>

## GetInnerCameraSoftEdgeAlpha

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 197 · function

```
float GetInnerCameraSoftEdgeAlpha(float2 CameraUV,float4 InInnerCameraSoftEdge)
```

AST · строки 197–231

```
199 Объявляет — float2 EdgeOffset = float2(1, 1);
202 Если (CameraUV.x < InInnerCameraSoftEdge.x)
204   Объявляет — float CameraTextureAlphaLeft = Pow2(saturate(abs(CameraUV.x) / InInnerCameraSoftEdge.x));
205   Записывает в EdgeOffset.x значение CameraTextureAlphaLeft
207 Иначе
208   Если (CameraUV.x > (1 - InInnerCameraSoftEdge.x))
210     Объявляет — float CameraTextureAlphaRight = Pow2(saturate(abs(1 - CameraUV.x) / InInnerCameraSoftEdge.x));
211     Записывает в EdgeOffset.x значение CameraTextureAlphaRight
215 Если (CameraUV.y < (InInnerCameraSoftEdge.y))
217   Объявляет — float CameraTextureAlphaTop = Pow2(saturate(abs(CameraUV.y) / InInnerCameraSoftEdge.y));
218   Записывает в EdgeOffset.y значение CameraTextureAlphaTop
220 Иначе
221   Если (CameraUV.y > (1 - InInnerCameraSoftEdge.y))
223     Объявляет — float CameraTextureAlphaBottom = Pow2(saturate(abs(1 - CameraUV.y) / InInnerCameraSoftEdge.y));
224     Записывает в EdgeOffset.y значение CameraTextureAlphaBottom
228 Объявляет — float Feather = InInnerCameraSoftEdge.z;
230 Возвращает GetFeatherAlpha(EdgeOffset, Feather)
```

<a id="sym-797713"></a>

## GetChromakeyMarkerColor

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 233 · function

```
float4 GetChromakeyMarkerColor(float2 InMarkersUV)
```

AST · строки 233–257

```
236 Объявляет — float TileScale = DefaultChromakeyTileMultiplier / ChromakeyMarkerDistance;
239 Объявляет — float2 InvertedChromakeyMarkerOffset = ChromakeyMarkerOffset;
240 Записывает в InvertedChromakeyMarkerOffset.y значение -ChromakeyMarkerOffset.y
242 Объявляет — float2 ChromakeyMarkerUV = TileUV(InMarkersUV - InvertedChromakeyMarkerOffset/TileScale, TileScale);
245 Объявляет — float2 HalfTile = float2(0.5, 0.5);
246 Обновляет ChromakeyMarkerUV операцией -= с HalfTile
247 Обновляет ChromakeyMarkerUV операцией *= с ChromakeyMarkerDistance / ChromakeyMarkerScale
248 Объявляет — float4 ChromakeyMarkerTextureColor = ChromakeyMarkerTexture.Sample(ChromakeyMarkerSampler, ChromakeyMarkerUV + HalfTile);
251 Если (any(abs(ChromakeyMarkerUV) > HalfTile))
253   Возвращает float4(ChromakeyMarkerColor.xyz, 0)
256 Возвращает float4(ChromakeyMarkerColor.xyz, ChromakeyMarkerTextureColor.w)
```

<a id="sym-797714"></a>

## GetInnerCameraColor

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 259 · function

```
float4 GetInnerCameraColor(float4 WarpedUV,OutputVS IN)
```

AST · строки 259–387

```
262 Объявляет — float4 CameraUVW = mul(WarpedUV, InnerCameraProjectionMatrix);
263 Объявляет — float2 CameraUV = CameraUVW.xy / CameraUVW.w;
265 Ветка препроцессора — #if CHROMAKEYFRAMECOLOR
266   Объявляет — float4 CameraColor = float4(0,0,0,0);
267   Ветка препроцессора — #else
269     Объявляет — float3 CameraBaseColor = InnerCameraTexture.Sample(InnerCameraSampler, CameraUV).rgb;
270     Объявляет — float4 CameraColor = float4(CameraBaseColor, 0);
274 Если (CameraUVW.w > 0)
277   Объявляет — float2 ToEdge = (CameraUV.xy * 2) - 1.0f;
278   Объявляет — float Weight = 1 - max(abs(ToEdge.x), abs(ToEdge.y));
281   Если (Weight >= 0)
284     Записывает в CameraColor.w значение GetInnerCameraSoftEdgeAlpha(CameraUV, InnerCameraSoftEdge)
287     Ветка препроцессора — #if ENABLE_INNER_CAMERA_OVERLAP && !INNER_CAMERA_OVERLAP
288       Если (OverlappedInnerCamerasNum > 0 && CameraColor.w < 1)
290         Цикл — for(uint OverlappedCameraIndex = 0; OverlappedCameraIndex < OverlappedInnerCamerasNum; OverlappedCameraIndex++)
292           Объявляет — float4x4 InnerCameraProjectionMatrix2 = OverlappedInnerCamerasProjectionMatrices[OverlappedCameraIndex];
295           Объявляет — float4 CameraUVW2 = mul(WarpedUV, InnerCameraProjectionMatrix2);
296           Если (CameraUVW2.w > 0)
298             Объявляет — float2 CameraUV2 = CameraUVW2.xy / CameraUVW2.w;
299             Объявляет — float2 ToEdge2 = (CameraUV2.xy * 2) - 1.0f;
300             Объявляет — float Weight2 = 1 - max(abs(ToEdge2.x), abs(ToEdge2.y));
301             Если (Weight2 >= 0)
303               Объявляет — float UnderCameraAlpha = GetInnerCameraSoftEdgeAlpha(CameraUV2, OverlappedInnerCameraSoftEdges[OverlappedCameraIndex]);
306               Если (UnderCameraAlpha > 0.1)
309                 Записывает в CameraColor.w значение 0
318     Ветка препроцессора — #if CHROMAKEYFRAMECOLOR || CHROMAKEY
320       Объявляет — float4 OverlayChromakeyColor = float4(ChromakeyColor.xyz,0);
322       Ветка препроцессора — #if CHROMAKEY
323         Объявляет — float4 ChromakeyCameraTextureColor = ChromakeyCameraTexture.Sample(ChromakeyCameraSampler, CameraUV);
326         Записывает в OverlayChromakeyColor.w значение ChromakeyCameraTextureColor.w
329       Ветка препроцессора — #if CHROMAKEY_MARKER
330         Объявляет — float4 ChromakeyMarkerTextureColor = GetChromakeyMarkerColor(IN.UV_Chromakey.xy);
333         Записывает в OverlayChromakeyColor.xyz значение lerp(OverlayChromakeyColor.xyz, ChromakeyMarkerTextureColor.xyz, ChromakeyMarkerTextureColor.w)
337       Ветка препроцессора — #if ENABLE_INNER_CAMERA_OVERLAP && INNER_CAMERA_OVERLAP
338         Если (CameraColor.w >= 0)
340           Записывает в OverlayChromakeyColor.w значение 0
343           Объявляет — float OverlayAlphaMult = 0;
345           Цикл — for(uint OverlappedCameraIndex = 0; OverlappedCameraIndex < OverlappedInnerCamerasNum; OverlappedCameraIndex++)
347             Объявляет — float4x4 InnerCameraProjectionMatrix2 = OverlappedInnerCamerasProjectionMatrices[OverlappedCameraIndex];
350             Объявляет — float4 CameraUVW2 = mul(WarpedUV, InnerCameraProjectionMatrix2);
351             Если (CameraUVW2.w > 0)
353               Объявляет — float2 CameraUV2 = CameraUVW2.xy / CameraUVW2.w;
354               Объявляет — float2 ToEdge2 = (CameraUV2.xy * 2) - 1.0f;
355               Объявляет — float Weight2 = 1 - max(abs(ToEdge2.x), abs(ToEdge2.y));
356               Если (Weight2 >= 0)
360                 Записывает в OverlayAlphaMult значение max(OverlayAlphaMult, GetInnerCameraSoftEdgeAlpha(CameraUV2, OverlappedInnerCameraSoftEdges[OverlappedCameraIndex]))
365           Записывает в CameraColor.w значение CameraColor.w * OverlayAlphaMult
369       Записывает в CameraColor.xyz значение lerp(CameraColor.xyz, OverlayChromakeyColor.xyz, 1-OverlayChromakeyColor.w)
374     Если (InnerCameraBorderThickness>0)
376       Если ((ToEdge.x < (InnerCameraBorderThickness / InnerCameraFrameAspectRatio - 1)) || (ToEdge.x > (1 - InnerCameraBorderThickness / InnerCameraFrameAspectRatio)) || (ToEdge.y < (InnerCameraBorderThickness - 1)) || (ToEdge.y > (1 - InnerCameraBorderThickness)))
379         Записывает в CameraColor.rgb значение InnerCameraBorderColor.xyz
380         Записывает в CameraColor.w значение 1.0f
386 Возвращает CameraColor
```

<a id="sym-797715"></a>

## IcvfxWarpPS

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIOverlayShaders.usf, строка 389 · function

```
OutputPS IcvfxWarpPS(OutputVS IN)
```

AST · строки 389–459

```
391 Объявляет — OutputPS OUT;
394 Ветка препроцессора — #if MESH_WARP
395   Объявляет — float4 WarpedUV = float4(IN.PFMPosition, 1.f);
396   Ветка препроцессора — #else
397     Объявляет — float4 WarpedUV = WarpMapTexture.Sample(WarpMapSampler, IN.UV.xy);
401 Объявляет — float4 ViewportUVW = mul(WarpedUV, ViewportTextureProjectionMatrix);
402 Объявляет — float2 ViewportUV = ViewportUVW.xy / ViewportUVW.w;
405 Объявляет — float4 OverlayUVW = mul(WarpedUV, OverlayProjectionMatrix);
406 Объявляет — float2 OverlayUV = OverlayUVW.xy / OverlayUVW.w;
409 Ветка препроцессора — #if VIEWPORT_INPUT
413   Ветка препроцессора — #if VIEWPORT_INPUT_ALPHA
414     Объявляет — float4 OutColor = float4(InputTexture.Sample(InputSampler, ViewportUV));
415     Ветка препроцессора — #else
416       Объявляет — float4 OutColor = float4(InputTexture.Sample(InputSampler, ViewportUV).rgb, SCENE_ALPHA_OPAQUE);
421   Записывает в OutColor.xyz значение ComposeLightCardUnderColor(OutColor, IN, OverlayUV)
423   Ветка препроцессора — #if INNER_CAMERA
424     Объявляет — float4 CameraColor = GetInnerCameraColor(WarpedUV, IN);
425     Записывает в OutColor.xyz значение lerp(OutColor.xyz, CameraColor.xyz, CameraColor.w)
430   Записывает в OutColor.xyz значение ComposeLightCardOverColor(OutColor,IN, OverlayUV)
432   Ветка препроцессора — #else
433     Объявляет — float4 OutColor;
436     Ветка препроцессора — #if INNER_CAMERA
437       Записывает в OutColor значение GetInnerCameraColor(WarpedUV, IN)
438       Ветка препроцессора — #else
439         Если ( LightCardMode & (LIGHTCARD_OVER | UVLIGHTCARD_OVER))
441           Записывает в OutColor значение GetLightCardOverColor(IN, OverlayUV)
444           Записывает в OutColor значение GetFinalLightcardColor(OutColor)
446         Иначе
448           Записывает в OutColor значение float4(0,0,0,0)
457 Записывает в OUT.Color значение ApplyBlending(OutColor.xyz, IN, OutColor.w)
458 Возвращает OUT
```

<a id="sym-797716"></a>

## WarpVS

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIShaders.usf, строка 4 · function

```
OutputVS WarpVS(InputVS IN)
```

AST · строки 4–20

```
6 Объявляет — OutputVS OUT;
8 Ветка препроцессора — #if MESH_WARP
9   Записывает в OUT.PFMPosition значение mul(float4(IN.Position.xyz, 1.f), MeshToStageProjectionMatrix).xyz
10   Записывает в OUT.UV_Chromakey значение float4(IN.UV_Chromakey, 0.f, 1.f)
11   Объявляет — float4 ScreenPosition = float4(IN.UV.xy, 0, 1);
12   Ветка препроцессора — #else
13     Объявляет — float4 ScreenPosition = IN.Position;
16 Вызывает DrawRectangle(ScreenPosition, IN.UV, OUT.Position, OUT.UV.xy)
17 Записывает в OUT.Position.zw значение float2(0.f, 1.f)
18 Записывает в OUT.UV значение float4(IN.UV, 0.f, 1.f)
19 Возвращает OUT
```

<a id="sym-797717"></a>

## Passthrough_PS

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIShaders.usf, строка 22 · function

```
OutputPS Passthrough_PS(OutputVS IN)
```

AST · строки 22–31

```
24 Объявляет — OutputPS OUT;
26 Объявляет — float4 ViewportUV = mul(IN.UV, ViewportTextureProjectionMatrix);
27 Объявляет — float4 ViewportColor = InputTexture.Sample(InputSampler, ViewportUV.xy);
29 Записывает в OUT.Color значение ViewportColor
30 Возвращает OUT
```

<a id="sym-797718"></a>

## WarpPS

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIShaders.usf, строка 33 · function

```
OutputPS WarpPS(OutputVS IN)
```

AST · строки 33–59

```
35 Объявляет — OutputPS OUT;
38 Ветка препроцессора — #if MESH_WARP
39   Объявляет — float4 WarpedUV = float4(IN.PFMPosition, 1.f);
40   Ветка препроцессора — #else
41     Объявляет — float4 WarpedUV = WarpMapTexture.Sample(WarpMapSampler, IN.UV.xy);
45 Объявляет — float4 ViewportUVW = mul(WarpedUV, ViewportTextureProjectionMatrix);
46 Объявляет — float2 ViewportUV = ViewportUVW.xy / ViewportUVW.w;
48 Ветка препроцессора — #if VIEWPORT_INPUT_ALPHA
49   Объявляет — float4 OutColor = float4(InputTexture.Sample(InputSampler, ViewportUV));
50   Ветка препроцессора — #else
51     Объявляет — float4 OutColor = float4(InputTexture.Sample(InputSampler, ViewportUV).rgb, SCENE_ALPHA_OPAQUE);
57 Записывает в OUT.Color значение ApplyBlending(OutColor.xyz, IN, OutColor.w)
58 Возвращает OUT
```

<a id="sym-797719"></a>

## Pow2

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIUtils.ush, строка 139 · function

```
float Pow2(float X)
```

AST · строки 139–142

```
141 Возвращает X * X
```

<a id="sym-797720"></a>

## MPCDI_sRGBToLinear

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIUtils.ush, строка 144 · function

```
float MPCDI_sRGBToLinear(float srgb)
```

AST · строки 144–150

```
146 Если (srgb <= 0.04045)
147   Возвращает srgb / 12.92
148 Иначе
149   Возвращает pow((srgb + 0.055) / 1.055, 2.4)
```

<a id="sym-797721"></a>

## MPCDI_LinarTosRGB

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIUtils.ush, строка 152 · function

```
float MPCDI_LinarTosRGB(float lin)
```

AST · строки 152–158

```
154 Если (lin <= 0.0031308)
155   Возвращает lin * 12.92
156 Иначе
157   Возвращает 1.055 * pow(lin, 1.0 / 2.4) - 0.055
```

<a id="sym-797722"></a>

## MPCDI_sRGBToLinear

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIUtils.ush, строка 160 · function

```
float3 MPCDI_sRGBToLinear(float3 srgb)
```

AST · строки 160–165

```
162 Возвращает float3(MPCDI_sRGBToLinear(srgb.r), MPCDI_sRGBToLinear(srgb.g), MPCDI_sRGBToLinear(srgb.b))
```

<a id="sym-797723"></a>

## MPCDI_LinearTosRGB

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIUtils.ush, строка 167 · function

```
float3 MPCDI_LinearTosRGB(float3 lin)
```

AST · строки 167–172

```
169 Возвращает float3(MPCDI_LinarTosRGB(lin.r), MPCDI_LinarTosRGB(lin.g), MPCDI_LinarTosRGB(lin.b))
```

<a id="sym-797724"></a>

## DrawRectangle

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIUtils.ush, строка 175 · function

```
void DrawRectangle(in float4 InPosition,in float2 InTexCoord,out float4 OutPosition,out float2 OutTexCoord)
```

AST · строки 175–181

```
177 Записывает в OutPosition значение InPosition
178 Записывает в OutPosition.xy значение -1.0f + 2.0f * (DrawRectanglePosScaleBias.zw + (InPosition.xy * DrawRectanglePosScaleBias.xy)) * DrawRectangleInvTargetSizeAndTextureSize.xy
179 Обновляет OutPosition.xy операцией *= с float2(1, -1)
180 Записывает в OutTexCoord.xy значение (DrawRectangleUVScaleBias.zw + (InTexCoord.xy * DrawRectangleUVScaleBias.xy)) * DrawRectangleInvTargetSizeAndTextureSize.zw
```

<a id="sym-797725"></a>

## ApplyBlending

Plugins/Runtime/nDisplay/Shaders/Private/MPCDIUtils.ush, строка 184 · function

```
float4 ApplyBlending(float3 InColor_sRGB,OutputVS IN,float ColorAlphaValue)
```

AST · строки 184–247

```
200 Ветка препроцессора — #if ALPHAMAP_BLENDING || BETAMAP_BLENDING
201   Объявляет — float3 LinearColor = MPCDI_sRGBToLinear(InColor_sRGB);
210   Ветка препроцессора — #if ALPHAMAP_BLENDING
211     Если (AlphaMapComponentDepth < 3)
214       Объявляет — float LinearAlphaMap = pow(AlphaMapTexture.Sample(AlphaMapSampler, IN.UV.xy).r, AlphaMapGammaEmbedded);
215       Записывает в LinearColor значение LinearColor * LinearAlphaMap
217     Иначе
220       Объявляет — float3 LinearAlphaMap = pow(AlphaMapTexture.Sample(AlphaMapSampler, IN.UV.xy).rgb, AlphaMapGammaEmbedded);
221       Записывает в LinearColor значение LinearColor * LinearAlphaMap
225   Ветка препроцессора — #if BETAMAP_BLENDING
226     Если (BetaMapComponentDepth < 3)
229       Объявляет — float LinearBetaMap = pow(BetaMapTexture.Sample(BetaMapSampler, IN.UV.xy).r, AlphaMapGammaEmbedded);
230       Записывает в LinearColor значение LinearColor * ( 1 - LinearBetaMap) + LinearBetaMap
232     Иначе
235       Объявляет — float3 LinearBetaMap = pow(BetaMapTexture.Sample(BetaMapSampler, IN.UV.xy).rgb, AlphaMapGammaEmbedded);
236       Записывает в LinearColor значение LinearColor * ( 1 - LinearBetaMap) + LinearBetaMap
240   Возвращает float4(MPCDI_LinearTosRGB(LinearColor), ColorAlphaValue)
242   Ветка препроцессора — #else // #if ALPHAMAP_BLENDING || BETAMAP_BLENDING
244     Возвращает float4(InColor_sRGB, ColorAlphaValue)
```

<a id="sym-797726"></a>

## CalcMaterialParameters

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionHitProxy.usf, строка 13 · prototype

```
CalcMaterialParameters(MaterialParameters,PixelMaterialInputs,SvPosition,bIsFrontFace)
```

Вхождение вызова · строки 13–13

```
13 В теле другой функции вызывается CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, SvPosition, bIsFrontFace). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-797727"></a>

## GetMaterialCoverageAndClipping

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionHitProxy.usf, строка 15 · prototype

```
GetMaterialCoverageAndClipping(MaterialParameters,PixelMaterialInputs)
```

Вхождение вызова · строки 15–15

```
15 В теле другой функции вызывается GetMaterialCoverageAndClipping(MaterialParameters, PixelMaterialInputs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-797728"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionNormalSmoothing.usf, строка 6 · prototype

```
SCREEN_PASS_TEXTURE_VIEWPORT(Input)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-797729"></a>

## DECLARE_SCALAR_ARRAY

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionNormalSmoothing.usf, строка 25 · prototype

```
DECLARE_SCALAR_ARRAY(float,SpatialKernel,FILTER_KERNEL_SIZE)
```

[Одноимённые определения макроса](macros.md#macro-360)

<a id="sym-797730"></a>

## DECLARE_SCALAR_ARRAY

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionNormalSmoothing.usf, строка 26 · prototype

```
DECLARE_SCALAR_ARRAY(float,InteriorSpatialKernel,FILTER_KERNEL_SIZE)
```

[Одноимённые определения макроса](macros.md#macro-360)

<a id="sym-797731"></a>

## ClipToAzimuthalBounds

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionNormalSmoothing.usf, строка 36 · function

```
bool ClipToAzimuthalBounds(uint2 PixelPos)
```

AST · строки 36–42

```
38 Объявляет — const float2 UV = (PixelPos - float2(0.5, 0.5)) * View.ViewSizeAndInvSize.zw;
39 Объявляет — const float Radius = length(UV - float2(0.5, 0.5));
41 Возвращает Radius >= 0.5
```

<a id="sym-797732"></a>

## AdjustPixelPos

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionNormalSmoothing.usf, строка 45 · function

```
uint2 AdjustPixelPos(uint2 PixelPos,int2 PixelOffset)
```

AST · строки 45–54

```
47 Объявляет — uint2 OffsetPos = PixelPos + PixelOffset;
51 Объявляет — uint2 SamplePos = select(ClipToAzimuthalBounds(OffsetPos), PixelPos, OffsetPos);
53 Возвращает uint2(clamp(SamplePos.x, 0.0, Input_Extent.x - 1), clamp(SamplePos.y, 0.0, Input_Extent.y - 1))
```

<a id="sym-797733"></a>

## NormalToColorSpace

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionNormalSmoothing.usf, строка 57 · function

```
float3 NormalToColorSpace(float3 Normal)
```

AST · строки 57–60

```
59 Возвращает Normal * 0.5 + 0.5
```

<a id="sym-797734"></a>

## NormalFromColorSpace

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionNormalSmoothing.usf, строка 63 · function

```
float3 NormalFromColorSpace(float3 Color)
```

AST · строки 63–66

```
65 Возвращает 2.0 * Color - 1.0
```

<a id="sym-797735"></a>

## TransformToRadialBasis

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionNormalSmoothing.usf, строка 70 · function

```
float3 TransformToRadialBasis(float3 Vector,float3 RadialVector)
```

AST · строки 70–79

```
72 Объявляет — const float KINDA_SMALL_NUMBER = 0.0001;
73 Объявляет — float3 Up = abs(RadialVector.z) < (1.0 - KINDA_SMALL_NUMBER) ? float3(0, 0, 1) : float3(1, 0, 0);
75 Объявляет — float3 AzimuthalVector = normalize(cross(Up, RadialVector));
76 Объявляет — float3 InclinationVector = cross(RadialVector, AzimuthalVector);
78 Возвращает float3(dot(Vector, RadialVector), dot(Vector, AzimuthalVector), dot(Vector, InclinationVector))
```

<a id="sym-797736"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionSelectionOutline.usf, строка 17 · prototype

```
Color SCREEN_PASS_TEXTURE_VIEWPORT(Depth)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-797737"></a>

## ReconstructDeviceZ

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionSelectionOutline.usf, строка 35 · function

```
float ReconstructDeviceZ(float3 DeviceZPlane,float2 PixelOffset)
```

AST · строки 35–38

```
37 Возвращает dot(DeviceZPlane, float3(PixelOffset.xy, 1))
```

<a id="sym-797738"></a>

## GetPixelInfo

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionSelectionOutline.usf, строка 41 · function

```
FPixelInfo GetPixelInfo(int2 PixelPos,int OffsetX,int OffsetY,float3 DeviceZPlane,float2 DeviceZMinMax)
```

AST с фрагментами · строки 41–80

```
43 Объявляет — FPixelInfo Ret;
45 Обновляет PixelPos операцией += с int2(OffsetX, OffsetY)
48 Объявляет — float2 ReconstructionOffset = 0.5f - View.TemporalAAParams.zw;
50 Объявляет — float DeviceZ = EditorPrimitivesDepth.Load(int3(PixelPos, 0)).r;
51 Объявляет — int Stencil = EditorPrimitivesStencil.Load(int3(PixelPos, 0))
51 Операция — STENCIL_COMPONENT_SWIZZLE
53 Объявляет — float SceneDeviceZ = ReconstructDeviceZ(DeviceZPlane, ReconstructionOffset);
57 Записывает в SceneDeviceZ значение max(SceneDeviceZ, DeviceZMinMax.x)
58 Записывает в SceneDeviceZ значение min(SceneDeviceZ, DeviceZMinMax.y)
61 Записывает в Ret.bObjectMask значение DeviceZ != 0.0f
64 Записывает в Ret.ObjectId значение Stencil
66 Ветка препроцессора — #if (COMPILER_GLSL == 1 && FEATURE_LEVEL < FEATURE_LEVEL_SM4) || (COMPILER_METAL && FEATURE_LEVEL < FEATURE_LEVEL_SM4)
68   Записывает в Ret.ObjectId значение Ret.bObjectMask ? 2 : 0
72 Объявляет — const float DeviceDepthFade = 0.00005f;
75 Записывает в Ret.fVisible значение saturate(2.0f - (SceneDeviceZ - DeviceZ) / DeviceDepthFade)
77 Записывает в Ret.bVisible значение Ret.fVisible >= 0.5f
79 Возвращает Ret
```

<a id="sym-797739"></a>

## MinMax

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionSelectionOutline.usf, строка 83 · function

```
void MinMax(inout int2 Var,int Value)
```

AST · строки 83–87

```
85 Записывает в Var.x значение min(Var.x, Value)
86 Записывает в Var.y значение max(Var.y, Value)
```

<a id="sym-797740"></a>

## GetOutline

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionSelectionOutline.usf, строка 89 · function

```
float4 GetOutline(int2 PixelPos,FPixelInfo CenterPixelInfo,float3 DeviceZPlane,float2 DeviceZMinMax)
```

AST с фрагментами · строки 89–165

```
91 Объявляет — float4 Color = 0;
94 Объявляет — FPixelInfo PixelInfo[5];
95 Записывает в PixelInfo[0] значение CenterPixelInfo
98 Записывает в PixelInfo[1] значение GetPixelInfo(PixelPos, 1, 1, DeviceZPlane, DeviceZMinMax)
99 Записывает в PixelInfo[2] значение GetPixelInfo(PixelPos, -1, -1, DeviceZPlane, DeviceZMinMax)
100 Записывает в PixelInfo[3] значение GetPixelInfo(PixelPos, 1, -1, DeviceZPlane, DeviceZMinMax)
101 Записывает в PixelInfo[4] значение GetPixelInfo(PixelPos, -1, 1, DeviceZPlane, DeviceZMinMax)
104 Объявляет — int2 BorderMinMax = int2(255,0);
106 Вызывает MinMax(BorderMinMax, PixelInfo[1].ObjectId)
107 Вызывает MinMax(BorderMinMax, PixelInfo[2].ObjectId)
108 Вызывает MinMax(BorderMinMax, PixelInfo[3].ObjectId)
109 Вызывает MinMax(BorderMinMax, PixelInfo[4].ObjectId)
112 Объявляет — int2 VisibleBorderMinMax = int2(255,0);
114 Объявляет — FLATTEN if (PixelInfo[1].bVisible)
114 Вызывает MinMax(VisibleBorderMinMax, PixelInfo[1].ObjectId)
115 Объявляет — FLATTEN if (PixelInfo[2].bVisible)
115 Вызывает MinMax(VisibleBorderMinMax, PixelInfo[2].ObjectId)
116 Объявляет — FLATTEN if (PixelInfo[3].bVisible)
116 Вызывает MinMax(VisibleBorderMinMax, PixelInfo[3].ObjectId)
117 Объявляет — FLATTEN if (PixelInfo[4].bVisible)
117 Вызывает MinMax(VisibleBorderMinMax, PixelInfo[4].ObjectId)
121 Объявляет — bool bVisibleBorder = VisibleBorderMinMax.y != 0;
122 Объявляет — bool bBorder = BorderMinMax.x != BorderMinMax.y;
123 Объявляет — bool bInnerBorder = BorderMinMax.y == 4;
126 Объявляет — float PatternMask = ((PixelPos.x/2 + PixelPos.y/2) % 2) * 0.6f;
129 Объявляет — float LowContrastPatternMask = lerp(0.2, 1.0f, PatternMask);
131 Объявляет — float3 SelectionColor = OutlineColor.rgb;
132 Вложенное определение — FLATTEN if (bBorder)
```

<a id="sym-797741"></a>

## AzimuthalVS

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionShaders.usf, строка 18 · function

```
void AzimuthalVS(FVertexFactoryInput Input,out FMeshProjectionVSToPS Output)
```

AST · строки 18–49

```
20 Записывает в ResolvedView значение ResolveView()
22 Объявляет — const FVertexFactoryIntermediates VFIntermediates = GetVertexFactoryIntermediates(Input);
23 Записывает в Output.SavedWorldPosition значение VertexFactoryGetWorldPosition(Input, VFIntermediates)
24 Объявляет — const float3x3 TangentToLocal = VertexFactoryGetTangentToLocal(Input, VFIntermediates);
26 Объявляет — const FMaterialVertexParameters VertexParameters = GetMaterialVertexParameters(Input, VFIntermediates, Output.SavedWorldPosition.xyz, TangentToLocal);
27 Обновляет Output.SavedWorldPosition.xyz операцией += с GetMaterialWorldPositionOffset(VertexParameters)
29 Записывает в Output.FactoryInterpolants значение VertexFactoryGetInterpolantsVSToPS(Input, VFIntermediates, VertexParameters)
32 Объявляет — const float4 ViewPosition = mul(Output.SavedWorldPosition, ResolvedView.TranslatedWorldToView);
33 Объявляет — const float Rho = length(ViewPosition.xyz);
34 Объявляет — const float3 UnitPosition = ViewPosition.xyz / Rho;
38 Объявляет — const float Azimuth = acos(UnitPosition.z);
39 Объявляет — const float Theta = atan2(UnitPosition.y, UnitPosition.x);
41 Объявляет — const float2 PolarCoords = float2(Azimuth, Theta);
42 Объявляет — const float3 PlanePosition = float3(PolarCoords.x * cos(PolarCoords.y), PolarCoords.x * sin(PolarCoords.y), 1);
45 Объявляет — const float4 ProjectedPosition = float4(PlanePosition * Rho / length(PlanePosition), 1);
47 Записывает в Output.Azimuth значение Azimuth
48 Записывает в Output.Position значение mul(ProjectedPosition, ResolvedView.ViewToClip)
```

<a id="sym-797742"></a>

## PerspectiveVS

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionShaders.usf, строка 51 · function

```
void PerspectiveVS(FVertexFactoryInput Input,out FMeshProjectionVSToPS Output)
```

AST · строки 51–66

```
53 Записывает в ResolvedView значение ResolveView()
55 Объявляет — const FVertexFactoryIntermediates VFIntermediates = GetVertexFactoryIntermediates(Input);
56 Записывает в Output.SavedWorldPosition значение VertexFactoryGetWorldPosition(Input, VFIntermediates)
57 Объявляет — const float3x3 TangentToLocal = VertexFactoryGetTangentToLocal(Input, VFIntermediates);
59 Объявляет — const FMaterialVertexParameters VertexParameters = GetMaterialVertexParameters(Input, VFIntermediates, Output.SavedWorldPosition.xyz, TangentToLocal);
60 Обновляет Output.SavedWorldPosition.xyz операцией += с GetMaterialWorldPositionOffset(VertexParameters)
62 Записывает в Output.FactoryInterpolants значение VertexFactoryGetInterpolantsVSToPS(Input, VFIntermediates, VertexParameters)
64 Записывает в Output.Azimuth значение 0
65 Записывает в Output.Position значение mul(Output.SavedWorldPosition, ResolvedView.TranslatedWorldToClip)
```

<a id="sym-797743"></a>

## UVProjectionVS

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionShaders.usf, строка 73 · function

```
void UVProjectionVS(FVertexFactoryInput Input,out FMeshProjectionVSToPS Output)
```

AST · строки 73–102

```
75 Записывает в ResolvedView значение ResolveView()
77 Объявляет — const FVertexFactoryIntermediates VFIntermediates = GetVertexFactoryIntermediates(Input);
78 Записывает в Output.SavedWorldPosition значение VertexFactoryGetWorldPosition(Input, VFIntermediates)
79 Объявляет — const float3x3 TangentToLocal = VertexFactoryGetTangentToLocal(Input, VFIntermediates);
81 Объявляет — const FMaterialVertexParameters VertexParameters = GetMaterialVertexParameters(Input, VFIntermediates, Output.SavedWorldPosition.xyz, TangentToLocal);
82 Обновляет Output.SavedWorldPosition.xyz операцией += с GetMaterialWorldPositionOffset(VertexParameters)
84 Записывает в Output.FactoryInterpolants значение VertexFactoryGetInterpolantsVSToPS(Input, VFIntermediates, VertexParameters)
86 Объявляет — float2 UV = float2(0, 0);
88 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
89   Объявляет — int UVIndex = min(ProjectionParameters_UVProjectionIndex, NUM_TEX_COORD_INTERPOLATORS - 1);
91   Записывает в UV значение GetUV(Output.FactoryInterpolants, UVIndex)
93   Объявляет — const float3 PlanePosition = ProjectionParameters_UVProjectionPlaneOffset + float3(ProjectionParameters_UVProjectionPlaneSize * (UV.x - 0.5), ProjectionParameters_UVProjectionPlaneSize * (0.5 - UV.y), ProjectionParameters_UVProjectionPlaneDistance);
96   Записывает в Output.Azimuth значение UVIndex
97   Записывает в Output.Position значение mul(float4(PlanePosition, 1.0), ResolvedView.ViewToClip)
98   Ветка препроцессора — #else
99     Записывает в Output.Azimuth значение 0
100     Записывает в Output.Position значение mul(Output.SavedWorldPosition, ResolvedView.TranslatedWorldToClip)
```

<a id="sym-797744"></a>

## GetProjectionDivergence

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionShaders.usf, строка 105 · function

```
float GetProjectionDivergence(FMeshProjectionVSToPS Input)
```

AST · строки 105–117

```
111 Объявляет — float4 ScreenPos = SvPositionToResolvedScreenPosition(Input.Position);
112 Объявляет — float3 ViewPos = mul(ScreenPos, ResolvedView.ClipToView).xyz;
113 Объявляет — float3 UnitPos = normalize(ViewPos);
114 Объявляет — float ActualAzimuth = length(UnitPos.xy) / UnitPos.z;
116 Возвращает abs(ActualAzimuth - Input.Azimuth)
```

<a id="sym-797745"></a>

## ClipDivergentPixel

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionShaders.usf, строка 120 · function

```
void ClipDivergentPixel(FMeshProjectionVSToPS Input,float DivergenceThreshold)
```

AST · строки 120–124

```
122 Объявляет — float Divergence = GetProjectionDivergence(Input);
123 Вызывает clip(DivergenceThreshold - Divergence)
```

<a id="sym-797746"></a>

## GetMaterialCoverageAndClipping

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionShaders.usf, строка 132 · prototype

```
GetMaterialCoverageAndClipping(MaterialParameters,PixelMaterialInputs)
```

Вхождение вызова · строки 132–132

```
132 В теле другой функции вызывается GetMaterialCoverageAndClipping(MaterialParameters, PixelMaterialInputs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-797747"></a>

## ClipDivergentPixel

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionShaders.usf, строка 150 · prototype

```
ClipDivergentPixel(Input,ClipThreshold)
```

Вхождение вызова · строки 150–150

```
150 В теле другой функции вызывается ClipDivergentPixel(Input, ClipThreshold). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-797748"></a>

## GetMaterialCoverageAndClipping

Plugins/Runtime/nDisplay/Shaders/Private/MeshProjectionShaders.usf, строка 156 · prototype

```
GetMaterialCoverageAndClipping(MaterialParameters,PixelMaterialInputs)
```

Вхождение вызова · строки 156–156

```
156 В теле другой функции вызывается GetMaterialCoverageAndClipping(MaterialParameters, PixelMaterialInputs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-797749"></a>

## OutputRemap_VS

Plugins/Runtime/nDisplay/Shaders/Private/OutputRemapShaders.usf, строка 27 · function

```
OutputVS OutputRemap_VS(InputVS IN)
```

AST · строки 27–37

```
29 Объявляет — float2 Pos = IN.Position.xy;
31 Записывает в Pos.xy значение Pos.xy * 2 - 1.0f
33 Объявляет — OutputVS Out;
34 Записывает в Out.Position значение float4(Pos, 0, 1)
35 Записывает в Out.UV значение float4(IN.UV, 0.f, 1.f)
36 Возвращает Out
```

<a id="sym-797750"></a>

## OutputRemap_PS

Plugins/Runtime/nDisplay/Shaders/Private/OutputRemapShaders.usf, строка 40 · function

```
OutputPS OutputRemap_PS(OutputVS IN)
```

AST · строки 40–47

```
42 Объявляет — OutputPS Out;
44 Записывает в Out.Color значение PostprocessInput0.Sample(PostprocessInput0Sampler, IN.UV.xy)
46 Возвращает Out
```

<a id="sym-797751"></a>

## DirectProjectionVS

Plugins/Runtime/nDisplay/Shaders/Private/PicpPostProcessShaders.usf, строка 21 · function

```
OutputVS DirectProjectionVS(InputVS IN)
```

AST · строки 21–32

```
23 Объявляет — float2 Pos = IN.Position.xy;
25 Записывает в Pos.xy значение Pos.xy*2 - 1.0f
26 Обновляет Pos.xy операцией *= с float2(1, -1)
28 Объявляет — OutputVS Out;
29 Записывает в Out.Position значение float4(Pos, 0, 1)
30 Записывает в Out.UV значение float4(IN.UV, 0.f, 1.f)
31 Возвращает Out
```

<a id="sym-797752"></a>

## DirectComposePS

Plugins/Runtime/nDisplay/Shaders/Private/PicpPostProcessShaders.usf, строка 41 · function

```
OutputPS DirectComposePS(OutputVS IN)
```

AST · строки 41–49

```
43 Объявляет — float4 Color = SrcTexture.Sample(BilinearClampTextureSampler, IN.UV.xy);
44 Записывает в Color.w значение 1.0 - Color.w
46 Объявляет — OutputPS Out;
47 Записывает в Out.Color значение Color
48 Возвращает Out
```

<a id="sym-797753"></a>

## GaussianWeight1d

Plugins/Runtime/nDisplay/Shaders/Private/PicpPostProcessShaders.usf, строка 51 · function

```
float GaussianWeight1d(float u,float KernelRadius)
```

AST · строки 51–55

```
53 Объявляет — float TwoKernelRadiusSq = 2 * KernelRadius * KernelRadius;
54 Возвращает exp(-u * u / TwoKernelRadiusSq) / sqrt(3.14 * TwoKernelRadiusSq)
```

<a id="sym-797754"></a>

## BlurPostProcessPS

Plugins/Runtime/nDisplay/Shaders/Private/PicpPostProcessShaders.usf, строка 58 · function

```
OutputPS BlurPostProcessPS(OutputVS IN)
```

AST · строки 58–99

```
60 Объявляет — float2 UV = IN.UV.xy;
61 Объявляет — float4 OutColor;
63 Ветка препроцессора — #if BLUR_DILATE
64   Записывает в OutColor значение SrcTexture.Sample(BilinearClampTextureSampler, UV)
66   Цикл — for (float SampleIndex = -KernelRadius; SampleIndex <= KernelRadius; ++SampleIndex)
68     Объявляет — float2 SampleUV = UV + SampleIndex * SampleOffset;
69     Объявляет — float4 SampleColor = SrcTexture.Sample(BilinearClampTextureSampler, SampleUV);
71     Если (SampleColor.w < OutColor.w)
73       Записывает в OutColor значение SampleColor
78   Ветка препроцессора — #else
79     Записывает в OutColor значение float4(0.0f, 0.0f, 0.0f, 0.0f)
80     Объявляет — float WeightSum = 0.0f;
82     Цикл — for (float SampleIndex = -KernelRadius; SampleIndex <= KernelRadius; ++SampleIndex)
84       Объявляет — float2 SampleUV = UV + SampleIndex * SampleOffset;
85       Объявляет — float SampleWeight = GaussianWeight1d(SampleIndex, KernelRadius);
87       Обновляет OutColor операцией += с SrcTexture.Sample(BilinearClampTextureSampler, SampleUV) * SampleWeight
88       Обновляет WeightSum операцией += с SampleWeight
91     Обновляет OutColor операцией /= с max(WeightSum, 0.01f)
94 Объявляет — OutputPS Out;
96 Записывает в Out.Color значение OutColor
98 Возвращает Out
```

<a id="sym-797755"></a>

## GetSideFeatherLinear

Plugins/Runtime/nDisplay/Shaders/Private/ResourceUtils.usf, строка 69 · function

```
float GetSideFeatherLinear(float2 UV)
```

AST · строки 69–92

```
71 Объявляет — float2 InvUV = 1.0 - UV;
72 Объявляет — float4 uvMargins = float4(UV.x, InvUV.x, UV.y, InvUV.y);
73 Объявляет — float4 FeatherRange = InnerFeatherMargins - OuterFeatherMargins;
76 Объявляет — float4 SafeFeatherRange = max(FeatherRange, 1e-5);
79 Объявляет — float4 NormalizedFeather = saturate((uvMargins - OuterFeatherMargins) / SafeFeatherRange);
82 Объявляет — const float NearZeroThreshold = 1e-5f;
85 Объявляет — float4 RangeValidMask = step(NearZeroThreshold, FeatherRange);
88 Записывает в NormalizedFeather значение lerp(1.0, NormalizedFeather, RangeValidMask)
91 Возвращает NormalizedFeather.x * NormalizedFeather.y * NormalizedFeather.z * NormalizedFeather.w
```

<a id="sym-797756"></a>

## GetSideFeatherSmooth

Plugins/Runtime/nDisplay/Shaders/Private/ResourceUtils.usf, строка 105 · function

```
float GetSideFeatherSmooth(float2 UV)
```

AST · строки 105–118

```
108 Объявляет — float2 InvUV = 1.0 - UV;
111 Объявляет — float4 uvMargins = float4(UV.x, InvUV.x, UV.y, InvUV.y);
114 Объявляет — float4 Feather = smoothstep(OuterFeatherMargins, InnerFeatherMargins, uvMargins);
117 Возвращает Feather.x * Feather.y * Feather.z * Feather.w
```

<a id="sym-797757"></a>

## DisplayClusterEncodeColorAndAlpha

Plugins/Runtime/nDisplay/Shaders/Private/ResourceUtils.usf, строка 121 · function

```
float4 DisplayClusterEncodeColorAndAlpha(FScreenVertexOutput Input,float4 InColorArg)
```

AST с фрагментами · строки 121–230

```
125 Объявляет — float4 OutColor = InColorArg;
127 Ветка препроцессора — #if COLOR_PREMULTIPLY
129   Объявляет — BRANCH if(ColorPremultiply.x == EColorPremultiply_Alpha) // Unpremultiply
132   Записывает в OutColor значение Unpremultiply(OutColor)
134   Объявляет — else if(ColorPremultiply.x == EColorPremultiply_InvertedAlpha) // Unpremultiply inverted alpha
136   Записывает в OutColor значение InvertedUnpremultiply(OutColor)
140 Ветка препроцессора — #if OVERRIDE_ALPHA
142   Объявляет — BRANCH if(Encodings.z == EOverrideAlpha_Invert)
145   Записывает в OutColor.a значение 1.0f - OutColor.a
147   Объявляет — else if(Encodings.z == EOverrideAlpha_One)
149   Записывает в OutColor.a значение 1.0f
151   Объявляет — else if(Encodings.z == EOverrideAlpha_Zero)
153   Записывает в OutColor.a значение 0.0f
157   Объявляет — BRANCH if(ColorPremultiply.z == ESideFeather_Linear)
160   Объявляет — float Feather = GetSideFeatherLinear(Input.UV.xy);
163   Обновляет OutColor операцией *= с Feather
165   Объявляет — else if(ColorPremultiply.z == ESideFeather_Smooth)
167   Объявляет — float Feather = GetSideFeatherSmooth(Input.UV.xy);
170   Обновляет OutColor операцией *= с Feather
174 Ветка препроцессора — #if ENCODE_INPUT || ENCODE_OUTPUT
176   Ветка препроцессора — #if ENCODE_INPUT
178     Объявляет — BRANCH if(Encodings.x == ESourceEncoding_Gamma) // Gamma -> Linear
181     Записывает в OutColor.rgb значение DisplayGammaCorrection(OutColor.rgb, DisplayGamma.x)
183     Объявляет — else if(Encodings.x == ESourceEncoding_sRGB) // sRGB -> Linear
185     Записывает в OutColor.rgb значение sRGBToLinear(OutColor.rgb)
187     Объявляет — else if(Encodings.x == ESourceEncoding_MediaPQ) // MediaPQ -> Linear
190     Записывает в OutColor.rgb значение ST2084ToLinear(OutColor.rgb)
195   Ветка препроцессора — #if ENCODE_OUTPUT
197     Объявляет — BRANCH if(Encodings.y == ESourceEncoding_Gamma) // Linear -> Gamma
200     Записывает в OutColor.rgb значение DisplayGammaCorrection(OutColor.rgb, DisplayGamma.y)
202     Объявляет — else if(Encodings.y == ESourceEncoding_sRGB) // Linear -> sRGB
204     Записывает в OutColor.rgb значение LinearToSrgb(OutColor.rgb)
206     Объявляет — else if(Encodings.y == ESourceEncoding_MediaPQ) // Linear -> MediaPQ
209     Объявляет — float3 ColorPQ = LinearToST2084(OutColor.rgb);
210     Записывает в OutColor.rgb значение saturate(ColorPQ)
216 Ветка препроцессора — #if COLOR_PREMULTIPLY
218   Объявляет — BRANCH if(ColorPremultiply.y == EColorPremultiply_Alpha) // Premultiply
221   Записывает в OutColor значение Premultiply(OutColor)
223   Объявляет — else if(ColorPremultiply.y == EColorPremultiply_InvertedAlpha) // Premultiply inverted alpha
225   Записывает в OutColor значение InvertedPremultiply(OutColor)
229 Возвращает OutColor
```

<a id="sym-797758"></a>

## GetMaterialProperties

Plugins/Runtime/nDisplay/Shaders/Private/SubstrateUtils.ush, строка 6 · function

```
float4 GetMaterialProperties(in FPixelMaterialInputs PixelMaterialInputs,in FMaterialPixelParameters MaterialParameters)
```

AST с фрагментами · строки 6–47

```
8 Объявляет — float3 OutEmissive = 0;
9 Объявляет — float OutOpacity = 0;
10 Ветка препроцессора — #if TEMPLATE_USES_SUBSTRATE
12   Объявляет — FSubstrateData SubstrateData = PixelMaterialInputs.GetFrontSubstrateData();
13   Объявляет — FSubstratePixelHeader SubstratePixelHeader = MaterialParameters.GetFrontSubstrateHeader();
14   Записывает в SubstratePixelHeader.IrradianceAO.MaterialAO значение GetMaterialAmbientOcclusion(PixelMaterialInputs)
16   Объявляет — float TotalCoverage = 1.f;
17   Если (SubstratePixelHeader.SubstrateTree.BSDFCount > 0)
19     Объявляет — const float3 V = MaterialParameters.CameraVector;
20     Объявляет — const FSubstrateIntegrationSettings Settings = InitSubstrateIntegrationSettings(false /*bForceFullyRough*/, true /*bRoughDiffuseEnabled*/, 0 /*PeelLayersAboveDepth*/, false/*bRoughnessTracking*/);
21     Объявляет — float3 TotalTransmittancePreCoverage = 0;
22     Вызывает SubstratePixelHeader.SubstrateUpdateTree(SubstrateData, V, Settings, TotalCoverage, TotalTransmittancePreCoverage)
23     Записывает в OutOpacity значение TotalCoverage
27     Вызывает clip(TotalCoverage <= 0.0f ? -1.0f : 1.0f)
30     Объявляет — float TopLayerTotalWeight = 0.0f;
31     Вложенное определение — Substrate_for_unroll(int BSDFIdx = 0, BSDFIdx < SubstratePixelHeader.SubstrateTree.BSDFCount, ++BSDFIdx)
41   Ветка препроцессора — #else
42     Записывает в OutEmissive значение GetMaterialEmissive(PixelMaterialInputs)
43     Записывает в OutOpacity значение GetMaterialOpacity(PixelMaterialInputs)
46 Возвращает float4(OutEmissive, OutOpacity)
```

<a id="sym-797759"></a>

## MainVS

Plugins/Runtime/nDisplay/Shaders/Private/UVLightCardShaders.usf, строка 23 · function

```
void MainVS(FVertexFactoryInput Input,out FUVLightCardVSToPS Output)
```

AST · строки 23–37

```
25 Записывает в ResolvedView значение ResolveView()
27 Объявляет — const FVertexFactoryIntermediates VFIntermediates = GetVertexFactoryIntermediates(Input);
28 Записывает в Output.SavedWorldPosition значение VertexFactoryGetWorldPosition(Input, VFIntermediates)
29 Объявляет — const float3x3 TangentToLocal = VertexFactoryGetTangentToLocal(Input, VFIntermediates);
31 Объявляет — const FMaterialVertexParameters VertexParameters = GetMaterialVertexParameters(Input, VFIntermediates, Output.SavedWorldPosition.xyz, TangentToLocal);
32 Обновляет Output.SavedWorldPosition.xyz операцией += с GetMaterialWorldPositionOffset(VertexParameters)
34 Записывает в Output.FactoryInterpolants значение VertexFactoryGetInterpolantsVSToPS(Input, VFIntermediates, VertexParameters)
36 Записывает в Output.Position значение mul(Output.SavedWorldPosition, ResolvedView.TranslatedWorldToClip)
```

<a id="sym-797760"></a>

## GetMaterialCoverageAndClipping

Plugins/Runtime/nDisplay/Shaders/Private/UVLightCardShaders.usf, строка 45 · prototype

```
GetMaterialCoverageAndClipping(MaterialParameters,PixelMaterialInputs)
```

Вхождение вызова · строки 45–45

```
45 В теле другой функции вызывается GetMaterialCoverageAndClipping(MaterialParameters, PixelMaterialInputs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-797761"></a>

## IPDisplayCluster::~IPDisplayCluster

Plugins/Runtime/nDisplay/Source/DisplayCluster/Internal/IPDisplayCluster.h, строка 23 · prototype

```
IPDisplayCluster::~IPDisplayCluster()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-797762"></a>

## IPDisplayCluster::GetPrivateRenderMgr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Internal/IPDisplayCluster.h, строка 28 · prototype

```
IPDisplayClusterRenderManager * IPDisplayCluster::GetPrivateRenderMgr() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-797763"></a>

## IPDisplayCluster::GetPrivateClusterMgr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Internal/IPDisplayCluster.h, строка 31 · prototype

```
IPDisplayClusterClusterManager * IPDisplayCluster::GetPrivateClusterMgr() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-797764"></a>

## IPDisplayCluster::GetPrivateConfigMgr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Internal/IPDisplayCluster.h, строка 34 · prototype

```
IPDisplayClusterConfigManager * IPDisplayCluster::GetPrivateConfigMgr() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-797765"></a>

## IPDisplayCluster::GetPrivateGameMgr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Internal/IPDisplayCluster.h, строка 37 · prototype

```
IPDisplayClusterGameManager * IPDisplayCluster::GetPrivateGameMgr() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-797766"></a>

## IPDisplayClusterManager::~IPDisplayClusterManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Internal/IPDisplayClusterManager.h, строка 18 · prototype

```
IPDisplayClusterManager::~IPDisplayClusterManager()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-797767"></a>

## IPDisplayClusterManager::Init

Plugins/Runtime/nDisplay/Source/DisplayCluster/Internal/IPDisplayClusterManager.h, строка 22 · function

```
bool IPDisplayClusterManager::Init(EDisplayClusterOperationMode OperationMode)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–23

```
23 Возвращает true
```

<a id="sym-797768"></a>

## IPDisplayClusterManager::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Internal/IPDisplayClusterManager.h, строка 26 · function

```
void IPDisplayClusterManager::Release()
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-797769"></a>

## IPDisplayClusterManager::StartSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Internal/IPDisplayClusterManager.h, строка 30 · function

```
bool IPDisplayClusterManager::StartSession(UDisplayClusterConfigurationData * InConfigData,const FString & InNodeId)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–31

```
31 Возвращает true
```

<a id="sym-797770"></a>

## IPDisplayClusterManager::EndSession

Plugins/Runtime/nDisplay/Source/DisplayCluster/Internal/IPDisplayClusterManager.h, строка 34 · function

```
void IPDisplayClusterManager::EndSession()
```

AST · строки 34–35

```
35 Пустое тело функции.
```

<a id="sym-797771"></a>

## IPDisplayClusterManager::StartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Internal/IPDisplayClusterManager.h, строка 38 · function

```
bool IPDisplayClusterManager::StartScene(UWorld * InWorld)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–39

```
39 Возвращает true
```

<a id="sym-797772"></a>

## IPDisplayClusterManager::EndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Internal/IPDisplayClusterManager.h, строка 42 · function

```
void IPDisplayClusterManager::EndScene()
```

AST · строки 42–43

```
43 Пустое тело функции.
```

<a id="sym-797773"></a>

## IPDisplayClusterManager::StartFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Internal/IPDisplayClusterManager.h, строка 46 · function

```
void IPDisplayClusterManager::StartFrame(uint64 FrameNum)
```

AST · строки 46–47

```
47 Пустое тело функции.
```

<a id="sym-797774"></a>

## IPDisplayClusterManager::EndFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Internal/IPDisplayClusterManager.h, строка 50 · function

```
void IPDisplayClusterManager::EndFrame(uint64 FrameNum)
```

AST · строки 50–51

```
51 Пустое тело функции.
```

<a id="sym-797775"></a>

## IPDisplayClusterManager::PreTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Internal/IPDisplayClusterManager.h, строка 54 · function

```
void IPDisplayClusterManager::PreTick(float DeltaSeconds)
```

AST · строки 54–55

```
55 Пустое тело функции.
```

<a id="sym-797776"></a>

## IPDisplayClusterManager::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Internal/IPDisplayClusterManager.h, строка 58 · function

```
void IPDisplayClusterManager::Tick(float DeltaSeconds)
```

AST · строки 58–59

```
59 Пустое тело функции.
```

<a id="sym-797777"></a>

## IPDisplayClusterManager::PostTick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Internal/IPDisplayClusterManager.h, строка 62 · function

```
void IPDisplayClusterManager::PostTick(float DeltaSeconds)
```

AST · строки 62–63

```
63 Пустое тело функции.
```

<a id="sym-797778"></a>

## UDisplayClusterBlueprint::UDisplayClusterBlueprint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprint.cpp, строка 20 · function

```
UDisplayClusterBlueprint::UDisplayClusterBlueprint()
```

AST · строки 20–27

```
21 Инициализирует — : ConfigData(nullptr), AssetVersion(0)
23 Записывает в BlueprintType значение BPTYPE_Normal
24 Ветка препроцессора — #if WITH_EDITORONLY_DATA
25   Записывает в bRunConstructionScriptOnInteractiveChange значение false
```

<a id="sym-797779"></a>

## UDisplayClusterBlueprint::GetBlueprintClass

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprint.cpp, строка 31 · function

```
UClass * UDisplayClusterBlueprint::GetBlueprintClass() const
```

Возвращает результат UDisplayClusterBlueprintGeneratedClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает UDisplayClusterBlueprintGeneratedClass::StaticClass()
```

<a id="sym-797780"></a>

## UDisplayClusterBlueprint::GetReparentingRules

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprint.cpp, строка 36 · function

```
void UDisplayClusterBlueprint::GetReparentingRules(TSet<const UClass * > & AllowedChildrenOfClasses,TSet<const UClass * > & DisallowedChildrenOfClasses) const
```

AST · строки 36–40

```
39 Вызывает AllowedChildrenOfClasses.Add(ADisplayClusterRootActor::StaticClass())
```

<a id="sym-797781"></a>

## UDisplayClusterBlueprint::UpdateConfigExportProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprint.cpp, строка 43 · function

```
void UDisplayClusterBlueprint::UpdateConfigExportProperty()
```

AST · строки 43–80

```
45 Объявляет — bool bConfigExported = false;
47 Если (UDisplayClusterConfigurationData* Config = GetOrLoadConfig())
49   Вызывает PrepareConfigForExport()
51   Объявляет — FString PrettyConfig;
53   Записывает в bConfigExported значение IDisplayClusterConfiguration::Get().ConfigAsString(Config, PrettyConfig)
55   Если (bConfigExported)
59     Вызывает ConfigExport.Empty(PrettyConfig.Len())
61     Цикл — for (auto CharIt = PrettyConfig.CreateConstIterator(); CharIt; ++CharIt)
63       Объявляет — const TCHAR Char = *CharIt;
66       Если ((Char == TCHAR('\t')) || (Char == TCHAR('\r')) || (Char == TCHAR('\n')))
68         Переходит к следующей итерации — continue;
71       Вызывает ConfigExport.AppendChar(Char)
76 Если (!bConfigExported)
78   Записывает в ConfigExport значение TEXT("")
```

<a id="sym-797782"></a>

## UDisplayClusterBlueprint::UpdateSummaryProperty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprint.cpp, строка 83 · function

```
void UDisplayClusterBlueprint::UpdateSummaryProperty()
```

AST · строки 83–357

```
85 Если (!ConfigData || !ConfigData->Cluster)
87   Записывает в Summary значение TEXT("No data!")
88   Завершает вызов без значения
91 Объявляет — TArray<FString> Lines;
95 Если (ConfigData->Info.Description.Len())
97   Вызывает Lines.Add(ConfigData->Info.Description)
98   Вызывает Lines.Add(TEXT(""))
103 Вызывает Lines.Add(TEXT("Settings:"))
104 Вызывает Lines.Add(TEXT("--------"))
105 Вызывает Lines.Add(TEXT(""))
107 Вызывает Lines.Add(FString::Printf(TEXT("Sync Policy: %s"), *ConfigData->Cluster->Sync.RenderSyncPolicy.Type))
108 Вызывает Lines.Add(FString::Printf(TEXT("Follow Local Player Camera: %s"), ConfigData->bFollowLocalPlayerCamera ? TEXT("Yes") : TEXT("No")))
109 Вызывает Lines.Add(FString::Printf(TEXT("Viewports Screen %% Multiplier: %.2f"), ConfigData->RenderFrameSettings.ClusterICVFXOuterViewportBufferRatioMult))
111 Вызывает Lines.Add(TEXT(""))
115 Вызывает Lines.Add(TEXT("Cluster:"))
116 Вызывает Lines.Add(TEXT("-------"))
117 Вызывает Lines.Add(TEXT(""))
119 Объявляет — TSet<FString> Hosts;
120 Объявляет — int32 NumNodes = 0;
121 Объявляет — int32 NumHeadlessNodes = 0;
122 Объявляет — int32 NumFullscreenNodes = 0;
123 Объявляет — int32 NumViewports = 0;
125 Объявляет — TSet<FString> ViewportMedias;
126 Объявляет — TSet<FString> NodeMedias;
127 Объявляет — TSet<FString> IcvfxCameraMedias;
129 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& NodePair : ConfigData->Cluster->Nodes)
131   Объявляет — const FString& NodeId = NodePair.Key;
132   Объявляет — const TObjectPtr<UDisplayClusterConfigurationClusterNode> Node = NodePair.Value;
134   Если (!ensure(Node))
136     Переходит к следующей итерации — continue;
139   Вызывает Hosts.Add(Node->Host)
140   Операция — NumNodes++
142   Если (Node->MediaSettings.bEnable)
144     Перебор — for (const FDisplayClusterConfigurationMediaOutput& MediaOutput : Node->MediaSettings.MediaOutputs)
146       Если (MediaOutput.MediaOutput)
148         Объявляет — FString MediaName = MediaOutput.MediaOutput.GetClass()->GetName();
149         Вызывает MediaName.RemoveFromEnd(TEXT("Output"))
150         Вызывает NodeMedias.Add(MediaName)
155   Если (Node->bRenderHeadless)
157     Операция — NumHeadlessNodes++
159   Иначе
161     Если (Node->bIsFullscreen)
163       Операция — NumFullscreenNodes++
167   Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& ViewportPair : Node->Viewports)
169     Объявляет — TObjectPtr<UDisplayClusterConfigurationViewport> Viewport = ViewportPair.Value;
171     Если (!ensure(Viewport))
173       Переходит к следующей итерации — continue;
176     Операция — NumViewports++
178     Если (Viewport->RenderSettings.Media.bEnable)
180       Если (Viewport->RenderSettings.Media.MediaInput.MediaSource)
182         Объявляет — FString MediaName = Viewport->RenderSettings.Media.MediaInput.MediaSource->GetClass()->GetName();
183         Вызывает MediaName.RemoveFromEnd(TEXT("Source"))
184         Вызывает ViewportMedias.Add(MediaName)
187       Перебор — for (const FDisplayClusterConfigurationMediaOutput& MediaOutput : Viewport->RenderSettings.Media.MediaOutputs)
189         Если (!MediaOutput.MediaOutput)
191           Переходит к следующей итерации — continue;
194         Объявляет — FString MediaName = MediaOutput.MediaOutput->GetClass()->GetName();
195         Вызывает MediaName.RemoveFromEnd(TEXT("Output"))
196         Вызывает ViewportMedias.Add(MediaName)
202 Вызывает Lines.Add(FString::Printf(TEXT("Hosts: %d"), Hosts.Num()))
203 Вызывает Lines.Add(FString::Printf(TEXT("Nodes: %d (%d Headless, %d Fullscreen)"), NumNodes, NumHeadlessNodes, NumFullscreenNodes))
204 Вызывает Lines.Add(FString::Printf(TEXT("Viewports: %d"), NumViewports))
208 Если (SimpleConstructionScript)
210   Объявляет — TMap<FString, int32> CamerasByMediaOrSplit;
212   Перебор — for (USCS_Node* Node : SimpleConstructionScript->GetAllNodes())
214     Если (UDisplayClusterICVFXCameraComponent* IcvfxCamera = Cast<UDisplayClusterICVFXCameraComponent>(Node->ComponentTemplate))
218       Объявляет — const FDisplayClusterConfigurationMediaICVFX& MediaSettings = IcvfxCamera->GetCameraSettingsICVFX().RenderSettings.Media;
220       Если (MediaSettings.bEnable)
222         Выбор ветви — switch (MediaSettings.SplitType)
224           Ветка EDisplayClusterConfigurationMediaSplitType::FullFrame
226             Объявляет — int32& FullFrameCameras = CamerasByMediaOrSplit.FindOrAdd(TEXT("Full Frame"), 0);
227             Операция — FullFrameCameras++
231             Перебор — for (const FDisplayClusterConfigurationMediaOutputGroup& OutputGroup : MediaSettings.MediaOutputGroups)
233               Если (!OutputGroup.MediaOutput)
235                 Переходит к следующей итерации — continue;
238               Объявляет — FString MediaName = OutputGroup.MediaOutput->GetClass()->GetName();
239               Вызывает MediaName.RemoveFromEnd(TEXT("Output"))
240               Вызывает IcvfxCameraMedias.Add(MediaName)
243             Перебор — for (const FDisplayClusterConfigurationMediaInputGroup& InputGroup : MediaSettings.MediaInputGroups)
245               Если (!InputGroup.MediaSource)
247                 Переходит к следующей итерации — continue;
250               Объявляет — FString MediaName = InputGroup.MediaSource->GetClass()->GetName();
251               Вызывает MediaName.RemoveFromEnd(TEXT("Source"))
252               Вызывает IcvfxCameraMedias.Add(MediaName)
255             Выходит из ближайшего цикла или switch — break;
257           Ветка EDisplayClusterConfigurationMediaSplitType::UniformTiles
259             Объявляет — const FString TiledString = FString::Printf(TEXT("Tiled %dx%d"), MediaSettings.TiledSplitLayout.X, MediaSettings.TiledSplitLayout.Y);
260             Объявляет — int32& TiledCameras = CamerasByMediaOrSplit.FindOrAdd(TiledString, 0);
261             Операция — TiledCameras++
265             Перебор — for (const FDisplayClusterConfigurationMediaTiledInputGroup& InputGroup : MediaSettings.TiledMediaInputGroups)
267               Перебор — for (const FDisplayClusterConfigurationMediaUniformTileInput& Tile : InputGroup.Tiles)
269                 Если (!Tile.MediaSource)
271                   Переходит к следующей итерации — continue;
274                 Объявляет — FString MediaName = Tile.MediaSource->GetClass()->GetName();
275                 Вызывает MediaName.RemoveFromEnd(TEXT("Source"))
276                 Вызывает IcvfxCameraMedias.Add(MediaName)
280             Перебор — for (const FDisplayClusterConfigurationMediaTiledOutputGroup& OutputGroup : MediaSettings.TiledMediaOutputGroups)
282               Перебор — for (const FDisplayClusterConfigurationMediaUniformTileOutput& Tile : OutputGroup.Tiles)
284                 Если (!Tile.MediaOutput)
286                   Переходит к следующей итерации — continue;
289                 Объявляет — FString MediaName = Tile.MediaOutput->GetClass()->GetName();
290                 Вызывает MediaName.RemoveFromEnd(TEXT("Output"))
291                 Вызывает IcvfxCameraMedias.Add(MediaName)
295             Выходит из ближайшего цикла или switch — break;
297           Ветка default
298             Вызывает checkNoEntry()
301       Иначе
303         Объявляет — int32& NoMediaCameras = CamerasByMediaOrSplit.FindOrAdd(TEXT("No Media"), 0);
304         Операция — NoMediaCameras++
309   Объявляет — FString IcvfxCamerasLine = TEXT("ICVFX Cameras: ");
311   Если (CamerasByMediaOrSplit.Num())
313     Объявляет — TArray<FString> TypeValues;
315     Перебор — for (const TPair<FString, int32>& IcvfxCameraPair : CamerasByMediaOrSplit)
317       Вызывает TypeValues.Add(FString::Printf(TEXT("%d (%s)"), IcvfxCameraPair.Value, *IcvfxCameraPair.Key))
320     Обновляет IcvfxCamerasLine операцией += с FString::Join(TypeValues, TEXT(", "))
322   Иначе
324     Обновляет IcvfxCamerasLine операцией += с TEXT("None")
327   Вызывает Lines.Add(IcvfxCamerasLine)
330 Вызывает Lines.Add(TEXT(""))
334 Если (IcvfxCameraMedias.Num() || ViewportMedias.Num() || NodeMedias.Num())
336   Вызывает Lines.Add(TEXT("Media:"))
337   Вызывает Lines.Add(TEXT("------"))
338   Вызывает Lines.Add(TEXT(""))
340   Если (NodeMedias.Num())
342     Вызывает Lines.Add(TEXT("Node Media: ") + FString::Join(NodeMedias, TEXT(", ")))
345   Если (ViewportMedias.Num())
347     Вызывает Lines.Add(TEXT("Viewport Media: ") + FString::Join(ViewportMedias, TEXT(", ")))
350   Если (IcvfxCameraMedias.Num())
352     Вызывает Lines.Add(TEXT("ICVFX Camera Media: ") + FString::Join(IcvfxCameraMedias, TEXT(", ")))
356 Записывает в Summary значение FString::Join(Lines, TEXT("\n"))
```

<a id="sym-797783"></a>

## DisplayClusterBlueprint::SendAnalytics

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprint.cpp, строка 362 · function

```
void DisplayClusterBlueprint::SendAnalytics(const FString & EventName,const UDisplayClusterConfigurationData * const ConfigData)
```

AST · строки 362–415

```
364 Если (!FEngineAnalytics::IsAvailable())
366   Завершает вызов без значения
370 Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
372 Если (ConfigData)
374   Если (ConfigData->Cluster)
377     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("NumNodes"), ConfigData->Cluster->Nodes.Num()))
380     Объявляет — TSet<FString> UniquelyNamedNodes;
381     Объявляет — TSet<FString> UniquelyNamedViewports;
383     Цикл — for (auto NodesIt = ConfigData->Cluster->Nodes.CreateConstIterator(); NodesIt; ++NodesIt)
386       Если (NodesIt->Key.IsEmpty() || !NodesIt->Value)
388         Переходит к следующей итерации — continue;
391       Вызывает UniquelyNamedNodes.Add(NodesIt->Key)
394       Цикл — for (auto ViewportsIt = NodesIt->Value->Viewports.CreateConstIterator(); ViewportsIt; ++ViewportsIt)
397         Если (ViewportsIt->Key.IsEmpty() || !ViewportsIt->Value)
399           Переходит к следующей итерации — continue;
402         Вызывает UniquelyNamedViewports.Add(ViewportsIt->Key)
407     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("NumUniquelyNamedNodes"), UniquelyNamedNodes.Num()))
410     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("NumUniquelyNamedViewports"), UniquelyNamedViewports.Num()))
414 Вызывает FEngineAnalytics::GetProvider().RecordEvent(EventName, EventAttributes)
```

<a id="sym-797784"></a>

## UDisplayClusterBlueprint::PreSave

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprint.cpp, строка 418 · function

```
void UDisplayClusterBlueprint::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 418–467

```
420 Вызывает Super::PreSave(SaveContext)
422 Вызывает UpdateConfigExportProperty()
423 Вызывает UpdateSummaryProperty()
424 Вызывает DisplayClusterBlueprint::SendAnalytics(TEXT("Usage.nDisplay.ConfigSaved"), ConfigData)
426 Ветка препроцессора — #if WITH_EDITOR
432   Если (GIsEditor)
434     Объявляет — TArray<UClass*> ChildClasses;
435     Вызывает GetDerivedClasses(GeneratedClass, ChildClasses)
437     Перебор — for (UClass* ChildClass : ChildClasses)
440       Если (ChildClass->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
442         Переходит к следующей итерации — continue;
445       Объявляет — UDisplayClusterBlueprint* ChildDCBP = Cast<UDisplayClusterBlueprint>(ChildClass->ClassGeneratedBy);
446       Вызывает check(ChildDCBP)
450       Объявляет — const FString OriginalChildConfigExport = ChildDCBP->ConfigExport;
451       Вызывает ChildDCBP->UpdateConfigExportProperty()
453       Если (!ChildDCBP->ConfigExport.Equals(OriginalChildConfigExport))
455         Если (ChildDCBP->MarkPackageDirty())
457           Вызывает UE_LOGF(LogDisplayClusterBlueprint, Display, "ConfigExport of the child nDisplay blueprint actor '%ls' is not up to date in the asset, so the package was marked as dirty and should be re-saved.", *ChildDCBP->GetOutermost()->GetName() // If MarkPackageDirty succeeded then GetOutermost() must exist. )
```

<a id="sym-797785"></a>

## UDisplayClusterBlueprint::PostLoad

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprint.cpp, строка 469 · function

```
void UDisplayClusterBlueprint::PostLoad()
```

AST · строки 469–497

```
471 Вызывает Super::PostLoad()
473 Ветка препроцессора — #if WITH_EDITOR
479   Если (GIsEditor)
481     Объявляет — const FString LoadedConfigExport = ConfigExport;
482     Вызывает UpdateConfigExportProperty()
483     Вызывает UpdateSummaryProperty()
485     Если (!ConfigExport.Equals(LoadedConfigExport))
487       Если (MarkPackageDirty())
489         Вызывает UE_LOGF(LogDisplayClusterBlueprint, Display, "ConfigExport of the nDisplay actor '%ls' was not up to date in the asset, so the package was marked as dirty and should be re-saved.", *GetOutermost()->GetName() // If MarkPackageDirty succeeded then GetOutermost() must exist. )
```

<a id="sym-797786"></a>

## UDisplayClusterBlueprint::GetGeneratedClass

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprint.cpp, строка 499 · function

```
UDisplayClusterBlueprintGeneratedClass * UDisplayClusterBlueprint::GetGeneratedClass() const
```

AST · строки 499–502

```
501 Возвращает Cast<UDisplayClusterBlueprintGeneratedClass>(*GeneratedClass)
```

<a id="sym-797787"></a>

## UDisplayClusterBlueprint::GetOrLoadConfig

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprint.cpp, строка 504 · function

```
UDisplayClusterConfigurationData * UDisplayClusterBlueprint::GetOrLoadConfig()
```

AST · строки 504–515

```
506 Если (GeneratedClass)
508   Если (ADisplayClusterRootActor* CDO = Cast<ADisplayClusterRootActor>(GeneratedClass->GetDefaultObject(false)))
510     Записывает в ConfigData значение CDO->GetConfigData()
514 Возвращает ConfigData
```

<a id="sym-797788"></a>

## UDisplayClusterBlueprint::SetConfigData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprint.cpp, строка 517 · function

```
void UDisplayClusterBlueprint::SetConfigData(UDisplayClusterConfigurationData * InConfigData,bool bForceRecreate)
```

AST · строки 517–538

```
519 Ветка препроцессора — #if WITH_EDITOR
520   Вызывает Modify()
523 Если (GeneratedClass)
525   Если (ADisplayClusterRootActor* CDO = Cast<ADisplayClusterRootActor>(GeneratedClass->GetDefaultObject(false)))
527     Вызывает CDO->UpdateConfigDataInstance(InConfigData, bForceRecreate)
528     Вызывает GetOrLoadConfig()
532 Ветка препроцессора — #if WITH_EDITORONLY_DATA
533   Если (InConfigData)
535     Вызывает InConfigData->SaveConfig()
```

<a id="sym-797789"></a>

## UDisplayClusterBlueprint::GetConfigPath

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprint.cpp, строка 540 · function

```
const FString & UDisplayClusterBlueprint::GetConfigPath() const
```

Границы Ctags · строки 540–548

```
542 Объявляет — static FString EmptyString;
543 Ветка препроцессора — #if WITH_EDITORONLY_DATA
544   Возвращает ConfigData ? ConfigData->PathToConfig : EmptyString
545   Ветка препроцессора — #else
546     Возвращает EmptyString
```

<a id="sym-797790"></a>

## UDisplayClusterBlueprint::SetConfigPath

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprint.cpp, строка 550 · function

```
void UDisplayClusterBlueprint::SetConfigPath(const FString & InPath)
```

AST · строки 550–559

```
552 Ветка препроцессора — #if WITH_EDITORONLY_DATA
553   Если (UDisplayClusterConfigurationData* LoadedConfigData = GetOrLoadConfig())
555     Записывает в LoadedConfigData->PathToConfig значение InPath
556     Вызывает LoadedConfigData->SaveConfig()
```

<a id="sym-797791"></a>

## UDisplayClusterBlueprint::PrepareConfigForExport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprint.cpp, строка 561 · function

```
void UDisplayClusterBlueprint::PrepareConfigForExport()
```

AST · строки 561–687

```
563 Если (!ensure(GeneratedClass))
565   Завершает вызов без значения
568 Объявляет — ADisplayClusterRootActor* CDO = CastChecked<ADisplayClusterRootActor>(GeneratedClass->GetDefaultObject(false));
570 Объявляет — UDisplayClusterConfigurationData* Data = GetOrLoadConfig();
571 Вызывает check(Data)
574 Объявляет — TArray<UDisplayClusterCameraComponent*> CameraComponents;
575 Объявляет — TArray<UDisplayClusterScreenComponent*> ScreenComponents;
576 Объявляет — TArray<USceneComponent*> XformComponents;
578 Объявляет — TMap<UActorComponent*, FString> ParentComponentsMap;
582 Объявляет — const EObjectFlags CommonFlags = RF_Public | RF_Transactional;
583 Если (Data->Scene == nullptr)
585   Записывает в Data->Scene значение NewObject<UDisplayClusterConfigurationScene>( this, UDisplayClusterConfigurationScene::StaticClass(), NAME_None, IsTemplate() ? RF_ArchetypeObject | CommonFlags : CommonFlags)
594 Вызывает CDO->GetComponents(CameraComponents)
598 Объявляет — const TArray<USCS_Node*>& Nodes = SimpleConstructionScript->GetAllNodes();
599 Перебор — for (const USCS_Node* const Node : Nodes)
602   Вызывает GatherParentComponentsInfo(Node, ParentComponentsMap)
605   Если (Node->ComponentClass->IsChildOf(UDisplayClusterCameraComponent::StaticClass()))
607     Объявляет — UDisplayClusterCameraComponent* ComponentTemplate = CastChecked<UDisplayClusterCameraComponent>(Node->GetActualComponentTemplate(CastChecked<UBlueprintGeneratedClass>(GeneratedClass)));
608     Вызывает CameraComponents.Add(ComponentTemplate)
611   Иначе
611     Если (Node->ComponentClass->IsChildOf(UDisplayClusterScreenComponent::StaticClass()))
613       Объявляет — UDisplayClusterScreenComponent* ComponentTemplate = CastChecked<UDisplayClusterScreenComponent>(Node->GetActualComponentTemplate(CastChecked<UBlueprintGeneratedClass>(GeneratedClass)));
614       Вызывает ScreenComponents.Add(ComponentTemplate)
617     Иначе
617       Если (Node->ComponentClass->IsChildOf(USceneComponent::StaticClass()))
619         Объявляет — USceneComponent* ComponentTemplate = CastChecked<USceneComponent>(Node->GetActualComponentTemplate(CastChecked<UBlueprintGeneratedClass>(GeneratedClass)));
620         Вызывает XformComponents.Add(ComponentTemplate)
625 Записывает в Data->Info.AssetPath значение GetPathName()
628 Вызывает Data->Scene->Cameras.Empty(CameraComponents.Num())
629 Вызывает Data->Scene->Screens.Empty(ScreenComponents.Num())
630 Вызывает Data->Scene->Xforms.Empty(XformComponents.Num())
633 Перебор — for (const UDisplayClusterCameraComponent* const CfgComp : CameraComponents)
635   Объявляет — UDisplayClusterConfigurationSceneComponentCamera* SceneComp = NewObject<UDisplayClusterConfigurationSceneComponentCamera>(Data->Scene, CfgComp->GetFName(), RF_Public);
638   Записывает в SceneComp->bSwapEyes значение CfgComp->GetSwapEyes()
639   Записывает в SceneComp->InterpupillaryDistance значение CfgComp->GetInterpupillaryDistance()
641   Записывает в SceneComp->StereoOffset значение (EDisplayClusterConfigurationEyeStereoOffset)CfgComp->GetStereoOffset()
643   Объявляет — FString* ParentId = ParentComponentsMap.Find(CfgComp);
644   Записывает в SceneComp->ParentId значение (ParentId ? *ParentId : FString())
645   Записывает в SceneComp->Location значение CfgComp->GetRelativeLocation()
646   Записывает в SceneComp->Rotation значение CfgComp->GetRelativeRotation()
649   Вызывает Data->Scene->Cameras.Emplace(GetObjectNameFromSCSNode(SceneComp), SceneComp)
653 Перебор — for (const UDisplayClusterScreenComponent* const CfgComp : ScreenComponents)
655   Объявляет — UDisplayClusterConfigurationSceneComponentScreen* SceneComp = NewObject<UDisplayClusterConfigurationSceneComponentScreen>(Data->Scene, CfgComp->GetFName());
658   Объявляет — FString* ParentId = ParentComponentsMap.Find(CfgComp);
659   Записывает в SceneComp->ParentId значение (ParentId ? *ParentId : FString())
660   Записывает в SceneComp->Location значение CfgComp->GetRelativeLocation()
661   Записывает в SceneComp->Rotation значение CfgComp->GetRelativeRotation()
663   Объявляет — const FVector RelativeCompScale = CfgComp->GetRelativeScale3D();
664   Записывает в SceneComp->Size значение FVector2D(RelativeCompScale.Y, RelativeCompScale.Z)
667   Вызывает Data->Scene->Screens.Emplace(GetObjectNameFromSCSNode(SceneComp), SceneComp)
671 Перебор — for (const USceneComponent* const CfgComp : XformComponents)
673   Объявляет — UDisplayClusterConfigurationSceneComponentXform* SceneComp = NewObject<UDisplayClusterConfigurationSceneComponentXform>(Data->Scene, CfgComp->GetFName());
676   Объявляет — FString* ParentId = ParentComponentsMap.Find(CfgComp);
677   Записывает в SceneComp->ParentId значение (ParentId ? *ParentId : FString())
678   Записывает в SceneComp->Location значение CfgComp->GetRelativeLocation()
679   Записывает в SceneComp->Rotation значение CfgComp->GetRelativeRotation()
682   Вызывает Data->Scene->Xforms.Emplace(GetObjectNameFromSCSNode(SceneComp), SceneComp)
686 Вызывает CleanupConfigMaps(Data)
```

<a id="sym-797792"></a>

## UDisplayClusterBlueprint::GetObjectNameFromSCSNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprint.cpp, строка 689 · function

```
FString UDisplayClusterBlueprint::GetObjectNameFromSCSNode(const UObject * const Object) const
```

AST · строки 689–700

```
691 Объявляет — FString OutCompName;
693 Если (Object)
695   Записывает в OutCompName значение Object->GetName()
696   Вызывает OutCompName.RemoveFromEnd(TEXT("_GEN_VARIABLE"))
699 Возвращает OutCompName
```

<a id="sym-797793"></a>

## UDisplayClusterBlueprint::GatherParentComponentsInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprint.cpp, строка 702 · function

```
void UDisplayClusterBlueprint::GatherParentComponentsInfo(const USCS_Node * const InNode,TMap<UActorComponent *,FString> & OutParentsMap) const
```

AST · строки 702–726

```
705 Если (InNode && InNode->ComponentClass->IsChildOf(UActorComponent::StaticClass()))
708   Объявляет — UActorComponent* ParentNode = InNode->GetActualComponentTemplate(CastChecked<UBlueprintGeneratedClass>(GeneratedClass));
709   Если (!OutParentsMap.Contains(ParentNode))
711     Вызывает OutParentsMap.Emplace(ParentNode)
715   Перебор — for (USCS_Node* ChildNode : InNode->ChildNodes)
717     Объявляет — UActorComponent* ChildComponentTemplate = CastChecked<UActorComponent>(ChildNode->GetActualComponentTemplate(CastChecked<UBlueprintGeneratedClass>(GeneratedClass)));
718     Если (ChildComponentTemplate)
720       Вызывает OutParentsMap.Emplace(ChildComponentTemplate, GetObjectNameFromSCSNode(InNode->ComponentTemplate))
723     Вызывает GatherParentComponentsInfo(ChildNode, OutParentsMap)
```

<a id="sym-797794"></a>

## UDisplayClusterBlueprint::CleanupConfigMaps

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprint.cpp, строка 728 · function

```
void UDisplayClusterBlueprint::CleanupConfigMaps(UDisplayClusterConfigurationData * Data) const
```

AST · строки 728–809

```
733 Если (!Data || !Data->Cluster)
735   Вызывает UE_LOGF(LogDisplayClusterBlueprint, Warning, "Cannot clean up the nDisplay config maps: the %ls could not be resolved. " "Recompile and save the nDisplay config to clear this.", !Data ? TEXT("config data") : TEXT("cluster"))
740   Завершает вызов без значения
743 Объявляет — static const FString InvalidKey = FString();
746 Объявляет — TSet<TMap<FString, FString>*> MapsToProcess;
748 Вызывает MapsToProcess.Reserve(3 + 4 * Data->Cluster->Nodes.Num())
751 Вызывает MapsToProcess.Add(&Data->CustomParameters)
752 Вызывает MapsToProcess.Add(&Data->Cluster->Sync.InputSyncPolicy.Parameters)
753 Вызывает MapsToProcess.Add(&Data->Cluster->Sync.RenderSyncPolicy.Parameters)
756 Вызывает Data->Cluster->Nodes.Remove(InvalidKey)
758 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Node : Data->Cluster->Nodes)
765   Если (!IsValid(Node.Value) || Node.Key.IsEmpty())
767     Вызывает UE_LOGF(LogDisplayClusterBlueprint, Warning, "Cluster node '%ls' was skipped while preparing the config for export: %ls. " "The key is left in place; recompile and save the nDisplay config to clear this.", *Node.Key, !IsValid(Node.Value) ? TEXT("the node object could not be resolved") : TEXT("the key is empty"))
773     Переходит к следующей итерации — continue;
777   Вызывает Node.Value->Postprocess.Remove(InvalidKey)
778   Перебор — for (TPair<FString, FDisplayClusterConfigurationPostprocess>& PostOpIt : Node.Value->Postprocess)
780     Вызывает MapsToProcess.Add(&PostOpIt.Value.Parameters)
784   Вызывает Node.Value->Viewports.Remove(InvalidKey)
786   Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& ViewportIt : Node.Value->Viewports)
789     Если (!IsValid(ViewportIt.Value) || ViewportIt.Key.IsEmpty())
791       Вызывает UE_LOGF(LogDisplayClusterBlueprint, Warning, "Viewport '%ls' on cluster node '%ls' was skipped while preparing the config for export: %ls. " "The key is left in place; recompile and save the nDisplay config to clear this.", *ViewportIt.Key, *Node.Key, !IsValid(ViewportIt.Value) ? TEXT("the viewport object could not be resolved") : TEXT("the key is empty"))
797       Переходит к следующей итерации — continue;
800     Вызывает MapsToProcess.Add(&ViewportIt.Value->ProjectionPolicy.Parameters)
805 Перебор — for (TMap<FString, FString>* Map : MapsToProcess)
807   Вызывает Map->Remove(InvalidKey)
```

<a id="sym-797795"></a>

## UDisplayClusterBlueprint::GetAssetRegistryTags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprint.cpp, строка 812 · function

```
void UDisplayClusterBlueprint::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 812–818

```
814 Вызывает Super::GetAssetRegistryTags(Context)
817 Вызывает Context.AddTag(FAssetRegistryTag(TEXT("ConfigExport"), ConfigExport, FAssetRegistryTag::TT_Hidden))
```

<a id="sym-797796"></a>

## UDisplayClusterBlueprintAPIImpl::GetOperationMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.cpp, строка 9 · function

```
EDisplayClusterOperationMode UDisplayClusterBlueprintAPIImpl::GetOperationMode() const
```

Возвращает результат UDisplayClusterBlueprintLib::GetOperationMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает UDisplayClusterBlueprintLib::GetOperationMode()
```

<a id="sym-797797"></a>

## UDisplayClusterBlueprintAPIImpl::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.cpp, строка 14 · function

```
ADisplayClusterRootActor * UDisplayClusterBlueprintAPIImpl::GetRootActor() const
```

Возвращает результат UDisplayClusterBlueprintLib::GetRootActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает UDisplayClusterBlueprintLib::GetRootActor()
```

<a id="sym-797798"></a>

## UDisplayClusterBlueprintAPIImpl::GetNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.cpp, строка 21 · function

```
FString UDisplayClusterBlueprintAPIImpl::GetNodeId() const
```

Возвращает результат UDisplayClusterBlueprintLib::GetNodeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает UDisplayClusterBlueprintLib::GetNodeId()
```

<a id="sym-797799"></a>

## UDisplayClusterBlueprintAPIImpl::GetActiveNodeIds

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.cpp, строка 26 · function

```
void UDisplayClusterBlueprintAPIImpl::GetActiveNodeIds(TArray<FString> & OutNodeIds) const
```

Передаёт управление UDisplayClusterBlueprintLib::GetActiveNodeIds с аргументами OutNodeIds. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает UDisplayClusterBlueprintLib::GetActiveNodeIds(OutNodeIds)
```

<a id="sym-797800"></a>

## UDisplayClusterBlueprintAPIImpl::GetActiveNodesAmount

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.cpp, строка 31 · function

```
int32 UDisplayClusterBlueprintAPIImpl::GetActiveNodesAmount() const
```

Возвращает результат UDisplayClusterBlueprintLib::GetActiveNodesAmount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает UDisplayClusterBlueprintLib::GetActiveNodesAmount()
```

<a id="sym-797801"></a>

## UDisplayClusterBlueprintAPIImpl::IsPrimary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.cpp, строка 36 · function

```
bool UDisplayClusterBlueprintAPIImpl::IsPrimary() const
```

Возвращает результат UDisplayClusterBlueprintLib::IsPrimary без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает UDisplayClusterBlueprintLib::IsPrimary()
```

<a id="sym-797802"></a>

## UDisplayClusterBlueprintAPIImpl::IsSecondary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.cpp, строка 41 · function

```
bool UDisplayClusterBlueprintAPIImpl::IsSecondary() const
```

Возвращает результат UDisplayClusterBlueprintLib::IsSecondary без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает UDisplayClusterBlueprintLib::IsSecondary()
```

<a id="sym-797803"></a>

## UDisplayClusterBlueprintAPIImpl::IsBackup

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.cpp, строка 46 · function

```
bool UDisplayClusterBlueprintAPIImpl::IsBackup() const
```

Возвращает результат UDisplayClusterBlueprintLib::IsBackup без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает UDisplayClusterBlueprintLib::IsBackup()
```

<a id="sym-797804"></a>

## UDisplayClusterBlueprintAPIImpl::GetClusterRole

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.cpp, строка 51 · function

```
EDisplayClusterNodeRole UDisplayClusterBlueprintAPIImpl::GetClusterRole() const
```

Возвращает результат UDisplayClusterBlueprintLib::GetClusterRole без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает UDisplayClusterBlueprintLib::GetClusterRole()
```

<a id="sym-797805"></a>

## UDisplayClusterBlueprintAPIImpl::AddClusterEventListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.cpp, строка 58 · function

```
void UDisplayClusterBlueprintAPIImpl::AddClusterEventListener(TScriptInterface<IDisplayClusterClusterEventListener> Listener)
```

Передаёт управление UDisplayClusterBlueprintLib::AddClusterEventListener с аргументами Listener. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает UDisplayClusterBlueprintLib::AddClusterEventListener(Listener)
```

<a id="sym-797806"></a>

## UDisplayClusterBlueprintAPIImpl::RemoveClusterEventListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.cpp, строка 63 · function

```
void UDisplayClusterBlueprintAPIImpl::RemoveClusterEventListener(TScriptInterface<IDisplayClusterClusterEventListener> Listener)
```

Передаёт управление UDisplayClusterBlueprintLib::RemoveClusterEventListener с аргументами Listener. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает UDisplayClusterBlueprintLib::RemoveClusterEventListener(Listener)
```

<a id="sym-797807"></a>

## UDisplayClusterBlueprintAPIImpl::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.cpp, строка 68 · function

```
void UDisplayClusterBlueprintAPIImpl::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

Передаёт управление UDisplayClusterBlueprintLib::EmitClusterEventJson с аргументами Event, bPrimaryOnly. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает UDisplayClusterBlueprintLib::EmitClusterEventJson(Event, bPrimaryOnly)
```

<a id="sym-797808"></a>

## UDisplayClusterBlueprintAPIImpl::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.cpp, строка 73 · function

```
void UDisplayClusterBlueprintAPIImpl::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

Передаёт управление UDisplayClusterBlueprintLib::EmitClusterEventBinary с аргументами Event, bPrimaryOnly. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает UDisplayClusterBlueprintLib::EmitClusterEventBinary(Event, bPrimaryOnly)
```

<a id="sym-797809"></a>

## UDisplayClusterBlueprintAPIImpl::SendClusterEventJsonTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.cpp, строка 78 · function

```
void UDisplayClusterBlueprintAPIImpl::SendClusterEventJsonTo(const FString & Address,const int32 Port,const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

Передаёт управление UDisplayClusterBlueprintLib::SendClusterEventJsonTo с аргументами Address, Port, Event, bPrimaryOnly. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает UDisplayClusterBlueprintLib::SendClusterEventJsonTo(Address, Port, Event, bPrimaryOnly)
```

<a id="sym-797810"></a>

## UDisplayClusterBlueprintAPIImpl::SendClusterEventBinaryTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.cpp, строка 83 · function

```
void UDisplayClusterBlueprintAPIImpl::SendClusterEventBinaryTo(const FString & Address,const int32 Port,const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

Передаёт управление UDisplayClusterBlueprintLib::SendClusterEventBinaryTo с аргументами Address, Port, Event, bPrimaryOnly. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает UDisplayClusterBlueprintLib::SendClusterEventBinaryTo(Address, Port, Event, bPrimaryOnly)
```

<a id="sym-797811"></a>

## UDisplayClusterBlueprintAPIImpl::IsModuleInitialized

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.h, строка 25 · function

```
bool UDisplayClusterBlueprintAPIImpl::IsModuleInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–28

```
27 Возвращает true
```

<a id="sym-797812"></a>

## UDisplayClusterBlueprintAPIImpl::GetOperationMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.h, строка 34 · prototype

```
EDisplayClusterOperationMode UDisplayClusterBlueprintAPIImpl::GetOperationMode() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797796)

Комментарий исходника

```
Runtime Cluster API
```

<a id="sym-797813"></a>

## UDisplayClusterBlueprintAPIImpl::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.h, строка 38 · prototype

```
ADisplayClusterRootActor * UDisplayClusterBlueprintAPIImpl::GetRootActor() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797797)

<a id="sym-797814"></a>

## UDisplayClusterBlueprintAPIImpl::GetNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.h, строка 43 · prototype

```
FString UDisplayClusterBlueprintAPIImpl::GetNodeId() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797798)

Комментарий исходника

```
Runtime local node API
```

<a id="sym-797815"></a>

## UDisplayClusterBlueprintAPIImpl::GetActiveNodeIds

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.h, строка 48 · prototype

```
void UDisplayClusterBlueprintAPIImpl::GetActiveNodeIds(TArray<FString> & OutNodeIds) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797799)

Комментарий исходника

```
Returns List of the active nodes in the runtime cluster node in a cluster.
```

<a id="sym-797816"></a>

## UDisplayClusterBlueprintAPIImpl::GetActiveNodesAmount

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.h, строка 54 · prototype

```
int32 UDisplayClusterBlueprintAPIImpl::GetActiveNodesAmount() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797800)

Комментарий исходника

```
Returns amount of active nodes in a cluster.
```

<a id="sym-797817"></a>

## UDisplayClusterBlueprintAPIImpl::GetClusterRole

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.h, строка 58 · prototype

```
EDisplayClusterNodeRole UDisplayClusterBlueprintAPIImpl::GetClusterRole() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797804)

<a id="sym-797818"></a>

## UDisplayClusterBlueprintAPIImpl::IsPrimary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.h, строка 62 · prototype

```
bool UDisplayClusterBlueprintAPIImpl::IsPrimary() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797801)

<a id="sym-797819"></a>

## UDisplayClusterBlueprintAPIImpl::IsSecondary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.h, строка 66 · prototype

```
bool UDisplayClusterBlueprintAPIImpl::IsSecondary() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797802)

<a id="sym-797820"></a>

## UDisplayClusterBlueprintAPIImpl::IsBackup

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.h, строка 71 · prototype

```
bool UDisplayClusterBlueprintAPIImpl::IsBackup() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797803)

Комментарий исходника

```
Returns true if current node is a backup node in a cluster.
```

<a id="sym-797821"></a>

## UDisplayClusterBlueprintAPIImpl::AddClusterEventListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.h, строка 76 · prototype

```
void UDisplayClusterBlueprintAPIImpl::AddClusterEventListener(TScriptInterface<IDisplayClusterClusterEventListener> Listener)
```

[Разбор связанной реализации](symbols-0798.md#sym-797805)

Комментарий исходника

```
Cluster events API
```

<a id="sym-797822"></a>

## UDisplayClusterBlueprintAPIImpl::RemoveClusterEventListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.h, строка 80 · prototype

```
void UDisplayClusterBlueprintAPIImpl::RemoveClusterEventListener(TScriptInterface<IDisplayClusterClusterEventListener> Listener)
```

[Разбор связанной реализации](symbols-0798.md#sym-797806)

<a id="sym-797823"></a>

## UDisplayClusterBlueprintAPIImpl::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.h, строка 84 · prototype

```
void UDisplayClusterBlueprintAPIImpl::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

[Разбор связанной реализации](symbols-0798.md#sym-797807)

<a id="sym-797824"></a>

## UDisplayClusterBlueprintAPIImpl::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.h, строка 88 · prototype

```
void UDisplayClusterBlueprintAPIImpl::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

[Разбор связанной реализации](symbols-0798.md#sym-797808)

<a id="sym-797825"></a>

## UDisplayClusterBlueprintAPIImpl::SendClusterEventJsonTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.h, строка 92 · prototype

```
void UDisplayClusterBlueprintAPIImpl::SendClusterEventJsonTo(const FString & Address,const int32 Port,const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

[Разбор связанной реализации](symbols-0798.md#sym-797809)

<a id="sym-797826"></a>

## UDisplayClusterBlueprintAPIImpl::SendClusterEventBinaryTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintAPIImpl.h, строка 96 · prototype

```
void UDisplayClusterBlueprintAPIImpl::SendClusterEventBinaryTo(const FString & Address,const int32 Port,const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

[Разбор связанной реализации](symbols-0798.md#sym-797810)

<a id="sym-797827"></a>

## UDisplayClusterBlueprintGeneratedClass::UDisplayClusterBlueprintGeneratedClass

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintGeneratedClass.cpp, строка 8 · function

```
UDisplayClusterBlueprintGeneratedClass::UDisplayClusterBlueprintGeneratedClass()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-797828"></a>

## UDisplayClusterBlueprintLib::GetAPI

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 28 · function

```
void UDisplayClusterBlueprintLib::GetAPI(TScriptInterface<IDisplayClusterBlueprintAPI> & OutAPI)
```

AST · строки 28–32

```
30 Объявляет — static UDisplayClusterBlueprintAPIImpl* Obj = NewObject<UDisplayClusterBlueprintAPIImpl>(GetTransientPackage(), NAME_None, RF_MarkAsRootSet);
31 Записывает в OutAPI значение Obj
```

<a id="sym-797829"></a>

## UDisplayClusterBlueprintLib::GetOperationMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 34 · function

```
EDisplayClusterOperationMode UDisplayClusterBlueprintLib::GetOperationMode()
```

AST · строки 34–37

```
36 Возвращает IDisplayCluster::Get().GetOperationMode()
```

<a id="sym-797830"></a>

## UDisplayClusterBlueprintLib::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 39 · function

```
ADisplayClusterRootActor * UDisplayClusterBlueprintLib::GetRootActor()
```

AST · строки 39–42

```
41 Возвращает IDisplayCluster::Get().GetGameMgr()->GetRootActor()
```

<a id="sym-797831"></a>

## UDisplayClusterBlueprintLib::GetNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 44 · function

```
FString UDisplayClusterBlueprintLib::GetNodeId()
```

AST · строки 44–47

```
46 Возвращает IDisplayCluster::Get().GetClusterMgr()->GetNodeId()
```

<a id="sym-797832"></a>

## UDisplayClusterBlueprintLib::GetActiveNodeIds

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 49 · function

```
void UDisplayClusterBlueprintLib::GetActiveNodeIds(TArray<FString> & OutNodeIds)
```

AST · строки 49–52

```
51 Вызывает IDisplayCluster::Get().GetClusterMgr()->GetNodeIds(OutNodeIds)
```

<a id="sym-797833"></a>

## UDisplayClusterBlueprintLib::GetActiveNodesAmount

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 54 · function

```
int32 UDisplayClusterBlueprintLib::GetActiveNodesAmount()
```

AST · строки 54–57

```
56 Возвращает IDisplayCluster::Get().GetClusterMgr()->GetNodesAmount()
```

<a id="sym-797834"></a>

## UDisplayClusterBlueprintLib::IsPrimary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 59 · function

```
bool UDisplayClusterBlueprintLib::IsPrimary()
```

AST · строки 59–62

```
61 Возвращает IDisplayCluster::Get().GetClusterMgr()->IsPrimary()
```

<a id="sym-797835"></a>

## UDisplayClusterBlueprintLib::IsSecondary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 64 · function

```
bool UDisplayClusterBlueprintLib::IsSecondary()
```

AST · строки 64–67

```
66 Возвращает IDisplayCluster::Get().GetClusterMgr()->IsSecondary()
```

<a id="sym-797836"></a>

## UDisplayClusterBlueprintLib::IsBackup

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 69 · function

```
bool UDisplayClusterBlueprintLib::IsBackup()
```

AST · строки 69–72

```
71 Возвращает IDisplayCluster::Get().GetClusterMgr()->IsBackup()
```

<a id="sym-797837"></a>

## UDisplayClusterBlueprintLib::HasClusterRole

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 74 · function

```
bool UDisplayClusterBlueprintLib::HasClusterRole(EDisplayClusterNodeRole Role)
```

AST · строки 74–77

```
76 Возвращает IDisplayCluster::Get().GetClusterMgr()->HasClusterRole(Role)
```

<a id="sym-797838"></a>

## UDisplayClusterBlueprintLib::GetClusterRole

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 79 · function

```
EDisplayClusterNodeRole UDisplayClusterBlueprintLib::GetClusterRole()
```

AST · строки 79–82

```
81 Возвращает IDisplayCluster::Get().GetClusterMgr()->GetClusterRole()
```

<a id="sym-797839"></a>

## UDisplayClusterBlueprintLib::AddClusterEventListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 84 · function

```
void UDisplayClusterBlueprintLib::AddClusterEventListener(TScriptInterface<IDisplayClusterClusterEventListener> Listener)
```

AST · строки 84–87

```
86 Вызывает IDisplayCluster::Get().GetClusterMgr()->AddClusterEventListener(Listener)
```

<a id="sym-797840"></a>

## UDisplayClusterBlueprintLib::RemoveClusterEventListener

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 89 · function

```
void UDisplayClusterBlueprintLib::RemoveClusterEventListener(TScriptInterface<IDisplayClusterClusterEventListener> Listener)
```

AST · строки 89–92

```
91 Вызывает IDisplayCluster::Get().GetClusterMgr()->RemoveClusterEventListener(Listener)
```

<a id="sym-797841"></a>

## UDisplayClusterBlueprintLib::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 94 · function

```
void UDisplayClusterBlueprintLib::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

AST · строки 94–97

```
96 Вызывает IDisplayCluster::Get().GetClusterMgr()->EmitClusterEventJson(Event, bPrimaryOnly)
```

<a id="sym-797842"></a>

## UDisplayClusterBlueprintLib::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 99 · function

```
void UDisplayClusterBlueprintLib::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

AST · строки 99–102

```
101 Вызывает IDisplayCluster::Get().GetClusterMgr()->EmitClusterEventBinary(Event, bPrimaryOnly)
```

<a id="sym-797843"></a>

## UDisplayClusterBlueprintLib::SendClusterEventJsonTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 104 · function

```
void UDisplayClusterBlueprintLib::SendClusterEventJsonTo(const FString & Address,const int32 Port,const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

AST · строки 104–115

```
106 Если (Port >= 0 && Port <= 0xffff)
108   Объявляет — const uint16 PortNumber = static_cast<uint16>(Port);
109   Вызывает IDisplayCluster::Get().GetClusterMgr()->SendClusterEventTo(Address, PortNumber, Event, bPrimaryOnly)
111 Иначе
113   Вызывает UE_LOGF(LogDisplayClusterBlueprint, Warning, "Wrong port number: %d", Port)
```

<a id="sym-797844"></a>

## UDisplayClusterBlueprintLib::SendClusterEventBinaryTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 117 · function

```
void UDisplayClusterBlueprintLib::SendClusterEventBinaryTo(const FString & Address,const int32 Port,const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

AST · строки 117–128

```
119 Если (Port >= 0 && Port <= 0xffff)
121   Объявляет — const uint16 PortNumber = static_cast<uint16>(Port);
122   Вызывает IDisplayCluster::Get().GetClusterMgr()->SendClusterEventTo(Address, PortNumber, Event, bPrimaryOnly)
124 Иначе
126   Вызывает UE_LOGF(LogDisplayClusterBlueprint, Warning, "Wrong port number: %d", Port)
```

<a id="sym-797845"></a>

## UDisplayClusterBlueprintLib::CreateLightCard

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 130 · function

```
ADisplayClusterLightCardActor * UDisplayClusterBlueprintLib::CreateLightCard(ADisplayClusterRootActor * RootActor)
```

AST · строки 130–177

```
132 Если (!RootActor)
134   Возвращает nullptr
138 Ветка препроцессора — #if WITH_EDITOR
139   Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateLightCard", "Create Light Card"));
142 Объявляет — const FVector SpawnLocation = RootActor->GetDefaultCamera()->GetComponentLocation();
143 Объявляет — FRotator SpawnRotation = RootActor->GetDefaultCamera()->GetComponentRotation();
144 Обновляет SpawnRotation.Yaw операцией -= с 180.f
146 Объявляет — FActorSpawnParameters SpawnParameters;
147 Записывает в SpawnParameters.bNoFail значение true
148 Записывает в SpawnParameters.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AdjustIfPossibleButAlwaysSpawn
149 Записывает в SpawnParameters.Name значение TEXT("LightCard")
150 Записывает в SpawnParameters.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
151 Записывает в SpawnParameters.OverrideLevel значение RootActor->GetLevel()
153 Объявляет — ADisplayClusterLightCardActor* NewActor = CastChecked<ADisplayClusterLightCardActor>( RootActor->GetWorld()->SpawnActor(ADisplayClusterLightCardActor::StaticClass(), &SpawnLocation, &SpawnRotation, MoveTemp(SpawnParameters)));
157 Записывает в NewActor->Latitude значение 30.0
158 Записывает в NewActor->Longitude значение 180.0
159 Записывает в NewActor->Color значение FLinearColor::Gray
161 Ветка препроцессора — #if WITH_EDITOR
162   Вызывает NewActor->SetActorLabel(NewActor->GetName())
165 Объявляет — FAttachmentTransformRules AttachmentRules(EAttachmentRule::KeepWorld, false);
166 Вызывает NewActor->AttachToActor(RootActor, AttachmentRules)
169 Вызывает NewActor->AddToRootActor(RootActor)
171 Ветка препроцессора — #if WITH_EDITOR
173   Вызывает RootActor->PostEditChange()
176 Возвращает NewActor
```

<a id="sym-797846"></a>

## UDisplayClusterBlueprintLib::DuplicateLightCards

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 179 · function

```
void UDisplayClusterBlueprintLib::DuplicateLightCards(TArray<ADisplayClusterLightCardActor * > OriginalLightcards,TArray<ADisplayClusterLightCardActor * > & OutNewLightCards)
```

AST · строки 179–242

```
181 Ветка препроцессора — #if WITH_EDITOR
182   Объявляет — TMap<UWorld*, FCachedActorLabels> ActorLabelsByWorld;
183   Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateLightCard", "Duplicate Light Cards"));
186 Перебор — for (ADisplayClusterLightCardActor* OriginalLightcard : OriginalLightcards)
188   Если (!OriginalLightcard)
190     Переходит к следующей итерации — continue;
193   Объявляет — ADisplayClusterRootActor* RootActor = OriginalLightcard->GetRootActorOwner();
194   Если (!RootActor)
196     Переходит к следующей итерации — continue;
199   Объявляет — UWorld* World = RootActor->GetWorld();
200   Объявляет — ULevel* Level = World ? World->GetCurrentLevel() : nullptr;
201   Если (!Level)
203     Переходит к следующей итерации — continue;
206   Объявляет — const FName UniqueName = MakeUniqueObjectName(Level, OriginalLightcard->GetClass());
207   Объявляет — ADisplayClusterLightCardActor* NewLightCard = CastChecked<ADisplayClusterLightCardActor>(StaticDuplicateObject(OriginalLightcard, Level, UniqueName));
209   Ветка препроцессора — #if WITH_EDITOR
210     Вызывает Level->AddLoadedActor(NewLightCard)
212     Объявляет — FCachedActorLabels* ActorLabels = ActorLabelsByWorld.Find(World);
213     Если (!ActorLabels)
215       Записывает в ActorLabels значение &ActorLabelsByWorld.Emplace(World, World)
218     Вызывает FActorLabelUtilities::SetActorLabelUnique(NewLightCard, NewLightCard->GetActorLabel(), ActorLabels)
219     Вызывает ActorLabels->Add(NewLightCard->GetActorLabel())
222   Объявляет — FAttachmentTransformRules AttachmentRules(EAttachmentRule::KeepWorld, false);
223   Вызывает NewLightCard->AttachToActor(RootActor, AttachmentRules)
226   Вызывает NewLightCard->AddToRootActor(RootActor)
228   Ветка препроцессора — #if WITH_EDITOR
230     Вызывает RootActor->PostEditChange()
233   Ветка препроцессора — #if WITH_EDITOR
234     Если (GIsEditor)
236       Вызывает GEditor->BroadcastLevelActorAdded(NewLightCard)
240   Вызывает OutNewLightCards.Add(NewLightCard)
```

<a id="sym-797847"></a>

## UDisplayClusterBlueprintLib::FindLightCardsForRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 244 · function

```
void UDisplayClusterBlueprintLib::FindLightCardsForRootActor(const ADisplayClusterRootActor * RootActor,TSet<ADisplayClusterLightCardActor * > & OutLightCards)
```

AST · строки 244–292

```
246 Если (!RootActor)
248   Завершает вызов без значения
251 Объявляет — FDisplayClusterConfigurationICVFX_VisibilityList& RootActorLightCards = RootActor->GetConfigData()->StageSettings.Lightcard.ShowOnlyList;
253 Перебор — for (const TSoftObjectPtr<AActor>& LightCardActor : RootActorLightCards.Actors)
255   Если (!LightCardActor.IsValid() || !LightCardActor->IsA<ADisplayClusterLightCardActor>())
257     Переходит к следующей итерации — continue;
260   Вызывает OutLightCards.Add(Cast<ADisplayClusterLightCardActor>(LightCardActor.Get()))
263 Если (const UWorld* World = RootActor->GetWorld())
265   Цикл — for (TActorIterator<ADisplayClusterLightCardActor> ActorIt(World); ActorIt; ++ActorIt)
267     Если (!IsValid(*ActorIt))
269       Переходит к следующей итерации — continue;
272     Если (ActorIt->GetRootActorOwner() == RootActor)
274       Вызывает OutLightCards.Add(*ActorIt)
276     Иначе
281       Перебор — for (const FActorLayer& ActorLayer : RootActorLightCards.ActorLayers)
283         Если (ActorIt->Layers.Contains(ActorLayer.Name))
285           Вызывает OutLightCards.Add(*ActorIt)
286           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-797848"></a>

## UDisplayClusterBlueprintLib::FindChromakeyCardsForRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Blueprints/DisplayClusterBlueprintLib.cpp, строка 294 · function

```
void UDisplayClusterBlueprintLib::FindChromakeyCardsForRootActor(const ADisplayClusterRootActor * RootActor,TSet<ADisplayClusterChromakeyCardActor * > & OutChromakeyCards)
```

AST · строки 294–350

```
297 Если (!RootActor)
299   Завершает вызов без значения
302 Объявляет — TArray<UDisplayClusterICVFXCameraComponent*> CameraComponents;
303 Вызывает RootActor->GetComponents(CameraComponents)
305 Перебор — for (const UDisplayClusterICVFXCameraComponent* Camera : CameraComponents)
307   Объявляет — const FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings* CameraChromakeyRenderSettings = Camera->GetCameraSettingsICVFX().Chromakey.GetChromakeyRenderSettings(RootActor->GetStageSettings());
308   Объявляет — const FDisplayClusterConfigurationICVFX_VisibilityList* CameraChromakeyShowOnlyList = CameraChromakeyRenderSettings ? &CameraChromakeyRenderSettings->ShowOnlyList : nullptr;
310   Если (CameraChromakeyShowOnlyList)
312     Перебор — for (const TSoftObjectPtr<AActor>& ChromakeyCardActor : CameraChromakeyShowOnlyList->Actors)
314       Если (!ChromakeyCardActor.IsValid() || !ChromakeyCardActor->IsA<ADisplayClusterChromakeyCardActor>())
316         Переходит к следующей итерации — continue;
319       Вызывает OutChromakeyCards.Add(Cast<ADisplayClusterChromakeyCardActor>(ChromakeyCardActor.Get()))
323   Если (const UWorld* World = RootActor->GetWorld())
325     Цикл — for (TActorIterator<ADisplayClusterChromakeyCardActor> ActorIt(World); ActorIt; ++ActorIt)
327       Если (!IsValid(*ActorIt))
329         Переходит к следующей итерации — continue;
332       Если (ActorIt->GetRootActorOwner() == RootActor)
334         Вызывает OutChromakeyCards.Add(*ActorIt)
336       Иначе
336         Если (CameraChromakeyShowOnlyList)
338           Перебор — for (const FActorLayer& ActorLayer : CameraChromakeyShowOnlyList->ActorLayers)
340             Если (ActorIt->Layers.Contains(ActorLayer.Name))
342               Вызывает OutChromakeyCards.Add(*ActorIt)
343               Выходит из ближайшего цикла или switch — break;
```

<a id="sym-797849"></a>

## FDisplayClusterClusterNodeCtrlBase::FDisplayClusterClusterNodeCtrlBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.cpp, строка 17 · function

```
FDisplayClusterClusterNodeCtrlBase::FDisplayClusterClusterNodeCtrlBase(const FString & InControllerName,const FString & InClusterNodeId)
```

AST · строки 17–21

```
18 Инициализирует — : ClusterNodeId(InClusterNodeId) , ControllerName(InControllerName)
20 Пустое тело функции.
```

<a id="sym-797850"></a>

## FDisplayClusterClusterNodeCtrlBase::~FDisplayClusterClusterNodeCtrlBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.cpp, строка 23 · function

```
FDisplayClusterClusterNodeCtrlBase::~FDisplayClusterClusterNodeCtrlBase()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-797851"></a>

## FDisplayClusterClusterNodeCtrlBase::GetService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.cpp, строка 27 · function

```
TWeakPtr<FDisplayClusterService> FDisplayClusterClusterNodeCtrlBase::GetService(const FName & ServiceName) const
```

AST · строки 27–38

```
29 Объявляет — FScopeLock Lock(&RegisteredServicesCS);
31 Объявляет — const TSharedPtr<FDisplayClusterService>* const ServiceFound = RegisteredServices.Find(ServiceName);
32 Если (!ServiceFound)
34   Возвращает nullptr
37 Возвращает ServiceFound->ToWeakPtr()
```

<a id="sym-797852"></a>

## FDisplayClusterClusterNodeCtrlBase::SendClusterEventTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.cpp, строка 40 · function

```
void FDisplayClusterClusterNodeCtrlBase::SendClusterEventTo(const FString & Address,const uint16 Port,const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

AST · строки 40–56

```
42 Объявляет — const bool bIsPrimary = GDisplayCluster->GetClusterMgr()->IsPrimary();
43 Объявляет — const bool bShouldSend = (bPrimaryOnly ? bIsPrimary : true);
45 Если (bShouldSend)
47   Если (TUniquePtr<FDisplayClusterClusterEventsJsonClient> Client = MakeUnique<FDisplayClusterClusterEventsJsonClient>(UE::nDisplay::Network::Configuration::JsonEventsExternalClientName, false))
49     Если (Client->Connect(Address, Port, 1, 0.f))
51       Вызывает Client->EmitClusterEventJson(Event)
52       Вызывает Client->Disconnect()
```

<a id="sym-797853"></a>

## FDisplayClusterClusterNodeCtrlBase::SendClusterEventTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.cpp, строка 58 · function

```
void FDisplayClusterClusterNodeCtrlBase::SendClusterEventTo(const FString & Address,const uint16 Port,const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

AST · строки 58–74

```
60 Объявляет — const bool bIsPrimary = GDisplayCluster->GetClusterMgr()->IsPrimary();
61 Объявляет — const bool bShouldSend = (bPrimaryOnly ? bIsPrimary : true);
63 Если (bShouldSend)
65   Если (TUniquePtr<FDisplayClusterClusterEventsBinaryClient> Client = MakeUnique<FDisplayClusterClusterEventsBinaryClient>(UE::nDisplay::Network::Configuration::BinaryEventsExternalClientName, false))
67     Если (Client->Connect(Address, Port, 1, 0.f))
69       Вызывает Client->EmitClusterEventBinary(Event)
70       Вызывает Client->Disconnect()
```

<a id="sym-797854"></a>

## FDisplayClusterClusterNodeCtrlBase::GetRegisteredServices

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.cpp, строка 76 · function

```
TMap<FName,TSharedPtr<FDisplayClusterService>> FDisplayClusterClusterNodeCtrlBase::GetRegisteredServices()
```

AST · строки 76–80

```
78 Объявляет — FScopeLock Lock(&RegisteredServicesCS);
79 Возвращает RegisteredServices
```

<a id="sym-797855"></a>

## FDisplayClusterClusterNodeCtrlBase::StartServerWithLogs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.cpp, строка 82 · function

```
bool FDisplayClusterClusterNodeCtrlBase::StartServerWithLogs(const TSharedPtr<IDisplayClusterServer> & Server,const FString & Address,const uint16 Port) const
```

AST · строки 82–102

```
84 Если (!Server)
86   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Invalid server instance (nullptr)", *GetControllerName())
87   Возвращает false
90 Объявляет — const bool bResult = Server->Start(Address, Port);
92 Если (bResult)
94   Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Server '%ls' started at [%ls:%u]", *GetControllerName(), *Server->GetName(), *Address, Port)
96 Иначе
98   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Server '%ls' failed to start at [%ls:%u]", *GetControllerName(), *Server->GetName(), *Address, Port)
101 Возвращает bResult
```

<a id="sym-797856"></a>

## FDisplayClusterClusterNodeCtrlBase::StartServerWithLogs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.cpp, строка 104 · function

```
bool FDisplayClusterClusterNodeCtrlBase::StartServerWithLogs(const TSharedPtr<IDisplayClusterServer> & Server,TSharedRef<FDisplayClusterTcpListener> & TcpListener)
```

AST · строки 104–131

```
106 Если (!Server)
108   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Invalid server instance (nullptr)", *GetControllerName())
109   Возвращает false
112 Объявляет — const bool bResult = Server->Start(TcpListener);
114 Если (bResult)
116   Если (TcpListener->IsListening())
118     Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Server '%ls' started at [%ls:%u]", *GetControllerName(), *Server->GetName(), *TcpListener->GetListeningHost(), TcpListener->GetListeningPort())
120   Иначе
122     Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Server '%ls' is awaiting for the listener to start", *GetControllerName(), *Server->GetName())
125 Иначе
127   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Server '%ls' failed to start at [%ls:%u]", *GetControllerName(), *Server->GetName(), *TcpListener->GetListeningHost(), TcpListener->GetListeningPort())
130 Возвращает bResult
```

<a id="sym-797857"></a>

## FDisplayClusterClusterNodeCtrlBase::StartClientWithLogs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.cpp, строка 133 · function

```
bool FDisplayClusterClusterNodeCtrlBase::StartClientWithLogs(IDisplayClusterClient * Client,const FString & Address,const uint16 Port,const uint32 ClientConnTriesAmount,const uint32 ClientConnRetryDelay)
```

AST · строки 133–153

```
135 Если (!Client)
137   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Invalid client instance (nullptr)", *GetControllerName())
138   Возвращает false
141 Объявляет — const bool bResult = Client->Connect(Address, Port, ClientConnTriesAmount, ClientConnRetryDelay);
143 Если (bResult)
145   Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - client '%ls' connected to [%ls:%u]", *GetControllerName(), *Client->GetName(), *Address, Port)
147 Иначе
149   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - client '%ls' couldn't connect to [%ls:%u]", *GetControllerName(), *Client->GetName(), *Address, Port)
152 Возвращает bResult
```

<a id="sym-797858"></a>

## FDisplayClusterClusterNodeCtrlBase::RegisterLocalService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.cpp, строка 155 · function

```
void FDisplayClusterClusterNodeCtrlBase::RegisterLocalService(const FName & ServiceName,const TSharedRef<FDisplayClusterService> & Service)
```

AST · строки 155–161

```
157 Объявляет — FScopeLock Lock(&RegisteredServicesCS);
159 Вызывает checkSlow(!RegisteredServices.Contains(ServiceName))
160 Вызывает RegisteredServices.Emplace(ServiceName, Service)
```

<a id="sym-797859"></a>

## FDisplayClusterClusterNodeCtrlBase::FDisplayClusterClusterNodeCtrlBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.h, строка 26 · prototype

```
FDisplayClusterClusterNodeCtrlBase::FDisplayClusterClusterNodeCtrlBase(const FString & InControllerName,const FString & InClusterNodeId)
```

[Разбор связанной реализации](symbols-0798.md#sym-797849)

<a id="sym-797860"></a>

## FDisplayClusterClusterNodeCtrlBase::~FDisplayClusterClusterNodeCtrlBase

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.h, строка 28 · prototype

```
FDisplayClusterClusterNodeCtrlBase::~FDisplayClusterClusterNodeCtrlBase()
```

[Разбор связанной реализации](symbols-0798.md#sym-797850)

<a id="sym-797861"></a>

## FDisplayClusterClusterNodeCtrlBase::GetNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.h, строка 33 · function

```
FString FDisplayClusterClusterNodeCtrlBase::GetNodeId() const
```

AST · строки 33–36

```
35 Возвращает ClusterNodeId
```

<a id="sym-797862"></a>

## FDisplayClusterClusterNodeCtrlBase::GetControllerName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.h, строка 38 · function

```
FString FDisplayClusterClusterNodeCtrlBase::GetControllerName() const
```

AST · строки 38–41

```
40 Возвращает ControllerName
```

<a id="sym-797863"></a>

## FDisplayClusterClusterNodeCtrlBase::GetService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.h, строка 43 · prototype

```
TWeakPtr<FDisplayClusterService> FDisplayClusterClusterNodeCtrlBase::GetService(const FName & ServiceName) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797851)

<a id="sym-797864"></a>

## FDisplayClusterClusterNodeCtrlBase::SendClusterEventTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.h, строка 45 · prototype

```
void FDisplayClusterClusterNodeCtrlBase::SendClusterEventTo(const FString & Address,const uint16 Port,const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

[Разбор связанной реализации](symbols-0798.md#sym-797852)

<a id="sym-797865"></a>

## FDisplayClusterClusterNodeCtrlBase::SendClusterEventTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.h, строка 46 · prototype

```
void FDisplayClusterClusterNodeCtrlBase::SendClusterEventTo(const FString & Address,const uint16 Port,const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

[Разбор связанной реализации](symbols-0798.md#sym-797853)

<a id="sym-797866"></a>

## FDisplayClusterClusterNodeCtrlBase::GetRegisteredServices

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.h, строка 52 · prototype

```
TMap<FName,TSharedPtr<FDisplayClusterService>> FDisplayClusterClusterNodeCtrlBase::GetRegisteredServices()
```

[Разбор связанной реализации](symbols-0798.md#sym-797854)

Комментарий исходника

```
Provides accesss to the service register for children
```

<a id="sym-797867"></a>

## FDisplayClusterClusterNodeCtrlBase::StartServerWithLogs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.h, строка 55 · prototype

```
bool FDisplayClusterClusterNodeCtrlBase::StartServerWithLogs(const TSharedPtr<IDisplayClusterServer> & Server,const FString & Address,const uint16 Port) const
```

[Разбор связанной реализации](symbols-0798.md#sym-797855)

Комментарий исходника

```
A helper function to start a server with its own connection listener
```

<a id="sym-797868"></a>

## FDisplayClusterClusterNodeCtrlBase::StartServerWithLogs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.h, строка 58 · prototype

```
bool FDisplayClusterClusterNodeCtrlBase::StartServerWithLogs(const TSharedPtr<IDisplayClusterServer> & Server,TSharedRef<FDisplayClusterTcpListener> & TcpListener)
```

[Разбор связанной реализации](symbols-0798.md#sym-797856)

Комментарий исходника

```
A helper function to start a connection listener provided
```

<a id="sym-797869"></a>

## FDisplayClusterClusterNodeCtrlBase::StartClientWithLogs

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.h, строка 61 · prototype

```
bool FDisplayClusterClusterNodeCtrlBase::StartClientWithLogs(IDisplayClusterClient * Client,const FString & Address,const uint16 Port,const uint32 ClientConnTriesAmount,const uint32 ClientConnRetryDelay)
```

[Разбор связанной реализации](symbols-0798.md#sym-797857)

Комментарий исходника

```
A helper function to initialize (connect) a specific client to a specific address
```

<a id="sym-797870"></a>

## FDisplayClusterClusterNodeCtrlBase::RegisterLocalService

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlBase.h, строка 64 · prototype

```
void FDisplayClusterClusterNodeCtrlBase::RegisterLocalService(const FName & ServiceName,const TSharedRef<FDisplayClusterService> & Service)
```

[Разбор связанной реализации](symbols-0798.md#sym-797858)

Комментарий исходника

```
Register local server so it can be reached via API
```

<a id="sym-797871"></a>

## FDisplayClusterClusterNodeCtrlDisabled::FDisplayClusterClusterNodeCtrlDisabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 6 · function

```
FDisplayClusterClusterNodeCtrlDisabled::FDisplayClusterClusterNodeCtrlDisabled()
```

AST · строки 6–9

```
7 Инициализирует — : ControllerName(TEXT("CTRL_OFF"))
8 Пустое тело функции.
```

<a id="sym-797872"></a>

## FDisplayClusterClusterNodeCtrlDisabled::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 15 · function

```
bool FDisplayClusterClusterNodeCtrlDisabled::Initialize()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–18

```
17 Возвращает true
```

<a id="sym-797873"></a>

## FDisplayClusterClusterNodeCtrlDisabled::Shutdown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 20 · function

```
void FDisplayClusterClusterNodeCtrlDisabled::Shutdown()
```

AST · строки 20–23

```
21 Пустое тело функции.
```

<a id="sym-797874"></a>

## FDisplayClusterClusterNodeCtrlDisabled::GetNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 25 · function

```
FString FDisplayClusterClusterNodeCtrlDisabled::GetNodeId() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FString()
```

<a id="sym-797875"></a>

## FDisplayClusterClusterNodeCtrlDisabled::GetControllerName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 30 · function

```
FString FDisplayClusterClusterNodeCtrlDisabled::GetControllerName() const
```

AST · строки 30–33

```
32 Возвращает ControllerName
```

<a id="sym-797876"></a>

## FDisplayClusterClusterNodeCtrlDisabled::SendClusterEventTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 35 · function

```
void FDisplayClusterClusterNodeCtrlDisabled::SendClusterEventTo(const FString & Address,const uint16 Port,const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

AST · строки 35–38

```
36 Пустое тело функции.
```

<a id="sym-797877"></a>

## FDisplayClusterClusterNodeCtrlDisabled::SendClusterEventTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 40 · function

```
void FDisplayClusterClusterNodeCtrlDisabled::SendClusterEventTo(const FString & Address,const uint16 Port,const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

AST · строки 40–43

```
41 Пустое тело функции.
```

<a id="sym-797878"></a>

## FDisplayClusterClusterNodeCtrlDisabled::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 49 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::WaitForGameStart()
```

AST · строки 49–52

```
51 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797879"></a>

## FDisplayClusterClusterNodeCtrlDisabled::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 54 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::WaitForFrameStart()
```

AST · строки 54–57

```
56 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797880"></a>

## FDisplayClusterClusterNodeCtrlDisabled::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 59 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::WaitForFrameEnd()
```

AST · строки 59–62

```
61 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797881"></a>

## FDisplayClusterClusterNodeCtrlDisabled::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 64 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

AST · строки 64–67

```
66 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797882"></a>

## FDisplayClusterClusterNodeCtrlDisabled::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 69 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

AST · строки 69–72

```
71 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797883"></a>

## FDisplayClusterClusterNodeCtrlDisabled::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 74 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

AST · строки 74–79

```
78 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797884"></a>

## FDisplayClusterClusterNodeCtrlDisabled::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 81 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

AST · строки 81–84

```
83 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797885"></a>

## FDisplayClusterClusterNodeCtrlDisabled::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 86 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

AST · строки 86–89

```
88 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797886"></a>

## FDisplayClusterClusterNodeCtrlDisabled::SynchronizeOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 95 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::SynchronizeOnBarrier()
```

AST · строки 95–98

```
97 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797887"></a>

## FDisplayClusterClusterNodeCtrlDisabled::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 104 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

AST · строки 104–107

```
106 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797888"></a>

## FDisplayClusterClusterNodeCtrlDisabled::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 113 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

AST · строки 113–116

```
115 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797889"></a>

## FDisplayClusterClusterNodeCtrlDisabled::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 122 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 122–125

```
124 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797890"></a>

## FDisplayClusterClusterNodeCtrlDisabled::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 127 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::WaitUntilBarrierIsCreated(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 127–130

```
129 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797891"></a>

## FDisplayClusterClusterNodeCtrlDisabled::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 132 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::IsBarrierAvailable(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 132–135

```
134 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797892"></a>

## FDisplayClusterClusterNodeCtrlDisabled::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 137 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::ReleaseBarrier(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 137–140

```
139 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797893"></a>

## FDisplayClusterClusterNodeCtrlDisabled::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 142 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::SyncOnBarrier(const FString & BarrierId,const FString & CallerId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 142–145

```
144 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797894"></a>

## FDisplayClusterClusterNodeCtrlDisabled::SyncOnBarrierWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 147 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::SyncOnBarrierWithData(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 147–150

```
149 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797895"></a>

## FDisplayClusterClusterNodeCtrlDisabled::GatherServicesHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 156 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::GatherServicesHostingInfo(const FNodeServicesHostingInfo & ThisNodeInfo,FClusterServicesHostingInfo & OutHostingInfo)
```

AST · строки 156–159

```
158 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797896"></a>

## FDisplayClusterClusterNodeCtrlDisabled::PostFailureNegotiate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 161 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::PostFailureNegotiate(TArray<uint8> & InOutRecoveryData)
```

AST · строки 161–164

```
163 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797897"></a>

## FDisplayClusterClusterNodeCtrlDisabled::RequestNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.cpp, строка 166 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::RequestNodeDrop(const FString & NodeId,uint8 DropReason)
```

AST · строки 166–169

```
168 Возвращает EDisplayClusterCommResult::NotAllowed
```

<a id="sym-797898"></a>

## FDisplayClusterClusterNodeCtrlDisabled::FDisplayClusterClusterNodeCtrlDisabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 19 · prototype

```
FDisplayClusterClusterNodeCtrlDisabled::FDisplayClusterClusterNodeCtrlDisabled()
```

[Разбор связанной реализации](symbols-0798.md#sym-797871)

<a id="sym-797899"></a>

## FDisplayClusterClusterNodeCtrlDisabled::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 24 · prototype

```
bool FDisplayClusterClusterNodeCtrlDisabled::Initialize()
```

[Разбор связанной реализации](symbols-0798.md#sym-797872)

Комментарий исходника

```
~ Begin IDisplayClusterClusterNodeController
```

<a id="sym-797900"></a>

## FDisplayClusterClusterNodeCtrlDisabled::Shutdown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 25 · prototype

```
void FDisplayClusterClusterNodeCtrlDisabled::Shutdown()
```

[Разбор связанной реализации](symbols-0798.md#sym-797873)

<a id="sym-797901"></a>

## FDisplayClusterClusterNodeCtrlDisabled::GetNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 26 · prototype

```
FString FDisplayClusterClusterNodeCtrlDisabled::GetNodeId() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797874)

<a id="sym-797902"></a>

## FDisplayClusterClusterNodeCtrlDisabled::GetControllerName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 27 · prototype

```
FString FDisplayClusterClusterNodeCtrlDisabled::GetControllerName() const
```

[Разбор связанной реализации](symbols-0798.md#sym-797875)

<a id="sym-797903"></a>

## FDisplayClusterClusterNodeCtrlDisabled::SendClusterEventTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 28 · prototype

```
void FDisplayClusterClusterNodeCtrlDisabled::SendClusterEventTo(const FString & Address,const uint16 Port,const FDisplayClusterClusterEventBinary & Event,bool bPrimaryOnly)
```

[Разбор связанной реализации](symbols-0798.md#sym-797876)

<a id="sym-797904"></a>

## FDisplayClusterClusterNodeCtrlDisabled::SendClusterEventTo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 29 · prototype

```
void FDisplayClusterClusterNodeCtrlDisabled::SendClusterEventTo(const FString & Address,const uint16 Port,const FDisplayClusterClusterEventJson & Event,bool bPrimaryOnly)
```

[Разбор связанной реализации](symbols-0798.md#sym-797877)

<a id="sym-797905"></a>

## FDisplayClusterClusterNodeCtrlDisabled::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 35 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::WaitForGameStart()
```

[Разбор связанной реализации](symbols-0798.md#sym-797878)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolClusterSync
```

<a id="sym-797906"></a>

## FDisplayClusterClusterNodeCtrlDisabled::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 36 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::WaitForFrameStart()
```

[Разбор связанной реализации](symbols-0798.md#sym-797879)

<a id="sym-797907"></a>

## FDisplayClusterClusterNodeCtrlDisabled::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 37 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::WaitForFrameEnd()
```

[Разбор связанной реализации](symbols-0798.md#sym-797880)

<a id="sym-797908"></a>

## FDisplayClusterClusterNodeCtrlDisabled::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 38 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

[Разбор связанной реализации](symbols-0798.md#sym-797881)

<a id="sym-797909"></a>

## FDisplayClusterClusterNodeCtrlDisabled::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 39 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797882)

<a id="sym-797910"></a>

## FDisplayClusterClusterNodeCtrlDisabled::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 40 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

[Разбор связанной реализации](symbols-0798.md#sym-797883)

<a id="sym-797911"></a>

## FDisplayClusterClusterNodeCtrlDisabled::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 41 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797884)

<a id="sym-797912"></a>

## FDisplayClusterClusterNodeCtrlDisabled::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 42 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797885)

<a id="sym-797913"></a>

## FDisplayClusterClusterNodeCtrlDisabled::SynchronizeOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 48 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::SynchronizeOnBarrier()
```

[Разбор связанной реализации](symbols-0798.md#sym-797886)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolRenderSync
```

<a id="sym-797914"></a>

## FDisplayClusterClusterNodeCtrlDisabled::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 54 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

[Разбор связанной реализации](symbols-0798.md#sym-797887)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolEventsJson
```

<a id="sym-797915"></a>

## FDisplayClusterClusterNodeCtrlDisabled::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 60 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

[Разбор связанной реализации](symbols-0798.md#sym-797888)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolEventsBinary
```

<a id="sym-797916"></a>

## FDisplayClusterClusterNodeCtrlDisabled::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 66 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0798.md#sym-797889)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolGenericBarrier
```

<a id="sym-797917"></a>

## FDisplayClusterClusterNodeCtrlDisabled::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 67 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::WaitUntilBarrierIsCreated(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0798.md#sym-797890)

<a id="sym-797918"></a>

## FDisplayClusterClusterNodeCtrlDisabled::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 68 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::IsBarrierAvailable(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0798.md#sym-797891)

<a id="sym-797919"></a>

## FDisplayClusterClusterNodeCtrlDisabled::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 69 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::ReleaseBarrier(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0798.md#sym-797892)

<a id="sym-797920"></a>

## FDisplayClusterClusterNodeCtrlDisabled::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 70 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::SyncOnBarrier(const FString & BarrierId,const FString & CallerId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0798.md#sym-797893)

<a id="sym-797921"></a>

## FDisplayClusterClusterNodeCtrlDisabled::SyncOnBarrierWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 71 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::SyncOnBarrierWithData(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0798.md#sym-797894)

<a id="sym-797922"></a>

## FDisplayClusterClusterNodeCtrlDisabled::GatherServicesHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 77 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::GatherServicesHostingInfo(const FNodeServicesHostingInfo & ThisNodeInfo,FClusterServicesHostingInfo & OutHostingInfo)
```

[Разбор связанной реализации](symbols-0798.md#sym-797895)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolInternalComm
```

<a id="sym-797923"></a>

## FDisplayClusterClusterNodeCtrlDisabled::PostFailureNegotiate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 78 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::PostFailureNegotiate(TArray<uint8> & InOutRecoveryData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797896)

<a id="sym-797924"></a>

## FDisplayClusterClusterNodeCtrlDisabled::RequestNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlDisabled.h, строка 79 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlDisabled::RequestNodeDrop(const FString & NodeId,uint8 DropReason)
```

[Разбор связанной реализации](symbols-0798.md#sym-797897)

<a id="sym-797925"></a>

## FDisplayClusterClusterNodeCtrlEditor::FDisplayClusterClusterNodeCtrlEditor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 20 · function

```
FDisplayClusterClusterNodeCtrlEditor::FDisplayClusterClusterNodeCtrlEditor()
```

AST · строки 20–23

```
21 Инициализирует — : FDisplayClusterClusterNodeCtrlBase(TEXT("CTRL_ED"), TEXT("Node_Editor"))
22 Пустое тело функции.
```

<a id="sym-797926"></a>

## FDisplayClusterClusterNodeCtrlEditor::~FDisplayClusterClusterNodeCtrlEditor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 25 · function

```
FDisplayClusterClusterNodeCtrlEditor::~FDisplayClusterClusterNodeCtrlEditor()
```

Передаёт управление ShutdownImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–30

```
29 Вызывает ShutdownImpl()
```

<a id="sym-797927"></a>

## FDisplayClusterClusterNodeCtrlEditor::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 32 · function

```
bool FDisplayClusterClusterNodeCtrlEditor::Initialize()
```

AST · строки 32–54

```
34 Объявляет — const bool bBaseInitialized = FDisplayClusterClusterNodeCtrlBase::Initialize();
35 Если (!bBaseInitialized)
37   Вызывает UE_LOGF(LogDisplayClusterCluster, Warning, "%ls - Couldn't initialize base controller internals", *GetControllerName())
41 Если (!InitializeServers())
43   Вызывает UE_LOGF(LogDisplayClusterCluster, Warning, "%ls - Couldn't initialize internal servers", *GetControllerName())
47 Если (!StartServers())
49   Вызывает UE_LOGF(LogDisplayClusterCluster, Warning, "%ls - An error occurred while starting internal servers", *GetControllerName())
53 Возвращает true
```

<a id="sym-797928"></a>

## FDisplayClusterClusterNodeCtrlEditor::Shutdown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 56 · function

```
void FDisplayClusterClusterNodeCtrlEditor::Shutdown()
```

AST · строки 56–60

```
58 Вызывает ShutdownImpl()
59 Вызывает FDisplayClusterClusterNodeCtrlBase::Shutdown()
```

<a id="sym-797929"></a>

## FDisplayClusterClusterNodeCtrlEditor::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 66 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::WaitForGameStart()
```

AST · строки 66–70

```
69 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797930"></a>

## FDisplayClusterClusterNodeCtrlEditor::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 72 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::WaitForFrameStart()
```

AST · строки 72–76

```
75 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797931"></a>

## FDisplayClusterClusterNodeCtrlEditor::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 78 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::WaitForFrameEnd()
```

AST · строки 78–82

```
81 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797932"></a>

## FDisplayClusterClusterNodeCtrlEditor::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 84 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

AST · строки 84–97

```
86 Объявляет — IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr();
87 Если (!ClusterMgr)
89   Вызывает UE_LOGF(LogDisplayClusterCluster, Warning, "%ls - wrong cluster manager object", *GetControllerName())
90   Возвращает EDisplayClusterCommResult::InternalError
93 Вызывает ClusterMgr->CacheTimeData()
94 Вызывает ClusterMgr->ExportTimeData(OutDeltaTime, OutGameTime, OutFrameTime)
96 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797933"></a>

## FDisplayClusterClusterNodeCtrlEditor::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 99 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

AST · строки 99–103

```
102 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797934"></a>

## FDisplayClusterClusterNodeCtrlEditor::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 105 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

AST · строки 105–115

```
107 Если (IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr())
109   Вызывает ClusterMgr->CacheEvents()
110   Вызывает ClusterMgr->ExportEventsData(OutJsonEvents, OutBinaryEvents)
111   Возвращает EDisplayClusterCommResult::Ok
114 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-797935"></a>

## FDisplayClusterClusterNodeCtrlEditor::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 117 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

AST · строки 117–121

```
120 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797936"></a>

## FDisplayClusterClusterNodeCtrlEditor::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 123 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

AST · строки 123–127

```
126 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797937"></a>

## FDisplayClusterClusterNodeCtrlEditor::SynchronizeOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 133 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::SynchronizeOnBarrier()
```

AST · строки 133–137

```
136 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797938"></a>

## FDisplayClusterClusterNodeCtrlEditor::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 143 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

AST · строки 143–147

```
146 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797939"></a>

## FDisplayClusterClusterNodeCtrlEditor::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 153 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

AST · строки 153–157

```
156 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797940"></a>

## FDisplayClusterClusterNodeCtrlEditor::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 163 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 163–167

```
166 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797941"></a>

## FDisplayClusterClusterNodeCtrlEditor::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 169 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::WaitUntilBarrierIsCreated(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 169–173

```
172 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797942"></a>

## FDisplayClusterClusterNodeCtrlEditor::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 175 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::IsBarrierAvailable(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 175–179

```
178 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797943"></a>

## FDisplayClusterClusterNodeCtrlEditor::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 181 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::ReleaseBarrier(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 181–185

```
184 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797944"></a>

## FDisplayClusterClusterNodeCtrlEditor::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 187 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::SyncOnBarrier(const FString & BarrierId,const FString & CallerId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 187–191

```
190 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797945"></a>

## FDisplayClusterClusterNodeCtrlEditor::SyncOnBarrierWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 193 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::SyncOnBarrierWithData(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 193–197

```
196 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797946"></a>

## FDisplayClusterClusterNodeCtrlEditor::GatherServicesHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 202 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::GatherServicesHostingInfo(const FNodeServicesHostingInfo & ThisNodeInfo,FClusterServicesHostingInfo & OutHostingInfo)
```

AST · строки 202–206

```
205 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797947"></a>

## FDisplayClusterClusterNodeCtrlEditor::PostFailureNegotiate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 208 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::PostFailureNegotiate(TArray<uint8> & InOutRecoveryData)
```

AST · строки 208–212

```
211 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797948"></a>

## FDisplayClusterClusterNodeCtrlEditor::RequestNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 214 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::RequestNodeDrop(const FString & NodeId,uint8 DropReason)
```

AST · строки 214–218

```
217 Возвращает EDisplayClusterCommResult::Ok
```

<a id="sym-797949"></a>

## FDisplayClusterClusterNodeCtrlEditor::InitializeServers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 224 · function

```
bool FDisplayClusterClusterNodeCtrlEditor::InitializeServers()
```

AST · строки 224–233

```
226 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Initializing servers...", *GetControllerName())
229 Записывает в ClusterEventsJsonServer значение MakeShared<FDisplayClusterClusterEventsJsonService> (UE::nDisplay::Network::Configuration::JsonEventsExternalServerName)
230 Записывает в ClusterEventsBinaryServer значение MakeShared<FDisplayClusterClusterEventsBinaryService>(UE::nDisplay::Network::Configuration::BinaryEventsExternalServerName)
232 Возвращает true
```

<a id="sym-797950"></a>

## FDisplayClusterClusterNodeCtrlEditor::StartServers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 235 · function

```
bool FDisplayClusterClusterNodeCtrlEditor::StartServers()
```

AST · строки 235–267

```
237 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Starting servers...", *GetControllerName())
240 Объявляет — const UDisplayClusterConfigurationData* ConfigData = GDisplayCluster->GetPrivateConfigMgr()->GetConfig();
241 Если (!ConfigData)
243   Вызывает UE_LOGF(LogDisplayClusterCluster, Warning, "%ls - Couldn't get configuration data", *GetControllerName())
244   Возвращает false
248 Объявляет — const UDisplayClusterConfigurationClusterNode* const PrimaryNodeCfg = ConfigData->GetPrimaryNode();
249 Если (!PrimaryNodeCfg)
251   Вызывает UE_LOGF(LogDisplayClusterCluster, Warning, "%ls - No P-node configuration was found", *GetControllerName())
252   Возвращает false
256 Объявляет — const FString HostForPie("127.0.0.1");
257 Объявляет — const FDisplayClusterConfigurationPrimaryNodePorts& Ports = ConfigData->Cluster->PrimaryNode.Ports;
259 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Listening at `%ls` to port_cej=%u, port_ceb=%u", *GetControllerName(), *HostForPie, Ports.ClusterEventsJson, Ports.ClusterEventsBinary)
263 Объявляет — const bool bCEJServerStarted = StartServerWithLogs(ClusterEventsJsonServer, HostForPie, Ports.ClusterEventsJson);
264 Объявляет — const bool bCEBServerStarted = StartServerWithLogs(ClusterEventsBinaryServer, HostForPie, Ports.ClusterEventsBinary);
266 Возвращает bCEJServerStarted && bCEBServerStarted
```

<a id="sym-797951"></a>

## FDisplayClusterClusterNodeCtrlEditor::StopServers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 269 · function

```
void FDisplayClusterClusterNodeCtrlEditor::StopServers()
```

AST · строки 269–273

```
271 Вызывает ClusterEventsJsonServer->Shutdown()
272 Вызывает ClusterEventsBinaryServer->Shutdown()
```

<a id="sym-797952"></a>

## FDisplayClusterClusterNodeCtrlEditor::ShutdownImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.cpp, строка 275 · function

```
void FDisplayClusterClusterNodeCtrlEditor::ShutdownImpl()
```

AST · строки 275–280

```
277 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Shutting down...", *GetControllerName())
279 Вызывает StopServers()
```

<a id="sym-797953"></a>

## FDisplayClusterClusterNodeCtrlEditor::FDisplayClusterClusterNodeCtrlEditor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 24 · prototype

```
FDisplayClusterClusterNodeCtrlEditor::FDisplayClusterClusterNodeCtrlEditor()
```

[Разбор связанной реализации](symbols-0798.md#sym-797925)

<a id="sym-797954"></a>

## FDisplayClusterClusterNodeCtrlEditor::~FDisplayClusterClusterNodeCtrlEditor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 25 · prototype

```
FDisplayClusterClusterNodeCtrlEditor::~FDisplayClusterClusterNodeCtrlEditor()
```

[Разбор связанной реализации](symbols-0798.md#sym-797926)

<a id="sym-797955"></a>

## FDisplayClusterClusterNodeCtrlEditor::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 30 · prototype

```
bool FDisplayClusterClusterNodeCtrlEditor::Initialize()
```

[Разбор связанной реализации](symbols-0798.md#sym-797927)

Комментарий исходника

```
~ Begin IDisplayClusterClusterNodeController
```

<a id="sym-797956"></a>

## FDisplayClusterClusterNodeCtrlEditor::Shutdown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 31 · prototype

```
void FDisplayClusterClusterNodeCtrlEditor::Shutdown()
```

[Разбор связанной реализации](symbols-0798.md#sym-797928)

<a id="sym-797957"></a>

## FDisplayClusterClusterNodeCtrlEditor::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 37 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::WaitForGameStart()
```

[Разбор связанной реализации](symbols-0798.md#sym-797929)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolClusterSync
```

<a id="sym-797958"></a>

## FDisplayClusterClusterNodeCtrlEditor::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 38 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::WaitForFrameStart()
```

[Разбор связанной реализации](symbols-0798.md#sym-797930)

<a id="sym-797959"></a>

## FDisplayClusterClusterNodeCtrlEditor::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 39 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::WaitForFrameEnd()
```

[Разбор связанной реализации](symbols-0798.md#sym-797931)

<a id="sym-797960"></a>

## FDisplayClusterClusterNodeCtrlEditor::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 40 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

[Разбор связанной реализации](symbols-0798.md#sym-797932)

<a id="sym-797961"></a>

## FDisplayClusterClusterNodeCtrlEditor::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 41 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797933)

<a id="sym-797962"></a>

## FDisplayClusterClusterNodeCtrlEditor::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 42 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

[Разбор связанной реализации](symbols-0798.md#sym-797934)

<a id="sym-797963"></a>

## FDisplayClusterClusterNodeCtrlEditor::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 43 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797935)

<a id="sym-797964"></a>

## FDisplayClusterClusterNodeCtrlEditor::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 44 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797936)

<a id="sym-797965"></a>

## FDisplayClusterClusterNodeCtrlEditor::SynchronizeOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 50 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::SynchronizeOnBarrier()
```

[Разбор связанной реализации](symbols-0798.md#sym-797937)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolRenderSync
```

<a id="sym-797966"></a>

## FDisplayClusterClusterNodeCtrlEditor::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 56 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

[Разбор связанной реализации](symbols-0798.md#sym-797938)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolEventsJson
```

<a id="sym-797967"></a>

## FDisplayClusterClusterNodeCtrlEditor::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 62 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

[Разбор связанной реализации](symbols-0798.md#sym-797939)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolEventsBinary
```

<a id="sym-797968"></a>

## FDisplayClusterClusterNodeCtrlEditor::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 68 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0798.md#sym-797940)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolGenericBarrier
```

<a id="sym-797969"></a>

## FDisplayClusterClusterNodeCtrlEditor::WaitUntilBarrierIsCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 69 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::WaitUntilBarrierIsCreated(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0798.md#sym-797941)

<a id="sym-797970"></a>

## FDisplayClusterClusterNodeCtrlEditor::IsBarrierAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 70 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::IsBarrierAvailable(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0798.md#sym-797942)

<a id="sym-797971"></a>

## FDisplayClusterClusterNodeCtrlEditor::ReleaseBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 71 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::ReleaseBarrier(const FString & BarrierId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0798.md#sym-797943)

<a id="sym-797972"></a>

## FDisplayClusterClusterNodeCtrlEditor::SyncOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 72 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::SyncOnBarrier(const FString & BarrierId,const FString & CallerId,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0798.md#sym-797944)

<a id="sym-797973"></a>

## FDisplayClusterClusterNodeCtrlEditor::SyncOnBarrierWithData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 73 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::SyncOnBarrierWithData(const FString & BarrierId,const FString & CallerId,const TArray<uint8> & RequestData,TArray<uint8> & OutResponseData,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

[Разбор связанной реализации](symbols-0798.md#sym-797945)

<a id="sym-797974"></a>

## FDisplayClusterClusterNodeCtrlEditor::GatherServicesHostingInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 79 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::GatherServicesHostingInfo(const FNodeServicesHostingInfo & ThisNodeInfo,FClusterServicesHostingInfo & OutHostingInfo)
```

[Разбор связанной реализации](symbols-0798.md#sym-797946)

Комментарий исходника

```
~ Begin IDisplayClusterProtocolInternalComm
```

<a id="sym-797975"></a>

## FDisplayClusterClusterNodeCtrlEditor::PostFailureNegotiate

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 80 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::PostFailureNegotiate(TArray<uint8> & InOutRecoveryData)
```

[Разбор связанной реализации](symbols-0798.md#sym-797947)

<a id="sym-797976"></a>

## FDisplayClusterClusterNodeCtrlEditor::RequestNodeDrop

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 81 · prototype

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlEditor::RequestNodeDrop(const FString & NodeId,uint8 DropReason)
```

[Разбор связанной реализации](symbols-0798.md#sym-797948)

<a id="sym-797977"></a>

## FDisplayClusterClusterNodeCtrlEditor::InitializeServers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 87 · prototype

```
bool FDisplayClusterClusterNodeCtrlEditor::InitializeServers()
```

[Разбор связанной реализации](symbols-0798.md#sym-797949)

Комментарий исходника

```
Auxiliary function that initializes all the internal servers
```

<a id="sym-797978"></a>

## FDisplayClusterClusterNodeCtrlEditor::StartServers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 90 · prototype

```
bool FDisplayClusterClusterNodeCtrlEditor::StartServers()
```

[Разбор связанной реализации](symbols-0798.md#sym-797950)

Комментарий исходника

```
Auxiliary function that starts all the internal servers
```

<a id="sym-797979"></a>

## FDisplayClusterClusterNodeCtrlEditor::StopServers

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 93 · prototype

```
void FDisplayClusterClusterNodeCtrlEditor::StopServers()
```

[Разбор связанной реализации](symbols-0798.md#sym-797951)

Комментарий исходника

```
Auxiliary function that stops all the internal servers
```

<a id="sym-797980"></a>

## FDisplayClusterClusterNodeCtrlEditor::ShutdownImpl

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlEditor.h, строка 96 · prototype

```
void FDisplayClusterClusterNodeCtrlEditor::ShutdownImpl()
```

[Разбор связанной реализации](symbols-0798.md#sym-797952)

Комментарий исходника

```
Non-virtual implementation of 'Shutdown' to prevent any potential issues when called from destrcutor
```

<a id="sym-797981"></a>

## FDisplayClusterClusterNodeCtrlMain::FDisplayClusterClusterNodeCtrlMain

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 37 · function

```
FDisplayClusterClusterNodeCtrlMain::FDisplayClusterClusterNodeCtrlMain(const FString & InClusterNodeId)
```

AST · строки 37–51

```
38 Инициализирует — : FDisplayClusterClusterNodeCtrlBase(TEXT("CTRL_CLSTR"), InClusterNodeId) , TcpListener(MakeShared<FDisplayClusterTcpListener>(true, FString("nDisplay-TCP-listener"))) , InternalServiceNames { UE::nDisplay::Network::Configuration::ClusterSyncServerName, UE::nDisplay::Network::Configuration::RenderSyncServerName, UE::nDisplay::Network::Configuration::GenericBarrierServerName, UE::nDisplay::Network::Configuration::JsonEventsServerName, UE::nDisplay::Network::Configuration::BinaryEventsServerName, UE::nDisplay::Network::Configuration::InternalCommServerName } , ExternalServiceNames { UE::nDisplay::Network::Configuration::BinaryEventsExternalServerName, UE::nDisplay::Network::Configuration::JsonEventsExternalServerName }
50 Пустое тело функции.
```

<a id="sym-797982"></a>

## FDisplayClusterClusterNodeCtrlMain::~FDisplayClusterClusterNodeCtrlMain

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 53 · function

```
FDisplayClusterClusterNodeCtrlMain::~FDisplayClusterClusterNodeCtrlMain()
```

Передаёт управление ShutdownImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–58

```
57 Вызывает ShutdownImpl()
```

<a id="sym-797983"></a>

## FDisplayClusterClusterNodeCtrlMain::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 60 · function

```
bool FDisplayClusterClusterNodeCtrlMain::Initialize()
```

AST · строки 60–165

```
63 Если (!FDisplayClusterClusterNodeCtrlBase::Initialize())
65   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Couldn't initialize base controller internals", *GetControllerName())
66   Возвращает false
70 Если (!InitializeServers())
72   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Couldn't initialize node servers", *GetControllerName())
73   Возвращает false
77 Если (!InitializeClients())
79   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Couldn't initialize node clients", *GetControllerName())
80   Возвращает false
84 Объявляет — const IPDisplayClusterConfigManager* const ConfigMgr = GDisplayCluster->GetPrivateConfigMgr();
85 Если (!ConfigMgr)
87   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Couldn't get configuration manager", *GetControllerName())
88   Возвращает false
92 Объявляет — const UDisplayClusterConfigurationData* const ConfigData = ConfigMgr->GetConfig();
93 Если (!ConfigData)
95   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Couldn't get configuration data", *GetControllerName())
96   Возвращает false
100 Объявляет — const FString NodeId = GetNodeId();
101 Если (NodeId.IsEmpty())
103   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Invalid cluster node ID", *GetControllerName())
104   Возвращает false
108 Объявляет — const UDisplayClusterConfigurationClusterNode* const ConfigNode = ConfigData->GetNode(NodeId);
109 Если (!ConfigNode)
111   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - Couldn't obtain any configuration for node '%ls'", *GetControllerName(), *NodeId)
112   Возвращает false
116 Если (!StartServersInternal(ConfigData, ConfigNode))
118   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - An error occurred while starting internal servers", *GetControllerName())
119   Возвращает false
123 Объявляет — const bool bIsPrimary = GDisplayCluster->GetPrivateClusterMgr()->IsPrimary();
124 Если (bIsPrimary)
126   Если (!StartServersExternal(ConfigData, ConfigNode))
128     Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - An error occurred while starting external servers", *GetControllerName())
129     Возвращает false
134 Объявляет — const bool bClientsStarted = StartClients();
135 Если (!bClientsStarted)
137   Вызывает UE_LOGF(LogDisplayClusterCluster, Error, "%ls - An error occurred during clients start", *GetControllerName())
138   Возвращает false
144 Вызывает WaitForGameStart()
147 Если (!bIsPrimary)
151   Записывает в bExternalServersRunning значение StartServersExternal(ConfigData, ConfigNode)
152   Если (!bExternalServersRunning)
155     Вызывает StopServersExternal()
159 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - In-cluster connections have been established", *GetControllerName())
162 Вызывает SubscribeToEvents()
164 Возвращает true
```

<a id="sym-797984"></a>

## FDisplayClusterClusterNodeCtrlMain::Shutdown

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 167 · function

```
void FDisplayClusterClusterNodeCtrlMain::Shutdown()
```

AST · строки 167–171

```
169 Вызывает ShutdownImpl()
170 Вызывает FDisplayClusterClusterNodeCtrlBase::Shutdown()
```

<a id="sym-797985"></a>

## FDisplayClusterClusterNodeCtrlMain::GetInternalServiceNames

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 173 · function

```
TSet<FName> FDisplayClusterClusterNodeCtrlMain::GetInternalServiceNames() const
```

AST · строки 173–176

```
175 Возвращает InternalServiceNames
```

<a id="sym-797986"></a>

## FDisplayClusterClusterNodeCtrlMain::InitializeGeneralPurposeBarrierClients

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 178 · function

```
int32 FDisplayClusterClusterNodeCtrlMain::InitializeGeneralPurposeBarrierClients()
```

AST · строки 178–199

```
180 Объявляет — FScopeLock Lock(&GPBClientsCS);
183 Объявляет — TSharedRef<FNodeGeneralPurposeBarrierClientSet> NewSet = MakeShared<FNodeGeneralPurposeBarrierClientSet>();
184 Если (!NewSet->Initialize(HostingInfo))
186   Возвращает INDEX_NONE
190 Объявляет — const int32 NewClientSetId = GPBClientSetCounter++;
193 Вызывает GPBClients.Emplace(NewClientSetId, MoveTemp(NewSet))
195 Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Allocated GPB clients set '%d'", *GetControllerName(), NewClientSetId)
198 Возвращает NewClientSetId
```

<a id="sym-797987"></a>

## FDisplayClusterClusterNodeCtrlMain::ReleaseGeneralPurposeBarrierClients

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 201 · function

```
void FDisplayClusterClusterNodeCtrlMain::ReleaseGeneralPurposeBarrierClients(int32 ClientSetId)
```

AST · строки 201–209

```
203 Если (ClientSetId != INDEX_NONE)
205   Объявляет — FScopeLock Lock(&GPBClientsCS);
206   Вызывает UE_LOGF(LogDisplayClusterCluster, Log, "%ls - Releasing GPB clients set '%d'", *GetControllerName(), ClientSetId)
207   Вызывает GPBClients.Remove(ClientSetId)
```

<a id="sym-797988"></a>

## FDisplayClusterClusterNodeCtrlMain::DropClusterNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 211 · function

```
bool FDisplayClusterClusterNodeCtrlMain::DropClusterNode(const FString & NodeId)
```

AST · строки 211–233

```
214 Перебор — for (const FName& ServiceName : InternalServiceNames)
216   Если (TSharedPtr<FDisplayClusterService> Service = GetService(ServiceName).Pin())
218     Вызывает Service->KillSession(NodeId)
220   Иначе
222     Вызывает UE_LOGF(LogDisplayClusterCluster, Warning, "%ls - Service '%ls' is not running, couldn't find the server", *GetControllerName(), *ServiceName.ToString())
228 Объявляет — FScopeLock Lock(&ClientsCS);
229 Вызывает Clients.Remove(*NodeId)
232 Возвращает true
```

<a id="sym-797989"></a>

## FDisplayClusterClusterNodeCtrlMain::WaitForGameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 239 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::WaitForGameStart()
```

AST · строки 239–247

```
241 Если (const TSharedPtr<FNodeClientSet>& ClientSet = GetActiveClientSet())
243   Возвращает ClientSet->ClusterSyncClient->WaitForGameStart()
246 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-797990"></a>

## FDisplayClusterClusterNodeCtrlMain::WaitForFrameStart

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 249 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::WaitForFrameStart()
```

AST · строки 249–257

```
251 Если (const TSharedPtr<FNodeClientSet>& ClientSet = GetActiveClientSet())
253   Возвращает ClientSet->ClusterSyncClient->WaitForFrameStart()
256 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-797991"></a>

## FDisplayClusterClusterNodeCtrlMain::WaitForFrameEnd

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 259 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::WaitForFrameEnd()
```

AST · строки 259–267

```
261 Если (const TSharedPtr<FNodeClientSet>& ClientSet = GetActiveClientSet())
263   Возвращает ClientSet->ClusterSyncClient->WaitForFrameEnd()
266 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-797992"></a>

## FDisplayClusterClusterNodeCtrlMain::GetTimeData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 269 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::GetTimeData(double & OutDeltaTime,double & OutGameTime,TOptional<FQualifiedFrameTime> & OutFrameTime)
```

AST · строки 269–288

```
271 Объявляет — IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr();
273 Если (ClusterMgr->IsPrimary())
277   Возвращает FDisplayClusterCommRequestHandlerLocal::Get().GetTimeData(OutDeltaTime, OutGameTime, OutFrameTime)
279 Иначе
281   Если (const TSharedPtr<FNodeClientSet>& ClientSet = GetActiveClientSet())
283     Возвращает ClientSet->ClusterSyncClient->GetTimeData(OutDeltaTime, OutGameTime, OutFrameTime)
287 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-797993"></a>

## FDisplayClusterClusterNodeCtrlMain::GetObjectsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 290 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::GetObjectsData(EDisplayClusterSyncGroup InSyncGroup,TMap<FString,TArray<uint8>> & OutObjectsData)
```

AST · строки 290–309

```
292 Объявляет — IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr();
294 Если (ClusterMgr->IsPrimary())
298   Возвращает FDisplayClusterCommRequestHandlerLocal::Get().GetObjectsData(InSyncGroup, OutObjectsData)
300 Иначе
302   Если (const TSharedPtr<FNodeClientSet>& ClientSet = GetActiveClientSet())
304     Возвращает ClientSet->ClusterSyncClient->GetObjectsData(InSyncGroup, OutObjectsData)
308 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-797994"></a>

## FDisplayClusterClusterNodeCtrlMain::GetEventsData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 311 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::GetEventsData(TArray<TSharedPtr<FDisplayClusterClusterEventJson>> & OutJsonEvents,TArray<TSharedPtr<FDisplayClusterClusterEventBinary>> & OutBinaryEvents)
```

AST · строки 311–330

```
313 Объявляет — IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr();
315 Если (ClusterMgr->IsPrimary())
319   Возвращает FDisplayClusterCommRequestHandlerLocal::Get().GetEventsData(OutJsonEvents, OutBinaryEvents)
321 Иначе
323   Если (const TSharedPtr<FNodeClientSet>& ClientSet = GetActiveClientSet())
325     Возвращает ClientSet->ClusterSyncClient->GetEventsData(OutJsonEvents, OutBinaryEvents)
329 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-797995"></a>

## FDisplayClusterClusterNodeCtrlMain::GetNativeInputData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 332 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::GetNativeInputData(TMap<FString,TArray<uint8>> & OutNativeInputData)
```

AST · строки 332–351

```
334 Объявляет — IPDisplayClusterClusterManager* const ClusterMgr = GDisplayCluster->GetPrivateClusterMgr();
336 Если (ClusterMgr->IsPrimary())
340   Возвращает FDisplayClusterCommRequestHandlerLocal::Get().GetNativeInputData(OutNativeInputData)
342 Иначе
344   Если (const TSharedPtr<FNodeClientSet>& ClientSet = GetActiveClientSet())
346     Возвращает ClientSet->ClusterSyncClient->GetNativeInputData(OutNativeInputData)
350 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-797996"></a>

## FDisplayClusterClusterNodeCtrlMain::PropagateStatesData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 353 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::PropagateStatesData(const TArray<uint8> & InLocalStatesData,TArray<uint8> & OutClusterStatesData)
```

AST · строки 353–361

```
355 Если (const TSharedPtr<FNodeClientSet>& ClientSet = GetActiveClientSet())
357   Возвращает ClientSet->ClusterSyncClient->PropagateStatesData(InLocalStatesData, OutClusterStatesData)
360 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-797997"></a>

## FDisplayClusterClusterNodeCtrlMain::SynchronizeOnBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 367 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::SynchronizeOnBarrier()
```

AST · строки 367–375

```
369 Если (const TSharedPtr<FNodeClientSet>& ClientSet = GetActiveClientSet())
371   Возвращает ClientSet->RenderSyncClient->SynchronizeOnBarrier()
374 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-797998"></a>

## FDisplayClusterClusterNodeCtrlMain::EmitClusterEventJson

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 381 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::EmitClusterEventJson(const FDisplayClusterClusterEventJson & Event)
```

AST · строки 381–389

```
383 Если (const TSharedPtr<FNodeClientSet>& ClientSet = GetActiveClientSet())
385   Возвращает ClientSet->ClusterEventsJsonClient->EmitClusterEventJson(Event)
388 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-797999"></a>

## FDisplayClusterClusterNodeCtrlMain::EmitClusterEventBinary

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 395 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::EmitClusterEventBinary(const FDisplayClusterClusterEventBinary & Event)
```

AST · строки 395–403

```
397 Если (const TSharedPtr<FNodeClientSet>& ClientSet = GetActiveClientSet())
399   Возвращает ClientSet->ClusterEventsBinaryClient->EmitClusterEventBinary(Event)
402 Возвращает EDisplayClusterCommResult::InternalError
```

<a id="sym-798000"></a>

## FDisplayClusterClusterNodeCtrlMain::CreateBarrier

Plugins/Runtime/nDisplay/Source/DisplayCluster/Private/Cluster/Controller/DisplayClusterClusterNodeCtrlMain.cpp, строка 409 · function

```
EDisplayClusterCommResult FDisplayClusterClusterNodeCtrlMain::CreateBarrier(const FString & BarrierId,const TMap<FString,TSet<FString>> & NodeToSyncCallers,uint32 Timeout,IDisplayClusterProtocolGenericBarrier::EBarrierControlResult & Result)
```

AST · строки 409–417

```
411 Если (TSharedPtr<FDisplayClusterGenericBarrierClient> Client = GetBarrierClientFromContext())
413   Возвращает Client->CreateBarrier(BarrierId, NodeToSyncCallers, Timeout, Result)
416 Возвращает EDisplayClusterCommResult::InternalError
```

