# Записи 844001–845000

[По модулям](README.md) · [Предыдущий том](symbols-0844.md) · [Следующий том](symbols-0846.md)

<a id="sym-844001"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::OnOutlinerItemAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.cpp, строка 430 · function

```
FReply UE::AvaOutliner::Private::FAvaOutlinerProviderTest::OnOutlinerItemAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,FAvaOutlinerItemPtr TargetItem)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 430–435

```
434 Возвращает FReply::Unhandled()
```

<a id="sym-844002"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetTransformRule

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.cpp, строка 437 · function

```
const FAttachmentTransformRules & UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetTransformRule(bool bIsPrimaryTransformRule) const
```

Выбирает возвращаемое выражение по условию bIsPrimaryTransformRule. При истинном условии вычисляется FAttachmentTransformRules::KeepWorldTransform, при ложном — FAttachmentTransformRules::KeepRelativeTransform.

Границы Ctags · строки 437–440

```
439 Возвращает bIsPrimaryTransformRule ? FAttachmentTransformRules::KeepWorldTransform: FAttachmentTransformRules::KeepRelativeTransform
```

<a id="sym-844003"></a>

## UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::FAvaOutlinerEditorModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 21 · prototype

```
UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::FAvaOutlinerEditorModeTools()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-844004"></a>

## UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 23 · prototype

```
void UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::Init(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0844.md#sym-843986)

<a id="sym-844005"></a>

## UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::Cleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 25 · prototype

```
void UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::Cleanup()
```

[Разбор связанной реализации](symbols-0844.md#sym-843987)

<a id="sym-844006"></a>

## UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::GetSelectedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 30 · function

```
USelection * UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::GetSelectedActors() const
```

AST · строки 30–30

```
30 Возвращает ActorSelection
```

<a id="sym-844007"></a>

## UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::GetSelectedComponents

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 31 · function

```
USelection * UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::GetSelectedComponents() const
```

AST · строки 31–31

```
31 Возвращает ComponentSelection
```

<a id="sym-844008"></a>

## UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::GetSelectedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 32 · function

```
USelection * UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::GetSelectedObjects() const
```

AST · строки 32–32

```
32 Возвращает ObjectSelection
```

<a id="sym-844009"></a>

## UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::GetWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 33 · function

```
UWorld * UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::GetWorld() const
```

AST · строки 33–33

```
33 Возвращает World
```

<a id="sym-844010"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::FAvaOutlinerProviderTest

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 50 · prototype

```
UE::AvaOutliner::Private::FAvaOutlinerProviderTest::FAvaOutlinerProviderTest()
```

[Разбор связанной реализации](symbols-0844.md#sym-843990)

<a id="sym-844011"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::FillWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 55 · prototype

```
void UE::AvaOutliner::Private::FAvaOutlinerProviderTest::FillWorld()
```

[Разбор связанной реализации](symbols-0844.md#sym-843992)

Комментарий исходника

```
Spawns the Default Actors in the Scene. Requires World to be Valid
```

<a id="sym-844012"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::CleanupWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 58 · prototype

```
void UE::AvaOutliner::Private::FAvaOutlinerProviderTest::CleanupWorld()
```

[Разбор связанной реализации](symbols-0844.md#sym-843993)

Комментарий исходника

```
Destroys the World and cleans it up along the package this world belongs to
```

<a id="sym-844013"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 61 · prototype

```
TArray<FAvaOutlinerItemPtr> UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetOutlinerItems(const TArray<UObject * > & InObjects) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843994)

Комментарий исходника

```
Gets a List of Valid Outliner Items for the given Objects. If an Object is not found in the Outliner Item List, it will not be present in the returning array
```

<a id="sym-844014"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetVolumeActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 63 · function

```
AVolume * UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetVolumeActor() const
```

Возвращает результат VolumeActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает VolumeActor.Get()
```

<a id="sym-844015"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetDirectionalLight

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 64 · function

```
ADirectionalLight * UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetDirectionalLight() const
```

Возвращает результат DirectionalLight.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает DirectionalLight.Get()
```

<a id="sym-844016"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetSkyLight

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 65 · function

```
ASkyLight * UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetSkyLight() const
```

Возвращает результат SkyLight.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает SkyLight.Get()
```

<a id="sym-844017"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetSkySphere

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 66 · function

```
AStaticMeshActor * UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetSkySphere() const
```

Возвращает результат SkySphere.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает SkySphere.Get()
```

<a id="sym-844018"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetPostProcessVolume

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 67 · function

```
APostProcessVolume * UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetPostProcessVolume() const
```

Возвращает результат PostProcessVolume.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает PostProcessVolume.Get()
```

<a id="sym-844019"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetFloor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 68 · function

```
AStaticMeshActor * UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetFloor() const
```

Возвращает результат Floor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает Floor.Get()
```

<a id="sym-844020"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetTestSpawnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 69 · function

```
AStaticMeshActor * UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetTestSpawnActor() const
```

Возвращает результат TestSpawnedActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает TestSpawnedActor.Get()
```

<a id="sym-844021"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::TestSpawnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 75 · prototype

```
void UE::AvaOutliner::Private::FAvaOutlinerProviderTest::TestSpawnActor()
```

[Разбор связанной реализации](symbols-0844.md#sym-843995)

Комментарий исходника

```
Spawns a Test Actor and assigns it to the member variable TestSpawnedActor
@see FAvaOutlinerProviderTest::GetTestSpawnActor
```

<a id="sym-844022"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 77 · function

```
TSharedRef<FAvaOutliner> UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetOutliner() const
```

AST · строки 77–77

```
77 Возвращает Outliner
```

<a id="sym-844023"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::ShouldCreateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 80 · function

```
bool UE::AvaOutliner::Private::FAvaOutlinerProviderTest::ShouldCreateWidget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-844024"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::CanOutlinerProcessActorSpawn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 81 · prototype

```
bool UE::AvaOutliner::Private::FAvaOutlinerProviderTest::CanOutlinerProcessActorSpawn(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843996)

<a id="sym-844025"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::ShouldLockOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 82 · function

```
bool UE::AvaOutliner::Private::FAvaOutlinerProviderTest::ShouldLockOutliner() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-844026"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::ShouldHideItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 83 · function

```
bool UE::AvaOutliner::Private::FAvaOutlinerProviderTest::ShouldHideItem(const FAvaOutlinerItemPtr & Item) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–83

```
83 Возвращает false
```

<a id="sym-844027"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::OutlinerDuplicateActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 84 · prototype

```
void UE::AvaOutliner::Private::FAvaOutlinerProviderTest::OutlinerDuplicateActors(const TArray<AActor * > & InTemplateActors)
```

[Разбор связанной реализации](symbols-0844.md#sym-843997)

<a id="sym-844028"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::OutlinerDeleteActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 85 · prototype

```
void UE::AvaOutliner::Private::FAvaOutlinerProviderTest::OutlinerDeleteActors(const TArray<AActor * > & InDeleteActors)
```

[Разбор связанной реализации](symbols-0844.md#sym-843998)

<a id="sym-844029"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetOutlinerModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 86 · function

```
FEditorModeTools * UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetOutlinerModeTools() const
```

AST · строки 86–86

```
86 Возвращает &ModeTools.Get()
```

<a id="sym-844030"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetSceneTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 87 · function

```
FAvaSceneTree * UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetSceneTree() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 87–87

```
87 Возвращает nullptr
```

<a id="sym-844031"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetOutlinerWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 88 · function

```
UWorld * UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetOutlinerWorld() const
```

AST · строки 88–88

```
88 Возвращает World
```

<a id="sym-844032"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetOutlinerDefaultActorSpawnTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 89 · function

```
FTransform UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetOutlinerDefaultActorSpawnTransform() const
```

AST · строки 89–89

```
89 Возвращает FTransform::Identity
```

<a id="sym-844033"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::OnOutlinerItemCanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 90 · prototype

```
TOptional<EItemDropZone> UE::AvaOutliner::Private::FAvaOutlinerProviderTest::OnOutlinerItemCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,FAvaOutlinerItemPtr TargetItem) const
```

[Разбор связанной реализации](symbols-0844.md#sym-844000)

<a id="sym-844034"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::OnOutlinerItemAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 91 · prototype

```
FReply UE::AvaOutliner::Private::FAvaOutlinerProviderTest::OnOutlinerItemAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,FAvaOutlinerItemPtr TargetItem)
```

[Разбор связанной реализации](symbols-0845.md#sym-844001)

<a id="sym-844035"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetTransformRule

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.h, строка 92 · prototype

```
const FAttachmentTransformRules & UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetTransformRule(bool bIsPrimaryTransformRule) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844002)

<a id="sym-844036"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/AvaOutlinerDefines.h, строка 29 · prototype

```
ENUM_CLASS_FLAGS(EAvaOutlinerItemFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-844037"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/AvaOutlinerDefines.h, строка 44 · prototype

```
ENUM_CLASS_FLAGS(EAvaOutlinerItemSelectionFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-844038"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/AvaOutlinerDefines.h, строка 55 · prototype

```
ENUM_CLASS_FLAGS(EAvaOutlinerIgnoreNotifyFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-844039"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/AvaOutlinerDefines.h, строка 94 · prototype

```
ENUM_CLASS_FLAGS(EAvaOutlinerItemViewMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-844040"></a>

## UAvaOutlinerSubsystem::GetOrCreateOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/AvaOutlinerSubsystem.h, строка 38 · prototype

```
TSharedRef<IAvaOutliner> UAvaOutlinerSubsystem::GetOrCreateOutliner(IAvaOutlinerProvider & InProvider,bool bInForceCreate=false)
```

[Разбор связанной реализации](symbols-0843.md#sym-842956)

Комментарий исходника

```
Instantiates the World's Outliner
@param InProvider the outliner provider
@param bInForceCreate whether to create a new IAvaOutliner even if one already exists
@returns an existing or new valid IAvaOutliner instance
@note the subsystem holds a non-owning reference of the outliner, the provider is what ideally should be holding the owning reference
```

<a id="sym-844041"></a>

## UAvaOutlinerSubsystem::GetOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/AvaOutlinerSubsystem.h, строка 40 · function

```
TSharedPtr<IAvaOutliner> UAvaOutlinerSubsystem::GetOutliner() const
```

Возвращает результат OutlinerWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает OutlinerWeak.Pin()
```

<a id="sym-844042"></a>

## UAvaOutlinerSubsystem::DECLARE_EVENT_ThreeParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/AvaOutlinerSubsystem.h, строка 45 · prototype

```
UAvaOutlinerSubsystem::DECLARE_EVENT_ThreeParams(UAvaOutlinerSubsystem,FActorHierarchyChanged,AActor *,const AActor *,EAvaOutlinerHierarchyChangeType)
```

Явное объявление · строки 45–45

```
Объявляет событие. Аргументы объявления — (UAvaOutlinerSubsystem,FActorHierarchyChanged,AActor *,const AActor *,EAvaOutlinerHierarchyChangeType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-844043"></a>

## UAvaOutlinerSubsystem::OnActorHierarchyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/AvaOutlinerSubsystem.h, строка 46 · function

```
FActorHierarchyChanged & UAvaOutlinerSubsystem::OnActorHierarchyChanged()
```

Границы Ctags · строки 46–49

```
48 Возвращает ActorHierarchyChangedEvent
```

<a id="sym-844044"></a>

## UAvaOutlinerSubsystem::BroadcastActorHierarchyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/AvaOutlinerSubsystem.h, строка 57 · prototype

```
void UAvaOutlinerSubsystem::BroadcastActorHierarchyChanged(AActor * InActor,const AActor * InParentActor,EAvaOutlinerHierarchyChangeType InChangeType) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842957)

Комментарий исходника

```
Called when the Actor has changed in the Outliner Hierarchy
@param InActor the actor that changed
@param InParentActor the parent actor involved (old if detached, new if attached, null if the root or invalid actor)
@param InChangeType the type of hierarchical change notified
```

<a id="sym-844045"></a>

## UAvaOutlinerSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/AvaOutlinerSubsystem.h, строка 61 · prototype

```
bool UAvaOutlinerSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842958)

Комментарий исходника

```
~ Begin UWorldSubsystem
```

<a id="sym-844046"></a>

## FAvaOutlinerItemDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/DragDropOps/AvaOutlinerItemDragDropOp.h, строка 18 · prototype

```
FAvaOutlinerItemDragDropOp::DRAG_DROP_OPERATOR_TYPE(FAvaOutlinerItemDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-844047"></a>

## FAvaOutlinerItemDragDropOp::GetOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/DragDropOps/AvaOutlinerItemDragDropOp.h, строка 24 · function

```
TSharedPtr<IAvaOutlinerView> FAvaOutlinerItemDragDropOp::GetOutlinerView() const
```

Возвращает результат OutlinerViewWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает OutlinerViewWeak.Pin()
```

<a id="sym-844048"></a>

## FAvaOutlinerItemDragDropOp::GetItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/DragDropOps/AvaOutlinerItemDragDropOp.h, строка 29 · function

```
TConstArrayView<FAvaOutlinerItemPtr> FAvaOutlinerItemDragDropOp::GetItems() const
```

AST · строки 29–32

```
31 Возвращает Items
```

<a id="sym-844049"></a>

## FAvaOutlinerItemDragDropOp::GetActionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/DragDropOps/AvaOutlinerItemDragDropOp.h, строка 34 · function

```
EAvaOutlinerDragDropActionType FAvaOutlinerItemDragDropOp::GetActionType() const
```

AST · строки 34–37

```
36 Возвращает ActionType
```

<a id="sym-844050"></a>

## FAvaOutlinerItemDragDropOp::GetDragDropOpActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/DragDropOps/AvaOutlinerItemDragDropOp.h, строка 40 · prototype

```
void FAvaOutlinerItemDragDropOp::GetDragDropOpActors(TArray<TWeakObjectPtr<AActor>> & OutActors) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843517)

Комментарий исходника

```
Retrieves the Actors found in the DragDropOp, assuming this is of type FAvaOutlinerItemDragDropOp
```

<a id="sym-844051"></a>

## FAvaOutlinerItemDragDropOp::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/DragDropOps/AvaOutlinerItemDragDropOp.h, строка 43 · prototype

```
FAvaOutlinerItemDragDropOp::DECLARE_MULTICAST_DELEGATE_OneParam(FOnItemDragDropOpInitialized,FAvaOutlinerItemDragDropOp &)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnItemDragDropOpInitialized,FAvaOutlinerItemDragDropOp &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-844052"></a>

## FAvaOutlinerItemDragDropOp::AddDropHandler

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/DragDropOps/AvaOutlinerItemDragDropOp.h, строка 49 · function

```
void FAvaOutlinerItemDragDropOp::AddDropHandler(InArgTypes &&...InArgs)
```

AST · строки 49–54

```
51 Объявляет — TSharedRef<FAvaOutlinerItemDropHandler> DropHandler = MakeShared<InDropHandlerType>(Forward<InArgTypes>(InArgs)...);
52 Вызывает DropHandler->Initialize(*this)
53 Вызывает DropHandlers.Add(DropHandler)
```

<a id="sym-844053"></a>

## FAvaOutlinerItemDragDropOp::Drop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/DragDropOps/AvaOutlinerItemDragDropOp.h, строка 56 · prototype

```
FReply FAvaOutlinerItemDragDropOp::Drop(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem)
```

[Разбор связанной реализации](symbols-0844.md#sym-843519)

<a id="sym-844054"></a>

## FAvaOutlinerItemDragDropOp::CanDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/DragDropOps/AvaOutlinerItemDragDropOp.h, строка 58 · prototype

```
TOptional<EItemDropZone> FAvaOutlinerItemDragDropOp::CanDrop(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843520)

<a id="sym-844055"></a>

## FAvaOutlinerItemDragDropOp::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/DragDropOps/AvaOutlinerItemDragDropOp.h, строка 61 · prototype

```
void FAvaOutlinerItemDragDropOp::Init(const TArray<FAvaOutlinerItemPtr> & InItems,const TSharedPtr<FAvaOutlinerView> & InOutlinerView,EAvaOutlinerDragDropActionType InActionType)
```

[Разбор связанной реализации](symbols-0844.md#sym-843521)

<a id="sym-844056"></a>

## FAvaOutlinerItemDropHandler::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/DragDropOps/Handlers/AvaOutlinerItemDropHandler.h, строка 24 · prototype

```
void FAvaOutlinerItemDropHandler::Initialize(const FAvaOutlinerItemDragDropOp & InDragDropOp)
```

[Разбор связанной реализации](symbols-0844.md#sym-843532)

<a id="sym-844057"></a>

## FAvaOutlinerItemDropHandler::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/DragDropOps/Handlers/AvaOutlinerItemDropHandler.h, строка 27 · prototype

```
FAvaOutlinerItemDropHandler::UE_AVA_INHERITS(FAvaOutlinerItemDropHandler,IAvaTypeCastable)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-844058"></a>

## FAvaOutlinerItemDropHandler::GetItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/DragDropOps/Handlers/AvaOutlinerItemDropHandler.h, строка 29 · function

```
TConstArrayView<FAvaOutlinerItemPtr> FAvaOutlinerItemDropHandler::GetItems() const
```

AST · строки 29–32

```
31 Возвращает Items
```

<a id="sym-844059"></a>

## FAvaOutlinerItemDropHandler::IsDraggedItemSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/DragDropOps/Handlers/AvaOutlinerItemDropHandler.h, строка 35 · prototype

```
bool FAvaOutlinerItemDropHandler::IsDraggedItemSupported(const FAvaOutlinerItemPtr & InDraggedItem) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844060"></a>

## FAvaOutlinerItemDropHandler::CanDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/DragDropOps/Handlers/AvaOutlinerItemDropHandler.h, строка 37 · prototype

```
TOptional<EItemDropZone> FAvaOutlinerItemDropHandler::CanDrop(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844061"></a>

## FAvaOutlinerItemDropHandler::Drop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/DragDropOps/Handlers/AvaOutlinerItemDropHandler.h, строка 39 · prototype

```
bool FAvaOutlinerItemDropHandler::Drop(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844062"></a>

## FAvaOutlinerItemDropHandler::ForEachItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/DragDropOps/Handlers/AvaOutlinerItemDropHandler.h, строка 47 · function

```
void FAvaOutlinerItemDropHandler::ForEachItem(const TFunctionRef<EIterationResult (InItemType &)> & InFunc) const
```

AST · строки 47–65

```
49 Перебор — for (const FAvaOutlinerItemPtr& Item : Items)
51   Если (!Item.IsValid())
53     Переходит к следующей итерации — continue;
56   Если (InItemType* const CastedItem = Item->CastTo<InItemType>())
58     Объявляет — EIterationResult IterationResult = InFunc(*CastedItem);
59     Если (IterationResult == EIterationResult::Break)
61       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-844063"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 25 · prototype

```
ENUM_CLASS_FLAGS(EAvaOutlinerTypeFilterMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-844064"></a>

## FAvaOutlinerItemTypeFilterData::FAvaOutlinerItemTypeFilterData

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 32 · prototype

```
FAvaOutlinerItemTypeFilterData::FAvaOutlinerItemTypeFilterData()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-844065"></a>

## FAvaOutlinerItemTypeFilterData::FAvaOutlinerItemTypeFilterData

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 34 · prototype

```
FAvaOutlinerItemTypeFilterData::FAvaOutlinerItemTypeFilterData(const TArray<TSubclassOf<UObject>> & InFilterClasses,EAvaOutlinerTypeFilterMode InMode=EAvaOutlinerTypeFilterMode::MatchesType,const FSlateBrush * InIconBrush=nullptr,const FText & InTooltipText=FText::GetEmpty (),EClassFlags InRequiredClassFlags=CLASS_None,EClassFlags InRestrictedClassFlags=CLASS_None)
```

[Разбор связанной реализации](symbols-0844.md#sym-843543)

<a id="sym-844066"></a>

## FAvaOutlinerItemTypeFilterData::HasValidFilterData

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 41 · prototype

```
bool FAvaOutlinerItemTypeFilterData::HasValidFilterData() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843544)

<a id="sym-844067"></a>

## FAvaOutlinerItemTypeFilterData::GetTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 43 · prototype

```
FText FAvaOutlinerItemTypeFilterData::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843545)

<a id="sym-844068"></a>

## FAvaOutlinerItemTypeFilterData::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 45 · prototype

```
const FSlateBrush * FAvaOutlinerItemTypeFilterData::GetIcon() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843546)

<a id="sym-844069"></a>

## FAvaOutlinerItemTypeFilterData::GetFilterMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 47 · prototype

```
EAvaOutlinerTypeFilterMode FAvaOutlinerItemTypeFilterData::GetFilterMode() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843547)

<a id="sym-844070"></a>

## FAvaOutlinerItemTypeFilterData::SetOverrideIconColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 49 · prototype

```
void FAvaOutlinerItemTypeFilterData::SetOverrideIconColor(FSlateColor InNewIconColor)
```

[Разбор связанной реализации](symbols-0844.md#sym-843548)

<a id="sym-844071"></a>

## FAvaOutlinerItemTypeFilterData::IsValidClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 51 · prototype

```
bool FAvaOutlinerItemTypeFilterData::IsValidClass(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843549)

<a id="sym-844072"></a>

## FAvaOutlinerItemTypeFilterData::SetFilterText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 53 · prototype

```
void FAvaOutlinerItemTypeFilterData::SetFilterText(const FText & InText)
```

[Разбор связанной реализации](symbols-0844.md#sym-843550)

<a id="sym-844073"></a>

## FAvaOutlinerItemTypeFilterData::PassesFilterText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 55 · prototype

```
bool FAvaOutlinerItemTypeFilterData::PassesFilterText(const FAvaOutlinerObject & InItem) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843551)

<a id="sym-844074"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 83 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FAvaOutlinerItemTypeFilterPassDelegate,FAvaOutlinerFilterType)
```

Явное объявление · строки 83–83

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAvaOutlinerItemTypeFilterPassDelegate,FAvaOutlinerFilterType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-844075"></a>

## FAvaOutlinerItemTypeFilter::FAvaOutlinerItemTypeFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 88 · function

```
FAvaOutlinerItemTypeFilter::FAvaOutlinerItemTypeFilter(FName InFilterId,const TArray<TSubclassOf<UObject>> & InFilterClasses,EAvaOutlinerTypeFilterMode InMode=EAvaOutlinerTypeFilterMode::MatchesType,const FSlateBrush * InIconBrush=nullptr,const FText & InTooltipText=FText::GetEmpty (),EClassFlags InRequiredClassFlags=CLASS_None,EClassFlags InRestrictedClassFlags=CLASS_None)
```

AST · строки 88–98

```
95 Инициализирует — : FilterId(InFilterId) , FilterData(InFilterClasses, InMode, InIconBrush, InTooltipText, InRequiredClassFlags, InRestrictedClassFlags)
97 Пустое тело функции.
```

<a id="sym-844076"></a>

## FAvaOutlinerItemTypeFilter::FAvaOutlinerItemTypeFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 100 · function

```
FAvaOutlinerItemTypeFilter::FAvaOutlinerItemTypeFilter(FName InFilterId,const FAvaOutlinerItemTypeFilterData & InFilterData)
```

AST · строки 100–104

```
101 Инициализирует — : FilterId(InFilterId) , FilterData(InFilterData)
103 Пустое тело функции.
```

<a id="sym-844077"></a>

## FAvaOutlinerItemTypeFilter::FAvaOutlinerItemTypeFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 106 · function

```
FAvaOutlinerItemTypeFilter::FAvaOutlinerItemTypeFilter(FName InFilterId,const FAvaOutlinerItemTypeFilterPassDelegate & InFilterPassDelegate,const FSlateBrush * InIconBrush=nullptr,const FText & InTooltipText=FText::GetEmpty ())
```

AST · строки 106–114

```
110 Инициализирует — : FilterId(InFilterId) , FilterData({}, EAvaOutlinerTypeFilterMode::MatchesType, InIconBrush, InTooltipText, CLASS_None, CLASS_None) , FilterPassDelegate(InFilterPassDelegate)
113 Пустое тело функции.
```

<a id="sym-844078"></a>

## FAvaOutlinerItemTypeFilter::OnChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 118 · function

```
FChangedEvent & FAvaOutlinerItemTypeFilter::OnChanged()
```

Границы Ctags · строки 118–118

```
118 Возвращает ChangedEvent
```

<a id="sym-844079"></a>

## FAvaOutlinerItemTypeFilter::PassesFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 119 · prototype

```
bool FAvaOutlinerItemTypeFilter::PassesFilter(FAvaOutlinerFilterType InItem) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843552)

<a id="sym-844080"></a>

## FAvaOutlinerItemTypeFilter::GetIconBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 123 · prototype

```
const FSlateBrush * FAvaOutlinerItemTypeFilter::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843554)

Комментарий исходника

```
~ Begin IAvaOutlinerItemFilter
```

<a id="sym-844081"></a>

## FAvaOutlinerItemTypeFilter::GetTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 124 · prototype

```
FText FAvaOutlinerItemTypeFilter::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843555)

<a id="sym-844082"></a>

## FAvaOutlinerItemTypeFilter::GetFilterId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/AvaOutlinerItemTypeFilter.h, строка 125 · function

```
FName FAvaOutlinerItemTypeFilter::GetFilterId() const
```

AST · строки 125–125

```
125 Возвращает FilterId
```

<a id="sym-844083"></a>

## IAvaOutlinerItemFilter::GetFilterId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/IAvaOutlinerItemFilter.h, строка 19 · prototype

```
FName IAvaOutlinerItemFilter::GetFilterId() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844084"></a>

## IAvaOutlinerItemFilter::GetIconBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/IAvaOutlinerItemFilter.h, строка 22 · prototype

```
const FSlateBrush * IAvaOutlinerItemFilter::GetIconBrush() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844085"></a>

## IAvaOutlinerItemFilter::GetTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Filters/IAvaOutlinerItemFilter.h, строка 25 · prototype

```
FText IAvaOutlinerItemFilter::GetTooltipText() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844086"></a>

## IAvaOutliner::~IAvaOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 40 · prototype

```
IAvaOutliner::~IAvaOutliner()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-844087"></a>

## IAvaOutliner::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 42 · prototype

```
IAvaOutliner::DECLARE_MULTICAST_DELEGATE(FOnOutlinerLoaded)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOutlinerLoaded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-844088"></a>

## IAvaOutliner::GetOnOutlinerLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 43 · prototype

```
FOnOutlinerLoaded & IAvaOutliner::GetOnOutlinerLoaded()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844089"></a>

## IAvaOutliner::GetProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 45 · prototype

```
IAvaOutlinerProvider & IAvaOutliner::GetProvider() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844090"></a>

## IAvaOutliner::SetBaseCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 48 · prototype

```
void IAvaOutliner::SetBaseCommandList(const TSharedPtr<FUICommandList> & InBaseCommandList)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844091"></a>

## IAvaOutliner::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 51 · prototype

```
void IAvaOutliner::Serialize(FArchive & Ar)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844092"></a>

## IAvaOutliner::RegisterOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 54 · prototype

```
TSharedPtr<IAvaOutlinerView> IAvaOutliner::RegisterOutlinerView(int32 InOutlinerViewId)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844093"></a>

## IAvaOutliner::GetOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 57 · prototype

```
TSharedPtr<IAvaOutlinerView> IAvaOutliner::GetOutlinerView(int32 InOutlinerViewId) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844094"></a>

## IAvaOutliner::FindOrAdd

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 61 · function

```
TSharedRef<InItemType> IAvaOutliner::FindOrAdd(InArgTypes &&...InArgs)
```

AST · строки 61–78

```
63 Объявляет — TSharedRef<InItemType> Item = MakeShared<InItemType>(*this, Forward<InArgTypes>(InArgs)...);
66 Объявляет — FAvaOutlinerItemPtr ExistingItem = FindItem(Item->GetItemId());
67 Если (ExistingItem.IsValid() && ExistingItem->IsItemValid() && ExistingItem->IsA<InItemType>())
69   Возвращает StaticCastSharedPtr<InItemType>(ExistingItem).ToSharedRef()
72 Если (Item->IsAllowedInOutliner())
74   Вызывает RegisterItem(Item)
77 Возвращает Item
```

<a id="sym-844095"></a>

## IAvaOutliner::GetItemProxyFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 82 · function

```
IAvaOutlinerItemProxyFactory * IAvaOutliner::GetItemProxyFactory() const
```

AST · строки 82–91

```
85 Если (IAvaOutlinerItemProxyFactory* Factory = GetItemProxyRegistry().GetItemProxyFactory<InItemProxyType>())
87   Возвращает Factory
90 Возвращает IAvaOutlinerModule::Get().GetItemProxyRegistry().GetItemProxyFactory<InItemProxyType>()
```

<a id="sym-844096"></a>

## IAvaOutliner::GetOrCreateItemProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 99 · function

```
TSharedPtr<FAvaOutlinerItemProxy> IAvaOutliner::GetOrCreateItemProxy(const FAvaOutlinerItemPtr & InParentItem)
```

AST · строки 99–125

```
101 Если (!InParentItem.IsValid() || !InParentItem->IsAllowedInOutliner())
103   Возвращает nullptr
106 Объявляет — IAvaOutlinerItemProxyFactory* const Factory = GetItemProxyFactory<InItemProxyType>();
107 Если (!Factory)
109   Возвращает nullptr
112 Объявляет — TSharedPtr<FAvaOutlinerItemProxy> OutItemProxy;
113 Если (FAvaOutlinerItemPtr ExistingItemProxy = FindItem(FAvaOutlinerItemId(InParentItem, *Factory)))
115   Вызывает check(ExistingItemProxy->IsA<FAvaOutlinerItemProxy>())
116   Вызывает ExistingItemProxy->SetParent(InParentItem)
117   Записывает в OutItemProxy значение StaticCastSharedPtr<FAvaOutlinerItemProxy>(ExistingItemProxy)
119 Иначе
121   Записывает в OutItemProxy значение Factory->CreateItemProxy(*this, InParentItem)
123 Вызывает RegisterItem(OutItemProxy)
124 Возвращает OutItemProxy
```

<a id="sym-844097"></a>

## IAvaOutliner::RegisterItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 128 · prototype

```
void IAvaOutliner::RegisterItem(const FAvaOutlinerItemPtr & InItem)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844098"></a>

## IAvaOutliner::UnregisterItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 131 · prototype

```
void IAvaOutliner::UnregisterItem(const FAvaOutlinerItemId & InItemId)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844099"></a>

## IAvaOutliner::RequestRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 134 · prototype

```
void IAvaOutliner::RequestRefresh()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844100"></a>

## IAvaOutliner::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 141 · prototype

```
void IAvaOutliner::Refresh()
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844101"></a>

## IAvaOutliner::GetTreeRoot

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 144 · prototype

```
TSharedRef<FAvaOutlinerItem> IAvaOutliner::GetTreeRoot() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844102"></a>

## IAvaOutliner::FindItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 150 · prototype

```
FAvaOutlinerItemPtr IAvaOutliner::FindItem(const FAvaOutlinerItemId & InItemId) const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844103"></a>

## IAvaOutliner::SetIgnoreNotify

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 157 · prototype

```
void IAvaOutliner::SetIgnoreNotify(EAvaOutlinerIgnoreNotifyFlags InFlag,bool bIgnore)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844104"></a>

## IAvaOutliner::OnActorsCopied

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 164 · prototype

```
void IAvaOutliner::OnActorsCopied(FString & InOutCopiedData,TConstArrayView<AActor * > InCopiedActors)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844105"></a>

## IAvaOutliner::OnActorsPasted

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 171 · prototype

```
void IAvaOutliner::OnActorsPasted(FStringView InPastedData,const TMap<FName,AActor * > & InPastedActors)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844106"></a>

## IAvaOutliner::OnActorsDuplicated

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 179 · prototype

```
void IAvaOutliner::OnActorsDuplicated(const TMap<AActor *,AActor * > & InDuplicateActorMap,FAvaOutlinerItemPtr InRelativeItem=nullptr,TOptional<EItemDropZone> InRelativeDropZone=TOptional<EItemDropZone> ())
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844107"></a>

## IAvaOutliner::GroupSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 187 · prototype

```
void IAvaOutliner::GroupSelection(AActor * InGroupingActor,const TOptional<FAttachmentTransformRules> & InTransformRules)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844108"></a>

## IAvaOutliner::OnObjectSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 190 · prototype

```
void IAvaOutliner::OnObjectSelectionChanged(const FAvaEditorSelection & InEditorSelection)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844109"></a>

## IAvaOutliner::GetWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 193 · prototype

```
UWorld * IAvaOutliner::GetWorld() const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844110"></a>

## IAvaOutliner::IsDefaultWorldActorToHide

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 196 · prototype

```
bool IAvaOutliner::IsDefaultWorldActorToHide(const UWorld * const InWorld,const AActor * const InActor) const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844111"></a>

## IAvaOutliner::GetItemProxyRegistry

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutliner.h, строка 199 · prototype

```
const FAvaOutlinerItemProxyRegistry & IAvaOutliner::GetItemProxyRegistry() const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844112"></a>

## IAvaOutlinerModule::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerModule.h, строка 26 · function

```
IAvaOutlinerModule & IAvaOutlinerModule::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked<IAvaOutlinerModule>(TEXT("AvalancheOutliner"))
```

<a id="sym-844113"></a>

## IAvaOutlinerModule::IsLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerModule.h, строка 31 · function

```
bool IAvaOutlinerModule::IsLoaded()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded(TEXT("AvalancheOutliner"))
```

<a id="sym-844114"></a>

## IAvaOutlinerModule::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerModule.h, строка 36 · prototype

```
IAvaOutlinerModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnExtendOutlinerToolMenu,UToolMenu *)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExtendOutlinerToolMenu,UToolMenu *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-844115"></a>

## IAvaOutlinerModule::GetOnExtendOutlinerItemContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerModule.h, строка 39 · prototype

```
FOnExtendOutlinerToolMenu & IAvaOutlinerModule::GetOnExtendOutlinerItemContextMenu()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844116"></a>

## IAvaOutlinerModule::GetItemProxyRegistry

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerModule.h, строка 42 · prototype

```
FAvaOutlinerItemProxyRegistry & IAvaOutlinerModule::GetItemProxyRegistry()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844117"></a>

## IAvaOutlinerModule::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerModule.h, строка 44 · prototype

```
IAvaOutlinerModule::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnExtendItemProxiesForItem,IAvaOutliner &,const FAvaOutlinerItemPtr &,TArray<TSharedPtr<FAvaOutlinerItemProxy>> &)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExtendItemProxiesForItem,IAvaOutliner &,const FAvaOutlinerItemPtr &,TArray<TSharedPtr<FAvaOutlinerItemProxy>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-844118"></a>

## IAvaOutlinerModule::GetOnExtendItemProxiesForItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerModule.h, строка 47 · prototype

```
FOnExtendItemProxiesForItem & IAvaOutlinerModule::GetOnExtendItemProxiesForItem()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844119"></a>

## IAvaOutlinerModule::RegisterOverriddenIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerModule.h, строка 59 · function

```
InIconCustomization & IAvaOutlinerModule::RegisterOverriddenIcon(InArgsType &&...InArgs)
```

Границы Ctags · строки 59–64

```
61 Объявляет — TSharedRef<InIconCustomization> OutlinerIconCustomization = MakeShared<InIconCustomization>(Forward<InArgsType>(InArgs)...);
62 Вызывает RegisterOverridenIcon_Internal(TAvaType<InOutlinerItemClass>::GetTypeId(), OutlinerIconCustomization)
63 Возвращает OutlinerIconCustomization.Get()
```

<a id="sym-844120"></a>

## IAvaOutlinerModule::UnregisterOverriddenIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerModule.h, строка 73 · function

```
void IAvaOutlinerModule::UnregisterOverriddenIcon(FName InAdditionalKeyParameter)
```

AST · строки 73–76

```
75 Вызывает UnregisterOverriddenIcon_Internal(TAvaType<InOutlinerItemClass>::GetTypeId(), InAdditionalKeyParameter)
```

<a id="sym-844121"></a>

## IAvaOutlinerModule::RegisterOverridenIcon_Internal

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerModule.h, строка 79 · prototype

```
void IAvaOutlinerModule::RegisterOverridenIcon_Internal(const FAvaTypeId & InItemTypeId,const TSharedRef<IAvaOutlinerIconCustomization> & InAvaOutlinerIconCustomization)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844122"></a>

## IAvaOutlinerModule::UnregisterOverriddenIcon_Internal

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerModule.h, строка 80 · prototype

```
void IAvaOutlinerModule::UnregisterOverriddenIcon_Internal(const FAvaTypeId & InItemTypeId,const FName & InSpecializationIdentifier)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844123"></a>

## IAvaOutlinerProvider::~IAvaOutlinerProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 28 · prototype

```
IAvaOutlinerProvider::~IAvaOutlinerProvider()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-844124"></a>

## IAvaOutlinerProvider::ShouldCreateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 31 · function

```
bool IAvaOutlinerProvider::ShouldCreateWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-844125"></a>

## IAvaOutlinerProvider::CanOutlinerProcessActorSpawn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 34 · prototype

```
bool IAvaOutlinerProvider::CanOutlinerProcessActorSpawn(AActor * InActor) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844126"></a>

## IAvaOutlinerProvider::ShouldLockOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 37 · prototype

```
bool IAvaOutlinerProvider::ShouldLockOutliner() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844127"></a>

## IAvaOutlinerProvider::ShouldHideItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 40 · prototype

```
bool IAvaOutlinerProvider::ShouldHideItem(const FAvaOutlinerItemPtr & Item) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844128"></a>

## IAvaOutlinerProvider::OutlinerDuplicateActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 46 · prototype

```
void IAvaOutlinerProvider::OutlinerDuplicateActors(const TArray<AActor * > & InTemplateActors)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844129"></a>

## IAvaOutlinerProvider::OutlinerDeleteActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 51 · prototype

```
void IAvaOutlinerProvider::OutlinerDeleteActors(const TArray<AActor * > & InDeleteActors)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844130"></a>

## IAvaOutlinerProvider::GetOutlinerModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 54 · prototype

```
FEditorModeTools * IAvaOutlinerProvider::GetOutlinerModeTools() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844131"></a>

## IAvaOutlinerProvider::GetSceneTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 57 · prototype

```
FAvaSceneTree * IAvaOutlinerProvider::GetSceneTree() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844132"></a>

## IAvaOutlinerProvider::GetOutlinerWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 60 · prototype

```
UWorld * IAvaOutlinerProvider::GetOutlinerWorld() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844133"></a>

## IAvaOutlinerProvider::GetOutlinerDefaultActorSpawnTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 63 · prototype

```
FTransform IAvaOutlinerProvider::GetOutlinerDefaultActorSpawnTransform() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844134"></a>

## IAvaOutlinerProvider::ExtendOutlinerToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 66 · function

```
void IAvaOutlinerProvider::ExtendOutlinerToolBar(UToolMenu * InToolBarMenu)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-844135"></a>

## IAvaOutlinerProvider::ExtendOutlinerItemContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 69 · function

```
void IAvaOutlinerProvider::ExtendOutlinerItemContextMenu(UToolMenu * InItemContextMenu)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-844136"></a>

## IAvaOutlinerProvider::ExtendOutlinerItemFilters

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 72 · function

```
void IAvaOutlinerProvider::ExtendOutlinerItemFilters(TArray<TSharedPtr<class IAvaOutlinerItemFilter>> & InItemFilters)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-844137"></a>

## IAvaOutlinerProvider::OnOutlinerItemCanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 75 · prototype

```
TOptional<EItemDropZone> IAvaOutlinerProvider::OnOutlinerItemCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,FAvaOutlinerItemPtr TargetItem) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844138"></a>

## IAvaOutlinerProvider::OnOutlinerItemAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 80 · prototype

```
FReply IAvaOutlinerProvider::OnOutlinerItemAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,FAvaOutlinerItemPtr TargetItem)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844139"></a>

## IAvaOutlinerProvider::NotifyOutlinerItemRenamed

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 85 · function

```
void IAvaOutlinerProvider::NotifyOutlinerItemRenamed(const FAvaOutlinerItemPtr & InItem)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-844140"></a>

## IAvaOutlinerProvider::NotifyOutlinerItemDeleted

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 88 · function

```
void IAvaOutlinerProvider::NotifyOutlinerItemDeleted(const FAvaOutlinerItemPtr & InItem)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-844141"></a>

## IAvaOutlinerProvider::NotifyOutlinerItemLockChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 91 · function

```
void IAvaOutlinerProvider::NotifyOutlinerItemLockChanged(const FAvaOutlinerItemPtr & InItem)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-844142"></a>

## IAvaOutlinerProvider::GetTransformRule

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerProvider.h, строка 94 · prototype

```
const FAttachmentTransformRules & IAvaOutlinerProvider::GetTransformRule(bool bIsPrimaryTransformRule) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844143"></a>

## IAvaOutlinerView::~IAvaOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerView.h, строка 13 · prototype

```
IAvaOutlinerView::~IAvaOutlinerView()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-844144"></a>

## IAvaOutlinerView::GetOutlinerWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerView.h, строка 16 · prototype

```
TSharedRef<SWidget> IAvaOutlinerView::GetOutlinerWidget() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844145"></a>

## IAvaOutlinerView::GetOwnerOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/IAvaOutlinerView.h, строка 18 · prototype

```
TSharedPtr<IAvaOutliner> IAvaOutlinerView::GetOwnerOutliner() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844146"></a>

## IAvaOutlinerIconCustomization::~IAvaOutlinerIconCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Icon/AvaOutlinerIconCustomization.h, строка 14 · prototype

```
IAvaOutlinerIconCustomization::~IAvaOutlinerIconCustomization()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-844147"></a>

## IAvaOutlinerIconCustomization::GetOutlinerItemIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Icon/AvaOutlinerIconCustomization.h, строка 16 · prototype

```
FName IAvaOutlinerIconCustomization::GetOutlinerItemIdentifier() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844148"></a>

## IAvaOutlinerIconCustomization::HasOverrideIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Icon/AvaOutlinerIconCustomization.h, строка 18 · prototype

```
bool IAvaOutlinerIconCustomization::HasOverrideIcon(TSharedPtr<const FAvaOutlinerItem> InOutlinerItem) const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844149"></a>

## IAvaOutlinerIconCustomization::GetOverrideIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Icon/AvaOutlinerIconCustomization.h, строка 20 · prototype

```
FSlateIcon IAvaOutlinerIconCustomization::GetOverrideIcon(TSharedPtr<const FAvaOutlinerItem> InOutlinerItem) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844150"></a>

## FAvaOutlinerObjectIconCustomization::FAvaOutlinerObjectIconCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Icon/AvaOutlinerObjectIconCustomization.h, строка 17 · prototype

```
FAvaOutlinerObjectIconCustomization::FAvaOutlinerObjectIconCustomization(const UClass * InSupportedClass)
```

[Разбор связанной реализации](symbols-0844.md#sym-843619)

<a id="sym-844151"></a>

## FAvaOutlinerObjectIconCustomization::SetOverriddenIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Icon/AvaOutlinerObjectIconCustomization.h, строка 19 · prototype

```
void FAvaOutlinerObjectIconCustomization::SetOverriddenIcon(const FOnGetOverriddenObjectIcon & InOverriddenIcon)
```

[Разбор связанной реализации](symbols-0844.md#sym-843620)

<a id="sym-844152"></a>

## FAvaOutlinerObjectIconCustomization::GetOutlinerItemIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Icon/AvaOutlinerObjectIconCustomization.h, строка 23 · prototype

```
FName FAvaOutlinerObjectIconCustomization::GetOutlinerItemIdentifier() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843621)

Комментарий исходника

```
~ Begin IAvaOutlinerIconCustomization
```

<a id="sym-844153"></a>

## FAvaOutlinerObjectIconCustomization::HasOverrideIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Icon/AvaOutlinerObjectIconCustomization.h, строка 24 · prototype

```
bool FAvaOutlinerObjectIconCustomization::HasOverrideIcon(TSharedPtr<const FAvaOutlinerItem> InOutlinerItem) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843622)

<a id="sym-844154"></a>

## FAvaOutlinerObjectIconCustomization::GetOverrideIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Icon/AvaOutlinerObjectIconCustomization.h, строка 25 · prototype

```
FSlateIcon FAvaOutlinerObjectIconCustomization::GetOverrideIcon(TSharedPtr<const FAvaOutlinerItem> InOutlinerItem) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843623)

<a id="sym-844155"></a>

## FAvaOutlinerActor::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 15 · prototype

```
FAvaOutlinerActor::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerActor,FAvaOutlinerObject)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-844156"></a>

## FAvaOutlinerActor::FAvaOutlinerActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 17 · prototype

```
FAvaOutlinerActor::FAvaOutlinerActor(IAvaOutliner & InOutliner,AActor * InActor)
```

[Разбор связанной реализации](symbols-0844.md#sym-843624)

<a id="sym-844157"></a>

## FAvaOutlinerActor::FindChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 20 · prototype

```
void FAvaOutlinerActor::FindChildren(TArray<FAvaOutlinerItemPtr> & OutChildren,bool bRecursive)
```

[Разбор связанной реализации](symbols-0844.md#sym-843625)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-844158"></a>

## FAvaOutlinerActor::GetItemProxies

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 21 · prototype

```
void FAvaOutlinerActor::GetItemProxies(TArray<TSharedPtr<FAvaOutlinerItemProxy>> & OutItemProxies)
```

[Разбор связанной реализации](symbols-0844.md#sym-843626)

<a id="sym-844159"></a>

## FAvaOutlinerActor::IsSortable

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 22 · function

```
bool FAvaOutlinerActor::IsSortable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-844160"></a>

## FAvaOutlinerActor::CanAddChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 23 · prototype

```
bool FAvaOutlinerActor::CanAddChild(const FAvaOutlinerItemPtr & InChild) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843627)

<a id="sym-844161"></a>

## FAvaOutlinerActor::OnChildrenAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 24 · prototype

```
void FAvaOutlinerActor::OnChildrenAdded(TConstArrayView<FAvaOutlinerItemPtr> InAddedChildren,const FAvaOutlinerAddItemParams & InAddItemParams)
```

[Разбор связанной реализации](symbols-0844.md#sym-843628)

<a id="sym-844162"></a>

## FAvaOutlinerActor::RemoveChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 25 · prototype

```
bool FAvaOutlinerActor::RemoveChild(const FAvaOutlinerRemoveItemParams & InRemoveItemParams)
```

[Разбор связанной реализации](symbols-0844.md#sym-843629)

<a id="sym-844163"></a>

## FAvaOutlinerActor::CanBeTopLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 26 · function

```
bool FAvaOutlinerActor::CanBeTopLevel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-844164"></a>

## FAvaOutlinerActor::IsAllowedInOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 27 · prototype

```
bool FAvaOutlinerActor::IsAllowedInOutliner() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843630)

<a id="sym-844165"></a>

## FAvaOutlinerActor::GetSupportedViewModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 28 · prototype

```
EAvaOutlinerItemViewMode FAvaOutlinerActor::GetSupportedViewModes(const FAvaOutlinerView & InOutlinerView) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843631)

<a id="sym-844166"></a>

## FAvaOutlinerActor::CanReceiveParentVisibilityPropagation

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 29 · function

```
bool FAvaOutlinerActor::CanReceiveParentVisibilityPropagation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-844167"></a>

## FAvaOutlinerActor::ShowVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 30 · function

```
bool FAvaOutlinerActor::ShowVisibility(EAvaOutlinerVisibilityType VisibilityType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-844168"></a>

## FAvaOutlinerActor::GetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 31 · prototype

```
bool FAvaOutlinerActor::GetVisibility(EAvaOutlinerVisibilityType VisibilityType) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843632)

<a id="sym-844169"></a>

## FAvaOutlinerActor::OnVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 32 · prototype

```
void FAvaOutlinerActor::OnVisibilityChanged(EAvaOutlinerVisibilityType VisibilityType,bool bNewVisibility)
```

[Разбор связанной реализации](symbols-0844.md#sym-843633)

<a id="sym-844170"></a>

## FAvaOutlinerActor::CanRename

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 33 · function

```
bool FAvaOutlinerActor::CanRename() const
```

Возвращает результат Actor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает Actor.IsValid()
```

<a id="sym-844171"></a>

## FAvaOutlinerActor::Rename

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 34 · prototype

```
bool FAvaOutlinerActor::Rename(const FString & InName)
```

[Разбор связанной реализации](symbols-0844.md#sym-843634)

<a id="sym-844172"></a>

## FAvaOutlinerActor::CanDelete

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 35 · function

```
bool FAvaOutlinerActor::CanDelete() const
```

Возвращает результат Actor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает Actor.IsValid()
```

<a id="sym-844173"></a>

## FAvaOutlinerActor::Delete

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 36 · function

```
bool FAvaOutlinerActor::Delete()
```

AST · строки 36–36

```
36 Возвращает !Actor.IsValid()
```

<a id="sym-844174"></a>

## FAvaOutlinerActor::CanLock

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 37 · function

```
bool FAvaOutlinerActor::CanLock() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-844175"></a>

## FAvaOutlinerActor::SetLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 38 · prototype

```
void FAvaOutlinerActor::SetLocked(bool bInIsLocked)
```

[Разбор связанной реализации](symbols-0844.md#sym-843635)

<a id="sym-844176"></a>

## FAvaOutlinerActor::IsLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 39 · prototype

```
bool FAvaOutlinerActor::IsLocked() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843636)

<a id="sym-844177"></a>

## FAvaOutlinerActor::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 40 · prototype

```
FText FAvaOutlinerActor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843637)

<a id="sym-844178"></a>

## FAvaOutlinerActor::GetTags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 41 · prototype

```
TArray<FName> FAvaOutlinerActor::GetTags() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843638)

<a id="sym-844179"></a>

## FAvaOutlinerActor::CanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 42 · prototype

```
TOptional<EItemDropZone> FAvaOutlinerActor::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0844.md#sym-843639)

<a id="sym-844180"></a>

## FAvaOutlinerActor::AcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 43 · prototype

```
FReply FAvaOutlinerActor::AcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0844.md#sym-843640)

<a id="sym-844181"></a>

## FAvaOutlinerActor::GetActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 46 · function

```
AActor * FAvaOutlinerActor::GetActor() const
```

AST · строки 46–46

```
46 Возвращает Actor.Get(IsIgnoringPendingKill())
```

<a id="sym-844182"></a>

## FAvaOutlinerActor::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerActor.h, строка 50 · prototype

```
void FAvaOutlinerActor::SetObject_Impl(UObject * InObject)
```

[Разбор связанной реализации](symbols-0844.md#sym-843641)

Комментарий исходника

```
~ Begin FAvaOutlinerObjectItem
```

<a id="sym-844183"></a>

## FAvaOutlinerComponent::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 15 · prototype

```
FAvaOutlinerComponent::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerComponent,FAvaOutlinerObject)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-844184"></a>

## FAvaOutlinerComponent::FAvaOutlinerComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 17 · prototype

```
FAvaOutlinerComponent::FAvaOutlinerComponent(IAvaOutliner & InOutliner,USceneComponent * InComponent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843642)

<a id="sym-844185"></a>

## FAvaOutlinerComponent::FindChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 20 · prototype

```
void FAvaOutlinerComponent::FindChildren(TArray<FAvaOutlinerItemPtr> & OutChildren,bool bRecursive)
```

[Разбор связанной реализации](symbols-0844.md#sym-843643)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-844186"></a>

## FAvaOutlinerComponent::GetItemProxies

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 21 · prototype

```
void FAvaOutlinerComponent::GetItemProxies(TArray<TSharedPtr<FAvaOutlinerItemProxy>> & OutItemProxies)
```

[Разбор связанной реализации](symbols-0844.md#sym-843644)

<a id="sym-844187"></a>

## FAvaOutlinerComponent::CanAddChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 22 · prototype

```
bool FAvaOutlinerComponent::CanAddChild(const FAvaOutlinerItemPtr & InChild) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843645)

<a id="sym-844188"></a>

## FAvaOutlinerComponent::OnChildrenAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 23 · prototype

```
void FAvaOutlinerComponent::OnChildrenAdded(TConstArrayView<FAvaOutlinerItemPtr> InAddedChildren,const FAvaOutlinerAddItemParams & InAddItemParams)
```

[Разбор связанной реализации](symbols-0844.md#sym-843646)

<a id="sym-844189"></a>

## FAvaOutlinerComponent::RemoveChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 24 · prototype

```
bool FAvaOutlinerComponent::RemoveChild(const FAvaOutlinerRemoveItemParams & InRemoveItemParams)
```

[Разбор связанной реализации](symbols-0844.md#sym-843647)

<a id="sym-844190"></a>

## FAvaOutlinerComponent::GetSupportedViewModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 25 · prototype

```
EAvaOutlinerItemViewMode FAvaOutlinerComponent::GetSupportedViewModes(const FAvaOutlinerView & InOutlinerView) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843648)

<a id="sym-844191"></a>

## FAvaOutlinerComponent::IsAllowedInOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 26 · prototype

```
bool FAvaOutlinerComponent::IsAllowedInOutliner() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843649)

<a id="sym-844192"></a>

## FAvaOutlinerComponent::GenerateLabelWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 27 · prototype

```
TSharedRef<SWidget> FAvaOutlinerComponent::GenerateLabelWidget(const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0844.md#sym-843650)

<a id="sym-844193"></a>

## FAvaOutlinerComponent::CanReceiveParentVisibilityPropagation

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 28 · function

```
bool FAvaOutlinerComponent::CanReceiveParentVisibilityPropagation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-844194"></a>

## FAvaOutlinerComponent::ShowVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 29 · function

```
bool FAvaOutlinerComponent::ShowVisibility(EAvaOutlinerVisibilityType VisibilityType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-844195"></a>

## FAvaOutlinerComponent::GetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 30 · prototype

```
bool FAvaOutlinerComponent::GetVisibility(EAvaOutlinerVisibilityType VisibilityType) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843651)

<a id="sym-844196"></a>

## FAvaOutlinerComponent::OnVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 31 · prototype

```
void FAvaOutlinerComponent::OnVisibilityChanged(EAvaOutlinerVisibilityType VisibilityType,bool bNewVisibility)
```

[Разбор связанной реализации](symbols-0844.md#sym-843652)

<a id="sym-844197"></a>

## FAvaOutlinerComponent::CanRename

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 32 · function

```
bool FAvaOutlinerComponent::CanRename() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-844198"></a>

## FAvaOutlinerComponent::GetItemColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 33 · prototype

```
FLinearColor FAvaOutlinerComponent::GetItemColor() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843653)

<a id="sym-844199"></a>

## FAvaOutlinerComponent::GetTags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 34 · prototype

```
TArray<FName> FAvaOutlinerComponent::GetTags() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843654)

<a id="sym-844200"></a>

## FAvaOutlinerComponent::GetComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 37 · function

```
USceneComponent * FAvaOutlinerComponent::GetComponent() const
```

AST · строки 37–37

```
37 Возвращает Component.Get(IsIgnoringPendingKill())
```

<a id="sym-844201"></a>

## FAvaOutlinerComponent::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponent.h, строка 41 · prototype

```
void FAvaOutlinerComponent::SetObject_Impl(UObject * InObject)
```

[Разбор связанной реализации](symbols-0844.md#sym-843655)

Комментарий исходника

```
~ Begin FAvaOutlinerObjectItem
```

<a id="sym-844202"></a>

## FAvaOutlinerComponentProxy::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponentProxy.h, строка 10 · prototype

```
FAvaOutlinerComponentProxy::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerComponentProxy,FAvaOutlinerItemProxy)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-844203"></a>

## FAvaOutlinerComponentProxy::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponentProxy.h, строка 15 · prototype

```
FText FAvaOutlinerComponentProxy::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843657)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-844204"></a>

## FAvaOutlinerComponentProxy::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponentProxy.h, строка 16 · prototype

```
FSlateIcon FAvaOutlinerComponentProxy::GetIcon() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843658)

<a id="sym-844205"></a>

## FAvaOutlinerComponentProxy::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponentProxy.h, строка 17 · prototype

```
FText FAvaOutlinerComponentProxy::GetIconTooltipText() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843659)

<a id="sym-844206"></a>

## FAvaOutlinerComponentProxy::GetSupportedViewModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponentProxy.h, строка 18 · prototype

```
EAvaOutlinerItemViewMode FAvaOutlinerComponentProxy::GetSupportedViewModes(const FAvaOutlinerView & InOutlinerView) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843660)

<a id="sym-844207"></a>

## FAvaOutlinerComponentProxy::GetProxiedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerComponentProxy.h, строка 22 · prototype

```
void FAvaOutlinerComponentProxy::GetProxiedItems(const TSharedRef<IAvaOutlinerItem> & InParent,TArray<FAvaOutlinerItemPtr> & OutChildren,bool bInRecursive)
```

[Разбор связанной реализации](symbols-0844.md#sym-843661)

Комментарий исходника

```
~ Begin FAvaOutlinerItemProxy
```

<a id="sym-844208"></a>

## FAvaOutlinerItem::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 18 · prototype

```
FAvaOutlinerItem::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerItem,IAvaOutlinerItem)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-844209"></a>

## FAvaOutlinerItem::FAvaOutlinerItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 20 · prototype

```
FAvaOutlinerItem::FAvaOutlinerItem(IAvaOutliner & InOutliner)
```

[Разбор связанной реализации](symbols-0844.md#sym-843664)

<a id="sym-844210"></a>

## FAvaOutlinerItem::GetOwnerOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 25 · prototype

```
TSharedRef<IAvaOutliner> FAvaOutlinerItem::GetOwnerOutliner() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843666)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-844211"></a>

## FAvaOutlinerItem::IsItemValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 26 · prototype

```
bool FAvaOutlinerItem::IsItemValid() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843667)

<a id="sym-844212"></a>

## FAvaOutlinerItem::RefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 27 · prototype

```
void FAvaOutlinerItem::RefreshChildren()
```

[Разбор связанной реализации](symbols-0844.md#sym-843668)

<a id="sym-844213"></a>

## FAvaOutlinerItem::GetChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 28 · function

```
const TArray<FAvaOutlinerItemPtr> & FAvaOutlinerItem::GetChildren() const
```

Границы Ctags · строки 28–28

```
28 Возвращает Children
```

<a id="sym-844214"></a>

## FAvaOutlinerItem::FindChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 29 · prototype

```
void FAvaOutlinerItem::FindChildren(TArray<FAvaOutlinerItemPtr> & OutChildren,bool bRecursive)
```

[Разбор связанной реализации](symbols-0844.md#sym-843670)

<a id="sym-844215"></a>

## FAvaOutlinerItem::GetChildrenMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 30 · function

```
TArray<FAvaOutlinerItemPtr> & FAvaOutlinerItem::GetChildrenMutable()
```

Границы Ctags · строки 30–30

```
30 Возвращает Children
```

<a id="sym-844216"></a>

## FAvaOutlinerItem::IsSortable

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 31 · function

```
bool FAvaOutlinerItem::IsSortable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-844217"></a>

## FAvaOutlinerItem::CanAddChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 32 · prototype

```
bool FAvaOutlinerItem::CanAddChild(const FAvaOutlinerItemPtr & InChild) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843671)

<a id="sym-844218"></a>

## FAvaOutlinerItem::AddChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 33 · prototype

```
TArray<FAvaOutlinerItemPtr> FAvaOutlinerItem::AddChildren(const FAvaOutlinerAddItemParams & InAddItemParams)
```

[Разбор связанной реализации](symbols-0844.md#sym-843672)

<a id="sym-844219"></a>

## FAvaOutlinerItem::RemoveChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 34 · prototype

```
bool FAvaOutlinerItem::RemoveChild(const FAvaOutlinerRemoveItemParams & InRemoveItemParams)
```

[Разбор связанной реализации](symbols-0844.md#sym-843673)

<a id="sym-844220"></a>

## FAvaOutlinerItem::GetParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 35 · function

```
FAvaOutlinerItemPtr FAvaOutlinerItem::GetParent() const
```

Возвращает результат ParentWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает ParentWeak.Pin()
```

<a id="sym-844221"></a>

## FAvaOutlinerItem::CanBeTopLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 36 · function

```
bool FAvaOutlinerItem::CanBeTopLevel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-844222"></a>

## FAvaOutlinerItem::SetParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 37 · prototype

```
void FAvaOutlinerItem::SetParent(FAvaOutlinerItemPtr InParent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843674)

<a id="sym-844223"></a>

## FAvaOutlinerItem::IsAllowedInOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 38 · function

```
bool FAvaOutlinerItem::IsAllowedInOutliner() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-844224"></a>

## FAvaOutlinerItem::GetSupportedViewModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 39 · prototype

```
EAvaOutlinerItemViewMode FAvaOutlinerItem::GetSupportedViewModes(const FAvaOutlinerView & InOutlinerView) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843675)

<a id="sym-844225"></a>

## FAvaOutlinerItem::GetItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 40 · prototype

```
FAvaOutlinerItemId FAvaOutlinerItem::GetItemId() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843676)

<a id="sym-844226"></a>

## FAvaOutlinerItem::GetIconBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 41 · prototype

```
const FSlateBrush * FAvaOutlinerItem::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843677)

<a id="sym-844227"></a>

## FAvaOutlinerItem::GenerateLabelWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 42 · prototype

```
TSharedRef<SWidget> FAvaOutlinerItem::GenerateLabelWidget(const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0844.md#sym-843678)

<a id="sym-844228"></a>

## FAvaOutlinerItem::ShowVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 43 · function

```
bool FAvaOutlinerItem::ShowVisibility(EAvaOutlinerVisibilityType VisibilityType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-844229"></a>

## FAvaOutlinerItem::CanReceiveParentVisibilityPropagation

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 44 · function

```
bool FAvaOutlinerItem::CanReceiveParentVisibilityPropagation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-844230"></a>

## FAvaOutlinerItem::GetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 45 · function

```
bool FAvaOutlinerItem::GetVisibility(EAvaOutlinerVisibilityType VisibilityType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-844231"></a>

## FAvaOutlinerItem::CanAutoExpand

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 46 · function

```
bool FAvaOutlinerItem::CanAutoExpand() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-844232"></a>

## FAvaOutlinerItem::CanRename

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 47 · function

```
bool FAvaOutlinerItem::CanRename() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-844233"></a>

## FAvaOutlinerItem::Rename

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 48 · prototype

```
bool FAvaOutlinerItem::Rename(const FString & InName)
```

[Разбор связанной реализации](symbols-0844.md#sym-843679)

<a id="sym-844234"></a>

## FAvaOutlinerItem::CanDelete

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 49 · function

```
bool FAvaOutlinerItem::CanDelete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-844235"></a>

## FAvaOutlinerItem::Delete

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 50 · prototype

```
bool FAvaOutlinerItem::Delete()
```

[Разбор связанной реализации](symbols-0844.md#sym-843680)

<a id="sym-844236"></a>

## FAvaOutlinerItem::CanLock

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 51 · function

```
bool FAvaOutlinerItem::CanLock() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-844237"></a>

## FAvaOutlinerItem::SetLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 52 · prototype

```
void FAvaOutlinerItem::SetLocked(bool bInIsLocked)
```

[Разбор связанной реализации](symbols-0844.md#sym-843681)

<a id="sym-844238"></a>

## FAvaOutlinerItem::IsLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 53 · function

```
bool FAvaOutlinerItem::IsLocked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-844239"></a>

## FAvaOutlinerItem::AddFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 54 · prototype

```
void FAvaOutlinerItem::AddFlags(EAvaOutlinerItemFlags Flags)
```

[Разбор связанной реализации](symbols-0844.md#sym-843682)

<a id="sym-844240"></a>

## FAvaOutlinerItem::RemoveFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 55 · prototype

```
void FAvaOutlinerItem::RemoveFlags(EAvaOutlinerItemFlags Flags)
```

[Разбор связанной реализации](symbols-0844.md#sym-843683)

<a id="sym-844241"></a>

## FAvaOutlinerItem::HasAnyFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 56 · prototype

```
bool FAvaOutlinerItem::HasAnyFlags(EAvaOutlinerItemFlags Flags) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843684)

<a id="sym-844242"></a>

## FAvaOutlinerItem::HasAllFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 57 · prototype

```
bool FAvaOutlinerItem::HasAllFlags(EAvaOutlinerItemFlags Flags) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843685)

<a id="sym-844243"></a>

## FAvaOutlinerItem::SetFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 58 · function

```
void FAvaOutlinerItem::SetFlags(EAvaOutlinerItemFlags InFlags)
```

Выполняет присваивание ItemFlags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в ItemFlags значение InFlags
```

<a id="sym-844244"></a>

## FAvaOutlinerItem::GetFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 59 · function

```
EAvaOutlinerItemFlags FAvaOutlinerItem::GetFlags() const
```

AST · строки 59–59

```
59 Возвращает ItemFlags
```

<a id="sym-844245"></a>

## FAvaOutlinerItem::GetColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 60 · prototype

```
TOptional<FAvaOutlinerColorPair> FAvaOutlinerItem::GetColor(bool bRecurse=true) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843686)

<a id="sym-844246"></a>

## FAvaOutlinerItem::CanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 61 · prototype

```
TOptional<EItemDropZone> FAvaOutlinerItem::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0844.md#sym-843687)

<a id="sym-844247"></a>

## FAvaOutlinerItem::AcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 62 · prototype

```
FReply FAvaOutlinerItem::AcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0844.md#sym-843688)

<a id="sym-844248"></a>

## FAvaOutlinerItem::GetItemColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 63 · prototype

```
FLinearColor FAvaOutlinerItem::GetItemColor() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843689)

<a id="sym-844249"></a>

## FAvaOutlinerItem::OnRenameAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 64 · function

```
FOnRenameAction & FAvaOutlinerItem::OnRenameAction()
```

Границы Ctags · строки 64–64

```
64 Возвращает OnRenameActionDelegate
```

<a id="sym-844250"></a>

## FAvaOutlinerItem::OnExpansionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 65 · function

```
FOnExpansionChanged & FAvaOutlinerItem::OnExpansionChanged()
```

Границы Ctags · строки 65–65

```
65 Возвращает OnExpansionChangedDelegate
```

<a id="sym-844251"></a>

## FAvaOutlinerItem::CalculateItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 70 · prototype

```
FAvaOutlinerItemId FAvaOutlinerItem::CalculateItemId() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844252"></a>

## FAvaOutlinerItem::RecalculateItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 73 · prototype

```
void FAvaOutlinerItem::RecalculateItemId()
```

[Разбор связанной реализации](symbols-0844.md#sym-843690)

Комментарий исходника

```
Sets the ItemId member var to what CalculateItemId returns
```

<a id="sym-844253"></a>

## FAvaOutlinerItem::AddChildChecked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 77 · function

```
void FAvaOutlinerItem::AddChildChecked(const FAvaOutlinerAddItemParams & InAddItemParams)
```

Передаёт управление AddChildrenInternal с аргументами InAddItemParams. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает AddChildrenInternal(InAddItemParams)
```

<a id="sym-844254"></a>

## FAvaOutlinerItem::AddChildrenInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 83 · prototype

```
TArray<FAvaOutlinerItemPtr> FAvaOutlinerItem::AddChildrenInternal(const FAvaOutlinerAddItemParams & InAddItemParams)
```

[Разбор связанной реализации](symbols-0844.md#sym-843691)

Комментарий исходника

```
The actual implementation of putting the given Item under the Children array
```

<a id="sym-844255"></a>

## FAvaOutlinerItem::RemoveChildChecked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 86 · prototype

```
bool FAvaOutlinerItem::RemoveChildChecked(const FAvaOutlinerRemoveItemParams & InRemoveItemParams)
```

[Разбор связанной реализации](symbols-0844.md#sym-843693)

Комментарий исходника

```
The actual implementation of removing the given item from the Children array
```

<a id="sym-844256"></a>

## FAvaOutlinerItem::HandleNewSortableChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 89 · prototype

```
void FAvaOutlinerItem::HandleNewSortableChildren(TArray<FAvaOutlinerItemPtr> InSortableChildren)
```

[Разбор связанной реализации](symbols-0844.md#sym-843694)

Комментарий исходника

```
Careful handling of multiple children being detected and added to this item children array
```

<a id="sym-844257"></a>

## FAvaOutlinerItem::CreateItemsFromAssetDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItem.h, строка 92 · prototype

```
FReply FAvaOutlinerItem::CreateItemsFromAssetDrop(const TSharedPtr<FAssetDragDropOp> & AssetDragDropOp,EItemDropZone DropZone,ULevel * Level)
```

[Разбор связанной реализации](symbols-0844.md#sym-843696)

Комментарий исходника

```
Handling when an Asset from Content Browser has been dragged on to this item
```

<a id="sym-844258"></a>

## FAvaOutlinerItemId::FAvaOutlinerItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemId.h, строка 17 · prototype

```
FAvaOutlinerItemId::FAvaOutlinerItemId()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-844259"></a>

## FAvaOutlinerItemId::FAvaOutlinerItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemId.h, строка 24 · function

```
FAvaOutlinerItemId::FAvaOutlinerItemId(const UObject * InObject)
```

AST · строки 24–28

```
26 Записывает в Id значение GetObjectPath(InObject)
27 Вызывает CalculateTypeHash()
```

<a id="sym-844260"></a>

## FAvaOutlinerItemId::FAvaOutlinerItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemId.h, строка 45 · function

```
FAvaOutlinerItemId::FAvaOutlinerItemId(const UObject * InObject,const FAvaOutlinerItemPtr & InReferencingItem,const FString & InReferencingId)
```

AST · строки 45–51

```
46 Инициализирует — : FAvaOutlinerItemId(InReferencingItem->GetItemId())
48 Обновляет Id операцией += с TEXT(",") + GetObjectPath(InObject) + TEXT(",") + InReferencingId
50 Вызывает CalculateTypeHash()
```

<a id="sym-844261"></a>

## FAvaOutlinerItemId::FAvaOutlinerItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemId.h, строка 59 · function

```
FAvaOutlinerItemId::FAvaOutlinerItemId(const FAvaOutlinerItemPtr & InParentItem,const IAvaOutlinerItemProxyFactory & InItemProxyFactory)
```

AST · строки 59–64

```
60 Инициализирует — : FAvaOutlinerItemId(InParentItem->GetItemId())
62 Обновляет Id операцией += с TEXT(",") + InItemProxyFactory.GetItemProxyTypeName().ToString()
63 Вызывает CalculateTypeHash()
```

<a id="sym-844262"></a>

## FAvaOutlinerItemId::FAvaOutlinerItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemId.h, строка 71 · function

```
FAvaOutlinerItemId::FAvaOutlinerItemId(const FAvaOutlinerItemPtr & InParentItem,const IAvaOutlinerItem & InItemProxy)
```

AST · строки 71–76

```
72 Инициализирует — : FAvaOutlinerItemId(InParentItem->GetItemId())
74 Обновляет Id операцией += с TEXT(",") + InItemProxy.GetTypeId().ToString()
75 Вызывает CalculateTypeHash()
```

<a id="sym-844263"></a>

## FAvaOutlinerItemId::FAvaOutlinerItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemId.h, строка 79 · function

```
FAvaOutlinerItemId::FAvaOutlinerItemId(const FString & InUniqueId)
```

AST · строки 79–83

```
81 Записывает в Id значение InUniqueId
82 Вызывает CalculateTypeHash()
```

<a id="sym-844264"></a>

## FAvaOutlinerItemId::FAvaOutlinerItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemId.h, строка 85 · function

```
FAvaOutlinerItemId::FAvaOutlinerItemId(const FAvaOutlinerItemId & Other)
```

AST · строки 85–88

```
87 Записывает в *this значение Other
```

<a id="sym-844265"></a>

## FAvaOutlinerItemId::FAvaOutlinerItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemId.h, строка 90 · function

```
FAvaOutlinerItemId::FAvaOutlinerItemId(FAvaOutlinerItemId && Other)
```

AST · строки 90–93

```
92 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-844266"></a>

## FAvaOutlinerItemId::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemId.h, строка 95 · function

```
FAvaOutlinerItemId & FAvaOutlinerItemId::operator =(const FAvaOutlinerItemId & Other)
```

Границы Ctags · строки 95–100

```
97 Записывает в Id значение Other.Id
98 Вызывает CalculateTypeHash()
99 Возвращает *this
```

<a id="sym-844267"></a>

## FAvaOutlinerItemId::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemId.h, строка 102 · function

```
FAvaOutlinerItemId & FAvaOutlinerItemId::operator =(FAvaOutlinerItemId && Other)
```

Границы Ctags · строки 102–107

```
104 Вызывает Swap(*this, Other)
105 Вызывает CalculateTypeHash()
106 Возвращает *this
```

<a id="sym-844268"></a>

## FAvaOutlinerItemId::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemId.h, строка 109 · function

```
bool FAvaOutlinerItemId::operator ==(const FAvaOutlinerItemId & Other) const
```

AST · строки 109–112

```
111 Возвращает Id == Other.Id && CachedHash == Other.CachedHash
```

<a id="sym-844269"></a>

## FAvaOutlinerItemId::operator !=

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemId.h, строка 114 · function

```
bool FAvaOutlinerItemId::operator !=(const FAvaOutlinerItemId & Other) const
```

AST · строки 114–117

```
116 Возвращает !(*this == Other)
```

<a id="sym-844270"></a>

## FAvaOutlinerItemId::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemId.h, строка 120 · function

```
bool FAvaOutlinerItemId::IsValid() const
```

AST · строки 120–120

```
120 Возвращает bHasCachedHash
```

<a id="sym-844271"></a>

## GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemId.h, строка 122 · function

```
uint32 GetTypeHash(const FAvaOutlinerItemId & ItemId)
```

AST · строки 122–125

```
124 Возвращает ItemId.CachedHash
```

<a id="sym-844272"></a>

## FAvaOutlinerItemId::GetStringId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemId.h, строка 127 · function

```
FString FAvaOutlinerItemId::GetStringId() const
```

AST · строки 127–127

```
127 Возвращает Id
```

<a id="sym-844273"></a>

## FAvaOutlinerItemId::GetObjectPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemId.h, строка 130 · function

```
FString FAvaOutlinerItemId::GetObjectPath(const UObject * InObject) const
```

AST · строки 130–133

```
132 Возвращает FSoftObjectPath(InObject).ToString()
```

<a id="sym-844274"></a>

## FAvaOutlinerItemId::CalculateTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemId.h, строка 135 · function

```
void FAvaOutlinerItemId::CalculateTypeHash()
```

AST · строки 135–139

```
137 Записывает в CachedHash значение GetTypeHash(Id)
138 Записывает в bHasCachedHash значение true
```

<a id="sym-844275"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemParameters.h, строка 21 · prototype

```
ENUM_CLASS_FLAGS(EAvaOutlinerAddItemFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-844276"></a>

## FAvaOutlinerAddItemParams::FAvaOutlinerAddItemParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemParameters.h, строка 27 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAvaOutlinerAddItemParams::FAvaOutlinerAddItemParams()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-844277"></a>

## FAvaOutlinerAddItemParams::~FAvaOutlinerAddItemParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemParameters.h, строка 28 · prototype

```
FAvaOutlinerAddItemParams::~FAvaOutlinerAddItemParams()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-844278"></a>

## FAvaOutlinerAddItemParams::FAvaOutlinerAddItemParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemParameters.h, строка 29 · prototype

```
FAvaOutlinerAddItemParams::FAvaOutlinerAddItemParams(const FAvaOutlinerAddItemParams &)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-844279"></a>

## FAvaOutlinerAddItemParams::FAvaOutlinerAddItemParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemParameters.h, строка 30 · prototype

```
FAvaOutlinerAddItemParams::FAvaOutlinerAddItemParams(FAvaOutlinerAddItemParams &&)
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-844280"></a>

## FAvaOutlinerAddItemParams::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemParameters.h, строка 31 · prototype

```
FAvaOutlinerAddItemParams & FAvaOutlinerAddItemParams::operator =(const FAvaOutlinerAddItemParams &)
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-844281"></a>

## FAvaOutlinerAddItemParams::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemParameters.h, строка 32 · prototype

```
FAvaOutlinerAddItemParams & FAvaOutlinerAddItemParams::operator =(FAvaOutlinerAddItemParams &&)
```

Явное объявление · строки 32–32

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-844282"></a>

## FAvaOutlinerAddItemParams::FAvaOutlinerAddItemParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemParameters.h, строка 35 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FAvaOutlinerAddItemParams::FAvaOutlinerAddItemParams(const FAvaOutlinerItemPtr & InItem,EAvaOutlinerAddItemFlags InFlags=EAvaOutlinerAddItemFlags::None,const FAvaOutlinerItemPtr & InRelativeItem=nullptr,TOptional<EItemDropZone> InRelativeDropZone=TOptional<EItemDropZone> ())
```

AST · строки 35–47

```
39 Инициализирует — : RelativeItem(InRelativeItem) , RelativeDropZone(InRelativeDropZone) , Flags(InFlags)
43 Если (InItem.IsValid())
45   Вызывает Items.Add(InItem)
```

<a id="sym-844283"></a>

## FAvaOutlinerRemoveItemParams::FAvaOutlinerRemoveItemParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemParameters.h, строка 73 · function

```
FAvaOutlinerRemoveItemParams::FAvaOutlinerRemoveItemParams(const FAvaOutlinerItemPtr & InItem=nullptr)
```

AST · строки 73–76

```
74 Инициализирует — : Item(InItem)
75 Пустое тело функции.
```

<a id="sym-844284"></a>

## FAvaOutlinerItemProxy::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemProxy.h, строка 17 · prototype

```
FAvaOutlinerItemProxy::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerItemProxy,FAvaOutlinerItem)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-844285"></a>

## FAvaOutlinerItemProxy::FAvaOutlinerItemProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemProxy.h, строка 19 · prototype

```
FAvaOutlinerItemProxy::FAvaOutlinerItemProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

[Разбор связанной реализации](symbols-0844.md#sym-843697)

<a id="sym-844286"></a>

## FAvaOutlinerItemProxy::IsItemValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemProxy.h, строка 22 · prototype

```
bool FAvaOutlinerItemProxy::IsItemValid() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843698)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-844287"></a>

## FAvaOutlinerItemProxy::FindChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemProxy.h, строка 23 · prototype

```
void FAvaOutlinerItemProxy::FindChildren(TArray<FAvaOutlinerItemPtr> & OutChildren,bool bRecursive)
```

[Разбор связанной реализации](symbols-0844.md#sym-843699)

<a id="sym-844288"></a>

## FAvaOutlinerItemProxy::SetParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemProxy.h, строка 24 · prototype

```
void FAvaOutlinerItemProxy::SetParent(FAvaOutlinerItemPtr InParent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843700)

<a id="sym-844289"></a>

## FAvaOutlinerItemProxy::GetSupportedViewModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemProxy.h, строка 25 · prototype

```
EAvaOutlinerItemViewMode FAvaOutlinerItemProxy::GetSupportedViewModes(const FAvaOutlinerView & InOutlinerView) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843701)

<a id="sym-844290"></a>

## FAvaOutlinerItemProxy::CanAutoExpand

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemProxy.h, строка 26 · prototype

```
bool FAvaOutlinerItemProxy::CanAutoExpand() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843702)

<a id="sym-844291"></a>

## FAvaOutlinerItemProxy::GetClassName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemProxy.h, строка 27 · function

```
FText FAvaOutlinerItemProxy::GetClassName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FText::GetEmpty()
```

<a id="sym-844292"></a>

## FAvaOutlinerItemProxy::SetPriority

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemProxy.h, строка 30 · function

```
void FAvaOutlinerItemProxy::SetPriority(uint32 InPriority)
```

Выполняет присваивание Priority из InPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в Priority значение InPriority
```

<a id="sym-844293"></a>

## FAvaOutlinerItemProxy::GetPriority

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemProxy.h, строка 32 · function

```
uint32 FAvaOutlinerItemProxy::GetPriority() const
```

AST · строки 32–32

```
32 Возвращает Priority
```

<a id="sym-844294"></a>

## FAvaOutlinerItemProxy::GetProxiedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemProxy.h, строка 35 · prototype

```
void FAvaOutlinerItemProxy::GetProxiedItems(const TSharedRef<IAvaOutlinerItem> & InParent,TArray<FAvaOutlinerItemPtr> & OutChildren,bool bInRecursive)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844295"></a>

## FAvaOutlinerItemProxy::CalculateItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemProxy.h, строка 39 · prototype

```
FAvaOutlinerItemId FAvaOutlinerItemProxy::CalculateItemId() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843703)

Комментарий исходника

```
~ Begin FAvaOutlinerItem
```

<a id="sym-844296"></a>

## UE::AvaOutliner::CompareOutlinerItemOrder

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemUtils.h, строка 14 · prototype

```
bool UE::AvaOutliner::CompareOutlinerItemOrder(const FAvaOutlinerItemPtr & A,const FAvaOutlinerItemPtr & B)
```

[Разбор связанной реализации](symbols-0844.md#sym-843704)

Комментарий исходника

```
Compares the absolute order of the items in the Outliner and returns true if A comes before B in the outliner.
Useful to use when sorting Items.
```

<a id="sym-844297"></a>

## UE::AvaOutliner::SplitItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerItemUtils.h, строка 17 · prototype

```
void UE::AvaOutliner::SplitItems(const TArray<FAvaOutlinerItemPtr> & InItems,TArray<FAvaOutlinerItemPtr> & OutSortable,TArray<FAvaOutlinerItemPtr> & OutUnsortable)
```

[Разбор связанной реализации](symbols-0844.md#sym-843705)

Комментарий исходника

```
Returns two subset arrays of Items: one is containing only Sortable Items and the other Non Sortable Items
```

<a id="sym-844298"></a>

## FAvaOutlinerLevel::FAvaOutlinerLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.cpp, строка 12 · function

```
FAvaOutlinerLevel::FAvaOutlinerLevel(IAvaOutliner & InOutliner,ULevel * InLevel)
```

AST · строки 12–16

```
13 Инициализирует — : Super(InOutliner, InLevel) , LevelWeak(InLevel)
15 Пустое тело функции.
```

<a id="sym-844299"></a>

## FAvaOutlinerLevel::FindChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.cpp, строка 18 · function

```
void FAvaOutlinerLevel::FindChildren(TArray<FAvaOutlinerItemPtr> & OutChildren,bool bRecursive)
```

AST · строки 18–47

```
20 Вызывает Super::FindChildren(OutChildren, bRecursive)
22 Объявляет — ULevel* const Level = GetLevel();
23 Если (!Level)
25   Завершает вызов без значения
28 Вызывает OutChildren.Reserve(OutChildren.Num() + Level->Actors.Num())
30 Перебор — for (AActor* Actor : Level->Actors)
33   Если (!Actor || Actor->GetSceneOutlinerParent())
35     Переходит к следующей итерации — continue;
38   Объявляет — const FAvaOutlinerItemPtr ActorItem = Outliner.FindOrAdd<FAvaOutlinerActor>(Actor);
40   Объявляет — const FAvaOutlinerItemFlagGuard Guard(ActorItem, EAvaOutlinerItemFlags::IgnorePendingKill);
41   Вызывает OutChildren.Add(ActorItem)
42   Если (bRecursive)
44     Вызывает ActorItem->FindChildren(OutChildren, bRecursive)
```

<a id="sym-844300"></a>

## FAvaOutlinerLevel::RemoveChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.cpp, строка 49 · function

```
bool FAvaOutlinerLevel::RemoveChild(const FAvaOutlinerRemoveItemParams & InRemoveItemParams)
```

Возвращает результат Super::RemoveChild с аргументами InRemoveItemParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–53

```
52 Возвращает Super::RemoveChild(InRemoveItemParams)
```

<a id="sym-844301"></a>

## FAvaOutlinerLevel::GetSupportedViewModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.cpp, строка 55 · function

```
EAvaOutlinerItemViewMode FAvaOutlinerLevel::GetSupportedViewModes(const FAvaOutlinerView & InOutlinerView) const
```

AST · строки 55–60

```
59 Возвращает EAvaOutlinerItemViewMode::ItemTree | ~EAvaOutlinerItemViewMode::HorizontalItemList
```

<a id="sym-844302"></a>

## FAvaOutlinerLevel::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.cpp, строка 62 · function

```
FText FAvaOutlinerLevel::GetDisplayName() const
```

AST · строки 62–78

```
64 Объявляет — ULevel* Level = GetLevel();
65 Если (!Level)
67   Возвращает FText::GetEmpty()
70 Объявляет — UWorld* OwningWorld = Level->GetWorld();
71 Объявляет — UWorld* OuterWorld = Level->GetTypedOuter<UWorld>();
72 Если (!OwningWorld || !OuterWorld || OwningWorld == OuterWorld)
74   Возвращает FText::FromString(Level->GetName())
77 Возвращает FText::FromString(OuterWorld->GetName())
```

<a id="sym-844303"></a>

## FAvaOutlinerLevel::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.cpp, строка 80 · function

```
FSlateIcon FAvaOutlinerLevel::GetIcon() const
```

AST · строки 80–83

```
82 Возвращает FSlateIconFinder::FindIconForClass(UWorld::StaticClass())
```

<a id="sym-844304"></a>

## FAvaOutlinerLevel::CanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.cpp, строка 85 · function

```
TOptional<EItemDropZone> FAvaOutlinerLevel::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

AST · строки 85–88

```
87 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-844305"></a>

## FAvaOutlinerLevel::AcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.cpp, строка 90 · function

```
FReply FAvaOutlinerLevel::AcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает FReply::Unhandled()
```

<a id="sym-844306"></a>

## FAvaOutlinerLevel::GetLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.cpp, строка 95 · function

```
ULevel * FAvaOutlinerLevel::GetLevel() const
```

AST · строки 95–98

```
97 Возвращает LevelWeak.Get(IsIgnoringPendingKill())
```

<a id="sym-844307"></a>

## FAvaOutlinerLevel::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.cpp, строка 100 · function

```
void FAvaOutlinerLevel::SetObject_Impl(UObject * InObject)
```

AST · строки 100–104

```
102 Вызывает Super::SetObject_Impl(InObject)
103 Записывает в LevelWeak значение Cast<ULevel>(InObject)
```

<a id="sym-844308"></a>

## FAvaOutlinerLevel::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.h, строка 15 · prototype

```
FAvaOutlinerLevel::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerLevel,FAvaOutlinerObject)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-844309"></a>

## FAvaOutlinerLevel::FAvaOutlinerLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.h, строка 17 · prototype

```
FAvaOutlinerLevel::FAvaOutlinerLevel(IAvaOutliner & InOutliner,ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0845.md#sym-844298)

<a id="sym-844310"></a>

## FAvaOutlinerLevel::FindChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.h, строка 20 · prototype

```
void FAvaOutlinerLevel::FindChildren(TArray<FAvaOutlinerItemPtr> & OutChildren,bool bRecursive)
```

[Разбор связанной реализации](symbols-0845.md#sym-844299)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-844311"></a>

## FAvaOutlinerLevel::RemoveChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.h, строка 21 · prototype

```
bool FAvaOutlinerLevel::RemoveChild(const FAvaOutlinerRemoveItemParams & InRemoveItemParams)
```

[Разбор связанной реализации](symbols-0845.md#sym-844300)

<a id="sym-844312"></a>

## FAvaOutlinerLevel::GetSupportedViewModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.h, строка 22 · prototype

```
EAvaOutlinerItemViewMode FAvaOutlinerLevel::GetSupportedViewModes(const FAvaOutlinerView & InOutlinerView) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844301)

<a id="sym-844313"></a>

## FAvaOutlinerLevel::CanBeTopLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.h, строка 23 · function

```
bool FAvaOutlinerLevel::CanBeTopLevel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-844314"></a>

## FAvaOutlinerLevel::CanRename

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.h, строка 24 · function

```
bool FAvaOutlinerLevel::CanRename() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-844315"></a>

## FAvaOutlinerLevel::CanLock

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.h, строка 25 · function

```
bool FAvaOutlinerLevel::CanLock() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-844316"></a>

## FAvaOutlinerLevel::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.h, строка 26 · prototype

```
FText FAvaOutlinerLevel::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844302)

<a id="sym-844317"></a>

## FAvaOutlinerLevel::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.h, строка 27 · prototype

```
FSlateIcon FAvaOutlinerLevel::GetIcon() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844303)

<a id="sym-844318"></a>

## FAvaOutlinerLevel::CanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.h, строка 28 · prototype

```
TOptional<EItemDropZone> FAvaOutlinerLevel::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0845.md#sym-844304)

<a id="sym-844319"></a>

## FAvaOutlinerLevel::AcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.h, строка 29 · prototype

```
FReply FAvaOutlinerLevel::AcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0845.md#sym-844305)

<a id="sym-844320"></a>

## FAvaOutlinerLevel::GetLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.h, строка 32 · prototype

```
ULevel * FAvaOutlinerLevel::GetLevel() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844306)

<a id="sym-844321"></a>

## FAvaOutlinerLevel::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerLevel.h, строка 36 · prototype

```
void FAvaOutlinerLevel::SetObject_Impl(UObject * InObject)
```

[Разбор связанной реализации](symbols-0845.md#sym-844307)

Комментарий исходника

```
~ Begin FAvaOutlinerObjectItem
```

<a id="sym-844322"></a>

## FAvaOutlinerMaterial::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterial.h, строка 17 · prototype

```
FAvaOutlinerMaterial::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerMaterial,FAvaOutlinerObjectReference)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-844323"></a>

## FAvaOutlinerMaterial::GetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterial.h, строка 24 · function

```
UMaterialInterface * FAvaOutlinerMaterial::GetMaterial() const
```

AST · строки 24–24

```
24 Возвращает Material.Get(IsIgnoringPendingKill())
```

<a id="sym-844324"></a>

## FAvaOutlinerMaterial::CanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterial.h, строка 27 · prototype

```
TOptional<EItemDropZone> FAvaOutlinerMaterial::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0844.md#sym-843707)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-844325"></a>

## FAvaOutlinerMaterial::AcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterial.h, строка 28 · prototype

```
FReply FAvaOutlinerMaterial::AcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0844.md#sym-843708)

<a id="sym-844326"></a>

## FAvaOutlinerMaterial::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterial.h, строка 29 · prototype

```
FSlateIcon FAvaOutlinerMaterial::GetIcon() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843709)

<a id="sym-844327"></a>

## FAvaOutlinerMaterial::GetReferencingPrimitive

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterial.h, строка 33 · prototype

```
UPrimitiveComponent * FAvaOutlinerMaterial::GetReferencingPrimitive() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843710)

<a id="sym-844328"></a>

## FAvaOutlinerMaterial::OnMaterialChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterial.h, строка 35 · prototype

```
void FAvaOutlinerMaterial::OnMaterialChanged()
```

[Разбор связанной реализации](symbols-0844.md#sym-843711)

<a id="sym-844329"></a>

## FAvaOutlinerMaterial::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterial.h, строка 38 · prototype

```
void FAvaOutlinerMaterial::SetObject_Impl(UObject * InObject)
```

[Разбор связанной реализации](symbols-0844.md#sym-843712)

Комментарий исходника

```
~ Begin FAvaOutlinerObjectItem
```

<a id="sym-844330"></a>

## FAvaOutlinerMaterialProxy::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterialProxy.h, строка 11 · prototype

```
FAvaOutlinerMaterialProxy::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerMaterialProxy,FAvaOutlinerItemProxy)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-844331"></a>

## FAvaOutlinerMaterialProxy::FAvaOutlinerMaterialProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterialProxy.h, строка 13 · prototype

```
FAvaOutlinerMaterialProxy::FAvaOutlinerMaterialProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

[Разбор связанной реализации](symbols-0844.md#sym-843713)

<a id="sym-844332"></a>

## FAvaOutlinerMaterialProxy::OnItemRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterialProxy.h, строка 18 · prototype

```
void FAvaOutlinerMaterialProxy::OnItemRegistered()
```

[Разбор связанной реализации](symbols-0844.md#sym-843718)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-844333"></a>

## FAvaOutlinerMaterialProxy::OnItemUnregistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterialProxy.h, строка 19 · prototype

```
void FAvaOutlinerMaterialProxy::OnItemUnregistered()
```

[Разбор связанной реализации](symbols-0844.md#sym-843719)

<a id="sym-844334"></a>

## FAvaOutlinerMaterialProxy::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterialProxy.h, строка 20 · prototype

```
FText FAvaOutlinerMaterialProxy::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843720)

<a id="sym-844335"></a>

## FAvaOutlinerMaterialProxy::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterialProxy.h, строка 21 · prototype

```
FSlateIcon FAvaOutlinerMaterialProxy::GetIcon() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843721)

<a id="sym-844336"></a>

## FAvaOutlinerMaterialProxy::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterialProxy.h, строка 22 · prototype

```
FText FAvaOutlinerMaterialProxy::GetIconTooltipText() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843722)

<a id="sym-844337"></a>

## FAvaOutlinerMaterialProxy::GetProxiedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterialProxy.h, строка 26 · prototype

```
void FAvaOutlinerMaterialProxy::GetProxiedItems(const TSharedRef<IAvaOutlinerItem> & InParent,TArray<FAvaOutlinerItemPtr> & OutChildren,bool bInRecursive)
```

[Разбор связанной реализации](symbols-0844.md#sym-843723)

Комментарий исходника

```
~ Begin FAvaOutlinerItemProxy
```

<a id="sym-844338"></a>

## FAvaOutlinerMaterialProxy::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterialProxy.h, строка 30 · prototype

```
void FAvaOutlinerMaterialProxy::BindDelegates()
```

[Разбор связанной реализации](symbols-0844.md#sym-843715)

<a id="sym-844339"></a>

## FAvaOutlinerMaterialProxy::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterialProxy.h, строка 32 · prototype

```
void FAvaOutlinerMaterialProxy::UnbindDelegates()
```

[Разбор связанной реализации](symbols-0844.md#sym-843716)

<a id="sym-844340"></a>

## FAvaOutlinerMaterialProxy::OnObjectPropertyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerMaterialProxy.h, строка 34 · prototype

```
void FAvaOutlinerMaterialProxy::OnObjectPropertyChanged(UObject * InObject,struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843717)

<a id="sym-844341"></a>

## FAvaOutlinerObject::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObject.h, строка 12 · prototype

```
FAvaOutlinerObject::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerObject,FAvaOutlinerItem)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-844342"></a>

## FAvaOutlinerObject::FAvaOutlinerObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObject.h, строка 14 · prototype

```
FAvaOutlinerObject::FAvaOutlinerObject(IAvaOutliner & InOutliner,UObject * InObject)
```

[Разбор связанной реализации](symbols-0844.md#sym-843724)

<a id="sym-844343"></a>

## FAvaOutlinerObject::IsItemValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObject.h, строка 17 · prototype

```
bool FAvaOutlinerObject::IsItemValid() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843725)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-844344"></a>

## FAvaOutlinerObject::Select

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObject.h, строка 18 · prototype

```
void FAvaOutlinerObject::Select(FAvaOutlinerScopedSelection & InSelection) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843726)

<a id="sym-844345"></a>

## FAvaOutlinerObject::IsSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObject.h, строка 19 · prototype

```
bool FAvaOutlinerObject::IsSelected(const FAvaOutlinerScopedSelection & InSelection) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843727)

<a id="sym-844346"></a>

## FAvaOutlinerObject::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObject.h, строка 20 · prototype

```
FText FAvaOutlinerObject::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843728)

<a id="sym-844347"></a>

## FAvaOutlinerObject::GetClassName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObject.h, строка 21 · prototype

```
FText FAvaOutlinerObject::GetClassName() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843729)

<a id="sym-844348"></a>

## FAvaOutlinerObject::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObject.h, строка 22 · prototype

```
FSlateIcon FAvaOutlinerObject::GetIcon() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843730)

<a id="sym-844349"></a>

## FAvaOutlinerObject::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObject.h, строка 23 · prototype

```
FText FAvaOutlinerObject::GetIconTooltipText() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843731)

<a id="sym-844350"></a>

## FAvaOutlinerObject::IsAllowedInOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObject.h, строка 24 · prototype

```
bool FAvaOutlinerObject::IsAllowedInOutliner() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843732)

<a id="sym-844351"></a>

## FAvaOutlinerObject::OnObjectsReplaced

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObject.h, строка 25 · prototype

```
void FAvaOutlinerObject::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,bool bRecursive)
```

[Разбор связанной реализации](symbols-0844.md#sym-843733)

<a id="sym-844352"></a>

## FAvaOutlinerObject::CanRename

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObject.h, строка 26 · function

```
bool FAvaOutlinerObject::CanRename() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-844353"></a>

## FAvaOutlinerObject::Rename

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObject.h, строка 27 · prototype

```
bool FAvaOutlinerObject::Rename(const FString & InName)
```

[Разбор связанной реализации](symbols-0844.md#sym-843734)

<a id="sym-844354"></a>

## FAvaOutlinerObject::GetObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObject.h, строка 30 · function

```
UObject * FAvaOutlinerObject::GetObject() const
```

AST · строки 30–30

```
30 Возвращает Object.Get(IsIgnoringPendingKill())
```

<a id="sym-844355"></a>

## FAvaOutlinerObject::SetObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObject.h, строка 32 · prototype

```
void FAvaOutlinerObject::SetObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0844.md#sym-843735)

<a id="sym-844356"></a>

## FAvaOutlinerObject::CalculateItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObject.h, строка 36 · prototype

```
FAvaOutlinerItemId FAvaOutlinerObject::CalculateItemId() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843736)

Комментарий исходника

```
~Begin FAvaOutlinerItem
```

<a id="sym-844357"></a>

## FAvaOutlinerObject::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObject.h, строка 39 · prototype

```
void FAvaOutlinerObject::SetObject_Impl(UObject * InObject)
```

[Разбор связанной реализации](symbols-0844.md#sym-843737)

<a id="sym-844358"></a>

## FAvaOutlinerSharedObject::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObjectReference.h, строка 22 · prototype

```
FAvaOutlinerSharedObject::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerSharedObject,FAvaOutlinerObject)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-844359"></a>

## FAvaOutlinerSharedObject::FAvaOutlinerSharedObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObjectReference.h, строка 24 · prototype

```
FAvaOutlinerSharedObject::FAvaOutlinerSharedObject(IAvaOutliner & InOutliner,UObject * InObject)
```

[Разбор связанной реализации](symbols-0844.md#sym-843738)

<a id="sym-844360"></a>

## FAvaOutlinerSharedObject::IsAllowedInOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObjectReference.h, строка 27 · function

```
bool FAvaOutlinerSharedObject::IsAllowedInOutliner() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-844361"></a>

## FAvaOutlinerSharedObject::CanBeTopLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObjectReference.h, строка 28 · function

```
bool FAvaOutlinerSharedObject::CanBeTopLevel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-844362"></a>

## FAvaOutlinerSharedObject::AddReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObjectReference.h, строка 31 · prototype

```
void FAvaOutlinerSharedObject::AddReference(const TSharedRef<FAvaOutlinerObjectReference> & InObjectReference)
```

[Разбор связанной реализации](symbols-0844.md#sym-843739)

<a id="sym-844363"></a>

## FAvaOutlinerSharedObject::RemoveReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObjectReference.h, строка 33 · prototype

```
void FAvaOutlinerSharedObject::RemoveReference(const TSharedRef<FAvaOutlinerObjectReference> & InObjectReference)
```

[Разбор связанной реализации](symbols-0844.md#sym-843740)

<a id="sym-844364"></a>

## FAvaOutlinerSharedObject::GetObjectReferences

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObjectReference.h, строка 35 · prototype

```
TArray<FAvaOutlinerItemPtr> FAvaOutlinerSharedObject::GetObjectReferences() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843742)

<a id="sym-844365"></a>

## FAvaOutlinerObjectReference::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObjectReference.h, строка 48 · prototype

```
FAvaOutlinerObjectReference::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerObjectReference,FAvaOutlinerObject)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-844366"></a>

## FAvaOutlinerObjectReference::FAvaOutlinerObjectReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObjectReference.h, строка 50 · prototype

```
FAvaOutlinerObjectReference::FAvaOutlinerObjectReference(IAvaOutliner & InOutliner,UObject * InObject,const FAvaOutlinerItemPtr & InReferencingItem,const FString & InReferenceId)
```

[Разбор связанной реализации](symbols-0844.md#sym-843745)

<a id="sym-844367"></a>

## FAvaOutlinerObjectReference::OnItemRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObjectReference.h, строка 56 · prototype

```
void FAvaOutlinerObjectReference::OnItemRegistered()
```

[Разбор связанной реализации](symbols-0844.md#sym-843746)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-844368"></a>

## FAvaOutlinerObjectReference::OnItemUnregistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObjectReference.h, строка 57 · prototype

```
void FAvaOutlinerObjectReference::OnItemUnregistered()
```

[Разбор связанной реализации](symbols-0844.md#sym-843747)

<a id="sym-844369"></a>

## FAvaOutlinerObjectReference::IsItemValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObjectReference.h, строка 58 · prototype

```
bool FAvaOutlinerObjectReference::IsItemValid() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843748)

<a id="sym-844370"></a>

## FAvaOutlinerObjectReference::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObjectReference.h, строка 59 · prototype

```
FText FAvaOutlinerObjectReference::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843749)

<a id="sym-844371"></a>

## FAvaOutlinerObjectReference::GetReferencingItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObjectReference.h, строка 62 · function

```
FAvaOutlinerItemPtr FAvaOutlinerObjectReference::GetReferencingItem() const
```

Возвращает результат ReferencingItemWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает ReferencingItemWeak.Pin()
```

<a id="sym-844372"></a>

## FAvaOutlinerObjectReference::CalculateItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/AvaOutlinerObjectReference.h, строка 66 · prototype

```
FAvaOutlinerItemId FAvaOutlinerObjectReference::CalculateItemId() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843750)

Комментарий исходника

```
~Begin FAvaOutlinerItem
```

<a id="sym-844373"></a>

## IAvaOutlinerItem::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 37 · prototype

```
IAvaOutlinerItem::UE_AVA_INHERITS(IAvaOutlinerItem,IAvaTypeCastable)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-844374"></a>

## IAvaOutlinerItem::Select

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 40 · function

```
void IAvaOutlinerItem::Select(FAvaOutlinerScopedSelection & InSelection) const
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-844375"></a>

## IAvaOutlinerItem::IsSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 43 · function

```
bool IAvaOutlinerItem::IsSelected(const FAvaOutlinerScopedSelection & InSelection) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-844376"></a>

## IAvaOutlinerItem::IsSelectable

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 46 · function

```
bool IAvaOutlinerItem::IsSelectable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-844377"></a>

## IAvaOutlinerItem::GetOwnerOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 49 · prototype

```
TSharedRef<IAvaOutliner> IAvaOutlinerItem::GetOwnerOutliner() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844378"></a>

## IAvaOutlinerItem::IsItemValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 52 · prototype

```
bool IAvaOutlinerItem::IsItemValid() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844379"></a>

## IAvaOutlinerItem::OnItemRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 55 · function

```
void IAvaOutlinerItem::OnItemRegistered()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-844380"></a>

## IAvaOutlinerItem::OnItemUnregistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 58 · function

```
void IAvaOutlinerItem::OnItemUnregistered()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-844381"></a>

## IAvaOutlinerItem::OnItemSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 61 · function

```
void IAvaOutlinerItem::OnItemSelectionChanged(bool bInIsSelected)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-844382"></a>

## IAvaOutlinerItem::RefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 64 · prototype

```
void IAvaOutlinerItem::RefreshChildren()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844383"></a>

## IAvaOutlinerItem::ResetChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 67 · function

```
void IAvaOutlinerItem::ResetChildren()
```

AST · строки 67–77

```
69 Перебор — for (const FAvaOutlinerItemPtr& Item : GetChildren())
71   Если (Item.IsValid())
73     Вызывает Item->SetParent(nullptr)
76 Вызывает GetChildrenMutable().Reset()
```

<a id="sym-844384"></a>

## IAvaOutlinerItem::IsSortable

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 84 · prototype

```
bool IAvaOutlinerItem::IsSortable() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844385"></a>

## IAvaOutlinerItem::CanAddChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 87 · prototype

```
bool IAvaOutlinerItem::CanAddChild(const FAvaOutlinerItemPtr & InChild) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844386"></a>

## IAvaOutlinerItem::AddChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 94 · function

```
bool IAvaOutlinerItem::AddChild(const FAvaOutlinerAddItemParams & InAddItemParams)
```

AST · строки 94–97

```
96 Возвращает AddChildren(InAddItemParams).Num() > 0
```

<a id="sym-844387"></a>

## IAvaOutlinerItem::AddChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 103 · prototype

```
TArray<FAvaOutlinerItemPtr> IAvaOutlinerItem::AddChildren(const FAvaOutlinerAddItemParams & InAddItemParams)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844388"></a>

## IAvaOutlinerItem::OnChildrenAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 106 · function

```
void IAvaOutlinerItem::OnChildrenAdded(TConstArrayView<FAvaOutlinerItemPtr> InAddedChildren,const FAvaOutlinerAddItemParams & InAddItemParams)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-844389"></a>

## IAvaOutlinerItem::RemoveChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 112 · prototype

```
bool IAvaOutlinerItem::RemoveChild(const FAvaOutlinerRemoveItemParams & InRemoveItemParams)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844390"></a>

## IAvaOutlinerItem::FindChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 115 · prototype

```
void IAvaOutlinerItem::FindChildren(TArray<FAvaOutlinerItemPtr> & OutChildren,bool bRecursive)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844391"></a>

## IAvaOutlinerItem::FindValidChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 117 · function

```
void IAvaOutlinerItem::FindValidChildren(TArray<FAvaOutlinerItemPtr> & OutChildren,bool bRecursive)
```

AST · строки 117–126

```
119 Вызывает FindChildren(OutChildren, bRecursive)
121 Вызывает OutChildren.RemoveAll( [](const FAvaOutlinerItemPtr& InItem) { return !InItem.IsValid() || !InItem->IsAllowedInOutliner(); })
```

<a id="sym-844392"></a>

## IAvaOutlinerItem::FindValidChildren::__anon0147cb2d0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 123 · function

```
IAvaOutlinerItem::FindValidChildren::__anon0147cb2d0102(const FAvaOutlinerItemPtr& InItem)
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — []
124 Возвращает !InItem.IsValid() || !InItem->IsAllowedInOutliner()
```

<a id="sym-844393"></a>

## IAvaOutlinerItem::GetItemProxies

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 129 · function

```
void IAvaOutlinerItem::GetItemProxies(TArray<TSharedPtr<FAvaOutlinerItemProxy>> & OutItemProxies)
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-844394"></a>

## IAvaOutlinerItem::FindPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 136 · function

```
TArray<FAvaOutlinerItemPtr> IAvaOutlinerItem::FindPath(const TArray<FAvaOutlinerItemPtr> & Items) const
```

AST · строки 136–156

```
138 Объявляет — const TSharedPtr<const IAvaOutlinerItem> This = SharedThis(this);
139 Объявляет — TArray<FAvaOutlinerItemPtr> Path;
140 Перебор — for (const FAvaOutlinerItemPtr& Item : Items)
142   Вызывает Path.Reset()
143   Объявляет — FAvaOutlinerItemPtr CurrentItem = Item;
144   Цикл с условием — while (CurrentItem.IsValid())
146     Если (This == CurrentItem)
148       Вызывает Algo::Reverse(Path)
149       Возвращает Path
151     Вызывает Path.Add(CurrentItem)
152     Записывает в CurrentItem значение CurrentItem->GetParent()
155 Возвращает TArray<FAvaOutlinerItemPtr>()
```

<a id="sym-844395"></a>

## IAvaOutlinerItem::GetChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 159 · prototype

```
const TArray<FAvaOutlinerItemPtr> & IAvaOutlinerItem::GetChildren() const
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844396"></a>

## IAvaOutlinerItem::GetChildrenMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 162 · prototype

```
TArray<FAvaOutlinerItemPtr> & IAvaOutlinerItem::GetChildrenMutable()
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844397"></a>

## IAvaOutlinerItem::GetChildIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 169 · function

```
IndexType IAvaOutlinerItem::GetChildIndex(const FAvaOutlinerItemPtr & ChildItem) const
```

AST · строки 169–172

```
171 Возвращает GetChildren().Find(ChildItem)
```

<a id="sym-844398"></a>

## IAvaOutlinerItem::GetChildAt

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 179 · function

```
FAvaOutlinerItemPtr IAvaOutlinerItem::GetChildAt(IndexType Index) const
```

AST · строки 179–187

```
181 Объявляет — const TArray<FAvaOutlinerItemPtr>& ChildItems = GetChildren();
182 Если (ChildItems.IsValidIndex(Index))
184   Возвращает ChildItems[Index]
186 Возвращает nullptr
```

<a id="sym-844399"></a>

## IAvaOutlinerItem::GetParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 190 · prototype

```
FAvaOutlinerItemPtr IAvaOutlinerItem::GetParent() const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844400"></a>

## IAvaOutlinerItem::CanBeTopLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 196 · prototype

```
bool IAvaOutlinerItem::CanBeTopLevel() const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844401"></a>

## IAvaOutlinerItem::SetParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 199 · prototype

```
void IAvaOutlinerItem::SetParent(FAvaOutlinerItemPtr InParent)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844402"></a>

## IAvaOutlinerItem::GetItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 202 · prototype

```
FAvaOutlinerItemId IAvaOutlinerItem::GetItemId() const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844403"></a>

## IAvaOutlinerItem::IsAllowedInOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 205 · prototype

```
bool IAvaOutlinerItem::IsAllowedInOutliner() const
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844404"></a>

## IAvaOutlinerItem::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 208 · prototype

```
FText IAvaOutlinerItem::GetDisplayName() const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844405"></a>

## IAvaOutlinerItem::GetClassName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 211 · prototype

```
FText IAvaOutlinerItem::GetClassName() const
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844406"></a>

## IAvaOutlinerItem::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 213 · prototype

```
FSlateIcon IAvaOutlinerItem::GetIcon() const
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844407"></a>

## IAvaOutlinerItem::GetIconBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 215 · prototype

```
const FSlateBrush * IAvaOutlinerItem::GetIconBrush() const
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844408"></a>

## IAvaOutlinerItem::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 217 · prototype

```
FText IAvaOutlinerItem::GetIconTooltipText() const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844409"></a>

## IAvaOutlinerItem::GetSupportedViewModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 220 · prototype

```
EAvaOutlinerItemViewMode IAvaOutlinerItem::GetSupportedViewModes(const FAvaOutlinerView & InOutlinerView) const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844410"></a>

## IAvaOutlinerItem::IsViewModeSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 223 · function

```
bool IAvaOutlinerItem::IsViewModeSupported(EAvaOutlinerItemViewMode InViewMode,const FAvaOutlinerView & InOutlinerView) const
```

AST · строки 223–226

```
225 Возвращает EnumHasAnyFlags(InViewMode, GetSupportedViewModes(InOutlinerView))
```

<a id="sym-844411"></a>

## IAvaOutlinerItem::OnObjectsReplaced

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 233 · function

```
void IAvaOutlinerItem::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,bool bRecursive)
```

AST · строки 233–245

```
235 Если (bRecursive)
237   Перебор — for (const FAvaOutlinerItemPtr& ChildItem : GetChildren())
239     Если (ChildItem.IsValid())
241       Вызывает ChildItem->OnObjectsReplaced(InReplacementMap, bRecursive)
```

<a id="sym-844412"></a>

## IAvaOutlinerItem::GenerateLabelWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 248 · prototype

```
TSharedRef<SWidget> IAvaOutlinerItem::GenerateLabelWidget(const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844413"></a>

## IAvaOutlinerItem::ShowVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 251 · prototype

```
bool IAvaOutlinerItem::ShowVisibility(EAvaOutlinerVisibilityType VisibilityType) const
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844414"></a>

## IAvaOutlinerItem::CanReceiveParentVisibilityPropagation

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 254 · prototype

```
bool IAvaOutlinerItem::CanReceiveParentVisibilityPropagation() const
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844415"></a>

## IAvaOutlinerItem::GetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 257 · prototype

```
bool IAvaOutlinerItem::GetVisibility(EAvaOutlinerVisibilityType VisibilityType) const
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844416"></a>

## IAvaOutlinerItem::OnVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 260 · function

```
void IAvaOutlinerItem::OnVisibilityChanged(EAvaOutlinerVisibilityType VisibilityType,bool bNewVisibility)
```

AST · строки 260–260

```
260 Пустое тело функции.
```

<a id="sym-844417"></a>

## IAvaOutlinerItem::OnExpansionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 270 · prototype

```
FOnExpansionChanged & IAvaOutlinerItem::OnExpansionChanged()
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844418"></a>

## IAvaOutlinerItem::CanAutoExpand

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 273 · prototype

```
bool IAvaOutlinerItem::CanAutoExpand() const
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844419"></a>

## IAvaOutlinerItem::CanRename

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 276 · prototype

```
bool IAvaOutlinerItem::CanRename() const
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844420"></a>

## IAvaOutlinerItem::Rename

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 279 · prototype

```
bool IAvaOutlinerItem::Rename(const FString & InName)
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844421"></a>

## IAvaOutlinerItem::CanDelete

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 282 · prototype

```
bool IAvaOutlinerItem::CanDelete() const
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844422"></a>

## IAvaOutlinerItem::Delete

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 285 · prototype

```
bool IAvaOutlinerItem::Delete()
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844423"></a>

## IAvaOutlinerItem::CanLock

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 288 · prototype

```
bool IAvaOutlinerItem::CanLock() const
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844424"></a>

## IAvaOutlinerItem::SetLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 291 · prototype

```
void IAvaOutlinerItem::SetLocked(bool bInIsLocked)
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844425"></a>

## IAvaOutlinerItem::IsLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 294 · prototype

```
bool IAvaOutlinerItem::IsLocked() const
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844426"></a>

## IAvaOutlinerItem::AddFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 296 · prototype

```
void IAvaOutlinerItem::AddFlags(EAvaOutlinerItemFlags Flag)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844427"></a>

## IAvaOutlinerItem::RemoveFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 298 · prototype

```
void IAvaOutlinerItem::RemoveFlags(EAvaOutlinerItemFlags Flag)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844428"></a>

## IAvaOutlinerItem::HasAnyFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 300 · prototype

```
bool IAvaOutlinerItem::HasAnyFlags(EAvaOutlinerItemFlags Flag) const
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844429"></a>

## IAvaOutlinerItem::HasAllFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 302 · prototype

```
bool IAvaOutlinerItem::HasAllFlags(EAvaOutlinerItemFlags Flag) const
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844430"></a>

## IAvaOutlinerItem::SetFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 304 · prototype

```
void IAvaOutlinerItem::SetFlags(EAvaOutlinerItemFlags InFlags)
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844431"></a>

## IAvaOutlinerItem::GetFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 306 · prototype

```
EAvaOutlinerItemFlags IAvaOutlinerItem::GetFlags() const
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844432"></a>

## IAvaOutlinerItem::GetTags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 309 · function

```
TArray<FName> IAvaOutlinerItem::GetTags() const
```

AST · строки 309–309

```
309 Возвращает TArray<FName>()
```

<a id="sym-844433"></a>

## IAvaOutlinerItem::GetColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 312 · prototype

```
TOptional<FAvaOutlinerColorPair> IAvaOutlinerItem::GetColor(bool bRecurse=true) const
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844434"></a>

## IAvaOutlinerItem::GetItemTreeHeight

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 315 · function

```
int32 IAvaOutlinerItem::GetItemTreeHeight() const
```

AST · строки 315–325

```
317 Объявляет — int32 Height = 0;
318 Объявляет — FAvaOutlinerItemPtr TopParent = GetParent();
319 Цикл с условием — while (TopParent.IsValid())
321   Записывает в TopParent значение TopParent->GetParent()
322   Операция — ++Height
324 Возвращает Height
```

<a id="sym-844435"></a>

## IAvaOutlinerItem::OnRenameAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 335 · prototype

```
FOnRenameAction & IAvaOutlinerItem::OnRenameAction()
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844436"></a>

## IAvaOutlinerItem::CanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 338 · prototype

```
TOptional<EItemDropZone> IAvaOutlinerItem::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844437"></a>

## IAvaOutlinerItem::AcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 341 · prototype

```
FReply IAvaOutlinerItem::AcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844438"></a>

## IAvaOutlinerItem::GetItemColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 344 · prototype

```
FLinearColor IAvaOutlinerItem::GetItemColor() const
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844439"></a>

## IAvaOutlinerItem::IsIgnoringPendingKill

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 347 · function

```
bool IAvaOutlinerItem::IsIgnoringPendingKill() const
```

Возвращает результат HasAllFlags с аргументами EAvaOutlinerItemFlags::IgnorePendingKill. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–347

```
347 Возвращает HasAllFlags(EAvaOutlinerItemFlags::IgnorePendingKill)
```

<a id="sym-844440"></a>

## FAvaOutlinerItemFlagGuard::FAvaOutlinerItemFlagGuard

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 353 · function

```
FAvaOutlinerItemFlagGuard::FAvaOutlinerItemFlagGuard(FAvaOutlinerItemPtr InItem,EAvaOutlinerItemFlags ItemFlags)
```

AST · строки 353–361

```
355 Если (InItem.IsValid())
357   Записывает в Item значение InItem
358   Записывает в OldItemFlags значение InItem->GetFlags()
359   Вызывает InItem->SetFlags(ItemFlags)
```

<a id="sym-844441"></a>

## FAvaOutlinerItemFlagGuard::~FAvaOutlinerItemFlagGuard

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Item/IAvaOutlinerItem.h, строка 363 · function

```
FAvaOutlinerItemFlagGuard::~FAvaOutlinerItemFlagGuard()
```

AST · строки 363–369

```
365 Если (Item.IsValid())
367   Вызывает Item->SetFlags(OldItemFlags)
```

<a id="sym-844442"></a>

## FAvaOutlinerItemProxyRegistry::RegisterItemProxyFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/ItemProxies/AvaOutlinerItemProxyRegistry.h, строка 22 · function

```
void FAvaOutlinerItemProxyRegistry::RegisterItemProxyFactory(InArgTypes &&...InArgs)
```

AST · строки 22–27

```
24 Объявляет — const TSharedRef<IAvaOutlinerItemProxyFactory> Factory = MakeShared<InItemProxyFactoryType>(Forward<InArgTypes>(InArgs)...);
25 Объявляет — const FName ItemProxyTypeName = Factory->GetItemProxyTypeName();
26 Вызывает ItemProxyFactories.Add(ItemProxyTypeName, Factory)
```

<a id="sym-844443"></a>

## FAvaOutlinerItemProxyRegistry::RegisterItemProxyWithDefaultFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/ItemProxies/AvaOutlinerItemProxyRegistry.h, строка 34 · function

```
void FAvaOutlinerItemProxyRegistry::RegisterItemProxyWithDefaultFactory()
```

AST · строки 34–37

```
36 Вызывает RegisterItemProxyFactory<TAvaOutlinerItemProxyDefaultFactory<InItemProxyType, InItemProxyPriority>>()
```

<a id="sym-844444"></a>

## FAvaOutlinerItemProxyRegistry::UnregisterItemProxyFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/ItemProxies/AvaOutlinerItemProxyRegistry.h, строка 41 · function

```
void FAvaOutlinerItemProxyRegistry::UnregisterItemProxyFactory()
```

AST · строки 41–44

```
43 Вызывает ItemProxyFactories.Remove(TAvaType<InItemProxyType>::GetTypeId().ToName())
```

<a id="sym-844445"></a>

## FAvaOutlinerItemProxyRegistry::UnregisterItemProxyFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/ItemProxies/AvaOutlinerItemProxyRegistry.h, строка 46 · function

```
void FAvaOutlinerItemProxyRegistry::UnregisterItemProxyFactory(FName InItemProxyTypeName)
```

Передаёт управление ItemProxyFactories.Remove с аргументами InItemProxyTypeName. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает ItemProxyFactories.Remove(InItemProxyTypeName)
```

<a id="sym-844446"></a>

## FAvaOutlinerItemProxyRegistry::UnregisterAllItemProxyFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/ItemProxies/AvaOutlinerItemProxyRegistry.h, строка 52 · function

```
void FAvaOutlinerItemProxyRegistry::UnregisterAllItemProxyFactories()
```

Передаёт управление ItemProxyFactories.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает ItemProxyFactories.Empty()
```

<a id="sym-844447"></a>

## FAvaOutlinerItemProxyRegistry::GetItemProxyFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/ItemProxies/AvaOutlinerItemProxyRegistry.h, строка 58 · function

```
IAvaOutlinerItemProxyFactory * FAvaOutlinerItemProxyRegistry::GetItemProxyFactory(FName InItemProxyTypeName) const
```

AST · строки 58–65

```
60 Если (const TSharedRef<IAvaOutlinerItemProxyFactory>* const FoundFactory = ItemProxyFactories.Find(InItemProxyTypeName))
62   Возвращает &(FoundFactory->Get())
64 Возвращает nullptr
```

<a id="sym-844448"></a>

## FAvaOutlinerItemProxyRegistry::GetItemProxyFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/ItemProxies/AvaOutlinerItemProxyRegistry.h, строка 69 · function

```
IAvaOutlinerItemProxyFactory * FAvaOutlinerItemProxyRegistry::GetItemProxyFactory() const
```

AST · строки 69–72

```
71 Возвращает GetItemProxyFactory(TAvaType<InItemProxyType>::GetTypeId().ToName())
```

<a id="sym-844449"></a>

## FAvaOutlinerItemProxyRegistry::GetRegisteredItemProxyTypeNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/ItemProxies/AvaOutlinerItemProxyRegistry.h, строка 75 · function

```
void FAvaOutlinerItemProxyRegistry::GetRegisteredItemProxyTypeNames(TSet<FName> & OutItemProxyTypeNames) const
```

Передаёт управление ItemProxyFactories.GetKeys с аргументами OutItemProxyTypeNames. Сам вызов записан как отдельная инструкция.

AST · строки 75–75

```
75 Вызывает ItemProxyFactories.GetKeys(OutItemProxyTypeNames)
```

<a id="sym-844450"></a>

## TAvaOutlinerItemProxyDefaultFactoryBase::GetItemProxyTypeName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/ItemProxies/Factories/AvaOutlinerItemProxyDefaultFactory.h, строка 17 · function

```
FName TAvaOutlinerItemProxyDefaultFactoryBase::GetItemProxyTypeName() const
```

AST · строки 17–20

```
19 Возвращает TAvaType<InItemProxyType>::GetTypeId().ToName()
```

<a id="sym-844451"></a>

## TAvaOutlinerItemProxyDefaultFactoryBase::DefaultCreateItemProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/ItemProxies/Factories/AvaOutlinerItemProxyDefaultFactory.h, строка 24 · function

```
TSharedRef<FAvaOutlinerItemProxy> TAvaOutlinerItemProxyDefaultFactoryBase::DefaultCreateItemProxy(InArgTypes &&...InArgs)
```

AST · строки 24–29

```
26 Объявляет — TSharedRef<FAvaOutlinerItemProxy> ItemProxy = MakeShared<InItemProxyType>(Forward<InArgTypes>(InArgs)...);
27 Вызывает ItemProxy->SetPriority(InItemProxyPriority)
28 Возвращает ItemProxy
```

<a id="sym-844452"></a>

## TAvaOutlinerItemProxyDefaultFactory::CreateItemProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/ItemProxies/Factories/AvaOutlinerItemProxyDefaultFactory.h, строка 37 · function

```
TSharedPtr<FAvaOutlinerItemProxy> TAvaOutlinerItemProxyDefaultFactory::CreateItemProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

Возвращает результат this->DefaultCreateItemProxy с аргументами InOutliner, InParentItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает this->DefaultCreateItemProxy(InOutliner, InParentItem)
```

<a id="sym-844453"></a>

## IAvaOutlinerItemProxyFactory::~IAvaOutlinerItemProxyFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/ItemProxies/IAvaOutlinerItemProxyFactory.h, строка 19 · prototype

```
IAvaOutlinerItemProxyFactory::~IAvaOutlinerItemProxyFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-844454"></a>

## IAvaOutlinerItemProxyFactory::GetItemProxyTypeName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/ItemProxies/IAvaOutlinerItemProxyFactory.h, строка 22 · prototype

```
FName IAvaOutlinerItemProxyFactory::GetItemProxyTypeName() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844455"></a>

## IAvaOutlinerItemProxyFactory::CreateItemProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/ItemProxies/IAvaOutlinerItemProxyFactory.h, строка 25 · prototype

```
TSharedPtr<FAvaOutlinerItemProxy> IAvaOutlinerItemProxyFactory::CreateItemProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844456"></a>

## FAvaOutlinerScopedSelection::FAvaOutlinerScopedSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Selection/AvaOutlinerScopedSelection.h, строка 23 · prototype

```
FAvaOutlinerScopedSelection::FAvaOutlinerScopedSelection(const FEditorModeTools & InEditorModeTools,EAvaOutlinerScopedSelectionPurpose InPurpose=EAvaOutlinerScopedSelectionPurpose::Read)
```

[Разбор связанной реализации](symbols-0844.md#sym-843806)

<a id="sym-844457"></a>

## FAvaOutlinerScopedSelection::~FAvaOutlinerScopedSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Selection/AvaOutlinerScopedSelection.h, строка 26 · prototype

```
FAvaOutlinerScopedSelection::~FAvaOutlinerScopedSelection()
```

[Разбор связанной реализации](symbols-0844.md#sym-843807)

<a id="sym-844458"></a>

## FAvaOutlinerScopedSelection::Select

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Selection/AvaOutlinerScopedSelection.h, строка 28 · prototype

```
void FAvaOutlinerScopedSelection::Select(UObject * InObject)
```

[Разбор связанной реализации](symbols-0844.md#sym-843808)

<a id="sym-844459"></a>

## FAvaOutlinerScopedSelection::IsSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Selection/AvaOutlinerScopedSelection.h, строка 30 · prototype

```
bool FAvaOutlinerScopedSelection::IsSelected(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843809)

<a id="sym-844460"></a>

## FAvaOutlinerScopedSelection::GetEditorModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Selection/AvaOutlinerScopedSelection.h, строка 32 · prototype

```
const FEditorModeTools & FAvaOutlinerScopedSelection::GetEditorModeTools() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843811)

<a id="sym-844461"></a>

## FAvaOutlinerScopedSelection::SyncSelections

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/Selection/AvaOutlinerScopedSelection.h, строка 35 · prototype

```
void FAvaOutlinerScopedSelection::SyncSelections()
```

[Разбор связанной реализации](symbols-0844.md#sym-843810)

<a id="sym-844462"></a>

## UAvaOutlinerItemsContext::GetOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/ToolMenuContext/AvaOutlinerItemsContext.h, строка 22 · function

```
TSharedPtr<IAvaOutliner> UAvaOutlinerItemsContext::GetOutliner() const
```

Возвращает результат OutlinerWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает OutlinerWeak.Pin()
```

<a id="sym-844463"></a>

## UAvaOutlinerItemsContext::GetItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Public/ToolMenuContext/AvaOutlinerItemsContext.h, строка 27 · function

```
TConstArrayView<FAvaOutlinerItemWeakPtr> UAvaOutlinerItemsContext::GetItems() const
```

AST · строки 27–30

```
29 Возвращает ItemListWeak
```

<a id="sym-844464"></a>

## FAvaPropertyAnimatorEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/AvaPropertyAnimatorEditorModule.cpp, строка 16 · function

```
void FAvaPropertyAnimatorEditorModule::StartupModule()
```

Передаёт управление RegisterOutlinerItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает RegisterOutlinerItems()
```

<a id="sym-844465"></a>

## FAvaPropertyAnimatorEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/AvaPropertyAnimatorEditorModule.cpp, строка 21 · function

```
void FAvaPropertyAnimatorEditorModule::ShutdownModule()
```

Передаёт управление UnregisterOutlinerItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает UnregisterOutlinerItems()
```

<a id="sym-844466"></a>

## FAvaPropertyAnimatorEditorModule::RegisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/AvaPropertyAnimatorEditorModule.cpp, строка 26 · function

```
void FAvaPropertyAnimatorEditorModule::RegisterOutlinerItems()
```

AST · строки 26–52

```
28 Объявляет — FAvaOutlinerItemProxyRegistry& ItemProxyRegistry = IAvaOutlinerModule::Get().GetItemProxyRegistry();
30 Вызывает ItemProxyRegistry.RegisterItemProxyWithDefaultFactory<FAvaPropertyAnimatorEditorOutlinerProxy, 50>()
32 Записывает в OutlinerProxiesExtensionDelegateHandle значение IAvaOutlinerModule::Get().GetOnExtendItemProxiesForItem().AddLambda( [](IAvaOutliner& InOutliner, const FAvaOutlinerItemPtr& InItem, TArray<TSharedPtr<FAvaOutlinerItemProxy>>& OutItemProxies) { if (InItem->IsA<FAvaOutlinerActor>()) { if (const TSharedPtr<FAvaOutlinerItemProxy> ControllerProxy = InOutliner.GetOrCreateItemProxy<FAvaPropertyAnimatorEditorOutlinerProxy>(InItem)) { OutItemProxies.Add(ControllerProxy); } } })
44 Записывает в OutlinerContextDelegateHandle значение IAvaOutlinerModule::Get().GetOnExtendOutlinerItemContextMenu() .AddStatic(&FAvaPropertyAnimatorEditorOutlinerContextMenu::OnExtendOutlinerContextMenu)
47 Записывает в OutlinerDropHandlerDelegateHandle значение FAvaOutlinerItemDragDropOp::OnItemDragDropOpInitialized().AddStatic( [](FAvaOutlinerItemDragDropOp& InDragDropOp) { InDragDropOp.AddDropHandler<FAvaPropertyAnimatorEditorOutlinerDropHandler>(); })
```

<a id="sym-844467"></a>

## FAvaPropertyAnimatorEditorModule::RegisterOutlinerItems::__anon79f1c75e0102

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/AvaPropertyAnimatorEditorModule.cpp, строка 34 · function

```
FAvaPropertyAnimatorEditorModule::RegisterOutlinerItems::__anon79f1c75e0102(IAvaOutliner& InOutliner, const FAvaOutlinerItemPtr& InItem, TArray<TSharedPtr<FAvaOutlinerItemProxy>>& OutItemProxies)
```

Лямбда AST · строки 34–42

```
33 Захват лямбды — []
35 Если (InItem->IsA<FAvaOutlinerActor>())
37   Если (const TSharedPtr<FAvaOutlinerItemProxy> ControllerProxy = InOutliner.GetOrCreateItemProxy<FAvaPropertyAnimatorEditorOutlinerProxy>(InItem))
39     Вызывает OutItemProxies.Add(ControllerProxy)
```

<a id="sym-844468"></a>

## FAvaPropertyAnimatorEditorModule::RegisterOutlinerItems::__anon79f1c75e0202

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/AvaPropertyAnimatorEditorModule.cpp, строка 49 · function

```
FAvaPropertyAnimatorEditorModule::RegisterOutlinerItems::__anon79f1c75e0202(FAvaOutlinerItemDragDropOp& InDragDropOp)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — []
50 Вызывает InDragDropOp.AddDropHandler<FAvaPropertyAnimatorEditorOutlinerDropHandler>()
```

<a id="sym-844469"></a>

## FAvaPropertyAnimatorEditorModule::UnregisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/AvaPropertyAnimatorEditorModule.cpp, строка 54 · function

```
void FAvaPropertyAnimatorEditorModule::UnregisterOutlinerItems()
```

AST · строки 54–72

```
56 Если (IAvaOutlinerModule::IsLoaded())
58   Объявляет — IAvaOutlinerModule& OutlinerModule = IAvaOutlinerModule::Get();
60   Объявляет — FAvaOutlinerItemProxyRegistry& ItemProxyRegistry = OutlinerModule.GetItemProxyRegistry();
61   Вызывает ItemProxyRegistry.UnregisterItemProxyFactory<FAvaPropertyAnimatorEditorOutlinerProxy>()
63   Вызывает OutlinerModule.GetOnExtendItemProxiesForItem().Remove(OutlinerProxiesExtensionDelegateHandle)
64   Вызывает OutlinerProxiesExtensionDelegateHandle.Reset()
66   Вызывает OutlinerModule.GetOnExtendOutlinerItemContextMenu().Remove(OutlinerContextDelegateHandle)
67   Вызывает OutlinerContextDelegateHandle.Reset()
69   Вызывает FAvaOutlinerItemDragDropOp::OnItemDragDropOpInitialized().Remove(OutlinerDropHandlerDelegateHandle)
70   Вызывает OutlinerDropHandlerDelegateHandle.Reset()
```

<a id="sym-844470"></a>

## FAvaPropertyAnimatorEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/AvaPropertyAnimatorEditorModule.h, строка 11 · prototype

```
void FAvaPropertyAnimatorEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0845.md#sym-844464)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-844471"></a>

## FAvaPropertyAnimatorEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/AvaPropertyAnimatorEditorModule.h, строка 12 · prototype

```
void FAvaPropertyAnimatorEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0845.md#sym-844465)

<a id="sym-844472"></a>

## FAvaPropertyAnimatorEditorModule::RegisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/AvaPropertyAnimatorEditorModule.h, строка 16 · prototype

```
void FAvaPropertyAnimatorEditorModule::RegisterOutlinerItems()
```

[Разбор связанной реализации](symbols-0845.md#sym-844466)

<a id="sym-844473"></a>

## FAvaPropertyAnimatorEditorModule::UnregisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/AvaPropertyAnimatorEditorModule.h, строка 17 · prototype

```
void FAvaPropertyAnimatorEditorModule::UnregisterOutlinerItems()
```

[Разбор связанной реализации](symbols-0845.md#sym-844469)

<a id="sym-844474"></a>

## FAvaPropertyAnimatorEditorOutliner::FAvaPropertyAnimatorEditorOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.cpp, строка 12 · function

```
FAvaPropertyAnimatorEditorOutliner::FAvaPropertyAnimatorEditorOutliner(IAvaOutliner & InOutliner,UPropertyAnimatorCoreBase * InAnimator)
```

AST · строки 12–22

```
13 Инициализирует — : FAvaOutlinerObject(InOutliner, InAnimator) , PropertyAnimator(InAnimator)
16 Объявляет — const TSharedPtr<const FPropertyAnimatorCoreMetadata> AnimatorMetadata = PropertyAnimator->GetAnimatorMetadata();
17 Записывает в ItemName значение FText::FromName(PropertyAnimator->GetAnimatorDisplayName())
18 Записывает в ItemIcon значение FSlateIconFinder::FindIconForClass(UPropertyAnimatorCoreComponent::StaticClass())
19 Записывает в ItemTooltip значение AnimatorMetadata->DisplayName
21 Вызывает UPropertyAnimatorCoreBase::OnPropertyAnimatorRemoved().AddRaw(this, &FAvaPropertyAnimatorEditorOutliner::OnAnimatorRemoved)
```

<a id="sym-844475"></a>

## FAvaPropertyAnimatorEditorOutliner::~FAvaPropertyAnimatorEditorOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.cpp, строка 24 · function

```
FAvaPropertyAnimatorEditorOutliner::~FAvaPropertyAnimatorEditorOutliner()
```

AST · строки 24–30

```
26 Если (UObjectInitialized())
28   Вызывает UPropertyAnimatorCoreBase::OnPropertyAnimatorRemoved().RemoveAll(this)
```

<a id="sym-844476"></a>

## FAvaPropertyAnimatorEditorOutliner::Select

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.cpp, строка 32 · function

```
void FAvaPropertyAnimatorEditorOutliner::Select(FAvaOutlinerScopedSelection & InSelection) const
```

AST · строки 32–47

```
34 Объявляет — UPropertyAnimatorCoreBase* const UnderlyingAnimator = GetPropertyAnimator();
36 Если (!UnderlyingAnimator)
38   Завершает вызов без значения
41 Объявляет — const AActor* const OwningActor = UnderlyingAnimator->GetAnimatorActor();
43 Если (!InSelection.IsSelected(OwningActor))
45   Вызывает InSelection.Select(UnderlyingAnimator)
```

<a id="sym-844477"></a>

## FAvaPropertyAnimatorEditorOutliner::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.cpp, строка 49 · function

```
FText FAvaPropertyAnimatorEditorOutliner::GetDisplayName() const
```

AST · строки 49–52

```
51 Возвращает ItemName
```

<a id="sym-844478"></a>

## FAvaPropertyAnimatorEditorOutliner::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.cpp, строка 54 · function

```
FText FAvaPropertyAnimatorEditorOutliner::GetIconTooltipText() const
```

AST · строки 54–57

```
56 Возвращает ItemTooltip
```

<a id="sym-844479"></a>

## FAvaPropertyAnimatorEditorOutliner::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.cpp, строка 59 · function

```
FSlateIcon FAvaPropertyAnimatorEditorOutliner::GetIcon() const
```

AST · строки 59–62

```
61 Возвращает ItemIcon
```

<a id="sym-844480"></a>

## FAvaPropertyAnimatorEditorOutliner::ShowVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.cpp, строка 64 · function

```
bool FAvaPropertyAnimatorEditorOutliner::ShowVisibility(EAvaOutlinerVisibilityType InVisibilityType) const
```

Результат определяет оператор == для левого операнда InVisibilityType и правого операнда EAvaOutlinerVisibilityType::Runtime.

AST · строки 64–67

```
66 Возвращает InVisibilityType == EAvaOutlinerVisibilityType::Runtime
```

<a id="sym-844481"></a>

## FAvaPropertyAnimatorEditorOutliner::GetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.cpp, строка 69 · function

```
bool FAvaPropertyAnimatorEditorOutliner::GetVisibility(EAvaOutlinerVisibilityType InVisibilityType) const
```

AST · строки 69–74

```
71 Возвращает InVisibilityType == EAvaOutlinerVisibilityType::Runtime && PropertyAnimator.IsValid() && PropertyAnimator->GetAnimatorEnabled()
```

<a id="sym-844482"></a>

## FAvaPropertyAnimatorEditorOutliner::OnVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.cpp, строка 76 · function

```
void FAvaPropertyAnimatorEditorOutliner::OnVisibilityChanged(EAvaOutlinerVisibilityType InVisibilityType,bool bInNewVisibility)
```

AST · строки 76–82

```
78 Если (InVisibilityType == EAvaOutlinerVisibilityType::Runtime && PropertyAnimator.IsValid())
80   Вызывает PropertyAnimator->SetAnimatorEnabled(bInNewVisibility)
```

<a id="sym-844483"></a>

## FAvaPropertyAnimatorEditorOutliner::CanDelete

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.cpp, строка 84 · function

```
bool FAvaPropertyAnimatorEditorOutliner::CanDelete() const
```

Возвращает результат PropertyAnimator.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает PropertyAnimator.IsValid()
```

<a id="sym-844484"></a>

## FAvaPropertyAnimatorEditorOutliner::Delete

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.cpp, строка 89 · function

```
bool FAvaPropertyAnimatorEditorOutliner::Delete()
```

AST · строки 89–97

```
91 Если (const UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get())
93   Возвращает AnimatorSubsystem->RemoveAnimator(PropertyAnimator.Get(), /** Transact */false)
96 Возвращает false
```

<a id="sym-844485"></a>

## FAvaPropertyAnimatorEditorOutliner::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.cpp, строка 99 · function

```
void FAvaPropertyAnimatorEditorOutliner::SetObject_Impl(UObject * InObject)
```

AST · строки 99–103

```
101 Вызывает FAvaOutlinerObject::SetObject_Impl(InObject)
102 Записывает в PropertyAnimator значение Cast<UPropertyAnimatorCoreBase>(InObject)
```

<a id="sym-844486"></a>

## FAvaPropertyAnimatorEditorOutliner::OnAnimatorRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.cpp, строка 105 · function

```
void FAvaPropertyAnimatorEditorOutliner::OnAnimatorRemoved(UPropertyAnimatorCoreComponent * InComponent,UPropertyAnimatorCoreBase * InAnimator,EPropertyAnimatorCoreUpdateEvent InReason) const
```

AST · строки 105–114

```
107 Если (InAnimator && PropertyAnimator.Get(/** EvenIfPendingKill */true) == InAnimator)
109   Если (const TSharedPtr<IAvaOutliner> OwnerOutliner = GetOwnerOutliner())
111     Вызывает OwnerOutliner->RequestRefresh()
```

<a id="sym-844487"></a>

## FAvaPropertyAnimatorEditorOutliner::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.h, строка 17 · prototype

```
FAvaPropertyAnimatorEditorOutliner::UE_AVA_INHERITS_WITH_SUPER(FAvaPropertyAnimatorEditorOutliner,FAvaOutlinerObject)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-844488"></a>

## FAvaPropertyAnimatorEditorOutliner::FAvaPropertyAnimatorEditorOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.h, строка 19 · prototype

```
FAvaPropertyAnimatorEditorOutliner::FAvaPropertyAnimatorEditorOutliner(IAvaOutliner & InOutliner,UPropertyAnimatorCoreBase * InObject)
```

[Разбор связанной реализации](symbols-0845.md#sym-844474)

<a id="sym-844489"></a>

## FAvaPropertyAnimatorEditorOutliner::GetPropertyAnimator

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.h, строка 22 · function

```
UPropertyAnimatorCoreBase * FAvaPropertyAnimatorEditorOutliner::GetPropertyAnimator() const
```

Возвращает результат PropertyAnimator.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает PropertyAnimator.Get()
```

<a id="sym-844490"></a>

## FAvaPropertyAnimatorEditorOutliner::Select

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.h, строка 28 · prototype

```
void FAvaPropertyAnimatorEditorOutliner::Select(FAvaOutlinerScopedSelection & InSelection) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844476)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-844491"></a>

## FAvaPropertyAnimatorEditorOutliner::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.h, строка 29 · prototype

```
FText FAvaPropertyAnimatorEditorOutliner::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844477)

<a id="sym-844492"></a>

## FAvaPropertyAnimatorEditorOutliner::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.h, строка 30 · prototype

```
FText FAvaPropertyAnimatorEditorOutliner::GetIconTooltipText() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844478)

<a id="sym-844493"></a>

## FAvaPropertyAnimatorEditorOutliner::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.h, строка 31 · prototype

```
FSlateIcon FAvaPropertyAnimatorEditorOutliner::GetIcon() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844479)

<a id="sym-844494"></a>

## FAvaPropertyAnimatorEditorOutliner::ShowVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.h, строка 32 · prototype

```
bool FAvaPropertyAnimatorEditorOutliner::ShowVisibility(EAvaOutlinerVisibilityType InVisibilityType) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844480)

<a id="sym-844495"></a>

## FAvaPropertyAnimatorEditorOutliner::GetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.h, строка 33 · prototype

```
bool FAvaPropertyAnimatorEditorOutliner::GetVisibility(EAvaOutlinerVisibilityType InVisibilityType) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844481)

<a id="sym-844496"></a>

## FAvaPropertyAnimatorEditorOutliner::OnVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.h, строка 34 · prototype

```
void FAvaPropertyAnimatorEditorOutliner::OnVisibilityChanged(EAvaOutlinerVisibilityType InVisibilityType,bool bInNewVisibility)
```

[Разбор связанной реализации](symbols-0845.md#sym-844482)

<a id="sym-844497"></a>

## FAvaPropertyAnimatorEditorOutliner::CanDelete

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.h, строка 35 · prototype

```
bool FAvaPropertyAnimatorEditorOutliner::CanDelete() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844483)

<a id="sym-844498"></a>

## FAvaPropertyAnimatorEditorOutliner::Delete

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.h, строка 36 · prototype

```
bool FAvaPropertyAnimatorEditorOutliner::Delete()
```

[Разбор связанной реализации](symbols-0845.md#sym-844484)

<a id="sym-844499"></a>

## FAvaPropertyAnimatorEditorOutliner::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.h, строка 41 · prototype

```
void FAvaPropertyAnimatorEditorOutliner::SetObject_Impl(UObject * InObject)
```

[Разбор связанной реализации](symbols-0845.md#sym-844485)

Комментарий исходника

```
~ Begin FAvaOutlinerObjectItem
```

<a id="sym-844500"></a>

## FAvaPropertyAnimatorEditorOutliner::OnAnimatorRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutliner.h, строка 44 · prototype

```
void FAvaPropertyAnimatorEditorOutliner::OnAnimatorRemoved(UPropertyAnimatorCoreComponent * InComponent,UPropertyAnimatorCoreBase * InAnimator,EPropertyAnimatorCoreUpdateEvent InReason) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844486)

<a id="sym-844501"></a>

## FAvaPropertyAnimatorEditorOutlinerContextMenu::OnExtendOutlinerContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerContextMenu.cpp, строка 14 · function

```
void FAvaPropertyAnimatorEditorOutlinerContextMenu::OnExtendOutlinerContextMenu(UToolMenu * InToolMenu)
```

AST · строки 14–50

```
16 Если (!InToolMenu)
18   Завершает вызов без значения
21 Объявляет — const UAvaOutlinerItemsContext* OutlinerItemsContext = InToolMenu->Context.FindContext<UAvaOutlinerItemsContext>();
23 Если (!IsValid(OutlinerItemsContext))
25   Завершает вызов без значения
28 Объявляет — UPropertyAnimatorCoreEditorSubsystem* EditorSubsystem = UPropertyAnimatorCoreEditorSubsystem::Get();
30 Если (!IsValid(EditorSubsystem))
32   Завершает вызов без значения
35 Объявляет — TSet<UObject*> ContextObjects;
36 Вызывает GetContextObjects(OutlinerItemsContext, ContextObjects)
38 Объявляет — const FPropertyAnimatorCoreEditorMenuContext MenuContext(ContextObjects, {});
39 Объявляет — FPropertyAnimatorCoreEditorMenuOptions MenuOptions( { EPropertyAnimatorCoreEditorMenuType::NewAdvanced , EPropertyAnimatorCoreEditorMenuType::Enable , EPropertyAnimatorCoreEditorMenuType::Disable , EPropertyAnimatorCoreEditorMenuType::Delete } );
47 Вызывает MenuOptions.CreateSubMenu(true)
49 Вызывает EditorSubsystem->FillAnimatorMenu(InToolMenu, MenuContext, MenuOptions)
```

<a id="sym-844502"></a>

## FAvaPropertyAnimatorEditorOutlinerContextMenu::GetContextObjects

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerContextMenu.cpp, строка 52 · function

```
void FAvaPropertyAnimatorEditorOutlinerContextMenu::GetContextObjects(const UAvaOutlinerItemsContext * InContext,TSet<UObject * > & OutObjects)
```

AST · строки 52–90

```
54 Вызывает OutObjects.Empty()
56 Если (!IsValid(InContext) || InContext->GetItems().IsEmpty())
58   Завершает вызов без значения
61 Перебор — for (FAvaOutlinerItemWeakPtr ItemWeak : InContext->GetItems())
63   Объявляет — const TSharedPtr<IAvaOutlinerItem> Item = ItemWeak.Pin();
66   Если (const FAvaOutlinerActor* ActorItem = Item->CastTo<FAvaOutlinerActor>())
68     Если (AActor* Actor = ActorItem->GetActor())
70       Вызывает OutObjects.Add(Actor)
74   Иначе
74     Если (const FAvaPropertyAnimatorEditorOutlinerProxy* AnimatorProxy = Item->CastTo<FAvaPropertyAnimatorEditorOutlinerProxy>())
76       Если (const UPropertyAnimatorCoreComponent* AnimatorComponent = AnimatorProxy->GetPropertyAnimatorComponent())
78         Вызывает OutObjects.Add(AnimatorComponent->GetOwner())
82     Иначе
82       Если (const FAvaPropertyAnimatorEditorOutliner* AnimatorItem = Item->CastTo<FAvaPropertyAnimatorEditorOutliner>())
84         Если (UPropertyAnimatorCoreBase* Animator = AnimatorItem->GetPropertyAnimator())
86           Вызывает OutObjects.Add(Animator)
```

<a id="sym-844503"></a>

## FAvaPropertyAnimatorEditorOutlinerContextMenu::OnExtendOutlinerContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerContextMenu.h, строка 17 · prototype

```
void FAvaPropertyAnimatorEditorOutlinerContextMenu::OnExtendOutlinerContextMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0845.md#sym-844501)

Комментарий исходника

```
Extend outliner context menu
```

<a id="sym-844504"></a>

## FAvaPropertyAnimatorEditorOutlinerContextMenu::GetContextObjects

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerContextMenu.h, строка 20 · prototype

```
void FAvaPropertyAnimatorEditorOutlinerContextMenu::GetContextObjects(const UAvaOutlinerItemsContext * InContext,TSet<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0845.md#sym-844502)

Комментарий исходника

```
Gets all pertinent context object in this context
```

<a id="sym-844505"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerDropHandler.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaPropertyAnimatorEditorOutlinerDropHandler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-844506"></a>

## FAvaPropertyAnimatorEditorOutlinerDropHandler::IsDraggedItemSupported

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerDropHandler.cpp, строка 19 · function

```
bool FAvaPropertyAnimatorEditorOutlinerDropHandler::IsDraggedItemSupported(const FAvaOutlinerItemPtr & InDraggedItem) const
```

AST · строки 19–22

```
21 Возвращает InDraggedItem->IsA<FAvaPropertyAnimatorEditorOutliner>() || InDraggedItem->IsA<FAvaPropertyAnimatorEditorOutlinerProxy>()
```

<a id="sym-844507"></a>

## FAvaPropertyAnimatorEditorOutlinerDropHandler::CanDrop

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerDropHandler.cpp, строка 24 · function

```
TOptional<EItemDropZone> FAvaPropertyAnimatorEditorOutlinerDropHandler::CanDrop(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem) const
```

AST · строки 24–70

```
27 Если (const FAvaOutlinerActor* const TargetActorItem = InTargetItem->CastTo<FAvaOutlinerActor>())
29   Возвращает CanDropOnActor(TargetActorItem->GetActor(), InDropZone)
33 Если (const FAvaPropertyAnimatorEditorOutlinerProxy* const TargetAnimatorProxy = InTargetItem->CastTo<FAvaPropertyAnimatorEditorOutlinerProxy>())
35   Если (const UPropertyAnimatorCoreComponent* const AnimatorComponent = TargetAnimatorProxy->GetPropertyAnimatorComponent())
37     Возвращает CanDropOnActor(AnimatorComponent->GetOwner(), InDropZone)
40   Возвращает TOptional<EItemDropZone>()
44 Объявляет — const FAvaPropertyAnimatorEditorOutliner* const TargetAnimatorItem = InTargetItem->CastTo<FAvaPropertyAnimatorEditorOutliner>();
45 Если (!TargetAnimatorItem || !TargetAnimatorItem->GetPropertyAnimator())
47   Возвращает TOptional<EItemDropZone>()
51 Объявляет — const UPropertyAnimatorCoreBase* TargetAnimator = TargetAnimatorItem->GetPropertyAnimator();
52 Объявляет — TSet<UPropertyAnimatorCoreBase*> DraggedAnimators = GetDraggedAnimators();
54 Цикл — for (TSet<UPropertyAnimatorCoreBase*>::TIterator It(DraggedAnimators); It; ++It)
56   Объявляет — const UPropertyAnimatorCoreBase* Animator = *It;
57   Если (!Animator || Animator->GetAnimatorActor() == TargetAnimator->GetAnimatorActor())
59     Вызывает It.RemoveCurrent()
64 Если (DraggedAnimators.IsEmpty())
66   Возвращает TOptional<EItemDropZone>()
69 Возвращает InDropZone
```

<a id="sym-844508"></a>

## FAvaPropertyAnimatorEditorOutlinerDropHandler::Drop

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerDropHandler.cpp, строка 72 · function

```
bool FAvaPropertyAnimatorEditorOutlinerDropHandler::Drop(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem)
```

AST · строки 72–99

```
74 Если (const FAvaOutlinerActor* const TargetActorItem = InTargetItem->CastTo<FAvaOutlinerActor>())
76   Возвращает DropAnimatorsOnActor(TargetActorItem->GetActor(), InDropZone)
80 Если (const FAvaPropertyAnimatorEditorOutlinerProxy* const TargetAnimatorProxy = InTargetItem->CastTo<FAvaPropertyAnimatorEditorOutlinerProxy>())
82   Если (const UPropertyAnimatorCoreComponent* const AnimatorComponent = TargetAnimatorProxy->GetPropertyAnimatorComponent())
84     Возвращает DropAnimatorsOnActor(AnimatorComponent->GetOwner(), InDropZone)
87   Возвращает false
91 Объявляет — const FAvaPropertyAnimatorEditorOutliner* const TargetAnimatorItem = InTargetItem->CastTo<FAvaPropertyAnimatorEditorOutliner>();
92 Если (!TargetAnimatorItem || !TargetAnimatorItem->GetPropertyAnimator())
94   Возвращает false
97 Объявляет — UPropertyAnimatorCoreBase* TargetAnimator = TargetAnimatorItem->GetPropertyAnimator();
98 Возвращает DropAnimatorsOnAnimator(TargetAnimator, InDropZone)
```

<a id="sym-844509"></a>

## FAvaPropertyAnimatorEditorOutlinerDropHandler::GetDraggedAnimators

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerDropHandler.cpp, строка 101 · function

```
TSet<UPropertyAnimatorCoreBase * > FAvaPropertyAnimatorEditorOutlinerDropHandler::GetDraggedAnimators() const
```

AST · строки 101–131

```
103 Объявляет — TSet<UPropertyAnimatorCoreBase*> DraggedAnimators;
106 Вызывает ForEachItem<IAvaOutlinerItem>([&DraggedAnimators](IAvaOutlinerItem& InItem)->EIterationResult { if (const FAvaPropertyAnimatorEditorOutlinerProxy* const AnimatorItemProxy = InItem.CastTo<FAvaPropertyAnimatorEditorOutlinerProxy>()) { if (const UPropertyAnimatorCoreComponent* const AnimatorComponent = AnimatorItemProxy->GetPropertyAnimatorComponent()) { AnimatorComponent->ForEachAnimator([&DraggedAnimators](UPropertyAnimatorCoreBase* InAnimator) { DraggedAnimators.Add(InAnimator); return true; }); } } else if (const FAvaPropertyAnimatorEditorOutliner* const AnimatorItem = InItem.CastTo<FAvaPropertyAnimatorEditorOutliner>()) { if (UPropertyAnimatorCoreBase* const Animator = AnimatorItem->GetPropertyAnimator()) { DraggedAnimators.Add(Animator); } } return EIterationResult::Continue; })
130 Возвращает DraggedAnimators
```

<a id="sym-844510"></a>

## FAvaPropertyAnimatorEditorOutlinerDropHandler::GetDraggedAnimators::__anonf44f73de0102

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerDropHandler.cpp, строка 107 · function

```
EIterationResult FAvaPropertyAnimatorEditorOutlinerDropHandler::GetDraggedAnimators::__anonf44f73de0102(IAvaOutlinerItem& InItem)
```

Лямбда AST · строки 107–128

```
106 Захват лямбды — [&DraggedAnimators]
108 Если (const FAvaPropertyAnimatorEditorOutlinerProxy* const AnimatorItemProxy = InItem.CastTo<FAvaPropertyAnimatorEditorOutlinerProxy>())
110   Если (const UPropertyAnimatorCoreComponent* const AnimatorComponent = AnimatorItemProxy->GetPropertyAnimatorComponent())
112     Вызывает AnimatorComponent->ForEachAnimator([&DraggedAnimators](UPropertyAnimatorCoreBase* InAnimator) { DraggedAnimators.Add(InAnimator); return true; })
119 Иначе
119   Если (const FAvaPropertyAnimatorEditorOutliner* const AnimatorItem = InItem.CastTo<FAvaPropertyAnimatorEditorOutliner>())
121     Если (UPropertyAnimatorCoreBase* const Animator = AnimatorItem->GetPropertyAnimator())
123       Вызывает DraggedAnimators.Add(Animator)
127 Возвращает EIterationResult::Continue
```

<a id="sym-844511"></a>

## FAvaPropertyAnimatorEditorOutlinerDropHandler::GetDraggedAnimators::__anonf44f73de0102::__anonf44f73de0202

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerDropHandler.cpp, строка 113 · function

```
FAvaPropertyAnimatorEditorOutlinerDropHandler::GetDraggedAnimators::__anonf44f73de0102::__anonf44f73de0202(UPropertyAnimatorCoreBase* InAnimator)
```

Лямбда AST · строки 113–116

```
112 Захват лямбды — [&DraggedAnimators]
114 Вызывает DraggedAnimators.Add(InAnimator)
115 Возвращает true
```

<a id="sym-844512"></a>

## FAvaPropertyAnimatorEditorOutlinerDropHandler::CanDropOnActor

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerDropHandler.cpp, строка 133 · function

```
TOptional<EItemDropZone> FAvaPropertyAnimatorEditorOutlinerDropHandler::CanDropOnActor(AActor * InActor,EItemDropZone InDropZone) const
```

AST · строки 133–161

```
135 Если (!IsValid(InActor))
137   Возвращает TOptional<EItemDropZone>()
140 Объявляет — const UPropertyAnimatorCoreSubsystem* const AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get();
141 Если (!AnimatorSubsystem)
143   Возвращает TOptional<EItemDropZone>()
146 Объявляет — TSet<UPropertyAnimatorCoreBase*> DraggedAnimators = GetDraggedAnimators();
148 Цикл — for (TSet<UPropertyAnimatorCoreBase*>::TIterator It(DraggedAnimators); It; ++It)
150   Объявляет — const UPropertyAnimatorCoreBase* Animator = *It;
151   Если (!Animator || Animator->GetAnimatorActor() == InActor)
153     Вызывает It.RemoveCurrent()
158 Возвращает !DraggedAnimators.IsEmpty() ? EItemDropZone::OntoItem : TOptional<EItemDropZone>()
```

<a id="sym-844513"></a>

## FAvaPropertyAnimatorEditorOutlinerDropHandler::DropAnimatorsOnActor

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerDropHandler.cpp, строка 163 · function

```
bool FAvaPropertyAnimatorEditorOutlinerDropHandler::DropAnimatorsOnActor(AActor * InActor,EItemDropZone InDropZone) const
```

AST · строки 163–221

```
165 Объявляет — const UPropertyAnimatorCoreSubsystem* const AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get();
167 Если (!AnimatorSubsystem)
169   Возвращает false
172 Объявляет — TSet<UPropertyAnimatorCoreBase*> CloneAnimators = GetDraggedAnimators();
175 Цикл — for (TSet<UPropertyAnimatorCoreBase*>::TIterator It(CloneAnimators); It; ++It)
177   Объявляет — const UPropertyAnimatorCoreBase* Animator = *It;
178   Если (!Animator || Animator->GetAnimatorActor() == InActor)
180     Вызывает It.RemoveCurrent()
184 Если (CloneAnimators.IsEmpty())
186   Возвращает false
189 Вызывает UE_LOGF(LogAvaPropertyAnimatorEditorOutlinerDropHandler, Log, "Dropping %i animator(s) on actor %ls" , CloneAnimators.Num() , *InActor->GetActorNameOrLabel())
193 Объявляет — const TSet<UPropertyAnimatorCoreBase*> NewAnimators = AnimatorSubsystem->CloneAnimators(CloneAnimators, InActor, true);
195 Если (NewAnimators.Num() != CloneAnimators.Num())
197   Вызывает UE_LOGF(LogAvaPropertyAnimatorEditorOutlinerDropHandler, Warning, "%ls : Could not clone all %i animators to target actor", *InActor->GetActorNameOrLabel(), CloneAnimators.Num())
199   Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("CloneAnimatorsFail", "An issue occured while cloning animators on an actor"));
200   Записывает в NotificationInfo.ExpireDuration значение 3.f
201   Записывает в NotificationInfo.bFireAndForget значение true
202   Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
207 Если (!FSlateApplication::Get().GetModifierKeys().IsAltDown())
209   Если (!AnimatorSubsystem->RemoveAnimators(CloneAnimators, /** Transact */true))
211     Вызывает UE_LOGF(LogAvaPropertyAnimatorEditorOutlinerDropHandler, Warning, "Could not remove the %i cloned animators on source actor", CloneAnimators.Num())
213     Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("RemoveAnimatorsFail", "An issue occured while removing animators on an actor"));
214     Записывает в NotificationInfo.ExpireDuration значение 3.f
215     Записывает в NotificationInfo.bFireAndForget значение true
216     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
220 Возвращает NewAnimators.Num() > 0
```

<a id="sym-844514"></a>

## FAvaPropertyAnimatorEditorOutlinerDropHandler::DropAnimatorsOnAnimator

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerDropHandler.cpp, строка 223 · function

```
bool FAvaPropertyAnimatorEditorOutlinerDropHandler::DropAnimatorsOnAnimator(UPropertyAnimatorCoreBase * InTargetAnimator,EItemDropZone InDropZone) const
```

AST · строки 223–231

```
225 Если (!IsValid(InTargetAnimator))
227   Возвращает false
230 Возвращает DropAnimatorsOnActor(InTargetAnimator->GetAnimatorActor(), InDropZone)
```

<a id="sym-844515"></a>

## FAvaPropertyAnimatorEditorOutlinerDropHandler::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerDropHandler.h, строка 13 · prototype

```
FAvaPropertyAnimatorEditorOutlinerDropHandler::UE_AVA_INHERITS(FAvaPropertyAnimatorEditorOutlinerDropHandler,FAvaOutlinerItemDropHandler)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-844516"></a>

## FAvaPropertyAnimatorEditorOutlinerDropHandler::IsDraggedItemSupported

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerDropHandler.h, строка 17 · prototype

```
bool FAvaPropertyAnimatorEditorOutlinerDropHandler::IsDraggedItemSupported(const FAvaOutlinerItemPtr & InDraggedItem) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844506)

Комментарий исходника

```
~ Begin FAvaOutlinerItemDropHandler
```

<a id="sym-844517"></a>

## FAvaPropertyAnimatorEditorOutlinerDropHandler::CanDrop

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerDropHandler.h, строка 18 · prototype

```
TOptional<EItemDropZone> FAvaPropertyAnimatorEditorOutlinerDropHandler::CanDrop(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844507)

<a id="sym-844518"></a>

## FAvaPropertyAnimatorEditorOutlinerDropHandler::Drop

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerDropHandler.h, строка 19 · prototype

```
bool FAvaPropertyAnimatorEditorOutlinerDropHandler::Drop(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem)
```

[Разбор связанной реализации](symbols-0845.md#sym-844508)

<a id="sym-844519"></a>

## FAvaPropertyAnimatorEditorOutlinerDropHandler::GetDraggedAnimators

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerDropHandler.h, строка 22 · prototype

```
TSet<UPropertyAnimatorCoreBase * > FAvaPropertyAnimatorEditorOutlinerDropHandler::GetDraggedAnimators() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844509)

<a id="sym-844520"></a>

## FAvaPropertyAnimatorEditorOutlinerDropHandler::CanDropOnActor

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerDropHandler.h, строка 23 · prototype

```
TOptional<EItemDropZone> FAvaPropertyAnimatorEditorOutlinerDropHandler::CanDropOnActor(AActor * InActor,EItemDropZone InDropZone) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844512)

<a id="sym-844521"></a>

## FAvaPropertyAnimatorEditorOutlinerDropHandler::DropAnimatorsOnActor

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerDropHandler.h, строка 24 · prototype

```
bool FAvaPropertyAnimatorEditorOutlinerDropHandler::DropAnimatorsOnActor(AActor * InActor,EItemDropZone InDropZone) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844513)

<a id="sym-844522"></a>

## FAvaPropertyAnimatorEditorOutlinerDropHandler::DropAnimatorsOnAnimator

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerDropHandler.h, строка 25 · prototype

```
bool FAvaPropertyAnimatorEditorOutlinerDropHandler::DropAnimatorsOnAnimator(UPropertyAnimatorCoreBase * InTargetAnimator,EItemDropZone InDropZone) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844514)

<a id="sym-844523"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::FAvaPropertyAnimatorEditorOutlinerProxy

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.cpp, строка 16 · function

```
FAvaPropertyAnimatorEditorOutlinerProxy::FAvaPropertyAnimatorEditorOutlinerProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

AST · строки 16–20

```
17 Инициализирует — : Super(InOutliner, InParentItem)
19 Записывает в ItemIcon значение FSlateIconFinder::FindIconForClass(UPropertyAnimatorCoreComponent::StaticClass())
```

<a id="sym-844524"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::GetPropertyAnimatorComponent

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.cpp, строка 22 · function

```
UPropertyAnimatorCoreComponent * FAvaPropertyAnimatorEditorOutlinerProxy::GetPropertyAnimatorComponent() const
```

AST · строки 22–46

```
24 Объявляет — const FAvaOutlinerItemPtr Parent = GetParent();
26 Если (!Parent.IsValid())
28   Возвращает nullptr
31 Объявляет — const FAvaOutlinerActor* const ActorItem = Parent->CastTo<FAvaOutlinerActor>();
33 Если (!ActorItem)
35   Возвращает nullptr
38 Объявляет — const AActor* Actor = ActorItem->GetActor();
40 Если (!Actor)
42   Возвращает nullptr
45 Возвращает Actor->FindComponentByClass<UPropertyAnimatorCoreComponent>()
```

<a id="sym-844525"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::OnItemRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.cpp, строка 48 · function

```
void FAvaPropertyAnimatorEditorOutlinerProxy::OnItemRegistered()
```

AST · строки 48–52

```
50 Вызывает Super::OnItemRegistered()
51 Вызывает BindDelegates()
```

<a id="sym-844526"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::OnItemUnregistered

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.cpp, строка 54 · function

```
void FAvaPropertyAnimatorEditorOutlinerProxy::OnItemUnregistered()
```

AST · строки 54–58

```
56 Вызывает Super::OnItemUnregistered()
57 Вызывает UnbindDelegates()
```

<a id="sym-844527"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::Select

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.cpp, строка 60 · function

```
void FAvaPropertyAnimatorEditorOutlinerProxy::Select(FAvaOutlinerScopedSelection & InSelection) const
```

AST · строки 60–66

```
62 Если (UPropertyAnimatorCoreComponent* const PropertyAnimatorComponent = GetPropertyAnimatorComponent())
64   Вызывает InSelection.Select(PropertyAnimatorComponent)
```

<a id="sym-844528"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.cpp, строка 68 · function

```
FText FAvaPropertyAnimatorEditorOutlinerProxy::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Animators". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает LOCTEXT("DisplayName", "Animators")
```

<a id="sym-844529"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.cpp, строка 73 · function

```
FSlateIcon FAvaPropertyAnimatorEditorOutlinerProxy::GetIcon() const
```

AST · строки 73–76

```
75 Возвращает ItemIcon
```

<a id="sym-844530"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.cpp, строка 78 · function

```
FText FAvaPropertyAnimatorEditorOutlinerProxy::GetIconTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "Shows all the animators found in the property animator component of an actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает LOCTEXT("Tooltip", "Shows all the animators found in the property animator component of an actor")
```

<a id="sym-844531"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::CanDelete

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.cpp, строка 83 · function

```
bool FAvaPropertyAnimatorEditorOutlinerProxy::CanDelete() const
```

AST · строки 83–86

```
85 Возвращает IsValid(GetPropertyAnimatorComponent())
```

<a id="sym-844532"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::Delete

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.cpp, строка 88 · function

```
bool FAvaPropertyAnimatorEditorOutlinerProxy::Delete()
```

AST · строки 88–99

```
90 Объявляет — const UPropertyAnimatorCoreComponent* AnimatorComponent = GetPropertyAnimatorComponent();
91 Объявляет — const UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get();
93 Если (IsValid(AnimatorComponent) && AnimatorSubsystem)
95   Возвращает AnimatorSubsystem->RemoveAnimators(TSet<UPropertyAnimatorCoreBase*>{AnimatorComponent->GetAnimators()}, /** Transact */false)
98 Возвращает false
```

<a id="sym-844533"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::GetProxiedItems

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.cpp, строка 101 · function

```
void FAvaPropertyAnimatorEditorOutlinerProxy::GetProxiedItems(const TSharedRef<IAvaOutlinerItem> & InParent,TArray<FAvaOutlinerItemPtr> & OutChildren,bool bInRecursive)
```

AST · строки 101–124

```
104 Если (const UPropertyAnimatorCoreComponent* const PropertyAnimatorComponent = GetPropertyAnimatorComponent())
106   Перебор — for (UPropertyAnimatorCoreBase* const PropertyAnimator : PropertyAnimatorComponent->GetAnimators())
108     Если (!PropertyAnimator)
110       Переходит к следующей итерации — continue;
113     Объявляет — const FAvaOutlinerItemPtr AnimatorItem = Outliner.FindOrAdd<FAvaPropertyAnimatorEditorOutliner>(PropertyAnimator);
114     Вызывает AnimatorItem->SetParent(SharedThis(this))
116     Вызывает OutChildren.Add(AnimatorItem)
118     Если (bInRecursive)
120       Вызывает AnimatorItem->FindChildren(OutChildren, bInRecursive)
```

<a id="sym-844534"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.cpp, строка 126 · function

```
void FAvaPropertyAnimatorEditorOutlinerProxy::BindDelegates()
```

AST · строки 126–132

```
128 Вызывает UnbindDelegates()
129 Вызывает UPropertyAnimatorCoreBase::OnPropertyAnimatorAdded().AddSP(this, &FAvaPropertyAnimatorEditorOutlinerProxy::OnPropertyAnimatorUpdated)
130 Вызывает UPropertyAnimatorCoreBase::OnPropertyAnimatorRemoved().AddSP(this, &FAvaPropertyAnimatorEditorOutlinerProxy::OnPropertyAnimatorUpdated)
131 Вызывает UPropertyAnimatorCoreBase::OnPropertyAnimatorRenamed().AddSP(this, &FAvaPropertyAnimatorEditorOutlinerProxy::OnPropertyAnimatorUpdated)
```

<a id="sym-844535"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.cpp, строка 134 · function

```
void FAvaPropertyAnimatorEditorOutlinerProxy::UnbindDelegates()
```

AST · строки 134–139

```
136 Вызывает UPropertyAnimatorCoreBase::OnPropertyAnimatorAdded().RemoveAll(this)
137 Вызывает UPropertyAnimatorCoreBase::OnPropertyAnimatorRemoved().RemoveAll(this)
138 Вызывает UPropertyAnimatorCoreBase::OnPropertyAnimatorRenamed().RemoveAll(this)
```

<a id="sym-844536"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::OnPropertyAnimatorUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.cpp, строка 141 · function

```
void FAvaPropertyAnimatorEditorOutlinerProxy::OnPropertyAnimatorUpdated(UPropertyAnimatorCoreComponent * InComponent,UPropertyAnimatorCoreBase * InAnimator,EPropertyAnimatorCoreUpdateEvent InReason)
```

AST · строки 141–153

```
143 Объявляет — const UPropertyAnimatorCoreComponent* ActiveAnimatorComponent = GetPropertyAnimatorComponent();
145 Если (IsValid(InAnimator) && IsValid(ActiveAnimatorComponent))
147   Если (InComponent == ActiveAnimatorComponent)
149     Вызывает RefreshChildren()
150     Вызывает Outliner.RequestRefresh()
```

<a id="sym-844537"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.h, строка 16 · prototype

```
FAvaPropertyAnimatorEditorOutlinerProxy::UE_AVA_INHERITS_WITH_SUPER(FAvaPropertyAnimatorEditorOutlinerProxy,FAvaOutlinerItemProxy)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-844538"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::FAvaPropertyAnimatorEditorOutlinerProxy

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.h, строка 18 · prototype

```
FAvaPropertyAnimatorEditorOutlinerProxy::FAvaPropertyAnimatorEditorOutlinerProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

[Разбор связанной реализации](symbols-0845.md#sym-844523)

<a id="sym-844539"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::GetPropertyAnimatorComponent

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.h, строка 20 · prototype

```
UPropertyAnimatorCoreComponent * FAvaPropertyAnimatorEditorOutlinerProxy::GetPropertyAnimatorComponent() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844524)

<a id="sym-844540"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::OnItemRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.h, строка 23 · prototype

```
void FAvaPropertyAnimatorEditorOutlinerProxy::OnItemRegistered()
```

[Разбор связанной реализации](symbols-0845.md#sym-844525)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-844541"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::OnItemUnregistered

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.h, строка 24 · prototype

```
void FAvaPropertyAnimatorEditorOutlinerProxy::OnItemUnregistered()
```

[Разбор связанной реализации](symbols-0845.md#sym-844526)

<a id="sym-844542"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::Select

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.h, строка 25 · prototype

```
void FAvaPropertyAnimatorEditorOutlinerProxy::Select(FAvaOutlinerScopedSelection & InSelection) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844527)

<a id="sym-844543"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.h, строка 26 · prototype

```
FText FAvaPropertyAnimatorEditorOutlinerProxy::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844528)

<a id="sym-844544"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.h, строка 27 · prototype

```
FSlateIcon FAvaPropertyAnimatorEditorOutlinerProxy::GetIcon() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844529)

<a id="sym-844545"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.h, строка 28 · prototype

```
FText FAvaPropertyAnimatorEditorOutlinerProxy::GetIconTooltipText() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844530)

<a id="sym-844546"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::CanDelete

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.h, строка 29 · prototype

```
bool FAvaPropertyAnimatorEditorOutlinerProxy::CanDelete() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844531)

<a id="sym-844547"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::Delete

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.h, строка 30 · prototype

```
bool FAvaPropertyAnimatorEditorOutlinerProxy::Delete()
```

[Разбор связанной реализации](symbols-0845.md#sym-844532)

<a id="sym-844548"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::GetProxiedItems

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.h, строка 34 · prototype

```
void FAvaPropertyAnimatorEditorOutlinerProxy::GetProxiedItems(const TSharedRef<IAvaOutlinerItem> & InParent,TArray<FAvaOutlinerItemPtr> & OutChildren,bool bInRecursive)
```

[Разбор связанной реализации](symbols-0845.md#sym-844533)

Комментарий исходника

```
~ Begin FAvaOutlinerItemProxy
```

<a id="sym-844549"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.h, строка 38 · prototype

```
void FAvaPropertyAnimatorEditorOutlinerProxy::BindDelegates()
```

[Разбор связанной реализации](symbols-0845.md#sym-844534)

<a id="sym-844550"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.h, строка 39 · prototype

```
void FAvaPropertyAnimatorEditorOutlinerProxy::UnbindDelegates()
```

[Разбор связанной реализации](symbols-0845.md#sym-844535)

<a id="sym-844551"></a>

## FAvaPropertyAnimatorEditorOutlinerProxy::OnPropertyAnimatorUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/Private/Outliner/AvaPropertyAnimatorEditorOutlinerProxy.h, строка 41 · prototype

```
void FAvaPropertyAnimatorEditorOutlinerProxy::OnPropertyAnimatorUpdated(UPropertyAnimatorCoreComponent * InComponent,UPropertyAnimatorCoreBase * InAnimator,EPropertyAnimatorCoreUpdateEvent InReason)
```

[Разбор связанной реализации](symbols-0845.md#sym-844536)

<a id="sym-844552"></a>

## FAvaRCControllerId::FAvaRCControllerId

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRCControllerId.cpp, строка 7 · function

```
FAvaRCControllerId::FAvaRCControllerId(URCVirtualPropertyBase * InController)
```

AST · строки 7–10

```
8 Инициализирует — : Name(InController ? InController->DisplayName : NAME_None)
9 Пустое тело функции.
```

<a id="sym-844553"></a>

## FAvaRCControllerId::FindController

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRCControllerId.cpp, строка 12 · function

```
URCVirtualPropertyBase * FAvaRCControllerId::FindController(URemoteControlPreset * InPreset) const
```

AST · строки 12–19

```
14 Если (InPreset)
16   Возвращает InPreset->GetControllerByDisplayName(Name)
18 Возвращает nullptr
```

<a id="sym-844554"></a>

## FAvaRCControllerId::ToText

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRCControllerId.cpp, строка 21 · function

```
FText FAvaRCControllerId::ToText() const
```

Возвращает результат FText::FromName с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FText::FromName(Name)
```

<a id="sym-844555"></a>

## UAvaRCLibrary::GetControlledActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRCLibrary.cpp, строка 10 · function

```
TArray<AActor * > UAvaRCLibrary::GetControlledActors(UObject * InWorldContextObject,URCVirtualPropertyBase * InController)
```

AST · строки 10–78

```
12 Если (!InWorldContextObject)
14   Возвращает {}
21 Объявляет — const UWorld* World = InWorldContextObject->IsA<UWorld>() ? CastChecked<UWorld>(InWorldContextObject) : InWorldContextObject->GetTypedOuter<UWorld>();
25 Если (!World)
27   Возвращает {}
30 Объявляет — URCController* Controller = Cast<URCController>(InController);
31 Если (!Controller)
33   Возвращает {}
36 Объявляет — URemoteControlPreset* Preset = Controller->GetTypedOuter<URemoteControlPreset>();
37 Если (!Preset)
39   Возвращает {}
42 Объявляет — TArray<AActor*> ControlledActors;
44 Перебор — for (URCBehaviour* Behavior : Controller->GetBehaviors())
46   Если (!Behavior || !Behavior->ActionContainer)
48     Переходит к следующей итерации — continue;
51   Вызывает Behavior->ActionContainer->ForEachAction([Preset, World, &ControlledActors](URCAction* InAction) { TSharedPtr<FRemoteControlEntity> Entity = Preset->GetExposedEntity(InAction->ExposedFieldId).Pin(); if (!Entity.IsValid()) { return; } UObject* Object = Entity->GetBoundObjectForWorld(World); if (!Object) { return; } if (AActor* Actor = Cast<AActor>(Object)) { ControlledActors.Add(Actor); } else if (AActor* OuterActor = Object->GetTypedOuter<AActor>()) { ControlledActors.Add(OuterActor); } } , /*bRecursive*/true)
77 Возвращает ControlledActors
```

<a id="sym-844556"></a>

## UAvaRCLibrary::GetControlledActors::__anon0a0bea610102

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRCLibrary.cpp, строка 52 · function

```
UAvaRCLibrary::GetControlledActors::__anon0a0bea610102(URCAction* InAction)
```

Лямбда AST · строки 52–73

```
51 Захват лямбды — [Preset, World, &ControlledActors]
53 Объявляет — TSharedPtr<FRemoteControlEntity> Entity = Preset->GetExposedEntity(InAction->ExposedFieldId).Pin();
54 Если (!Entity.IsValid())
56   Завершает вызов без значения
59 Объявляет — UObject* Object = Entity->GetBoundObjectForWorld(World);
60 Если (!Object)
62   Завершает вызов без значения
65 Если (AActor* Actor = Cast<AActor>(Object))
67   Вызывает ControlledActors.Add(Actor)
69 Иначе
69   Если (AActor* OuterActor = Object->GetTypedOuter<AActor>())
71     Вызывает ControlledActors.Add(OuterActor)
```

<a id="sym-844557"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaRemoteControlRebind,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-844558"></a>

## UE::AvaRemoteControl::Private::GetBindingContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 12 · function

```
const FRemoteControlInitialBindingContext * UE::AvaRemoteControl::Private::GetBindingContext(URemoteControlLevelDependantBinding * InLevelDependantBinding)
```

AST · строки 12–20

```
14 Объявляет — const FStructProperty* const BindingContextProperty = FindFProperty<FStructProperty>(InLevelDependantBinding->GetClass(), TEXT("BindingContext"));
15 Если (BindingContextProperty && BindingContextProperty->Struct->IsChildOf(FRemoteControlInitialBindingContext::StaticStruct()))
17   Возвращает BindingContextProperty->ContainerPtrToValuePtr<FRemoteControlInitialBindingContext>(InLevelDependantBinding)
19 Возвращает nullptr
```

<a id="sym-844559"></a>

## UE::AvaRemoteControl::Private::GetSupportedClassPathFromBindings

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 22 · function

```
FTopLevelAssetPath UE::AvaRemoteControl::Private::GetSupportedClassPathFromBindings(const TArray<TWeakObjectPtr<URemoteControlBinding>> & InBindings)
```

AST · строки 22–52

```
24 Перебор — for (const TWeakObjectPtr<URemoteControlBinding>& Binding : InBindings)
26   Если (!Binding.IsValid())
28     Переходит к следующей итерации — continue;
31   Объявляет — URemoteControlLevelDependantBinding* LevelDependantBinding = Cast<URemoteControlLevelDependantBinding>(Binding.Get());
32   Если (!LevelDependantBinding)
34     Переходит к следующей итерации — continue;
37   Объявляет — const FRemoteControlInitialBindingContext* const BindingContext = GetBindingContext(LevelDependantBinding);
38   Если (!BindingContext)
40     Переходит к следующей итерации — continue;
43   Если (!BindingContext->SupportedClass)
45     Переходит к следующей итерации — continue;
48   Возвращает BindingContext->SupportedClass->GetClassPathName()
51 Возвращает FTopLevelAssetPath()
```

<a id="sym-844560"></a>

## FAvaRemoteControlRebindPrivateHelper::GetActorsOfClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 75 · function

```
bool FAvaRemoteControlRebindPrivateHelper::GetActorsOfClass(const ULevel * InLevel,const UClass * InTargetClass,TArray<AActor * > & OutActors)
```

AST · строки 75–89

```
77 Если (InLevel)
79   Вызывает OutActors.Reserve(InLevel->Actors.Num())
80   Перебор — for (const TObjectPtr<AActor>& Actor : InLevel->Actors)
82     Если (IsValid(Actor.Get()) && Actor->GetClass()->IsChildOf(InTargetClass))
84       Вызывает OutActors.Add(Actor)
88 Возвращает !OutActors.IsEmpty()
```

<a id="sym-844561"></a>

## FAvaRemoteControlRebindPrivateHelper::GetActorsOfClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 96 · function

```
bool FAvaRemoteControlRebindPrivateHelper::GetActorsOfClass(UWorld * InPresetWorld,UClass * InTargetClass,TArray<AActor * > & OutActors)
```

AST · строки 96–111

```
98 Если (InPresetWorld)
100   Цикл — for (TActorIterator<AActor> It(InPresetWorld, InTargetClass, EActorIteratorFlags::SkipPendingKill); It; ++It)
104     Если (*It)
106       Вызывает OutActors.Add(*It)
110 Возвращает !OutActors.IsEmpty()
```

<a id="sym-844562"></a>

## FAvaRemoteControlRebindPrivateHelper::FindByName

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 113 · function

```
UObject * FAvaRemoteControlRebindPrivateHelper::FindByName(const TArray<AActor * > & InPotentialMatches,FName InTargetName)
```

AST · строки 113–124

```
115 Перебор — for (AActor* Actor : InPotentialMatches)
118   Если (Actor->GetFName() == InTargetName)
120     Возвращает Actor
123 Возвращает nullptr
```

<a id="sym-844563"></a>

## FAvaRemoteControlRebindPrivateHelper::TryRebindPair

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 126 · function

```
bool FAvaRemoteControlRebindPrivateHelper::TryRebindPair(URemoteControlLevelDependantBinding * InBindingToRebind,AActor * InActor,UObject * InSubObject)
```

AST · строки 126–147

```
128 Объявляет — const TPair<AActor*, UObject*> Pair = TPair<AActor*, UObject*> { InActor, InSubObject };
129 Если (!BoundObjects.Contains(Pair))
131   Вызывает BoundObjects.Add(Pair)
132   Вызывает InBindingToRebind->Modify()
133   Если (InSubObject)
135     Вызывает InBindingToRebind->SetBoundObject(InSubObject)
137   Иначе
139     Вызывает InBindingToRebind->SetBoundObject(InActor)
141   Возвращает true
144 Записывает в BindFailureReason значение FString::Printf(TEXT("Another binding is already bound to {Owner:%s, SubObject:%s}.\n"), *GetPathNameSafe(InActor), *GetPathNameSafe(InSubObject))
146 Возвращает false
```

<a id="sym-844564"></a>

## FAvaRemoteControlRebindPrivateHelper::GetSubObjectPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 149 · function

```
FString FAvaRemoteControlRebindPrivateHelper::GetSubObjectPath(const FRemoteControlInitialBindingContext * InBindingContext)
```

AST · строки 149–152

```
151 Возвращает InBindingContext->HasValidSubObjectPath() ? InBindingContext->SubObjectPath : InBindingContext->ComponentName.ToString()
```

<a id="sym-844565"></a>

## FAvaRemoteControlRebindPrivateHelper::GetSubObjectBasedOnName

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 154 · function

```
UObject * FAvaRemoteControlRebindPrivateHelper::GetSubObjectBasedOnName(const FRemoteControlInitialBindingContext * InBindingContext,UObject * InObject) const
```

AST · строки 154–168

```
156 Объявляет — UObject* TargetSubObject = InBindingContext->HasValidSubObjectPath() ? FindObject<UObject>(InObject, *InBindingContext->SubObjectPath) : nullptr;
157 Если (!TargetSubObject)
159   Объявляет — const FName InitialComponentName = InBindingContext->ComponentName;
160   Записывает в TargetSubObject значение FindObject<UObject>(InObject, *InitialComponentName.ToString())
163 Если (TargetSubObject && TargetSubObject->GetClass()->IsChildOf(InBindingContext->SupportedClass.LoadSynchronous()))
165   Возвращает TargetSubObject
167 Возвращает nullptr
```

<a id="sym-844566"></a>

## FAvaRemoteControlRebindPrivateHelper::RebindComponentBasedOnClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 170 · function

```
bool FAvaRemoteControlRebindPrivateHelper::RebindComponentBasedOnClass(const FRemoteControlInitialBindingContext * InBindingContext,URemoteControlLevelDependantBinding * InBinding,AActor * InActorMatch)
```

AST · строки 170–189

```
172 Если (UClass* SupportedClass = InBindingContext->SupportedClass.LoadSynchronous())
174   Если (InActorMatch && SupportedClass->IsChildOf(UActorComponent::StaticClass()))
176     Объявляет — TArray<UActorComponent*> Components;
177     Вызывает InActorMatch->GetComponents(SupportedClass, Components)
179     Перебор — for (UActorComponent* Component : Components)
181       Если (TryRebindPair(InBinding, Component->GetOwner(), Component))
183         Возвращает true
188 Возвращает false
```

<a id="sym-844567"></a>

## FAvaRemoteControlRebindPrivateHelper::TryRebindSubObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 191 · function

```
bool FAvaRemoteControlRebindPrivateHelper::TryRebindSubObject(const FRemoteControlInitialBindingContext * InBindingContext,URemoteControlLevelDependantBinding * InBindingToRebind,UObject * InPotentialMatch)
```

AST · строки 191–211

```
193 Если (UObject* TargetSubObject = GetSubObjectBasedOnName(InBindingContext, InPotentialMatch))
195   Возвращает TryRebindPair(InBindingToRebind, TargetSubObject->GetTypedOuter<AActor>(), TargetSubObject)
198 Объявляет — const bool bBound = RebindComponentBasedOnClass(InBindingContext, InBindingToRebind, Cast<AActor>(InPotentialMatch));
199 Если (bBound)
201   Вызывает UE_LOGF(LogAvaRemoteControlRebind, Warning, "Binding \"%ls\": Could not find component (\"%ls\") by name nor by path (\"%ls\"). Bound to \"%ls\" by class instead.", *InBindingToRebind->Name, *InBindingContext->ComponentName.ToString(), *InBindingContext->SubObjectPath, *InBindingToRebind->GetLastBoundObjectPath().ToString())
206 Иначе
208   Записывает в BindFailureReason значение FString::Printf(TEXT("Binding by component class failed: Actor: %s had no components of class %s.\n"), *InPotentialMatch->GetFullName(), *InBindingContext->SupportedClass.ToString())
210 Возвращает bBound
```

<a id="sym-844568"></a>

## FAvaRemoteControlRebindPrivateHelper::FindSubObjectToRebind

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 213 · function

```
bool FAvaRemoteControlRebindPrivateHelper::FindSubObjectToRebind(const FRemoteControlInitialBindingContext * InBindingContext,URemoteControlLevelDependantBinding * InBindingToRebind,const TArray<AActor * > & InObjectsWithSupportedClass)
```

AST · строки 213–242

```
215 Если (UObject* ActorMatch = FindByName(InObjectsWithSupportedClass, InBindingContext->OwnerActorName))
218   Если (!TryRebindSubObject(InBindingContext, InBindingToRebind, ActorMatch))
220     Возвращает false
222   Возвращает true
224 Иначе
227   Перебор — for (UObject* Object : InObjectsWithSupportedClass)
229     Если (TryRebindSubObject(InBindingContext, InBindingToRebind, Object))
231       Вызывает UE_LOGF(LogAvaRemoteControlRebind, Warning, "Binding \"%ls\": Could not bind actor by name (\"%ls\"). Bound to \"%ls\" by class instead.", *InBindingToRebind->Name, *InBindingContext->OwnerActorName.ToString(), *InBindingToRebind->GetLastBoundObjectPath().ToString())
234       Возвращает true
238   Записывает в BindFailureReason значение FString::Printf(TEXT("Bind by SubObjectPath: Actor \"%s\" not found, and couldn't find sub-object \"%s\" under any other actors of class \"%s\"."), *InBindingContext->OwnerActorName.ToString(), *GetSubObjectPath(InBindingContext), *InBindingContext->OwnerActorClass.ToString())
241 Возвращает false
```

<a id="sym-844569"></a>

## FAvaRemoteControlRebindPrivateHelper::RebindUsingActorName

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 244 · function

```
bool FAvaRemoteControlRebindPrivateHelper::RebindUsingActorName(const FRemoteControlInitialBindingContext * InBindingContext,URemoteControlLevelDependantBinding * InBindingToRebind,const TArray<AActor * > & InObjectsWithSupportedClass)
```

AST · строки 244–251

```
246 Если (UObject* Match = FindByName(InObjectsWithSupportedClass, InBindingContext->OwnerActorName))
248   Возвращает TryRebindPair(InBindingToRebind, Cast<AActor>(Match), nullptr)
250 Возвращает false
```

<a id="sym-844570"></a>

## FAvaRemoteControlRebindPrivateHelper::RebindUsingClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 253 · function

```
bool FAvaRemoteControlRebindPrivateHelper::RebindUsingClass(URemoteControlLevelDependantBinding * InBindingToRebind,const TArray<AActor * > & InObjectsWithSupportedClass)
```

AST · строки 253–263

```
255 Перебор — for (UObject* PotentialMatch : InObjectsWithSupportedClass)
257   Если (TryRebindPair(InBindingToRebind, Cast<AActor>(PotentialMatch), nullptr))
259     Возвращает true
262 Возвращает false
```

<a id="sym-844571"></a>

## FAvaRemoteControlRebindPrivateHelper::Rebind

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 265 · function

```
bool FAvaRemoteControlRebindPrivateHelper::Rebind(URemoteControlLevelDependantBinding * InBindingToRebind,const ULevel * InLevel,const URemoteControlPreset * InPreset)
```

AST · строки 265–327

```
267 Объявляет — using namespace UE::AvaRemoteControl::Private;
268 Объявляет — const FRemoteControlInitialBindingContext* const BindingContext = GetBindingContext(InBindingToRebind);
269 Если (!BindingContext)
271   Записывает в BindFailureReason значение FString::Printf(TEXT("Can't get binding context."))
272   Возвращает false
275 Объявляет — UClass* OwnerClass = BindingContext->OwnerActorClass.LoadSynchronous();
276 Если (!OwnerClass)
278   Записывает в BindFailureReason значение FString::Printf(TEXT("Can't load owner class \"%s\". Missing plugin?"), *BindingContext->OwnerActorClass.ToString())
279   Возвращает false
282 Объявляет — TArray<AActor*> ObjectsWithSupportedClass;
283 Если (InLevel)
285   Если (!GetActorsOfClass(InLevel, OwnerClass, ObjectsWithSupportedClass))
287     Записывает в BindFailureReason значение FString::Printf(TEXT("Level \"%s\" doesn't have actors of class \"%s\"."), *InLevel->GetName(), *BindingContext->OwnerActorClass.ToString())
288     Возвращает false
291 Иначе
293   Если (!GetActorsOfClass(InPreset->GetWorld(false), OwnerClass, ObjectsWithSupportedClass))
295     Записывает в BindFailureReason значение FString::Printf(TEXT("World doesn't have actors of class \"%s\"."), *BindingContext->OwnerActorClass.ToString())
296     Возвращает false
300 Если (BindingContext->HasValidSubObjectPath() || BindingContext->HasValidComponentName())
302   Возвращает FindSubObjectToRebind(BindingContext, InBindingToRebind, ObjectsWithSupportedClass)
304 Иначе
306   Если (!RebindUsingActorName(BindingContext, InBindingToRebind, ObjectsWithSupportedClass))
308     Если (RebindUsingClass(InBindingToRebind, ObjectsWithSupportedClass))
310       Вызывает UE_LOGF(LogAvaRemoteControlRebind, Warning, "Binding \"%ls\": Could not bind actor by name (\"%ls\"). Bound to \"%ls\" by class instead.", *InBindingToRebind->Name, *BindingContext->OwnerActorName.ToString(), *InBindingToRebind->GetLastBoundObjectPath().ToString())
313       Возвращает true
315     Иначе
317       Записывает в BindFailureReason значение FString::Printf(TEXT("Failed to bind by name (\"%s\") or class (\"%s\"."), *BindingContext->OwnerActorName.ToString(), *BindingContext->OwnerActorClass.ToString())
321   Иначе
323     Возвращает true
326 Возвращает false
```

<a id="sym-844572"></a>

## FAvaRemoteControlRebindPrivateHelper::GetBindingDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 329 · function

```
FString FAvaRemoteControlRebindPrivateHelper::GetBindingDescription(URemoteControlBinding * InBinding) const
```

AST · строки 329–355

```
331 Объявляет — using namespace UE::AvaRemoteControl::Private;
332 Если (URemoteControlLevelDependantBinding* LevelDependantBinding = Cast<URemoteControlLevelDependantBinding>(InBinding))
334   Если (const FRemoteControlInitialBindingContext* BindingContext = GetBindingContext(LevelDependantBinding))
337     Если (BindingContext->HasValidSubObjectPath())
339       Возвращает FString::Printf(TEXT("Name: %s - Actor: %s, SubObject: %s"), *InBinding->Name, *BindingContext->OwnerActorName.ToString(), *BindingContext->SubObjectPath)
343     Если (BindingContext->HasValidComponentName())
345       Возвращает FString::Printf(TEXT("Name: %s - Actor: %s, Component: %s"), *InBinding->Name, *BindingContext->OwnerActorName.ToString(), *BindingContext->ComponentName.ToString())
348     Возвращает FString::Printf(TEXT("Name: %s - Actor: %s, Class: %s (subobject path invalid)"), *InBinding->Name, *BindingContext->OwnerActorName.ToString(), *BindingContext->OwnerActorClass.ToString())
354 Возвращает FString::Printf(TEXT("Name: %s - Not level dependent."), *InBinding->Name)
```

<a id="sym-844573"></a>

## FAvaRemoteControlRebindPrivateHelper::ListEntitiesForBinding

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 357 · function

```
FString FAvaRemoteControlRebindPrivateHelper::ListEntitiesForBinding(URemoteControlPreset * InPreset,const URemoteControlBinding * InBinding)
```

AST · строки 357–378

```
359 Объявляет — FString Entities;
360 Перебор — for (TWeakPtr<const FRemoteControlEntity> EntityWeak : InPreset->GetExposedEntities())
362   Если (const TSharedPtr<const FRemoteControlEntity> Entity = EntityWeak.Pin())
364     Перебор — for (const TWeakObjectPtr<URemoteControlBinding> Binding : Entity->GetBindings())
366       Если (Binding.Get() == InBinding)
368         Если (!Entities.IsEmpty())
370           Обновляет Entities операцией += с TEXT(", ")
372         Обновляет Entities операцией += с Entity->GetLabel().ToString()
377 Возвращает Entities
```

<a id="sym-844574"></a>

## FAvaRemoteControlRebindPrivateHelper::FixupBindings

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 380 · function

```
void FAvaRemoteControlRebindPrivateHelper::FixupBindings(URemoteControlPreset * InPreset,const ULevel * InLevel)
```

AST · строки 380–405

```
382 Объявляет — using namespace UE::AvaRemoteControl::Private;
385 Перебор — for (URemoteControlBinding* Binding : InPreset->Bindings)
387   Объявляет — URemoteControlLevelDependantBinding* LevelDependantBinding = Cast<URemoteControlLevelDependantBinding>(Binding);
388   Если (!LevelDependantBinding)
390     Вызывает UE_LOGF(LogAvaRemoteControlRebind, Warning, "Binding \"%ls\" is of type \"%ls\" expected \"URemoteControlLevelDependantBinding\".", *Binding->Name, *Binding->GetClass()->GetFName().ToString())
392     Переходит к следующей итерации — continue;
395   Записывает в BindFailureReason значение FString()
396   Если (!Rebind(LevelDependantBinding, InLevel, InPreset))
399     Вызывает UE_LOGF(LogAvaRemoteControlRebind, Error, "Binding {%ls} for entities {%ls} failed: %ls", *GetBindingDescription(LevelDependantBinding), *ListEntitiesForBinding(InPreset, LevelDependantBinding), *BindFailureReason)
```

<a id="sym-844575"></a>

## FAvaRemoteControlRebind::RebindUnboundEntities

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 408 · function

```
void FAvaRemoteControlRebind::RebindUnboundEntities(URemoteControlPreset * InPreset,const ULevel * InLevel)
```

AST · строки 408–418

```
410 Если (InPreset)
412   Объявляет — FAvaRemoteControlRebindPrivateHelper Helper;
413   Вызывает Helper.FixupBindings(InPreset, InLevel)
415   Вызывает InPreset->RebindUnboundEntities()
416   Вызывает ResolveAllFieldPathInfos(InPreset)
```

<a id="sym-844576"></a>

## FAvaRemoteControlRebind::ResolveAllFieldPathInfos

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlRebind.cpp, строка 420 · function

```
void FAvaRemoteControlRebind::ResolveAllFieldPathInfos(URemoteControlPreset * InPreset)
```

AST · строки 420–449

```
422 Вызывает check(InPreset)
423 Объявляет — TArray<TWeakPtr<FRemoteControlField>> RCFields = InPreset->GetExposedEntities<FRemoteControlField>();
424 Перебор — for (TWeakPtr<FRemoteControlField> RCFieldWeak : RCFields)
426   Если (const TSharedPtr<FRemoteControlField> RCField = RCFieldWeak.Pin())
428     Если (!RCField->FieldPathInfo.IsResolved())
430       Объявляет — bool bResolved = false;
432       Объявляет — const TArray<UObject*> Objects = RCField->GetBoundObjects();
433       Если (Objects.Num() != 0)
435         Записывает в bResolved значение RCField->FieldPathInfo.Resolve(Objects[0])
438       Если (!bResolved)
441         Объявляет — using namespace UE::AvaRemoteControl::Private;
442         Вызывает UE_LOGF(LogAvaRemoteControlRebind, Error, "Unresolved Field \"%ls\" of class \"%ls\".", *RCField->FieldPathInfo.ToString(), *GetSupportedClassPathFromBindings(RCField->GetBindings()).ToString())
```

<a id="sym-844577"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlUtils.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaRemoteControlUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-844578"></a>

## FAvaRemoteControlUtils::RegisterRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlUtils.cpp, строка 11 · function

```
bool FAvaRemoteControlUtils::RegisterRemoteControlPreset(URemoteControlPreset * InRemoteControlPreset,bool bInEnsureUniqueId)
```

AST · строки 11–75

```
14 Если (!InRemoteControlPreset || !ensure(InRemoteControlPreset->IsControllerContainerValid()))
16   Возвращает false
19 Объявляет — IRemoteControlModule& RemoteControlModule = IRemoteControlModule::Get();
23 Если (const URemoteControlPreset* ResolvedPresetByName = RemoteControlModule.ResolvePreset(InRemoteControlPreset->GetPresetName()))
25   Если (ResolvedPresetByName == InRemoteControlPreset)
27     Вызывает UE_LOGF(LogAvaRemoteControlUtils, Verbose, "Preset \"%ls\" (id:%ls) is already registered.", *InRemoteControlPreset->GetPresetName().ToString(), *InRemoteControlPreset->GetPresetId().ToString())
29     Возвращает true
33 Если (bInEnsureUniqueId)
36   Если (const URemoteControlPreset* RegisteredPresetById = RemoteControlModule.ResolvePreset(InRemoteControlPreset->GetPresetId()))
39     Если (RegisteredPresetById == InRemoteControlPreset)
41       Вызывает UE_LOGF(LogAvaRemoteControlUtils, Warning, "Preset \"%ls\" (id:%ls) is already registered. Can't register again.", *InRemoteControlPreset->GetPresetName().ToString(), *InRemoteControlPreset->GetPresetId().ToString())
43       Возвращает true
52     Если (const FProperty* const Property = FindFProperty<FProperty>(URemoteControlPreset::StaticClass(), TEXT("PresetId")))
54       Если (FGuid* TheGuid = Property->ContainerPtrToValuePtr<FGuid>(InRemoteControlPreset))
56         Записывает в *TheGuid значение FGuid::NewGuid()
62 Вызывает UE_LOGF(LogAvaRemoteControlUtils, Verbose, "Registering RC Preset: \"%ls\" (id:%ls).", *InRemoteControlPreset->GetPresetName().ToString(), *InRemoteControlPreset->GetPresetId().ToString())
65 Если (URemoteControlComponentsSubsystem* RemoteControlComponentsSubsystem = URemoteControlComponentsSubsystem::Get())
68   Вызывает RemoteControlComponentsSubsystem->RegisterPreset(InRemoteControlPreset)
73 Объявляет — constexpr bool bReplaceExisting = true;
74 Возвращает RemoteControlModule.RegisterEmbeddedPreset(InRemoteControlPreset, bReplaceExisting)
```

<a id="sym-844579"></a>

## FAvaRemoteControlUtils::UnregisterRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlUtils.cpp, строка 77 · function

```
void FAvaRemoteControlUtils::UnregisterRemoteControlPreset(URemoteControlPreset * InRemoteControlPreset)
```

AST · строки 77–112

```
79 Если (!InRemoteControlPreset)
81   Завершает вызов без значения
85 Объявляет — IRemoteControlModule& RemoteControlModule = IRemoteControlModule::Get();
90 Объявляет — const URemoteControlPreset* ResolvedPreset = RemoteControlModule.ResolvePreset(InRemoteControlPreset->GetPresetName());
93 Если (ResolvedPreset && ResolvedPreset != InRemoteControlPreset)
95   Вызывает UE_LOGF(LogAvaRemoteControlUtils, Verbose, "Didn't unregister RC Preset: \"%ls\" (id:%ls), was replaced by Preset with id:%ls." , *InRemoteControlPreset->GetPresetName().ToString() , *InRemoteControlPreset->GetPresetId().ToString() , ResolvedPreset ? *ResolvedPreset->GetPresetId().ToString() : TEXT("None"))
99   Завершает вызов без значения
102 Вызывает UE_LOGF(LogAvaRemoteControlUtils, Verbose, "Unregistering RC Preset: \"%ls\" (id:%ls)." , *InRemoteControlPreset->GetPresetName().ToString() , *InRemoteControlPreset->GetPresetId().ToString())
106 Если (URemoteControlComponentsSubsystem* RemoteControlComponentsSubsystem = URemoteControlComponentsSubsystem::Get())
108   Вызывает RemoteControlComponentsSubsystem->UnregisterPreset(InRemoteControlPreset)
111 Вызывает RemoteControlModule.UnregisterEmbeddedPreset(InRemoteControlPreset)
```

<a id="sym-844580"></a>

## FAvaRemoteControlUtils::FindEmbeddedPresetInLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Private/AvaRemoteControlUtils.cpp, строка 114 · function

```
URemoteControlPreset * FAvaRemoteControlUtils::FindEmbeddedPresetInLevel(ULevel * InLevel)
```

AST · строки 114–134

```
116 Если (!InLevel)
118   Возвращает nullptr
121 Объявляет — TArray<TWeakObjectPtr<URemoteControlPreset>> EmbeddedPresets;
122 Вызывает IRemoteControlModule::Get().GetEmbeddedPresets(EmbeddedPresets)
124 Перебор — for (const TWeakObjectPtr<URemoteControlPreset>& EmbeddedPresetWeak : EmbeddedPresets)
126   Объявляет — URemoteControlPreset* EmbeddedPreset = EmbeddedPresetWeak.Get();
127   Если (EmbeddedPreset && EmbeddedPreset->GetTypedOuter<ULevel>() == InLevel)
129     Возвращает EmbeddedPreset
133 Возвращает nullptr
```

<a id="sym-844581"></a>

## FAvaRCControllerId::FAvaRCControllerId

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Public/AvaRCControllerId.h, строка 17 · prototype

```
FAvaRCControllerId::FAvaRCControllerId()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-844582"></a>

## FAvaRCControllerId::FAvaRCControllerId

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Public/AvaRCControllerId.h, строка 19 · prototype

```
FAvaRCControllerId::FAvaRCControllerId(URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0845.md#sym-844552)

<a id="sym-844583"></a>

## FAvaRCControllerId::FindController

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Public/AvaRCControllerId.h, строка 21 · prototype

```
URCVirtualPropertyBase * FAvaRCControllerId::FindController(URemoteControlPreset * InPreset) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844553)

<a id="sym-844584"></a>

## FAvaRCControllerId::ToText

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Public/AvaRCControllerId.h, строка 23 · prototype

```
FText FAvaRCControllerId::ToText() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844554)

<a id="sym-844585"></a>

## UAvaRCLibrary::GetControlledActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Public/AvaRCLibrary.h, строка 17 · prototype

```
TArray<AActor * > UAvaRCLibrary::GetControlledActors(UObject * InWorldContextObject,URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0845.md#sym-844555)

<a id="sym-844586"></a>

## FAvaRemoteControlRebind::RebindUnboundEntities

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Public/AvaRemoteControlRebind.h, строка 17 · prototype

```
void FAvaRemoteControlRebind::RebindUnboundEntities(URemoteControlPreset * InPreset,const ULevel * InLevel=nullptr)
```

[Разбор связанной реализации](symbols-0845.md#sym-844575)

Комментарий исходника

```
@brief Resolved the bindings and exposed entities, transient objects are allowed. 
@param InPreset Preset to rebind. 
@param InLevel Specify the level to constrain the binding resolution to. Will use the parent world if not specified.
```

<a id="sym-844587"></a>

## FAvaRemoteControlRebind::ResolveAllFieldPathInfos

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Public/AvaRemoteControlRebind.h, строка 23 · prototype

```
void FAvaRemoteControlRebind::ResolveAllFieldPathInfos(URemoteControlPreset * InPreset)
```

[Разбор связанной реализации](symbols-0845.md#sym-844576)

Комментарий исходника

```
Ensure all the Remote Control Fields have a properly resolved FieldPathInfo.
This must be called after RebindUnboundEntities.
```

<a id="sym-844588"></a>

## FAvaRemoteControlUtils::RegisterRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Public/AvaRemoteControlUtils.h, строка 20 · prototype

```
bool FAvaRemoteControlUtils::RegisterRemoteControlPreset(URemoteControlPreset * InRemoteControlPreset,bool bInEnsureUniqueId)
```

[Разбор связанной реализации](symbols-0845.md#sym-844578)

Комментарий исходника

```
Register the given RemoteControlPreset in the RemoteControl module.	
Registered RemoteControlPreset are made accessible, by name, to the other systems, like the Web interface.

@param InRemoteControlPreset Preset to register
@param bInEnsureUniqueId The registered preset will be given a unique id if another preset instance has already been registered.
@return whether registration was successful.
```

<a id="sym-844589"></a>

## FAvaRemoteControlUtils::UnregisterRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Public/AvaRemoteControlUtils.h, строка 25 · prototype

```
void FAvaRemoteControlUtils::UnregisterRemoteControlPreset(URemoteControlPreset * InRemoteControlPreset)
```

[Разбор связанной реализации](symbols-0845.md#sym-844579)

Комментарий исходника

```
Unregister the given RemoteControlPreset from the RemoteControl module.
```

<a id="sym-844590"></a>

## FAvaRemoteControlUtils::FindEmbeddedPresetInLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Public/AvaRemoteControlUtils.h, строка 33 · prototype

```
URemoteControlPreset * FAvaRemoteControlUtils::FindEmbeddedPresetInLevel(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0845.md#sym-844580)

Комментарий исходника

```
Iterates the active Embedded Presets and finds the one that is within the given Level
Note: this will not find presets that have not been registered, even if outered to the given Level.
@param InLevel the level containing the preset
@return the registered preset if found, null otherwise
```

<a id="sym-844591"></a>

## IAvaRemoteControlInterface::OnValuesApplied

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Public/IAvaRemoteControlInterface.h, строка 26 · prototype

```
void IAvaRemoteControlInterface::OnValuesApplied()
```

Явное объявление · строки 26–26

```
26 Событие IAvaRemoteControlInterface::OnValuesApplied допускает переопределение в Blueprint. Нативная точка реализации — OnValuesApplied_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0845.md#sym-844592)

<a id="sym-844592"></a>

## IAvaRemoteControlInterface::OnValuesApplied_Implementation

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/Public/IAvaRemoteControlInterface.h, строка 28 · function

```
void IAvaRemoteControlInterface::OnValuesApplied_Implementation()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-844593"></a>

## FAvalancheRemoteControlEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/AvalancheRemoteControlEditorModule.cpp, строка 16 · function

```
void FAvalancheRemoteControlEditorModule::StartupModule()
```

AST · строки 16–38

```
18 Вызывает RegisterCustomizations()
20 Объявляет — FAvaOutlinerItemProxyRegistry& ItemProxyRegistry = IAvaOutlinerModule::Get().GetItemProxyRegistry();
22 Вызывает ItemProxyRegistry.RegisterItemProxyWithDefaultFactory<FAvaOutlinerRCTrackerComponentProxy, 40>()
24 Записывает в OutlinerProxiesExtensionDelegateHandle значение IAvaOutlinerModule::Get().GetOnExtendItemProxiesForItem().AddLambda( [this](IAvaOutliner& InOutliner, const FAvaOutlinerItemPtr& InItem, TArray<TSharedPtr<FAvaOutlinerItemProxy>>& OutItemProxies) { if (InItem->IsA<FAvaOutlinerActor>()) { if (const TSharedPtr<FAvaOutlinerItemProxy> RemoteControlTrackerProxy = InOutliner.GetOrCreateItemProxy<FAvaOutlinerRCTrackerComponentProxy>(InItem)) { OutItemProxies.Add(RemoteControlTrackerProxy); } } })
36 Вызывает IAvaOutlinerModule::Get().GetOnExtendOutlinerItemContextMenu() .AddStatic(&FAvaOutlinerRCComponentsContextMenu::OnExtendOutlinerContextMenu)
```

<a id="sym-844594"></a>

## FAvalancheRemoteControlEditorModule::StartupModule::__anond9f5fbe30102

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/AvalancheRemoteControlEditorModule.cpp, строка 26 · function

```
FAvalancheRemoteControlEditorModule::StartupModule::__anond9f5fbe30102(IAvaOutliner& InOutliner, const FAvaOutlinerItemPtr& InItem, TArray<TSharedPtr<FAvaOutlinerItemProxy>>& OutItemProxies)
```

Лямбда AST · строки 26–34

```
25 Захват лямбды — [this]
27 Если (InItem->IsA<FAvaOutlinerActor>())
29   Если (const TSharedPtr<FAvaOutlinerItemProxy> RemoteControlTrackerProxy = InOutliner.GetOrCreateItemProxy<FAvaOutlinerRCTrackerComponentProxy>(InItem))
31     Вызывает OutItemProxies.Add(RemoteControlTrackerProxy)
```

<a id="sym-844595"></a>

## FAvalancheRemoteControlEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/AvalancheRemoteControlEditorModule.cpp, строка 40 · function

```
void FAvalancheRemoteControlEditorModule::ShutdownModule()
```

AST · строки 40–51

```
42 Вызывает UnregisterCustomizations()
44 Если (IAvaOutlinerModule::IsLoaded())
46   Объявляет — IAvaOutlinerModule& OutlinerModule = IAvaOutlinerModule::Get();
48   Вызывает OutlinerModule.GetOnExtendItemProxiesForItem().Remove(OutlinerProxiesExtensionDelegateHandle)
49   Вызывает OutlinerProxiesExtensionDelegateHandle.Reset()
```

<a id="sym-844596"></a>

## FAvalancheRemoteControlEditorModule::RegisterCustomizations

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/AvalancheRemoteControlEditorModule.cpp, строка 53 · function

```
void FAvalancheRemoteControlEditorModule::RegisterCustomizations()
```

AST · строки 53–59

```
55 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
57 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(CustomPropertyTypeLayouts.Add_GetRef(FAvaRCControllerId::StaticStruct()->GetFName()) , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAvaRCControllerIdCustomization::MakeInstance))
```

<a id="sym-844597"></a>

## FAvalancheRemoteControlEditorModule::UnregisterCustomizations

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/AvalancheRemoteControlEditorModule.cpp, строка 61 · function

```
void FAvalancheRemoteControlEditorModule::UnregisterCustomizations()
```

AST · строки 61–71

```
63 Если (FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
65   Перебор — for (FName PropertyTypeLayout : CustomPropertyTypeLayouts)
67     Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout(PropertyTypeLayout)
69   Вызывает CustomPropertyTypeLayouts.Empty()
```

<a id="sym-844598"></a>

## FAvalancheRemoteControlEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/AvalancheRemoteControlEditorModule.h, строка 10 · prototype

```
void FAvalancheRemoteControlEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0845.md#sym-844593)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-844599"></a>

## FAvalancheRemoteControlEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/AvalancheRemoteControlEditorModule.h, строка 11 · prototype

```
void FAvalancheRemoteControlEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0845.md#sym-844595)

<a id="sym-844600"></a>

## FAvalancheRemoteControlEditorModule::RegisterCustomizations

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/AvalancheRemoteControlEditorModule.h, строка 14 · prototype

```
void FAvalancheRemoteControlEditorModule::RegisterCustomizations()
```

[Разбор связанной реализации](symbols-0845.md#sym-844596)

<a id="sym-844601"></a>

## FAvalancheRemoteControlEditorModule::UnregisterCustomizations

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/AvalancheRemoteControlEditorModule.h, строка 15 · prototype

```
void FAvalancheRemoteControlEditorModule::UnregisterCustomizations()
```

[Разбор связанной реализации](symbols-0845.md#sym-844597)

<a id="sym-844602"></a>

## FAvaRCControllerIdCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/AvaRCControllerIdCustomization.cpp, строка 9 · function

```
TSharedRef<IPropertyTypeCustomization> FAvaRCControllerIdCustomization::MakeInstance()
```

AST · строки 9–12

```
11 Возвращает MakeShared<FAvaRCControllerIdCustomization>()
```

<a id="sym-844603"></a>

## FAvaRCControllerIdCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/AvaRCControllerIdCustomization.cpp, строка 14 · function

```
void FAvaRCControllerIdCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 14–35

```
16 Объявляет — TSharedPtr<IPropertyHandle> NamePropertyHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaRCControllerId, Name));
17 Вызывает check(NamePropertyHandle)
19 Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .FillWidth(1.f) [ SNew(SAvaRCControllerPicker, InPropertyHandle) ] ]
```

<a id="sym-844604"></a>

## FAvaRCControllerIdCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/AvaRCControllerIdCustomization.h, строка 10 · prototype

```
TSharedRef<IPropertyTypeCustomization> FAvaRCControllerIdCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0845.md#sym-844602)

<a id="sym-844605"></a>

## FAvaRCControllerIdCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/AvaRCControllerIdCustomization.h, строка 13 · prototype

```
void FAvaRCControllerIdCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0845.md#sym-844603)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-844606"></a>

## FAvaRCControllerIdCustomization::CustomizeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/AvaRCControllerIdCustomization.h, строка 14 · function

```
void FAvaRCControllerIdCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-844607"></a>

## SAvaRCControllerPicker::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/Widgets/SAvaRCControllerPicker.cpp, строка 16 · function

```
void SAvaRCControllerPicker::Construct(const FArguments & InArgs,const TSharedRef<IPropertyHandle> & InControllerIdHandle)
```

AST · строки 16–61

```
18 Записывает в NameHandle значение InControllerIdHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaRCControllerId, Name))
22 Объявляет — TArray<UObject*> OuterObjects;
23 Вызывает InControllerIdHandle->GetOuterObjects(OuterObjects)
25 Перебор — for (UObject* OuterObject : OuterObjects)
27   Если (ULevel* Level = OuterObject->GetTypedOuter<ULevel>())
29     Записывает в LevelWeak значение Level
30     Выходит из ближайшего цикла или switch — break;
36 Объявляет — TSharedRef<SWidget> Widget = SNew(SEditableTextBox) .Text(this, &SAvaRCControllerPicker::GetControllerName) .OnTextCommitted(this, &SAvaRCControllerPicker::OnControllerNameCommitted) .Font(IDetailLayoutBuilder::GetDetailFont());
42 Если (LevelWeak.IsValid())
44   Вызывает RefreshOptions()
46   Записывает в Widget значение SAssignNew(ComboBox, SComboBox<TSharedPtr<FAvaRCControllerPickerOption>>) .OptionsSource(&Options) .InitiallySelectedItem(SelectedOption) .OnGenerateWidget(this, &SAvaRCControllerPicker::GenerateOptionWidget) .OnComboBoxOpening(this, &SAvaRCControllerPicker::RefreshOptions) .OnSelectionChanged(this, &SAvaRCControllerPicker::OnOptionSelectionChanged) [ Widget ]
57 Операция — ChildSlot [ Widget ]
```

<a id="sym-844608"></a>

## SAvaRCControllerPicker::GetControllerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/Widgets/SAvaRCControllerPicker.cpp, строка 63 · function

```
FText SAvaRCControllerPicker::GetControllerName() const
```

AST · строки 63–79

```
65 Объявляет — FName CurrentControllerName;
66 Объявляет — const FPropertyAccess::Result Result = NameHandle->GetValue(CurrentControllerName);
68 Если (Result == FPropertyAccess::Fail)
70   Возвращает FText::GetEmpty()
73 Если (Result == FPropertyAccess::MultipleValues)
75   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
78 Возвращает FText::FromName(CurrentControllerName)
```

<a id="sym-844609"></a>

## SAvaRCControllerPicker::SetControllerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/Widgets/SAvaRCControllerPicker.cpp, строка 81 · function

```
void SAvaRCControllerPicker::SetControllerName(FName InControllerName)
```

AST · строки 81–99

```
83 Если (!NameHandle.IsValid())
85   Завершает вызов без значения
88 Объявляет — FName CurrentControllerName;
89 Объявляет — bool bSucceeded = NameHandle->GetValue(CurrentControllerName) == FPropertyAccess::Success;
93 Если (bSucceeded && CurrentControllerName == InControllerName)
95   Завершает вызов без значения
98 Вызывает NameHandle->SetValue(InControllerName, EPropertyValueSetFlags::DefaultFlags)
```

<a id="sym-844610"></a>

## SAvaRCControllerPicker::OnControllerNameCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/Widgets/SAvaRCControllerPicker.cpp, строка 101 · function

```
void SAvaRCControllerPicker::OnControllerNameCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 101–104

```
103 Вызывает SetControllerName(*InText.ToString())
```

<a id="sym-844611"></a>

## SAvaRCControllerPicker::RefreshOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/Widgets/SAvaRCControllerPicker.cpp, строка 106 · function

```
void SAvaRCControllerPicker::RefreshOptions()
```

AST · строки 106–175

```
108 Вызывает Options.Reset()
109 Вызывает SelectedOption.Reset()
111 Если (!NameHandle.IsValid())
113   Завершает вызов без значения
116 Объявляет — ULevel* Level = LevelWeak.Get();
117 Если (!Level)
119   Завершает вызов без значения
122 Объявляет — URemoteControlPreset* Preset = FAvaRemoteControlUtils::FindEmbeddedPresetInLevel(Level);
123 Если (!Preset)
125   Завершает вызов без значения
128 Объявляет — FName CurrentControllerName;
129 Вызывает NameHandle->GetValue(CurrentControllerName)
131 Объявляет — TArray<URCVirtualPropertyBase*> Controllers = Preset->GetControllers();
132 Вызывает Options.Reserve(Controllers.Num())
134 Объявляет — TSet<FName> ProcessedNames;
135 Вызывает ProcessedNames.Reserve(Controllers.Num())
137 Вызывает Controllers.RemoveAll([](URCVirtualPropertyBase* InController) { return InController == nullptr; })
142 Вызывает Controllers.StableSort([](const URCVirtualPropertyBase& A, const URCVirtualPropertyBase& B) { return A.DisplayIndex < B.DisplayIndex; })
147 Перебор — for (URCVirtualPropertyBase* Controller : Controllers)
150   Объявляет — bool bAlreadyInSet;
151   Вызывает ProcessedNames.Add(Controller->DisplayName, &bAlreadyInSet)
152   Если (bAlreadyInSet)
154     Переходит к следующей итерации — continue;
157   Объявляет — TSharedRef<FAvaRCControllerPickerOption> Item = MakeShared<FAvaRCControllerPickerOption>();
158   Записывает в Item->ControllerName значение Controller->DisplayName
161   Если (!SelectedOption.IsValid() && Item->ControllerName == CurrentControllerName)
163     Записывает в SelectedOption значение Item
166   Вызывает Options.Emplace(MoveTemp(Item))
170 Если (ComboBox.IsValid())
172   Вызывает ComboBox->RefreshOptions()
173   Вызывает ComboBox->SetSelectedItem(SelectedOption)
```

<a id="sym-844612"></a>

## SAvaRCControllerPicker::RefreshOptions::__anone3d0d9c90102

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/Widgets/SAvaRCControllerPicker.cpp, строка 138 · function

```
SAvaRCControllerPicker::RefreshOptions::__anone3d0d9c90102(URCVirtualPropertyBase* InController)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — []
139 Возвращает InController == nullptr
```

<a id="sym-844613"></a>

## SAvaRCControllerPicker::RefreshOptions::__anone3d0d9c90202

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/Widgets/SAvaRCControllerPicker.cpp, строка 143 · function

```
SAvaRCControllerPicker::RefreshOptions::__anone3d0d9c90202(const URCVirtualPropertyBase& A, const URCVirtualPropertyBase& B)
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — []
144 Возвращает A.DisplayIndex < B.DisplayIndex
```

<a id="sym-844614"></a>

## SAvaRCControllerPicker::OnOptionSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/Widgets/SAvaRCControllerPicker.cpp, строка 177 · function

```
void SAvaRCControllerPicker::OnOptionSelectionChanged(TSharedPtr<FAvaRCControllerPickerOption> InSelectedOption,ESelectInfo::Type InSelectInfo)
```

AST · строки 177–184

```
179 Если (InSelectedOption.IsValid())
181   Записывает в SelectedOption значение InSelectedOption
182   Вызывает SetControllerName(SelectedOption->ControllerName)
```

<a id="sym-844615"></a>

## SAvaRCControllerPicker::GenerateOptionWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/Widgets/SAvaRCControllerPicker.cpp, строка 186 · function

```
TSharedRef<SWidget> SAvaRCControllerPicker::GenerateOptionWidget(TSharedPtr<FAvaRCControllerPickerOption> InOption)
```

AST · строки 186–191

```
188 Возвращает SNew(STextBlock) .Text(FText::FromName(InOption->ControllerName)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-844616"></a>

## SAvaRCControllerPicker::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/Widgets/SAvaRCControllerPicker.h, строка 20 · function

```
SAvaRCControllerPicker::SLATE_BEGIN_ARGS(SAvaRCControllerPicker)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-844617"></a>

## SAvaRCControllerPicker::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/Widgets/SAvaRCControllerPicker.h, строка 21 · prototype

```
SAvaRCControllerPicker::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-844618"></a>

## SAvaRCControllerPicker::GetControllerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/Widgets/SAvaRCControllerPicker.h, строка 26 · prototype

```
FText SAvaRCControllerPicker::GetControllerName() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844608)

<a id="sym-844619"></a>

## SAvaRCControllerPicker::SetControllerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/Widgets/SAvaRCControllerPicker.h, строка 28 · prototype

```
void SAvaRCControllerPicker::SetControllerName(FName InControllerName)
```

[Разбор связанной реализации](symbols-0845.md#sym-844609)

<a id="sym-844620"></a>

## SAvaRCControllerPicker::OnControllerNameCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/Widgets/SAvaRCControllerPicker.h, строка 30 · prototype

```
void SAvaRCControllerPicker::OnControllerNameCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0845.md#sym-844610)

<a id="sym-844621"></a>

## SAvaRCControllerPicker::RefreshOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/Widgets/SAvaRCControllerPicker.h, строка 32 · prototype

```
void SAvaRCControllerPicker::RefreshOptions()
```

[Разбор связанной реализации](symbols-0845.md#sym-844611)

<a id="sym-844622"></a>

## SAvaRCControllerPicker::OnOptionSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/Widgets/SAvaRCControllerPicker.h, строка 34 · prototype

```
void SAvaRCControllerPicker::OnOptionSelectionChanged(TSharedPtr<FAvaRCControllerPickerOption> InSelectedOption,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0845.md#sym-844614)

<a id="sym-844623"></a>

## SAvaRCControllerPicker::GenerateOptionWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Customizations/Widgets/SAvaRCControllerPicker.h, строка 36 · prototype

```
TSharedRef<SWidget> SAvaRCControllerPicker::GenerateOptionWidget(TSharedPtr<FAvaRCControllerPickerOption> InOption)
```

[Разбор связанной реализации](symbols-0845.md#sym-844615)

<a id="sym-844624"></a>

## FAvaOutlinerRCComponentsContextMenu::OnExtendOutlinerContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCComponentsContextMenu.cpp, строка 13 · function

```
void FAvaOutlinerRCComponentsContextMenu::OnExtendOutlinerContextMenu(UToolMenu * InToolMenu)
```

AST · строки 13–27

```
15 Если (!InToolMenu)
17   Завершает вызов без значения
20 Объявляет — TSet<TWeakObjectPtr<AActor>> OutObjects;
21 Вызывает GetActorItems(InToolMenu, OutObjects)
23 Если (!OutObjects.IsEmpty())
25   Вызывает AddRemoteControlComponentsMenuEntries(InToolMenu, OutObjects)
```

<a id="sym-844625"></a>

## FAvaOutlinerRCComponentsContextMenu::GetActorItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCComponentsContextMenu.cpp, строка 29 · function

```
void FAvaOutlinerRCComponentsContextMenu::GetActorItems(const UToolMenu * InToolMenu,TSet<TWeakObjectPtr<AActor>> & OutActors)
```

AST · строки 29–51

```
31 Объявляет — const UAvaOutlinerItemsContext* OutlinerItemsContext = InToolMenu->Context.FindContext<UAvaOutlinerItemsContext>();
33 Если (!IsValid(OutlinerItemsContext))
35   Завершает вызов без значения
38 Перебор — for (FAvaOutlinerItemWeakPtr ItemWeak : OutlinerItemsContext->GetItems())
40   Объявляет — const TSharedPtr<IAvaOutlinerItem> Item = ItemWeak.Pin();
43   Если (const FAvaOutlinerActor* ActorItem = Item->CastTo<FAvaOutlinerActor>())
45     Если (AActor* Actor = ActorItem->GetActor())
47       Вызывает OutActors.Add(Actor)
```

<a id="sym-844626"></a>

## FAvaOutlinerRCComponentsContextMenu::AddRemoteControlComponentsMenuEntries

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCComponentsContextMenu.cpp, строка 53 · function

```
void FAvaOutlinerRCComponentsContextMenu::AddRemoteControlComponentsMenuEntries(UToolMenu * InToolMenu,const TSet<TWeakObjectPtr<AActor>> & OutObjects)
```

AST · строки 53–92

```
55 Объявляет — FToolMenuSection& MenuSection = InToolMenu->AddSection(TEXT("RemoteControlComponentsActions"), LOCTEXT("RemoteControlComponentsActionsMenuHeading", "Remote Control Components"));
57 Вызывает MenuSection.AddMenuEntry( TEXT("RemoteControlComponents_UnexposeAllProperties"), LOCTEXT("UnexposeAllPropertiesMenuEntry", "Unexpose all properties"), LOCTEXT("UnexposeAllPropertiesMenuEntryTooltip", "Unexposes all properties of the selected Actor(s) from Remote Control"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"), FUIAction( FExecuteAction::CreateStatic(&FAvaOutlinerRCComponentsContextMenu::ExecuteUnexposeAllPropertiesAction, OutObjects), FCanExecuteAction::CreateStatic(&FAvaOutlinerRCComponentsContextMenu::CanExecuteUnexposeAllPropertiesAction, OutObjects), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(&FAvaOutlinerRCComponentsContextMenu::DoesSelectionHaveTrackerComponent, OutObjects)) )
69 Вызывает MenuSection.AddMenuEntry( TEXT("RemoteControlComponents_AddTracker"), LOCTEXT("AddTrackerMenuEntry", "Start Remote Control Tracking"), LOCTEXT("AddTrackerMenuEntryTooltip", "Adds a Remote Control Tracker Component to the selected Actor(s)"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"), FUIAction( FExecuteAction::CreateStatic(&FAvaOutlinerRCComponentsContextMenu::ExecuteAddTrackerAction, OutObjects), FCanExecuteAction::CreateStatic(&FAvaOutlinerRCComponentsContextMenu::CanExecuteAddTrackerAction, OutObjects), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(&FAvaOutlinerRCComponentsContextMenu::CanExecuteAddTrackerAction, OutObjects)) )
81 Вызывает MenuSection.AddMenuEntry( TEXT("RemoteControlComponents_RemoveTracker"), LOCTEXT("RemoveTrackerMenuEntry", "Stop Remote Control Tracking"), LOCTEXT("RemoveTrackerMenuEntryTooltip", "Removes Remote Control Tracker Component from the selected Actor(s)"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"), FUIAction( FExecuteAction::CreateStatic(&FAvaOutlinerRCComponentsContextMenu::ExecuteRemoveTrackerAction, OutObjects), FCanExecuteAction::CreateStatic(&FAvaOutlinerRCComponentsContextMenu::DoesSelectionHaveTrackerComponent, OutObjects), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(&FAvaOutlinerRCComponentsContextMenu::DoesSelectionHaveTrackerComponent, OutObjects)) )
```

<a id="sym-844627"></a>

## FAvaOutlinerRCComponentsContextMenu::ExecuteUnexposeAllPropertiesAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCComponentsContextMenu.cpp, строка 94 · function

```
void FAvaOutlinerRCComponentsContextMenu::ExecuteUnexposeAllPropertiesAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

AST · строки 94–103

```
96 Перебор — for (const TWeakObjectPtr<AActor> Actor : InActors)
98   Если (Actor.IsValid())
100     Вызывает FRemoteControlComponentsUtils::UnexposeAllProperties(Actor.Get())
```

<a id="sym-844628"></a>

## FAvaOutlinerRCComponentsContextMenu::CanExecuteUnexposeAllPropertiesAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCComponentsContextMenu.cpp, строка 105 · function

```
bool FAvaOutlinerRCComponentsContextMenu::CanExecuteUnexposeAllPropertiesAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

AST · строки 105–122

```
107 Перебор — for (const TWeakObjectPtr<AActor> Actor : InActors)
109   Если (Actor.IsValid())
111     Если (const URemoteControlTrackerComponent* TrackerComponent = Actor->FindComponentByClass<URemoteControlTrackerComponent>())
113       Если (TrackerComponent->HasTrackedProperties())
115         Возвращает true
121 Возвращает false
```

<a id="sym-844629"></a>

## FAvaOutlinerRCComponentsContextMenu::ExecuteAddTrackerAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCComponentsContextMenu.cpp, строка 124 · function

```
void FAvaOutlinerRCComponentsContextMenu::ExecuteAddTrackerAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

Передаёт управление FRemoteControlComponentsUtils::AddTrackerComponent с аргументами InActors. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает FRemoteControlComponentsUtils::AddTrackerComponent(InActors)
```

<a id="sym-844630"></a>

## FAvaOutlinerRCComponentsContextMenu::CanExecuteAddTrackerAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCComponentsContextMenu.cpp, строка 129 · function

```
bool FAvaOutlinerRCComponentsContextMenu::CanExecuteAddTrackerAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

AST · строки 129–146

```
131 Объявляет — const bool bCanExecute = !InActors.IsEmpty();
133 Перебор — for (const TWeakObjectPtr<AActor> Actor : InActors)
135   Если (Actor.IsValid())
138     Если (Actor->FindComponentByClass<URemoteControlTrackerComponent>())
140       Возвращает false
145 Возвращает bCanExecute
```

<a id="sym-844631"></a>

## FAvaOutlinerRCComponentsContextMenu::ExecuteRemoveTrackerAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCComponentsContextMenu.cpp, строка 148 · function

```
void FAvaOutlinerRCComponentsContextMenu::ExecuteRemoveTrackerAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

Передаёт управление FRemoteControlComponentsUtils::RemoveTrackerComponent с аргументами InActors. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает FRemoteControlComponentsUtils::RemoveTrackerComponent(InActors)
```

<a id="sym-844632"></a>

## FAvaOutlinerRCComponentsContextMenu::DoesSelectionHaveTrackerComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCComponentsContextMenu.cpp, строка 153 · function

```
bool FAvaOutlinerRCComponentsContextMenu::DoesSelectionHaveTrackerComponent(TSet<TWeakObjectPtr<AActor>> InActors)
```

AST · строки 153–168

```
155 Перебор — for (const TWeakObjectPtr<AActor> Actor : InActors)
157   Если (Actor.IsValid())
160     Если (Actor->FindComponentByClass<URemoteControlTrackerComponent>())
162       Возвращает true
167 Возвращает false
```

<a id="sym-844633"></a>

## FAvaOutlinerRCComponentsContextMenu::OnExtendOutlinerContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCComponentsContextMenu.h, строка 16 · prototype

```
void FAvaOutlinerRCComponentsContextMenu::OnExtendOutlinerContextMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0845.md#sym-844624)

Комментарий исходника

```
Extend outliner context menu
```

<a id="sym-844634"></a>

## FAvaOutlinerRCComponentsContextMenu::GetActorItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCComponentsContextMenu.h, строка 19 · prototype

```
void FAvaOutlinerRCComponentsContextMenu::GetActorItems(const UToolMenu * InToolMenu,TSet<TWeakObjectPtr<AActor>> & OutActors)
```

[Разбор связанной реализации](symbols-0845.md#sym-844625)

<a id="sym-844635"></a>

## FAvaOutlinerRCComponentsContextMenu::AddRemoteControlComponentsMenuEntries

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCComponentsContextMenu.h, строка 20 · prototype

```
void FAvaOutlinerRCComponentsContextMenu::AddRemoteControlComponentsMenuEntries(UToolMenu * InToolMenu,const TSet<TWeakObjectPtr<AActor>> & OutObjects)
```

[Разбор связанной реализации](symbols-0845.md#sym-844626)

<a id="sym-844636"></a>

## FAvaOutlinerRCComponentsContextMenu::ExecuteUnexposeAllPropertiesAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCComponentsContextMenu.h, строка 22 · prototype

```
void FAvaOutlinerRCComponentsContextMenu::ExecuteUnexposeAllPropertiesAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0845.md#sym-844627)

<a id="sym-844637"></a>

## FAvaOutlinerRCComponentsContextMenu::CanExecuteUnexposeAllPropertiesAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCComponentsContextMenu.h, строка 23 · prototype

```
bool FAvaOutlinerRCComponentsContextMenu::CanExecuteUnexposeAllPropertiesAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0845.md#sym-844628)

<a id="sym-844638"></a>

## FAvaOutlinerRCComponentsContextMenu::ExecuteAddTrackerAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCComponentsContextMenu.h, строка 25 · prototype

```
void FAvaOutlinerRCComponentsContextMenu::ExecuteAddTrackerAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0845.md#sym-844629)

<a id="sym-844639"></a>

## FAvaOutlinerRCComponentsContextMenu::CanExecuteAddTrackerAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCComponentsContextMenu.h, строка 26 · prototype

```
bool FAvaOutlinerRCComponentsContextMenu::CanExecuteAddTrackerAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0845.md#sym-844630)

<a id="sym-844640"></a>

## FAvaOutlinerRCComponentsContextMenu::ExecuteRemoveTrackerAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCComponentsContextMenu.h, строка 28 · prototype

```
void FAvaOutlinerRCComponentsContextMenu::ExecuteRemoveTrackerAction(TSet<TWeakObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0845.md#sym-844631)

<a id="sym-844641"></a>

## FAvaOutlinerRCComponentsContextMenu::DoesSelectionHaveTrackerComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCComponentsContextMenu.h, строка 29 · prototype

```
bool FAvaOutlinerRCComponentsContextMenu::DoesSelectionHaveTrackerComponent(TSet<TWeakObjectPtr<AActor>> InActors)
```

[Разбор связанной реализации](symbols-0845.md#sym-844632)

<a id="sym-844642"></a>

## UE::AvaRCEditor::Private::OpenRCPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponent.cpp, строка 16 · function

```
void UE::AvaRCEditor::Private::OpenRCPreset(const URemoteControlTrackerComponent & InTrackerComponent)
```

AST · строки 16–28

```
18 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
19 Если (!AssetEditorSubsystem)
21   Завершает вызов без значения
24 Если (URemoteControlPreset* RCPreset = InTrackerComponent.GetCurrentPreset())
26   Вызывает AssetEditorSubsystem->OpenEditorForAsset(RCPreset, EToolkitMode::WorldCentric)
```

<a id="sym-844643"></a>

## FAvaOutlinerRCTrackerComponent::FAvaOutlinerRCTrackerComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponent.cpp, строка 31 · function

```
FAvaOutlinerRCTrackerComponent::FAvaOutlinerRCTrackerComponent(IAvaOutliner & InOutliner,URemoteControlTrackerComponent * InComponent)
```

AST · строки 31–36

```
32 Инициализирует — : FAvaOutlinerObject(InOutliner, InComponent) , TrackerComponentWeak(InComponent)
35 Записывает в TrackerIcon значение FSlateIconFinder::FindIconForClass(URemoteControlTrackerComponent::StaticClass())
```

<a id="sym-844644"></a>

## FAvaOutlinerRCTrackerComponent::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponent.cpp, строка 38 · function

```
FSlateIcon FAvaOutlinerRCTrackerComponent::GetIcon() const
```

AST · строки 38–41

```
40 Возвращает TrackerIcon
```

<a id="sym-844645"></a>

## FAvaOutlinerRCTrackerComponent::ShowVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponent.cpp, строка 43 · function

```
bool FAvaOutlinerRCTrackerComponent::ShowVisibility(EAvaOutlinerVisibilityType InVisibilityType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-844646"></a>

## FAvaOutlinerRCTrackerComponent::GetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponent.cpp, строка 48 · function

```
bool FAvaOutlinerRCTrackerComponent::GetVisibility(EAvaOutlinerVisibilityType InVisibilityType) const
```

Возвращает результат TrackerComponentWeak.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает TrackerComponentWeak.IsValid()
```

<a id="sym-844647"></a>

## FAvaOutlinerRCTrackerComponent::OnVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponent.cpp, строка 53 · function

```
void FAvaOutlinerRCTrackerComponent::OnVisibilityChanged(EAvaOutlinerVisibilityType InVisibilityType,bool bInNewVisibility)
```

Передаёт управление FAvaOutlinerObject::OnVisibilityChanged с аргументами InVisibilityType, bInNewVisibility. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает FAvaOutlinerObject::OnVisibilityChanged(InVisibilityType, bInNewVisibility)
```

<a id="sym-844648"></a>

## FAvaOutlinerRCTrackerComponent::Select

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponent.cpp, строка 58 · function

```
void FAvaOutlinerRCTrackerComponent::Select(FAvaOutlinerScopedSelection & InSelection) const
```

AST · строки 58–69

```
60 Вызывает FAvaOutlinerObject::Select(InSelection)
62 Если (const URemoteControlTrackerComponent* TrackerComponent = TrackerComponentWeak.Get())
64   Если (InSelection.IsSelected(TrackerComponent))
66     Вызывает UE::AvaRCEditor::Private::OpenRCPreset(*TrackerComponent)
```

<a id="sym-844649"></a>

## FAvaOutlinerRCTrackerComponent::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponent.cpp, строка 71 · function

```
void FAvaOutlinerRCTrackerComponent::SetObject_Impl(UObject * InObject)
```

AST · строки 71–75

```
73 Вызывает FAvaOutlinerObject::SetObject_Impl(InObject)
74 Записывает в TrackerComponentWeak значение Cast<URemoteControlTrackerComponent>(InObject)
```

<a id="sym-844650"></a>

## FAvaOutlinerRCTrackerComponent::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponent.h, строка 17 · prototype

```
FAvaOutlinerRCTrackerComponent::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerRCTrackerComponent,FAvaOutlinerObject)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-844651"></a>

## FAvaOutlinerRCTrackerComponent::FAvaOutlinerRCTrackerComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponent.h, строка 19 · prototype

```
FAvaOutlinerRCTrackerComponent::FAvaOutlinerRCTrackerComponent(IAvaOutliner & InOutliner,URemoteControlTrackerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0845.md#sym-844643)

<a id="sym-844652"></a>

## FAvaOutlinerRCTrackerComponent::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponent.h, строка 22 · prototype

```
FSlateIcon FAvaOutlinerRCTrackerComponent::GetIcon() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844644)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-844653"></a>

## FAvaOutlinerRCTrackerComponent::ShowVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponent.h, строка 23 · prototype

```
bool FAvaOutlinerRCTrackerComponent::ShowVisibility(EAvaOutlinerVisibilityType InVisibilityType) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844645)

<a id="sym-844654"></a>

## FAvaOutlinerRCTrackerComponent::GetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponent.h, строка 24 · prototype

```
bool FAvaOutlinerRCTrackerComponent::GetVisibility(EAvaOutlinerVisibilityType InVisibilityType) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844646)

<a id="sym-844655"></a>

## FAvaOutlinerRCTrackerComponent::OnVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponent.h, строка 25 · prototype

```
void FAvaOutlinerRCTrackerComponent::OnVisibilityChanged(EAvaOutlinerVisibilityType InVisibilityType,bool bInNewVisibility)
```

[Разбор связанной реализации](symbols-0845.md#sym-844647)

<a id="sym-844656"></a>

## FAvaOutlinerRCTrackerComponent::Select

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponent.h, строка 26 · prototype

```
void FAvaOutlinerRCTrackerComponent::Select(FAvaOutlinerScopedSelection & InSelection) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844648)

<a id="sym-844657"></a>

## FAvaOutlinerRCTrackerComponent::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponent.h, строка 31 · prototype

```
void FAvaOutlinerRCTrackerComponent::SetObject_Impl(UObject * InObject)
```

[Разбор связанной реализации](symbols-0845.md#sym-844649)

Комментарий исходника

```
~ Begin FAvaOutlinerObjectItem
```

<a id="sym-844658"></a>

## FAvaOutlinerRCTrackerComponentProxy::FAvaOutlinerRCTrackerComponentProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.cpp, строка 14 · function

```
FAvaOutlinerRCTrackerComponentProxy::FAvaOutlinerRCTrackerComponentProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

AST · строки 14–18

```
15 Инициализирует — : Super(InOutliner, InParentItem)
17 Записывает в TrackerIcon значение FSlateIconFinder::FindIconForClass(URemoteControlTrackerComponent::StaticClass())
```

<a id="sym-844659"></a>

## FAvaOutlinerRCTrackerComponentProxy::GetTrackerComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.cpp, строка 20 · function

```
URemoteControlTrackerComponent * FAvaOutlinerRCTrackerComponentProxy::GetTrackerComponent() const
```

AST · строки 20–35

```
22 Объявляет — const FAvaOutlinerItemPtr Parent = GetParent();
24 Если (!Parent.IsValid())
26   Возвращает nullptr
29 Если (const FAvaOutlinerActor* const ActorItem = Parent->CastTo<FAvaOutlinerActor>())
31   Возвращает ActorItem->GetActor()->FindComponentByClass<URemoteControlTrackerComponent>()
34 Возвращает nullptr
```

<a id="sym-844660"></a>

## FAvaOutlinerRCTrackerComponentProxy::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.cpp, строка 37 · function

```
FText FAvaOutlinerRCTrackerComponentProxy::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Remote Control Trackers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает LOCTEXT("DisplayName", "Remote Control Trackers")
```

<a id="sym-844661"></a>

## FAvaOutlinerRCTrackerComponentProxy::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.cpp, строка 42 · function

```
FSlateIcon FAvaOutlinerRCTrackerComponentProxy::GetIcon() const
```

AST · строки 42–45

```
44 Возвращает TrackerIcon
```

<a id="sym-844662"></a>

## FAvaOutlinerRCTrackerComponentProxy::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.cpp, строка 47 · function

```
FText FAvaOutlinerRCTrackerComponentProxy::GetIconTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "Show all Remote Control Trackers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает LOCTEXT("Tooltip", "Show all Remote Control Trackers")
```

<a id="sym-844663"></a>

## FAvaOutlinerRCTrackerComponentProxy::OnItemRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.cpp, строка 52 · function

```
void FAvaOutlinerRCTrackerComponentProxy::OnItemRegistered()
```

AST · строки 52–56

```
54 Вызывает FAvaOutlinerItemProxy::OnItemRegistered()
55 Вызывает BindDelegates()
```

<a id="sym-844664"></a>

## FAvaOutlinerRCTrackerComponentProxy::OnItemUnregistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.cpp, строка 58 · function

```
void FAvaOutlinerRCTrackerComponentProxy::OnItemUnregistered()
```

AST · строки 58–62

```
60 Вызывает FAvaOutlinerItemProxy::OnItemUnregistered()
61 Вызывает UnbindDelegates()
```

<a id="sym-844665"></a>

## FAvaOutlinerRCTrackerComponentProxy::GetProxiedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.cpp, строка 64 · function

```
void FAvaOutlinerRCTrackerComponentProxy::GetProxiedItems(const TSharedRef<IAvaOutlinerItem> & InParent,TArray<FAvaOutlinerItemPtr> & OutChildren,bool bInRecursive)
```

AST · строки 64–79

```
67 Если (URemoteControlTrackerComponent* const TrackerComponent = GetTrackerComponent())
69   Объявляет — const FAvaOutlinerItemPtr TrackerComponentItem = Outliner.FindOrAdd<FAvaOutlinerRCTrackerComponent>(TrackerComponent);
70   Вызывает TrackerComponentItem->SetParent(SharedThis(this))
72   Вызывает OutChildren.Add(TrackerComponentItem)
74   Если (bInRecursive)
76     Вызывает TrackerComponentItem->FindChildren(OutChildren, bInRecursive)
```

<a id="sym-844666"></a>

## FAvaOutlinerRCTrackerComponentProxy::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.cpp, строка 81 · function

```
void FAvaOutlinerRCTrackerComponentProxy::UnbindDelegates()
```

AST · строки 81–88

```
83 Если (URemoteControlComponentsSubsystem* RemoteControlComponentsSubsystem = URemoteControlComponentsSubsystem::Get())
85   Вызывает RemoteControlComponentsSubsystem->OnTrackedActorRegistered().RemoveAll(this)
86   Вызывает RemoteControlComponentsSubsystem->OnTrackedActorUnregistered().RemoveAll(this)
```

<a id="sym-844667"></a>

## FAvaOutlinerRCTrackerComponentProxy::OnTrackedActorsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.cpp, строка 90 · function

```
void FAvaOutlinerRCTrackerComponentProxy::OnTrackedActorsChanged(AActor * InActor)
```

Передаёт управление Outliner.RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Outliner.RequestRefresh()
```

<a id="sym-844668"></a>

## FAvaOutlinerRCTrackerComponentProxy::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.cpp, строка 95 · function

```
void FAvaOutlinerRCTrackerComponentProxy::BindDelegates()
```

AST · строки 95–104

```
97 Вызывает UnbindDelegates()
99 Если (URemoteControlComponentsSubsystem* RemoteControlComponentsSubsystem = URemoteControlComponentsSubsystem::Get())
101   Вызывает RemoteControlComponentsSubsystem->OnTrackedActorRegistered().AddSP(this, &FAvaOutlinerRCTrackerComponentProxy::OnTrackedActorsChanged)
102   Вызывает RemoteControlComponentsSubsystem->OnTrackedActorUnregistered().AddSP(this, &FAvaOutlinerRCTrackerComponentProxy::OnTrackedActorsChanged)
```

<a id="sym-844669"></a>

## FAvaOutlinerRCTrackerComponentProxy::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.h, строка 13 · prototype

```
FAvaOutlinerRCTrackerComponentProxy::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerRCTrackerComponentProxy,FAvaOutlinerItemProxy)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-844670"></a>

## FAvaOutlinerRCTrackerComponentProxy::FAvaOutlinerRCTrackerComponentProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.h, строка 15 · prototype

```
FAvaOutlinerRCTrackerComponentProxy::FAvaOutlinerRCTrackerComponentProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

[Разбор связанной реализации](symbols-0845.md#sym-844658)

<a id="sym-844671"></a>

## FAvaOutlinerRCTrackerComponentProxy::GetTrackerComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.h, строка 17 · prototype

```
URemoteControlTrackerComponent * FAvaOutlinerRCTrackerComponentProxy::GetTrackerComponent() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844659)

<a id="sym-844672"></a>

## FAvaOutlinerRCTrackerComponentProxy::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.h, строка 20 · prototype

```
FSlateIcon FAvaOutlinerRCTrackerComponentProxy::GetIcon() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844661)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-844673"></a>

## FAvaOutlinerRCTrackerComponentProxy::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.h, строка 21 · prototype

```
FText FAvaOutlinerRCTrackerComponentProxy::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844660)

<a id="sym-844674"></a>

## FAvaOutlinerRCTrackerComponentProxy::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.h, строка 22 · prototype

```
FText FAvaOutlinerRCTrackerComponentProxy::GetIconTooltipText() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844662)

<a id="sym-844675"></a>

## FAvaOutlinerRCTrackerComponentProxy::OnItemRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.h, строка 23 · prototype

```
void FAvaOutlinerRCTrackerComponentProxy::OnItemRegistered()
```

[Разбор связанной реализации](symbols-0845.md#sym-844663)

<a id="sym-844676"></a>

## FAvaOutlinerRCTrackerComponentProxy::OnItemUnregistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.h, строка 24 · prototype

```
void FAvaOutlinerRCTrackerComponentProxy::OnItemUnregistered()
```

[Разбор связанной реализации](symbols-0845.md#sym-844664)

<a id="sym-844677"></a>

## FAvaOutlinerRCTrackerComponentProxy::GetProxiedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.h, строка 28 · prototype

```
void FAvaOutlinerRCTrackerComponentProxy::GetProxiedItems(const TSharedRef<IAvaOutlinerItem> & InParent,TArray<FAvaOutlinerItemPtr> & OutChildren,bool bInRecursive)
```

[Разбор связанной реализации](symbols-0845.md#sym-844665)

Комментарий исходника

```
~ Begin FAvaOutlinerItemProxy
```

<a id="sym-844678"></a>

## FAvaOutlinerRCTrackerComponentProxy::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.h, строка 32 · prototype

```
void FAvaOutlinerRCTrackerComponentProxy::BindDelegates()
```

[Разбор связанной реализации](symbols-0845.md#sym-844668)

<a id="sym-844679"></a>

## FAvaOutlinerRCTrackerComponentProxy::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.h, строка 33 · prototype

```
void FAvaOutlinerRCTrackerComponentProxy::UnbindDelegates()
```

[Разбор связанной реализации](symbols-0845.md#sym-844666)

<a id="sym-844680"></a>

## FAvaOutlinerRCTrackerComponentProxy::OnTrackedActorsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/Private/Outliner/AvaOutlinerRCTrackerComponentProxy.h, строка 35 · prototype

```
void FAvaOutlinerRCTrackerComponentProxy::OnTrackedActorsChanged(AActor * InActor)
```

[Разбор связанной реализации](symbols-0845.md#sym-844667)

<a id="sym-844681"></a>

## FAvaSVGEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheSVGEditor/Private/AvaSVGEditorModule.cpp, строка 18 · function

```
void FAvaSVGEditorModule::StartupModule()
```

AST · строки 18–22

```
20 Вызывает USVGEngineSubsystem::OnSVGActorSplit().BindRaw(this, &FAvaSVGEditorModule::OnSVGActorSplit)
21 Вызывает USVGEngineSubsystem::OnSVGShapesUpdated().BindRaw(this, &FAvaSVGEditorModule::OnSVGShapesUpdated)
```

<a id="sym-844682"></a>

## FAvaSVGEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheSVGEditor/Private/AvaSVGEditorModule.cpp, строка 24 · function

```
void FAvaSVGEditorModule::ShutdownModule()
```

AST · строки 24–28

```
26 Вызывает USVGEngineSubsystem::OnSVGActorSplit().Unbind()
27 Вызывает USVGEngineSubsystem::OnSVGShapesUpdated().Unbind()
```

<a id="sym-844683"></a>

## FAvaSVGEditorModule::OnSVGActorSplit

Plugins/VirtualProduction/Avalanche/Source/AvalancheSVGEditor/Private/AvaSVGEditorModule.cpp, строка 30 · function

```
void FAvaSVGEditorModule::OnSVGActorSplit(ASVGShapesParentActor * InSVGShapesParent)
```

AST · строки 30–119

```
32 Если (!InSVGShapesParent)
34   Завершает вызов без значения
37 Объявляет — const UActorModifierCoreSubsystem* ModifierCoreSubsystem = UActorModifierCoreSubsystem::Get();
39 Если (!ModifierCoreSubsystem)
41   Завершает вызов без значения
44 Объявляет — TMap<TObjectPtr<AActor>, TObjectPtr<USVGDynamicMeshComponent>> ShapesMap;
45 Вызывает InSVGShapesParent->GetShapes(ShapesMap)
46 Перебор — for (const TPair<TObjectPtr<AActor>, TObjectPtr<USVGDynamicMeshComponent>>& ShapePair : ShapesMap)
48   Если (USVGDynamicMeshComponent* Shape = ShapePair.Value)
50     Объявляет — const float ExtrudeValue = Shape->GetExtrudeDepth();
51     Объявляет — ESVGExtrudeType ExtrudeType = Shape->ExtrudeType;
52     Вызывает Shape->FlattenShape()
54     Если (AActor* ShapeActor = ShapePair.Key)
56       Объявляет — UActorModifierCoreStack* ModifierStack = ModifierCoreSubsystem->GetActorModifierStack(ShapeActor);
57       Если (!ModifierStack)
59         Записывает в ModifierStack значение ModifierCoreSubsystem->AddActorModifierStack(ShapeActor)
62       Объявляет — FActorModifierCoreStackInsertOp ExtrudeModifierInsertOp;
63       Записывает в ExtrudeModifierInsertOp.NewModifierName значение ModifierCoreSubsystem->GetRegisteredModifierName(UAvaExtrudeModifier::StaticClass())
65       Если (!ModifierCoreSubsystem->GetAllowedModifiers(ShapeActor).Contains(ExtrudeModifierInsertOp.NewModifierName))
67         Переходит к следующей итерации — continue;
70       Объявляет — UActorModifierCoreBase* Modifier = ModifierCoreSubsystem->InsertModifier(ModifierStack, ExtrudeModifierInsertOp);
72       Если (UAvaExtrudeModifier* ExtrudeModifier = Cast<UAvaExtrudeModifier>(Modifier))
74         Объявляет — EAvaExtrudeMode ExtrudeMode = EAvaExtrudeMode::Symmetrical;
76         Выбор ветви — switch (ExtrudeType)
78           Ветка ESVGExtrudeType::FrontFaceOnly
79             Записывает в ExtrudeMode значение EAvaExtrudeMode::Front
80             Выходит из ближайшего цикла или switch — break;
82           Ветка ESVGExtrudeType::None
83           Ветка ESVGExtrudeType::FrontBackMirror
84             Записывает в ExtrudeMode значение EAvaExtrudeMode::Symmetrical
85             Выходит из ближайшего цикла или switch — break;
87           Ветка default
87             Операция — ;
90         Вызывает ExtrudeModifier->SetDepth(ExtrudeValue)
91         Вызывает ExtrudeModifier->SetExtrudeMode(ExtrudeMode)
93         Если (Shape->GetShapeType() == TEXT("Stroke"))
95           Вызывает ExtrudeModifier->SetCloseBack(false)
99       Если (Shape->Bevel > 0.0f)
101         Объявляет — FActorModifierCoreStackInsertOp BevelModifierInsertOp;
102         Записывает в BevelModifierInsertOp.NewModifierName значение ModifierCoreSubsystem->GetRegisteredModifierName(UAvaBevelModifier::StaticClass())
104         Если (!ModifierCoreSubsystem->GetAllowedModifiers(ShapeActor).Contains(BevelModifierInsertOp.NewModifierName))
106           Переходит к следующей итерации — continue;
109         Записывает в Modifier значение ModifierCoreSubsystem->InsertModifier(ModifierStack, BevelModifierInsertOp)
111         Если (UAvaBevelModifier* BevelModifier = Cast<UAvaBevelModifier>(Modifier))
113           Вызывает BevelModifier->SetInset(Shape->Bevel)
```

<a id="sym-844684"></a>

## FAvaSVGEditorModule::OnSVGShapesUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheSVGEditor/Private/AvaSVGEditorModule.cpp, строка 121 · function

```
void FAvaSVGEditorModule::OnSVGShapesUpdated(AActor * InActor) const
```

AST · строки 121–138

```
123 Объявляет — const UActorModifierCoreSubsystem* ModifierCoreSubsystem = UActorModifierCoreSubsystem::Get();
125 Если (!ModifierCoreSubsystem)
127   Завершает вызов без значения
130 Объявляет — UActorModifierCoreStack* ModifierStack = ModifierCoreSubsystem->GetActorModifierStack(InActor);
132 Если (!ModifierStack)
134   Завершает вызов без значения
137 Вызывает ModifierStack->MarkModifierDirty()
```

<a id="sym-844685"></a>

## FAvaSVGEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheSVGEditor/Private/AvaSVGEditorModule.h, строка 18 · prototype

```
void FAvaSVGEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0845.md#sym-844681)

<a id="sym-844686"></a>

## FAvaSVGEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheSVGEditor/Private/AvaSVGEditorModule.h, строка 19 · prototype

```
void FAvaSVGEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0845.md#sym-844682)

<a id="sym-844687"></a>

## FAvaSVGEditorModule::OnSVGActorSplit

Plugins/VirtualProduction/Avalanche/Source/AvalancheSVGEditor/Private/AvaSVGEditorModule.h, строка 22 · prototype

```
void FAvaSVGEditorModule::OnSVGActorSplit(ASVGShapesParentActor * InSVGShapesParent)
```

[Разбор связанной реализации](symbols-0845.md#sym-844683)

<a id="sym-844688"></a>

## FAvaSVGEditorModule::OnSVGShapesUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheSVGEditor/Private/AvaSVGEditorModule.h, строка 23 · prototype

```
void FAvaSVGEditorModule::OnSVGShapesUpdated(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844684)

<a id="sym-844689"></a>

## UAvaSVGActorTool::UAvaSVGActorTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheSVGEditor/Private/Tool/AvaSVGActorTool.cpp, строка 11 · function

```
UAvaSVGActorTool::UAvaSVGActorTool()
```

AST · строки 11–14

```
13 Записывает в ActorClass значение ASVGActor::StaticClass()
```

<a id="sym-844690"></a>

## UAvaSVGActorTool::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheSVGEditor/Private/Tool/AvaSVGActorTool.cpp, строка 16 · function

```
void UAvaSVGActorTool::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 16–29

```
18 Вызывает Super::OnRegisterTool(InAITModule)
21 Вызывает FSVGImporterModule::Get()
23 Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = CreateDefaultToolParameters();
24 Записывает в ToolParameters.UICommand значение FSVGImporterEditorCommands::GetExternal().SpawnSVGActor
25 Записывает в ToolParameters.Priority значение 6000
26 Вызывает ToolParameters.ActorFactory.Set<TObjectPtr<UActorFactory>>(CreateActorFactory<USVGActorFactory>())
28 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryNameActor, MoveTemp(ToolParameters))
```

<a id="sym-844691"></a>

## UAvaSVGActorTool::UAvaSVGActorTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheSVGEditor/Private/Tool/AvaSVGActorTool.h, строка 14 · prototype

```
UAvaSVGActorTool::UAvaSVGActorTool()
```

[Разбор связанной реализации](symbols-0845.md#sym-844689)

<a id="sym-844692"></a>

## UAvaSVGActorTool::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheSVGEditor/Private/Tool/AvaSVGActorTool.h, строка 17 · prototype

```
void UAvaSVGActorTool::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0845.md#sym-844690)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-844693"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(AvaSceneRigSubsystemLog)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-844694"></a>

## UAvaSceneRigSubsystem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 23 · function

```
void UAvaSceneRigSubsystem::Initialize(FSubsystemCollectionBase & InOutCollection)
```

AST · строки 23–33

```
25 Вызывает Super::Initialize(InOutCollection)
27 Ветка препроцессора — #if WITH_EDITOR
28   Если (!HasAnyFlags(EObjectFlags::RF_ClassDefaultObject))
30     Записывает в WorldTagGetterDelegate значение UObject::FAssetRegistryTag::OnGetExtraObjectTagsWithContext.AddUObject(this, &UAvaSceneRigSubsystem::OnGetWorldTags)
```

<a id="sym-844695"></a>

## UAvaSceneRigSubsystem::Deinitialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 35 · function

```
void UAvaSceneRigSubsystem::Deinitialize()
```

AST · строки 35–43

```
37 Вызывает Super::Deinitialize()
39 Ветка препроцессора — #if WITH_EDITOR
40   Вызывает UObject::FAssetRegistryTag::OnGetExtraObjectTagsWithContext.Remove(WorldTagGetterDelegate)
41   Вызывает WorldTagGetterDelegate.Reset()
```

<a id="sym-844696"></a>

## UAvaSceneRigSubsystem::OnGetWorldTags

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 46 · function

```
void UAvaSceneRigSubsystem::OnGetWorldTags(FAssetRegistryTagsContext InContext) const
```

AST · строки 46–67

```
49 Объявляет — const UWorld* const OuterWorld = GetTypedOuter<UWorld>();
50 Если (!IsValid(OuterWorld))
52   Завершает вызов без значения
56 Объявляет — const UWorld* const SceneRigWorld = Cast<UWorld>(InContext.GetObject());
57 Если (!IsValid(SceneRigWorld) || SceneRigWorld == OuterWorld)
59   Завершает вызов без значения
65 Объявляет — using namespace UE::AvaSceneRig::AssetTags;
66 Вызывает InContext.AddTag(UObject::FAssetRegistryTag(SceneRig, Values::Enabled, UObject::FAssetRegistryTag::TT_Alphabetical))
```

<a id="sym-844697"></a>

## UAvaSceneRigSubsystem::ForWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 70 · function

```
UAvaSceneRigSubsystem * UAvaSceneRigSubsystem::ForWorld(const UWorld * const InWorld)
```

AST · строки 70–77

```
72 Если (IsValid(InWorld))
74   Возвращает InWorld->GetSubsystem<UAvaSceneRigSubsystem>()
76 Возвращает nullptr
```

<a id="sym-844698"></a>

## UAvaSceneRigSubsystem::ShouldCreateSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 79 · function

```
bool UAvaSceneRigSubsystem::ShouldCreateSubsystem(UObject * const InOuter) const
```

AST · строки 79–91

```
81 Если (!IsValid(InOuter))
83   Возвращает false
86 Объявляет — const FAssetData AssetData(InOuter);
89 Объявляет — const FAssetDataTagMapSharedView::FFindTagResult SceneTagResult = AssetData.TagsAndValues.FindTag(TEXT("MotionDesignScene"));
90 Возвращает SceneTagResult.IsSet() && SceneTagResult.GetValue().Equals(TEXT("Enabled"))
```

<a id="sym-844699"></a>

## UAvaSceneRigSubsystem::IsSceneRigAssetData

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 93 · function

```
bool UAvaSceneRigSubsystem::IsSceneRigAssetData(const FAssetData & InAssetData)
```

AST · строки 93–106

```
95 Если (!InAssetData.IsValid())
97   Возвращает false
100 Объявляет — using namespace UE::AvaSceneRig::AssetTags;
102 Объявляет — FString TagValue;
103 Вызывает InAssetData.GetTagValue(SceneRig, TagValue)
105 Возвращает TagValue.Equals(Values::Enabled)
```

<a id="sym-844700"></a>

## UAvaSceneRigSubsystem::IsSceneRigAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 108 · function

```
bool UAvaSceneRigSubsystem::IsSceneRigAsset(UObject * const InObject)
```

AST · строки 108–111

```
110 Возвращает IsSceneRigAssetData(FAssetData(InObject))
```

<a id="sym-844701"></a>

## UAvaSceneRigSubsystem::GetSceneRigAssetSuffix

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 113 · function

```
FString UAvaSceneRigSubsystem::GetSceneRigAssetSuffix()
```

AST · строки 113–117

```
115 Объявляет — static const TCHAR* Suffix = TEXT("_SceneRig");
116 Возвращает Suffix
```

<a id="sym-844702"></a>

## UAvaSceneRigSubsystem::RegisterSupportedActorClasses

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 119 · function

```
void UAvaSceneRigSubsystem::RegisterSupportedActorClasses(const TSet<TSubclassOf<AActor>> & InClasses)
```

AST · строки 119–125

```
121 Перебор — for (const TSubclassOf<AActor>& Class : InClasses)
123   Вызывает SupportedActorClasses.Add(Class)
```

<a id="sym-844703"></a>

## UAvaSceneRigSubsystem::UnregisterSupportedActorClasses

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 127 · function

```
void UAvaSceneRigSubsystem::UnregisterSupportedActorClasses(const TSet<TSubclassOf<AActor>> & InClasses)
```

AST · строки 127–137

```
129 Перебор — for (const TSubclassOf<AActor>& Class : InClasses)
131   Объявляет — const FSetElementId SetId = SupportedActorClasses.FindId(Class);
132   Если (SetId.IsValidId())
134     Вызывает SupportedActorClasses.Remove(SetId)
```

<a id="sym-844704"></a>

## UAvaSceneRigSubsystem::GetSupportedActorClasses

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 139 · function

```
const TSet<TSubclassOf<AActor>> & UAvaSceneRigSubsystem::GetSupportedActorClasses()
```

Границы Ctags · строки 139–142

```
141 Возвращает SupportedActorClasses
```

<a id="sym-844705"></a>

## UAvaSceneRigSubsystem::IsSupportedActorClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 144 · function

```
bool UAvaSceneRigSubsystem::IsSupportedActorClass(TSubclassOf<AActor> InClass)
```

AST · строки 144–156

```
147 Цикл с условием — while (*InClass)
149   Если (SupportedActorClasses.Contains(InClass))
151     Возвращает true
153   Записывает в InClass значение InClass->GetSuperClass()
155 Возвращает false
```

<a id="sym-844706"></a>

## UAvaSceneRigSubsystem::AreActorsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 158 · function

```
bool UAvaSceneRigSubsystem::AreActorsSupported(const TArray<AActor * > & InActors)
```

AST · строки 158–172

```
160 Объявляет — bool bAllItemClassesSupported = !InActors.IsEmpty();
162 Перебор — for (const AActor* const Actor : InActors)
164   Если (!UAvaSceneRigSubsystem::IsSupportedActorClass(Actor->GetClass()))
166     Записывает в bAllItemClassesSupported значение false
167     Выходит из ближайшего цикла или switch — break;
171 Возвращает bAllItemClassesSupported
```

<a id="sym-844707"></a>

## UAvaSceneRigSubsystem::SceneRigFromActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 174 · function

```
ULevelStreaming * UAvaSceneRigSubsystem::SceneRigFromActor(AActor * const InActor)
```

AST · строки 174–189

```
176 Объявляет — const UWorld* const World = InActor->GetLevel()->GetWorld();
177 Если (!IsValid(World))
179   Возвращает nullptr
182 Объявляет — const UAvaSceneRigSubsystem* const SceneRigSubsystem = ForWorld(World);
183 Если (!IsValid(SceneRigSubsystem))
185   Возвращает nullptr
188 Возвращает SceneRigSubsystem->FindFirstActiveSceneRig()
```

<a id="sym-844708"></a>

## UAvaSceneRigSubsystem::AreAllActorsInLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 191 · function

```
bool UAvaSceneRigSubsystem::AreAllActorsInLevel(ULevel * const InLevel,const TArray<AActor * > & InActors)
```

AST · строки 191–207

```
193 Если (!IsValid(InLevel))
195   Возвращает false
198 Перебор — for (const AActor* const Actor : InActors)
200   Если (!InLevel->Actors.Contains(Actor))
202     Возвращает false
206 Возвращает true
```

<a id="sym-844709"></a>

## UAvaSceneRigSubsystem::AreSomeActorsInLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 209 · function

```
bool UAvaSceneRigSubsystem::AreSomeActorsInLevel(ULevel * const InLevel,const TArray<AActor * > & InActors)
```

AST · строки 209–225

```
211 Если (!IsValid(InLevel))
213   Возвращает false
216 Перебор — for (const AActor* const Actor : InActors)
218   Если (InLevel->Actors.Contains(Actor))
220     Возвращает true
224 Возвращает false
```

<a id="sym-844710"></a>

## UAvaSceneRigSubsystem::FindAllSceneRigs

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 227 · function

```
TArray<ULevelStreaming * > UAvaSceneRigSubsystem::FindAllSceneRigs() const
```

AST · строки 227–245

```
229 Объявляет — TArray<ULevelStreaming*> OutStreamingLevels;
231 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
233 Перебор — for (ULevelStreaming* const LevelStreaming : GetWorldRef().GetStreamingLevels())
235   Если (const TSoftObjectPtr<UWorld>& WorldAsset = LevelStreaming->GetWorldAsset())
237     Если (IsSceneRigAsset(WorldAsset.Get()))
239       Вызывает OutStreamingLevels.Add(LevelStreaming)
244 Возвращает OutStreamingLevels
```

<a id="sym-844711"></a>

## UAvaSceneRigSubsystem::FindFirstActiveSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 247 · function

```
ULevelStreaming * UAvaSceneRigSubsystem::FindFirstActiveSceneRig() const
```

AST · строки 247–256

```
249 Объявляет — const TArray<ULevelStreaming*> SceneRigs = FindAllSceneRigs();
250 Если (SceneRigs.IsEmpty())
252   Возвращает nullptr
255 Возвращает SceneRigs[0]
```

<a id="sym-844712"></a>

## UAvaSceneRigSubsystem::FindFirstActiveSceneRigAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 258 · function

```
UWorld * UAvaSceneRigSubsystem::FindFirstActiveSceneRigAsset() const
```

AST · строки 258–267

```
260 Объявляет — ULevelStreaming* const ActiveSceneRig = UAvaSceneRigSubsystem::FindFirstActiveSceneRig();
261 Если (!IsValid(ActiveSceneRig))
263   Возвращает nullptr
266 Возвращает ActiveSceneRig->GetWorldAsset().Get()
```

<a id="sym-844713"></a>

## UAvaSceneRigSubsystem::IsActiveSceneRigActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 269 · function

```
bool UAvaSceneRigSubsystem::IsActiveSceneRigActor(AActor * const InActor) const
```

AST · строки 269–281

```
271 Объявляет — ULevelStreaming* const SceneRig = FindFirstActiveSceneRig();
272 Если (IsValid(SceneRig))
274   Объявляет — const UWorld* const WorldAsset = SceneRig->GetWorldAsset().Get();
275   Если (IsValid(WorldAsset) && IsValid(WorldAsset->PersistentLevel))
277     Возвращает WorldAsset->PersistentLevel->Actors.Contains(InActor)
280 Возвращает false
```

<a id="sym-844714"></a>

## UAvaSceneRigSubsystem::ForEachActiveSceneRigActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Private/AvaSceneRigSubsystem.cpp, строка 283 · function

```
void UAvaSceneRigSubsystem::ForEachActiveSceneRigActor(TFunction<void (AActor * const InActor)> InFunction) const
```

AST · строки 283–300

```
285 Объявляет — ULevelStreaming* const ActiveSceneRig = FindFirstActiveSceneRig();
286 Если (IsValid(ActiveSceneRig))
288   Объявляет — UWorld* const SceneRigAsset = ActiveSceneRig->GetWorldAsset().Get();
289   Если (IsValid(SceneRigAsset) && IsValid(SceneRigAsset->PersistentLevel))
291     Перебор — for (AActor* const Actor : SceneRigAsset->PersistentLevel->Actors)
293       Если (IsValid(Actor))
295         Вызывает InFunction(Actor)
```

<a id="sym-844715"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(AvaSceneRigSubsystemLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-844716"></a>

## UAvaSceneRigSubsystem::ForWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 32 · prototype

```
UAvaSceneRigSubsystem * UAvaSceneRigSubsystem::ForWorld(const UWorld * const InWorld)
```

[Разбор связанной реализации](symbols-0845.md#sym-844697)

Комментарий исходника

```
Returns the Scene Rig Subsystem for a world.
```

<a id="sym-844717"></a>

## UAvaSceneRigSubsystem::IsSceneRigAssetData

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 35 · prototype

```
bool UAvaSceneRigSubsystem::IsSceneRigAssetData(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0845.md#sym-844699)

Комментарий исходника

```
Returns true if the asset data is for a Scene Rig level.
```

<a id="sym-844718"></a>

## UAvaSceneRigSubsystem::IsSceneRigAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 38 · prototype

```
bool UAvaSceneRigSubsystem::IsSceneRigAsset(UObject * const InObject)
```

[Разбор связанной реализации](symbols-0845.md#sym-844700)

Комментарий исходника

```
Returns true if the asset object is Scene Rig level.
```

<a id="sym-844719"></a>

## UAvaSceneRigSubsystem::GetSceneRigAssetSuffix

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 41 · prototype

```
FString UAvaSceneRigSubsystem::GetSceneRigAssetSuffix()
```

[Разбор связанной реализации](symbols-0845.md#sym-844701)

Комментарий исходника

```
Returns the Scene Rig level suffix string. Recommended to append to level asset name to differentiate them from other levels.
```

<a id="sym-844720"></a>

## UAvaSceneRigSubsystem::RegisterSupportedActorClasses

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 44 · prototype

```
void UAvaSceneRigSubsystem::RegisterSupportedActorClasses(const TSet<TSubclassOf<AActor>> & InClasses)
```

[Разбор связанной реализации](symbols-0845.md#sym-844702)

Комментарий исходника

```
Registers actor classes that are allowed to be added to a Scene Rig.
```

<a id="sym-844721"></a>

## UAvaSceneRigSubsystem::UnregisterSupportedActorClasses

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 47 · prototype

```
void UAvaSceneRigSubsystem::UnregisterSupportedActorClasses(const TSet<TSubclassOf<AActor>> & InClasses)
```

[Разбор связанной реализации](symbols-0845.md#sym-844703)

Комментарий исходника

```
Unregisters actor classes that are allowed to be added to a Scene Rig.
```

<a id="sym-844722"></a>

## UAvaSceneRigSubsystem::GetSupportedActorClasses

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 50 · prototype

```
const TSet<TSubclassOf<AActor>> & UAvaSceneRigSubsystem::GetSupportedActorClasses()
```

[Разбор связанной реализации](symbols-0845.md#sym-844704)

Комментарий исходника

```
Returns the list of supported object classes that are allowed to be added to a scene rig level.
```

<a id="sym-844723"></a>

## UAvaSceneRigSubsystem::IsSupportedActorClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 53 · prototype

```
bool UAvaSceneRigSubsystem::IsSupportedActorClass(TSubclassOf<AActor> InClass)
```

[Разбор связанной реализации](symbols-0845.md#sym-844705)

Комментарий исходника

```
Returns true if the class is a supported Scene Rig class.
```

<a id="sym-844724"></a>

## UAvaSceneRigSubsystem::AreActorsSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 56 · prototype

```
bool UAvaSceneRigSubsystem::AreActorsSupported(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-0845.md#sym-844706)

Комментарий исходника

```
Returns true if the list of actors are supported Scene Rig classes.
```

<a id="sym-844725"></a>

## UAvaSceneRigSubsystem::SceneRigFromActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 59 · prototype

```
ULevelStreaming * UAvaSceneRigSubsystem::SceneRigFromActor(AActor * const InActor)
```

[Разбор связанной реализации](symbols-0845.md#sym-844707)

Комментарий исходника

```
Returns the active Scene Rig that an actor belongs to.
```

<a id="sym-844726"></a>

## UAvaSceneRigSubsystem::AreAllActorsInLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 62 · prototype

```
bool UAvaSceneRigSubsystem::AreAllActorsInLevel(ULevel * const InLevel,const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-0845.md#sym-844708)

Комментарий исходника

```
Returns true if all actors exist in the level.
```

<a id="sym-844727"></a>

## UAvaSceneRigSubsystem::AreSomeActorsInLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 65 · prototype

```
bool UAvaSceneRigSubsystem::AreSomeActorsInLevel(ULevel * const InLevel,const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-0845.md#sym-844709)

Комментарий исходника

```
Returns true if at least one actor exists in the level.
```

<a id="sym-844728"></a>

## UAvaSceneRigSubsystem::FindAllSceneRigs

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 68 · prototype

```
TArray<ULevelStreaming * > UAvaSceneRigSubsystem::FindAllSceneRigs() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844710)

Комментарий исходника

```
Find all scene rig streaming levels in the current persistent level.
```

<a id="sym-844729"></a>

## UAvaSceneRigSubsystem::FindFirstActiveSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 71 · prototype

```
ULevelStreaming * UAvaSceneRigSubsystem::FindFirstActiveSceneRig() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844711)

Комментарий исходника

```
Returns the first active Scene Rig object in the persistent level. NOTE: There should only be one Scene Rig in a world at any time.
```

<a id="sym-844730"></a>

## UAvaSceneRigSubsystem::FindFirstActiveSceneRigAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 74 · prototype

```
UWorld * UAvaSceneRigSubsystem::FindFirstActiveSceneRigAsset() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844712)

Комментарий исходника

```
Returns all Scene Rig asset level paths that exist in the persistent level. NOTE: There should only be one Scene Rig in a world at any time.
```

<a id="sym-844731"></a>

## UAvaSceneRigSubsystem::IsActiveSceneRigActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 77 · prototype

```
bool UAvaSceneRigSubsystem::IsActiveSceneRigActor(AActor * const InActor) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844713)

Комментарий исходника

```
Removes a list of actors from the active Scene Rig.
```

<a id="sym-844732"></a>

## UAvaSceneRigSubsystem::ForEachActiveSceneRigActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 79 · prototype

```
void UAvaSceneRigSubsystem::ForEachActiveSceneRigActor(TFunction<void (AActor * const InActor)> InFunction) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844714)

<a id="sym-844733"></a>

## UAvaSceneRigSubsystem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 82 · prototype

```
void UAvaSceneRigSubsystem::Initialize(FSubsystemCollectionBase & InOutCollection)
```

[Разбор связанной реализации](symbols-0845.md#sym-844694)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-844734"></a>

## UAvaSceneRigSubsystem::Deinitialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 83 · prototype

```
void UAvaSceneRigSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0845.md#sym-844695)

<a id="sym-844735"></a>

## UAvaSceneRigSubsystem::OnGetWorldTags

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 88 · prototype

```
void UAvaSceneRigSubsystem::OnGetWorldTags(FAssetRegistryTagsContext InContext) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844696)

<a id="sym-844736"></a>

## UAvaSceneRigSubsystem::ShouldCreateSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/Public/AvaSceneRigSubsystem.h, строка 92 · prototype

```
bool UAvaSceneRigSubsystem::ShouldCreateSubsystem(UObject * const InOuter) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844698)

Комментарий исходника

```
~ Begin WorldSubsystem
```

<a id="sym-844737"></a>

## FAvaSceneRigEditorCommands::GetExternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorCommands.cpp, строка 7 · function

```
const FAvaSceneRigEditorCommands & FAvaSceneRigEditorCommands::GetExternal()
```

Границы Ctags · строки 7–15

```
9 Если (!IsRegistered())
11   Вызывает Register()
14 Возвращает Get()
```

<a id="sym-844738"></a>

## FAvaSceneRigEditorCommands::GetInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorCommands.cpp, строка 17 · function

```
const FAvaSceneRigEditorCommands & FAvaSceneRigEditorCommands::GetInternal()
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17–20

```
19 Возвращает Get()
```

<a id="sym-844739"></a>

## FAvaSceneRigEditorCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorCommands.cpp, строка 22 · function

```
void FAvaSceneRigEditorCommands::RegisterCommands()
```

AST · строки 22–41

```
24 Вызывает UI_COMMAND(PromptToSaveSceneRigFromOutlinerItems , "Save as new Scene Rig..." , "Save the selected actors as a new scene rig level asset and sets it as the active scene rig." , EUserInterfaceActionType::Button , FInputChord())
30 Вызывает UI_COMMAND(AddOutlinerItemsToSceneRig , "Move to active Scene Rig" , "Move the selected actors to the active scene rig." , EUserInterfaceActionType::Button , FInputChord())
36 Вызывает UI_COMMAND(RemoveOutlinerItemsToSceneRig , "Remove from active Scene Rig" , "Remove the selected actors from the active scene rig." , EUserInterfaceActionType::Button , FInputChord())
```

<a id="sym-844740"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.cpp, строка 45 · prototype

```
DEFINE_LOG_CATEGORY(AvaSceneRigEditorLog)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-844741"></a>

## FAvaSceneRigEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.cpp, строка 49 · function

```
void FAvaSceneRigEditorModule::StartupModule()
```

AST · строки 49–60

```
51 Вызывает FAvaSceneRigEditorCommands::Register()
53 Если (IAvaOutlinerModule::IsLoaded())
55   Объявляет — FAvaOutlinerItemProxyRegistry& ItemProxyRegistry = IAvaOutlinerModule::Get().GetItemProxyRegistry();
56   Вызывает ItemProxyRegistry.RegisterItemProxyWithDefaultFactory<FAvaOutlinerSceneRigProxy, 0>()
58   Вызывает RegisterOutlinerItems()
```

<a id="sym-844742"></a>

## FAvaSceneRigEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.cpp, строка 62 · function

```
void FAvaSceneRigEditorModule::ShutdownModule()
```

AST · строки 62–73

```
64 Вызывает FAvaSceneRigEditorCommands::Unregister()
66 Если (IAvaOutlinerModule::IsLoaded())
68   Объявляет — FAvaOutlinerItemProxyRegistry& ItemProxyRegistry = IAvaOutlinerModule::Get().GetItemProxyRegistry();
69   Вызывает ItemProxyRegistry.UnregisterItemProxyFactory<FAvaOutlinerSceneRigProxy>()
71   Вызывает UnregisterOutlinerItems()
```

<a id="sym-844743"></a>

## FAvaSceneRigEditorModule::RegisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.cpp, строка 75 · function

```
void FAvaSceneRigEditorModule::RegisterOutlinerItems()
```

AST · строки 75–93

```
77 Если (!IAvaOutlinerModule::IsLoaded())
79   Завершает вызов без значения
82 Записывает в OutlinerProxiesExtensionDelegateHandle значение IAvaOutlinerModule::Get().GetOnExtendItemProxiesForItem().AddLambda( [this](IAvaOutliner& InOutliner, const FAvaOutlinerItemPtr& InItem, TArray<TSharedPtr<FAvaOutlinerItemProxy>>& OutItemProxies) { if (InItem->IsA<FAvaOutlinerActor>()) { if (const TSharedPtr<FAvaOutlinerItemProxy> SceneRigProxy = InOutliner.GetOrCreateItemProxy<FAvaOutlinerSceneRigProxy>(InItem)) { OutItemProxies.Add(SceneRigProxy); } } })
```

<a id="sym-844744"></a>

## FAvaSceneRigEditorModule::RegisterOutlinerItems::__anonc9f7e23e0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.cpp, строка 84 · function

```
FAvaSceneRigEditorModule::RegisterOutlinerItems::__anonc9f7e23e0102(IAvaOutliner& InOutliner, const FAvaOutlinerItemPtr& InItem, TArray<TSharedPtr<FAvaOutlinerItemProxy>>& OutItemProxies)
```

Лямбда AST · строки 84–92

```
83 Захват лямбды — [this]
85 Если (InItem->IsA<FAvaOutlinerActor>())
87   Если (const TSharedPtr<FAvaOutlinerItemProxy> SceneRigProxy = InOutliner.GetOrCreateItemProxy<FAvaOutlinerSceneRigProxy>(InItem))
89     Вызывает OutItemProxies.Add(SceneRigProxy)
```

<a id="sym-844745"></a>

## FAvaSceneRigEditorModule::UnregisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.cpp, строка 95 · function

```
void FAvaSceneRigEditorModule::UnregisterOutlinerItems()
```

AST · строки 95–109

```
97 Если (!IAvaOutlinerModule::IsLoaded())
99   Завершает вызов без значения
102 Объявляет — IAvaOutlinerModule& OutlinerModule = IAvaOutlinerModule::Get();
104 Объявляет — FAvaOutlinerItemProxyRegistry& ItemProxyRegistry = OutlinerModule.GetItemProxyRegistry();
105 Вызывает ItemProxyRegistry.UnregisterItemProxyFactory<FAvaOutlinerSceneRigProxy>()
107 Вызывает OutlinerModule.GetOnExtendItemProxiesForItem().Remove(OutlinerProxiesExtensionDelegateHandle)
108 Вызывает OutlinerProxiesExtensionDelegateHandle.Reset()
```

<a id="sym-844746"></a>

## FAvaSceneRigEditorModule::CustomizeSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.cpp, строка 111 · function

```
void FAvaSceneRigEditorModule::CustomizeSceneRig(const TSharedRef<IPropertyHandle> & InSceneRigHandle,IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 111–131

```
113 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
114 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
116 Если (ObjectsBeingCustomized.IsEmpty() || !ObjectsBeingCustomized[0].IsValid())
118   Завершает вызов без значения
121 Вызывает InSceneRigHandle->MarkHiddenByCustomization()
123 Объявляет — IDetailCategoryBuilder& SceneRigCategory = DetailBuilder.EditCategory(TEXT("Scene Rig"));
125 Операция — SceneRigCategory.AddCustomRow(LOCTEXT("SceneRig", "Scene Rig")) .WholeRowContent() .HAlign(HAlign_Fill) [ SNew(SSceneRigPicker, ObjectsBeingCustomized[0]) ]
```

<a id="sym-844747"></a>

## FAvaSceneRigEditorModule::SetActiveSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.cpp, строка 133 · function

```
ULevelStreaming * FAvaSceneRigEditorModule::SetActiveSceneRig(UWorld * const InWorld,const FSoftObjectPath & InSceneRigAssetPath) const
```

AST · строки 133–184

```
135 Если (!IsValid(InWorld) || !InSceneRigAssetPath.IsValid())
137   Возвращает nullptr
140 Если (!UAvaSceneRigSubsystem::IsSceneRigAssetData(InSceneRigAssetPath.TryLoad()))
142   Возвращает nullptr
145 Объявляет — const FString LevelPackageName = InSceneRigAssetPath.GetLongPackageName();
147 Объявляет — ULevelStreaming* OutStreamingLevel = FLevelUtils::FindStreamingLevel(InWorld, *LevelPackageName);
148 Если (IsValid(OutStreamingLevel))
150   Если (!IsValid(OutStreamingLevel->GetLoadedLevel()))
152     Вызывает InWorld->LoadSecondaryLevels()
153     Вызывает ensure(OutStreamingLevel->GetLoadedLevel())
156   Возвращает OutStreamingLevel
159 Вызывает InWorld->Modify()
161 Вызывает RemoveAllSceneRigs(InWorld)
163 Записывает в OutStreamingLevel значение EditorLevelUtils::AddLevelToWorld(InWorld, *LevelPackageName, ULevelStreamingDynamic::StaticClass())
165 Если (!IsValid(OutStreamingLevel))
167   Возвращает nullptr
171 Вызывает InWorld->SetCurrentLevel(InWorld->PersistentLevel)
173 Записывает в OutStreamingLevel->LevelColor значение FLinearColor::Yellow
175 Объявляет — UAvaSceneSettings* const SceneSettings = GetSceneSettings(InWorld);
176 Если (IsValid(SceneSettings))
178   Вызывает SceneSettings->SetSceneRig(InSceneRigAssetPath)
181 Вызывает OnSceneRigChangedDelegate.Broadcast(InWorld, OutStreamingLevel)
183 Возвращает OutStreamingLevel
```

<a id="sym-844748"></a>

## FAvaSceneRigEditorModule::GetActiveSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.cpp, строка 186 · function

```
FSoftObjectPath FAvaSceneRigEditorModule::GetActiveSceneRig(UWorld * const InWorld) const
```

AST · строки 186–195

```
188 Объявляет — const UAvaSceneSettings* const SceneSettings = GetSceneSettings(InWorld);
189 Если (!IsValid(SceneSettings))
191   Возвращает FSoftObjectPath()
194 Возвращает SceneSettings->GetSceneRig()
```

<a id="sym-844749"></a>

## FAvaSceneRigEditorModule::IsActiveSceneRigActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.cpp, строка 197 · function

```
bool FAvaSceneRigEditorModule::IsActiveSceneRigActor(UWorld * const InWorld,AActor * const InActor) const
```

AST · строки 197–208

```
199 Объявляет — const FSoftObjectPath SceneRigPath = GetActiveSceneRig(InWorld);
201 Объявляет — UWorld* const SceneRigAsset = Cast<UWorld>(SceneRigPath.TryLoad());
202 Если (!IsValid(SceneRigAsset) || !IsValid(SceneRigAsset->PersistentLevel))
204   Возвращает false
207 Возвращает SceneRigAsset->PersistentLevel->Actors.Contains(InActor)
```

<a id="sym-844750"></a>

## FAvaSceneRigEditorModule::RemoveAllSceneRigs

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.cpp, строка 210 · function

```
bool FAvaSceneRigEditorModule::RemoveAllSceneRigs(UWorld * const InWorld) const
```

AST · строки 210–243

```
212 Объявляет — UAvaSceneRigSubsystem* const SceneRigSubsystem = InWorld->GetSubsystem<UAvaSceneRigSubsystem>();
213 Если (!IsValid(SceneRigSubsystem))
215   Возвращает false
218 Перебор — for (const ULevelStreaming* const LevelStreaming : SceneRigSubsystem->FindAllSceneRigs())
220   Объявляет — const TSoftObjectPtr<UWorld>& WorldAsset = LevelStreaming->GetWorldAsset();
221   Если (!WorldAsset.IsValid())
223     Переходит к следующей итерации — continue;
226   Если (UAvaSceneRigSubsystem::IsSceneRigAsset(WorldAsset.Get()))
228     Вызывает WorldAsset->Modify()
230     Вызывает EditorLevelUtils::RemoveLevelFromWorld(LevelStreaming->GetLoadedLevel())
234 Объявляет — UAvaSceneSettings* const SceneSettings = GetSceneSettings(InWorld);
235 Если (IsValid(SceneSettings))
237   Вызывает SceneSettings->SetSceneRig(FSoftObjectPath())
240 Вызывает OnSceneRigChangedDelegate.Broadcast(InWorld, nullptr)
242 Возвращает true
```

<a id="sym-844751"></a>

## FAvaSceneRigEditorModule::AddActiveSceneRigActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.cpp, строка 245 · function

```
void FAvaSceneRigEditorModule::AddActiveSceneRigActors(UWorld * const InWorld,const TArray<AActor * > & InActors) const
```

AST · строки 245–276

```
247 Если (!IsValid(InWorld) || InActors.IsEmpty())
249   Завершает вызов без значения
252 Если (!UAvaSceneRigSubsystem::AreActorsSupported(InActors))
254   Завершает вызов без значения
257 Объявляет — const UAvaSceneRigSubsystem* const SceneRigSubsystem = UAvaSceneRigSubsystem::ForWorld(InWorld);
258 Если (!IsValid(SceneRigSubsystem))
260   Завершает вызов без значения
263 Объявляет — ULevelStreaming* const SceneRig = SceneRigSubsystem->FindFirstActiveSceneRig();
264 Если (!IsValid(SceneRig))
266   Завершает вызов без значения
269 Объявляет — TArray<AActor*> MovedActors;
270 Объявляет — const int32 NumActorsMoved = EditorLevelUtils::MoveActorsToLevel(InActors, SceneRig->GetLoadedLevel());
272 Если (NumActorsMoved > 0)
274   Вызывает OnSceneRigActorsAddedDelegate.Broadcast(InWorld, MovedActors)
```

<a id="sym-844752"></a>

## FAvaSceneRigEditorModule::RemoveActiveSceneRigActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.cpp, строка 278 · function

```
void FAvaSceneRigEditorModule::RemoveActiveSceneRigActors(UWorld * const InWorld,const TArray<AActor * > & InActors) const
```

AST · строки 278–304

```
280 Если (!IsValid(InWorld) || !IsValid(InWorld->PersistentLevel) || InActors.IsEmpty())
282   Завершает вызов без значения
285 Объявляет — const UAvaSceneRigSubsystem* const SceneRigSubsystem = UAvaSceneRigSubsystem::ForWorld(InWorld);
286 Если (!IsValid(SceneRigSubsystem))
288   Завершает вызов без значения
291 Объявляет — ULevelStreaming* const SceneRig = SceneRigSubsystem->FindFirstActiveSceneRig();
292 Если (!IsValid(SceneRig))
294   Завершает вызов без значения
297 Объявляет — TArray<AActor*> MovedActors;
298 Объявляет — const int32 NumActorsMoved = EditorLevelUtils::MoveActorsToLevel(InActors, InWorld->PersistentLevel, true, true, false, &MovedActors);
300 Если (NumActorsMoved > 0)
302   Вызывает OnSceneRigActorsRemovedDelegate.Broadcast(InWorld, MovedActors)
```

<a id="sym-844753"></a>

## FAvaSceneRigEditorModule::GetSceneSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.cpp, строка 306 · function

```
UAvaSceneSettings * FAvaSceneRigEditorModule::GetSceneSettings(UWorld * const InWorld) const
```

AST · строки 306–326

```
308 Если (!IsValid(InWorld))
310   Возвращает nullptr
313 Объявляет — const UAvaSceneSubsystem* const SceneSubsystem = InWorld->GetSubsystem<UAvaSceneSubsystem>();
314 Если (!IsValid(SceneSubsystem))
316   Возвращает nullptr
319 Объявляет — const IAvaSceneInterface* const AvaScene = SceneSubsystem->GetSceneInterface();
320 Если (!AvaScene)
322   Возвращает nullptr
325 Возвращает AvaScene->GetSceneSettings()
```

<a id="sym-844754"></a>

## FAvaSceneRigEditorModule::CreateSceneRigAssetWithDialog

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.cpp, строка 328 · function

```
FSoftObjectPath FAvaSceneRigEditorModule::CreateSceneRigAssetWithDialog() const
```

AST · строки 328–406

```
330 Если (!GEditor)
332   Возвращает nullptr
335 Объявляет — UWorldFactory* const WorldFactory = NewObject<UWorldFactory>();
336 Если (!IsValid(WorldFactory))
338   Возвращает nullptr
341 Объявляет — FGCObjectScopeGuard DontGCFactory(WorldFactory);
343 Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
344 Объявляет — IAssetTools& AssetTools = AssetToolsModule.Get();
347 Объявляет — FString AssetPath;
349 Объявляет — const FString DefaultFilesystemDirectory = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::NEW_ASSET);
350 Если (DefaultFilesystemDirectory.IsEmpty() || !FPackageName::TryConvertFilenameToLongPackageName(DefaultFilesystemDirectory, AssetPath))
353   Записывает в AssetPath значение TEXT("/Game")
356 Объявляет — const FString NewAssetPath = AssetPath / TEXT("New") + UAvaSceneRigSubsystem::GetSceneRigAssetSuffix();
358 Объявляет — FString PackageName;
359 Объявляет — FString AssetName;
360 Вызывает AssetTools.CreateUniqueAssetName(NewAssetPath, TEXT(""), PackageName, AssetName)
362 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
365 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
366 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogTitle", "Save Scene Rig Asset As")
367 Записывает в SaveAssetDialogConfig.DefaultAssetName значение AssetName
368 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
369 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(WorldFactory->GetSupportedClass()->GetClassPathName())
371 Объявляет — const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
372 Если (SaveObjectPath.IsEmpty())
374   Возвращает FSoftObjectPath()
378 Объявляет — const FString SavePackageName = FPackageName::ObjectPathToPackageName(SaveObjectPath);
379 Объявляет — const FString SavePackagePath = FPaths::GetPath(SavePackageName);
380 Объявляет — const FString Suffix = UAvaSceneRigSubsystem::GetSceneRigAssetSuffix();
382 Объявляет — FString SaveAssetName = FPaths::GetBaseFilename(SavePackageName);
383 Если (!SaveAssetName.EndsWith(Suffix, ESearchCase::IgnoreCase))
385   Вызывает SaveAssetName.Append(Suffix)
388 Объявляет — UWorld* const NewSceneRigAsset = StaticCast<UWorld*>( AssetTools.CreateAsset(SaveAssetName, SavePackagePath, UWorld::StaticClass(), WorldFactory));
391 Если (!IsValid(NewSceneRigAsset) || !IsValid(NewSceneRigAsset->PersistentLevel))
393   Вызывает UE_LOGF(AvaSceneRigEditorLog, Warning, "Failed to create new Scene Rig asset!")
394   Возвращает FSoftObjectPath()
398 Объявляет — TArray<UPackage*> PackagesToSave;
399 Вызывает PackagesToSave.Add(NewSceneRigAsset->GetPackage())
400 Вызывает UEditorLoadingAndSavingUtils::SavePackages(PackagesToSave, true)
403 Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::NEW_ASSET, SavePackagePath)
405 Возвращает NewSceneRigAsset->GetPathName()
```

<a id="sym-844755"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(AvaSceneRigEditorLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-844756"></a>

## FAvaSceneRigEditorModule::CustomizeSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.h, строка 25 · prototype

```
void FAvaSceneRigEditorModule::CustomizeSceneRig(const TSharedRef<IPropertyHandle> & InSceneRigHandle,IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0845.md#sym-844746)

Комментарий исходника

```
~ Begin IAvaSceneRigEditorModule
```

<a id="sym-844757"></a>

## FAvaSceneRigEditorModule::SetActiveSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.h, строка 26 · prototype

```
ULevelStreaming * FAvaSceneRigEditorModule::SetActiveSceneRig(UWorld * const InWorld,const FSoftObjectPath & InSceneRigAssetPath) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844747)

<a id="sym-844758"></a>

## FAvaSceneRigEditorModule::GetActiveSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.h, строка 27 · prototype

```
FSoftObjectPath FAvaSceneRigEditorModule::GetActiveSceneRig(UWorld * const InWorld) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844748)

<a id="sym-844759"></a>

## FAvaSceneRigEditorModule::IsActiveSceneRigActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.h, строка 28 · prototype

```
bool FAvaSceneRigEditorModule::IsActiveSceneRigActor(UWorld * const InWorld,AActor * const InActor) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844749)

<a id="sym-844760"></a>

## FAvaSceneRigEditorModule::RemoveAllSceneRigs

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.h, строка 29 · prototype

```
bool FAvaSceneRigEditorModule::RemoveAllSceneRigs(UWorld * const InWorld) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844750)

<a id="sym-844761"></a>

## FAvaSceneRigEditorModule::AddActiveSceneRigActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.h, строка 30 · prototype

```
void FAvaSceneRigEditorModule::AddActiveSceneRigActors(UWorld * const InWorld,const TArray<AActor * > & InActors) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844751)

<a id="sym-844762"></a>

## FAvaSceneRigEditorModule::RemoveActiveSceneRigActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.h, строка 31 · prototype

```
void FAvaSceneRigEditorModule::RemoveActiveSceneRigActors(UWorld * const InWorld,const TArray<AActor * > & InActors) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844752)

<a id="sym-844763"></a>

## FAvaSceneRigEditorModule::CreateSceneRigAssetWithDialog

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.h, строка 32 · prototype

```
FSoftObjectPath FAvaSceneRigEditorModule::CreateSceneRigAssetWithDialog() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844754)

<a id="sym-844764"></a>

## FAvaSceneRigEditorModule::OnSceneRigChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.h, строка 33 · function

```
FOnSceneRigChanged & FAvaSceneRigEditorModule::OnSceneRigChanged()
```

Границы Ctags · строки 33–33

```
33 Возвращает OnSceneRigChangedDelegate
```

<a id="sym-844765"></a>

## FAvaSceneRigEditorModule::OnSceneRigActorsAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.h, строка 34 · function

```
FOnSceneRigActorsAdded & FAvaSceneRigEditorModule::OnSceneRigActorsAdded()
```

Границы Ctags · строки 34–34

```
34 Возвращает OnSceneRigActorsAddedDelegate
```

<a id="sym-844766"></a>

## FAvaSceneRigEditorModule::OnSceneRigActorsRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.h, строка 35 · function

```
FOnSceneRigActorsRemoved & FAvaSceneRigEditorModule::OnSceneRigActorsRemoved()
```

Границы Ctags · строки 35–35

```
35 Возвращает OnSceneRigActorsRemovedDelegate
```

<a id="sym-844767"></a>

## FAvaSceneRigEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.h, строка 39 · prototype

```
void FAvaSceneRigEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0845.md#sym-844741)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-844768"></a>

## FAvaSceneRigEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.h, строка 40 · prototype

```
void FAvaSceneRigEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0845.md#sym-844742)

<a id="sym-844769"></a>

## FAvaSceneRigEditorModule::RegisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.h, строка 44 · prototype

```
void FAvaSceneRigEditorModule::RegisterOutlinerItems()
```

[Разбор связанной реализации](symbols-0845.md#sym-844743)

<a id="sym-844770"></a>

## FAvaSceneRigEditorModule::UnregisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.h, строка 45 · prototype

```
void FAvaSceneRigEditorModule::UnregisterOutlinerItems()
```

[Разбор связанной реализации](symbols-0845.md#sym-844745)

<a id="sym-844771"></a>

## FAvaSceneRigEditorModule::GetSceneSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/AvaSceneRigEditorModule.h, строка 47 · prototype

```
UAvaSceneSettings * FAvaSceneRigEditorModule::GetSceneSettings(UWorld * const InWorld) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844753)

<a id="sym-844772"></a>

## FAvaOutlinerSceneRig::FAvaOutlinerSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRig.cpp, строка 18 · function

```
FAvaOutlinerSceneRig::FAvaOutlinerSceneRig(IAvaOutliner & InOutliner,ULevelStreaming * const InSceneRig,const FAvaOutlinerItemPtr & InReferencingItem)
```

AST · строки 18–23

```
19 Инициализирует — : Super(InOutliner, InSceneRig, InReferencingItem, TEXT("SceneRig")) , StreamingLevelWeak(InSceneRig)
22 Записывает в Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("LandscapeEditor.NoiseTool"))
```

<a id="sym-844773"></a>

## FAvaOutlinerSceneRig::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRig.cpp, строка 25 · function

```
FText FAvaOutlinerSceneRig::GetDisplayName() const
```

AST · строки 25–37

```
27 Если (StreamingLevelWeak.IsValid())
29   Объявляет — const UWorld* const WorldAsset = StreamingLevelWeak->GetWorldAsset().Get();
30   Если (IsValid(WorldAsset))
32     Возвращает FText::Format(LOCTEXT("Tooltip", "This actor is a member of the Scene Rig: {0}") , FText::FromString(WorldAsset->GetName()))
36 Возвращает FText()
```

<a id="sym-844774"></a>

## FAvaOutlinerSceneRig::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRig.cpp, строка 39 · function

```
FSlateIcon FAvaOutlinerSceneRig::GetIcon() const
```

AST · строки 39–42

```
41 Возвращает Icon
```

<a id="sym-844775"></a>

## FAvaOutlinerSceneRig::Select

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRig.cpp, строка 44 · function

```
void FAvaOutlinerSceneRig::Select(FAvaOutlinerScopedSelection & InSelection) const
```

AST · строки 44–70

```
46 Если (!StreamingLevelWeak.IsValid())
48   Завершает вызов без значения
51 Объявляет — const UWorld* const WorldAsset = StreamingLevelWeak->GetWorldAsset().Get();
52 Если (!IsValid(WorldAsset))
54   Завершает вызов без значения
57 Если (ReferencingItemWeak.IsValid())
59   Вызывает ReferencingItemWeak.Pin()->Select(InSelection)
62 Если (const TSharedPtr<IToolkitHost> ToolkitHost = InSelection.GetEditorModeTools().GetToolkitHost())
64   Если (const TSharedPtr<FTabManager> TabManager = ToolkitHost->GetTabManager())
66     Объявляет — static const FName TabName = TEXT("AvalancheSceneSettingsTabSpawner");
67     Вызывает TabManager->TryInvokeTab(TabName)
```

<a id="sym-844776"></a>

## FAvaOutlinerSceneRig::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRig.cpp, строка 72 · function

```
void FAvaOutlinerSceneRig::SetObject_Impl(UObject * InObject)
```

AST · строки 72–76

```
74 Вызывает FAvaOutlinerObject::SetObject_Impl(InObject)
75 Записывает в StreamingLevelWeak значение Cast<ULevelStreaming>(InObject)
```

<a id="sym-844777"></a>

## FAvaOutlinerSceneRig::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRig.h, строка 24 · prototype

```
FAvaOutlinerSceneRig::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerSceneRig,FAvaOutlinerObjectReference)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-844778"></a>

## FAvaOutlinerSceneRig::FAvaOutlinerSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRig.h, строка 26 · prototype

```
FAvaOutlinerSceneRig::FAvaOutlinerSceneRig(IAvaOutliner & InOutliner,ULevelStreaming * const InSceneRig,const FAvaOutlinerItemPtr & InReferencingItem)
```

[Разбор связанной реализации](symbols-0845.md#sym-844772)

<a id="sym-844779"></a>

## FAvaOutlinerSceneRig::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRig.h, строка 29 · prototype

```
FText FAvaOutlinerSceneRig::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844773)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-844780"></a>

## FAvaOutlinerSceneRig::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRig.h, строка 30 · prototype

```
FSlateIcon FAvaOutlinerSceneRig::GetIcon() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844774)

<a id="sym-844781"></a>

## FAvaOutlinerSceneRig::Select

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRig.h, строка 31 · prototype

```
void FAvaOutlinerSceneRig::Select(FAvaOutlinerScopedSelection & InSelection) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844775)

<a id="sym-844782"></a>

## FAvaOutlinerSceneRig::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRig.h, строка 36 · prototype

```
void FAvaOutlinerSceneRig::SetObject_Impl(UObject * InObject)
```

[Разбор связанной реализации](symbols-0845.md#sym-844776)

Комментарий исходника

```
~ Begin FAvaOutlinerObjectItem
```

<a id="sym-844783"></a>

## FAvaOutlinerSceneRigProxy::FAvaOutlinerSceneRigProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.cpp, строка 20 · function

```
FAvaOutlinerSceneRigProxy::FAvaOutlinerSceneRigProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

AST · строки 20–29

```
21 Инициализирует — : Super(InOutliner, InParentItem)
23 Записывает в Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("LandscapeEditor.NoiseTool"))
25 Если (UAvaSceneRigSubsystem* const SceneRigSubsystem = UAvaSceneRigSubsystem::ForWorld(Outliner.GetWorld()))
27   Записывает в StreamingLevelWeak значение SceneRigSubsystem->FindFirstActiveSceneRig()
```

<a id="sym-844784"></a>

## FAvaOutlinerSceneRigProxy::~FAvaOutlinerSceneRigProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.cpp, строка 31 · function

```
FAvaOutlinerSceneRigProxy::~FAvaOutlinerSceneRigProxy()
```

Передаёт управление UnbindDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает UnbindDelegates()
```

<a id="sym-844785"></a>

## FAvaOutlinerSceneRigProxy::OnItemRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.cpp, строка 36 · function

```
void FAvaOutlinerSceneRigProxy::OnItemRegistered()
```

AST · строки 36–41

```
38 Вызывает Super::OnItemRegistered()
40 Вызывает BindDelegates()
```

<a id="sym-844786"></a>

## FAvaOutlinerSceneRigProxy::OnItemUnregistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.cpp, строка 43 · function

```
void FAvaOutlinerSceneRigProxy::OnItemUnregistered()
```

AST · строки 43–48

```
45 Вызывает Super::OnItemUnregistered()
47 Вызывает UnbindDelegates()
```

<a id="sym-844787"></a>

## FAvaOutlinerSceneRigProxy::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.cpp, строка 50 · function

```
FText FAvaOutlinerSceneRigProxy::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Scene Rig". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает LOCTEXT("DisplayName", "Scene Rig")
```

<a id="sym-844788"></a>

## FAvaOutlinerSceneRigProxy::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.cpp, строка 55 · function

```
FSlateIcon FAvaOutlinerSceneRigProxy::GetIcon() const
```

AST · строки 55–58

```
57 Возвращает Icon
```

<a id="sym-844789"></a>

## FAvaOutlinerSceneRigProxy::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.cpp, строка 60 · function

```
FText FAvaOutlinerSceneRigProxy::GetIconTooltipText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FText()
```

<a id="sym-844790"></a>

## FAvaOutlinerSceneRigProxy::GetProxiedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.cpp, строка 65 · function

```
void FAvaOutlinerSceneRigProxy::GetProxiedItems(const TSharedRef<IAvaOutlinerItem> & InParent,TArray<FAvaOutlinerItemPtr> & OutChildren,bool bInRecursive)
```

AST · строки 65–92

```
67 Если (const FAvaOutlinerActor* const ActorItem = InParent->CastTo<FAvaOutlinerActor>())
69   Если (AActor* const Actor = ActorItem->GetActor())
71     Если (ULevelStreaming* const ActiveSceneRig = StreamingLevelWeak.Get())
73       Объявляет — const UWorld* const World = ActiveSceneRig->GetWorldAsset().Get();
74       Если (World && World->PersistentLevel)
76         Если (World->PersistentLevel->Actors.Contains(Actor))
78           Объявляет — FAvaOutlinerItemPtr SceneRigItem = Outliner.FindOrAdd<FAvaOutlinerSceneRig>(ActiveSceneRig, InParent);
79           Вызывает SceneRigItem->SetParent(SharedThis(this))
81           Вызывает OutChildren.Add(SceneRigItem)
83           Если (bInRecursive)
85             Вызывает SceneRigItem->FindChildren(OutChildren, bInRecursive)
```

<a id="sym-844791"></a>

## FAvaOutlinerSceneRigProxy::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.cpp, строка 94 · function

```
void FAvaOutlinerSceneRigProxy::BindDelegates()
```

AST · строки 94–103

```
96 Вызывает UnbindDelegates()
98 Объявляет — IAvaSceneRigEditorModule& SceneRigEditorModule = IAvaSceneRigEditorModule::Get();
100 Записывает в OnSceneRigChangedHandle значение SceneRigEditorModule.OnSceneRigChanged().AddSP(this, &FAvaOutlinerSceneRigProxy::OnSceneRigChanged)
101 Записывает в OnSceneRigActorAddedHandle значение SceneRigEditorModule.OnSceneRigActorsAdded().AddSP(this, &FAvaOutlinerSceneRigProxy::OnSceneRigActorAdded)
102 Записывает в OnSceneRigActorRemovedHandle значение SceneRigEditorModule.OnSceneRigActorsRemoved().AddSP(this, &FAvaOutlinerSceneRigProxy::OnSceneRigActorRemoved)
```

<a id="sym-844792"></a>

## FAvaOutlinerSceneRigProxy::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.cpp, строка 105 · function

```
void FAvaOutlinerSceneRigProxy::UnbindDelegates()
```

AST · строки 105–117

```
107 Объявляет — IAvaSceneRigEditorModule& SceneRigEditorModule = IAvaSceneRigEditorModule::Get();
109 Вызывает SceneRigEditorModule.OnSceneRigChanged().Remove(OnSceneRigChangedHandle)
110 Вызывает OnSceneRigChangedHandle.Reset()
112 Вызывает SceneRigEditorModule.OnSceneRigActorsAdded().Remove(OnSceneRigActorAddedHandle)
113 Вызывает OnSceneRigActorAddedHandle.Reset()
115 Вызывает SceneRigEditorModule.OnSceneRigActorsRemoved().Remove(OnSceneRigActorRemovedHandle)
116 Вызывает OnSceneRigActorRemovedHandle.Reset()
```

<a id="sym-844793"></a>

## FAvaOutlinerSceneRigProxy::OnSceneRigChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.cpp, строка 119 · function

```
void FAvaOutlinerSceneRigProxy::OnSceneRigChanged(UWorld * const InWorld,ULevelStreaming * const InSceneRig)
```

AST · строки 119–125

```
121 Записывает в StreamingLevelWeak значение InSceneRig
123 Вызывает Outliner.RequestRefresh()
124 Вызывает RefreshChildren()
```

<a id="sym-844794"></a>

## FAvaOutlinerSceneRigProxy::OnSceneRigActorAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.cpp, строка 127 · function

```
void FAvaOutlinerSceneRigProxy::OnSceneRigActorAdded(UWorld * const InWorld,const TArray<AActor * > & InActors)
```

AST · строки 127–131

```
129 Вызывает Outliner.RequestRefresh()
130 Вызывает RefreshChildren()
```

<a id="sym-844795"></a>

## FAvaOutlinerSceneRigProxy::OnSceneRigActorRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.cpp, строка 133 · function

```
void FAvaOutlinerSceneRigProxy::OnSceneRigActorRemoved(UWorld * const InWorld,const TArray<AActor * > & InActors)
```

AST · строки 133–137

```
135 Вызывает Outliner.RequestRefresh()
136 Вызывает RefreshChildren()
```

<a id="sym-844796"></a>

## FAvaOutlinerSceneRigProxy::GetSceneRigAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.cpp, строка 139 · function

```
ULevelStreaming * FAvaOutlinerSceneRigProxy::GetSceneRigAsset() const
```

AST · строки 139–166

```
141 Объявляет — const FAvaOutlinerItemPtr Parent = GetParent();
142 Если (!Parent.IsValid())
144   Возвращает nullptr
147 Объявляет — const FAvaOutlinerActor* const ActorItem = Parent->CastTo<FAvaOutlinerActor>();
148 Если (!ActorItem)
150   Возвращает nullptr
153 Объявляет — UAvaSceneRigSubsystem* const SceneRigSubsystem = UAvaSceneRigSubsystem::ForWorld(Outliner.GetWorld());
154 Если (!SceneRigSubsystem)
156   Возвращает nullptr
159 Объявляет — ULevelStreaming* const StreamingLevel = SceneRigSubsystem->SceneRigFromActor(ActorItem->GetActor());
160 Если (!StreamingLevel)
162   Возвращает nullptr
165 Возвращает SceneRigSubsystem->FindFirstActiveSceneRig()
```

<a id="sym-844797"></a>

## FAvaOutlinerSceneRigProxy::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.h, строка 16 · prototype

```
FAvaOutlinerSceneRigProxy::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerSceneRigProxy,FAvaOutlinerItemProxy)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-844798"></a>

## FAvaOutlinerSceneRigProxy::FAvaOutlinerSceneRigProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.h, строка 18 · prototype

```
FAvaOutlinerSceneRigProxy::FAvaOutlinerSceneRigProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

[Разбор связанной реализации](symbols-0845.md#sym-844783)

<a id="sym-844799"></a>

## FAvaOutlinerSceneRigProxy::OnItemRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.h, строка 23 · prototype

```
void FAvaOutlinerSceneRigProxy::OnItemRegistered()
```

[Разбор связанной реализации](symbols-0845.md#sym-844785)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-844800"></a>

## FAvaOutlinerSceneRigProxy::OnItemUnregistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.h, строка 24 · prototype

```
void FAvaOutlinerSceneRigProxy::OnItemUnregistered()
```

[Разбор связанной реализации](symbols-0845.md#sym-844786)

<a id="sym-844801"></a>

## FAvaOutlinerSceneRigProxy::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.h, строка 25 · prototype

```
FText FAvaOutlinerSceneRigProxy::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844787)

<a id="sym-844802"></a>

## FAvaOutlinerSceneRigProxy::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.h, строка 26 · prototype

```
FSlateIcon FAvaOutlinerSceneRigProxy::GetIcon() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844788)

<a id="sym-844803"></a>

## FAvaOutlinerSceneRigProxy::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.h, строка 27 · prototype

```
FText FAvaOutlinerSceneRigProxy::GetIconTooltipText() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844789)

<a id="sym-844804"></a>

## FAvaOutlinerSceneRigProxy::GetProxiedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.h, строка 31 · prototype

```
void FAvaOutlinerSceneRigProxy::GetProxiedItems(const TSharedRef<IAvaOutlinerItem> & InParent,TArray<FAvaOutlinerItemPtr> & OutChildren,bool bInRecursive)
```

[Разбор связанной реализации](symbols-0845.md#sym-844790)

Комментарий исходника

```
~ Begin FAvaOutlinerItemProxy
```

<a id="sym-844805"></a>

## FAvaOutlinerSceneRigProxy::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.h, строка 35 · prototype

```
void FAvaOutlinerSceneRigProxy::BindDelegates()
```

[Разбор связанной реализации](symbols-0845.md#sym-844791)

<a id="sym-844806"></a>

## FAvaOutlinerSceneRigProxy::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.h, строка 36 · prototype

```
void FAvaOutlinerSceneRigProxy::UnbindDelegates()
```

[Разбор связанной реализации](symbols-0845.md#sym-844792)

<a id="sym-844807"></a>

## FAvaOutlinerSceneRigProxy::OnSceneRigChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.h, строка 38 · prototype

```
void FAvaOutlinerSceneRigProxy::OnSceneRigChanged(UWorld * const InWorld,ULevelStreaming * const InSceneRig)
```

[Разбор связанной реализации](symbols-0845.md#sym-844793)

<a id="sym-844808"></a>

## FAvaOutlinerSceneRigProxy::OnSceneRigActorAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.h, строка 39 · prototype

```
void FAvaOutlinerSceneRigProxy::OnSceneRigActorAdded(UWorld * const InWorld,const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-0845.md#sym-844794)

<a id="sym-844809"></a>

## FAvaOutlinerSceneRigProxy::OnSceneRigActorRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.h, строка 40 · prototype

```
void FAvaOutlinerSceneRigProxy::OnSceneRigActorRemoved(UWorld * const InWorld,const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-0845.md#sym-844795)

<a id="sym-844810"></a>

## FAvaOutlinerSceneRigProxy::GetSceneRigAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Outliner/AvaOutlinerSceneRigProxy.h, строка 42 · prototype

```
ULevelStreaming * FAvaOutlinerSceneRigProxy::GetSceneRigAsset() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844796)

<a id="sym-844811"></a>

## SSceneRigPicker::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Widgets/SSceneRigPicker.cpp, строка 25 · function

```
void SSceneRigPicker::Construct(const FArguments & InArgs,const TWeakObjectPtr<UObject> & InObjectBeingCustomized)
```

AST · строки 25–66

```
27 Записывает в ObjectBeingCustomized значение InObjectBeingCustomized
29 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UWorld::StaticClass()) .DisplayBrowse(true) .DisplayUseSelected(true) .DisplayCompactSize(false) .EnableContentPicker(true) .AllowClear(true) .AllowCreate(false) .DisplayThumbnail(true) .OnShouldFilterAsset(this, &SSceneRigPicker::ShouldFilterAsset) .ObjectPath(this, &SSceneRigPicker::GetObjectPath) .OnObjectChanged(this, &SSceneRigPicker::OnObjectChanged) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeAddButton(FSimpleDelegate::CreateSP(this, &SSceneRigPicker::OnAddNewSceneRigClick) , LOCTEXT("AddSceneRigTooltip", "Create and add a new scene rig to the level.\n\n" "If a scene rig already exists in the level, it will be replaced.")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeRemoveButton(FSimpleDelegate::CreateSP(this, &SSceneRigPicker::OnRemoveSceneRigClick) , LOCTEXT("RemoveSceneRigTooltip", "Remove scene rig from the level.") , TAttribute<bool>::CreateSP(this, &SSceneRigPicker::IsRemoveButtonEnabled)) ] ]
```

<a id="sym-844812"></a>

## SSceneRigPicker::ShouldFilterAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Widgets/SSceneRigPicker.cpp, строка 68 · function

```
bool SSceneRigPicker::ShouldFilterAsset(const FAssetData & InAssetData) const
```

AST · строки 68–72

```
71 Возвращает !UAvaSceneRigSubsystem::IsSceneRigAssetData(InAssetData)
```

<a id="sym-844813"></a>

## SSceneRigPicker::GetObjectPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Widgets/SSceneRigPicker.cpp, строка 74 · function

```
FString SSceneRigPicker::GetObjectPath() const
```

AST · строки 74–77

```
76 Возвращает IAvaSceneRigEditorModule::Get().GetActiveSceneRig(GetObjectWorld()).ToString()
```

<a id="sym-844814"></a>

## SSceneRigPicker::OnObjectChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Widgets/SSceneRigPicker.cpp, строка 79 · function

```
void SSceneRigPicker::OnObjectChanged(const FAssetData & InAssetData) const
```

AST · строки 79–89

```
81 Если (InAssetData.IsValid())
83   Вызывает IAvaSceneRigEditorModule::Get().SetActiveSceneRig(GetObjectWorld(), InAssetData.GetSoftObjectPath())
85 Иначе
87   Вызывает IAvaSceneRigEditorModule::Get().RemoveAllSceneRigs(GetObjectWorld())
```

<a id="sym-844815"></a>

## SSceneRigPicker::OnAddNewSceneRigClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Widgets/SSceneRigPicker.cpp, строка 91 · function

```
void SSceneRigPicker::OnAddNewSceneRigClick() const
```

AST · строки 91–102

```
93 Объявляет — IAvaSceneRigEditorModule& SceneRigEditorModule = IAvaSceneRigEditorModule::Get();
95 Объявляет — const FSoftObjectPath NewSceneRigPath = SceneRigEditorModule.CreateSceneRigAssetWithDialog();
96 Если (!NewSceneRigPath.IsValid())
98   Завершает вызов без значения
101 Вызывает SceneRigEditorModule.SetActiveSceneRig(GetObjectWorld(), NewSceneRigPath)
```

<a id="sym-844816"></a>

## SSceneRigPicker::OnRemoveSceneRigClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Widgets/SSceneRigPicker.cpp, строка 104 · function

```
void SSceneRigPicker::OnRemoveSceneRigClick() const
```

AST · строки 104–107

```
106 Вызывает IAvaSceneRigEditorModule::Get().RemoveAllSceneRigs(GetObjectWorld())
```

<a id="sym-844817"></a>

## SSceneRigPicker::IsRemoveButtonEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Widgets/SSceneRigPicker.cpp, строка 109 · function

```
bool SSceneRigPicker::IsRemoveButtonEnabled() const
```

AST · строки 109–112

```
111 Возвращает IAvaSceneRigEditorModule::Get().GetActiveSceneRig(GetObjectWorld()).IsAsset()
```

<a id="sym-844818"></a>

## SSceneRigPicker::GetObjectWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Widgets/SSceneRigPicker.cpp, строка 114 · function

```
UWorld * SSceneRigPicker::GetObjectWorld() const
```

AST · строки 114–122

```
116 Если (!ObjectBeingCustomized.IsValid())
118   Возвращает nullptr
121 Возвращает ObjectBeingCustomized->GetWorld()
```

<a id="sym-844819"></a>

## SSceneRigPicker::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Widgets/SSceneRigPicker.h, строка 15 · function

```
SSceneRigPicker::SLATE_BEGIN_ARGS(SSceneRigPicker)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-844820"></a>

## SSceneRigPicker::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Widgets/SSceneRigPicker.h, строка 16 · prototype

```
SSceneRigPicker::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-844821"></a>

## SSceneRigPicker::ShouldFilterAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Widgets/SSceneRigPicker.h, строка 21 · prototype

```
bool SSceneRigPicker::ShouldFilterAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844812)

<a id="sym-844822"></a>

## SSceneRigPicker::GetObjectPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Widgets/SSceneRigPicker.h, строка 22 · prototype

```
FString SSceneRigPicker::GetObjectPath() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844813)

<a id="sym-844823"></a>

## SSceneRigPicker::OnObjectChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Widgets/SSceneRigPicker.h, строка 23 · prototype

```
void SSceneRigPicker::OnObjectChanged(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844814)

<a id="sym-844824"></a>

## SSceneRigPicker::OnAddNewSceneRigClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Widgets/SSceneRigPicker.h, строка 25 · prototype

```
void SSceneRigPicker::OnAddNewSceneRigClick() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844815)

<a id="sym-844825"></a>

## SSceneRigPicker::OnRemoveSceneRigClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Widgets/SSceneRigPicker.h, строка 26 · prototype

```
void SSceneRigPicker::OnRemoveSceneRigClick() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844816)

<a id="sym-844826"></a>

## SSceneRigPicker::IsRemoveButtonEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Widgets/SSceneRigPicker.h, строка 27 · prototype

```
bool SSceneRigPicker::IsRemoveButtonEnabled() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844817)

<a id="sym-844827"></a>

## SSceneRigPicker::GetObjectWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Private/Widgets/SSceneRigPicker.h, строка 29 · prototype

```
UWorld * SSceneRigPicker::GetObjectWorld() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844818)

<a id="sym-844828"></a>

## FAvaSceneRigEditorCommands::GetExternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/AvaSceneRigEditorCommands.h, строка 11 · prototype

```
const FAvaSceneRigEditorCommands & FAvaSceneRigEditorCommands::GetExternal()
```

[Разбор связанной реализации](symbols-0845.md#sym-844737)

<a id="sym-844829"></a>

## FAvaSceneRigEditorCommands::GetInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/AvaSceneRigEditorCommands.h, строка 13 · prototype

```
const FAvaSceneRigEditorCommands & FAvaSceneRigEditorCommands::GetInternal()
```

[Разбор связанной реализации](symbols-0845.md#sym-844738)

<a id="sym-844830"></a>

## FAvaSceneRigEditorCommands::FAvaSceneRigEditorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/AvaSceneRigEditorCommands.h, строка 15 · function

```
FAvaSceneRigEditorCommands::FAvaSceneRigEditorCommands()
```

AST · строки 15–20

```
16 Инициализирует — : TCommands<FAvaSceneRigEditorCommands>(TEXT("AvaSceneRigCommands") , NSLOCTEXT("AvaSceneRigCommands", "AvaSceneRigCommands", "Avalanche Scene Rig Commands") , NAME_None , FAppStyle::GetAppStyleSetName())
20 Пустое тело функции.
```

<a id="sym-844831"></a>

## FAvaSceneRigEditorCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/AvaSceneRigEditorCommands.h, строка 23 · prototype

```
void FAvaSceneRigEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0845.md#sym-844739)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-844832"></a>

## DECLARE_EVENT_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/IAvaSceneRigEditorModule.h, строка 20 · prototype

```
DECLARE_EVENT_TwoParams(IAvaSceneRigEditorModule,FOnSceneRigChanged,UWorld *,ULevelStreaming *)
```

Явное объявление · строки 20–20

```
Объявляет событие. Аргументы объявления — (IAvaSceneRigEditorModule,FOnSceneRigChanged,UWorld *,ULevelStreaming *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-844833"></a>

## DECLARE_EVENT_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/IAvaSceneRigEditorModule.h, строка 21 · prototype

```
DECLARE_EVENT_TwoParams(IAvaSceneRigEditorModule,FOnSceneRigActorsAdded,UWorld *,const TArray<AActor * > &)
```

Явное объявление · строки 21–21

```
Объявляет событие. Аргументы объявления — (IAvaSceneRigEditorModule,FOnSceneRigActorsAdded,UWorld *,const TArray<AActor * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-844834"></a>

## DECLARE_EVENT_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/IAvaSceneRigEditorModule.h, строка 22 · prototype

```
DECLARE_EVENT_TwoParams(IAvaSceneRigEditorModule,FOnSceneRigActorsRemoved,UWorld *,const TArray<AActor * > &)
```

Явное объявление · строки 22–22

```
Объявляет событие. Аргументы объявления — (IAvaSceneRigEditorModule,FOnSceneRigActorsRemoved,UWorld *,const TArray<AActor * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-844835"></a>

## IAvaSceneRigEditorModule::IsLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/IAvaSceneRigEditorModule.h, строка 29 · function

```
bool IAvaSceneRigEditorModule::IsLoaded()
```

AST · строки 29–32

```
31 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-844836"></a>

## IAvaSceneRigEditorModule::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/IAvaSceneRigEditorModule.h, строка 34 · function

```
IAvaSceneRigEditorModule & IAvaSceneRigEditorModule::Get()
```

Границы Ctags · строки 34–37

```
36 Возвращает FModuleManager::LoadModuleChecked<IAvaSceneRigEditorModule>(ModuleName)
```

<a id="sym-844837"></a>

## IAvaSceneRigEditorModule::CustomizeSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/IAvaSceneRigEditorModule.h, строка 39 · prototype

```
void IAvaSceneRigEditorModule::CustomizeSceneRig(const TSharedRef<IPropertyHandle> & InSceneRigHandle,IDetailLayoutBuilder & DetailBuilder)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844838"></a>

## IAvaSceneRigEditorModule::SetActiveSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/IAvaSceneRigEditorModule.h, строка 42 · prototype

```
ULevelStreaming * IAvaSceneRigEditorModule::SetActiveSceneRig(UWorld * const InWorld,const FSoftObjectPath & InSceneRigAssetPath) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844839"></a>

## IAvaSceneRigEditorModule::GetActiveSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/IAvaSceneRigEditorModule.h, строка 45 · prototype

```
FSoftObjectPath IAvaSceneRigEditorModule::GetActiveSceneRig(UWorld * const InWorld) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844840"></a>

## IAvaSceneRigEditorModule::IsActiveSceneRigActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/IAvaSceneRigEditorModule.h, строка 48 · prototype

```
bool IAvaSceneRigEditorModule::IsActiveSceneRigActor(UWorld * const InWorld,AActor * const InActor) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844841"></a>

## IAvaSceneRigEditorModule::RemoveAllSceneRigs

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/IAvaSceneRigEditorModule.h, строка 51 · prototype

```
bool IAvaSceneRigEditorModule::RemoveAllSceneRigs(UWorld * const InWorld) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844842"></a>

## IAvaSceneRigEditorModule::AddActiveSceneRigActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/IAvaSceneRigEditorModule.h, строка 54 · prototype

```
void IAvaSceneRigEditorModule::AddActiveSceneRigActors(UWorld * const InWorld,const TArray<AActor * > & InActors) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844843"></a>

## IAvaSceneRigEditorModule::RemoveActiveSceneRigActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/IAvaSceneRigEditorModule.h, строка 57 · prototype

```
void IAvaSceneRigEditorModule::RemoveActiveSceneRigActors(UWorld * const InWorld,const TArray<AActor * > & InActors) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844844"></a>

## IAvaSceneRigEditorModule::CreateSceneRigAssetWithDialog

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/IAvaSceneRigEditorModule.h, строка 63 · prototype

```
FSoftObjectPath IAvaSceneRigEditorModule::CreateSceneRigAssetWithDialog() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844845"></a>

## IAvaSceneRigEditorModule::OnSceneRigChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/IAvaSceneRigEditorModule.h, строка 65 · prototype

```
FOnSceneRigChanged & IAvaSceneRigEditorModule::OnSceneRigChanged()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844846"></a>

## IAvaSceneRigEditorModule::OnSceneRigActorsAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/IAvaSceneRigEditorModule.h, строка 67 · prototype

```
FOnSceneRigActorsAdded & IAvaSceneRigEditorModule::OnSceneRigActorsAdded()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844847"></a>

## IAvaSceneRigEditorModule::OnSceneRigActorsRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/Public/IAvaSceneRigEditorModule.h, строка 69 · prototype

```
FOnSceneRigActorsRemoved & IAvaSceneRigEditorModule::OnSceneRigActorsRemoved()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-844848"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTree.cpp, строка 10 · function

```
IMPLEMENT_MODULE(FDefaultModuleImpl,AvalancheSceneTree)
```

Выполняет присваивание RootNode.OwningTree из this. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 10–15

```
14 Записывает в RootNode.OwningTree значение this
```

<a id="sym-844849"></a>

## FAvaSceneTree::PostSerialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTree.cpp, строка 17 · function

```
void FAvaSceneTree::PostSerialize(const FArchive & Ar)
```

AST · строки 17–23

```
19 Если (Ar.IsLoading())
21   Вызывает UpdateTreeNodes()
```

<a id="sym-844850"></a>

## FAvaSceneTree::FindTreeNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTree.cpp, строка 25 · function

```
FAvaSceneTreeNode * FAvaSceneTree::FindTreeNode(const FAvaSceneItem & InItem)
```

AST · строки 25–32

```
27 Если (InItem.IsValid())
29   Возвращает ItemTreeMap.Find(InItem)
31 Возвращает nullptr
```

<a id="sym-844851"></a>

## FAvaSceneTree::FindObjectTreeNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTree.cpp, строка 34 · function

```
const FAvaSceneTreeNode * FAvaSceneTree::FindObjectTreeNode(const UObject * InObject,const UObject * InOuter) const
```

AST · строки 34–48

```
36 Объявляет — const FAvaSceneTreeNode* TreeNode = ObjectToNodeMap.Find({ InObject, InOuter });
37 Если (TreeNode)
41   Возвращает TreeNode->IsValid() ? TreeNode : nullptr
45 Записывает в TreeNode значение FindTreeNode(FAvaSceneItem(InObject, InOuter))
46 Вызывает ObjectToNodeMap.Emplace({ InObject, InOuter }, TreeNode ? *TreeNode : FAvaSceneTreeNode())
47 Возвращает TreeNode
```

<a id="sym-844852"></a>

## FAvaSceneTree::FindTreeNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTree.cpp, строка 50 · function

```
const FAvaSceneTreeNode * FAvaSceneTree::FindTreeNode(const FAvaSceneItem & InItem) const
```

AST · строки 50–57

```
52 Если (InItem.IsValid())
54   Возвращает ItemTreeMap.Find(InItem)
56 Возвращает nullptr
```

<a id="sym-844853"></a>

## FAvaSceneTree::GetItemAtIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTree.cpp, строка 59 · function

```
const FAvaSceneItem * FAvaSceneTree::GetItemAtIndex(int32 InIndex) const
```

AST · строки 59–66

```
61 Если (SceneItems.IsValidIndex(InIndex))
63   Возвращает &SceneItems[InIndex]
65 Возвращает nullptr
```

<a id="sym-844854"></a>

## FAvaSceneTree::GetOrAddTreeNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTree.cpp, строка 68 · function

```
FAvaSceneTreeNode & FAvaSceneTree::GetOrAddTreeNode(const FAvaSceneItem & InItem,const FAvaSceneItem & InParentItem)
```

Границы Ctags · строки 68–93

```
70 Если (FAvaSceneTreeNode* const ExistingNode = FindTreeNode(InItem))
74   Возвращает *ExistingNode
78 Вызывает checkSlow(!SceneItems.Contains(InItem))
80 Объявляет — FAvaSceneTreeNode* ParentNode = FindTreeNode(InParentItem);
81 Если (!ParentNode)
83   Записывает в ParentNode значение &RootNode
86 Объявляет — FAvaSceneTreeNode TreeNode;
87 Записывает в TreeNode.GlobalIndex значение SceneItems.Add(InItem)
88 Записывает в TreeNode.LocalIndex значение ParentNode->ChildrenIndices.Add(TreeNode.GlobalIndex)
89 Записывает в TreeNode.ParentIndex значение ParentNode->GlobalIndex
90 Записывает в TreeNode.OwningTree значение this
91 Записывает в bSorted значение false
92 Возвращает ItemTreeMap.Add(InItem, MoveTemp(TreeNode))
```

<a id="sym-844855"></a>

## FAvaSceneTree::FindLowestCommonAncestor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTree.cpp, строка 95 · function

```
const FAvaSceneTreeNode * FAvaSceneTree::FindLowestCommonAncestor(const TArray<const FAvaSceneTreeNode * > & InItems)
```

AST · строки 95–134

```
97 Объявляет — TSet<const FAvaSceneTreeNode*> IntersectedAncestors;
99 Перебор — for (const FAvaSceneTreeNode* Item : InItems)
101   Объявляет — const FAvaSceneTreeNode* Parent = Item->GetParentTreeNode();
102   Объявляет — TSet<const FAvaSceneTreeNode*> ItemAncestors;
104   Цикл с условием — while (Parent)
106     Вызывает ItemAncestors.Add(Parent)
107     Записывает в Parent значение Parent->GetParentTreeNode()
110   Если (IntersectedAncestors.Num() == 0)
112     Записывает в IntersectedAncestors значение ItemAncestors
114   Иначе
116     Записывает в IntersectedAncestors значение IntersectedAncestors.Intersect(ItemAncestors)
118     Если (IntersectedAncestors.Num() == 1)
120       Выходит из ближайшего цикла или switch — break;
125 Объявляет — const FAvaSceneTreeNode* LowestCommonAncestor = nullptr;
126 Перебор — for (const FAvaSceneTreeNode* Item : IntersectedAncestors)
128   Если (!LowestCommonAncestor || Item->CalculateHeight() > LowestCommonAncestor->CalculateHeight())
130     Записывает в LowestCommonAncestor значение Item
133 Возвращает LowestCommonAncestor
```

<a id="sym-844856"></a>

## FAvaSceneTree::CompareTreeItemOrder

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTree.cpp, строка 136 · function

```
bool FAvaSceneTree::CompareTreeItemOrder(const FAvaSceneTreeNode * InA,const FAvaSceneTreeNode * InB)
```

AST · строки 136–177

```
138 Если (!InA || !InB || !InA->OwningTree || InA->OwningTree != InB->OwningTree)
140   Возвращает false
144 Если (InA->OwningTree->bSorted)
146   Возвращает InA->GlobalIndex < InB->GlobalIndex
149 Если (const FAvaSceneTreeNode* LowestCommonAncestor = FindLowestCommonAncestor({InA, InB}))
151   Объявляет — const TArray<const FAvaSceneTreeNode*> PathToA = LowestCommonAncestor->FindPath({InA});
152   Объявляет — const TArray<const FAvaSceneTreeNode*> PathToB = LowestCommonAncestor->FindPath({InB});
154   Объявляет — int32 Index = 0;
156   Объявляет — int32 PathAIndex = -1;
157   Объявляет — int32 PathBIndex = -1;
159   Цикл с условием — while (PathAIndex == PathBIndex)
161     Если (!PathToA.IsValidIndex(Index))
163       Возвращает true
165     Если (!PathToB.IsValidIndex(Index))
167       Возвращает false
170     Записывает в PathAIndex значение PathToA[Index]->GetLocalIndex()
171     Записывает в PathBIndex значение PathToB[Index]->GetLocalIndex()
172     Операция — Index++
174   Возвращает PathAIndex < PathBIndex
176 Возвращает false
```

<a id="sym-844857"></a>

## FAvaSceneTree::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTree.cpp, строка 179 · function

```
void FAvaSceneTree::Reset()
```

AST · строки 179–186

```
181 Вызывает RootNode.Reset()
182 Вызывает ItemTreeMap.Reset()
183 Вызывает SceneItems.Reset()
184 Вызывает ObjectToNodeMap.Reset()
185 Записывает в bSorted значение false
```

<a id="sym-844858"></a>

## FAvaSceneTree::UpdateTreeNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTree.cpp, строка 188 · function

```
void FAvaSceneTree::UpdateTreeNodes()
```

AST · строки 188–195

```
190 Перебор — for (TPair<FAvaSceneItem, FAvaSceneTreeNode>& Pair : ItemTreeMap)
192   Объявляет — FAvaSceneTreeNode& Node = Pair.Value;
193   Записывает в Node.OwningTree значение this
```

<a id="sym-844859"></a>

## FAvaSceneTree::GetChildActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTree.cpp, строка 197 · function

```
TArray<AActor * > FAvaSceneTree::GetChildActors(const AActor * InParentActor) const
```

AST · строки 197–227

```
199 Объявляет — TArray<AActor*> OutActors;
203 Объявляет — UWorld* const ActorWorld = InParentActor->GetTypedOuter<UWorld>();
204 Вызывает check(IsValid(ActorWorld))
206 Объявляет — const FAvaSceneTreeNode* const ActorSceneTreeNode = FindObjectTreeNode(InParentActor, ActorWorld);
207 Если (ActorSceneTreeNode)
209   Объявляет — const TConstArrayView<int32> ChildIndices = ActorSceneTreeNode->GetChildrenIndices();
211   Вызывает OutActors.Reserve(ChildIndices.Num())
213   Перебор — for (int32 ChildIndex : ChildIndices)
215     Объявляет — const FAvaSceneItem* const ActorSceneItem = GetItemAtIndex(ChildIndex);
216     Если (ActorSceneItem)
218       Если (AActor* const ChildActor = ActorSceneItem->Resolve<AActor>(ActorWorld))
220         Вызывает OutActors.Add(ChildActor)
226 Возвращает OutActors
```

<a id="sym-844860"></a>

## FAvaSceneTree::GetRootActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTree.cpp, строка 229 · function

```
TArray<AActor * > FAvaSceneTree::GetRootActors(const ULevel * InLevel) const
```

AST · строки 229–251

```
231 Объявляет — TArray<AActor*> OutActors;
233 Объявляет — UWorld* Outer = InLevel->GetTypedOuter<UWorld>();
234 Вызывает check(IsValid(Outer))
236 Объявляет — const TConstArrayView<int32> ChildIndices = RootNode.GetChildrenIndices();
237 Вызывает OutActors.Reserve(ChildIndices.Num())
239 Перебор — for (const int32 ChildIndex : ChildIndices)
241   Объявляет — const FAvaSceneItem* const ActorSceneItem = GetItemAtIndex(ChildIndex);
243   Если (ActorSceneItem)
245     Объявляет — AActor* const ChildActor = ActorSceneItem->Resolve<AActor>(Outer);
246     Вызывает OutActors.Add(ChildActor)
250 Возвращает OutActors
```

<a id="sym-844861"></a>

## FAvaSceneTree::SortItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTree.cpp, строка 253 · function

```
void FAvaSceneTree::SortItems()
```

AST · строки 253–300

```
255 Если (bSorted)
257   Завершает вызов без значения
260 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAvaSceneTree::SortItems)
263 Объявляет — TArray<FAvaSceneItem> NewSceneItems = SceneItems;
264 Вызывает NewSceneItems.Sort( [This=this](const FAvaSceneItem& A, const FAvaSceneItem& B) { const FAvaSceneTreeNode& NodeA = This->ItemTreeMap[A]; const FAvaSceneTreeNode& NodeB = This->ItemTreeMap[B]; return CompareTreeItemOrder(&NodeA, &NodeB); })
272 Объявляет — auto FixIndex = [&NewSceneItems, This=this](int32& InOutIndex) { // index is pointing to root if (InOutIndex == INDEX_NONE) { return; } InOutIndex = NewSceneItems.Find(This->SceneItems[InOutIndex]); };
284 Перебор — for (TPair<FAvaSceneItem, FAvaSceneTreeNode>& Pair : ItemTreeMap)
286   Объявляет — FAvaSceneTreeNode& Node = Pair.Value;
287   Вызывает FixIndex(Node.GlobalIndex)
288   Вызывает FixIndex(Node.ParentIndex)
290   Объявляет — int32 LocalIndex = 0;
291   Перебор — for (int32& ChildIndex : Node.ChildrenIndices)
293     Вызывает FixIndex(ChildIndex)
297 Записывает в SceneItems значение MoveTemp(NewSceneItems)
298 Вызывает ObjectToNodeMap.Reset()
299 Записывает в bSorted значение true
```

<a id="sym-844862"></a>

## FAvaSceneTree::SortItems::__anon451c90e60102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTree.cpp, строка 266 · function

```
FAvaSceneTree::SortItems::__anon451c90e60102(const FAvaSceneItem& A, const FAvaSceneItem& B)
```

Лямбда AST · строки 266–270

```
265 Захват лямбды — [This=this]
267 Объявляет — const FAvaSceneTreeNode& NodeA = This->ItemTreeMap[A];
268 Объявляет — const FAvaSceneTreeNode& NodeB = This->ItemTreeMap[B];
269 Возвращает CompareTreeItemOrder(&NodeA, &NodeB)
```

<a id="sym-844863"></a>

## FAvaSceneTree::SortItems::__anon451c90e60202

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTree.cpp, строка 273 · function

```
FAvaSceneTree::SortItems::__anon451c90e60202(int32& InOutIndex)
```

Лямбда AST · строки 273–280

```
272 Захват лямбды — [&NewSceneItems, This=this]
275 Если (InOutIndex == INDEX_NONE)
277   Завершает вызов без значения
279 Записывает в InOutIndex значение NewSceneItems.Find(This->SceneItems[InOutIndex])
```

<a id="sym-844864"></a>

## FAvaSceneTree::ResolveObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTree.cpp, строка 302 · function

```
void FAvaSceneTree::ResolveObjects(UObject * InOuter)
```

AST · строки 302–318

```
304 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAvaSceneTree::ResolveObjects)
306 Объявляет — TPair<FObjectKey, FObjectKey> ObjectPair;
307 Записывает в ObjectPair.Value значение InOuter
309 Вызывает ObjectToNodeMap.Empty(ItemTreeMap.Num())
310 Перебор — for (const TPair<FAvaSceneItem, FAvaSceneTreeNode>& Pair : ItemTreeMap)
312   Если (UObject* Object = Pair.Key.Resolve(InOuter))
314     Записывает в ObjectPair.Key значение Object
315     Вызывает ObjectToNodeMap.Add(ObjectPair, Pair.Value)
```

<a id="sym-844865"></a>

## FAvaSceneTreeNode::GetParentTreeNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTreeNode.cpp, строка 6 · function

```
const FAvaSceneTreeNode * FAvaSceneTreeNode::GetParentTreeNode() const
```

AST · строки 6–21

```
8 Если (!OwningTree || &OwningTree->GetRootNode() == this)
10   Возвращает nullptr
13 Объявляет — const FAvaSceneTreeNode* FoundParentTreeNode = nullptr;
15 Если (const FAvaSceneItem* const ParentItem = OwningTree->GetItemAtIndex(ParentIndex))
17   Записывает в FoundParentTreeNode значение OwningTree->FindTreeNode(*ParentItem)
20 Возвращает FoundParentTreeNode ? FoundParentTreeNode : &OwningTree->GetRootNode()
```

<a id="sym-844866"></a>

## FAvaSceneTreeNode::CalculateHeight

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTreeNode.cpp, строка 23 · function

```
int32 FAvaSceneTreeNode::CalculateHeight() const
```

AST · строки 23–35

```
25 Объявляет — int32 Height = 0;
27 Объявляет — const FAvaSceneTreeNode* ParentTreeNode = GetParentTreeNode();
28 Цикл с условием — while (ParentTreeNode)
30   Операция — ++Height
31   Записывает в ParentTreeNode значение ParentTreeNode->GetParentTreeNode()
34 Возвращает Height
```

<a id="sym-844867"></a>

## FAvaSceneTreeNode::FindPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTreeNode.cpp, строка 37 · function

```
TArray<const FAvaSceneTreeNode * > FAvaSceneTreeNode::FindPath(const TArray<const FAvaSceneTreeNode * > & InItems) const
```

AST · строки 37–56

```
39 Объявляет — TArray<const FAvaSceneTreeNode*> Path;
40 Перебор — for (const FAvaSceneTreeNode* Item : InItems)
42   Вызывает Path.Reset()
43   Объявляет — const FAvaSceneTreeNode* CurrentItem = Item;
44   Цикл с условием — while (CurrentItem)
46     Если (this == CurrentItem)
48       Вызывает Algo::Reverse(Path)
49       Возвращает Path
51     Вызывает Path.Add(CurrentItem)
52     Записывает в CurrentItem значение CurrentItem->GetParentTreeNode()
55 Возвращает TArray<const FAvaSceneTreeNode*>()
```

<a id="sym-844868"></a>

## FAvaSceneTreeNode::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Private/AvaSceneTreeNode.cpp, строка 58 · function

```
void FAvaSceneTreeNode::Reset()
```

AST · строки 58–64

```
60 Записывает в GlobalIndex значение INDEX_NONE
61 Записывает в LocalIndex значение INDEX_NONE
62 Записывает в ParentIndex значение INDEX_NONE
63 Вызывает ChildrenIndices.Reset()
```

<a id="sym-844869"></a>

## FAvaSceneItem::FAvaSceneItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneItem.h, строка 24 · prototype

```
FAvaSceneItem::FAvaSceneItem()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-844870"></a>

## FAvaSceneItem::FAvaSceneItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneItem.h, строка 26 · function

```
FAvaSceneItem::FAvaSceneItem(const UObject * InObject,const UObject * InStopOuter)
```

AST · строки 26–31

```
28 Вызывает check(InObject && (!InStopOuter || InObject->IsIn(InStopOuter)))
29 Записывает в Id значение InObject->GetPathName(InStopOuter)
30 Записывает в IdType значение EAvaSceneItemIdType::ObjectPath
```

<a id="sym-844871"></a>

## FAvaSceneItem::FAvaSceneItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneItem.h, строка 33 · function

```
FAvaSceneItem::FAvaSceneItem(const FString & InString)
```

AST · строки 33–37

```
35 Записывает в Id значение InString
36 Записывает в IdType значение EAvaSceneItemIdType::Other
```

<a id="sym-844872"></a>

## FAvaSceneItem::Resolve

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneItem.h, строка 46 · function

```
InObjectType * FAvaSceneItem::Resolve(UObject * InOuter) const
```

AST · строки 46–54

```
49 Если (IdType != EAvaSceneItemIdType::ObjectPath)
51   Возвращает nullptr
53 Возвращает FindObject<InObjectType>(InOuter, *Id, EFindObjectFlags::None)
```

<a id="sym-844873"></a>

## FAvaSceneItem::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneItem.h, строка 56 · function

```
bool FAvaSceneItem::IsValid() const
```

AST · строки 56–56

```
56 Возвращает !Id.IsEmpty()
```

<a id="sym-844874"></a>

## GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneItem.h, строка 58 · function

```
uint32 GetTypeHash(const FAvaSceneItem & InItem)
```

AST · строки 58–61

```
60 Возвращает HashCombineFast(GetTypeHash(InItem.Id), GetTypeHash(InItem.IdType))
```

<a id="sym-844875"></a>

## FAvaSceneItem::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneItem.h, строка 63 · function

```
bool FAvaSceneItem::operator ==(const FAvaSceneItem & InOther) const
```

AST · строки 63–66

```
65 Возвращает Id == InOther.Id && IdType == InOther.IdType
```

<a id="sym-844876"></a>

## FAvaSceneTree::FAvaSceneTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 19 · prototype

```
FAvaSceneTree::FAvaSceneTree()
```

Вхождение вызова · строки 19–19

```
19 В теле другой функции вызывается FAvaSceneTree(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-844877"></a>

## FAvaSceneTree::PostSerialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 21 · prototype

```
void FAvaSceneTree::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0845.md#sym-844849)

<a id="sym-844878"></a>

## FAvaSceneTree::GetRootNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 23 · function

```
FAvaSceneTreeNode & FAvaSceneTree::GetRootNode()
```

Границы Ctags · строки 23–26

```
25 Возвращает RootNode
```

<a id="sym-844879"></a>

## FAvaSceneTree::GetRootNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 28 · function

```
const FAvaSceneTreeNode & FAvaSceneTree::GetRootNode() const
```

Границы Ctags · строки 28–31

```
30 Возвращает RootNode
```

<a id="sym-844880"></a>

## FAvaSceneTree::FindTreeNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 33 · prototype

```
FAvaSceneTreeNode * FAvaSceneTree::FindTreeNode(const FAvaSceneItem & InItem)
```

[Разбор связанной реализации](symbols-0845.md#sym-844850)

<a id="sym-844881"></a>

## FAvaSceneTree::GetSceneItemCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 35 · function

```
int32 FAvaSceneTree::GetSceneItemCount() const
```

Возвращает результат SceneItems.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает SceneItems.Num()
```

<a id="sym-844882"></a>

## FAvaSceneTree::FindObjectTreeNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 44 · prototype

```
const FAvaSceneTreeNode * FAvaSceneTree::FindObjectTreeNode(const UObject * InObject,const UObject * InOuter) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844851)

Комментарий исходника

```
Finds tree node using the object map to avoid FAvaSceneItem allocation
ResolveObjects() must've been called for the tree for the object map to be up-to-date.
```

<a id="sym-844883"></a>

## FAvaSceneTree::FindTreeNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 46 · prototype

```
const FAvaSceneTreeNode * FAvaSceneTree::FindTreeNode(const FAvaSceneItem & InItem) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844852)

<a id="sym-844884"></a>

## FAvaSceneTree::GetItemAtIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 48 · prototype

```
const FAvaSceneItem * FAvaSceneTree::GetItemAtIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844853)

<a id="sym-844885"></a>

## FAvaSceneTree::GetOrAddTreeNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 50 · prototype

```
FAvaSceneTreeNode & FAvaSceneTree::GetOrAddTreeNode(const FAvaSceneItem & InItem,const FAvaSceneItem & InParentItem)
```

[Разбор связанной реализации](symbols-0845.md#sym-844854)

<a id="sym-844886"></a>

## FAvaSceneTree::FindLowestCommonAncestor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 52 · prototype

```
const FAvaSceneTreeNode * FAvaSceneTree::FindLowestCommonAncestor(const TArray<const FAvaSceneTreeNode * > & InItems)
```

[Разбор связанной реализации](symbols-0845.md#sym-844855)

<a id="sym-844887"></a>

## FAvaSceneTree::CompareTreeItemOrder

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 54 · prototype

```
bool FAvaSceneTree::CompareTreeItemOrder(const FAvaSceneTreeNode * InA,const FAvaSceneTreeNode * InB)
```

[Разбор связанной реализации](symbols-0845.md#sym-844856)

<a id="sym-844888"></a>

## FAvaSceneTree::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 56 · prototype

```
void FAvaSceneTree::Reset()
```

[Разбор связанной реализации](symbols-0845.md#sym-844857)

<a id="sym-844889"></a>

## FAvaSceneTree::GetChildActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 59 · prototype

```
TArray<AActor * > FAvaSceneTree::GetChildActors(const AActor * InParentActor) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844859)

Комментарий исходника

```
Returns all resolved child actors of a specified parent actor in the scene tree.
```

<a id="sym-844890"></a>

## FAvaSceneTree::GetRootActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 62 · prototype

```
TArray<AActor * > FAvaSceneTree::GetRootActors(const ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844860)

Комментарий исходника

```
Returns all root actors in this tree
```

<a id="sym-844891"></a>

## FAvaSceneTree::IsSorted

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 64 · function

```
bool FAvaSceneTree::IsSorted() const
```

AST · строки 64–67

```
66 Возвращает bSorted
```

<a id="sym-844892"></a>

## FAvaSceneTree::SortItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 70 · prototype

```
void FAvaSceneTree::SortItems()
```

[Разбор связанной реализации](symbols-0845.md#sym-844861)

Комментарий исходника

```
Sorts items based on tree item ordering. No-op if the tree is already sorted.
```

<a id="sym-844893"></a>

## FAvaSceneTree::ResolveObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 73 · prototype

```
void FAvaSceneTree::ResolveObjects(UObject * InOuter)
```

[Разбор связанной реализации](symbols-0845.md#sym-844864)

Комментарий исходника

```
Fills the object to node map for faster look up
```

<a id="sym-844894"></a>

## FAvaSceneTree::UpdateTreeNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTree.h, строка 76 · prototype

```
void FAvaSceneTree::UpdateTreeNodes()
```

[Разбор связанной реализации](symbols-0845.md#sym-844858)

<a id="sym-844895"></a>

## FAvaSceneTreeNode::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTreeNode.h, строка 18 · function

```
bool FAvaSceneTreeNode::IsValid() const
```

AST · строки 18–21

```
20 Возвращает OwningTree && LocalIndex != INDEX_NONE && GlobalIndex != INDEX_NONE
```

<a id="sym-844896"></a>

## FAvaSceneTreeNode::GetLocalIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTreeNode.h, строка 23 · function

```
int32 FAvaSceneTreeNode::GetLocalIndex() const
```

AST · строки 23–23

```
23 Возвращает LocalIndex
```

<a id="sym-844897"></a>

## FAvaSceneTreeNode::GetGlobalIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTreeNode.h, строка 25 · function

```
int32 FAvaSceneTreeNode::GetGlobalIndex() const
```

AST · строки 25–25

```
25 Возвращает GlobalIndex
```

<a id="sym-844898"></a>

## FAvaSceneTreeNode::GetParentIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTreeNode.h, строка 27 · function

```
int32 FAvaSceneTreeNode::GetParentIndex() const
```

AST · строки 27–27

```
27 Возвращает ParentIndex
```

<a id="sym-844899"></a>

## FAvaSceneTreeNode::GetChildrenIndices

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTreeNode.h, строка 29 · function

```
TConstArrayView<int32> FAvaSceneTreeNode::GetChildrenIndices() const
```

AST · строки 29–29

```
29 Возвращает ChildrenIndices
```

<a id="sym-844900"></a>

## FAvaSceneTreeNode::GetParentTreeNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTreeNode.h, строка 31 · prototype

```
const FAvaSceneTreeNode * FAvaSceneTreeNode::GetParentTreeNode() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844865)

<a id="sym-844901"></a>

## FAvaSceneTreeNode::CalculateHeight

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTreeNode.h, строка 33 · prototype

```
int32 FAvaSceneTreeNode::CalculateHeight() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844866)

<a id="sym-844902"></a>

## FAvaSceneTreeNode::FindPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTreeNode.h, строка 35 · prototype

```
TArray<const FAvaSceneTreeNode * > FAvaSceneTreeNode::FindPath(const TArray<const FAvaSceneTreeNode * > & InItems) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844867)

<a id="sym-844903"></a>

## FAvaSceneTreeNode::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/Public/AvaSceneTreeNode.h, строка 37 · prototype

```
void FAvaSceneTreeNode::Reset()
```

[Разбор связанной реализации](symbols-0845.md#sym-844868)

<a id="sym-844904"></a>

## UAvaSequence::UAvaSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 43 · function

```
UAvaSequence::UAvaSequence(const FObjectInitializer & InObjectInitializer)
```

AST · строки 43–61

```
44 Инициализирует — : Super(InObjectInitializer) , Label(TEXT("Sequence")) , PreviewMarkLabel(TEXT("Preview"))
48 Объявляет — const FFrameRate TickRate = FFrameRate(60000, 1);
49 Объявляет — const FFrameRate DisplayRate = FFrameRate(60000, 1001);
51 Записывает в MovieScene значение CreateDefaultSubobject<UMovieScene>("MovieScene")
52 Вызывает MovieScene->SetClockSource(EUpdateClockSource::Tick)
53 Вызывает MovieScene->SetEvaluationType(EMovieSceneEvaluationType::WithSubFrames)
54 Вызывает MovieScene->SetTickResolutionDirectly(TickRate)
55 Вызывает MovieScene->SetDisplayRate(DisplayRate)
57 Ветка препроцессора — #if WITH_EDITOR
58   Вызывает FCoreUObjectDelegates::OnObjectTransacted.AddUObject(this, &UAvaSequence::OnObjectTransacted)
60 Вызывает FWorldDelegates::OnWorldCleanup.AddUObject(this, &UAvaSequence::OnWorldCleanup)
```

<a id="sym-844905"></a>

## UAvaSequence::~UAvaSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 63 · function

```
UAvaSequence::~UAvaSequence()
```

AST · строки 63–69

```
65 Ветка препроцессора — #if WITH_EDITOR
66   Вызывает FCoreUObjectDelegates::OnObjectTransacted.RemoveAll(this)
68 Вызывает FWorldDelegates::OnWorldCleanup.RemoveAll(this)
```

<a id="sym-844906"></a>

## UAvaSequence::GetSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 71 · function

```
IAvaSequenceProvider * UAvaSequence::GetSequenceProvider() const
```

AST · строки 71–74

```
73 Возвращает Cast<IAvaSequenceProvider>(GetOuter())
```

<a id="sym-844907"></a>

## UAvaSequence::GetContextWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 76 · function

```
UWorld * UAvaSequence::GetContextWorld() const
```

AST · строки 76–83

```
78 Если (IAvaSequenceProvider* const Provider = GetSequenceProvider())
80   Возвращает Provider->GetContextWorld()
82 Возвращает GetWorld()
```

<a id="sym-844908"></a>

## UAvaSequence::GetLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 85 · function

```
FName UAvaSequence::GetLabel() const
```

AST · строки 85–88

```
87 Возвращает Label
```

<a id="sym-844909"></a>

## UAvaSequence::SetLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 90 · function

```
void UAvaSequence::SetLabel(FName InLabel)
```

Выполняет присваивание Label из InLabel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в Label значение InLabel
```

<a id="sym-844910"></a>

## UAvaSequence::GetSequenceTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 95 · function

```
FAvaTagHandle UAvaSequence::GetSequenceTag() const
```

AST · строки 95–98

```
97 Возвращает Tag
```

<a id="sym-844911"></a>

## UAvaSequence::SetSequenceTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 100 · function

```
void UAvaSequence::SetSequenceTag(const FAvaTagHandle & InSequenceTag)
```

Выполняет присваивание Tag из InSequenceTag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в Tag значение InSequenceTag
```

<a id="sym-844912"></a>

## UAvaSequence::GetStartTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 105 · function

```
double UAvaSequence::GetStartTime() const
```

AST · строки 105–108

```
107 Возвращает MovieScene->GetPlaybackRange().GetLowerBoundValue() / MovieScene->GetTickResolution()
```

<a id="sym-844913"></a>

## UAvaSequence::GetEndTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 110 · function

```
double UAvaSequence::GetEndTime() const
```

AST · строки 110–113

```
112 Возвращает MovieScene->GetPlaybackRange().GetUpperBoundValue() / MovieScene->GetTickResolution()
```

<a id="sym-844914"></a>

## UAvaSequence::UpdateTreeNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 115 · function

```
void UAvaSequence::UpdateTreeNode()
```

AST · строки 115–131

```
118 Вызывает ChildAnimations.RemoveAll([](const TWeakObjectPtr<UAvaSequence>& InSequenceWeak) { return !InSequenceWeak.IsValid(); })
124 Перебор — for (const TWeakObjectPtr<UAvaSequence>& ChildSequence : ChildAnimations)
126   Вызывает ChildSequence->SetParent(this)
127   Вызывает ChildSequence->UpdateTreeNode()
130 Вызывает OnTreeNodeUpdated.Broadcast()
```

<a id="sym-844915"></a>

## UAvaSequence::UpdateTreeNode::__anone60466fc0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 119 · function

```
UAvaSequence::UpdateTreeNode::__anone60466fc0102(const TWeakObjectPtr<UAvaSequence>& InSequenceWeak)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — []
120 Возвращает !InSequenceWeak.IsValid()
```

<a id="sym-844916"></a>

## UAvaSequence::OnSequenceRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 133 · function

```
void UAvaSequence::OnSequenceRemoved()
```

AST · строки 133–153

```
135 Объявляет — TArray<TWeakObjectPtr<UAvaSequence>> OldChildSequences;
137 Если (ParentAnimation.IsValid())
139   Записывает в OldChildSequences значение GetChildren()
142 Вызывает RemoveAllChildren()
144 Если (ParentAnimation.IsValid())
146   Перебор — for (TWeakObjectPtr<UAvaSequence> ChildSequence : OldChildSequences)
148     Вызывает ParentAnimation->AddChild(ChildSequence.Get())
152 Вызывает MarkAsGarbage()
```

<a id="sym-844917"></a>

## UAvaSequence::AddChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 155 · function

```
int32 UAvaSequence::AddChild(UAvaSequence * InChild)
```

AST · строки 155–183

```
157 Если (!InChild)
159   Возвращает false
162 Ветка препроцессора — #if WITH_EDITOR
163   Если (GUndo)
165     Вызывает Modify()
169 Если (InChild->ParentAnimation.IsValid())
171   Вызывает InChild->ParentAnimation->RemoveChild(InChild)
174 Вызывает InChild->SetParent(this)
175 Объявляет — int32 OutIndex = ChildAnimations.AddUnique(InChild);
177 Если (IAvaSequenceProvider* SequenceProvider = GetSequenceProvider())
179   Вызывает SequenceProvider->ScheduleRebuildSequenceTree()
182 Возвращает OutIndex
```

<a id="sym-844918"></a>

## UAvaSequence::RemoveChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 185 · function

```
bool UAvaSequence::RemoveChild(UAvaSequence * InChild)
```

AST · строки 185–207

```
187 Ветка препроцессора — #if WITH_EDITOR
188   Если (GUndo)
190     Вызывает Modify()
194 Объявляет — const bool bRemovedSequence = ChildAnimations.Remove(InChild) > 0;
196 Если (InChild && bRemovedSequence)
198   Вызывает InChild->SetParent(nullptr)
201 Если (IAvaSequenceProvider* SequenceProvider = GetSequenceProvider())
203   Вызывает SequenceProvider->ScheduleRebuildSequenceTree()
206 Возвращает bRemovedSequence
```

<a id="sym-844919"></a>

## UAvaSequence::RemoveAllChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 209 · function

```
void UAvaSequence::RemoveAllChildren()
```

AST · строки 209–232

```
211 Ветка препроцессора — #if WITH_EDITOR
212   Если (GUndo)
214     Вызывает Modify()
218 Перебор — for (TWeakObjectPtr<UAvaSequence> Child : ChildAnimations)
220   Если (Child.IsValid())
222     Вызывает Child->SetParent(nullptr)
226 Вызывает ChildAnimations.Empty()
228 Если (IAvaSequenceProvider* SequenceProvider = GetSequenceProvider())
230   Вызывает SequenceProvider->ScheduleRebuildSequenceTree()
```

<a id="sym-844920"></a>

## UAvaSequence::SetParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 234 · function

```
void UAvaSequence::SetParent(UAvaSequence * InParent)
```

AST · строки 234–243

```
236 Ветка препроцессора — #if WITH_EDITOR
237   Если (GUndo)
239     Вызывает Modify()
242 Записывает в ParentAnimation значение InParent
```

<a id="sym-844921"></a>

## UAvaSequence::GetParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 245 · function

```
UAvaSequence * UAvaSequence::GetParent() const
```

Возвращает результат ParentAnimation.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает ParentAnimation.Get()
```

<a id="sym-844922"></a>

## UAvaSequence::GetPreviewMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 250 · function

```
const FAvaMark * UAvaSequence::GetPreviewMark() const
```

AST · строки 250–257

```
252 Если (PreviewMarkLabel.IsEmpty())
254   Возвращает nullptr
256 Возвращает Marks.Find(PreviewMarkLabel)
```

<a id="sym-844923"></a>

## UAvaSequence::FindMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 259 · function

```
const FAvaMark * UAvaSequence::FindMark(const FMovieSceneMarkedFrame & InMarkedFrame) const
```

Возвращает результат Marks.Find с аргументами InMarkedFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает Marks.Find(InMarkedFrame)
```

<a id="sym-844924"></a>

## UAvaSequence::FindOrAddMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 264 · function

```
FAvaMark & UAvaSequence::FindOrAddMark(const FString & InMarkLabel)
```

Возвращает результат Marks.FindOrAdd с аргументами InMarkLabel. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 264–267

```
266 Возвращает Marks.FindOrAdd(InMarkLabel)
```

<a id="sym-844925"></a>

## UAvaSequence::GetMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 269 · function

```
bool UAvaSequence::GetMark(const FString & InMarkLabel,FAvaMark & OutMark) const
```

AST · строки 269–277

```
271 Если (const FAvaMark* const FoundMark = Marks.Find(InMarkLabel))
273   Записывает в OutMark значение CopyTemp(*FoundMark)
274   Возвращает true
276 Возвращает false
```

<a id="sym-844926"></a>

## UAvaSequence::SetMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 279 · function

```
bool UAvaSequence::SetMark(const FString & InMarkLabel,const FAvaMark & InMark)
```

AST · строки 279–287

```
281 Если (FAvaMark* const FoundMark = Marks.Find(InMarkLabel))
283   Вызывает FoundMark->CopyFromMark(InMark)
284   Возвращает true
286 Возвращает false
```

<a id="sym-844927"></a>

## UAvaSequence::UpdateMarkList

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 289 · function

```
void UAvaSequence::UpdateMarkList()
```

AST · строки 289–431

```
291 Если (!MovieScene)
293   Завершает вызов без значения
297 Объявляет — TMap<int32, TArray<FString>> OldMarkLabels;
300 Перебор — for (FAvaMark& Mark : Marks)
302   Перебор — for (int32 Frame : Mark.Frames)
304     Вызывает OldMarkLabels.FindOrAdd(Frame).Emplace(Mark.GetLabel())
306   Вызывает Mark.Frames.Reset()
309 Объявляет — const TArray<FMovieSceneMarkedFrame>& MarkedFrames = MovieScene->GetMarkedFrames();
311 Объявляет — TSet<FAvaMark> SeenMarks;
312 Вызывает SeenMarks.Reserve(MarkedFrames.Num())
316 Объявляет — TMap<int32, TArray<FString>> SeenMarkLabels;
317 Вызывает SeenMarkLabels.Reserve(MarkedFrames.Num())
319 Объявляет — TSet<FAvaMark> NewMarks;
321 Перебор — for (const FMovieSceneMarkedFrame& MarkedFrame : MarkedFrames)
323   Объявляет — const FAvaMark Mark(MarkedFrame);
324   Объявляет — const int32 Frame = MarkedFrame.FrameNumber.Value;
326   Вызывает SeenMarks.Add(Mark)
327   Вызывает SeenMarkLabels.FindOrAdd(Frame).Emplace(Mark.GetLabel())
330   Если (FAvaMark* const FoundMark = Marks.Find(Mark))
332     Вызывает FoundMark->Frames.Add(Frame)
336   Иначе
338     Вызывает NewMarks.Add(Mark)
343 Перебор — for (const FAvaMark& SeenMark : SeenMarks)
345   Если (FAvaMark* const NewMark = NewMarks.Find(SeenMark))
348     Вызывает check(NewMark->Frames.Num() == 1)
349     Объявляет — const int32 Frame = NewMark->Frames[0];
352     Объявляет — TArray<FString>* const OldLabels = OldMarkLabels.Find(Frame);
353     Объявляет — TArray<FString>* const NewLabels = SeenMarkLabels.Find(Frame);
358     Если (OldLabels && NewLabels && OldLabels->Num() == NewLabels->Num() && OldLabels->Num() > 0)
362       Объявляет — int32 MarkIndex = INDEX_NONE;
365       Цикл — for (int32 Index = 0; Index < OldLabels->Num(); ++Index)
367         Объявляет — const FString& MarkLabel = (*OldLabels)[Index];
368         Если (!NewLabels->Contains(MarkLabel))
370           Записывает в MarkIndex значение Index
371           Выходит из ближайшего цикла или switch — break;
375       Если (MarkIndex != INDEX_NONE)
377         Объявляет — const FString& OldLabel = (*OldLabels)[MarkIndex];
378         Объявляет — FAvaMark* Mark = Marks.Find(OldLabel);
380         Вызывает check(Mark)
384         Если (Mark->Frames.Num() == 0)
386           Вызывает Marks.Remove(OldLabel)
387           Объявляет — FSetElementId Id = Marks.Emplace(NewMark->GetLabel());
388           Записывает в Mark значение &Marks[Id]
389           Записывает в Mark->Frames значение NewMark->Frames
392           Вызывает NewMarks.Remove(*NewMark)
396         Иначе
398           Записывает в NewMark->Role значение Mark->Role
399           Записывает в NewMark->Direction значение Mark->Direction
403         Вызывает OldLabels->RemoveAt(MarkIndex)
404         Вызывает NewLabels->Remove(FString(Mark->GetLabel()))
411 Перебор — for (const FAvaMark& NewMark : NewMarks)
413   Вызывает Marks.Add(NewMark)
417 Объявляет — TSet<FAvaMark> MarkDifference = Marks.Difference(SeenMarks);
418 Перебор — for (const FAvaMark& MarkToRemove : MarkDifference)
420   Вызывает Marks.Remove(MarkToRemove)
424 Цикл — for (TSet<FAvaMark>::TIterator Iter(Marks); Iter; ++Iter)
426   Если (Iter->Frames.IsEmpty())
428     Вызывает Iter.RemoveCurrent()
```

<a id="sym-844928"></a>

## UAvaSequence::GetBoundObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 433 · function

```
TArray<UObject * > UAvaSequence::GetBoundObjects(UObject * InPlaybackContext) const
```

AST · строки 433–449

```
435 Объявляет — TArray<UObject*> OutObjects;
436 Если (!IsValid(MovieScene))
438   Возвращает OutObjects
441 Перебор — for (const FMovieSceneBinding& Binding : ((const UMovieScene*)MovieScene)->GetBindings())
443   Объявляет — TArray<UObject*, TInlineAllocator<1>> BoundObject;
444   Вызывает LocateBoundObjects(Binding.GetObjectGuid(), UE::UniversalObjectLocator::FResolveParams(InPlaybackContext), MovieSceneHelpers::CreateTransientSharedPlaybackState(InPlaybackContext, MovieScene->GetTypedOuter<UMovieSceneSequence>()), BoundObject)
445   Вызывает OutObjects.Append(BoundObject)
448 Возвращает OutObjects
```

<a id="sym-844929"></a>

## UAvaSequence::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 451 · function

```
void UAvaSequence::Initialize()
```

AST · строки 451–454

```
452 Пустое тело функции.
```

<a id="sym-844930"></a>

## UAvaSequence::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 457 · function

```
FText UAvaSequence::GetDisplayName() const
```

AST · строки 457–460

```
459 Возвращает FText::FromName(GetLabel())
```

<a id="sym-844931"></a>

## UAvaSequence::CreateDirectorInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 463 · function

```
UObject * UAvaSequence::CreateDirectorInstance(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceID InSequenceID)
```

AST · строки 463–498

```
465 Объявляет — IAvaSequenceProvider* Provider = GetSequenceProvider();
467 Объявляет — UObject* DirectorInstance = nullptr;
469 Объявляет — IMovieScenePlayer* Player = UE::MovieScene::FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState);
471 Если (Provider && Provider->CreateDirectorInstance(*this, *Player, InSequenceID, DirectorInstance))
473   Возвращает DirectorInstance
476 Объявляет — UAvaSequencePlayer* SequencePlayer = Cast<UAvaSequencePlayer>(Player->AsUObject());
478 Объявляет — UObject* DirectorOuter = SequencePlayer ? SequencePlayer : Player->GetPlaybackContext();
480 Если (DirectorClass && DirectorOuter && DirectorClass->IsChildOf<UAvaSequenceDirector>())
482   Объявляет — FName DirectorName = NAME_None;
484   Ветка препроцессора — #if WITH_EDITOR
485     Записывает в DirectorName значение MakeUniqueObjectName(DirectorOuter, DirectorClass, *(GetName() + TEXT("_Director")))
488   Объявляет — UAvaSequenceDirector* NewDirector = NewObject<UAvaSequenceDirector>(DirectorOuter, DirectorClass, DirectorName, RF_Transient);
489   Записывает в NewDirector->Player значение nullptr
490   Записывает в NewDirector->MovieScenePlayerIndex значение Player->GetUniqueIndex()
491   Записывает в NewDirector->SubSequenceID значение InSequenceID.GetInternalValue()
492   Вызывает NewDirector->Initialize(*Player, GetSequenceProvider())
493   Вызывает NewDirector->OnCreated()
494   Возвращает NewDirector
497 Возвращает nullptr
```

<a id="sym-844932"></a>

## UAvaSequence::CanPossessObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 500 · function

```
bool UAvaSequence::CanPossessObject(UObject & InObject,UObject * InPlaybackContext) const
```

AST · строки 500–506

```
503 Возвращает Super::CanPossessObject(InObject, InPlaybackContext) || InObject.IsA<AActor>() || InObject.GetTypedOuter<AActor>()
```

<a id="sym-844933"></a>

## UAvaSequence::GetParentObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 508 · function

```
UObject * UAvaSequence::GetParentObject(UObject * InObject) const
```

AST · строки 508–518

```
510 Если (UObject* ParentObject = Super::GetParentObject(InObject))
512   Возвращает ParentObject
515 Возвращает InObject ? InObject->GetTypedOuter<AActor>() : nullptr
```

<a id="sym-844934"></a>

## UAvaSequence::CanAnimateObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 520 · function

```
bool UAvaSequence::CanAnimateObject(UObject & InObject) const
```

AST · строки 520–523

```
522 Возвращает Super::CanAnimateObject(InObject) || InObject.GetTypedOuter<AActor>()
```

<a id="sym-844935"></a>

## UAvaSequence::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 525 · function

```
void UAvaSequence::Serialize(FArchive & Ar)
```

AST · строки 525–529

```
527 Вызывает Ar.UsingCustomVersion(FAvaSequenceVersion::GUID)
528 Вызывает Super::Serialize(Ar)
```

<a id="sym-844936"></a>

## UAvaSequence::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 531 · function

```
void UAvaSequence::PostLoad()
```

AST · строки 531–535

```
533 Вызывает Super::PostLoad()
534 Вызывает UpdateMarkList()
```

<a id="sym-844937"></a>

## UAvaSequence::PostEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 538 · function

```
void UAvaSequence::PostEditUndo()
```

AST · строки 538–542

```
540 Вызывает Super::PostEditUndo()
541 Вызывает OnSequenceEditUndoDelegate.Broadcast(this)
```

<a id="sym-844938"></a>

## UAvaSequence::OnObjectTransacted

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 544 · function

```
void UAvaSequence::OnObjectTransacted(UObject * InObject,const FTransactionObjectEvent & InTransactionEvent)
```

AST · строки 544–550

```
546 Если (MovieScene == InObject)
548   Вызывает UpdateMarkList()
```

<a id="sym-844939"></a>

## UAvaSequence::UpdateBindings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 553 · function

```
int32 UAvaSequence::UpdateBindings(const FTopLevelAssetPath * InOldContext,const FTopLevelAssetPath & InNewContext)
```

AST · строки 553–618

```
555 Если (!MovieScene)
557   Возвращает 0
560 Объявляет — FProperty* BindingsProperty = UE::AvaCore::GetProperty<UAvaSequence>(GET_MEMBER_NAME_CHECKED(UAvaSequence, BindingReferences));
561 Объявляет — FProperty* ExternalPathProperty = UE::AvaCore::GetProperty<FLevelSequenceBindingReference>(TEXT("ExternalObjectPath"));
562 Объявляет — FMapProperty* BindingMapProperty = UE::AvaCore::GetProperty<FLevelSequenceBindingReferences, FMapProperty>(TEXT("BindingIdToReferences"));
564 Если (!BindingsProperty || !BindingMapProperty || !ExternalPathProperty)
566   Возвращает 0
569 Объявляет — uint8* BindingReferencesAddress = BindingsProperty->ContainerPtrToValuePtr<uint8>(this);
570 Объявляет — uint8* BindingReferenceMapAddress = BindingMapProperty->ContainerPtrToValuePtr<uint8>(BindingReferencesAddress);
572 Объявляет — FScriptMapHelper BindingMapHelper(BindingMapProperty, BindingReferenceMapAddress);
574 Объявляет — int32 BindingsUpdatedCount = 0;
576 Цикл — for (int32 ElementIndex = 0; ElementIndex < BindingMapHelper.GetMaxIndex(); ++ElementIndex)
578   Если (!BindingMapHelper.IsValidIndex(ElementIndex))
580     Переходит к следующей итерации — continue;
584   Объявляет — FGuid* BindingId = reinterpret_cast<FGuid*>(BindingMapHelper.GetKeyPtr(ElementIndex));
585   Если (BindingId && AreParentContextsSignificant())
587     Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(*BindingId);
588     Если (Possessable && Possessable->GetParent().IsValid())
590       Переходит к следующей итерации — continue;
594   Объявляет — FLevelSequenceBindingReferenceArray* BindingReferenceArray = reinterpret_cast<FLevelSequenceBindingReferenceArray*>(BindingMapHelper.GetValuePtr(ElementIndex));
595   Если (!BindingReferenceArray)
597     Переходит к следующей итерации — continue;
600   Перебор — for (FLevelSequenceBindingReference& Reference : BindingReferenceArray->References)
602     Объявляет — FSoftObjectPath* ExternalPathAddress = ExternalPathProperty->ContainerPtrToValuePtr<FSoftObjectPath>(&Reference);
603     Если (!ExternalPathAddress)
605       Переходит к следующей итерации — continue;
609     Если (!InOldContext || *InOldContext == ExternalPathAddress->GetAssetPath())
611       Вызывает ExternalPathAddress->SetPath(InNewContext, ExternalPathAddress->GetSubPathString())
612       Операция — ++BindingsUpdatedCount
617 Возвращает BindingsUpdatedCount
```

<a id="sym-844940"></a>

## UAvaSequence::FindObjectsFromGuid

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 620 · function

```
TArrayView<TWeakObjectPtr<>> UAvaSequence::FindObjectsFromGuid(const FGuid & InGuid)
```

AST · строки 620–637

```
622 Объявляет — using namespace UE::MovieScene;
624 Если (!InGuid.IsValid())
626   Возвращает TArrayView<TWeakObjectPtr<>>()
629 Объявляет — FSharedPlaybackStateCreateParams CreateParams;
630 Объявляет — TSharedRef<FSharedPlaybackState> TransientPlaybackState = MakeShared<FSharedPlaybackState>(*this, CreateParams);
632 Объявляет — FMovieSceneEvaluationState State;
633 Вызывает TransientPlaybackState->AddCapabilityRaw(&State)
634 Вызывает State.AssignSequence(MovieSceneSequenceID::Root, *this, TransientPlaybackState)
636 Возвращает State.FindBoundObjects(InGuid, MovieSceneSequenceID::Root, TransientPlaybackState)
```

<a id="sym-844941"></a>

## UAvaSequence::FindGuidFromObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 639 · function

```
FGuid UAvaSequence::FindGuidFromObject(UObject * InObject)
```

AST · строки 639–656

```
641 Объявляет — using namespace UE::MovieScene;
643 Если (!InObject)
645   Возвращает FGuid()
648 Объявляет — FSharedPlaybackStateCreateParams CreateParams;
649 Объявляет — TSharedRef<FSharedPlaybackState> TransientPlaybackState = MakeShared<FSharedPlaybackState>(*this, CreateParams);
651 Объявляет — FMovieSceneEvaluationState State;
652 Вызывает TransientPlaybackState->AddCapabilityRaw(&State)
653 Вызывает State.AssignSequence(MovieSceneSequenceID::Root, *this, TransientPlaybackState)
655 Возвращает State.FindObjectId(*InObject, MovieSceneSequenceID::Root, TransientPlaybackState)
```

<a id="sym-844942"></a>

## UAvaSequence::OnOuterWorldRenamed

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 659 · function

```
void UAvaSequence::OnOuterWorldRenamed(UObject * InNewOuter)
```

AST · строки 659–665

```
661 Если (DirectorBlueprint)
663   Вызывает DirectorBlueprint->Rename(*GetDirectorBlueprintName(), InNewOuter, REN_DontCreateRedirectors)
```

<a id="sym-844943"></a>

## UAvaSequence::Cleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 668 · function

```
void UAvaSequence::Cleanup()
```

AST · строки 668–677

```
670 Ветка препроцессора — #if WITH_EDITOR
671   Если (DirectorBlueprint)
673     Объявляет — FBlueprintActionDatabase& BlueprintActionDatabase = FBlueprintActionDatabase::Get();
674     Вызывает BlueprintActionDatabase.ClearAssetActions(DirectorBlueprint.Get())
```

<a id="sym-844944"></a>

## UAvaSequence::OnWorldCleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequence.cpp, строка 679 · function

```
void UAvaSequence::OnWorldCleanup(UWorld * InWorld,bool bInSessionEnded,bool bInCleanupResources)
```

AST · строки 679–714

```
682 Если (GetTypedOuter<UWorld>() != InWorld)
684   Завершает вызов без значения
687 Если (!bInCleanupResources)
689   Завершает вызов без значения
692 Объявляет — auto CleanupObject = []<typename T>(TObjectPtr<T>& InOutObject) { if (!InOutObject) { return; } FName ObjectName = MakeUniqueObjectName(GetTransientPackage() , InOutObject->GetClass() , FName(*FString::Printf(TEXT("%s_Trashed"), *InOutObject->GetName()))); InOutObject->Rename(*ObjectName.ToString() , GetTransientPackage() , REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty); };
708 Вызывает Cleanup()
710 Ветка препроцессора — #if WITH_EDITORONLY_DATA
711   Вызывает CleanupObject(DirectorBlueprint)
713 Вызывает CleanupObject(DirectorClass)
```

<a id="sym-844945"></a>

## AAvaSequenceActor::AAvaSequenceActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceActor.cpp, строка 8 · function

```
AAvaSequenceActor::AAvaSequenceActor(const FObjectInitializer & InObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(InObjectInitializer.SetDefaultSubobjectClass(TEXT("AnimationPlayer"), UAvaSequencePlayer::StaticClass()))
10 Пустое тело функции.
```

<a id="sym-844946"></a>

## AAvaSequenceActor::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceActor.cpp, строка 13 · function

```
void AAvaSequenceActor::Initialize(UAvaSequence * InSequence)
```

AST · строки 13–20

```
15 Если (ensure(!GetSequencePlayer()->IsPlaying()))
17   Записывает в LevelSequenceAsset значение InSequence
18   Вызывает InitSequencePlayer(InSequence)
```

<a id="sym-844947"></a>

## AAvaSequenceActor::PostInitializeComponents

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceActor.cpp, строка 22 · function

```
void AAvaSequenceActor::PostInitializeComponents()
```

AST · строки 22–26

```
24 Вызывает Super::PostInitializeComponents()
25 Вызывает InitSequencePlayer(Cast<UAvaSequence>(LevelSequenceAsset))
```

<a id="sym-844948"></a>

## AAvaSequenceActor::InitSequencePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceActor.cpp, строка 28 · function

```
void AAvaSequenceActor::InitSequencePlayer(UAvaSequence * InSequence)
```

AST · строки 28–60

```
30 Если (!InSequence)
32   Завершает вызов без значения
35 Объявляет — ULevel* Level = GetLevel();
36 Если (!Level)
38   Завершает вызов без значения
41 Объявляет — UAvaSequencePlayer* Player = Cast<UAvaSequencePlayer>(GetSequencePlayer());
42 Если (!Player)
44   Завершает вызов без значения
47 Объявляет — UAvaSequenceSubsystem* SequenceSubsystem = UAvaSequenceSubsystem::Get(this);
48 Если (!SequenceSubsystem)
50   Завершает вызов без значения
53 Объявляет — IAvaSequencePlaybackObject* PlaybackObject = SequenceSubsystem->FindPlaybackObject(Level);
54 Если (!PlaybackObject)
56   Завершает вызов без значения
59 Вызывает Player->InitSequence(InSequence, PlaybackObject, Level, CameraSettings)
```

<a id="sym-844949"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaSequenceController,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-844950"></a>

## UE::Ava::Private::GetFrameTimeAsDisplayDecimal

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 18 · function

```
double UE::Ava::Private::GetFrameTimeAsDisplayDecimal(UMovieScene & InMovieScene,const FFrameTime & InTickTime)
```

AST · строки 18–21

```
20 Возвращает ConvertFrameTime(InTickTime, InMovieScene.GetTickResolution(), InMovieScene.GetDisplayRate()).AsDecimal()
```

<a id="sym-844951"></a>

## FAvaSequenceControllerTickScope::FAvaSequenceControllerTickScope

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 34 · function

```
FAvaSequenceControllerTickScope::FAvaSequenceControllerTickScope(UAvaSequence & InSequence)
```

AST · строки 34–40

```
35 Инициализирует — : Sequence(InSequence)
37 Вызывает UE_CLOGF(FAvaSequenceControllerTickScope::IsLoggingEnabled(), LogAvaSequenceController, Log , "----- %ls Begin Sequence Controller Tick" , *Sequence.GetName())
```

<a id="sym-844952"></a>

## FAvaSequenceControllerTickScope::~FAvaSequenceControllerTickScope

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 42 · function

```
FAvaSequenceControllerTickScope::~FAvaSequenceControllerTickScope()
```

AST · строки 42–47

```
44 Вызывает UE_CLOGF(FAvaSequenceControllerTickScope::IsLoggingEnabled(), LogAvaSequenceController, Log , "----- %ls End Sequence Controller Tick\n" , *Sequence.GetName())
```

<a id="sym-844953"></a>

## FAvaSequenceControllerTickScope::IsLoggingEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 49 · function

```
bool FAvaSequenceControllerTickScope::IsLoggingEnabled()
```

AST · строки 49–56

```
51 Ветка препроцессора — #if !NO_LOGGING
52   Возвращает UE::Ava::Private::bAvaLogMarkedFrames
53   Ветка препроцессора — #else
54     Возвращает false
```

<a id="sym-844954"></a>

## FAvaSequenceController::FAvaSequenceController

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 62 · function

```
FAvaSequenceController::FAvaSequenceController(UAvaSequence & InSequence,IAvaSequencePlaybackObject * InPlaybackObject)
```

AST · строки 62–74

```
63 Инициализирует — : PlaybackContext(MakeShared<FAvaSequencePlaybackContext>(InSequence, InPlaybackObject)) , PlaybackStatus(EMovieScenePlayerStatus::Stopped) , SequenceWeak(&InSequence) , PlayDirection(EPlayDirection::Forwards)
68 Вызывает MarkRoleHandler.RegisterRole<FAvaMarkRole_Stop>()
69 Вызывает MarkRoleHandler.RegisterRole<FAvaMarkRole_Pause>()
70 Вызывает MarkRoleHandler.RegisterRole<FAvaMarkRole_Jump>()
71 Вызывает MarkRoleHandler.RegisterRole<FAvaMarkRole_Reverse>()
73 Вызывает InSequence.GetOnTreeNodeUpdated().AddRaw(this, &FAvaSequenceController::OnTreeNodeCleanup)
```

<a id="sym-844955"></a>

## FAvaSequenceController::~FAvaSequenceController

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 76 · function

```
FAvaSequenceController::~FAvaSequenceController()
```

AST · строки 76–82

```
78 Если (UAvaSequence* const Sequence = SequenceWeak.Get(/*bEvenIfPendingKill*/true))
80   Вызывает Sequence->GetOnTreeNodeUpdated().RemoveAll(this)
```

<a id="sym-844956"></a>

## FAvaSequenceController::SetTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 84 · function

```
void FAvaSequenceController::SetTime(const FFrameTime & InNewTime,bool bInResetState)
```

AST · строки 84–93

```
86 Записывает в CurrentFrame значение InNewTime
87 Записывает в PreviousFrame значение InNewTime
89 Если (bInResetState)
91   Вызывает ResetState()
```

<a id="sym-844957"></a>

## FAvaSequenceController::ResetState

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 95 · function

```
void FAvaSequenceController::ResetState()
```

AST · строки 95–100

```
97 Вызывает PlaybackContext->RequestRefreshChildren()
98 Вызывает MarkRoleHandler.ResetMarkStates()
99 Вызывает MarkFramesProcessed.Reset()
```

<a id="sym-844958"></a>

## FAvaSequenceController::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 102 · function

```
void FAvaSequenceController::Tick(const FAvaSequencePlayerVariant & InPlayerVariant,const FFrameTime & InDeltaFrameTime,float InDeltaSeconds)
```

AST · строки 102–213

```
104 Если (!SequenceWeak.IsValid())
106   Завершает вызов без значения
109 Объявляет — UAvaSequence& Sequence = *SequenceWeak;
110 Если (!Sequence.GetMovieScene())
112   Завершает вызов без значения
115 Объявляет — UMovieScene& MovieScene = *Sequence.GetMovieScene();
117 Вызывает PlaybackContext->GetTicker().Tick(InDeltaSeconds)
118 Вызывает PlaybackContext->Resolve(InPlayerVariant, InDeltaFrameTime)
121 Объявляет — const EMovieScenePlayerStatus::Type PreviousPlaybackStatus = PlaybackStatus;
122 Записывает в PlaybackStatus значение PlaybackContext->GetPlaybackStatus()
126 Если (PlaybackStatus != EMovieScenePlayerStatus::Playing && PreviousPlaybackStatus != EMovieScenePlayerStatus::Playing)
128   Завершает вызов без значения
131 Объявляет — FAvaSequenceControllerTickScope TickScope(Sequence);
133 Вызывает UpdatePlayers()
134 Вызывает UpdatePlaybackVariables()
136 Вызывает UE_CLOGF(FAvaSequenceControllerTickScope::IsLoggingEnabled(), LogAvaSequenceController, Log , "Previous Frame: %f ---  Current Frame: %f" , UE::Ava::Private::GetFrameTimeAsDisplayDecimal(MovieScene, PreviousFrame) , UE::Ava::Private::GetFrameTimeAsDisplayDecimal(MovieScene, CurrentFrame))
141 Вызывает SortMarks(MovieScene)
143 Объявляет — TArray<const FMovieSceneMarkedFrame*> IntersectedMarks = FindIntersectedMarks(MovieScene);
144 Если (IntersectedMarks.IsEmpty())
146   Если (PlaybackStatus == EMovieScenePlayerStatus::Playing)
148     Вызывает MarkFramesProcessed.Reset()
150   Завершает вызов без значения
154 Если (PlayDirection == EPlayDirection::Backwards)
156   Вызывает Algo::Reverse(IntersectedMarks)
160 Перебор — for (const FMovieSceneMarkedFrame* const Mark : IntersectedMarks)
162   Если (!ensure(Mark))
164     Переходит к следующей итерации — continue;
168   Если (MarkFramesProcessed.Contains(Mark->FrameNumber))
170     Вызывает UE_CLOGF(FAvaSequenceControllerTickScope::IsLoggingEnabled(), LogAvaSequenceController, Log , "Mark [%ls] has already been processed" , *GetMarkAsString(MovieScene, *Mark))
173     Переходит к следующей итерации — continue;
177   Если (IsMarkValid(*Mark, Sequence))
179     Объявляет — const EAvaMarkRoleReply RoleReply = ExecuteMark(*Mark, Sequence);
183     Если (RoleReply == EAvaMarkRoleReply::Executed)
185       Вызывает UE_CLOGF(FAvaSequenceControllerTickScope::IsLoggingEnabled(), LogAvaSequenceController, Log , "Executed Mark [%ls] with Role [%ls]" , *GetMarkAsString(MovieScene, *Mark) , *GetMarkRoleAsString(Sequence, *Mark))
190       Вызывает MarkFramesProcessed.Add(Mark->FrameNumber)
194       Записывает в CurrentFrame значение Mark->FrameNumber
195       Выходит из ближайшего цикла или switch — break;
197     Иначе
199       Вызывает UE_CLOGF(FAvaSequenceControllerTickScope::IsLoggingEnabled(), LogAvaSequenceController, Log , "Could not Execute Mark [%ls] with Role [%ls], as it had invalid parameters" , *GetMarkAsString(MovieScene, *Mark) , *GetMarkRoleAsString(Sequence, *Mark))
205   Иначе
207     Вызывает UE_CLOGF(FAvaSequenceControllerTickScope::IsLoggingEnabled(), LogAvaSequenceController, Log , "Skipped Mark [%ls] with Role [%ls], as it did not satisfy the appropriate conditions" , *GetMarkAsString(MovieScene, *Mark) , *GetMarkRoleAsString(Sequence, *Mark))
```

<a id="sym-844959"></a>

## FAvaSequenceController::GetMarkRoleAsString

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 215 · function

```
FString FAvaSequenceController::GetMarkRoleAsString(const UAvaSequence & InSequence,const FMovieSceneMarkedFrame & InMark) const
```

AST · строки 215–223

```
217 Если (const FAvaMark* const FoundMark = InSequence.GetMarks().Find(InMark))
219   Возвращает UEnum::GetValueAsString(FoundMark->Role)
221 Объявляет — static const FString InvalidText(TEXT("(no role found)"));
222 Возвращает InvalidText
```

<a id="sym-844960"></a>

## FAvaSequenceController::GetMarkAsString

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 225 · function

```
FString FAvaSequenceController::GetMarkAsString(UMovieScene & InMovieScene,const FMovieSceneMarkedFrame & InMark) const
```

AST · строки 225–232

```
227 Объявляет — const double DisplayFrame = UE::Ava::Private::GetFrameTimeAsDisplayDecimal(InMovieScene, InMark.FrameNumber);
229 Возвращает InMark.Label + TEXT(" @ ") + FString::SanitizeFloat(DisplayFrame)
```

<a id="sym-844961"></a>

## FAvaSequenceController::GetPlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 234 · function

```
TSharedRef<IAvaSequencePlaybackContext> FAvaSequenceController::GetPlaybackContext() const
```

AST · строки 234–237

```
236 Возвращает PlaybackContext
```

<a id="sym-844962"></a>

## FAvaSequenceController::OnTreeNodeCleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 239 · function

```
void FAvaSequenceController::OnTreeNodeCleanup()
```

Передаёт управление PlaybackContext->RequestRefreshChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает PlaybackContext->RequestRefreshChildren()
```

<a id="sym-844963"></a>

## FAvaSequenceController::UpdatePlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 244 · function

```
void FAvaSequenceController::UpdatePlayers()
```

AST · строки 244–258

```
246 Объявляет — const IMovieScenePlayer* const PreviousPlayer = LastPlayer;
247 Объявляет — const IMovieScenePlayer* const CurrentPlayer = PlaybackContext->GetPlayer();
249 Записывает в LastPlayer значение CurrentPlayer
252 Если (CurrentPlayer != PreviousPlayer)
254   Вызывает UE_CLOGF(FAvaSequenceControllerTickScope::IsLoggingEnabled(), LogAvaSequenceController, Log , "Sequence changed Movie Scene Players. Resetting Mark States.")
256   Вызывает ResetState()
```

<a id="sym-844964"></a>

## FAvaSequenceController::UpdatePlaybackVariables

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 260 · function

```
void FAvaSequenceController::UpdatePlaybackVariables()
```

AST · строки 260–286

```
262 Записывает в PlayDirection значение PlaybackContext->IsPlayingForwards() ? EPlayDirection::Forwards : EPlayDirection::Backwards
266 Объявляет — const FFrameTime LastFrameTime = PlaybackContext->GetGlobalTime();
269 Объявляет — const FFrameTime DeltaFrameTime = PlaybackStatus == EMovieScenePlayerStatus::Playing ? PlaybackContext->GetDeltaFrameTime() : FFrameTime(0);
273 Если (TOptional<FFrameTime> JumpedFrame = PlaybackContext->GetLastJumpedFrame())
275   Записывает в PreviousFrame значение *JumpedFrame
276   Записывает в CurrentFrame значение LastFrameTime + DeltaFrameTime
279   Вызывает MarkFramesProcessed.Reset()
281 Иначе
283   Записывает в PreviousFrame значение MoveTemp(CurrentFrame)
284   Записывает в CurrentFrame значение LastFrameTime + DeltaFrameTime
```

<a id="sym-844965"></a>

## FAvaSequenceController::SortMarks

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 288 · function

```
void FAvaSequenceController::SortMarks(UMovieScene & InMovieScene)
```

AST · строки 288–316

```
290 Объявляет — const TArray<FMovieSceneMarkedFrame>& MarkedFrames = InMovieScene.GetMarkedFrames();
291 Если (MarkedFrames.IsEmpty())
293   Завершает вызов без значения
296 Объявляет — const FFrameNumber* PreviousFrameNumber = nullptr;
298 Объявляет — bool bRequiresSorting = false;
300 Перебор — for (const FMovieSceneMarkedFrame& MarkedFrame : InMovieScene.GetMarkedFrames())
302   Если (PreviousFrameNumber && *PreviousFrameNumber > MarkedFrame.FrameNumber)
304     Записывает в bRequiresSorting значение true
305     Выходит из ближайшего цикла или switch — break;
307   Записывает в PreviousFrameNumber значение &MarkedFrame.FrameNumber
310 Если (bRequiresSorting)
312   Вызывает UE_CLOGF(FAvaSequenceControllerTickScope::IsLoggingEnabled(), LogAvaSequenceController, Log , "Unsorted Marks found. Sorting.")
314   Вызывает InMovieScene.SortMarkedFrames()
```

<a id="sym-844966"></a>

## FAvaSequenceController::FindIntersectedMarks

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 318 · function

```
TArray<const FMovieSceneMarkedFrame * > FAvaSequenceController::FindIntersectedMarks(UMovieScene & InMovieScene)
```

AST · строки 318–358

```
320 Объявляет — TArray<const FMovieSceneMarkedFrame*> IntersectedMarks;
322 Объявляет — const FFrameTime LowerBound = (PlayDirection == EPlayDirection::Forwards ? PreviousFrame : CurrentFrame);
323 Объявляет — const FFrameTime UpperBound = (PlayDirection == EPlayDirection::Forwards ? CurrentFrame : PreviousFrame);
326 Перебор — for (const FMovieSceneMarkedFrame& MarkedFrame : InMovieScene.GetMarkedFrames())
328   Если (FMath::IsWithinInclusive(MarkedFrame.FrameNumber, LowerBound, UpperBound))
330     Вызывает IntersectedMarks.Add(&MarkedFrame)
334 Если (FAvaSequenceControllerTickScope::IsLoggingEnabled())
336   Если (IntersectedMarks.IsEmpty())
338     Вызывает UE_LOGF(LogAvaSequenceController, Log, "No Marks between %f and %f" , UE::Ava::Private::GetFrameTimeAsDisplayDecimal(InMovieScene, LowerBound) , UE::Ava::Private::GetFrameTimeAsDisplayDecimal(InMovieScene, UpperBound))
342   Иначе
344     Объявляет — FString MarkList;
345     Перебор — for (const FMovieSceneMarkedFrame* const Mark : IntersectedMarks)
347       Обновляет MarkList операцией += с GetMarkAsString(InMovieScene, *Mark) + TEXT(", ")
349     Вызывает UE_LOGF(LogAvaSequenceController, Log, "%d Marks between %f and %f --- [ %ls ]" , IntersectedMarks.Num() , UE::Ava::Private::GetFrameTimeAsDisplayDecimal(InMovieScene, LowerBound) , UE::Ava::Private::GetFrameTimeAsDisplayDecimal(InMovieScene, UpperBound) , *MarkList)
357 Возвращает IntersectedMarks
```

<a id="sym-844967"></a>

## FAvaSequenceController::IsMarkValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 360 · function

```
bool FAvaSequenceController::IsMarkValid(const FMovieSceneMarkedFrame & InMarkedFrame,const UAvaSequence & InSequence) const
```

AST · строки 360–367

```
362 Если (const FAvaMark* const Mark = InSequence.FindMark(InMarkedFrame))
364   Возвращает MarkRoleHandler.IsMarkValid(*Mark, InMarkedFrame.FrameNumber, PlayDirection)
366 Возвращает false
```

<a id="sym-844968"></a>

## FAvaSequenceController::ExecuteMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.cpp, строка 369 · function

```
EAvaMarkRoleReply FAvaSequenceController::ExecuteMark(const FMovieSceneMarkedFrame & InMarkedFrame,const UAvaSequence & InSequence)
```

AST · строки 369–373

```
371 Вызывает PlaybackContext->UpdateMarkedFrame(InMarkedFrame)
372 Возвращает MarkRoleHandler.ExecuteRole(PlaybackContext)
```

<a id="sym-844969"></a>

## FAvaSequenceController::FAvaSequenceController

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.h, строка 28 · prototype

```
FAvaSequenceController::FAvaSequenceController(UAvaSequence & InSequence,IAvaSequencePlaybackObject * InPlaybackObject)
```

[Разбор связанной реализации](symbols-0845.md#sym-844954)

<a id="sym-844970"></a>

## FAvaSequenceController::SetTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.h, строка 33 · prototype

```
void FAvaSequenceController::SetTime(const FFrameTime & InNewTime,bool bInResetState)
```

[Разбор связанной реализации](symbols-0845.md#sym-844956)

Комментарий исходника

```
~ Begin IAvaSequenceController
```

<a id="sym-844971"></a>

## FAvaSequenceController::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.h, строка 34 · prototype

```
void FAvaSequenceController::Tick(const FAvaSequencePlayerVariant & InPlayerVariant,const FFrameTime & InDeltaFrameTime,float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0845.md#sym-844958)

<a id="sym-844972"></a>

## FAvaSequenceController::GetSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.h, строка 35 · function

```
UAvaSequence * FAvaSequenceController::GetSequence() const
```

Возвращает результат SequenceWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает SequenceWeak.Get()
```

<a id="sym-844973"></a>

## FAvaSequenceController::GetPlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.h, строка 36 · prototype

```
TSharedRef<IAvaSequencePlaybackContext> FAvaSequenceController::GetPlaybackContext() const
```

[Разбор связанной реализации](symbols-0845.md#sym-844961)

<a id="sym-844974"></a>

## FAvaSequenceController::GetMarkRoleAsString

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.h, строка 40 · prototype

```
FString FAvaSequenceController::GetMarkRoleAsString(const UAvaSequence & InSequence,const FMovieSceneMarkedFrame & InMark) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844959)

<a id="sym-844975"></a>

## FAvaSequenceController::GetMarkAsString

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.h, строка 42 · prototype

```
FString FAvaSequenceController::GetMarkAsString(UMovieScene & InMovieScene,const FMovieSceneMarkedFrame & InMark) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844960)

<a id="sym-844976"></a>

## FAvaSequenceController::OnTreeNodeCleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.h, строка 44 · prototype

```
void FAvaSequenceController::OnTreeNodeCleanup()
```

[Разбор связанной реализации](symbols-0845.md#sym-844962)

<a id="sym-844977"></a>

## FAvaSequenceController::ResetState

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.h, строка 46 · prototype

```
void FAvaSequenceController::ResetState()
```

[Разбор связанной реализации](symbols-0845.md#sym-844957)

<a id="sym-844978"></a>

## FAvaSequenceController::UpdatePlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.h, строка 48 · prototype

```
void FAvaSequenceController::UpdatePlayers()
```

[Разбор связанной реализации](symbols-0845.md#sym-844963)

<a id="sym-844979"></a>

## FAvaSequenceController::UpdatePlaybackVariables

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.h, строка 51 · prototype

```
void FAvaSequenceController::UpdatePlaybackVariables()
```

[Разбор связанной реализации](symbols-0845.md#sym-844964)

Комментарий исходника

```
Updates Current Frame, returning the Old Current Frame
```

<a id="sym-844980"></a>

## FAvaSequenceController::SortMarks

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.h, строка 53 · prototype

```
void FAvaSequenceController::SortMarks(UMovieScene & InMovieScene)
```

[Разбор связанной реализации](symbols-0845.md#sym-844965)

<a id="sym-844981"></a>

## FAvaSequenceController::FindIntersectedMarks

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.h, строка 55 · prototype

```
TArray<const FMovieSceneMarkedFrame * > FAvaSequenceController::FindIntersectedMarks(UMovieScene & InMovieScene)
```

[Разбор связанной реализации](symbols-0845.md#sym-844966)

<a id="sym-844982"></a>

## FAvaSequenceController::IsMarkValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.h, строка 57 · prototype

```
bool FAvaSequenceController::IsMarkValid(const FMovieSceneMarkedFrame & InMarkedFrame,const UAvaSequence & InSequence) const
```

[Разбор связанной реализации](symbols-0845.md#sym-844967)

<a id="sym-844983"></a>

## FAvaSequenceController::ExecuteMark

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceController.h, строка 59 · prototype

```
EAvaMarkRoleReply FAvaSequenceController::ExecuteMark(const FMovieSceneMarkedFrame & InMarkedFrame,const UAvaSequence & InSequence)
```

[Разбор связанной реализации](symbols-0845.md#sym-844968)

<a id="sym-844984"></a>

## UAvaSequenceLibrary::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceLibrary.cpp, строка 10 · function

```
TScriptInterface<IAvaSequencePlaybackObject> UAvaSequenceLibrary::GetPlaybackObject(const UObject * InWorldContextObject)
```

AST · строки 10–46

```
12 Если (!InWorldContextObject || !GEngine)
14   Возвращает nullptr
17 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(InWorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
18 Если (!World)
20   Возвращает nullptr
23 Объявляет — UAvaSequenceSubsystem* SequenceSubsystem = World->GetSubsystem<UAvaSequenceSubsystem>();
24 Если (!SequenceSubsystem)
26   Возвращает nullptr
29 Объявляет — ULevel* Level = InWorldContextObject->GetTypedOuter<ULevel>();
30 Если (!Level)
32   Записывает в Level значение World->PersistentLevel
33   Если (!Level)
35     Возвращает nullptr
39 Объявляет — IAvaSequencePlaybackObject* PlaybackObject = SequenceSubsystem->FindPlaybackObject(Level);
40 Если (!PlaybackObject)
42   Возвращает nullptr
45 Возвращает TScriptInterface<IAvaSequencePlaybackObject>(PlaybackObject->ToUObject())
```

<a id="sym-844985"></a>

## UAvaSequenceLibrary::MakeSingleFramePlaySettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceLibrary.cpp, строка 48 · function

```
FAvaSequencePlayParams UAvaSequenceLibrary::MakeSingleFramePlaySettings(const FAvaSequenceTime & InTargetTime,EAvaSequencePlayMode InPlayMode)
```

AST · строки 48–59

```
50 Объявляет — FAvaSequencePlayParams PlaySettings;
54 Записывает в PlaySettings.Start значение FAvaSequenceTime(TNumericLimits<double>::Max())
55 Записывает в PlaySettings.End значение InTargetTime
56 Записывает в PlaySettings.PlayMode значение InPlayMode
58 Возвращает PlaySettings
```

<a id="sym-844986"></a>

## FAvaSequenceName::SerializeFromMismatchedTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequenceName.cpp, строка 5 · function

```
bool FAvaSequenceName::SerializeFromMismatchedTag(const FPropertyTag & InPropertyTag,FStructuredArchive::FSlot InSlot)
```

AST · строки 5–13

```
7 Если (InPropertyTag.GetType().GetName() == NAME_NameProperty)
9   Операция — InSlot << Name
10   Возвращает true
12 Возвращает false
```

<a id="sym-844987"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaSequencePlayback,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-844988"></a>

## AAvaSequencePlaybackActor::AAvaSequencePlaybackActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 14 · function

```
AAvaSequencePlaybackActor::AAvaSequencePlaybackActor()
```

AST · строки 14–23

```
17 Записывает в PrimaryActorTick.TickInterval значение 0.f
18 Записывает в PrimaryActorTick.bTickEvenWhenPaused значение true
20 Записывает в OnSequenceFinishedDelegate значение UAvaSequencePlayer::OnSequenceFinished().AddUObject(this, &AAvaSequencePlaybackActor::OnSequenceFinished)
22 Записывает в OnWorldCleanupDelegate значение FWorldDelegates::OnWorldCleanup.AddUObject(this, &AAvaSequencePlaybackActor::OnWorldCleanup)
```

<a id="sym-844989"></a>

## AAvaSequencePlaybackActor::SetSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 25 · function

```
void AAvaSequencePlaybackActor::SetSequenceProvider(IAvaSequenceProvider & InSequenceProvider)
```

AST · строки 25–29

```
27 Вызывает SequenceProvider.SetObject(InSequenceProvider.ToUObject())
28 Вызывает SequenceProvider.SetInterface(&InSequenceProvider)
```

<a id="sym-844990"></a>

## AAvaSequencePlaybackActor::CleanupPlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 31 · function

```
void AAvaSequencePlaybackActor::CleanupPlayers()
```

AST · строки 31–52

```
36 Объявляет — TSet<TObjectPtr<UAvaSequencePlayer>> SequencePlayers;
37 Вызывает SequencePlayers.Reserve(StoppedSequencePlayers.Num() + ActiveSequencePlayers.Num())
39 Вызывает SequencePlayers.Append(MoveTemp(StoppedSequencePlayers))
40 Вызывает SequencePlayers.Append(MoveTemp(ActiveSequencePlayers))
42 Вызывает StoppedSequencePlayers.Reset()
43 Вызывает ActiveSequencePlayers.Reset()
45 Перебор — for (UAvaSequencePlayer* Player : SequencePlayers)
47   Если (Player)
49     Вызывает Player->Cleanup()
```

<a id="sym-844991"></a>

## AAvaSequencePlaybackActor::PlaySequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 54 · function

```
UAvaSequencePlayer * AAvaSequencePlaybackActor::PlaySequence(UAvaSequence * InSequence,const FAvaSequencePlayParams & InPlaySettings)
```

AST · строки 54–81

```
56 Если (!IsValid(InSequence))
58   Возвращает nullptr
61 Если (UAvaSequencePlayer* const Player = GetOrAddSequencePlayer(InSequence))
63   Вызывает Player->SetPlaySettings(InPlaySettings)
64   Вызывает Player->PlaySequence()
66   Вызывает UE_LOGF(LogAvaSequencePlayback, Verbose , "Playing Sequence '%ls' ('%ls') with Player '%ls'" , *InSequence->GetLabel().ToString() , *InSequence->GetName() , *Player->GetName())
72   Возвращает Player
75 Вызывает UE_LOGF(LogAvaSequencePlayback, Warning , "Failed to play Sequence '%ls' ('%ls'). It was valid, but a Player could not be allocated." , *InSequence->GetLabel().ToString() , *InSequence->GetName())
80 Возвращает nullptr
```

<a id="sym-844992"></a>

## AAvaSequencePlaybackActor::PreviewFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 83 · function

```
UAvaSequencePlayer * AAvaSequencePlaybackActor::PreviewFrame(UAvaSequence * InSequence)
```

AST · строки 83–113

```
85 Если (!IsValid(InSequence))
87   Возвращает nullptr
90 Объявляет — const FAvaMark* PreviewMark = InSequence->GetPreviewMark();
91 Если (!PreviewMark)
93   Вызывает UE_LOGF(LogAvaSequencePlayback, Warning , "Failed to preview Sequence '%ls' ('%ls'). Missing Preview Mark." , *InSequence->GetLabel().ToString() , *InSequence->GetName())
97   Возвращает nullptr
100 Объявляет — FFrameTime PreviewPosition;
102 Объявляет — FMovieSceneSequencePlaybackParams PlaybackParams;
103 Записывает в PlaybackParams.MarkedFrame значение PreviewMark->GetLabel()
104 Записывает в PlaybackParams.PositionType значение EMovieScenePositionType::MarkedFrame
106 Записывает в PreviewPosition значение PlaybackParams.GetPlaybackPosition(InSequence)
109 Объявляет — FAvaSequencePlayParams PlaySettings;
110 Записывает в PlaySettings.Start значение PlaySettings.End = FAvaSequenceTime(PreviewPosition)
112 Возвращает PlaySequence(InSequence, PlaySettings)
```

<a id="sym-844993"></a>

## AAvaSequencePlaybackActor::PlaySequenceBySoftReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 115 · function

```
UAvaSequencePlayer * AAvaSequencePlaybackActor::PlaySequenceBySoftReference(TSoftObjectPtr<UAvaSequence> InSequence,const FAvaSequencePlayParams & InPlaySettings)
```

AST · строки 115–127

```
117 Если (UAvaSequence* const ResolvedSequence = InSequence.Get())
119   Возвращает PlaySequence(ResolvedSequence, InPlaySettings)
122 Вызывает UE_LOGF(LogAvaSequencePlayback, Warning , "Failed to play sequence '%ls'. It is invalid, or not yet loaded" , *InSequence.ToString())
126 Возвращает nullptr
```

<a id="sym-844994"></a>

## AAvaSequencePlaybackActor::PlaySequencesByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 129 · function

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::PlaySequencesByLabel(FName InSequenceLabel,const FAvaSequencePlayParams & InPlaySettings)
```

Возвращает результат PlaySequencesByLabels с аргументами { InSequenceLabel }, InPlaySettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает PlaySequencesByLabels({ InSequenceLabel }, InPlaySettings)
```

<a id="sym-844995"></a>

## AAvaSequencePlaybackActor::PlaySequencesBySoftReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 134 · function

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::PlaySequencesBySoftReference(const TArray<TSoftObjectPtr<UAvaSequence>> & InSequences,const FAvaSequencePlayParams & InPlaySettings)
```

AST · строки 134–145

```
136 Объявляет — TArray<UAvaSequencePlayer*> Players;
137 Вызывает Players.Reserve(InSequences.Num())
139 Перебор — for (const TSoftObjectPtr<UAvaSequence>& Sequence : InSequences)
141   Вызывает Players.Add(PlaySequenceBySoftReference(Sequence, InPlaySettings))
144 Возвращает Players
```

<a id="sym-844996"></a>

## AAvaSequencePlaybackActor::PlaySequencesByTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 147 · function

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::PlaySequencesByTag(const FAvaTagHandle & InTagHandle,bool bInExactMatch,const FAvaSequencePlayParams & InPlaySettings)
```

AST · строки 147–168

```
149 Если (!InTagHandle.IsValid())
151   Возвращает TArray<UAvaSequencePlayer*>()
154 Объявляет — const TArray<UAvaSequence*> SequencesToPlay = GetSequencesByTag(InTagHandle, bInExactMatch);
156 Объявляет — TArray<UAvaSequencePlayer*> SequencePlayers;
157 Вызывает SequencePlayers.Reserve(SequencesToPlay.Num())
159 Перебор — for (UAvaSequence* Sequence : SequencesToPlay)
161   Если (UAvaSequencePlayer* SequencePlayer = PlaySequence(Sequence, InPlaySettings))
163     Вызывает SequencePlayers.Add(SequencePlayer)
167 Возвращает SequencePlayers
```

<a id="sym-844997"></a>

## AAvaSequencePlaybackActor::PlaySequencesByLabels

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 170 · function

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::PlaySequencesByLabels(const TArray<FName> & InSequenceLabels,const FAvaSequencePlayParams & InPlaySettings)
```

AST · строки 170–188

```
172 Если (InSequenceLabels.IsEmpty())
174   Возвращает TArray<UAvaSequencePlayer*>()
177 Объявляет — const TArray<UAvaSequence*> SequencesToPlay = GetSequencesByLabel(InSequenceLabels);
179 Объявляет — TArray<UAvaSequencePlayer*> SequencePlayers;
180 Вызывает SequencePlayers.Reserve(SequencesToPlay.Num())
182 Перебор — for (UAvaSequence* Sequence : SequencesToPlay)
184   Вызывает SequencePlayers.Add(PlaySequence(Sequence, InPlaySettings))
187 Возвращает SequencePlayers
```

<a id="sym-844998"></a>

## AAvaSequencePlaybackActor::PlayScheduledSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 190 · function

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::PlayScheduledSequences()
```

Возвращает результат PlaySequencesByLabels с аргументами ScheduledSequenceNames, ScheduledPlaySettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает PlaySequencesByLabels(ScheduledSequenceNames, ScheduledPlaySettings)
```

<a id="sym-844999"></a>

## AAvaSequencePlaybackActor::ContinueSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 195 · function

```
UAvaSequencePlayer * AAvaSequencePlaybackActor::ContinueSequence(UAvaSequence * InSequence)
```

AST · строки 195–203

```
197 Если (UAvaSequencePlayer* const Player = GetSequencePlayer(InSequence))
199   Вызывает Player->ContinueSequence()
200   Возвращает Player
202 Возвращает nullptr
```

<a id="sym-845000"></a>

## AAvaSequencePlaybackActor::ContinueSequencesByLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/Private/AvaSequencePlaybackActor.cpp, строка 205 · function

```
TArray<UAvaSequencePlayer * > AAvaSequencePlaybackActor::ContinueSequencesByLabel(FName InSequenceLabel)
```

Возвращает результат ContinueSequencesByLabels с аргументами { InSequenceLabel }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает ContinueSequencesByLabels({ InSequenceLabel })
```

