# Записи 183001–184000

[По модулям](README.md) · [Предыдущий том](symbols-0183.md) · [Следующий том](symbols-0185.md)

<a id="sym-183001"></a>

## FUVEditorModeToolkit::InvalidateCachedDetailPanelState

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeToolkit.h, строка 130 · prototype

```
void FUVEditorModeToolkit::InvalidateCachedDetailPanelState(UObject * ChangedObject)
```

[Разбор связанной реализации](symbols-0183.md#sym-182735)

<a id="sym-183002"></a>

## UUVEditorUISubsystem::Initialize

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeUILayer.h, строка 14 · prototype

```
void UUVEditorUISubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0183.md#sym-182749)

<a id="sym-183003"></a>

## UUVEditorUISubsystem::Deinitialize

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeUILayer.h, строка 15 · prototype

```
void UUVEditorUISubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0183.md#sym-182750)

<a id="sym-183004"></a>

## UUVEditorUISubsystem::RegisterLayoutExtensions

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeUILayer.h, строка 16 · prototype

```
void UUVEditorUISubsystem::RegisterLayoutExtensions(FLayoutExtender & Extender)
```

[Разбор связанной реализации](symbols-0183.md#sym-182751)

<a id="sym-183005"></a>

## FUVEditorModeUILayer::FUVEditorModeUILayer

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeUILayer.h, строка 23 · prototype

```
FUVEditorModeUILayer::FUVEditorModeUILayer(const IToolkitHost * InToolkitHost)
```

[Разбор связанной реализации](symbols-0183.md#sym-182752)

<a id="sym-183006"></a>

## FUVEditorModeUILayer::OnToolkitHostingStarted

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeUILayer.h, строка 24 · prototype

```
void FUVEditorModeUILayer::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0183.md#sym-182753)

<a id="sym-183007"></a>

## FUVEditorModeUILayer::OnToolkitHostingFinished

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeUILayer.h, строка 25 · prototype

```
void FUVEditorModeUILayer::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0183.md#sym-182754)

<a id="sym-183008"></a>

## FUVEditorModeUILayer::SetModeMenuCategory

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeUILayer.h, строка 27 · prototype

```
void FUVEditorModeUILayer::SetModeMenuCategory(TSharedPtr<FWorkspaceItem> MenuCategoryIn)
```

[Разбор связанной реализации](symbols-0183.md#sym-182756)

<a id="sym-183009"></a>

## FUVEditorModeUILayer::GetModeMenuCategory

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModeUILayer.h, строка 28 · prototype

```
TSharedPtr<FWorkspaceItem> FUVEditorModeUILayer::GetModeMenuCategory() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182755)

<a id="sym-183010"></a>

## UE::Geometry::FUVEditorModularFeature::LaunchUVEditor

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModularFeature.h, строка 22 · prototype

```
UE_API void UE::Geometry::FUVEditorModularFeature::LaunchUVEditor(const TArray<TObjectPtr<UObject>> & Objects)
```

[Разбор связанной реализации](symbols-0183.md#sym-182757)

<a id="sym-183011"></a>

## UE::Geometry::FUVEditorModularFeature::CanLaunchUVEditor

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModularFeature.h, строка 23 · prototype

```
UE_API bool UE::Geometry::FUVEditorModularFeature::CanLaunchUVEditor(const TArray<TObjectPtr<UObject>> & Objects)
```

[Разбор связанной реализации](symbols-0183.md#sym-182758)

<a id="sym-183012"></a>

## UE::Geometry::FUVEditorModularFeature::ConvertInputArgsToValidTargets

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModularFeature.h, строка 26 · prototype

```
UE_API void UE::Geometry::FUVEditorModularFeature::ConvertInputArgsToValidTargets(const TArray<TObjectPtr<UObject>> & ObjectsIn,TArray<TObjectPtr<UObject>> & ObjectsOut) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182759)

<a id="sym-183013"></a>

## FUVEditorModule::StartupModule

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModule.h, строка 23 · prototype

```
UE_API void FUVEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0183.md#sym-182761)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-183014"></a>

## FUVEditorModule::ShutdownModule

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModule.h, строка 24 · prototype

```
UE_API void FUVEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0183.md#sym-182762)

<a id="sym-183015"></a>

## FUVEditorModule::DECLARE_EVENT_OneParam

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModule.h, строка 26 · prototype

```
FUVEditorModule::DECLARE_EVENT_OneParam(FUVEditorModule,FOnRegisterLayoutExtensions,FLayoutExtender &)
```

Явное объявление · строки 26–26

```
Объявляет событие. Аргументы объявления — (FUVEditorModule,FOnRegisterLayoutExtensions,FLayoutExtender &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-183016"></a>

## FUVEditorModule::OnRegisterLayoutExtensions

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModule.h, строка 27 · function

```
FOnRegisterLayoutExtensions & FUVEditorModule::OnRegisterLayoutExtensions()
```

Границы Ctags · строки 27–27

```
27 Возвращает RegisterLayoutExtensions
```

<a id="sym-183017"></a>

## FUVEditorModule::RegisterMenus

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorModule.h, строка 30 · prototype

```
UE_API void FUVEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0183.md#sym-182763)

<a id="sym-183018"></a>

## PREDECLARE_GEOMETRY

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorSubsystem.h, строка 16 · prototype

```
PREDECLARE_GEOMETRY(class FAssetDynamicMeshTargetComboInterface)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-183019"></a>

## UUVEditorSubsystem::Initialize

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorSubsystem.h, строка 36 · prototype

```
UE_API void UUVEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0183.md#sym-182774)

<a id="sym-183020"></a>

## UUVEditorSubsystem::Deinitialize

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorSubsystem.h, строка 37 · prototype

```
UE_API void UUVEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0183.md#sym-182775)

<a id="sym-183021"></a>

## UUVEditorSubsystem::IsObjectValidTarget

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorSubsystem.h, строка 40 · prototype

```
bool UUVEditorSubsystem::IsObjectValidTarget(const TObjectPtr<UObject> InObject) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182776)

Комментарий исходника

```
Checks that the object is a valid target for a UV editor session.
```

<a id="sym-183022"></a>

## UUVEditorSubsystem::AreObjectsValidTargets

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorSubsystem.h, строка 43 · prototype

```
UE_API bool UUVEditorSubsystem::AreObjectsValidTargets(const TArray<UObject * > & InObjects) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182777)

Комментарий исходника

```
Checks that all of the objects are valid targets for a UV editor session.
```

<a id="sym-183023"></a>

## UUVEditorSubsystem::IsAssetValidTarget

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorSubsystem.h, строка 46 · prototype

```
bool UUVEditorSubsystem::IsAssetValidTarget(const FAssetData & InAsset) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182778)

Комментарий исходника

```
Checks that the asset is a valid target for a UV Editor session.
```

<a id="sym-183024"></a>

## UUVEditorSubsystem::AreAssetsValidTargets

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorSubsystem.h, строка 54 · prototype

```
UE_API bool UUVEditorSubsystem::AreAssetsValidTargets(const TArray<FAssetData> & InAssets) const
```

[Разбор связанной реализации](symbols-0183.md#sym-182781)

Комментарий исходника

```
Checks that all of the assets are valid targets for an editor session. This
is preferable over AreObjectsValidTargets when we have FAssetData because it
allows us to avoid forcing a load of the underlying UObjects (for instance to
avoid triggering a load when right clicking an asset in the content browser).
```

<a id="sym-183025"></a>

## UUVEditorSubsystem::BuildTargets

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorSubsystem.h, строка 63 · prototype

```
UE_API void UUVEditorSubsystem::BuildTargets(const TArray<TObjectPtr<UObject>> & ObjectsIn,const FToolTargetTypeRequirements & TargetRequirements,TArray<TObjectPtr<UToolTarget>> & TargetsOut,TArray<int32> * ObjectToTargetMapOut=nullptr)
```

[Разбор связанной реализации](symbols-0183.md#sym-182782)

Комментарий исходника

```
Tries to build the core targets that provide meshes for UV tools to work on.

ObjectToTargetMapOut provides a mapping from the input Object set to the output Target set,
since these might not be 1:1 and we may need to know which objects are represented by a single
source target
```

<a id="sym-183026"></a>

## UUVEditorSubsystem::StartUVEditor

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorSubsystem.h, строка 73 · prototype

```
UE_API void UUVEditorSubsystem::StartUVEditor(TArray<TObjectPtr<UObject>> ObjectsToEdit)
```

[Разбор связанной реализации](symbols-0183.md#sym-182783)

Комментарий исходника

```
Either brings to the front an existing UV editor instance that is editing one of
these objects, if one exists, or starts up a new instance editing all of these 
objects.
```

<a id="sym-183027"></a>

## UUVEditorSubsystem::NotifyThatUVEditorClosed

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorSubsystem.h, строка 79 · prototype

```
UE_API void UUVEditorSubsystem::NotifyThatUVEditorClosed(TArray<TObjectPtr<UObject>> ObjectsItWasEditing)
```

[Разбор связанной реализации](symbols-0183.md#sym-182784)

Комментарий исходника

```
Needs to be called when a UV editor instance is closed so that the subsystem knows
to create a new one for these objects if they are opened again.
```

<a id="sym-183028"></a>

## FUVEditorToolkit::FUVEditorToolkit

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 34 · prototype

```
UE_API FUVEditorToolkit::FUVEditorToolkit(UAssetEditor * InOwningAssetEditor)
```

[Разбор связанной реализации](symbols-0183.md#sym-182785)

<a id="sym-183029"></a>

## FUVEditorToolkit::~FUVEditorToolkit

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 35 · prototype

```
UE_API FUVEditorToolkit::~FUVEditorToolkit()
```

[Разбор связанной реализации](symbols-0183.md#sym-182787)

<a id="sym-183030"></a>

## FUVEditorToolkit::GetPreviewScene

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 40 · function

```
FPreviewScene * FUVEditorToolkit::GetPreviewScene()
```

Возвращает результат UnwrapScene.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает UnwrapScene.Get()
```

<a id="sym-183031"></a>

## FUVEditorToolkit::CreateWidgets

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 43 · prototype

```
UE_API void FUVEditorToolkit::CreateWidgets()
```

[Разбор связанной реализации](symbols-0183.md#sym-182802)

Комментарий исходника

```
FBaseAssetToolkit
```

<a id="sym-183032"></a>

## FUVEditorToolkit::AddViewportOverlayWidget

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 46 · prototype

```
UE_API void FUVEditorToolkit::AddViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget,int32 ZOrder=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0183.md#sym-182795)

Комментарий исходника

```
FAssetEditorToolkit
```

<a id="sym-183033"></a>

## FUVEditorToolkit::RemoveViewportOverlayWidget

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 47 · prototype

```
UE_API void FUVEditorToolkit::RemoveViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget)
```

[Разбор связанной реализации](symbols-0183.md#sym-182796)

<a id="sym-183034"></a>

## FUVEditorToolkit::CreateEditorModeManager

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 48 · prototype

```
UE_API void FUVEditorToolkit::CreateEditorModeManager()
```

[Разбор связанной реализации](symbols-0183.md#sym-182806)

<a id="sym-183035"></a>

## FUVEditorToolkit::GetToolkitName

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 49 · prototype

```
UE_API FText FUVEditorToolkit::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182788)

<a id="sym-183036"></a>

## FUVEditorToolkit::GetToolkitFName

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 50 · prototype

```
UE_API FName FUVEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182789)

<a id="sym-183037"></a>

## FUVEditorToolkit::GetBaseToolkitName

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 51 · prototype

```
UE_API FText FUVEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182790)

<a id="sym-183038"></a>

## FUVEditorToolkit::GetToolkitToolTipText

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 52 · prototype

```
UE_API FText FUVEditorToolkit::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182791)

<a id="sym-183039"></a>

## FUVEditorToolkit::RegisterTabSpawners

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 53 · prototype

```
UE_API void FUVEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0183.md#sym-182792)

<a id="sym-183040"></a>

## FUVEditorToolkit::OnRequestClose

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 54 · prototype

```
UE_API bool FUVEditorToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-0183.md#sym-182793)

<a id="sym-183041"></a>

## FUVEditorToolkit::OnClose

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 55 · prototype

```
UE_API void FUVEditorToolkit::OnClose()
```

[Разбор связанной реализации](symbols-0183.md#sym-182794)

<a id="sym-183042"></a>

## FUVEditorToolkit::SaveAsset_Execute

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 56 · prototype

```
UE_API void FUVEditorToolkit::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0183.md#sym-182797)

<a id="sym-183043"></a>

## FUVEditorToolkit::CanSaveAsset

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 57 · prototype

```
UE_API bool FUVEditorToolkit::CanSaveAsset() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182798)

<a id="sym-183044"></a>

## FUVEditorToolkit::CanSaveAssetAs

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 58 · prototype

```
UE_API bool FUVEditorToolkit::CanSaveAssetAs() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182799)

<a id="sym-183045"></a>

## FUVEditorToolkit::OnToolkitHostingStarted

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 59 · prototype

```
UE_API void FUVEditorToolkit::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0183.md#sym-182814)

<a id="sym-183046"></a>

## FUVEditorToolkit::OnToolkitHostingFinished

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 60 · prototype

```
UE_API void FUVEditorToolkit::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0183.md#sym-182815)

<a id="sym-183047"></a>

## FUVEditorToolkit::IsPrimaryEditor

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 65 · function

```
bool FUVEditorToolkit::IsPrimaryEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

<a id="sym-183048"></a>

## FUVEditorToolkit::SpawnTab_InteractiveToolsPanel

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 69 · prototype

```
UE_API TSharedRef<SDockTab> FUVEditorToolkit::SpawnTab_InteractiveToolsPanel(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0183.md#sym-182801)

<a id="sym-183049"></a>

## FUVEditorToolkit::SpawnTab_LivePreview

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 70 · prototype

```
UE_API TSharedRef<SDockTab> FUVEditorToolkit::SpawnTab_LivePreview(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0183.md#sym-182800)

<a id="sym-183050"></a>

## FUVEditorToolkit::GetViewportDelegate

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 73 · prototype

```
UE_API AssetEditorViewportFactoryFunction FUVEditorToolkit::GetViewportDelegate()
```

[Разбор связанной реализации](symbols-0183.md#sym-182804)

Комментарий исходника

```
FBaseAssetToolkit
```

<a id="sym-183051"></a>

## FUVEditorToolkit::CreateEditorViewportClient

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 74 · prototype

```
UE_API TSharedPtr<FEditorViewportClient> FUVEditorToolkit::CreateEditorViewportClient() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182803)

<a id="sym-183052"></a>

## FUVEditorToolkit::PostInitAssetEditor

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 77 · prototype

```
UE_API void FUVEditorToolkit::PostInitAssetEditor()
```

[Разбор связанной реализации](symbols-0183.md#sym-182807)

Комментарий исходника

```
FAssetEditorToolkit
```

<a id="sym-183053"></a>

## FUVEditorToolkit::GetDefaultTabIcon

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 78 · prototype

```
UE_API const FSlateBrush * FUVEditorToolkit::GetDefaultTabIcon() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182812)

<a id="sym-183054"></a>

## FUVEditorToolkit::GetDefaultTabColor

Plugins/Editor/UVEditor/Source/UVEditor/Public/UVEditorToolkit.h, строка 79 · prototype

```
UE_API FLinearColor FUVEditorToolkit::GetDefaultTabColor() const
```

[Разбор связанной реализации](symbols-0183.md#sym-182813)

<a id="sym-183055"></a>

## UUVMakeIslandAction::CanExecuteAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Actions/UVMakeIslandAction.cpp, строка 27 · function

```
bool UUVMakeIslandAction::CanExecuteAction() const
```

AST · строки 27–32

```
29 Возвращает (SelectionAPI->HaveSelections() && SelectionAPI->GetSelectionsType() == UE::Geometry::FUVToolSelection::EType::Triangle) || SelectionAPI->HaveUnsetElementAppliedMeshSelections()
```

<a id="sym-183056"></a>

## UUVMakeIslandAction::ExecuteAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Actions/UVMakeIslandAction.cpp, строка 33 · function

```
bool UUVMakeIslandAction::ExecuteAction()
```

AST · строки 33–112

```
35 Объявляет — using namespace UVMakeIslandActionLocals;
36 Объявляет — using namespace UE::Geometry;
38 Вызывает EmitChangeAPI->BeginUndoTransaction(TransactionName)
40 Объявляет — bool bSuccess = true;
42 Объявляет — TArray<FUVToolSelection> Selections = SelectionAPI->GetSelections();
45 Перебор — for (const FUVToolSelection& UnsetSelection : SelectionAPI->GetUnsetElementAppliedMeshSelections())
47   Если (!ensure(UnsetSelection.Target.IsValid() && UnsetSelection.Target->AppliedCanonical && !UnsetSelection.SelectedIDs.IsEmpty() && UnsetSelection.Type == FUVToolSelection::EType::Triangle))
50     Переходит к следующей итерации — continue;
53   Если (FUVToolSelection* ExistingSelection = Selections.FindByPredicate( [&UnsetSelection](const FUVToolSelection& Selection) { return Selection.Target == UnsetSelection.Target; }))
56     Если (ensure(ExistingSelection->Type == FUVToolSelection::EType::Triangle))
58       Вызывает ExistingSelection->SelectedIDs.Append(UnsetSelection.SelectedIDs)
61   Иначе
63     Вызывает Selections.Add(UnsetSelection)
67 Объявляет — bool bHadUnsetSelections = SelectionAPI->HaveUnsetElementAppliedMeshSelections();
68 Вызывает SelectionAPI->ClearUnsetElementAppliedMeshSelections(/*bBroadcast*/ false, /*bEmit*/ true)
71 Перебор — for (FUVToolSelection& Selection : Selections)
73   Если (!ensure(Selection.Target.IsValid() && Selection.Target->AppliedCanonical && !Selection.SelectedIDs.IsEmpty() && Selection.Type == FUVToolSelection::EType::Triangle))
76     Переходит к следующей итерации — continue;
79   Объявляет — FDynamicMesh3& Mesh = *Selection.Target->AppliedCanonical;
80   Объявляет — FDynamicMeshUVOverlay* UVOverlay = Mesh.Attributes()->GetUVLayer(Selection.Target->UVLayerIndex);
81   Если (!ensure(UVOverlay))
83     Переходит к следующей итерации — continue;
86   Объявляет — TSet<int32> ChangedTids;
87   Объявляет — UE::Geometry::FUVEditResult Result;
88   Объявляет — FDynamicMeshUVEditor UVEditor(&Mesh, UVOverlay);
89   Записывает в bSuccess значение UVEditor.MakeIsland(Selection.SelectedIDs, &Result, &ChangedTids) && bSuccess
90   Вызывает ensure(bSuccess)
92   Объявляет — FDynamicMeshChangeTracker ChangeTracker(Selection.Target->UnwrapCanonical.Get());
93   Вызывает ChangeTracker.BeginChange()
94   Вызывает ChangeTracker.SaveTriangles(ChangedTids, true)
96   Объявляет — TArray<int32> ChangedTidsArray = ChangedTids.Array();
97   Вызывает Selection.Target->UpdateAllFromAppliedCanonical(&Result.NewUVElements, &ChangedTidsArray, &ChangedTidsArray)
99   Вызывает checkSlow(UVUnwrapMeshUtil::DoesUnwrapMatchOverlay(*UVOverlay, *Selection.Target->UnwrapCanonical, Selection.Target->UVToVertPosition, 0.01))
101   Вызывает EmitChangeAPI->EmitToolIndependentUnwrapCanonicalChange(Selection.Target.Get(), ChangeTracker.EndChange(), TransactionName)
105 Если (bHadUnsetSelections)
108   Вызывает SelectionAPI->SetSelections(Selections, true, true)
110 Вызывает EmitChangeAPI->EndUndoTransaction()
111 Возвращает bSuccess
```

<a id="sym-183057"></a>

## UUVMakeIslandAction::ExecuteAction::__anon9d7469fc0102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Actions/UVMakeIslandAction.cpp, строка 54 · function

```
UUVMakeIslandAction::ExecuteAction::__anon9d7469fc0102(const FUVToolSelection& Selection)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [&UnsetSelection]
54 Возвращает Selection.Target == UnsetSelection.Target
```

<a id="sym-183058"></a>

## UUVSeamSewAction::FindSewEdgeOppositePairing

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Actions/UVSeamSewAction.cpp, строка 19 · function

```
int32 UUVSeamSewAction::FindSewEdgeOppositePairing(const FDynamicMesh3 & UnwrapMesh,const FDynamicMesh3 & AppliedMesh,int32 UVLayerIndex,int32 UnwrapEid,bool & bWouldPreferReverseOut)
```

AST · строки 19–49

```
24 Если (!UnwrapMesh.IsBoundaryEdge(UnwrapEid))
26   Возвращает IndexConstants::InvalidID
29 Объявляет — int32 StartUnwrapTid = UnwrapMesh.GetEdgeT(UnwrapEid).A;
30 Объявляет — int StartEdgeSubIndex = IndexUtil::FindTriIndex(UnwrapEid, UnwrapMesh.GetTriEdges(StartUnwrapTid));
32 Объявляет — int32 AppliedEid = AppliedMesh.GetTriEdge(StartUnwrapTid, StartEdgeSubIndex);
33 Объявляет — FIndex2i AppliedTids = AppliedMesh.GetEdgeT(AppliedEid);
34 Объявляет — int32 EndUnwrapTid = (AppliedTids.A == StartUnwrapTid) ? AppliedTids.B : AppliedTids.A;
36 Если (EndUnwrapTid == IndexConstants::InvalidID || !UnwrapMesh.IsTriangle(EndUnwrapTid))
40   Возвращает IndexConstants::InvalidID
43 Объявляет — int32 EndEdgeSubIndex = IndexUtil::FindTriIndex(AppliedEid, AppliedMesh.GetTriEdges(EndUnwrapTid));
44 Объявляет — int32 PairedEid = UnwrapMesh.GetTriEdge(EndUnwrapTid, EndEdgeSubIndex);
46 Записывает в bWouldPreferReverseOut значение StartUnwrapTid > EndUnwrapTid
48 Возвращает PairedEid
```

<a id="sym-183059"></a>

## UUVSeamSewAction::CanExecuteAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Actions/UVSeamSewAction.cpp, строка 51 · function

```
bool UUVSeamSewAction::CanExecuteAction() const
```

AST · строки 51–55

```
53 Возвращает SelectionAPI->HaveSelections() && SelectionAPI->GetSelectionsType() == FUVToolSelection::EType::Edge
```

<a id="sym-183060"></a>

## UUVSeamSewAction::ExecuteAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Actions/UVSeamSewAction.cpp, строка 57 · function

```
bool UUVSeamSewAction::ExecuteAction()
```

AST · строки 57–221

```
59 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVSeamSewAction_ExecuteAction)
61 Объявляет — const FText TransactionName(LOCTEXT("SewCompleteTransactionName", "Sew Edges"));
66 Объявляет — bool bAtLeastOneValidCandidate = false;
67 Объявляет — TArray<FUVToolSelection> NewSelections;
68 Объявляет — TArray<FUVToolSelection> StartSelections = SelectionAPI->GetSelections();
69 Перебор — for (const FUVToolSelection& Selection : StartSelections)
71   Если (!ensure(Selection.Target.IsValid() && Selection.Target->AreMeshesValid()))
73     Переходит к следующей итерации — continue;
76   Объявляет — UUVEditorToolMeshInput* Target = Selection.Target.Get();
77   Объявляет — FDynamicMesh3& MeshToSew = *(Target->UnwrapCanonical);
78   Объявляет — FUVToolSelection NewSelection;
79   Записывает в NewSelection.Target значение Selection.Target
80   Записывает в NewSelection.Type значение Selection.Type
83   Объявляет — TArray<FIndex2i> EdgeSewPairs;
84   Перебор — for (int32 Eid : Selection.SelectedIDs)
86     Объявляет — bool bWouldPreferReverse = false;
87     Объявляет — int32 PairedEid = FindSewEdgeOppositePairing( MeshToSew, *Target->AppliedCanonical, Target->UVLayerIndex, Eid, bWouldPreferReverse);
91     Если (PairedEid == IndexConstants::InvalidID)
93       Вызывает NewSelection.SelectedIDs.Add(Eid)
94       Переходит к следующей итерации — continue;
99     Если (Selection.SelectedIDs.Contains(PairedEid) && bWouldPreferReverse)
101       Переходит к следующей итерации — continue;
104     Вызывает EdgeSewPairs.Emplace(Eid, PairedEid)
107   Если (EdgeSewPairs.Num() == 0)
109     Переходит к следующей итерации — continue;
112   Если (!bAtLeastOneValidCandidate)
114     Вызывает EmitChangeAPI->BeginUndoTransaction(TransactionName)
115     Вызывает SelectionAPI->ClearSelections(false, true)
116     Записывает в bAtLeastOneValidCandidate значение true
121   Объявляет — TSet<int32> ChangedTidSet;
122   Перебор — for (const FIndex2i& EidPair : EdgeSewPairs)
124     Цикл — for (int PairIndex = 0; PairIndex < 2; ++PairIndex)
126       Объявляет — FIndex2i Vids = MeshToSew.GetEdgeV(EidPair[PairIndex]);
127       Цикл — for (int VidIndex = 0; VidIndex < 2; ++VidIndex)
129         Объявляет — FDynamicMesh3::FLocalIntArray Tids;
130         Вызывает MeshToSew.GetVtxTriangles(Vids[VidIndex], Tids)
131         Вызывает ChangedTidSet.Append(Tids)
136   Объявляет — TArray<int32> ChangedTids = ChangedTidSet.Array();
138   Объявляет — FDynamicMeshChangeTracker ChangeTracker(Target->UnwrapCanonical.Get());
139   Вызывает ChangeTracker.BeginChange()
140   Вызывает ChangeTracker.SaveTriangles(ChangedTids, true)
145   Объявляет — TSet<int32> KeptVidsSet;
148   Перебор — for (FIndex2i EdgePair : EdgeSewPairs)
152     Если (!MeshToSew.IsEdge(EdgePair.A))
154       Если (ensure(MeshToSew.IsEdge(EdgePair.B)))
156         Вызывает NewSelection.SelectedIDs.Add(EdgePair.B)
158       Переходит к следующей итерации — continue;
160     Если (!MeshToSew.IsEdge(EdgePair.B))
162       Если (ensure(MeshToSew.IsEdge(EdgePair.A)))
164         Вызывает NewSelection.SelectedIDs.Add(EdgePair.A)
166       Переходит к следующей итерации — continue;
169     Объявляет — FDynamicMesh3::FMergeEdgesInfo MergeInfo;
170     Объявляет — EMeshResult Result = MeshToSew.MergeEdges(EdgePair[1], EdgePair[0], MergeInfo, false);
171     Если (Result == EMeshResult::Ok)
173       Цикл — for (int i = 0; i < 2; ++i)
175         Вызывает KeptVidsSet.Add(MergeInfo.KeptVerts[i])
176         Вызывает NewSelection.SelectedIDs.Add(MergeInfo.KeptEdge)
179     Иначе
181       Вызывает UE_LOGF(LogGeometry, Warning, "Failed to sew edge pair %d / %d. Failed with code %d", EdgePair[0], EdgePair[1], int(Result))
184   Вызывает checkSlow(MeshToSew.CheckValidity(FDynamicMesh3::FValidityOptions(true, true)))
186   Объявляет — TArray<int32> RemainingVids;
187   Перебор — for (int32 KeptVid : KeptVidsSet)
191     Если (MeshToSew.IsVertex(KeptVid))
193       Вызывает RemainingVids.Add(KeptVid)
197   Вызывает Target->UpdateUnwrapCanonicalOverlayFromPositions(&RemainingVids, &ChangedTids)
198   Вызывает Target->UpdateAllFromUnwrapCanonical(&RemainingVids, &ChangedTids, &ChangedTids)
199   Вызывает checkSlow(MeshToSew.IsSameAs(*Target->UnwrapPreview->PreviewMesh->GetMesh(), FDynamicMesh3::FSameAsOptions()))
201   Вызывает EmitChangeAPI->EmitToolIndependentUnwrapCanonicalChange(Target, ChangeTracker.EndChange(), TransactionName)
204   Если (!NewSelection.IsEmpty())
206     Вызывает NewSelections.Add(MoveTemp(NewSelection))
210 Если (!bAtLeastOneValidCandidate)
212   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("SewErrorSelectionNotBoundary", "Cannot sew UVs. No viable sew candidate edges selected."), EToolMessageLevel::UserWarning)
215   Возвращает false
218 Вызывает SelectionAPI->SetSelections(NewSelections, true, true)
219 Вызывает EmitChangeAPI->EndUndoTransaction()
220 Возвращает true
```

<a id="sym-183061"></a>

## UVSplitActionLocals::ApplySplitEdges

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Actions/UVSplitAction.cpp, строка 22 · function

```
bool UVSplitActionLocals::ApplySplitEdges(const FUVToolSelection & Selection,FUVToolSelection & NewSelectionOut,UUVToolEmitChangeAPI & EmitChangeAPI,const FText & TransactionName)
```

AST · строки 22–103

```
25 Объявляет — UUVEditorToolMeshInput* Target = Selection.Target.Get();
27 Если (!ensure(Target && Target->AreMeshesValid()))
29   Возвращает false
33 Объявляет — TSet<int32> AppliedEidSet;
34 Перебор — for (int32 Eid : Selection.SelectedIDs)
39   Объявляет — FIndex2i EdgeUnwrapVids = Target->UnwrapCanonical->GetEdgeV(Eid);
41   Объявляет — int32 AppliedEid = Target->AppliedCanonical->FindEdge( Target->UnwrapVidToAppliedVid(EdgeUnwrapVids.A), Target->UnwrapVidToAppliedVid(EdgeUnwrapVids.B));
45   Если (ensure(AppliedEid != IndexConstants::InvalidID))
47     Вызывает AppliedEidSet.Add(AppliedEid)
52 Объявляет — FUVEditResult UVEditResult;
53 Объявляет — FDynamicMeshUVEditor UVEditor(Target->AppliedCanonical.Get(), Target->UVLayerIndex, false);
55 Вызывает UVEditor.CreateSeamsAtEdges(AppliedEidSet, &UVEditResult)
58 Объявляет — TSet<int32> TidSet;
59 Перебор — for (int32 UnwrapVid : UVEditResult.NewUVElements)
61   Объявляет — FDynamicMesh3::FLocalIntArray VertTids;
62   Вызывает Target->AppliedCanonical->GetVtxTriangles(Target->UnwrapVidToAppliedVid(UnwrapVid), VertTids)
63   Вызывает TidSet.Append(VertTids)
66 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Target->UnwrapCanonical.Get());
67 Вызывает ChangeTracker.BeginChange()
68 Вызывает ChangeTracker.SaveTriangles(TidSet, true)
71 Объявляет — TArray<int32> AppliedTids = TidSet.Array();
72 Вызывает Target->UpdateAllFromAppliedCanonical(&UVEditResult.NewUVElements, &AppliedTids, &AppliedTids)
79 Объявляет — TSet<int32> UnwrapEidSet;
80 Перебор — for (int32 AppliedEid : AppliedEidSet)
82   Объявляет — int32 Tid = Target->AppliedCanonical->GetEdgeT(AppliedEid).A;
83   Объявляет — FIndex3i TriAppliedEids = Target->AppliedCanonical->GetTriEdges(Tid);
84   Объявляет — int32 EdgeSubIndex = IndexUtil::FindTriIndex(AppliedEid, TriAppliedEids);
86   Объявляет — FIndex3i TriUnwrapEids = Target->UnwrapCanonical->GetTriEdges(Tid);
88   Если (ensure(EdgeSubIndex != IndexConstants::InvalidID))
90     Вызывает UnwrapEidSet.Add(TriUnwrapEids[EdgeSubIndex])
94 Записывает в NewSelectionOut.Target значение Selection.Target
95 Записывает в NewSelectionOut.Type значение Selection.Type
96 Записывает в NewSelectionOut.SelectedIDs значение MoveTemp(UnwrapEidSet)
99 Вызывает EmitChangeAPI.EmitToolIndependentUnwrapCanonicalChange( Target, ChangeTracker.EndChange(), TransactionName)
102 Возвращает true
```

<a id="sym-183062"></a>

## UVSplitActionLocals::ApplySplitBowtieVertices

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Actions/UVSplitAction.cpp, строка 105 · function

```
bool UVSplitActionLocals::ApplySplitBowtieVertices(const FUVToolSelection & Selection,FUVToolSelection & NewSelectionOut,UUVToolEmitChangeAPI & EmitChangeAPI,const FText & TransactionName)
```

AST · строки 105–157

```
108 Объявляет — UUVEditorToolMeshInput* Target = Selection.Target.Get();
110 Если (!ensure(Target && Target->AreMeshesValid()))
112   Возвращает false
116 Объявляет — TSet<int32> AppliedVidSet;
117 Перебор — for (int32 UnwrapVid : Selection.SelectedIDs)
119   Объявляет — int32 AppliedVid = Target->UnwrapVidToAppliedVid(UnwrapVid);
120   Вызывает AppliedVidSet.Add(AppliedVid)
124 Объявляет — TArray<int32> NewUVElements;
125 Объявляет — FDynamicMeshUVOverlay* Overlay = Target->AppliedCanonical->Attributes()->GetUVLayer(Target->UVLayerIndex);
126 Перебор — for (int32 Vid : AppliedVidSet)
128   Вызывает Overlay->SplitBowtiesAtVertex(Vid, &NewUVElements)
132 Объявляет — TSet<int32> TidSet;
133 Перебор — for (int32 UnwrapVid : NewUVElements)
135   Объявляет — FDynamicMesh3::FLocalIntArray VertTids;
136   Вызывает Target->AppliedCanonical->GetVtxTriangles(Target->UnwrapVidToAppliedVid(UnwrapVid), VertTids)
137   Вызывает TidSet.Append(VertTids)
140 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Target->UnwrapCanonical.Get());
141 Вызывает ChangeTracker.BeginChange()
142 Вызывает ChangeTracker.SaveTriangles(TidSet, true)
145 Объявляет — TArray<int32> AppliedTids = TidSet.Array();
146 Вызывает Target->UpdateAllFromAppliedCanonical(&NewUVElements, &AppliedTids, &AppliedTids)
149 Вызывает EmitChangeAPI.EmitToolIndependentUnwrapCanonicalChange( Target, ChangeTracker.EndChange(), TransactionName)
153 Записывает в NewSelectionOut значение Selection
154 Вызывает NewSelectionOut.SelectedIDs.Append(NewUVElements)
156 Возвращает true
```

<a id="sym-183063"></a>

## UVSplitActionLocals::ApplyConnectedRegionSplits

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Actions/UVSplitAction.cpp, строка 159 · function

```
bool UVSplitActionLocals::ApplyConnectedRegionSplits(const FUVToolSelection & Selection,FUVToolSelection & NewSelectionOut,UUVToolEmitChangeAPI & EmitChangeAPI,const FText & TransactionName)
```

AST · строки 159–245

```
162 Объявляет — UUVEditorToolMeshInput* Target = Selection.Target.Get();
164 Если (!ensure(Target && Target->AreMeshesValid()))
166   Возвращает false
169 Объявляет — TSet<int32> UnwrapRegionBoundaryEdges;
170 Перебор — for (int32 Tid : Selection.SelectedIDs)
172   Если (!ensure(Target->UnwrapCanonical->IsTriangle(Tid)))
174     Переходит к следующей итерации — continue;
178   Объявляет — FIndex3i TriEids = Target->UnwrapCanonical->GetTriEdges(Tid);
179   Цикл — for (int i = 0; i < 3; ++i)
181     Объявляет — FIndex2i EdgeTids = Target->UnwrapCanonical->GetEdgeT(TriEids[i]);
182     Цикл — for (int j = 0; j < 2; ++j)
184       Если (EdgeTids[j] != Tid && !Selection.SelectedIDs.Contains(EdgeTids[j]))
186         Вызывает UnwrapRegionBoundaryEdges.Add(TriEids[i])
187         Выходит из ближайшего цикла или switch — break;
193 Объявляет — TSet<int32> AppliedEidSet;
194 Перебор — for (int32 Eid : UnwrapRegionBoundaryEdges)
199   Объявляет — FIndex2i EdgeUnwrapVids = Target->UnwrapCanonical->GetEdgeV(Eid);
201   Объявляет — int32 AppliedEid = Target->AppliedCanonical->FindEdge( Target->UnwrapVidToAppliedVid(EdgeUnwrapVids.A), Target->UnwrapVidToAppliedVid(EdgeUnwrapVids.B));
205   Если (ensure(AppliedEid != IndexConstants::InvalidID))
207     Вызывает AppliedEidSet.Add(AppliedEid)
212 Объявляет — FUVEditResult UVEditResult;
213 Объявляет — FDynamicMeshUVEditor UVEditor(Target->AppliedCanonical.Get(), Target->UVLayerIndex, false);
215 Вызывает UVEditor.CreateSeamsAtEdges(AppliedEidSet, &UVEditResult)
218 Объявляет — TSet<int32> TidSet;
219 Перебор — for (int32 UnwrapVid : UVEditResult.NewUVElements)
221   Объявляет — FDynamicMesh3::FLocalIntArray VertTids;
222   Вызывает Target->AppliedCanonical->GetVtxTriangles(Target->UnwrapVidToAppliedVid(UnwrapVid), VertTids)
223   Вызывает TidSet.Append(VertTids)
226 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Target->UnwrapCanonical.Get());
227 Вызывает ChangeTracker.BeginChange()
228 Вызывает ChangeTracker.SaveTriangles(TidSet, true)
231 Объявляет — TArray<int32> AppliedTids = TidSet.Array();
232 Вызывает Target->UpdateAllFromAppliedCanonical(&UVEditResult.NewUVElements, &AppliedTids, &AppliedTids)
235 Записывает в NewSelectionOut.Target значение Selection.Target
236 Записывает в NewSelectionOut.Type значение Selection.Type
237 Записывает в NewSelectionOut.SelectedIDs значение Selection.SelectedIDs
240 Вызывает EmitChangeAPI.EmitToolIndependentUnwrapCanonicalChange( Target, ChangeTracker.EndChange(), TransactionName)
243 Возвращает true
```

<a id="sym-183064"></a>

## UUVSplitAction::CanExecuteAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Actions/UVSplitAction.cpp, строка 248 · function

```
bool UUVSplitAction::CanExecuteAction() const
```

AST · строки 248–254

```
250 Возвращает SelectionAPI->HaveSelections() && (SelectionAPI->GetSelectionsType() == FUVToolSelection::EType::Vertex || SelectionAPI->GetSelectionsType() == FUVToolSelection::EType::Edge || SelectionAPI->GetSelectionsType() == FUVToolSelection::EType::Triangle)
```

<a id="sym-183065"></a>

## UUVSplitAction::ExecuteAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Actions/UVSplitAction.cpp, строка 256 · function

```
bool UUVSplitAction::ExecuteAction()
```

AST · строки 256–313

```
258 Объявляет — using namespace UVSplitActionLocals;
260 Если (!ensure(CanExecuteAction()))
262   Возвращает false
265 Объявляет — bool bAllSucceeded = true;
266 Объявляет — TArray<FUVToolSelection> Selections = SelectionAPI->GetSelections();
267 Объявляет — FUVToolSelection::EType SelectionType = SelectionAPI->GetSelectionsType();
268 Объявляет — TArray<FUVToolSelection> NewSelections;
270 Объявляет — FText TransactionName;
271 Если (SelectionType == FUVToolSelection::EType::Edge)
273   Записывает в TransactionName значение LOCTEXT("SplitEdgesTransactionName", "Split Edges")
275 Иначе
275   Если (SelectionType == FUVToolSelection::EType::Vertex)
277     Записывает в TransactionName значение LOCTEXT("SplitBowtieVerticesTransactionName", "Split Bowties")
279   Иначе
279     Если (SelectionType == FUVToolSelection::EType::Triangle)
281       Записывает в TransactionName значение LOCTEXT("SplitRegionsTransactionName", "Split Regions")
283 Вызывает EmitChangeAPI->BeginUndoTransaction(TransactionName)
285 Вызывает SelectionAPI->ClearSelections(false, true)
286 Перебор — for (const FUVToolSelection& Selection : Selections)
288   Объявляет — FUVToolSelection NewSelection;
289   Если (Selection.Type == FUVToolSelection::EType::Edge)
291     Обновляет bAllSucceeded операцией &= с ApplySplitEdges(Selection, NewSelection, *EmitChangeAPI, TransactionName)
293   Иначе
293     Если (Selection.Type == FUVToolSelection::EType::Vertex)
295       Обновляет bAllSucceeded операцией &= с ApplySplitBowtieVertices(Selection, NewSelection, *EmitChangeAPI, TransactionName)
297     Иначе
297       Если (Selection.Type == FUVToolSelection::EType::Triangle)
299         Обновляет bAllSucceeded операцией &= с ApplyConnectedRegionSplits(Selection, NewSelection, *EmitChangeAPI, TransactionName)
302   Если (!NewSelection.IsEmpty())
304     Вызывает NewSelections.Add(NewSelection)
308 Вызывает SelectionAPI->SetSelections(NewSelections, true, true)
310 Вызывает EmitChangeAPI->EndUndoTransaction()
312 Возвращает bAllSucceeded
```

<a id="sym-183066"></a>

## UUVToolAction::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Actions/UVToolAction.cpp, строка 14 · function

```
void UUVToolAction::Setup(UInteractiveToolManager * ToolManagerIn)
```

AST · строки 14–22

```
16 Записывает в ToolManager значение ToolManagerIn
18 Объявляет — UContextObjectStore* ContextStore = GetToolManager()->GetContextObjectStore();
19 Записывает в SelectionAPI значение ContextStore->FindContext<UUVToolSelectionAPI>()
20 Вызывает checkSlow(SelectionAPI)
21 Записывает в EmitChangeAPI значение ContextStore->FindContext<UUVToolEmitChangeAPI>()
```

<a id="sym-183067"></a>

## UUVToolAction::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Actions/UVToolAction.cpp, строка 24 · function

```
void UUVToolAction::Shutdown()
```

AST · строки 24–28

```
26 Записывает в SelectionAPI значение nullptr
27 Записывает в EmitChangeAPI значение nullptr
```

<a id="sym-183068"></a>

## UVToolContextObjectLocals::FUVEditorMeshChange::FUVEditorMeshChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 26 · function

```
UVToolContextObjectLocals::FUVEditorMeshChange::FUVEditorMeshChange(UUVEditorToolMeshInput * UVToolInputObjectIn,TUniquePtr<FDynamicMeshChange> UnwrapCanonicalMeshChangeIn)
```

AST · строки 26–32

```
27 Инициализирует — : UVToolInputObject(UVToolInputObjectIn) , UnwrapCanonicalMeshChange(MoveTemp(UnwrapCanonicalMeshChangeIn))
30 Вызывает ensure(UVToolInputObjectIn)
31 Вызывает ensure(UnwrapCanonicalMeshChange)
```

<a id="sym-183069"></a>

## UVToolContextObjectLocals::FUVEditorMeshChange::Apply

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 34 · function

```
void UVToolContextObjectLocals::FUVEditorMeshChange::Apply(UObject * Object)
```

AST · строки 34–38

```
36 Вызывает UnwrapCanonicalMeshChange->Apply(UVToolInputObject->UnwrapCanonical.Get(), false)
37 Вызывает UVToolInputObject->UpdateFromCanonicalUnwrapUsingMeshChange(*UnwrapCanonicalMeshChange)
```

<a id="sym-183070"></a>

## UVToolContextObjectLocals::FUVEditorMeshChange::Revert

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 40 · function

```
void UVToolContextObjectLocals::FUVEditorMeshChange::Revert(UObject * Object)
```

AST · строки 40–44

```
42 Вызывает UnwrapCanonicalMeshChange->Apply(UVToolInputObject->UnwrapCanonical.Get(), true)
43 Вызывает UVToolInputObject->UpdateFromCanonicalUnwrapUsingMeshChange(*UnwrapCanonicalMeshChange)
```

<a id="sym-183071"></a>

## UVToolContextObjectLocals::FUVEditorMeshChange::HasExpired

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 46 · function

```
bool UVToolContextObjectLocals::FUVEditorMeshChange::HasExpired(UObject * Object) const
```

AST · строки 46–49

```
48 Возвращает !(UVToolInputObject.IsValid() && UVToolInputObject->IsValid() && UnwrapCanonicalMeshChange)
```

<a id="sym-183072"></a>

## UVToolContextObjectLocals::FUVEditorMeshChange::ToString

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 52 · function

```
FString UVToolContextObjectLocals::FUVEditorMeshChange::ToString() const
```

Возвращает результат TEXT с аргументами "FUVEditorMeshChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает TEXT("FUVEditorMeshChange")
```

<a id="sym-183073"></a>

## UUVToolEmitChangeAPI::EmitToolIndependentChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 63 · function

```
void UUVToolEmitChangeAPI::EmitToolIndependentChange(UObject * TargetObject,TUniquePtr<FToolCommandChange> Change,const FText & Description)
```

AST · строки 63–66

```
65 Вызывает ToolManager->GetContextTransactionsAPI()->AppendChange(TargetObject, MoveTemp(Change), Description)
```

<a id="sym-183074"></a>

## UUVToolEmitChangeAPI::EmitToolIndependentUnwrapCanonicalChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 68 · function

```
void UUVToolEmitChangeAPI::EmitToolIndependentUnwrapCanonicalChange(UUVEditorToolMeshInput * InputObject,TUniquePtr<FDynamicMeshChange> UnwrapCanonicalMeshChange,const FText & Description)
```

AST · строки 68–73

```
71 Вызывает ToolManager->GetContextTransactionsAPI()->AppendChange(InputObject, MakeUnique<UVToolContextObjectLocals::FUVEditorMeshChange>(InputObject, MoveTemp(UnwrapCanonicalMeshChange)), Description)
```

<a id="sym-183075"></a>

## UUVToolEmitChangeAPI::EmitToolDependentChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 75 · function

```
void UUVToolEmitChangeAPI::EmitToolDependentChange(UObject * TargetObject,TUniquePtr<FToolCommandChange> Change,const FText & Description)
```

AST · строки 75–79

```
78 Вызывает ToolManager->EmitObjectChange(TargetObject, MoveTemp(Change), Description)
```

<a id="sym-183076"></a>

## UUVToolLivePreviewAPI::Initialize

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 81 · function

```
void UUVToolLivePreviewAPI::Initialize(UWorld * WorldIn,UInputRouter * RouterIn,TUniqueFunction<void (FViewCameraState & CameraStateOut)> GetLivePreviewCameraStateFuncIn,TUniqueFunction<void (const FAxisAlignedBox3d & BoundingBox)> SetLivePreviewCameraToLookAtVolumeFuncIn,TUniqueFunction<void (const EMouseCursor::Type Cursor,bool bEnableOverride)> SetCursorOverrideFuncIn,UInteractiveGizmoManager * GizmoManagerIn)
```

AST · строки 81–93

```
87 Записывает в World значение WorldIn
88 Записывает в InputRouter значение RouterIn
89 Записывает в GetLivePreviewCameraStateFunc значение MoveTemp(GetLivePreviewCameraStateFuncIn)
90 Записывает в SetLivePreviewCameraToLookAtVolumeFunc значение MoveTemp(SetLivePreviewCameraToLookAtVolumeFuncIn)
91 Записывает в SetCursorOverrideFunc значение MoveTemp(SetCursorOverrideFuncIn)
92 Записывает в GizmoManager значение GizmoManagerIn
```

<a id="sym-183077"></a>

## UUVToolLivePreviewAPI::OnToolEnded

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 95 · function

```
void UUVToolLivePreviewAPI::OnToolEnded(UInteractiveTool * DeadTool)
```

AST · строки 95–100

```
97 Вызывает OnDrawHUD.RemoveAll(DeadTool)
98 Вызывает OnRender.RemoveAll(DeadTool)
99 Вызывает ClearCursorOverride()
```

<a id="sym-183078"></a>

## FUDIMBlock::BlockU

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 102 · function

```
int32 FUDIMBlock::BlockU() const
```

AST · строки 102–107

```
104 Объявляет — int32 BlockU, BlockV;
105 Вызывает UE::TextureUtilitiesCommon::ExtractUDIMCoordinates(UDIM, BlockU, BlockV)
106 Возвращает BlockU
```

<a id="sym-183079"></a>

## FUDIMBlock::BlockV

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 109 · function

```
int32 FUDIMBlock::BlockV() const
```

AST · строки 109–114

```
111 Объявляет — int32 BlockU, BlockV;
112 Вызывает UE::TextureUtilitiesCommon::ExtractUDIMCoordinates(UDIM, BlockU, BlockV)
113 Возвращает BlockV
```

<a id="sym-183080"></a>

## FUDIMBlock::SetFromBlocks

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 116 · function

```
void FUDIMBlock::SetFromBlocks(int32 BlockU,int32 BlockV)
```

AST · строки 116–119

```
118 Записывает в UDIM значение UE::TextureUtilitiesCommon::GetUDIMIndex(BlockU, BlockV)
```

<a id="sym-183081"></a>

## UUVToolAABBTreeStorage::Set

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 121 · function

```
void UUVToolAABBTreeStorage::Set(FDynamicMesh3 * MeshKey,TSharedPtr<FDynamicMeshAABBTree3> Tree,UUVEditorToolMeshInput * InputObject)
```

AST · строки 121–133

```
124 Вызывает AABBTreeStorage.Add(MeshKey, TreeInputObjectPair(Tree, InputObject))
125 Вызывает InputObject->OnCanonicalModified.AddWeakLambda(this, [MeshKey, Tree] (UUVEditorToolMeshInput* InputObject, const UUVEditorToolMeshInput::FCanonicalModifiedInfo& Info) { if (InputObject->UnwrapCanonical.Get() == MeshKey || (Info.bAppliedMeshShapeChanged && InputObject->AppliedCanonical.Get() == MeshKey)) { Tree->Build(); } })
```

<a id="sym-183082"></a>

## UUVToolAABBTreeStorage::Set::__anon95a90f500102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 126 · function

```
UUVToolAABBTreeStorage::Set::__anon95a90f500102(UUVEditorToolMeshInput* InputObject, const UUVEditorToolMeshInput::FCanonicalModifiedInfo& Info)
```

Лямбда AST · строки 126–132

```
125 Захват лямбды — [MeshKey, Tree]
127 Если (InputObject->UnwrapCanonical.Get() == MeshKey || (Info.bAppliedMeshShapeChanged && InputObject->AppliedCanonical.Get() == MeshKey))
130   Вызывает Tree->Build()
```

<a id="sym-183083"></a>

## UUVToolAABBTreeStorage::Get

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 135 · function

```
TSharedPtr<FDynamicMeshAABBTree3> UUVToolAABBTreeStorage::Get(FDynamicMesh3 * MeshKey)
```

AST · строки 135–139

```
137 Объявляет — TreeInputObjectPair* FoundPtr = AABBTreeStorage.Find(MeshKey);
138 Возвращает FoundPtr ? FoundPtr->Key : nullptr
```

<a id="sym-183084"></a>

## UUVToolAABBTreeStorage::Remove

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 141 · function

```
void UUVToolAABBTreeStorage::Remove(FDynamicMesh3 * MeshKey)
```

AST · строки 141–154

```
143 Объявляет — TreeInputObjectPair* Result = AABBTreeStorage.Find(MeshKey);
144 Если (!Result)
146   Завершает вызов без значения
148 Если (Result->Value.IsValid())
150   Вызывает Result->Value->OnCanonicalModified.RemoveAll(this)
153 Вызывает AABBTreeStorage.Remove(MeshKey)
```

<a id="sym-183085"></a>

## UUVToolAABBTreeStorage::RemoveByPredicate

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 156 · function

```
void UUVToolAABBTreeStorage::RemoveByPredicate(TUniqueFunction<bool (const FDynamicMesh3 * Mesh,TWeakObjectPtr<UUVEditorToolMeshInput> InputObject,TSharedPtr<FDynamicMeshAABBTree3> Tree)> Predicate)
```

AST · строки 156–172

```
160 Цикл — for (auto It = AABBTreeStorage.CreateIterator(); It; ++It)
162   Объявляет — TWeakObjectPtr<UUVEditorToolMeshInput> InputObject = It->Value.Value;
163   Если (Predicate(It->Key, InputObject, It->Value.Key))
165     Если (InputObject.IsValid())
167       Вызывает InputObject->OnCanonicalModified.RemoveAll(this)
169     Вызывает It.RemoveCurrent()
```

<a id="sym-183086"></a>

## UUVToolAABBTreeStorage::Empty

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 174 · function

```
void UUVToolAABBTreeStorage::Empty()
```

AST · строки 174–185

```
176 Перебор — for (TPair<FDynamicMesh3*, TreeInputObjectPair>& MapPair : AABBTreeStorage)
178   Объявляет — TWeakObjectPtr<UUVEditorToolMeshInput> InputObject = MapPair.Value.Value;
179   Если (InputObject.IsValid())
181     Вызывает InputObject->OnCanonicalModified.RemoveAll(this)
184 Вызывает AABBTreeStorage.Empty()
```

<a id="sym-183087"></a>

## UUVToolAABBTreeStorage::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ContextObjects/UVToolContextObjects.cpp, строка 187 · function

```
void UUVToolAABBTreeStorage::Shutdown()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает Empty()
```

<a id="sym-183088"></a>

## FBasicLineSetSceneProxy::FBasicLineSetSceneProxy

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 30 · function

```
FBasicLineSetSceneProxy::FBasicLineSetSceneProxy(BasicLineSetComponent * Component)
```

AST · строки 30–130

```
31 Инициализирует — : FPrimitiveSceneProxy(Component), MaterialRelevance(Component->GetMaterialRelevance(GetScene().GetShaderPlatform())), VertexFactory(GetScene().GetFeatureLevel(), "FLineSetSceneProxy")
35 Объявляет — const int32 NumLineVertices = Component->NumElements() * 4;
36 Объявляет — const int32 NumLineIndices = Component->NumElements() * 6;
37 Объявляет — const int32 TotalNumVertices = NumLineVertices;
38 Объявляет — const int32 TotalNumIndices = NumLineIndices;
39 Объявляет — constexpr int32 NumTextureCoordinates = 1;
41 Вызывает VertexBuffers.PositionVertexBuffer.Init(TotalNumVertices)
42 Вызывает VertexBuffers.StaticMeshVertexBuffer.Init(TotalNumVertices, NumTextureCoordinates)
43 Вызывает VertexBuffers.ColorVertexBuffer.Init(TotalNumVertices)
44 Вызывает IndexBuffer.Indices.SetNumUninitialized(TotalNumIndices)
50 Если (Component->NumElements() > 0)
52   Вызывает MeshBatchDatas.Emplace()
53   Объявляет — FBasicLineSetMeshBatchData& MeshBatchData = MeshBatchDatas.Last();
54   Записывает в MeshBatchData.MinVertexIndex значение 0
55   Записывает в MeshBatchData.MaxVertexIndex значение NumLineVertices - 1
56   Записывает в MeshBatchData.StartIndex значение 0
57   Записывает в MeshBatchData.NumPrimitives значение Component->NumElements() * 2
58   Если (Component->GetMaterial(0) != nullptr)
60     Записывает в MeshBatchData.MaterialProxy значение Component->GetMaterial(0)->GetRenderProxy()
62   Иначе
64     Записывает в MeshBatchData.MaterialProxy значение UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
67   Объявляет — const TArray<typename BasicLineSetComponent::GeometryType>& Lines = Component->Elements;
72   Объявляет — const FColor Color = FLinearColor::FromSRGBColor(Component->Color).ToFColor(false);
74   Объявляет — const FVector2f UV(Component->Size, Component->DepthBias);
76   Вызывает ParallelFor(Component->NumElements(), [&](int32 i) { const int32 VertexBufferIndex = 4 * i; const int32 IndexBufferIndex = 6 * i; const int32 LineSize = BasicLineSetComponent::ElementSize; const FVector3f LineDirection = ToFVector3f(Lines[i * LineSize + 1] - Lines[i * LineSize + 0]).GetSafeNormal(); VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 0) = ToFVector3f(Lines[i * LineSize + 0]); VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 1) = ToFVector3f(Lines[i * LineSize + 1]); VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 2) = ToFVector3f(Lines[i * LineSize + 1]); VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 3) = ToFVector3f(Lines[i * LineSize + 0]); VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 0, FVector3f::ZeroVector, FVector3f::ZeroVector, (FVector3f)-LineDirection); VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 1, FVector3f::ZeroVector, FVector3f::ZeroVector, (FVector3f)-LineDirection); VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 2, FVector3f::ZeroVector, FVector3f::ZeroVector, (FVector3f)LineDirection); VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 3, FVector3f::ZeroVector, FVector3f::ZeroVector, (FVector3f)LineDirection); VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 0, 0, UV); VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 1, 0, UV); VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 2, 0, UV); VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 3, 0, UV); VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 0) = Color; VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 1) = Color; VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 2) = Color; VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 3) = Color; IndexBuffer.Indices[IndexBufferIndex + 0] = VertexBufferIndex + 0; IndexBuffer.Indices[IndexBufferIndex + 1] = VertexBufferIndex + 1; IndexBuffer.Indices[IndexBufferIndex + 2] = VertexBufferIndex + 2; IndexBuffer.Indices[IndexBufferIndex + 3] = VertexBufferIndex + 2; IndexBuffer.Indices[IndexBufferIndex + 4] = VertexBufferIndex + 3; IndexBuffer.Indices[IndexBufferIndex + 5] = VertexBufferIndex + 0; })
112   Вызывает ENQUEUE_RENDER_COMMAND(OverlayVertexBuffersInit)( [this](FRHICommandListImmediate& RHICmdList) { VertexBuffers.PositionVertexBuffer.InitResource(RHICmdList); VertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList); VertexBuffers.ColorVertexBuffer.InitResource(RHICmdList); FLocalVertexFactory::FDataType Data; VertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&VertexFactory, Data); VertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&VertexFactory, Data); VertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&VertexFactory, Data); VertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&VertexFactory, Data); VertexFactory.SetData(RHICmdList, Data); VertexFactory.InitResource(RHICmdList); IndexBuffer.InitResource(RHICmdList); })
```

<a id="sym-183089"></a>

## FBasicLineSetSceneProxy::FBasicLineSetSceneProxy::__anon710b365e0102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 77 · function

```
FBasicLineSetSceneProxy::FBasicLineSetSceneProxy::__anon710b365e0102(int32 i)
```

Лямбда AST · строки 77–110

```
76 Захват лямбды — [&]
78 Объявляет — const int32 VertexBufferIndex = 4 * i;
79 Объявляет — const int32 IndexBufferIndex = 6 * i;
80 Объявляет — const int32 LineSize = BasicLineSetComponent::ElementSize;
82 Объявляет — const FVector3f LineDirection = ToFVector3f(Lines[i * LineSize + 1] - Lines[i * LineSize + 0]).GetSafeNormal();
84 Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 0) значение ToFVector3f(Lines[i * LineSize + 0])
85 Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 1) значение ToFVector3f(Lines[i * LineSize + 1])
86 Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 2) значение ToFVector3f(Lines[i * LineSize + 1])
87 Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 3) значение ToFVector3f(Lines[i * LineSize + 0])
89 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 0, FVector3f::ZeroVector, FVector3f::ZeroVector, (FVector3f)-LineDirection)
90 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 1, FVector3f::ZeroVector, FVector3f::ZeroVector, (FVector3f)-LineDirection)
91 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 2, FVector3f::ZeroVector, FVector3f::ZeroVector, (FVector3f)LineDirection)
92 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 3, FVector3f::ZeroVector, FVector3f::ZeroVector, (FVector3f)LineDirection)
94 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 0, 0, UV)
95 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 1, 0, UV)
96 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 2, 0, UV)
97 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 3, 0, UV)
99 Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 0) значение Color
100 Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 1) значение Color
101 Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 2) значение Color
102 Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 3) значение Color
104 Записывает в IndexBuffer.Indices[IndexBufferIndex + 0] значение VertexBufferIndex + 0
105 Записывает в IndexBuffer.Indices[IndexBufferIndex + 1] значение VertexBufferIndex + 1
106 Записывает в IndexBuffer.Indices[IndexBufferIndex + 2] значение VertexBufferIndex + 2
107 Записывает в IndexBuffer.Indices[IndexBufferIndex + 3] значение VertexBufferIndex + 2
108 Записывает в IndexBuffer.Indices[IndexBufferIndex + 4] значение VertexBufferIndex + 3
109 Записывает в IndexBuffer.Indices[IndexBufferIndex + 5] значение VertexBufferIndex + 0
```

<a id="sym-183090"></a>

## FBasicLineSetSceneProxy::FBasicLineSetSceneProxy::__anon710b365e0202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 114 · function

```
FBasicLineSetSceneProxy::FBasicLineSetSceneProxy::__anon710b365e0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 114–128

```
113 Захват лямбды — [this]
115 Вызывает VertexBuffers.PositionVertexBuffer.InitResource(RHICmdList)
116 Вызывает VertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList)
117 Вызывает VertexBuffers.ColorVertexBuffer.InitResource(RHICmdList)
119 Объявляет — FLocalVertexFactory::FDataType Data;
120 Вызывает VertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&VertexFactory, Data)
121 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&VertexFactory, Data)
122 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&VertexFactory, Data)
123 Вызывает VertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&VertexFactory, Data)
124 Вызывает VertexFactory.SetData(RHICmdList, Data)
126 Вызывает VertexFactory.InitResource(RHICmdList)
127 Вызывает IndexBuffer.InitResource(RHICmdList)
```

<a id="sym-183091"></a>

## FBasicLineSetSceneProxy::~FBasicLineSetSceneProxy

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 132 · function

```
FBasicLineSetSceneProxy::~FBasicLineSetSceneProxy()
```

AST · строки 132–139

```
134 Вызывает VertexBuffers.PositionVertexBuffer.ReleaseResource()
135 Вызывает VertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
136 Вызывает VertexBuffers.ColorVertexBuffer.ReleaseResource()
137 Вызывает IndexBuffer.ReleaseResource()
138 Вызывает VertexFactory.ReleaseResource()
```

<a id="sym-183092"></a>

## FBasicLineSetSceneProxy::GetDynamicMeshElements

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 141 · function

```
void FBasicLineSetSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 141–174

```
143 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OverlaySceneProxy_GetDynamicMeshElements)
145 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
147   Если (VisibilityMap & (1 << ViewIndex))
149     Перебор — for (const FBasicLineSetMeshBatchData& MeshBatchData : MeshBatchDatas)
151       Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
152       Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
153       Записывает в BatchElement.IndexBuffer значение &IndexBuffer
154       Записывает в Mesh.bWireframe значение false
155       Записывает в Mesh.VertexFactory значение &VertexFactory
156       Записывает в Mesh.MaterialRenderProxy значение MeshBatchData.MaterialProxy
158       Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
159       Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), GetLocalToWorld(), GetLocalToWorld(), GetBounds(), GetLocalBounds(), true, false, AlwaysHasVelocity())
160       Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
162       Записывает в BatchElement.FirstIndex значение MeshBatchData.StartIndex
163       Записывает в BatchElement.NumPrimitives значение MeshBatchData.NumPrimitives
164       Записывает в BatchElement.MinVertexIndex значение MeshBatchData.MinVertexIndex
165       Записывает в BatchElement.MaxVertexIndex значение MeshBatchData.MaxVertexIndex
166       Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
167       Записывает в Mesh.Type значение PT_TriangleList
168       Записывает в Mesh.DepthPriorityGroup значение SDPG_World
169       Записывает в Mesh.bCanApplyViewModeOverrides значение false
170       Вызывает Collector.AddMesh(ViewIndex, Mesh)
```

<a id="sym-183093"></a>

## FBasicLineSetSceneProxy::GetViewRelevance

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 176 · function

```
FPrimitiveViewRelevance FBasicLineSetSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 176–189

```
178 Объявляет — FPrimitiveViewRelevance Result;
179 Записывает в Result.bDrawRelevance значение IsShown(View)
180 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
181 Записывает в Result.bDynamicRelevance значение true
182 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
183 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
184 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
185 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
186 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
187 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
188 Возвращает Result
```

<a id="sym-183094"></a>

## FBasicLineSetSceneProxy::CanBeOccluded

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 191 · function

```
bool FBasicLineSetSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 191–194

```
193 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-183095"></a>

## FBasicLineSetSceneProxy::GetMemoryFootprint

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 196 · function

```
uint32 FBasicLineSetSceneProxy::GetMemoryFootprint() const
```

AST · строки 196–196

```
196 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-183096"></a>

## FBasicLineSetSceneProxy::GetTypeHash

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 198 · function

```
SIZE_T FBasicLineSetSceneProxy::GetTypeHash() const
```

AST · строки 198–202

```
200 Объявляет — static SIZE_T UniquePointer;
201 Возвращает reinterpret_cast<SIZE_T>(&UniquePointer)
```

<a id="sym-183097"></a>

## FBasicLineSetSceneProxy::ToFVector3f

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 207 · function

```
FVector3f FBasicLineSetSceneProxy::ToFVector3f(const FVector2f & Vector)
```

Возвращает результат FVector3f с аргументами Vector.X, Vector.Y, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–207

```
207 Возвращает FVector3f(Vector.X, Vector.Y, 0.0f)
```

<a id="sym-183098"></a>

## FBasicLineSetSceneProxy::ToFVector3f

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 208 · function

```
FVector3f FBasicLineSetSceneProxy::ToFVector3f(const FVector3f & Vector)
```

AST · строки 208–208

```
208 Возвращает Vector
```

<a id="sym-183099"></a>

## UBasicLineSetComponentBase::UBasicLineSetComponentBase

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 218 · function

```
UBasicLineSetComponentBase::UBasicLineSetComponentBase()
```

AST · строки 218–225

```
220 Записывает в CastShadow значение false
221 Записывает в bSelectable значение false
222 Записывает в PrimaryComponentTick.bCanEverTick значение false
224 Вызывает UPrimitiveComponent::SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
```

<a id="sym-183100"></a>

## UBasicLineSetComponentBase::ClearComponent

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 227 · function

```
void UBasicLineSetComponentBase::ClearComponent()
```

AST · строки 227–231

```
229 Вызывает MarkRenderStateDirty()
230 Записывает в bBoundsDirty значение true
```

<a id="sym-183101"></a>

## UBasicLineSetComponentBase::SetLineMaterial

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 234 · function

```
void UBasicLineSetComponentBase::SetLineMaterial(UMaterialInterface * InLineMaterial)
```

AST · строки 234–238

```
236 Записывает в LineMaterial значение InLineMaterial
237 Вызывает UMeshComponent::SetMaterial(0, InLineMaterial)
```

<a id="sym-183102"></a>

## UBasicLineSetComponentBase::SetLineSetParameters

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 240 · function

```
void UBasicLineSetComponentBase::SetLineSetParameters(FColor InColor,float InSize,float InDepthBias)
```

AST · строки 240–246

```
242 Записывает в Color значение InColor
243 Записывает в Size значение InSize
244 Записывает в DepthBias значение InDepthBias
245 Записывает в bBoundsDirty значение true
```

<a id="sym-183103"></a>

## UBasicLineSetComponentBase::SetColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 248 · function

```
void UBasicLineSetComponentBase::SetColor(const FColor InColor)
```

Выполняет присваивание Color из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 248–251

```
250 Записывает в Color значение InColor
```

<a id="sym-183104"></a>

## UBasicLineSetComponentBase::SetLineThickness

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 253 · function

```
void UBasicLineSetComponentBase::SetLineThickness(const float InSize)
```

AST · строки 253–257

```
255 Записывает в Size значение InSize
256 Записывает в bBoundsDirty значение true
```

<a id="sym-183105"></a>

## UBasic2DLineSetComponent::CreateSceneProxy

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 260 · function

```
FPrimitiveSceneProxy * UBasic2DLineSetComponent::CreateSceneProxy()
```

AST · строки 260–263

```
262 Возвращает Elements.Num() > 0 ? new FBasicLineSetSceneProxy(this) : nullptr
```

<a id="sym-183106"></a>

## UBasic3DLineSetComponent::CreateSceneProxy

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicLineSetComponent.cpp, строка 265 · function

```
FPrimitiveSceneProxy * UBasic3DLineSetComponent::CreateSceneProxy()
```

AST · строки 265–268

```
267 Возвращает Elements.Num() > 0 ? new FBasicLineSetSceneProxy(this) : nullptr
```

<a id="sym-183107"></a>

## FBasicPointSetSceneProxy::FBasicPointSetSceneProxy

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 30 · function

```
FBasicPointSetSceneProxy::FBasicPointSetSceneProxy(BasicPointSetComponent * Component)
```

AST · строки 30–122

```
31 Инициализирует — : FPrimitiveSceneProxy(Component), MaterialRelevance(Component->GetMaterialRelevance(GetScene().GetShaderPlatform())), VertexFactory(GetScene().GetFeatureLevel(), "FPointSetSceneProxy")
35 Объявляет — const int32 NumPointVertices = Component->NumElements() * 4;
36 Объявляет — const int32 NumPointIndices = Component->NumElements() * 6;
37 Объявляет — const int32 TotalNumVertices = NumPointVertices;
38 Объявляет — const int32 TotalNumIndices = NumPointIndices;
39 Объявляет — constexpr int32 NumTextureCoordinates = 1;
41 Вызывает VertexBuffers.PositionVertexBuffer.Init(TotalNumVertices)
42 Вызывает VertexBuffers.StaticMeshVertexBuffer.Init(TotalNumVertices, NumTextureCoordinates)
43 Вызывает VertexBuffers.ColorVertexBuffer.Init(TotalNumVertices)
44 Вызывает IndexBuffer.Indices.SetNumUninitialized(TotalNumIndices)
50 Если (Component->NumElements() > 0)
52   Вызывает MeshBatchDatas.Emplace()
53   Объявляет — FBasicPointSetMeshBatchData& MeshBatchData = MeshBatchDatas.Last();
54   Записывает в MeshBatchData.MinVertexIndex значение 0
55   Записывает в MeshBatchData.MaxVertexIndex значение NumPointVertices - 1
56   Записывает в MeshBatchData.StartIndex значение 0
57   Записывает в MeshBatchData.NumPrimitives значение Component->NumElements() * 2
58   Если (Component->GetMaterial(0) != nullptr)
60     Записывает в MeshBatchData.MaterialProxy значение Component->GetMaterial(0)->GetRenderProxy()
62   Иначе
64     Записывает в MeshBatchData.MaterialProxy значение UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
67   Объявляет — const FVector TangentVectors[4] = { FVector(1.0f, -1.0f, 0.0f), FVector(1.0f, 1.0f, 0.0f), FVector(-1.0f, 1.0f, 0.0f), FVector(-1.0f, -1.0f, 0.0f) };
74   Объявляет — const TArray<typename BasicPointSetComponent::GeometryType>& Points = Component->Elements;
79   Объявляет — const FColor Color = FLinearColor::FromSRGBColor(Component->Color).ToFColor(false);
81   Объявляет — const FVector2f UV(Component->Size, Component->DepthBias);
83   Вызывает ParallelFor(Component->NumElements(), [&](int32 i) { const int32 VertexBufferIndex = 4 * i; const int32 IndexBufferIndex = 6 * i; for (int j = 0; j < 4; ++j) { VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + j) = ToFVector3f(Points[i]); VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + j, 0, UV); VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + j) = Color; VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + j, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(TangentVectors[j])); } IndexBuffer.Indices[IndexBufferIndex + 0] = VertexBufferIndex + 0; IndexBuffer.Indices[IndexBufferIndex + 1] = VertexBufferIndex + 1; IndexBuffer.Indices[IndexBufferIndex + 2] = VertexBufferIndex + 2; IndexBuffer.Indices[IndexBufferIndex + 3] = VertexBufferIndex + 2; IndexBuffer.Indices[IndexBufferIndex + 4] = VertexBufferIndex + 3; IndexBuffer.Indices[IndexBufferIndex + 5] = VertexBufferIndex + 0; })
105 Вызывает ENQUEUE_RENDER_COMMAND(OverlayVertexBuffersInit)( [this](FRHICommandListImmediate& RHICmdList) { VertexBuffers.PositionVertexBuffer.InitResource(RHICmdList); VertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList); VertexBuffers.ColorVertexBuffer.InitResource(RHICmdList); FLocalVertexFactory::FDataType Data; VertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&VertexFactory, Data); VertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&VertexFactory, Data); VertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&VertexFactory, Data); VertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&VertexFactory, Data); VertexFactory.SetData(RHICmdList, Data); VertexFactory.InitResource(RHICmdList); IndexBuffer.InitResource(RHICmdList); })
```

<a id="sym-183108"></a>

## FBasicPointSetSceneProxy::FBasicPointSetSceneProxy::__anon98e614c00102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 84 · function

```
FBasicPointSetSceneProxy::FBasicPointSetSceneProxy::__anon98e614c00102(int32 i)
```

Лямбда AST · строки 84–102

```
83 Захват лямбды — [&]
85 Объявляет — const int32 VertexBufferIndex = 4 * i;
86 Объявляет — const int32 IndexBufferIndex = 6 * i;
88 Цикл — for (int j = 0; j < 4; ++j)
90   Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + j) значение ToFVector3f(Points[i])
91   Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + j, 0, UV)
92   Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + j) значение Color
93   Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + j, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(TangentVectors[j]))
96 Записывает в IndexBuffer.Indices[IndexBufferIndex + 0] значение VertexBufferIndex + 0
97 Записывает в IndexBuffer.Indices[IndexBufferIndex + 1] значение VertexBufferIndex + 1
98 Записывает в IndexBuffer.Indices[IndexBufferIndex + 2] значение VertexBufferIndex + 2
99 Записывает в IndexBuffer.Indices[IndexBufferIndex + 3] значение VertexBufferIndex + 2
100 Записывает в IndexBuffer.Indices[IndexBufferIndex + 4] значение VertexBufferIndex + 3
101 Записывает в IndexBuffer.Indices[IndexBufferIndex + 5] значение VertexBufferIndex + 0
```

<a id="sym-183109"></a>

## FBasicPointSetSceneProxy::FBasicPointSetSceneProxy::__anon98e614c00202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 107 · function

```
FBasicPointSetSceneProxy::FBasicPointSetSceneProxy::__anon98e614c00202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 107–121

```
106 Захват лямбды — [this]
108 Вызывает VertexBuffers.PositionVertexBuffer.InitResource(RHICmdList)
109 Вызывает VertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList)
110 Вызывает VertexBuffers.ColorVertexBuffer.InitResource(RHICmdList)
112 Объявляет — FLocalVertexFactory::FDataType Data;
113 Вызывает VertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&VertexFactory, Data)
114 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&VertexFactory, Data)
115 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&VertexFactory, Data)
116 Вызывает VertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&VertexFactory, Data)
117 Вызывает VertexFactory.SetData(RHICmdList, Data)
119 Вызывает VertexFactory.InitResource(RHICmdList)
120 Вызывает IndexBuffer.InitResource(RHICmdList)
```

<a id="sym-183110"></a>

## FBasicPointSetSceneProxy::~FBasicPointSetSceneProxy

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 124 · function

```
FBasicPointSetSceneProxy::~FBasicPointSetSceneProxy()
```

AST · строки 124–131

```
126 Вызывает VertexBuffers.PositionVertexBuffer.ReleaseResource()
127 Вызывает VertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
128 Вызывает VertexBuffers.ColorVertexBuffer.ReleaseResource()
129 Вызывает IndexBuffer.ReleaseResource()
130 Вызывает VertexFactory.ReleaseResource()
```

<a id="sym-183111"></a>

## FBasicPointSetSceneProxy::GetDynamicMeshElements

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 133 · function

```
void FBasicPointSetSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 133–166

```
135 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OverlaySceneProxy_GetDynamicMeshElements)
137 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
139   Если (VisibilityMap & (1 << ViewIndex))
141     Перебор — for (const FBasicPointSetMeshBatchData& MeshBatchData : MeshBatchDatas)
143       Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
144       Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
145       Записывает в BatchElement.IndexBuffer значение &IndexBuffer
146       Записывает в Mesh.bWireframe значение false
147       Записывает в Mesh.VertexFactory значение &VertexFactory
148       Записывает в Mesh.MaterialRenderProxy значение MeshBatchData.MaterialProxy
150       Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
151       Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), GetLocalToWorld(), GetLocalToWorld(), GetBounds(), GetLocalBounds(), true, false, AlwaysHasVelocity())
152       Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
154       Записывает в BatchElement.FirstIndex значение MeshBatchData.StartIndex
155       Записывает в BatchElement.NumPrimitives значение MeshBatchData.NumPrimitives
156       Записывает в BatchElement.MinVertexIndex значение MeshBatchData.MinVertexIndex
157       Записывает в BatchElement.MaxVertexIndex значение MeshBatchData.MaxVertexIndex
158       Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
159       Записывает в Mesh.Type значение PT_TriangleList
160       Записывает в Mesh.DepthPriorityGroup значение SDPG_World
161       Записывает в Mesh.bCanApplyViewModeOverrides значение false
162       Вызывает Collector.AddMesh(ViewIndex, Mesh)
```

<a id="sym-183112"></a>

## FBasicPointSetSceneProxy::GetViewRelevance

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 168 · function

```
FPrimitiveViewRelevance FBasicPointSetSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 168–181

```
170 Объявляет — FPrimitiveViewRelevance Result;
171 Записывает в Result.bDrawRelevance значение IsShown(View)
172 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
173 Записывает в Result.bDynamicRelevance значение true
174 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
175 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
176 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
177 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
178 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
179 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
180 Возвращает Result
```

<a id="sym-183113"></a>

## FBasicPointSetSceneProxy::CanBeOccluded

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 183 · function

```
bool FBasicPointSetSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 183–186

```
185 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-183114"></a>

## FBasicPointSetSceneProxy::GetMemoryFootprint

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 188 · function

```
uint32 FBasicPointSetSceneProxy::GetMemoryFootprint() const
```

AST · строки 188–188

```
188 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-183115"></a>

## FBasicPointSetSceneProxy::GetTypeHash

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 190 · function

```
SIZE_T FBasicPointSetSceneProxy::GetTypeHash() const
```

AST · строки 190–194

```
192 Объявляет — static SIZE_T UniquePointer;
193 Возвращает reinterpret_cast<SIZE_T>(&UniquePointer)
```

<a id="sym-183116"></a>

## FBasicPointSetSceneProxy::ToFVector3f

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 199 · function

```
FVector3f FBasicPointSetSceneProxy::ToFVector3f(const FVector2f & Vector)
```

Возвращает результат FVector3f с аргументами Vector.X, Vector.Y, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает FVector3f(Vector.X, Vector.Y, 0.0f)
```

<a id="sym-183117"></a>

## FBasicPointSetSceneProxy::ToFVector3f

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 200 · function

```
FVector3f FBasicPointSetSceneProxy::ToFVector3f(const FVector3f & Vector)
```

AST · строки 200–200

```
200 Возвращает Vector
```

<a id="sym-183118"></a>

## UBasicPointSetComponentBase::UBasicPointSetComponentBase

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 209 · function

```
UBasicPointSetComponentBase::UBasicPointSetComponentBase()
```

AST · строки 209–216

```
211 Записывает в CastShadow значение false
212 Записывает в bSelectable значение false
213 Записывает в PrimaryComponentTick.bCanEverTick значение false
215 Вызывает UPrimitiveComponent::SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
```

<a id="sym-183119"></a>

## UBasicPointSetComponentBase::ClearComponent

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 218 · function

```
void UBasicPointSetComponentBase::ClearComponent()
```

AST · строки 218–222

```
220 Вызывает MarkRenderStateDirty()
221 Записывает в bBoundsDirty значение true
```

<a id="sym-183120"></a>

## UBasicPointSetComponentBase::SetPointMaterial

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 225 · function

```
void UBasicPointSetComponentBase::SetPointMaterial(UMaterialInterface * InPointMaterial)
```

AST · строки 225–229

```
227 Записывает в PointMaterial значение InPointMaterial
228 Вызывает UMeshComponent::SetMaterial(0, InPointMaterial)
```

<a id="sym-183121"></a>

## UBasicPointSetComponentBase::SetPointSetParameters

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 231 · function

```
void UBasicPointSetComponentBase::SetPointSetParameters(FColor InColor,float InSize,float InDepthBias)
```

AST · строки 231–237

```
233 Записывает в Color значение InColor
234 Записывает в Size значение InSize
235 Записывает в DepthBias значение InDepthBias
236 Записывает в bBoundsDirty значение true
```

<a id="sym-183122"></a>

## UBasicPointSetComponentBase::SetColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 239 · function

```
void UBasicPointSetComponentBase::SetColor(const FColor InColor)
```

Выполняет присваивание Color из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 239–242

```
241 Записывает в Color значение InColor
```

<a id="sym-183123"></a>

## UBasicPointSetComponentBase::SetPointSize

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 244 · function

```
void UBasicPointSetComponentBase::SetPointSize(const float InSize)
```

AST · строки 244–248

```
246 Записывает в Size значение InSize
247 Записывает в bBoundsDirty значение true
```

<a id="sym-183124"></a>

## UBasic2DPointSetComponent::CreateSceneProxy

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 251 · function

```
FPrimitiveSceneProxy * UBasic2DPointSetComponent::CreateSceneProxy()
```

AST · строки 251–254

```
253 Возвращает Elements.Num() > 0 ? new FBasicPointSetSceneProxy(this) : nullptr
```

<a id="sym-183125"></a>

## UBasic3DPointSetComponent::CreateSceneProxy

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicPointSetComponent.cpp, строка 256 · function

```
FPrimitiveSceneProxy * UBasic3DPointSetComponent::CreateSceneProxy()
```

AST · строки 256–259

```
258 Возвращает Elements.Num() > 0 ? new FBasicPointSetSceneProxy(this) : nullptr
```

<a id="sym-183126"></a>

## FBasicTriangleSetSceneProxy::FBasicTriangleSetSceneProxy

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicTriangleSetComponent.cpp, строка 30 · function

```
FBasicTriangleSetSceneProxy::FBasicTriangleSetSceneProxy(BasicTriangleSetComponent * Component)
```

AST · строки 30–119

```
31 Инициализирует — : FPrimitiveSceneProxy(Component), MaterialRelevance(Component->GetMaterialRelevance(GetScene().GetShaderPlatform())), VertexFactory(GetScene().GetFeatureLevel(), "FTriangleSetSceneProxy")
35 Объявляет — const int32 NumTriangleVertices = Component->NumElements() * 3;
36 Объявляет — const int32 NumTriangleIndices = Component->NumElements() * 3;
37 Объявляет — const int32 TotalNumVertices = NumTriangleVertices;
38 Объявляет — const int32 TotalNumIndices = NumTriangleIndices;
39 Объявляет — constexpr int32 NumTextureCoordinates = 1;
41 Вызывает VertexBuffers.PositionVertexBuffer.Init(TotalNumVertices)
42 Вызывает VertexBuffers.StaticMeshVertexBuffer.Init(TotalNumVertices, NumTextureCoordinates)
43 Вызывает VertexBuffers.ColorVertexBuffer.Init(TotalNumVertices)
44 Вызывает IndexBuffer.Indices.SetNumUninitialized(TotalNumIndices)
50 Если (Component->NumElements() > 0)
52   Вызывает MeshBatchDatas.Emplace()
53   Объявляет — FBasicTriangleSetMeshBatchData& MeshBatchData = MeshBatchDatas.Last();
54   Записывает в MeshBatchData.MinVertexIndex значение 0
55   Записывает в MeshBatchData.MaxVertexIndex значение NumTriangleVertices - 1
56   Записывает в MeshBatchData.StartIndex значение 0
57   Записывает в MeshBatchData.NumPrimitives значение Component->NumElements()
58   Если (Component->GetMaterial(0) != nullptr)
60     Записывает в MeshBatchData.MaterialProxy значение Component->GetMaterial(0)->GetRenderProxy()
62   Иначе
64     Записывает в MeshBatchData.MaterialProxy значение UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
67   Объявляет — const TArray<typename BasicTriangleSetComponent::GeometryType>& Triangles = Component->Elements;
72   Объявляет — const FColor Color = FLinearColor::FromSRGBColor(Component->Color).ToFColor(false);
73   Объявляет — const FVector3f Normal = Component->Normal;
74   Вызывает ParallelFor(Component->NumElements(), [&](int32 i) { const int32 VertexBufferIndex = 3 * i; const int32 IndexBufferIndex = 3 * i; const int32 TriangleSize = BasicTriangleSetComponent::ElementSize; VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 0) = ToFVector3f(Triangles[i * TriangleSize + 0]); VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 1) = ToFVector3f(Triangles[i * TriangleSize + 1]); VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 2) = ToFVector3f(Triangles[i * TriangleSize + 2]); VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 0, FVector3f(1, 0, 0), FVector3f(0, 1, 0), Normal); VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 1, FVector3f(1, 0, 0), FVector3f(0, 1, 0), Normal); VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 2, FVector3f(1, 0, 0), FVector3f(0, 1, 0), Normal); VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 0, 0, FVector2f(0, 0)); VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 1, 0, FVector2f(1, 0)); VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 2, 0, FVector2f(0, 1)); VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 0) = Color; VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 1) = Color; VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 2) = Color; IndexBuffer.Indices[IndexBufferIndex + 0] = VertexBufferIndex + 0; IndexBuffer.Indices[IndexBufferIndex + 1] = VertexBufferIndex + 1; IndexBuffer.Indices[IndexBufferIndex + 2] = VertexBufferIndex + 2; })
101   Вызывает ENQUEUE_RENDER_COMMAND(OverlayVertexBuffersInit)( [this](FRHICommandListImmediate& RHICmdList) { VertexBuffers.PositionVertexBuffer.InitResource(RHICmdList); VertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList); VertexBuffers.ColorVertexBuffer.InitResource(RHICmdList); FLocalVertexFactory::FDataType Data; VertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&VertexFactory, Data); VertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&VertexFactory, Data); VertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&VertexFactory, Data); VertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&VertexFactory, Data); VertexFactory.SetData(RHICmdList, Data); VertexFactory.InitResource(RHICmdList); IndexBuffer.InitResource(RHICmdList); })
```

<a id="sym-183127"></a>

## FBasicTriangleSetSceneProxy::FBasicTriangleSetSceneProxy::__anon6c501c2c0102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicTriangleSetComponent.cpp, строка 75 · function

```
FBasicTriangleSetSceneProxy::FBasicTriangleSetSceneProxy::__anon6c501c2c0102(int32 i)
```

Лямбда AST · строки 75–99

```
74 Захват лямбды — [&]
76 Объявляет — const int32 VertexBufferIndex = 3 * i;
77 Объявляет — const int32 IndexBufferIndex = 3 * i;
78 Объявляет — const int32 TriangleSize = BasicTriangleSetComponent::ElementSize;
80 Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 0) значение ToFVector3f(Triangles[i * TriangleSize + 0])
81 Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 1) значение ToFVector3f(Triangles[i * TriangleSize + 1])
82 Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 2) значение ToFVector3f(Triangles[i * TriangleSize + 2])
84 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 0, FVector3f(1, 0, 0), FVector3f(0, 1, 0), Normal)
85 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 1, FVector3f(1, 0, 0), FVector3f(0, 1, 0), Normal)
86 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 2, FVector3f(1, 0, 0), FVector3f(0, 1, 0), Normal)
88 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 0, 0, FVector2f(0, 0))
89 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 1, 0, FVector2f(1, 0))
90 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 2, 0, FVector2f(0, 1))
92 Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 0) значение Color
93 Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 1) значение Color
94 Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 2) значение Color
96 Записывает в IndexBuffer.Indices[IndexBufferIndex + 0] значение VertexBufferIndex + 0
97 Записывает в IndexBuffer.Indices[IndexBufferIndex + 1] значение VertexBufferIndex + 1
98 Записывает в IndexBuffer.Indices[IndexBufferIndex + 2] значение VertexBufferIndex + 2
```

<a id="sym-183128"></a>

## FBasicTriangleSetSceneProxy::FBasicTriangleSetSceneProxy::__anon6c501c2c0202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicTriangleSetComponent.cpp, строка 103 · function

```
FBasicTriangleSetSceneProxy::FBasicTriangleSetSceneProxy::__anon6c501c2c0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 103–117

```
102 Захват лямбды — [this]
104 Вызывает VertexBuffers.PositionVertexBuffer.InitResource(RHICmdList)
105 Вызывает VertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList)
106 Вызывает VertexBuffers.ColorVertexBuffer.InitResource(RHICmdList)
108 Объявляет — FLocalVertexFactory::FDataType Data;
109 Вызывает VertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&VertexFactory, Data)
110 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&VertexFactory, Data)
111 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&VertexFactory, Data)
112 Вызывает VertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&VertexFactory, Data)
113 Вызывает VertexFactory.SetData(RHICmdList, Data)
115 Вызывает VertexFactory.InitResource(RHICmdList)
116 Вызывает IndexBuffer.InitResource(RHICmdList)
```

<a id="sym-183129"></a>

## FBasicTriangleSetSceneProxy::~FBasicTriangleSetSceneProxy

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicTriangleSetComponent.cpp, строка 121 · function

```
FBasicTriangleSetSceneProxy::~FBasicTriangleSetSceneProxy()
```

AST · строки 121–128

```
123 Вызывает VertexBuffers.PositionVertexBuffer.ReleaseResource()
124 Вызывает VertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
125 Вызывает VertexBuffers.ColorVertexBuffer.ReleaseResource()
126 Вызывает IndexBuffer.ReleaseResource()
127 Вызывает VertexFactory.ReleaseResource()
```

<a id="sym-183130"></a>

## FBasicTriangleSetSceneProxy::GetDynamicMeshElements

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicTriangleSetComponent.cpp, строка 130 · function

```
void FBasicTriangleSetSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 130–163

```
132 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OverlaySceneProxy_GetDynamicMeshElements)
134 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
136   Если (VisibilityMap & (1 << ViewIndex))
138     Перебор — for (const FBasicTriangleSetMeshBatchData& MeshBatchData : MeshBatchDatas)
140       Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
141       Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
142       Записывает в BatchElement.IndexBuffer значение &IndexBuffer
143       Записывает в Mesh.bWireframe значение false
144       Записывает в Mesh.VertexFactory значение &VertexFactory
145       Записывает в Mesh.MaterialRenderProxy значение MeshBatchData.MaterialProxy
147       Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
148       Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), GetLocalToWorld(), GetLocalToWorld(), GetBounds(), GetLocalBounds(), true, false, AlwaysHasVelocity())
149       Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
151       Записывает в BatchElement.FirstIndex значение MeshBatchData.StartIndex
152       Записывает в BatchElement.NumPrimitives значение MeshBatchData.NumPrimitives
153       Записывает в BatchElement.MinVertexIndex значение MeshBatchData.MinVertexIndex
154       Записывает в BatchElement.MaxVertexIndex значение MeshBatchData.MaxVertexIndex
155       Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
156       Записывает в Mesh.Type значение PT_TriangleList
157       Записывает в Mesh.DepthPriorityGroup значение SDPG_World
158       Записывает в Mesh.bCanApplyViewModeOverrides значение false
159       Вызывает Collector.AddMesh(ViewIndex, Mesh)
```

<a id="sym-183131"></a>

## FBasicTriangleSetSceneProxy::GetViewRelevance

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicTriangleSetComponent.cpp, строка 165 · function

```
FPrimitiveViewRelevance FBasicTriangleSetSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 165–178

```
167 Объявляет — FPrimitiveViewRelevance Result;
168 Записывает в Result.bDrawRelevance значение IsShown(View)
169 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
170 Записывает в Result.bDynamicRelevance значение true
171 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
172 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
173 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
174 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
175 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
176 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
177 Возвращает Result
```

<a id="sym-183132"></a>

## FBasicTriangleSetSceneProxy::CanBeOccluded

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicTriangleSetComponent.cpp, строка 180 · function

```
bool FBasicTriangleSetSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 180–183

```
182 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-183133"></a>

## FBasicTriangleSetSceneProxy::GetMemoryFootprint

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicTriangleSetComponent.cpp, строка 185 · function

```
uint32 FBasicTriangleSetSceneProxy::GetMemoryFootprint() const
```

AST · строки 185–185

```
185 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-183134"></a>

## FBasicTriangleSetSceneProxy::GetTypeHash

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicTriangleSetComponent.cpp, строка 187 · function

```
SIZE_T FBasicTriangleSetSceneProxy::GetTypeHash() const
```

AST · строки 187–191

```
189 Объявляет — static SIZE_T UniquePointer;
190 Возвращает reinterpret_cast<SIZE_T>(&UniquePointer)
```

<a id="sym-183135"></a>

## FBasicTriangleSetSceneProxy::ToFVector3f

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicTriangleSetComponent.cpp, строка 196 · function

```
FVector3f FBasicTriangleSetSceneProxy::ToFVector3f(const FVector2f & Vector)
```

Возвращает результат FVector3f с аргументами Vector.X, Vector.Y, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает FVector3f(Vector.X, Vector.Y, 0.0f)
```

<a id="sym-183136"></a>

## FBasicTriangleSetSceneProxy::ToFVector3f

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicTriangleSetComponent.cpp, строка 197 · function

```
FVector3f FBasicTriangleSetSceneProxy::ToFVector3f(const FVector3f & Vector)
```

AST · строки 197–197

```
197 Возвращает Vector
```

<a id="sym-183137"></a>

## UBasicTriangleSetComponentBase::UBasicTriangleSetComponentBase

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicTriangleSetComponent.cpp, строка 207 · function

```
UBasicTriangleSetComponentBase::UBasicTriangleSetComponentBase()
```

AST · строки 207–214

```
209 Записывает в CastShadow значение false
210 Записывает в bSelectable значение false
211 Записывает в PrimaryComponentTick.bCanEverTick значение false
213 Вызывает UPrimitiveComponent::SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
```

<a id="sym-183138"></a>

## UBasicTriangleSetComponentBase::ClearComponent

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicTriangleSetComponent.cpp, строка 216 · function

```
void UBasicTriangleSetComponentBase::ClearComponent()
```

AST · строки 216–220

```
218 Вызывает MarkRenderStateDirty()
219 Записывает в bBoundsDirty значение true
```

<a id="sym-183139"></a>

## UBasicTriangleSetComponentBase::SetTriangleMaterial

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicTriangleSetComponent.cpp, строка 223 · function

```
void UBasicTriangleSetComponentBase::SetTriangleMaterial(UMaterialInterface * InTriangleMaterial)
```

AST · строки 223–227

```
225 Записывает в TriangleMaterial значение InTriangleMaterial
226 Вызывает UMeshComponent::SetMaterial(0, InTriangleMaterial)
```

<a id="sym-183140"></a>

## UBasicTriangleSetComponentBase::SetTriangleSetParameters

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicTriangleSetComponent.cpp, строка 229 · function

```
void UBasicTriangleSetComponentBase::SetTriangleSetParameters(FColor InColor,const FVector3f & InNormal)
```

AST · строки 229–234

```
231 Записывает в Color значение InColor
232 Записывает в Normal значение InNormal
233 Записывает в bBoundsDirty значение true
```

<a id="sym-183141"></a>

## UBasic2DTriangleSetComponent::CreateSceneProxy

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicTriangleSetComponent.cpp, строка 237 · function

```
FPrimitiveSceneProxy * UBasic2DTriangleSetComponent::CreateSceneProxy()
```

AST · строки 237–240

```
239 Возвращает Elements.Num() > 0 ? new FBasicTriangleSetSceneProxy(this) : nullptr
```

<a id="sym-183142"></a>

## UBasic3DTriangleSetComponent::CreateSceneProxy

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Drawing/BasicTriangleSetComponent.cpp, строка 242 · function

```
FPrimitiveSceneProxy * UBasic3DTriangleSetComponent::CreateSceneProxy()
```

AST · строки 242–245

```
244 Возвращает Elements.Num() > 0 ? new FBasicTriangleSetSceneProxy(this) : nullptr
```

<a id="sym-183143"></a>

## FUVEditorUVTransformBaseOp::SetTransform

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 22 · function

```
void FUVEditorUVTransformBaseOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в ResultTransform значение Transform
```

<a id="sym-183144"></a>

## FUVEditorUVTransformBaseOp::SetSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 27 · function

```
void FUVEditorUVTransformBaseOp::SetSelection(const TSet<int32> & EdgeSelectionIn,const TSet<int32> & VertexSelectionIn)
```

AST · строки 27–31

```
29 Записывает в EdgeSelection значение EdgeSelectionIn
30 Записывает в VertexSelection значение VertexSelectionIn
```

<a id="sym-183145"></a>

## FUVEditorUVTransformBaseOp::SortComponentsByBoundingBox

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 33 · function

```
void FUVEditorUVTransformBaseOp::SortComponentsByBoundingBox(bool bSortXThenY)
```

AST · строки 33–61

```
35 Вызывает SpatiallyOrderedComponentIndex.SetNum(UVComponents->Num())
36 Цикл — for (int32 Index = 0; Index < UVComponents->Num(); ++Index)
38   Записывает в SpatiallyOrderedComponentIndex[Index] значение Index
40 Объявляет — TArrayView<int32> IndexView(SpatiallyOrderedComponentIndex.GetData(), SpatiallyOrderedComponentIndex.Num());
41 Объявляет — TArrayView<FAxisAlignedBox2d> BBView(PerComponentBoundingBoxes.GetData(), PerComponentBoundingBoxes.Num());
43 Объявляет — const int32 SortDirection = bSortXThenY ? 1 : 0;
45 Объявляет — auto BBIndexSort = [&BBView, SortDirection](const int32& A, const int32& B) { FVector2D CenterDiff = BBView[A].Center() - BBView[B].Center(); if (CenterDiff[1-SortDirection] < 0) { return true; } else if (FMath::IsNearlyZero(CenterDiff[1 - SortDirection]) && CenterDiff[SortDirection] < 0) { return true; } return false; };
60 Вызывает IndexView.StableSort(BBIndexSort)
```

<a id="sym-183146"></a>

## FUVEditorUVTransformBaseOp::SortComponentsByBoundingBox::__anon825b9c400102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 46 · function

```
FUVEditorUVTransformBaseOp::SortComponentsByBoundingBox::__anon825b9c400102(const int32& A, const int32& B)
```

Лямбда AST · строки 46–58

```
45 Захват лямбды — [&BBView, SortDirection]
47 Объявляет — FVector2D CenterDiff = BBView[A].Center() - BBView[B].Center();
49 Если (CenterDiff[1-SortDirection] < 0)
51   Возвращает true
53 Иначе
53   Если (FMath::IsNearlyZero(CenterDiff[1 - SortDirection]) && CenterDiff[SortDirection] < 0)
55     Возвращает true
57 Возвращает false
```

<a id="sym-183147"></a>

## FUVEditorUVTransformBaseOp::RebuildBoundingBoxes

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 64 · function

```
void FUVEditorUVTransformBaseOp::RebuildBoundingBoxes()
```

AST · строки 64–85

```
66 Объявляет — int32 NumComponents = UVComponents->Num();
67 Вызывает PerComponentBoundingBoxes.SetNum(NumComponents)
68 Записывает в OverallBoundingBox значение FAxisAlignedBox2d::Empty()
70 Вызывает ParallelFor(NumComponents, [&](int32 k) { PerComponentBoundingBoxes[k] = FAxisAlignedBox2d::Empty(); const TArray<int>& Vertices = (*UVComponents)[k].Indices; for (int32 Vid : Vertices) { PerComponentBoundingBoxes[k].Contain((FVector2d)FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(ResultMesh->GetVertexRef(Vid))); } })
80 Цикл — for (int32 Cid = 0; Cid < NumComponents; ++Cid)
82   Вызывает OverallBoundingBox.Contain(PerComponentBoundingBoxes[Cid])
```

<a id="sym-183148"></a>

## FUVEditorUVTransformBaseOp::RebuildBoundingBoxes::__anon825b9c400202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 71 · function

```
FUVEditorUVTransformBaseOp::RebuildBoundingBoxes::__anon825b9c400202(int32 k)
```

Лямбда AST · строки 71–78

```
70 Захват лямбды — [&]
72 Записывает в PerComponentBoundingBoxes[k] значение FAxisAlignedBox2d::Empty()
73 Объявляет — const TArray<int>& Vertices = (*UVComponents)[k].Indices;
74 Перебор — for (int32 Vid : Vertices)
76   Вызывает PerComponentBoundingBoxes[k].Contain((FVector2d)FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(ResultMesh->GetVertexRef(Vid)))
```

<a id="sym-183149"></a>

## FUVEditorUVTransformBaseOp::CollectTransformElements

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 87 · function

```
void FUVEditorUVTransformBaseOp::CollectTransformElements()
```

AST · строки 87–108

```
89 Если (VertexSelection.IsSet())
91   Записывает в TransformingElements значение TSet<int32>()
94 Объявляет — int32 NumComponents = UVComponents->Num();
96 Цикл — for (int32 k = 0; k < NumComponents; ++k)
98   Объявляет — const TArray<int>& Vertices = (*UVComponents)[k].Indices;
99   Перебор — for (int Vid : Vertices)
101     Если (VertexSelection.IsSet() && VertexSelection.GetValue().Contains(Vid))
103       Вызывает TransformingElements.GetValue().Add(Vid)
105     Вызывает ElementToComponent.Add(Vid, k)
```

<a id="sym-183150"></a>

## FUVEditorUVTransformBaseOp::GetAlignmentPointFromBoundingBoxAndDirection

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 110 · function

```
FVector2f FUVEditorUVTransformBaseOp::GetAlignmentPointFromBoundingBoxAndDirection(EUVEditorAlignDirectionBackend Direction,const FAxisAlignedBox2d & BoundingBox)
```

AST · строки 110–142

```
112 Объявляет — FVector2f AlignmentPoint = FVector2f();
114 Выбор ветви — switch (Direction)
116   Ветка EUVEditorAlignDirectionBackend::None
117     Записывает в AlignmentPoint значение FVector2f(0,0)
118     Выходит из ближайшего цикла или switch — break;
119   Ветка EUVEditorAlignDirectionBackend::Top
120     Записывает в AlignmentPoint значение FVector2f(static_cast<float>(BoundingBox.Center().X), static_cast<float>(BoundingBox.Max.Y))
121     Выходит из ближайшего цикла или switch — break;
122   Ветка EUVEditorAlignDirectionBackend::Bottom
123     Записывает в AlignmentPoint значение FVector2f(static_cast<float>(BoundingBox.Center().X), static_cast<float>(BoundingBox.Min.Y))
124     Выходит из ближайшего цикла или switch — break;
125   Ветка EUVEditorAlignDirectionBackend::Left
126     Записывает в AlignmentPoint значение FVector2f(static_cast<float>(BoundingBox.Min.X), static_cast<float>(BoundingBox.Center().Y))
127     Выходит из ближайшего цикла или switch — break;
128   Ветка EUVEditorAlignDirectionBackend::Right
129     Записывает в AlignmentPoint значение FVector2f(static_cast<float>(BoundingBox.Max.X), static_cast<float>(BoundingBox.Center().Y))
130     Выходит из ближайшего цикла или switch — break;
131   Ветка EUVEditorAlignDirectionBackend::CenterVertically
132     Записывает в AlignmentPoint значение FVector2f(static_cast<float>(BoundingBox.Center().X), static_cast<float>(BoundingBox.Center().Y))
133     Выходит из ближайшего цикла или switch — break;
134   Ветка EUVEditorAlignDirectionBackend::CenterHorizontally
135     Записывает в AlignmentPoint значение FVector2f(static_cast<float>(BoundingBox.Center().X), static_cast<float>(BoundingBox.Center().Y))
136     Выходит из ближайшего цикла или switch — break;
137   Ветка default
138     Вызывает ensure(false)
141 Возвращает AlignmentPoint
```

<a id="sym-183151"></a>

## FUVEditorUVTransformBaseOp::GetAlignmentPointFromUDIMAndDirection

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 144 · function

```
FVector2f FUVEditorUVTransformBaseOp::GetAlignmentPointFromUDIMAndDirection(EUVEditorAlignDirectionBackend Direction,FVector2i UDIMTile)
```

AST · строки 144–178

```
146 Объявляет — FVector2f AlignmentPoint = FVector2f();
148 Объявляет — FVector2f UDIMLowerCorner(UDIMTile);
150 Выбор ветви — switch (Direction)
152   Ветка EUVEditorAlignDirectionBackend::None
153     Записывает в AlignmentPoint значение FVector2f(0, 0)
154     Выходит из ближайшего цикла или switch — break;
155   Ветка EUVEditorAlignDirectionBackend::Top
156     Записывает в AlignmentPoint значение FVector2f(UDIMLowerCorner.X + 0.5f, UDIMLowerCorner.Y + 1.0f)
157     Выходит из ближайшего цикла или switch — break;
158   Ветка EUVEditorAlignDirectionBackend::Bottom
159     Записывает в AlignmentPoint значение FVector2f(UDIMLowerCorner.X + 0.5f, UDIMLowerCorner.Y)
160     Выходит из ближайшего цикла или switch — break;
161   Ветка EUVEditorAlignDirectionBackend::Left
162     Записывает в AlignmentPoint значение FVector2f(UDIMLowerCorner.X, UDIMLowerCorner.Y + 0.5f)
163     Выходит из ближайшего цикла или switch — break;
164   Ветка EUVEditorAlignDirectionBackend::Right
165     Записывает в AlignmentPoint значение FVector2f(UDIMLowerCorner.X + 1.0f, UDIMLowerCorner.Y + 0.5f)
166     Выходит из ближайшего цикла или switch — break;
167   Ветка EUVEditorAlignDirectionBackend::CenterVertically
168     Записывает в AlignmentPoint значение FVector2f(UDIMLowerCorner.X + 0.5f, UDIMLowerCorner.Y + 0.5f)
169     Выходит из ближайшего цикла или switch — break;
170   Ветка EUVEditorAlignDirectionBackend::CenterHorizontally
171     Записывает в AlignmentPoint значение FVector2f(UDIMLowerCorner.X + 0.5f, UDIMLowerCorner.Y + 0.5f)
172     Выходит из ближайшего цикла или switch — break;
173   Ветка default
174     Вызывает ensure(false)
177 Возвращает AlignmentPoint
```

<a id="sym-183152"></a>

## FUVEditorUVTransformBaseOp::CalculateResult

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 180 · function

```
void FUVEditorUVTransformBaseOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 180–266

```
182 Если (Progress && Progress->Cancelled())
184   Завершает вызов без значения
187 Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, true)
188 Если (!ensureMsgf(ResultMesh->HasAttributes(), TEXT("Attributes not found on mesh? Conversion should always create them, so this operator should not need to do so.")))
190   Вызывает ResultMesh->EnableAttributes()
193 Если (Progress && Progress->Cancelled())
195   Завершает вызов без значения
198 Вызывает VisualizationPivots.Empty()
199 Объявляет — int UVLayerInput = UVLayerIndex;
200 Записывает в ActiveUVLayer значение ResultMesh->Attributes()->GetUVLayer(UVLayerInput)
201 Вызывает ensure(ActiveUVLayer)
203 Объявляет — auto UVIslandPredicate = [this](int32 Vertex0, int32 Vertex1) { if (GroupingMode == EUVEditorAlignDistributeGroupingModeBackend::IndividualVertices) { return false; } if (GroupingMode != EUVEditorAlignDistributeGroupingModeBackend::IndividualVertices && EdgeSelection.IsSet()) { const TSet<int32>& SelectedEdges = EdgeSelection.GetValue(); return SelectedEdges.Contains(ResultMesh->FindEdge(Vertex0, Vertex1)); } else { return true; } };
222 Записывает в UVComponents значение MakeShared<FMeshConnectedComponents>(ResultMesh.Get())
223 Если (GroupingMode == EUVEditorAlignDistributeGroupingModeBackend::EnclosingBoundingBox)
226   Вызывает UVComponents->Components.Add( new FMeshConnectedComponents::FComponent())
227   Если (VertexSelection.IsSet())
229     Записывает в UVComponents->Components[0].Indices значение VertexSelection.GetValue().Array()
231   Иначе
233     Вызывает UVComponents->Components[0].Indices.Reserve(ResultMesh.Get()->VertexCount())
234     Перебор — for (int32 Vid : ResultMesh.Get()->VertexIndicesItr())
236       Вызывает UVComponents->Components[0].Indices.Add(Vid)
241 Иначе
243   Если (VertexSelection.IsSet())
245     Вызывает UVComponents->FindConnectedVertices(VertexSelection.GetValue().Array(), UVIslandPredicate)
247   Иначе
249     Вызывает UVComponents->FindConnectedVertices(UVIslandPredicate)
253 Если (Progress && Progress->Cancelled())
255   Завершает вызов без значения
258 Вызывает CollectTransformElements()
260 Если (Progress && Progress->Cancelled())
262   Завершает вызов без значения
265 Вызывает HandleTransformationOp(Progress)
```

<a id="sym-183153"></a>

## FUVEditorUVTransformBaseOp::CalculateResult::__anon825b9c400302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 204 · function

```
FUVEditorUVTransformBaseOp::CalculateResult::__anon825b9c400302(int32 Vertex0, int32 Vertex1)
```

Лямбда AST · строки 204–220

```
203 Захват лямбды — [this]
205 Если (GroupingMode == EUVEditorAlignDistributeGroupingModeBackend::IndividualVertices)
207   Возвращает false
210 Если (GroupingMode != EUVEditorAlignDistributeGroupingModeBackend::IndividualVertices && EdgeSelection.IsSet())
213   Объявляет — const TSet<int32>& SelectedEdges = EdgeSelection.GetValue();
214   Возвращает SelectedEdges.Contains(ResultMesh->FindEdge(Vertex0, Vertex1))
216 Иначе
218   Возвращает true
```

<a id="sym-183154"></a>

## FUVEditorUVTransformOp::GetPivotFromMode

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 268 · function

```
FVector2f FUVEditorUVTransformOp::GetPivotFromMode(int32 ElementID,EUVEditorPivotTypeBackend Mode)
```

AST · строки 268–293

```
270 Объявляет — FVector2f Pivot = FVector2f::ZeroVector;
271 Объявляет — const int32* Component;
273 Выбор ветви — switch (Mode)
275   Ветка EUVEditorPivotTypeBackend::Origin
276     Записывает в Pivot значение FVector2f(0, 0)
277     Выходит из ближайшего цикла или switch — break;
278   Ветка EUVEditorPivotTypeBackend::BoundingBoxCenter
279     Записывает в Pivot значение FVector2f(OverallBoundingBox.Center())
280     Выходит из ближайшего цикла или switch — break;
281   Ветка EUVEditorPivotTypeBackend::IndividualBoundingBoxCenter
282     Записывает в Component значение ElementToComponent.Find(ElementID)
283     Если (ensure(Component != nullptr))
285       Записывает в Pivot значение FVector2f(PerComponentBoundingBoxes[*Component].Center())
287     Выходит из ближайшего цикла или switch — break;
288   Ветка EUVEditorPivotTypeBackend::Manual
289     Записывает в Pivot значение FVector2f(ManualPivot)
290     Выходит из ближайшего цикла или switch — break;
292 Возвращает Pivot
```

<a id="sym-183155"></a>

## FUVEditorUVTransformOp::HandleTransformationOp

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 295 · function

```
void FUVEditorUVTransformOp::HandleTransformationOp(FProgressCancel * Progress)
```

AST · строки 295–430

```
297 Объявляет — auto ScaleFunc = [this](int32 Vid) { FVector2f ScalePivot = GetPivotFromMode(Vid, PivotMode); FVector2f UV = FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(ResultMesh->GetVertexRef(Vid)); UV = (UV - ScalePivot); UV[0] *= static_cast<float>(Scale[0]); UV[1] *= static_cast<float>(Scale[1]); UV = (UV + ScalePivot); ResultMesh->SetVertex(Vid, FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(UV)); };
308 Объявляет — auto BaseRotFunc = [this](int32 Vid, float RotationIn, const FVector2f& Pivot) { FVector2f UV = FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(ResultMesh->GetVertexRef(Vid)); FVector2f UV_Rotated; // We are flipping the sign here to match the conventions in other UV editors // where positive values are clockwise and negative values are counterclockwise. double RotationInRadians = -RotationIn / 180.0 * UE_PI; UV = (UV - Pivot); UV_Rotated[0] = UV[0] * static_cast<float>(FMath::Cos(RotationInRadians)) - UV[1] * static_cast<float>(FMath::Sin(RotationInRadians)); UV_Rotated[1] = UV[0] * static_cast<float>(FMath::Sin(RotationInRadians)) + UV[1] * static_cast<float>(FMath::Cos(RotationInRadians)); UV = (UV_Rotated + Pivot); ResultMesh->SetVertex(Vid, FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(UV)); };
322 Объявляет — auto QuickRotFunc = [this, &BaseRotFunc](int32 Vid) { FVector2f RotationPivot = GetPivotFromMode(Vid, EUVEditorPivotTypeBackend::BoundingBoxCenter); BaseRotFunc(Vid, QuickRotation, RotationPivot); };
328 Объявляет — auto RotFunc = [this, &BaseRotFunc](int32 Vid) { FVector2f RotationPivot = GetPivotFromMode(Vid, PivotMode); BaseRotFunc(Vid, Rotation, RotationPivot); };
334 Объявляет — auto QuickTranslateFunc = [this](int32 Vid) { FVector2f UV = FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(ResultMesh->GetVertexRef(Vid)); UV = (UV + FVector2f(QuickTranslation)); ResultMesh->SetVertex(Vid, FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(UV)); };
341 Объявляет — auto TranslateFunc = [this](int32 Vid) { FVector2f RotationPivot = FVector2f(0,0); if (TranslationMode == EUVEditorTranslationModeBackend::Absolute) { RotationPivot = GetPivotFromMode(Vid, PivotMode); } FVector2f UV = FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(ResultMesh->GetVertexRef(Vid)); UV = (UV + FVector2f(Translation) - RotationPivot); ResultMesh->SetVertex(Vid, FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(UV)); };
353 Объявляет — auto ApplyTransformFunc = [this, &Progress](TFunction<void(int32 Vid)> TransformFunc) { RebuildBoundingBoxes(); if (TransformingElements.IsSet()) { for (int ElementID : TransformingElements.GetValue()) { TransformFunc(ElementID); if (Progress && Progress->Cancelled()) { return; } } } else { for (int ElementID : ResultMesh->VertexIndicesItr()) { TransformFunc(ElementID); if (Progress && Progress->Cancelled()) { return; } } } };
383 Если (!FMath::IsNearlyZero(QuickRotation))
385   Вызывает ApplyTransformFunc(QuickRotFunc)
387 Если (!FMath::IsNearlyZero(QuickTranslation.X) || !FMath::IsNearlyZero(QuickTranslation.Y) )
389   Вызывает ApplyTransformFunc(QuickTranslateFunc)
392 Если (!FMath::IsNearlyEqual(Scale.X, 1.0f) || !FMath::IsNearlyEqual(Scale.Y, 1.0f))
394   Вызывает ApplyTransformFunc(ScaleFunc)
396 Если (!FMath::IsNearlyZero(Rotation))
398   Вызывает ApplyTransformFunc(RotFunc)
400 Если (!FMath::IsNearlyZero(Translation.X) || !FMath::IsNearlyZero(Translation.Y) || TranslationMode == EUVEditorTranslationModeBackend::Absolute)
403   Вызывает ApplyTransformFunc(TranslateFunc)
407 Выбор ветви — switch (PivotMode)
409   Ветка EUVEditorPivotTypeBackend::Origin
410     Вызывает VisualizationPivots.Add(FVector2D(0, 0))
411     Выходит из ближайшего цикла или switch — break;
412   Ветка EUVEditorPivotTypeBackend::BoundingBoxCenter
413     Вызывает RebuildBoundingBoxes()
414     Вызывает VisualizationPivots.Add((FVector2D)OverallBoundingBox.Center())
415     Выходит из ближайшего цикла или switch — break;
416   Ветка EUVEditorPivotTypeBackend::IndividualBoundingBoxCenter
417     Вызывает RebuildBoundingBoxes()
418     Перебор — for (const FAxisAlignedBox2d& ComponentBoundingBox : PerComponentBoundingBoxes)
420       Вызывает VisualizationPivots.Add((FVector2D)ComponentBoundingBox.Center())
422     Выходит из ближайшего цикла или switch — break;
423   Ветка EUVEditorPivotTypeBackend::Manual
424     Вызывает VisualizationPivots.Add(ManualPivot)
425     Выходит из ближайшего цикла или switch — break;
426   Ветка default
427     Вызывает ensure(false)
```

<a id="sym-183156"></a>

## FUVEditorUVTransformOp::HandleTransformationOp::__anon825b9c400402

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 298 · function

```
FUVEditorUVTransformOp::HandleTransformationOp::__anon825b9c400402(int32 Vid)
```

Лямбда AST · строки 298–306

```
297 Захват лямбды — [this]
299 Объявляет — FVector2f ScalePivot = GetPivotFromMode(Vid, PivotMode);
300 Объявляет — FVector2f UV = FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(ResultMesh->GetVertexRef(Vid));
301 Записывает в UV значение (UV - ScalePivot)
302 Обновляет UV[0] операцией *= с static_cast<float>(Scale[0])
303 Обновляет UV[1] операцией *= с static_cast<float>(Scale[1])
304 Записывает в UV значение (UV + ScalePivot)
305 Вызывает ResultMesh->SetVertex(Vid, FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(UV))
```

<a id="sym-183157"></a>

## FUVEditorUVTransformOp::HandleTransformationOp::__anon825b9c400502

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 309 · function

```
FUVEditorUVTransformOp::HandleTransformationOp::__anon825b9c400502(int32 Vid, float RotationIn, const FVector2f& Pivot)
```

Лямбда AST · строки 309–320

```
308 Захват лямбды — [this]
310 Объявляет — FVector2f UV = FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(ResultMesh->GetVertexRef(Vid));
311 Объявляет — FVector2f UV_Rotated;
314 Объявляет — double RotationInRadians = -RotationIn / 180.0 * UE_PI;
315 Записывает в UV значение (UV - Pivot)
316 Записывает в UV_Rotated[0] значение UV[0] * static_cast<float>(FMath::Cos(RotationInRadians)) - UV[1] * static_cast<float>(FMath::Sin(RotationInRadians))
317 Записывает в UV_Rotated[1] значение UV[0] * static_cast<float>(FMath::Sin(RotationInRadians)) + UV[1] * static_cast<float>(FMath::Cos(RotationInRadians))
318 Записывает в UV значение (UV_Rotated + Pivot)
319 Вызывает ResultMesh->SetVertex(Vid, FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(UV))
```

<a id="sym-183158"></a>

## FUVEditorUVTransformOp::HandleTransformationOp::__anon825b9c400602

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 323 · function

```
FUVEditorUVTransformOp::HandleTransformationOp::__anon825b9c400602(int32 Vid)
```

Лямбда AST · строки 323–326

```
322 Захват лямбды — [this, &BaseRotFunc]
324 Объявляет — FVector2f RotationPivot = GetPivotFromMode(Vid, EUVEditorPivotTypeBackend::BoundingBoxCenter);
325 Вызывает BaseRotFunc(Vid, QuickRotation, RotationPivot)
```

<a id="sym-183159"></a>

## FUVEditorUVTransformOp::HandleTransformationOp::__anon825b9c400702

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 329 · function

```
FUVEditorUVTransformOp::HandleTransformationOp::__anon825b9c400702(int32 Vid)
```

Лямбда AST · строки 329–332

```
328 Захват лямбды — [this, &BaseRotFunc]
330 Объявляет — FVector2f RotationPivot = GetPivotFromMode(Vid, PivotMode);
331 Вызывает BaseRotFunc(Vid, Rotation, RotationPivot)
```

<a id="sym-183160"></a>

## FUVEditorUVTransformOp::HandleTransformationOp::__anon825b9c400802

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 335 · function

```
FUVEditorUVTransformOp::HandleTransformationOp::__anon825b9c400802(int32 Vid)
```

Лямбда AST · строки 335–339

```
334 Захват лямбды — [this]
336 Объявляет — FVector2f UV = FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(ResultMesh->GetVertexRef(Vid));
337 Записывает в UV значение (UV + FVector2f(QuickTranslation))
338 Вызывает ResultMesh->SetVertex(Vid, FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(UV))
```

<a id="sym-183161"></a>

## FUVEditorUVTransformOp::HandleTransformationOp::__anon825b9c400902

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 342 · function

```
FUVEditorUVTransformOp::HandleTransformationOp::__anon825b9c400902(int32 Vid)
```

Лямбда AST · строки 342–351

```
341 Захват лямбды — [this]
343 Объявляет — FVector2f RotationPivot = FVector2f(0,0);
344 Если (TranslationMode == EUVEditorTranslationModeBackend::Absolute)
346   Записывает в RotationPivot значение GetPivotFromMode(Vid, PivotMode)
348 Объявляет — FVector2f UV = FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(ResultMesh->GetVertexRef(Vid));
349 Записывает в UV значение (UV + FVector2f(Translation) - RotationPivot)
350 Вызывает ResultMesh->SetVertex(Vid, FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(UV))
```

<a id="sym-183162"></a>

## FUVEditorUVTransformOp::HandleTransformationOp::__anon825b9c400a02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 354 · function

```
FUVEditorUVTransformOp::HandleTransformationOp::__anon825b9c400a02(TFunction<void(int32 Vid)> TransformFunc)
```

Лямбда AST · строки 354–381

```
353 Захват лямбды — [this, &Progress]
355 Вызывает RebuildBoundingBoxes()
357 Если (TransformingElements.IsSet())
359   Перебор — for (int ElementID : TransformingElements.GetValue())
361     Вызывает TransformFunc(ElementID)
363     Если (Progress && Progress->Cancelled())
365       Завершает вызов без значения
369 Иначе
371   Перебор — for (int ElementID : ResultMesh->VertexIndicesItr())
373     Вызывает TransformFunc(ElementID)
375     Если (Progress && Progress->Cancelled())
377       Завершает вызов без значения
```

<a id="sym-183163"></a>

## FUVEditorUVAlignOp::HandleTransformationOp

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 433 · function

```
void FUVEditorUVAlignOp::HandleTransformationOp(FProgressCancel * Progress)
```

AST · строки 433–568

```
435 Объявляет — int32 NumComponents = UVComponents->Num();
436 Вызывает RebuildBoundingBoxes()
438 Объявляет — auto TranslateFunc = [this](const FVector2f& Translation, int32 Vid) { FVector2f UV = FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(ResultMesh->GetVertexRef(Vid)); UV = (UV + Translation); ResultMesh->SetVertex(Vid, FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(UV)); };
445 Объявляет — auto TranslationFromAlignmentPoints = [this](const FVector2f& PointTo, const FVector2f& PointFrom) { switch (AlignDirection) { case EUVEditorAlignDirectionBackend::None: return FVector2f(0, 0); case EUVEditorAlignDirectionBackend::Top: return FVector2f(0, PointTo.Y - PointFrom.Y); case EUVEditorAlignDirectionBackend::Bottom: return FVector2f(0, PointTo.Y - PointFrom.Y); case EUVEditorAlignDirectionBackend::Left: return FVector2f(PointTo.X - PointFrom.X, 0); case EUVEditorAlignDirectionBackend::Right: return FVector2f(PointTo.X - PointFrom.X, 0); case EUVEditorAlignDirectionBackend::CenterVertically: return FVector2f(PointTo.X - PointFrom.X, 0); case EUVEditorAlignDirectionBackend::CenterHorizontally: return FVector2f(0, PointTo.Y - PointFrom.Y); default: ensure(false); return FVector2f(0, 0); } };
469 Объявляет — auto ComponentToUDIM = [this](int32 ComponentID) { return FDynamicMeshUDIMClassifier::ClassifyBoundingBoxToUDIM(ActiveUVLayer, PerComponentBoundingBoxes[ComponentID]); };
473 Объявляет — auto UVElementToUDIM = [this](int32 Vid) { return FDynamicMeshUDIMClassifier::ClassifyPointToUDIM(FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(ResultMesh->GetVertexRef(Vid))); };
477 Объявляет — auto ComponentToPoint = [this](int32 ComponentID) { return GetAlignmentPointFromBoundingBoxAndDirection(AlignDirection, PerComponentBoundingBoxes[ComponentID]); };
481 Объявляет — auto UVElementToPoint = [this](int32 Vid) { return FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(ResultMesh->GetVertexRef(Vid)); };
487 Объявляет — auto GetNeededTranslateOffset = [this, TranslationFromAlignmentPoints](int32 PointID, EUVEditorAlignAnchorBackend AlignAnchorMode, TFunction<FVector2i(int32 ID)> PointIDToUDIM, TFunction<FVector2f(int32 ID)> PointIDToPoint) { FVector2f PointToAlign = PointIDToPoint(PointID); switch (AlignAnchorMode) { case EUVEditorAlignAnchorBackend::UDIMTile: { FVector2i UDIM = PointIDToUDIM(PointID); FVector2f TileAlignmentPoint = GetAlignmentPointFromUDIMAndDirection(AlignDirection, UDIM); return TranslationFromAlignmentPoints(TileAlignmentPoint, PointToAlign); } case EUVEditorAlignAnchorBackend::BoundingBox: { FVector2f BoundingBoxAlignmentPoint = GetAlignmentPointFromBoundingBoxAndDirection(AlignDirection, OverallBoundingBox); return TranslationFromAlignmentPoints(BoundingBoxAlignmentPoint, PointToAlign); } case EUVEditorAlignAnchorBackend::Manual: { return TranslationFromAlignmentPoints((FVector2f)ManualAnchor, PointToAlign); } default: ensure(false); return FVector2f(); } };
514 Если (TransformingElements.IsSet())
516   Перебор — for (int ElementID : TransformingElements.GetValue())
518     Объявляет — int32* ComponentID = ElementToComponent.Find(ElementID);
519     Если (ensure(ComponentID))
521       Объявляет — FVector2f TranslateOffset = GetNeededTranslateOffset(*ComponentID, AlignAnchor, ComponentToUDIM, ComponentToPoint);
522       Вызывает TranslateFunc(TranslateOffset, ElementID)
524     Если (Progress && Progress->Cancelled())
526       Завершает вызов без значения
530 Иначе
532   Перебор — for (int ElementID : ActiveUVLayer->ElementIndicesItr())
535     Объявляет — int32* ComponentID = ElementToComponent.Find(ElementID);
536     Если (ensure(ComponentID))
538       Объявляет — FVector2f TranslateOffset = GetNeededTranslateOffset(*ComponentID, AlignAnchor, ComponentToUDIM, ComponentToPoint);
539       Вызывает TranslateFunc(TranslateOffset, ElementID)
541     Если (Progress && Progress->Cancelled())
543       Завершает вызов без значения
549 Выбор ветви — switch (AlignAnchor)
551   Ветка EUVEditorAlignAnchorBackend::BoundingBox
553     Если (AlignDirection != EUVEditorAlignDirectionBackend::None)
555       Объявляет — FVector2f BoundingBoxAlignmentPoint = GetAlignmentPointFromBoundingBoxAndDirection(AlignDirection, OverallBoundingBox);
556       Вызывает VisualizationPivots.Add((FVector2D)BoundingBoxAlignmentPoint)
559     Выходит из ближайшего цикла или switch — break;
560   Ветка EUVEditorAlignAnchorBackend::Manual
562     Вызывает VisualizationPivots.Add(ManualAnchor)
564     Выходит из ближайшего цикла или switch — break;
565   Ветка default
566     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-183164"></a>

## FUVEditorUVAlignOp::HandleTransformationOp::__anon825b9c400b02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 439 · function

```
FUVEditorUVAlignOp::HandleTransformationOp::__anon825b9c400b02(const FVector2f& Translation, int32 Vid)
```

Лямбда AST · строки 439–443

```
438 Захват лямбды — [this]
440 Объявляет — FVector2f UV = FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(ResultMesh->GetVertexRef(Vid));
441 Записывает в UV значение (UV + Translation)
442 Вызывает ResultMesh->SetVertex(Vid, FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(UV))
```

<a id="sym-183165"></a>

## FUVEditorUVAlignOp::HandleTransformationOp::__anon825b9c400c02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 446 · function

```
FUVEditorUVAlignOp::HandleTransformationOp::__anon825b9c400c02(const FVector2f& PointTo, const FVector2f& PointFrom)
```

Лямбда AST · строки 446–467

```
445 Захват лямбды — [this]
447 Выбор ветви — switch (AlignDirection)
449   Ветка EUVEditorAlignDirectionBackend::None
450     Возвращает FVector2f(0, 0)
451   Ветка EUVEditorAlignDirectionBackend::Top
452     Возвращает FVector2f(0, PointTo.Y - PointFrom.Y)
453   Ветка EUVEditorAlignDirectionBackend::Bottom
454     Возвращает FVector2f(0, PointTo.Y - PointFrom.Y)
455   Ветка EUVEditorAlignDirectionBackend::Left
456     Возвращает FVector2f(PointTo.X - PointFrom.X, 0)
457   Ветка EUVEditorAlignDirectionBackend::Right
458     Возвращает FVector2f(PointTo.X - PointFrom.X, 0)
459   Ветка EUVEditorAlignDirectionBackend::CenterVertically
460     Возвращает FVector2f(PointTo.X - PointFrom.X, 0)
461   Ветка EUVEditorAlignDirectionBackend::CenterHorizontally
462     Возвращает FVector2f(0, PointTo.Y - PointFrom.Y)
463   Ветка default
464     Вызывает ensure(false)
465     Возвращает FVector2f(0, 0)
```

<a id="sym-183166"></a>

## FUVEditorUVAlignOp::HandleTransformationOp::__anon825b9c400d02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 470 · function

```
FUVEditorUVAlignOp::HandleTransformationOp::__anon825b9c400d02(int32 ComponentID)
```

Лямбда AST · строки 470–472

```
469 Захват лямбды — [this]
471 Возвращает FDynamicMeshUDIMClassifier::ClassifyBoundingBoxToUDIM(ActiveUVLayer, PerComponentBoundingBoxes[ComponentID])
```

<a id="sym-183167"></a>

## FUVEditorUVAlignOp::HandleTransformationOp::__anon825b9c400e02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 474 · function

```
FUVEditorUVAlignOp::HandleTransformationOp::__anon825b9c400e02(int32 Vid)
```

Лямбда AST · строки 474–476

```
473 Захват лямбды — [this]
475 Возвращает FDynamicMeshUDIMClassifier::ClassifyPointToUDIM(FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(ResultMesh->GetVertexRef(Vid)))
```

<a id="sym-183168"></a>

## FUVEditorUVAlignOp::HandleTransformationOp::__anon825b9c400f02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 478 · function

```
FUVEditorUVAlignOp::HandleTransformationOp::__anon825b9c400f02(int32 ComponentID)
```

Лямбда AST · строки 478–480

```
477 Захват лямбды — [this]
479 Возвращает GetAlignmentPointFromBoundingBoxAndDirection(AlignDirection, PerComponentBoundingBoxes[ComponentID])
```

<a id="sym-183169"></a>

## FUVEditorUVAlignOp::HandleTransformationOp::__anon825b9c401002

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 482 · function

```
FUVEditorUVAlignOp::HandleTransformationOp::__anon825b9c401002(int32 Vid)
```

Лямбда AST · строки 482–484

```
481 Захват лямбды — [this]
483 Возвращает FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(ResultMesh->GetVertexRef(Vid))
```

<a id="sym-183170"></a>

## FUVEditorUVAlignOp::HandleTransformationOp::__anon825b9c401102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 489 · function

```
FUVEditorUVAlignOp::HandleTransformationOp::__anon825b9c401102(int32 PointID, EUVEditorAlignAnchorBackend AlignAnchorMode, TFunction<FVector2i(int32 ID)> PointIDToUDIM, TFunction<FVector2f(int32 ID)> PointIDToPoint)
```

Лямбда AST · строки 489–512

```
487 Захват лямбды — [this, TranslationFromAlignmentPoints]
490 Объявляет — FVector2f PointToAlign = PointIDToPoint(PointID);
491 Выбор ветви — switch (AlignAnchorMode)
493   Ветка EUVEditorAlignAnchorBackend::UDIMTile
495     Объявляет — FVector2i UDIM = PointIDToUDIM(PointID);
496     Объявляет — FVector2f TileAlignmentPoint = GetAlignmentPointFromUDIMAndDirection(AlignDirection, UDIM);
497     Возвращает TranslationFromAlignmentPoints(TileAlignmentPoint, PointToAlign)
499   Ветка EUVEditorAlignAnchorBackend::BoundingBox
501     Объявляет — FVector2f BoundingBoxAlignmentPoint = GetAlignmentPointFromBoundingBoxAndDirection(AlignDirection, OverallBoundingBox);
502     Возвращает TranslationFromAlignmentPoints(BoundingBoxAlignmentPoint, PointToAlign)
504   Ветка EUVEditorAlignAnchorBackend::Manual
506     Возвращает TranslationFromAlignmentPoints((FVector2f)ManualAnchor, PointToAlign)
508   Ветка default
509     Вызывает ensure(false)
510     Возвращает FVector2f()
```

<a id="sym-183171"></a>

## FUVEditorUVDistributeOp::HandleTransformationOp

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 571 · function

```
void FUVEditorUVDistributeOp::HandleTransformationOp(FProgressCancel * Progress)
```

AST · строки 571–775

```
573 Объявляет — int32 NumComponents = UVComponents->Num();
574 Вызывает RebuildBoundingBoxes()
575 Объявляет — TArray<FVector2f> PerComponentTranslation;
578 Объявляет — auto ComputeDistributeTranslations = [this, NumComponents](bool bVertical, EUVEditorAlignDirectionBackend EdgeDirection, float SpreadDirection, bool bEqualizeSpacing) { SortComponentsByBoundingBox(!bVertical); TArray<FVector2f> PerComponentTranslation; PerComponentTranslation.SetNum(NumComponents); float TotalDistance = 0.0f; for (int32 Cid = 0; Cid < NumComponents; ++Cid) { TotalDistance += static_cast<float>( bVertical ? PerComponentBoundingBoxes[Cid].Height() : PerComponentBoundingBoxes[Cid].Width()); } float BoundingBoxDistance = static_cast<float>( bVertical ? OverallBoundingBox.Height() : OverallBoundingBox.Width()); if (bEnableManualDistances) { BoundingBoxDistance = ManualExtent; } float GapSpace = FMath::Max(0, (BoundingBoxDistance - TotalDistance) / (NumComponents - 1)); if(bEnableManualDistances && bEqualizeSpacing) { GapSpace = ManualSpacing; } float PerComponentSpace = BoundingBoxDistance / (NumComponents - 1); float NextPosition = 0.0f; FVector2f OverallAlignmentPoint; switch (EdgeDirection) { case EUVEditorAlignDirectionBackend::CenterHorizontally: OverallAlignmentPoint = GetAlignmentPointFromBoundingBoxAndDirection(EUVEditorAlignDirectionBackend::Left, OverallBoundingBox); break; case EUVEditorAlignDirectionBackend::CenterVertically: OverallAlignmentPoint = GetAlignmentPointFromBoundingBoxAndDirection(EUVEditorAlignDirectionBackend::Bottom, OverallBoundingBox); break; default: OverallAlignmentPoint = GetAlignmentPointFromBoundingBoxAndDirection(EdgeDirection, OverallBoundingBox); break; } for (int32 Cid: SpatiallyOrderedComponentIndex) { FVector2f ComponentAlignmentPoint = GetAlignmentPointFromBoundingBoxAndDirection(EdgeDirection, PerComponentBoundingBoxes[Cid]); if (bVertical) { PerComponentTranslation[Cid] = FVector2f(0.0, NextPosition + (OverallAlignmentPoint.Y - ComponentAlignmentPoint.Y)); } else { PerComponentTranslation[Cid] = FVector2f(NextPosition + (OverallAlignmentPoint.X - ComponentAlignmentPoint.X), 0.0); } if (bEqualizeSpacing) { float ComponentSpace = static_cast<float>( bVertical ? PerComponentBoundingBoxes[Cid].Height() : PerComponentBoundingBoxes[Cid].Width()); NextPosition += SpreadDirection * (ComponentSpace + GapSpace); } else { NextPosition += SpreadDirection * PerComponentSpace; } } return PerComponentTranslation; };
638 Объявляет — auto ComputeMinimallyRemoveOverlap = [this, NumComponents]() { SortComponentsByBoundingBox(); FVector2D Center = OverallBoundingBox.Center(); // Create a local copy so we can move things around... TArray<FAxisAlignedBox2d> ComponentBoundingBoxes = PerComponentBoundingBoxes; // This could be tunable, if we think it needs to be, or perhaps based off bounding box size somehow? double StepAmount = 0.01; if (bEnableManualDistances) { for (int32 Cid = 0; Cid < NumComponents; ++Cid) { ComponentBoundingBoxes[Cid].Expand(ManualSpacing / 2.0); } } bool bAnyBoxesIntersecting = false; // The following loop will iteratively move all overlapping bounding boxes away from each other and from the center. // This will eventually terminate, by "exploding" all boxes away from the center point in the worst case. If a box // doesn't overlap, it won't move // TODO: Implement a closer fit version that looks at real overlaps between island elements instead of just bounding boxes // TODO: Implement an improvement that uses clustering to prevent far away islands from moving too much away from a global center do { bAnyBoxesIntersecting = false; for (int32 Cid = 0; Cid < NumComponents; ++Cid) { FVector2D Adjustment = FVector2D::Zero(); bool bIsOverlapping = false; for (int32 CidOverlap = 0; CidOverlap < NumComponents; ++CidOverlap) { if (Cid == CidOverlap) { continue; } // Move away from overlapping boxes if (ComponentBoundingBoxes[Cid].Intersects(ComponentBoundingBoxes[CidOverlap])) { FVector2D Offset = (ComponentBoundingBoxes[Cid].Center() - ComponentBoundingBoxes[CidOverlap].Center()); Offset.Normalize(); if(Offset.IsNearlyZero()) { // Edge case where two bounding boxes have identically overlapping center points. // We need to break them up so they don't move in concert // Our "emergency" separation vector places the components deterministically // around a circle so they all follow different paths. Offset.X = FMath::Cos((2 * UE_PI / NumComponents) * Cid); Offset.Y = FMath::Sin((2 * UE_PI / NumComponents) * Cid); } Adjustment = Adjustment + (Offset * StepAmount); bIsOverlapping = true; } } ComponentBoundingBoxes[Cid].Min += Adjustment; ComponentBoundingBoxes[Cid].Max += Adjustment; bAnyBoxesIntersecting |= bIsOverlapping; } } while (bAnyBoxesIntersecting); // Once all bounding boxes have been moved, record their movement to the translation array return value TArray<FVector2f> PerComponentTranslation; PerComponentTranslation.SetNum(NumComponents); for (int32 Cid = 0; Cid < NumComponents; ++Cid) { PerComponentTranslation[Cid] = (FVector2f)(ComponentBoundingBoxes[Cid].Center() - PerComponentBoundingBoxes[Cid].Center()); } return PerComponentTranslation; };
709 Выбор ветви — switch (DistributeMode)
711   Ветка EUVEditorDistributeModeBackend::None
712     Вызывает PerComponentTranslation.Init(FVector2f::ZeroVector, NumComponents)
713     Выходит из ближайшего цикла или switch — break;
714   Ветка EUVEditorDistributeModeBackend::TopEdges
715     Записывает в PerComponentTranslation значение ComputeDistributeTranslations(true, EUVEditorAlignDirectionBackend::Top, -1.0f, false)
716     Выходит из ближайшего цикла или switch — break;
717   Ветка EUVEditorDistributeModeBackend::BottomEdges
718     Записывает в PerComponentTranslation значение ComputeDistributeTranslations(true, EUVEditorAlignDirectionBackend::Bottom, 1.0f, false)
719     Выходит из ближайшего цикла или switch — break;
720   Ветка EUVEditorDistributeModeBackend::LeftEdges
721     Записывает в PerComponentTranslation значение ComputeDistributeTranslations(false, EUVEditorAlignDirectionBackend::Left, 1.0f, false)
722     Выходит из ближайшего цикла или switch — break;
723   Ветка EUVEditorDistributeModeBackend::RightEdges
724     Записывает в PerComponentTranslation значение ComputeDistributeTranslations(false, EUVEditorAlignDirectionBackend::Right, -1.0f, false)
725     Выходит из ближайшего цикла или switch — break;
726   Ветка EUVEditorDistributeModeBackend::CentersVertically
727     Записывает в PerComponentTranslation значение ComputeDistributeTranslations(true, EUVEditorAlignDirectionBackend::CenterVertically, 1.0f, false)
728     Выходит из ближайшего цикла или switch — break;
729   Ветка EUVEditorDistributeModeBackend::CentersHorizontally
730     Записывает в PerComponentTranslation значение ComputeDistributeTranslations(false, EUVEditorAlignDirectionBackend::CenterHorizontally, 1.0f, false)
731     Выходит из ближайшего цикла или switch — break;
732   Ветка EUVEditorDistributeModeBackend::HorizontalSpace
733     Записывает в PerComponentTranslation значение ComputeDistributeTranslations(false, EUVEditorAlignDirectionBackend::Left, 1.0f, true)
734     Выходит из ближайшего цикла или switch — break;
735   Ветка EUVEditorDistributeModeBackend::VerticalSpace
736     Записывает в PerComponentTranslation значение ComputeDistributeTranslations(true, EUVEditorAlignDirectionBackend::Bottom, 1.0f, true)
737     Выходит из ближайшего цикла или switch — break;
738   Ветка EUVEditorDistributeModeBackend::MinimallyRemoveOverlap
739     Записывает в PerComponentTranslation значение ComputeMinimallyRemoveOverlap()
740     Выходит из ближайшего цикла или switch — break;
741   Ветка default
742     Вызывает ensure(false)
745 Объявляет — auto TranslateFunc = [this](const FVector2f& Translation, int32 Vid) { FVector2f UV = FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(ResultMesh->GetVertexRef(Vid)); UV = (UV + Translation); ResultMesh->SetVertex(Vid, FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(UV)); };
752 Если (TransformingElements.IsSet())
754   Перебор — for (int ElementID : TransformingElements.GetValue())
756     Вызывает TranslateFunc(PerComponentTranslation[*ElementToComponent.Find(ElementID)], ElementID)
757     Если (Progress && Progress->Cancelled())
759       Завершает вызов без значения
763 Иначе
765   Перебор — for (int ElementID : ActiveUVLayer->ElementIndicesItr())
767     Вызывает TranslateFunc(PerComponentTranslation[*ElementToComponent.Find(ElementID)], ElementID)
768     Если (Progress && Progress->Cancelled())
770       Завершает вызов без значения
```

<a id="sym-183172"></a>

## FUVEditorUVDistributeOp::HandleTransformationOp::__anon825b9c401202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 579 · function

```
FUVEditorUVDistributeOp::HandleTransformationOp::__anon825b9c401202(bool bVertical, EUVEditorAlignDirectionBackend EdgeDirection, float SpreadDirection, bool bEqualizeSpacing)
```

Лямбда AST · строки 579–636

```
578 Захват лямбды — [this, NumComponents]
580 Вызывает SortComponentsByBoundingBox(!bVertical)
581 Объявляет — TArray<FVector2f> PerComponentTranslation;
582 Вызывает PerComponentTranslation.SetNum(NumComponents)
583 Объявляет — float TotalDistance = 0.0f;
584 Цикл — for (int32 Cid = 0; Cid < NumComponents; ++Cid)
586   Обновляет TotalDistance операцией += с static_cast<float>( bVertical ? PerComponentBoundingBoxes[Cid].Height() : PerComponentBoundingBoxes[Cid].Width())
588 Объявляет — float BoundingBoxDistance = static_cast<float>( bVertical ? OverallBoundingBox.Height() : OverallBoundingBox.Width());
589 Если (bEnableManualDistances)
591   Записывает в BoundingBoxDistance значение ManualExtent
593 Объявляет — float GapSpace = FMath::Max(0, (BoundingBoxDistance - TotalDistance) / (NumComponents - 1));
594 Если (bEnableManualDistances && bEqualizeSpacing)
596   Записывает в GapSpace значение ManualSpacing
598 Объявляет — float PerComponentSpace = BoundingBoxDistance / (NumComponents - 1);
600 Объявляет — float NextPosition = 0.0f;
601 Объявляет — FVector2f OverallAlignmentPoint;
602 Выбор ветви — switch (EdgeDirection)
603   Ветка EUVEditorAlignDirectionBackend::CenterHorizontally
604     Записывает в OverallAlignmentPoint значение GetAlignmentPointFromBoundingBoxAndDirection(EUVEditorAlignDirectionBackend::Left, OverallBoundingBox)
605     Выходит из ближайшего цикла или switch — break;
606   Ветка EUVEditorAlignDirectionBackend::CenterVertically
607     Записывает в OverallAlignmentPoint значение GetAlignmentPointFromBoundingBoxAndDirection(EUVEditorAlignDirectionBackend::Bottom, OverallBoundingBox)
608     Выходит из ближайшего цикла или switch — break;
609   Ветка default
610     Записывает в OverallAlignmentPoint значение GetAlignmentPointFromBoundingBoxAndDirection(EdgeDirection, OverallBoundingBox)
611     Выходит из ближайшего цикла или switch — break;
614 Перебор — for (int32 Cid: SpatiallyOrderedComponentIndex)
616   Объявляет — FVector2f ComponentAlignmentPoint = GetAlignmentPointFromBoundingBoxAndDirection(EdgeDirection, PerComponentBoundingBoxes[Cid]);
617   Если (bVertical)
619     Записывает в PerComponentTranslation[Cid] значение FVector2f(0.0, NextPosition + (OverallAlignmentPoint.Y - ComponentAlignmentPoint.Y))
621   Иначе
623     Записывает в PerComponentTranslation[Cid] значение FVector2f(NextPosition + (OverallAlignmentPoint.X - ComponentAlignmentPoint.X), 0.0)
625   Если (bEqualizeSpacing)
627     Объявляет — float ComponentSpace = static_cast<float>( bVertical ? PerComponentBoundingBoxes[Cid].Height() : PerComponentBoundingBoxes[Cid].Width());
628     Обновляет NextPosition операцией += с SpreadDirection * (ComponentSpace + GapSpace)
630   Иначе
632     Обновляет NextPosition операцией += с SpreadDirection * PerComponentSpace
635 Возвращает PerComponentTranslation
```

<a id="sym-183173"></a>

## FUVEditorUVDistributeOp::HandleTransformationOp::__anon825b9c401302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 639 · function

```
FUVEditorUVDistributeOp::HandleTransformationOp::__anon825b9c401302()
```

Лямбда AST · строки 639–707

```
638 Захват лямбды — [this, NumComponents]
640 Вызывает SortComponentsByBoundingBox()
641 Объявляет — FVector2D Center = OverallBoundingBox.Center();
644 Объявляет — TArray<FAxisAlignedBox2d> ComponentBoundingBoxes = PerComponentBoundingBoxes;
646 Объявляет — double StepAmount = 0.01;
648 Если (bEnableManualDistances)
650   Цикл — for (int32 Cid = 0; Cid < NumComponents; ++Cid)
652     Вызывает ComponentBoundingBoxes[Cid].Expand(ManualSpacing / 2.0)
656 Объявляет — bool bAnyBoxesIntersecting = false;
662 Тело цикла — do
664   Записывает в bAnyBoxesIntersecting значение false
665   Цикл — for (int32 Cid = 0; Cid < NumComponents; ++Cid)
667     Объявляет — FVector2D Adjustment = FVector2D::Zero();
668     Объявляет — bool bIsOverlapping = false;
669     Цикл — for (int32 CidOverlap = 0; CidOverlap < NumComponents; ++CidOverlap)
671       Если (Cid == CidOverlap)
673         Переходит к следующей итерации — continue;
676       Если (ComponentBoundingBoxes[Cid].Intersects(ComponentBoundingBoxes[CidOverlap]))
678         Объявляет — FVector2D Offset = (ComponentBoundingBoxes[Cid].Center() - ComponentBoundingBoxes[CidOverlap].Center());
679         Вызывает Offset.Normalize()
680         Если (Offset.IsNearlyZero())
686           Записывает в Offset.X значение FMath::Cos((2 * UE_PI / NumComponents) * Cid)
687           Записывает в Offset.Y значение FMath::Sin((2 * UE_PI / NumComponents) * Cid)
689         Записывает в Adjustment значение Adjustment + (Offset * StepAmount)
690         Записывает в bIsOverlapping значение true
693     Обновляет ComponentBoundingBoxes[Cid].Min операцией += с Adjustment
694     Обновляет ComponentBoundingBoxes[Cid].Max операцией += с Adjustment
695     Обновляет bAnyBoxesIntersecting операцией |= с bIsOverlapping
662 Условие продолжения — (bAnyBoxesIntersecting)
700 Объявляет — TArray<FVector2f> PerComponentTranslation;
701 Вызывает PerComponentTranslation.SetNum(NumComponents)
702 Цикл — for (int32 Cid = 0; Cid < NumComponents; ++Cid)
704   Записывает в PerComponentTranslation[Cid] значение (FVector2f)(ComponentBoundingBoxes[Cid].Center() - PerComponentBoundingBoxes[Cid].Center())
706 Возвращает PerComponentTranslation
```

<a id="sym-183174"></a>

## FUVEditorUVDistributeOp::HandleTransformationOp::__anon825b9c401402

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 746 · function

```
FUVEditorUVDistributeOp::HandleTransformationOp::__anon825b9c401402(const FVector2f& Translation, int32 Vid)
```

Лямбда AST · строки 746–750

```
745 Захват лямбды — [this]
747 Объявляет — FVector2f UV = FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(ResultMesh->GetVertexRef(Vid));
748 Записывает в UV значение (UV + Translation)
749 Вызывает ResultMesh->SetVertex(Vid, FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(UV))
```

<a id="sym-183175"></a>

## UUVEditorUVTransformOperatorFactory::MakeNewOperator

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Operators/UVEditorUVTransformOp.cpp, строка 778 · function

```
TUniquePtr<FDynamicMeshOperator> UUVEditorUVTransformOperatorFactory::MakeNewOperator()
```

AST · строки 778–986

```
780 Выбор ветви — switch (TransformType)
782   Ветка EUVEditorUVTransformType::Transform
784     Объявляет — UUVEditorUVTransformProperties* OpSettings = CastChecked<UUVEditorUVTransformProperties>(Settings.Get());
786     Объявляет — TUniquePtr<FUVEditorUVTransformOp> Op = MakeUnique<FUVEditorUVTransformOp>();
787     Записывает в Op->OriginalMesh значение OriginalMesh
788     Вызывает Op->SetTransform(TargetTransform)
789     Если (EdgeSelection.IsSet() && VertexSelection.IsSet())
791       Вызывает Op->SetSelection(EdgeSelection.GetValue(), VertexSelection.GetValue())
793     Записывает в Op->UVLayerIndex значение GetSelectedUVChannel()
795     Записывает в Op->Scale значение OpSettings->Scale
796     Записывает в Op->Rotation значение OpSettings->Rotation
797     Записывает в Op->Translation значение OpSettings->Translation
799     Записывает в Op->QuickTranslation значение OpSettings->QuickTranslation
800     Записывает в Op->QuickRotation значение OpSettings->QuickRotation
802     Выбор ветви — switch (OpSettings->TranslationMode)
804       Ветка EUVEditorTranslationMode::Relative
805         Записывает в Op->TranslationMode значение EUVEditorTranslationModeBackend::Relative
806         Выходит из ближайшего цикла или switch — break;
807       Ветка EUVEditorTranslationMode::Absolute
808         Записывает в Op->TranslationMode значение EUVEditorTranslationModeBackend::Absolute
809         Выходит из ближайшего цикла или switch — break;
810       Ветка default
811         Вызывает ensure(false)
814     Выбор ветви — switch (OpSettings->PivotMode)
816       Ветка EUVEditorPivotType::Origin
817         Записывает в Op->PivotMode значение EUVEditorPivotTypeBackend::Origin
818         Выходит из ближайшего цикла или switch — break;
819       Ветка EUVEditorPivotType::IndividualBoundingBoxCenter
820         Записывает в Op->PivotMode значение EUVEditorPivotTypeBackend::IndividualBoundingBoxCenter
821         Выходит из ближайшего цикла или switch — break;
822       Ветка EUVEditorPivotType::BoundingBoxCenter
823         Записывает в Op->PivotMode значение EUVEditorPivotTypeBackend::BoundingBoxCenter
824         Выходит из ближайшего цикла или switch — break;
825       Ветка EUVEditorPivotType::Manual
826         Записывает в Op->PivotMode значение EUVEditorPivotTypeBackend::Manual
827         Выходит из ближайшего цикла или switch — break;
828       Ветка default
829         Вызывает ensure(false)
831     Записывает в Op->ManualPivot значение OpSettings->ManualPivot
832     Записывает в Op->GroupingMode значение EUVEditorAlignDistributeGroupingModeBackend::IndividualBoundingBoxes
834     Возвращает Op
836   Ветка EUVEditorUVTransformType::Align
838     Объявляет — UUVEditorUVAlignProperties* OpSettings = CastChecked<UUVEditorUVAlignProperties>(Settings.Get());
840     Объявляет — TUniquePtr<FUVEditorUVAlignOp> Op = MakeUnique<FUVEditorUVAlignOp>();
841     Записывает в Op->OriginalMesh значение OriginalMesh
842     Вызывает Op->SetTransform(TargetTransform)
843     Если (EdgeSelection.IsSet() && VertexSelection.IsSet())
845       Вызывает Op->SetSelection(EdgeSelection.GetValue(), VertexSelection.GetValue())
847     Записывает в Op->UVLayerIndex значение GetSelectedUVChannel()
849     Выбор ветви — switch (OpSettings->AlignAnchor)
854       Ветка EUVEditorAlignAnchor::UDIMTile
855         Записывает в Op->AlignAnchor значение EUVEditorAlignAnchorBackend::UDIMTile
856         Выходит из ближайшего цикла или switch — break;
857       Ветка EUVEditorAlignAnchor::BoundingBox
858         Записывает в Op->AlignAnchor значение EUVEditorAlignAnchorBackend::BoundingBox
859         Выходит из ближайшего цикла или switch — break;
860       Ветка EUVEditorAlignAnchor::Manual
861         Записывает в Op->AlignAnchor значение EUVEditorAlignAnchorBackend::Manual
862         Выходит из ближайшего цикла или switch — break;
863       Ветка default
864         Вызывает ensure(false)
867     Выбор ветви — switch (OpSettings->AlignDirection)
869       Ветка EUVEditorAlignDirection::None
870         Записывает в Op->AlignDirection значение EUVEditorAlignDirectionBackend::None
871         Выходит из ближайшего цикла или switch — break;
872       Ветка EUVEditorAlignDirection::Top
873         Записывает в Op->AlignDirection значение EUVEditorAlignDirectionBackend::Top
874         Выходит из ближайшего цикла или switch — break;
875       Ветка EUVEditorAlignDirection::Bottom
876         Записывает в Op->AlignDirection значение EUVEditorAlignDirectionBackend::Bottom
877         Выходит из ближайшего цикла или switch — break;
878       Ветка EUVEditorAlignDirection::Left
879         Записывает в Op->AlignDirection значение EUVEditorAlignDirectionBackend::Left
880         Выходит из ближайшего цикла или switch — break;
881       Ветка EUVEditorAlignDirection::Right
882         Записывает в Op->AlignDirection значение EUVEditorAlignDirectionBackend::Right
883         Выходит из ближайшего цикла или switch — break;
884       Ветка EUVEditorAlignDirection::CenterVertically
885         Записывает в Op->AlignDirection значение EUVEditorAlignDirectionBackend::CenterVertically
886         Выходит из ближайшего цикла или switch — break;
887       Ветка EUVEditorAlignDirection::CenterHorizontally
888         Записывает в Op->AlignDirection значение EUVEditorAlignDirectionBackend::CenterHorizontally
889         Выходит из ближайшего цикла или switch — break;
890       Ветка default
891         Вызывает ensure(false)
894     Выбор ветви — switch (OpSettings->Grouping)
896       Ветка EUVEditorAlignDistributeGroupingMode::IndividualBoundingBoxes
897         Записывает в Op->GroupingMode значение EUVEditorAlignDistributeGroupingModeBackend::IndividualBoundingBoxes
898         Выходит из ближайшего цикла или switch — break;
899       Ветка EUVEditorAlignDistributeGroupingMode::EnclosingBoundingBox
900         Записывает в Op->GroupingMode значение EUVEditorAlignDistributeGroupingModeBackend::EnclosingBoundingBox
901         Выходит из ближайшего цикла или switch — break;
902       Ветка EUVEditorAlignDistributeGroupingMode::IndividualVertices
903         Записывает в Op->GroupingMode значение EUVEditorAlignDistributeGroupingModeBackend::IndividualVertices
904         Выходит из ближайшего цикла или switch — break;
905       Ветка default
906         Вызывает ensure(false)
909     Записывает в Op->ManualAnchor значение OpSettings->ManualAnchor
911     Возвращает Op
913   Ветка EUVEditorUVTransformType::Distribute
915     Объявляет — UUVEditorUVDistributeProperties* OpSettings = CastChecked<UUVEditorUVDistributeProperties>(Settings.Get());
917     Объявляет — TUniquePtr<FUVEditorUVDistributeOp> Op = MakeUnique<FUVEditorUVDistributeOp>();
918     Записывает в Op->OriginalMesh значение OriginalMesh
919     Вызывает Op->SetTransform(TargetTransform)
920     Если (EdgeSelection.IsSet() && VertexSelection.IsSet())
922       Вызывает Op->SetSelection(EdgeSelection.GetValue(), VertexSelection.GetValue())
924     Записывает в Op->UVLayerIndex значение GetSelectedUVChannel()
926     Выбор ветви — switch (OpSettings->DistributeMode)
928       Ветка EUVEditorDistributeMode::None
929         Записывает в Op->DistributeMode значение EUVEditorDistributeModeBackend::None
930         Выходит из ближайшего цикла или switch — break;
931       Ветка EUVEditorDistributeMode::LeftEdges
932         Записывает в Op->DistributeMode значение EUVEditorDistributeModeBackend::LeftEdges
933         Выходит из ближайшего цикла или switch — break;
934       Ветка EUVEditorDistributeMode::RightEdges
935         Записывает в Op->DistributeMode значение EUVEditorDistributeModeBackend::RightEdges
936         Выходит из ближайшего цикла или switch — break;
937       Ветка EUVEditorDistributeMode::TopEdges
938         Записывает в Op->DistributeMode значение EUVEditorDistributeModeBackend::TopEdges
939         Выходит из ближайшего цикла или switch — break;
940       Ветка EUVEditorDistributeMode::BottomEdges
941         Записывает в Op->DistributeMode значение EUVEditorDistributeModeBackend::BottomEdges
942         Выходит из ближайшего цикла или switch — break;
943       Ветка EUVEditorDistributeMode::CentersVertically
944         Записывает в Op->DistributeMode значение EUVEditorDistributeModeBackend::CentersVertically
945         Выходит из ближайшего цикла или switch — break;
946       Ветка EUVEditorDistributeMode::CentersHorizontally
947         Записывает в Op->DistributeMode значение EUVEditorDistributeModeBackend::CentersHorizontally
948         Выходит из ближайшего цикла или switch — break;
949       Ветка EUVEditorDistributeMode::VerticalSpace
950         Записывает в Op->DistributeMode значение EUVEditorDistributeModeBackend::VerticalSpace
951         Выходит из ближайшего цикла или switch — break;
952       Ветка EUVEditorDistributeMode::HorizontalSpace
953         Записывает в Op->DistributeMode значение EUVEditorDistributeModeBackend::HorizontalSpace
954         Выходит из ближайшего цикла или switch — break;
955       Ветка EUVEditorDistributeMode::MinimallyRemoveOverlap
956         Записывает в Op->DistributeMode значение EUVEditorDistributeModeBackend::MinimallyRemoveOverlap
957         Выходит из ближайшего цикла или switch — break;
958       Ветка default
959         Вызывает ensure(false)
962     Выбор ветви — switch (OpSettings->Grouping)
964       Ветка EUVEditorAlignDistributeGroupingMode::IndividualBoundingBoxes
965         Записывает в Op->GroupingMode значение EUVEditorAlignDistributeGroupingModeBackend::IndividualBoundingBoxes
966         Выходит из ближайшего цикла или switch — break;
967       Ветка EUVEditorAlignDistributeGroupingMode::EnclosingBoundingBox
968         Записывает в Op->GroupingMode значение EUVEditorAlignDistributeGroupingModeBackend::EnclosingBoundingBox
969         Выходит из ближайшего цикла или switch — break;
970       Ветка EUVEditorAlignDistributeGroupingMode::IndividualVertices
971         Записывает в Op->GroupingMode значение EUVEditorAlignDistributeGroupingModeBackend::IndividualVertices
972         Выходит из ближайшего цикла или switch — break;
973       Ветка default
974         Вызывает ensure(false)
977     Записывает в Op->bEnableManualDistances значение OpSettings->bEnableManualDistances
978     Записывает в Op->ManualExtent значение OpSettings->ManualExtent
979     Записывает в Op->ManualSpacing значение OpSettings->ManualSpacing
981     Возвращает Op
983   Ветка default
984     Возвращает nullptr
```

<a id="sym-183176"></a>

## UVEditorMeshSelectionMechanicLocals::ToggleItem

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 38 · function

```
void UVEditorMeshSelectionMechanicLocals::ToggleItem(TSet<InElementType> & Set,InElementType Item)
```

AST · строки 38–44

```
40 Если (Set.Remove(Item) == 0)
42   Вызывает Set.Add(Item)
```

<a id="sym-183177"></a>

## UVEditorMeshSelectionMechanicLocals::ToCompatibleDynamicMeshSelectionType

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 49 · function

```
FUVToolSelection::EType UVEditorMeshSelectionMechanicLocals::ToCompatibleDynamicMeshSelectionType(ESelectionMode Mode)
```

AST · строки 49–66

```
51 Выбор ветви — switch (Mode)
53   Ветка ESelectionMode::Mesh
54   Ветка ESelectionMode::Island
55   Ветка ESelectionMode::Triangle
56     Возвращает FUVToolSelection::EType::Triangle
57   Ветка ESelectionMode::Edge
58     Возвращает FUVToolSelection::EType::Edge
59   Ветка ESelectionMode::Vertex
60     Возвращает FUVToolSelection::EType::Vertex
61   Ветка ESelectionMode::None
62     Возвращает FUVToolSelection::EType::Vertex
64 Вызывает ensure(false)
65 Возвращает FUVToolSelection::EType::Vertex
```

<a id="sym-183178"></a>

## UVEditorMeshSelectionMechanicLocals::GetRectangleXY

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 69 · function

```
FAxisAlignedBox2d UVEditorMeshSelectionMechanicLocals::GetRectangleXY(const FCameraRectangle & CameraRectangle)
```

AST · строки 69–84

```
71 Вызывает ensure(CameraRectangle.bIsInitialized)
72 Объявляет — FAxisAlignedBox2d Result;
74 Объявляет — double Offset = CameraRectangle.SelectionDomain.Plane.DistanceTo(FVector::ZeroVector);
75 Объявляет — FCameraRectangle::FRectangleInPlane Domain = CameraRectangle.ProjectSelectionDomain(Offset);
78 Объявляет — const FVector MinPoint3D = CameraRectangle.PointUVToPoint3D(Domain.Plane, Domain.Rectangle.Min);
79 Объявляет — const FVector MaxPoint3D = CameraRectangle.PointUVToPoint3D(Domain.Plane, Domain.Rectangle.Max);
80 Вызывает Result.Contain(FVector2d{MinPoint3D.X, MinPoint3D.Y})
81 Вызывает Result.Contain(FVector2d{MaxPoint3D.X, MaxPoint3D.Y})
83 Возвращает Result
```

<a id="sym-183179"></a>

## UVEditorMeshSelectionMechanicLocals::XY

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 86 · function

```
FVector2d UVEditorMeshSelectionMechanicLocals::XY(const FVector3d & Point)
```

AST · строки 86–89

```
88 Возвращает {Point.X, Point.Y}
```

<a id="sym-183180"></a>

## UVEditorMeshSelectionMechanicLocals::AppendVertexIDs

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 91 · function

```
void UVEditorMeshSelectionMechanicLocals::AppendVertexIDs(const FDynamicMesh3 & Mesh,int TriangleID,TArray<int> & VertexIDs)
```

AST · строки 91–97

```
93 Объявляет — const FIndex3i& Triangle = Mesh.GetTriangleRef(TriangleID);
94 Вызывает VertexIDs.Add(Triangle.A)
95 Вызывает VertexIDs.Add(Triangle.B)
96 Вызывает VertexIDs.Add(Triangle.C)
```

<a id="sym-183181"></a>

## UVEditorMeshSelectionMechanicLocals::AppendVertexIDsIfIntersectedRectangle

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 99 · function

```
void UVEditorMeshSelectionMechanicLocals::AppendVertexIDsIfIntersectedRectangle(const FDynamicMesh3 & MeshXY0,const FAxisAlignedBox2d & RectangleXY,int TriangleID,TArray<int> & VertexIDs)
```

AST · строки 99–109

```
101 Объявляет — const FIndex3i& Triangle = MeshXY0.GetTriangleRef(TriangleID);
102 Цикл — for (int32 Index = 0; Index < 3; ++Index)
104   Если (RectangleXY.Contains(XY(MeshXY0.GetVertex(Triangle[Index]))))
106     Вызывает VertexIDs.Add(Triangle[Index])
```

<a id="sym-183182"></a>

## UVEditorMeshSelectionMechanicLocals::AppendVertexIDsIfIntersectedFrustum

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 111 · function

```
void UVEditorMeshSelectionMechanicLocals::AppendVertexIDsIfIntersectedFrustum(const FDynamicMesh3 & Mesh,const FConvexVolume & Frustum,int TriangleID,TArray<int> & VertexIDs)
```

AST · строки 111–121

```
113 Объявляет — const FIndex3i& Triangle = Mesh.GetTriangleRef(TriangleID);
114 Цикл — for (int32 Index = 0; Index < 3; ++Index)
116   Если (Frustum.IntersectPoint(Mesh.GetVertex(Triangle[Index])))
118     Вызывает VertexIDs.Add(Triangle[Index])
```

<a id="sym-183183"></a>

## UVEditorMeshSelectionMechanicLocals::AppendEdgeIDs

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 123 · function

```
void UVEditorMeshSelectionMechanicLocals::AppendEdgeIDs(const FDynamicMesh3 & Mesh,int TriangleID,TArray<int> & EdgeIDs)
```

AST · строки 123–129

```
125 Объявляет — const FIndex3i& Edges = Mesh.GetTriEdgesRef(TriangleID);
126 Вызывает EdgeIDs.Add(Edges.A)
127 Вызывает EdgeIDs.Add(Edges.B)
128 Вызывает EdgeIDs.Add(Edges.C)
```

<a id="sym-183184"></a>

## UVEditorMeshSelectionMechanicLocals::AppendEdgeIDsIfIntersectedRectangle

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 131 · function

```
void UVEditorMeshSelectionMechanicLocals::AppendEdgeIDsIfIntersectedRectangle(const FDynamicMesh3 & MeshXY0,const FAxisAlignedBox2d & RectangleXY,int TriangleID,TArray<int> & EdgeIDs)
```

AST · строки 131–143

```
133 Объявляет — const FIndex3i& Edges = MeshXY0.GetTriEdgesRef(TriangleID);
134 Цикл — for (int32 Index = 0; Index < 3; ++Index)
136   Объявляет — const FIndex2i& EdgeVerts = MeshXY0.GetEdgeRef(Edges[Index]).Vert;
137   Объявляет — const FSegment2d Segment(XY(MeshXY0.GetVertex(EdgeVerts.A)), XY(MeshXY0.GetVertex(EdgeVerts.B)));
138   Если (TestIntersection(Segment, RectangleXY))
140     Вызывает EdgeIDs.Add(Edges[Index])
```

<a id="sym-183185"></a>

## UVEditorMeshSelectionMechanicLocals::AppendEdgeIDsIfIntersectedFrustum

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 145 · function

```
void UVEditorMeshSelectionMechanicLocals::AppendEdgeIDsIfIntersectedFrustum(const FDynamicMesh3 & Mesh,const FConvexVolume & Frustum,int TriangleID,TArray<int> & EdgeIDs)
```

AST · строки 145–156

```
147 Объявляет — const FIndex3i& Edges = Mesh.GetTriEdgesRef(TriangleID);
148 Цикл — for (int32 Index = 0; Index < 3; ++Index)
150   Объявляет — const FIndex2i& EdgeVerts = Mesh.GetEdgeRef(Edges[Index]).Vert;
151   Если (Frustum.IntersectLineSegment(Mesh.GetVertex(EdgeVerts.A), Mesh.GetVertex(EdgeVerts.B)))
153     Вызывает EdgeIDs.Add(Edges[Index])
```

<a id="sym-183186"></a>

## UVEditorMeshSelectionMechanicLocals::AppendTriangleID

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 158 · function

```
void UVEditorMeshSelectionMechanicLocals::AppendTriangleID(const FDynamicMesh3 &,int TriangleID,TArray<int> & TriangleIDs)
```

Передаёт управление TriangleIDs.Add с аргументами TriangleID. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает TriangleIDs.Add(TriangleID)
```

<a id="sym-183187"></a>

## UVEditorMeshSelectionMechanicLocals::AppendTriangleIDIfIntersectedRectangle

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 163 · function

```
void UVEditorMeshSelectionMechanicLocals::AppendTriangleIDIfIntersectedRectangle(const FDynamicMesh3 & MeshXY0,const FAxisAlignedBox2d & RectangleXY,int TriangleID,TArray<int> & TriangleIDs)
```

AST · строки 163–175

```
165 Объявляет — const FIndex3i& Triangle = MeshXY0.GetTriangleRef(TriangleID);
166 Объявляет — const FTriangle2d TriangleXY(XY(MeshXY0.GetVertex(Triangle.A)), XY(MeshXY0.GetVertex(Triangle.B)), XY(MeshXY0.GetVertex(Triangle.C)));
171 Если (FIntrTriangle2AxisAlignedBox2d Intersects(TriangleXY, RectangleXY, false); Intersects.Test())
173   Вызывает TriangleIDs.Add(TriangleID)
```

<a id="sym-183188"></a>

## UVEditorMeshSelectionMechanicLocals::AppendTriangleIDIfIntersectedFrustum

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 177 · function

```
void UVEditorMeshSelectionMechanicLocals::AppendTriangleIDIfIntersectedFrustum(const FDynamicMesh3 & Mesh,const FConvexVolume & Frustum,int TriangleID,TArray<int> & TriangleIDs)
```

AST · строки 177–187

```
179 Объявляет — FVector3d V1, V2, V3;
180 Объявляет — bool bFullyContained;
181 Вызывает Mesh.GetTriVertices(TriangleID, V1, V2, V3)
183 Если (Frustum.IntersectTriangle((FVector)V1, (FVector)V2, (FVector)V3, bFullyContained))
185   Вызывает TriangleIDs.Add(TriangleID)
```

<a id="sym-183189"></a>

## UVEditorMeshSelectionMechanicLocals::TTreeBoxIntersectHelper::BuildBoxFromTree

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 203 · function

```
BoxType UVEditorMeshSelectionMechanicLocals::TTreeBoxIntersectHelper::BuildBoxFromTree(const FDynamicMeshAABBTree3 & Tree)
```

AST · строки 203–209

```
205 Объявляет — BoxType Box;
206 Вызывает Box.Contain(XY(Tree.GetBoundingBox().Min))
207 Вызывает Box.Contain(XY(Tree.GetBoundingBox().Max))
208 Возвращает Box
```

<a id="sym-183190"></a>

## UVEditorMeshSelectionMechanicLocals::TTreeBoxIntersectHelper::BuildBoxFromBox3d

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 211 · function

```
BoxType UVEditorMeshSelectionMechanicLocals::TTreeBoxIntersectHelper::BuildBoxFromBox3d(const FAxisAlignedBox3d & Box3d)
```

AST · строки 211–214

```
213 Возвращает BoxType(XY(Box3d.Min), XY(Box3d.Max))
```

<a id="sym-183191"></a>

## UVEditorMeshSelectionMechanicLocals::TTreeBoxIntersectHelper::RegionBoxTest

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 216 · function

```
bool UVEditorMeshSelectionMechanicLocals::TTreeBoxIntersectHelper::RegionBoxTest(const FAxisAlignedBox2d & Region,const FAxisAlignedBox2d & Box,bool & bFullyContained)
```

AST · строки 216–228

```
218 Записывает в bFullyContained значение false
219 Если (Region.Intersects(Box))
221   Если (Region.Contains(Box))
223     Записывает в bFullyContained значение true
225   Возвращает true
227 Возвращает false
```

<a id="sym-183192"></a>

## UVEditorMeshSelectionMechanicLocals::TTreeBoxIntersectHelper::BuildBoxFromTree

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 237 · function

```
BoxType UVEditorMeshSelectionMechanicLocals::TTreeBoxIntersectHelper::BuildBoxFromTree(const FDynamicMeshAABBTree3 & Tree)
```

AST · строки 237–243

```
239 Объявляет — BoxType Box;
240 Вызывает Box.Contain(Tree.GetBoundingBox().Min)
241 Вызывает Box.Contain(Tree.GetBoundingBox().Max)
242 Возвращает Box
```

<a id="sym-183193"></a>

## UVEditorMeshSelectionMechanicLocals::TTreeBoxIntersectHelper::BuildBoxFromBox3d

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 245 · function

```
BoxType UVEditorMeshSelectionMechanicLocals::TTreeBoxIntersectHelper::BuildBoxFromBox3d(const FAxisAlignedBox3d & Box3d)
```

AST · строки 245–248

```
247 Возвращает Box3d
```

<a id="sym-183194"></a>

## UVEditorMeshSelectionMechanicLocals::TTreeBoxIntersectHelper::RegionBoxTest

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 250 · function

```
bool UVEditorMeshSelectionMechanicLocals::TTreeBoxIntersectHelper::RegionBoxTest(const FConvexVolume & Region,const FAxisAlignedBox3d & Box,bool & bFullyContained)
```

AST · строки 250–253

```
252 Возвращает Region.IntersectBox(Box.Center(), Box.Extents(), bFullyContained)
```

<a id="sym-183195"></a>

## UVEditorMeshSelectionMechanicLocals::TTreeBoxIntersectHelper::BuildBoxFromTree

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 267 · function

```
BoxType UVEditorMeshSelectionMechanicLocals::TTreeBoxIntersectHelper::BuildBoxFromTree(const FDynamicMeshAABBTree3 & Tree)
```

AST · строки 267–273

```
269 Объявляет — BoxType Box;
270 Вызывает Box.Contain(XY(Tree.GetBoundingBox().Min))
271 Вызывает Box.Contain(XY(Tree.GetBoundingBox().Max))
272 Возвращает Box
```

<a id="sym-183196"></a>

## UVEditorMeshSelectionMechanicLocals::TTreeBoxIntersectHelper::BuildBoxFromBox3d

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 275 · function

```
BoxType UVEditorMeshSelectionMechanicLocals::TTreeBoxIntersectHelper::BuildBoxFromBox3d(const FAxisAlignedBox3d & Box3d)
```

AST · строки 275–278

```
277 Возвращает BoxType(XY(Box3d.Min), XY(Box3d.Max))
```

<a id="sym-183197"></a>

## UVEditorMeshSelectionMechanicLocals::TTreeBoxIntersectHelper::RegionBoxTest

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 280 · function

```
bool UVEditorMeshSelectionMechanicLocals::TTreeBoxIntersectHelper::RegionBoxTest(const FCircleRegion & Region,const FAxisAlignedBox2d & Box,bool & bFullyContained)
```

AST · строки 280–325

```
283 Объявляет — bool bIntersect = false;
284 Записывает в bFullyContained значение true
285 Цикл — for (int CornerIndex = 0; CornerIndex < 4; ++CornerIndex)
287   Если (FVector2d::DistSquared(Box.GetCorner(CornerIndex), Region.Center) <= Region.RadiusSquared)
289     Записывает в bIntersect значение true
291   Иначе
293     Записывает в bFullyContained значение false
295     Выходит из ближайшего цикла или switch — break;
299 Если (bIntersect)
301   Возвращает true
306 Объявляет — double DistSquared = 0;
307 Если (Region.Center.X < Box.Min.X)
309   Обновляет DistSquared операцией += с FMath::Square(Region.Center.X - Box.Min.X)
311 Иначе
311   Если (Region.Center.X > Box.Max.X)
313     Обновляет DistSquared операцией += с FMath::Square(Region.Center.X - Box.Max.X)
315 Если (Region.Center.Y < Box.Min.Y)
317   Обновляет DistSquared операцией += с FMath::Square(Region.Center.Y - Box.Min.Y)
319 Иначе
319   Если (Region.Center.Y > Box.Max.Y)
321     Обновляет DistSquared операцией += с FMath::Square(Region.Center.Y - Box.Max.Y)
324 Возвращает DistSquared <= Region.RadiusSquared
```

<a id="sym-183198"></a>

## UVEditorMeshSelectionMechanicLocals::AppendTriangleIDIfIntersectedCircle

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 328 · function

```
void UVEditorMeshSelectionMechanicLocals::AppendTriangleIDIfIntersectedCircle(const FDynamicMesh3 & Mesh,const FCircleRegion & Circle,int TriangleID,TArray<int> & TriangleIDs)
```

AST · строки 328–337

```
330 Объявляет — FVector3d V1, V2, V3;
331 Вызывает Mesh.GetTriVertices(TriangleID, V1, V2, V3)
333 Если (UE::Geometry::DoesTriangleIntersectCircle2D(FVector2d(V1), FVector2d(V2), FVector2d(V3), Circle.Center, Circle.RadiusSquared))
335   Вызывает TriangleIDs.Add(TriangleID)
```

<a id="sym-183199"></a>

## UVEditorMeshSelectionMechanicLocals::FindAllIntersections

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 344 · function

```
TArray<int32> UVEditorMeshSelectionMechanicLocals::FindAllIntersections(const FDynamicMeshAABBTree3 & Tree,const RegionType & Region,IDsFromTriangleF AppendIDs,IDsFromTriangleIfIntersectedF AppendIDsIfIntersected)
```

AST · строки 344–416

```
349 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FindAllIntersectionsAxisAlignedBox2)
350 Операция — typedef TTreeBoxIntersectHelper<RegionType> RegionPolicy;
352 Вызывает check(Tree.GetMesh())
354 Объявляет — TArray<int32> Result;
355 Объявляет — typename RegionPolicy::BoxType TreeBox = RegionPolicy::BuildBoxFromTree(Tree);
357 Объявляет — bool bFullyContained;
358 Объявляет — bool bIntersects = RegionPolicy::RegionBoxTest(Region, TreeBox, bFullyContained);
359 Если (bFullyContained)
362   Вызывает Result.Reserve(Tree.GetMesh()->TriangleCount())
363   Перебор — for (int TriangleID : Tree.GetMesh()->TriangleIndicesItr())
365     Вызывает AppendIDs(*Tree.GetMesh(), TriangleID, Result)
367   Возвращает Result
370 Объявляет — int SelectAllDepth = TNumericLimits<int>::Max();
371 Объявляет — int CurrentDepth = -1;
374 Объявляет — FDynamicMeshAABBTree3::FTreeTraversal Traversal;
376 Записывает в Traversal.NextBoxF значение [&Region, &SelectAllDepth, &CurrentDepth](const FAxisAlignedBox3d& Box3d, int Depth) { CurrentDepth = Depth; if (Depth > SelectAllDepth) { // We are deeper than the depth whose AABB was first detected to be contained in the RectangleXY, // descend and collect all leaf triangles return true; } SelectAllDepth = TNumericLimits<int>::Max(); typename RegionPolicy::BoxType RegionBox = RegionPolicy::BuildBoxFromBox3d(Box3d); bool bFullyContained; bool bIntersects = RegionPolicy::RegionBoxTest(Region, RegionBox, bFullyContained); if(bFullyContained) { SelectAllDepth = Depth; } return bIntersects; }
401 Записывает в Traversal.NextTriangleF значение [&Region, &SelectAllDepth, &CurrentDepth, &Tree, &Result, &AppendIDs, &AppendIDsIfIntersected] (int TriangleID) { if (CurrentDepth >= SelectAllDepth) { // This TriangleID is entirely contained in the selection rectangle so we can skip intersection testing return AppendIDs(*Tree.GetMesh(), TriangleID, Result); } return AppendIDsIfIntersected(*Tree.GetMesh(), Region, TriangleID, Result); }
413 Вызывает Tree.DoTraversal(Traversal)
415 Возвращает Result
```

<a id="sym-183200"></a>

## UVEditorMeshSelectionMechanicLocals::FindAllIntersections::__anon50bc764c0102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 378 · function

```
UVEditorMeshSelectionMechanicLocals::FindAllIntersections::__anon50bc764c0102(const FAxisAlignedBox3d& Box3d, int Depth)
```

Лямбда AST · строки 378–399

```
377 Захват лямбды — [&Region, &SelectAllDepth, &CurrentDepth]
379 Записывает в CurrentDepth значение Depth
380 Если (Depth > SelectAllDepth)
384   Возвращает true
387 Записывает в SelectAllDepth значение TNumericLimits<int>::Max()
388 Объявляет — typename RegionPolicy::BoxType RegionBox = RegionPolicy::BuildBoxFromBox3d(Box3d);
390 Объявляет — bool bFullyContained;
391 Объявляет — bool bIntersects = RegionPolicy::RegionBoxTest(Region, RegionBox, bFullyContained);
393 Если (bFullyContained)
395   Записывает в SelectAllDepth значение Depth
398 Возвращает bIntersects
```

<a id="sym-183201"></a>

## UVEditorMeshSelectionMechanicLocals::FindAllIntersections::__anon50bc764c0202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 404 · function

```
UVEditorMeshSelectionMechanicLocals::FindAllIntersections::__anon50bc764c0202(int TriangleID)
```

Лямбда AST · строки 404–411

```
402 Захват лямбды — [&Region, &SelectAllDepth, &CurrentDepth, &Tree, &Result, &AppendIDs, &AppendIDsIfIntersected]
405 Если (CurrentDepth >= SelectAllDepth)
408   Возвращает AppendIDs(*Tree.GetMesh(), TriangleID, Result)
410 Возвращает AppendIDsIfIntersected(*Tree.GetMesh(), Region, TriangleID, Result)
```

<a id="sym-183202"></a>

## UVEditorMeshSelectionMechanicLocals::ConvertToHitElementList

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 419 · function

```
bool UVEditorMeshSelectionMechanicLocals::ConvertToHitElementList(ESelectionMode SelectionMode,const FDynamicMesh3 & Mesh,const FDynamicMesh3 & UnwrapMesh,FDynamicMeshUVOverlay & UVOverlay,int32 HitTid,const FViewCameraState & CameraState,const FRay & Ray,TArray<int32> & IDsOut)
```

AST · строки 419–528

```
423 Если (!ensure(HitTid != IndexConstants::InvalidID && Mesh.IsTriangle(HitTid)))
425   Возвращает false
428 Вызывает IDsOut.Reset()
430 Выбор ветви — switch (SelectionMode)
432   Ветка ESelectionMode::Island
434     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Component)
435     Объявляет — FMeshConnectedComponents MeshSelectedComponent(&Mesh);
436     Объявляет — TArray<int32> SeedTriangles;
437     Вызывает SeedTriangles.Add(HitTid)
438     Объявляет — auto UVIslandPredicate = [&UnwrapMesh,&UVOverlay](int32 Triangle0, int32 Triangle1) { if (UnwrapMesh.IsTriangle(Triangle0)) { return UnwrapMesh.GetTriNeighbourTris(Triangle0).Contains(Triangle1); } else { // Triangle0 is unset, return true if Triangle1 is also. return !UnwrapMesh.IsTriangle(Triangle1); } };
448     Вызывает MeshSelectedComponent.FindTrianglesConnectedToSeeds(SeedTriangles, UVIslandPredicate)
449     Вызывает ensure(MeshSelectedComponent.Components.Num() == 1)
450     Вызывает IDsOut.Append(MoveTemp(MeshSelectedComponent.Components[0].Indices))
451     Выходит из ближайшего цикла или switch — break;
453   Ветка ESelectionMode::Edge
455     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Edge)
459     Объявляет — FIndex3i Eids = Mesh.GetTriEdges(HitTid);
461     Объявляет — FGeometrySet3 GeometrySet;
462     Цикл — for (int i = 0; i < 3; ++i)
464       Объявляет — FIndex2i Vids = Mesh.GetEdgeV(Eids[i]);
465       Объявляет — FPolyline3d Polyline(Mesh.GetVertex(Vids.A), Mesh.GetVertex(Vids.B));
466       Вызывает GeometrySet.AddCurve(Eids[i], Polyline)
469     Объявляет — FGeometrySet3::FNearest Nearest;
470     Если (GeometrySet.FindNearestCurveToRay(Ray, Nearest, [&CameraState](const FVector3d& Position1, const FVector3d& Position2) { return ToolSceneQueriesUtil::PointSnapQuery(CameraState, Position1, Position2, ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD()); }))
476       Вызывает IDsOut.Add(Nearest.ID)
478     Выходит из ближайшего цикла или switch — break;
480   Ветка ESelectionMode::Vertex
482     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Vertex)
486     Объявляет — FIndex3i Vids = Mesh.GetTriangle(HitTid);
488     Объявляет — FGeometrySet3 GeometrySet;
489     Цикл — for (int i = 0; i < 3; ++i)
491       Вызывает GeometrySet.AddPoint(Vids[i], Mesh.GetTriVertex(HitTid, i))
494     Объявляет — FGeometrySet3::FNearest Nearest;
495     Если (GeometrySet.FindNearestPointToRay(Ray, Nearest, [&CameraState](const FVector3d& Position1, const FVector3d& Position2) { return ToolSceneQueriesUtil::PointSnapQuery(CameraState, Position1, Position2, ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD()); }))
501       Вызывает IDsOut.Add(Nearest.ID)
503     Выходит из ближайшего цикла или switch — break;
505   Ветка ESelectionMode::Triangle
507     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Triangle)
509     Вызывает IDsOut.Add(HitTid)
510     Выходит из ближайшего цикла или switch — break;
512   Ветка ESelectionMode::Mesh
514     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Mesh)
516     Перебор — for (int32 Tid : Mesh.TriangleIndicesItr())
518       Вызывает IDsOut.Add(Tid)
520     Выходит из ближайшего цикла или switch — break;
522   Ветка default
523     Вызывает ensure(false)
524     Выходит из ближайшего цикла или switch — break;
527 Возвращает !IDsOut.IsEmpty()
```

<a id="sym-183203"></a>

## UVEditorMeshSelectionMechanicLocals::ConvertToHitElementList::__anon50bc764c0302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 439 · function

```
UVEditorMeshSelectionMechanicLocals::ConvertToHitElementList::__anon50bc764c0302(int32 Triangle0, int32 Triangle1)
```

Лямбда AST · строки 439–447

```
438 Захват лямбды — [&UnwrapMesh,&UVOverlay]
440 Если (UnwrapMesh.IsTriangle(Triangle0))
442   Возвращает UnwrapMesh.GetTriNeighbourTris(Triangle0).Contains(Triangle1)
444 Иначе
445   Возвращает !UnwrapMesh.IsTriangle(Triangle1)
```

<a id="sym-183204"></a>

## UVEditorMeshSelectionMechanicLocals::ConvertToHitElementList::__anon50bc764c0402

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 471 · function

```
UVEditorMeshSelectionMechanicLocals::ConvertToHitElementList::__anon50bc764c0402(const FVector3d& Position1, const FVector3d& Position2)
```

Лямбда AST · строки 471–474

```
471 Захват лямбды — [&CameraState]
472 Возвращает ToolSceneQueriesUtil::PointSnapQuery(CameraState, Position1, Position2, ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD())
```

<a id="sym-183205"></a>

## UVEditorMeshSelectionMechanicLocals::ConvertToHitElementList::__anon50bc764c0502

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 496 · function

```
UVEditorMeshSelectionMechanicLocals::ConvertToHitElementList::__anon50bc764c0502(const FVector3d& Position1, const FVector3d& Position2)
```

Лямбда AST · строки 496–499

```
496 Захват лямбды — [&CameraState]
497 Возвращает ToolSceneQueriesUtil::PointSnapQuery(CameraState, Position1, Position2, ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD())
```

<a id="sym-183206"></a>

## UVEditorMeshSelectionMechanicLocals::Convert3DHitsTo2DHits

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 530 · function

```
TArray<int32> UVEditorMeshSelectionMechanicLocals::Convert3DHitsTo2DHits(ESelectionMode SelectionMode,const FDynamicMesh3 & UnwrapMesh,const FDynamicMesh3 & AppliedMesh,const FDynamicMeshUVOverlay & UVOverlay,const TArray<int32> & IDsIn,TArray<int32> & AppliedMeshOnlyIDsOut)
```

AST · строки 530–555

```
533 Объявляет — TArray<int32> IDsOut;
534 Выбор ветви — switch (SelectionMode)
536   Ветка ESelectionMode::Triangle
537   Ветка ESelectionMode::Island
538   Ветка ESelectionMode::Mesh
539     Записывает в IDsOut значение FUVToolSelection::ConvertAppliedElementIdsToUnwrappedElementIds(FUVToolSelection::EType::Triangle, AppliedMesh, UnwrapMesh, UVOverlay, IDsIn, AppliedMeshOnlyIDsOut)
541     Выходит из ближайшего цикла или switch — break;
542   Ветка ESelectionMode::Edge
543     Записывает в IDsOut значение FUVToolSelection::ConvertAppliedElementIdsToUnwrappedElementIds(FUVToolSelection::EType::Edge, AppliedMesh, UnwrapMesh, UVOverlay, IDsIn, AppliedMeshOnlyIDsOut)
545     Выходит из ближайшего цикла или switch — break;
546   Ветка ESelectionMode::Vertex
547     Записывает в IDsOut значение FUVToolSelection::ConvertAppliedElementIdsToUnwrappedElementIds(FUVToolSelection::EType::Vertex, AppliedMesh, UnwrapMesh, UVOverlay, IDsIn, AppliedMeshOnlyIDsOut)
549     Выходит из ближайшего цикла или switch — break;
550   Ветка default
551     Вызывает ensure(false)
552     Выходит из ближайшего цикла или switch — break;
554 Возвращает IDsOut
```

<a id="sym-183207"></a>

## UVEditorMeshSelectionMechanicLocals::Convert2DHitsTo3DHits

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 557 · function

```
TArray<int32> UVEditorMeshSelectionMechanicLocals::Convert2DHitsTo3DHits(ESelectionMode SelectionMode,const FDynamicMesh3 & UnwrapMesh,const FDynamicMesh3 & AppliedMesh,const FDynamicMeshUVOverlay & UVOverlay,TArray<int32> & IDsIn)
```

AST · строки 557–582

```
560 Объявляет — TArray<int32> IDsOut;
561 Выбор ветви — switch (SelectionMode)
563   Ветка ESelectionMode::Triangle
564   Ветка ESelectionMode::Island
565   Ветка ESelectionMode::Mesh
566     Записывает в IDsOut значение FUVToolSelection::ConvertUnwrappedElementIdsToAppliedElementIds(FUVToolSelection::EType::Triangle, UnwrapMesh, AppliedMesh, UVOverlay, IDsIn)
568     Выходит из ближайшего цикла или switch — break;
569   Ветка ESelectionMode::Edge
570     Записывает в IDsOut значение FUVToolSelection::ConvertUnwrappedElementIdsToAppliedElementIds(FUVToolSelection::EType::Edge, UnwrapMesh, AppliedMesh, UVOverlay, IDsIn)
572     Выходит из ближайшего цикла или switch — break;
573   Ветка ESelectionMode::Vertex
574     Записывает в IDsOut значение FUVToolSelection::ConvertUnwrappedElementIdsToAppliedElementIds(FUVToolSelection::EType::Vertex, UnwrapMesh, AppliedMesh, UVOverlay, IDsIn)
576     Выходит из ближайшего цикла или switch — break;
577   Ветка default
578     Вызывает ensure(false)
579     Выходит из ближайшего цикла или switch — break;
581 Возвращает IDsOut
```

<a id="sym-183208"></a>

## UVEditorMeshSelectionMechanicLocals::FModeChange::FModeChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 591 · function

```
UVEditorMeshSelectionMechanicLocals::FModeChange::FModeChange(ESelectionMode BeforeIn,ESelectionMode AfterIn)
```

AST · строки 591–595

```
593 Инициализирует — : Before(BeforeIn) , After(AfterIn)
595 Пустое тело функции.
```

<a id="sym-183209"></a>

## UVEditorMeshSelectionMechanicLocals::FModeChange::Apply

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 597 · function

```
void UVEditorMeshSelectionMechanicLocals::FModeChange::Apply(UObject * Object)
```

AST · строки 597–605

```
599 Объявляет — UUVEditorMeshSelectionMechanic* SelectionMechanic = Cast<UUVEditorMeshSelectionMechanic>(Object);
600 Объявляет — FModeChangeOptions Options;
601 Записывает в Options.bConvertExisting значение false
602 Записывает в Options.bBroadcastIfConverted значение false
603 Записывает в Options.bEmitChanges значение false
604 Вызывает SelectionMechanic->SetSelectionMode(After, Options)
```

<a id="sym-183210"></a>

## UVEditorMeshSelectionMechanicLocals::FModeChange::Revert

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 607 · function

```
void UVEditorMeshSelectionMechanicLocals::FModeChange::Revert(UObject * Object)
```

AST · строки 607–615

```
609 Объявляет — UUVEditorMeshSelectionMechanic* SelectionMechanic = Cast<UUVEditorMeshSelectionMechanic>(Object);
610 Объявляет — FModeChangeOptions Options;
611 Записывает в Options.bConvertExisting значение false
612 Записывает в Options.bBroadcastIfConverted значение false
613 Записывает в Options.bEmitChanges значение false
614 Вызывает SelectionMechanic->SetSelectionMode(Before, Options)
```

<a id="sym-183211"></a>

## UVEditorMeshSelectionMechanicLocals::FModeChange::HasExpired

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 617 · function

```
bool UVEditorMeshSelectionMechanicLocals::FModeChange::HasExpired(UObject * Object) const
```

AST · строки 617–621

```
619 Объявляет — UUVEditorMeshSelectionMechanic* SelectionMechanic = Cast<UUVEditorMeshSelectionMechanic>(Object);
620 Возвращает !SelectionMechanic->IsEnabled()
```

<a id="sym-183212"></a>

## UVEditorMeshSelectionMechanicLocals::FModeChange::ToString

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 624 · function

```
FString UVEditorMeshSelectionMechanicLocals::FModeChange::ToString() const
```

Возвращает результат TEXT с аргументами "UVEditorMeshSelectionMechanicLocals::FModeChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 624–627

```
626 Возвращает TEXT("UVEditorMeshSelectionMechanicLocals::FModeChange")
```

<a id="sym-183213"></a>

## UUVEditorMeshSelectionMechanic::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 636 · function

```
void UUVEditorMeshSelectionMechanic::Setup(UInteractiveTool * ParentToolIn)
```

AST · строки 636–752

```
638 Вызывает UInteractionMechanic::Setup(ParentToolIn)
640 Объявляет — UContextObjectStore* ContextStore = GetParentTool()->GetToolManager()->GetContextObjectStore();
641 Записывает в EmitChangeAPI значение ContextStore->FindContext<UUVToolEmitChangeAPI>()
642 Вызывает check(EmitChangeAPI)
644 Записывает в UnwrapClickTargetRouter значение NewObject<ULocalSingleClickInputBehavior>()
646 Записывает в UnwrapClickTargetRouter->IsHitByClickFunc значение [this](const FInputDeviceRay& ClickPos) { return IsHitByClick(ClickPos, false); }
647 Записывает в UnwrapClickTargetRouter->OnClickedFunc значение [this](const FInputDeviceRay& ClickPos) { OnClicked(ClickPos, false); }
648 Записывает в UnwrapClickTargetRouter->OnUpdateModifierStateFunc значение [this](int ModifierID, bool bIsOn) { OnUpdateModifierState(ModifierID,bIsOn); }
650 Записывает в UnwrapHoverBehaviorTargetRouter значение NewObject<ULocalMouseHoverBehavior>()
652 Записывает в UnwrapHoverBehaviorTargetRouter->BeginHitTestFunc значение [this](const FInputDeviceRay& PressPos) { return BeginHoverSequenceHitTest(PressPos, false); }
653 Записывает в UnwrapHoverBehaviorTargetRouter->OnBeginHoverFunc значение [this](const FInputDeviceRay& DevicePos) { return OnBeginHover(DevicePos); }
654 Записывает в UnwrapHoverBehaviorTargetRouter->OnUpdateHoverFunc значение [this](const FInputDeviceRay& DevicePos) {return OnUpdateHover(DevicePos, false); }
655 Записывает в UnwrapHoverBehaviorTargetRouter->OnEndHoverFunc значение [this]() {return OnEndHover(); }
657 Записывает в LivePreviewClickTargetRouter значение NewObject<ULocalSingleClickInputBehavior>()
659 Записывает в LivePreviewClickTargetRouter->IsHitByClickFunc значение [this](const FInputDeviceRay& ClickPos) { return IsHitByClick(ClickPos, true); }
660 Записывает в LivePreviewClickTargetRouter->OnClickedFunc значение [this](const FInputDeviceRay& ClickPos) { OnClicked(ClickPos, true); }
661 Записывает в LivePreviewClickTargetRouter->OnUpdateModifierStateFunc значение [this](int ModifierID, bool bIsOn) { OnUpdateModifierState(ModifierID, bIsOn); }
663 Записывает в LivePreviewHoverBehaviorTargetRouter значение NewObject<ULocalMouseHoverBehavior>()
665 Записывает в LivePreviewHoverBehaviorTargetRouter->BeginHitTestFunc значение [this](const FInputDeviceRay& PressPos) { return BeginHoverSequenceHitTest(PressPos, true); }
668 Записывает в LivePreviewHoverBehaviorTargetRouter->OnBeginHoverFunc значение [this](const FInputDeviceRay& DevicePos) { return OnBeginHover(DevicePos); }
669 Записывает в LivePreviewHoverBehaviorTargetRouter->OnUpdateHoverFunc значение [this](const FInputDeviceRay& DevicePos) {return OnUpdateHover(DevicePos, true); }
670 Записывает в LivePreviewHoverBehaviorTargetRouter->OnEndHoverFunc значение [this]() {return OnEndHover(); }
673 Записывает в MarqueeMechanic значение NewObject<URectangleMarqueeMechanic>()
674 Записывает в MarqueeMechanic->bUseExternalClickDragBehavior значение true
675 Вызывает MarqueeMechanic->Setup(ParentToolIn)
676 Вызывает MarqueeMechanic->OnDragRectangleStarted.AddUObject(this, &UUVEditorMeshSelectionMechanic::OnDragRectangleStarted)
680 Вызывает MarqueeMechanic->OnDragRectangleFinished.AddLambda( [this](const FCameraRectangle& Rectangle, bool bCancelled) { OnDragRectangleFinished(Rectangle, bCancelled, false); })
685 Объявляет — USingleClickOrDragInputBehavior* ClickOrDragBehavior = NewObject<USingleClickOrDragInputBehavior>();
686 Вызывает ClickOrDragBehavior->Initialize(UnwrapClickTargetRouter, MarqueeMechanic)
687 Вызывает ClickOrDragBehavior->Modifiers.RegisterModifier(ShiftModifierID, FInputDeviceState::IsShiftKeyDown)
688 Вызывает ClickOrDragBehavior->Modifiers.RegisterModifier(CtrlModifierID, FInputDeviceState::IsCtrlKeyDown)
689 Вызывает ParentTool->AddInputBehavior(ClickOrDragBehavior)
691 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
692 Вызывает HoverBehavior->Initialize(UnwrapHoverBehaviorTargetRouter)
693 Вызывает ParentTool->AddInputBehavior(HoverBehavior)
695 Записывает в ViewportButtonsAPI значение ContextStore->FindContext<UUVToolViewportButtonsAPI>()
696 Вызывает check(ViewportButtonsAPI)
697 Вызывает ViewportButtonsAPI->OnSelectionModeChange.AddWeakLambda(this, [this](UUVToolSelectionAPI::EUVEditorSelectionMode NewMode) { SetSelectionMode(NewMode); })
703 Записывает в SelectionMode значение ViewportButtonsAPI->GetSelectionMode()
704 Вызывает SetIsEnabled(bIsEnabled)
706 Записывает в LivePreviewAPI значение ContextStore->FindContext<UUVToolLivePreviewAPI>()
707 Вызывает check(LivePreviewAPI)
710 Записывает в LivePreviewBehaviorSet значение NewObject<UInputBehaviorSet>()
711 Записывает в LivePreviewBehaviorSource значение NewObject<ULocalInputBehaviorSource>()
712 Записывает в LivePreviewBehaviorSource->GetInputBehaviorsFunc значение [this]() { return LivePreviewBehaviorSet; }
715 Записывает в LivePreviewMarqueeMechanic значение NewObject<URectangleMarqueeMechanic>()
716 Записывает в LivePreviewMarqueeMechanic->bUseExternalClickDragBehavior значение true
717 Записывает в LivePreviewMarqueeMechanic->bUseExternalUpdateCameraState значение true
718 Записывает в LivePreviewMarqueeMechanic->UpdateCameraStateFunc значение [this]() { FViewCameraState LivePreviewCameraState; LivePreviewAPI->GetLivePreviewCameraState(LivePreviewCameraState); return LivePreviewCameraState; }
723 Вызывает LivePreviewMarqueeMechanic->Setup(ParentToolIn)
724 Вызывает LivePreviewMarqueeMechanic->OnDragRectangleStarted.AddUObject(this, &UUVEditorMeshSelectionMechanic::OnDragRectangleStarted)
728 Вызывает LivePreviewMarqueeMechanic->OnDragRectangleFinished.AddLambda([this](const FCameraRectangle& Rectangle, bool bCancelled) { OnDragRectangleFinished(Rectangle, bCancelled, true); })
735 Объявляет — USingleClickOrDragInputBehavior* LivePreviewClickOrDragBehavior = NewObject<USingleClickOrDragInputBehavior>();
736 Вызывает LivePreviewClickOrDragBehavior->Initialize(LivePreviewClickTargetRouter, LivePreviewMarqueeMechanic)
737 Вызывает LivePreviewClickOrDragBehavior->Modifiers.RegisterModifier(ShiftModifierID, FInputDeviceState::IsShiftKeyDown)
738 Вызывает LivePreviewClickOrDragBehavior->Modifiers.RegisterModifier(CtrlModifierID, FInputDeviceState::IsCtrlKeyDown)
739 Вызывает LivePreviewBehaviorSet->Add(LivePreviewClickOrDragBehavior, this)
741 Объявляет — UMouseHoverBehavior* LivePreviewHoverBehavior = NewObject<UMouseHoverBehavior>();
742 Вызывает LivePreviewHoverBehavior->Initialize(LivePreviewHoverBehaviorTargetRouter)
743 Вызывает LivePreviewBehaviorSet->Add(LivePreviewHoverBehavior, this)
746 Если (LivePreviewAPI)
748   Записывает в LivePreviewInputRouter значение LivePreviewAPI->GetLivePreviewInputRouter()
749   Вызывает LivePreviewInputRouter->RegisterSource(LivePreviewBehaviorSource)
```

<a id="sym-183214"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0602

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 646 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0602(const FInputDeviceRay& ClickPos)
```

Лямбда AST · строки 646–646

```
646 Захват лямбды — [this]
646 Возвращает IsHitByClick(ClickPos, false)
```

<a id="sym-183215"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0702

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 647 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0702(const FInputDeviceRay& ClickPos)
```

Лямбда AST · строки 647–647

```
647 Захват лямбды — [this]
647 Вызывает OnClicked(ClickPos, false)
```

<a id="sym-183216"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0802

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 648 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0802(int ModifierID, bool bIsOn)
```

Лямбда AST · строки 648–648

```
648 Захват лямбды — [this]
648 Вызывает OnUpdateModifierState(ModifierID,bIsOn)
```

<a id="sym-183217"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0902

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 652 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0902(const FInputDeviceRay& PressPos)
```

Лямбда AST · строки 652–652

```
652 Захват лямбды — [this]
652 Возвращает BeginHoverSequenceHitTest(PressPos, false)
```

<a id="sym-183218"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0a02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 653 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0a02(const FInputDeviceRay& DevicePos)
```

Лямбда AST · строки 653–653

```
653 Захват лямбды — [this]
653 Возвращает OnBeginHover(DevicePos)
```

<a id="sym-183219"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0b02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 654 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0b02(const FInputDeviceRay& DevicePos)
```

Лямбда AST · строки 654–654

```
654 Захват лямбды — [this]
654 Возвращает OnUpdateHover(DevicePos, false)
```

<a id="sym-183220"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0c02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 655 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0c02()
```

Лямбда AST · строки 655–655

```
655 Захват лямбды — [this]
655 Возвращает OnEndHover()
```

<a id="sym-183221"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0d02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 659 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0d02(const FInputDeviceRay& ClickPos)
```

Лямбда AST · строки 659–659

```
659 Захват лямбды — [this]
659 Возвращает IsHitByClick(ClickPos, true)
```

<a id="sym-183222"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0e02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 660 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0e02(const FInputDeviceRay& ClickPos)
```

Лямбда AST · строки 660–660

```
660 Захват лямбды — [this]
660 Вызывает OnClicked(ClickPos, true)
```

<a id="sym-183223"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0f02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 661 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c0f02(int ModifierID, bool bIsOn)
```

Лямбда AST · строки 661–661

```
661 Захват лямбды — [this]
661 Вызывает OnUpdateModifierState(ModifierID, bIsOn)
```

<a id="sym-183224"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c1002

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 665 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c1002(const FInputDeviceRay& PressPos)
```

Лямбда AST · строки 665–667

```
665 Захват лямбды — [this]
666 Возвращает BeginHoverSequenceHitTest(PressPos, true)
```

<a id="sym-183225"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c1102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 668 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c1102(const FInputDeviceRay& DevicePos)
```

Лямбда AST · строки 668–668

```
668 Захват лямбды — [this]
668 Возвращает OnBeginHover(DevicePos)
```

<a id="sym-183226"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c1202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 669 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c1202(const FInputDeviceRay& DevicePos)
```

Лямбда AST · строки 669–669

```
669 Захват лямбды — [this]
669 Возвращает OnUpdateHover(DevicePos, true)
```

<a id="sym-183227"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c1302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 670 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c1302()
```

Лямбда AST · строки 670–670

```
670 Захват лямбды — [this]
670 Возвращает OnEndHover()
```

<a id="sym-183228"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c1402

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 681 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c1402(const FCameraRectangle& Rectangle, bool bCancelled)
```

Лямбда AST · строки 681–683

```
680 Захват лямбды — [this]
682 Вызывает OnDragRectangleFinished(Rectangle, bCancelled, false)
```

<a id="sym-183229"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c1502

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 698 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c1502(UUVToolSelectionAPI::EUVEditorSelectionMode NewMode)
```

Лямбда AST · строки 698–700

```
698 Захват лямбды — [this]
699 Вызывает SetSelectionMode(NewMode)
```

<a id="sym-183230"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c1602

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 712 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c1602()
```

Лямбда AST · строки 712–712

```
712 Захват лямбды — [this]
712 Возвращает LivePreviewBehaviorSet
```

<a id="sym-183231"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c1702

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 718 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c1702()
```

Лямбда AST · строки 718–722

```
718 Захват лямбды — [this]
719 Объявляет — FViewCameraState LivePreviewCameraState;
720 Вызывает LivePreviewAPI->GetLivePreviewCameraState(LivePreviewCameraState)
721 Возвращает LivePreviewCameraState
```

<a id="sym-183232"></a>

## UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c1802

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 729 · function

```
UUVEditorMeshSelectionMechanic::Setup::__anon50bc764c1802(const FCameraRectangle& Rectangle, bool bCancelled)
```

Лямбда AST · строки 729–731

```
728 Захват лямбды — [this]
730 Вызывает OnDragRectangleFinished(Rectangle, bCancelled, true)
```

<a id="sym-183233"></a>

## UUVEditorMeshSelectionMechanic::Initialize

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 754 · function

```
void UUVEditorMeshSelectionMechanic::Initialize(UWorld * World,UWorld * LivePreviewWorld,UUVToolSelectionAPI * SelectionAPIIn)
```

AST · строки 754–799

```
757 Если (HoverGeometryActor)
759   Вызывает HoverGeometryActor->Destroy()
762 Записывает в SelectionAPI значение SelectionAPIIn
764 Записывает в HoverGeometryActor значение World->SpawnActor<APreviewGeometryActor>()
766 Записывает в HoverTriangleSet значение NewObject<UTriangleSetComponent>(HoverGeometryActor)
767 Записывает в HoverTriangleSetMaterial значение ToolSetupUtil::GetCustomTwoSidedDepthOffsetMaterial(GetParentTool()->GetToolManager(), FUVEditorUXSettings::SelectionHoverTriangleFillColor, FUVEditorUXSettings::SelectionHoverTriangleDepthBias, FUVEditorUXSettings::SelectionHoverTriangleOpacity)
771 Вызывает HoverGeometryActor->SetRootComponent(HoverTriangleSet.Get())
772 Вызывает HoverTriangleSet->RegisterComponent()
774 Записывает в HoverPointSet значение NewObject<UPointSetComponent>(HoverGeometryActor)
775 Вызывает HoverPointSet->SetPointMaterial(ToolSetupUtil::GetDefaultPointComponentMaterial(GetParentTool()->GetToolManager(), false))
776 Вызывает HoverPointSet->AttachToComponent(HoverTriangleSet.Get(), FAttachmentTransformRules::KeepWorldTransform)
777 Вызывает HoverPointSet->RegisterComponent()
779 Записывает в HoverLineSet значение NewObject<ULineSetComponent>(HoverGeometryActor)
780 Вызывает HoverLineSet->SetLineMaterial(ToolSetupUtil::GetDefaultLineComponentMaterial(GetParentTool()->GetToolManager(), false))
781 Вызывает HoverLineSet->AttachToComponent(HoverTriangleSet.Get(), FAttachmentTransformRules::KeepWorldTransform)
782 Вызывает HoverLineSet->RegisterComponent()
784 Записывает в LivePreviewHoverGeometryActor значение LivePreviewWorld->SpawnActor<APreviewGeometryActor>()
786 Записывает в LivePreviewHoverTriangleSet значение NewObject<UTriangleSetComponent>(LivePreviewHoverGeometryActor)
787 Вызывает LivePreviewHoverGeometryActor->SetRootComponent(LivePreviewHoverTriangleSet.Get())
788 Вызывает LivePreviewHoverTriangleSet->RegisterComponent()
790 Записывает в LivePreviewHoverPointSet значение NewObject<UPointSetComponent>(LivePreviewHoverGeometryActor)
791 Вызывает LivePreviewHoverPointSet->SetPointMaterial(ToolSetupUtil::GetDefaultPointComponentMaterial(GetParentTool()->GetToolManager(), false))
792 Вызывает LivePreviewHoverPointSet->AttachToComponent(LivePreviewHoverTriangleSet.Get(), FAttachmentTransformRules::KeepWorldTransform)
793 Вызывает LivePreviewHoverPointSet->RegisterComponent()
795 Записывает в LivePreviewHoverLineSet значение NewObject<ULineSetComponent>(LivePreviewHoverGeometryActor)
796 Вызывает LivePreviewHoverLineSet->SetLineMaterial(ToolSetupUtil::GetDefaultLineComponentMaterial(GetParentTool()->GetToolManager(), false))
797 Вызывает LivePreviewHoverLineSet->AttachToComponent(LivePreviewHoverTriangleSet.Get(), FAttachmentTransformRules::KeepWorldTransform)
798 Вызывает LivePreviewHoverLineSet->RegisterComponent()
```

<a id="sym-183234"></a>

## UUVEditorMeshSelectionMechanic::SetIsEnabled

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 801 · function

```
void UUVEditorMeshSelectionMechanic::SetIsEnabled(bool bIsEnabledIn)
```

AST · строки 801–818

```
803 Записывает в bIsEnabled значение bIsEnabledIn
804 Если (MarqueeMechanic)
806   Вызывает MarqueeMechanic->SetIsEnabled(bIsEnabled && SelectionMode != ESelectionMode::None)
808 Если (LivePreviewMarqueeMechanic)
810   Объявляет — bool bLiveViewportMarqueeActive = bIsEnabled;
811   Обновляет bLiveViewportMarqueeActive операцией &= с SelectionMode != ESelectionMode::None
812   Вызывает LivePreviewMarqueeMechanic->SetIsEnabled(bLiveViewportMarqueeActive)
814 Если (ViewportButtonsAPI)
816   Вызывает ViewportButtonsAPI->SetSelectionButtonsEnabled(bIsEnabledIn)
```

<a id="sym-183235"></a>

## UUVEditorMeshSelectionMechanic::GetAllCanonicalTrianglesInUnwrapRadius

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 820 · function

```
TArray<UE::Geometry::FUVToolSelection> UUVEditorMeshSelectionMechanic::GetAllCanonicalTrianglesInUnwrapRadius(const FVector2d & UnwrapWorldHitPoint,double Radius) const
```

AST · строки 820–849

```
823 Объявляет — using namespace UVEditorMeshSelectionMechanicLocals;
825 Объявляет — TArray<UE::Geometry::FUVToolSelection> Output;
827 Объявляет — FCircleRegion CircleRegion;
828 Записывает в CircleRegion.Center значение UnwrapWorldHitPoint
829 Записывает в CircleRegion.RadiusSquared значение FMath::Square(FMath::Max(0, Radius))
831 Цикл — for (int32 AssetID = 0; AssetID < Targets.Num(); ++AssetID)
833   Объявляет — const FDynamicMeshAABBTree3* Tree = GetMeshSpatial(AssetID, true).Get();
834   Если (!ensure(Tree))
836     Переходит к следующей итерации — continue;
839   Объявляет — TArray<int32> TidsInRadius = FindAllIntersections(*Tree, CircleRegion, AppendTriangleID, AppendTriangleIDIfIntersectedCircle);
840   Если (TidsInRadius.Num() > 0)
842     Объявляет — FUVToolSelection& Selection = Output.Emplace_GetRef();
843     Записывает в Selection.Target значение Targets[AssetID]
844     Записывает в Selection.Type значение FUVToolSelection::EType::Triangle
845     Вызывает Selection.SelectedIDs.Append(TidsInRadius)
848 Возвращает Output
```

<a id="sym-183236"></a>

## UUVEditorMeshSelectionMechanic::SetShowHoveredElements

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 851 · function

```
void UUVEditorMeshSelectionMechanic::SetShowHoveredElements(bool bShow)
```

AST · строки 851–864

```
853 Записывает в bShowHoveredElements значение bShow
854 Если (!bShowHoveredElements)
856   Вызывает HoverPointSet->Clear()
857   Вызывает HoverLineSet->Clear()
858   Вызывает HoverTriangleSet->Clear()
860   Вызывает LivePreviewHoverPointSet->Clear()
861   Вызывает LivePreviewHoverLineSet->Clear()
862   Вызывает LivePreviewHoverTriangleSet->Clear()
```

<a id="sym-183237"></a>

## UUVEditorMeshSelectionMechanic::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 866 · function

```
void UUVEditorMeshSelectionMechanic::Shutdown()
```

AST · строки 866–893

```
870 Если (LivePreviewInputRouter.IsValid())
872   Вызывает LivePreviewInputRouter->DeregisterSource(LivePreviewBehaviorSource)
875 Если (HoverGeometryActor)
877   Вызывает HoverGeometryActor->Destroy()
878   Записывает в HoverGeometryActor значение nullptr
880 Если (LivePreviewHoverGeometryActor)
882   Вызывает LivePreviewHoverGeometryActor->Destroy()
883   Записывает в LivePreviewHoverGeometryActor значение nullptr
886 Записывает в SelectionAPI значение nullptr
887 Записывает в ViewportButtonsAPI значение nullptr
888 Записывает в LivePreviewAPI значение nullptr
889 Записывает в EmitChangeAPI значение nullptr
890 Записывает в MarqueeMechanic значение nullptr
891 Записывает в HoverTriangleSetMaterial значение nullptr
892 Записывает в LivePreviewMarqueeMechanic значение nullptr
```

<a id="sym-183238"></a>

## UUVEditorMeshSelectionMechanic::SetTargets

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 895 · function

```
void UUVEditorMeshSelectionMechanic::SetTargets(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn)
```

AST · строки 895–940

```
897 Записывает в Targets значение TargetsIn
900 Объявляет — UContextObjectStore* ContextStore = ParentTool->GetToolManager()->GetContextObjectStore();
901 Объявляет — UUVToolAABBTreeStorage* TreeStore = ContextStore->FindContext<UUVToolAABBTreeStorage>();
902 Если (!TreeStore)
904   Записывает в TreeStore значение NewObject<UUVToolAABBTreeStorage>()
905   Вызывает ContextStore->AddContextObject(TreeStore)
910 Вызывает UnwrapMeshSpatials.Reset()
911 Вызывает AppliedMeshSpatials.Reset()
912 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
914   Объявляет — TSharedPtr<FDynamicMeshAABBTree3> UnwrapTree = TreeStore->Get(Target->UnwrapCanonical.Get());
915   Если (!UnwrapTree)
917     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildAABBTreeForTarget)
918     Записывает в UnwrapTree значение MakeShared<FDynamicMeshAABBTree3>()
919     Вызывает UnwrapTree->SetMesh(Target->UnwrapCanonical.Get(), false)
921     Объявляет — FDynamicMeshAABBTree3::GetSplitAxisFunc GetSplitAxis = [](int Depth, const FAxisAlignedBox3d&) { return Depth % 2; };
923     Вызывает UnwrapTree->SetBuildOptions(16, MoveTemp(GetSplitAxis))
924     Вызывает UnwrapTree->Build()
925     Вызывает TreeStore->Set(Target->UnwrapCanonical.Get(), UnwrapTree, Target)
927   Вызывает UnwrapMeshSpatials.Add(UnwrapTree)
928   Объявляет — TSharedPtr<FDynamicMeshAABBTree3> AppliedTree = TreeStore->Get(Target->AppliedCanonical.Get());
929   Если (!AppliedTree)
931     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildAABBTreeForTarget)
932     Записывает в AppliedTree значение MakeShared<FDynamicMeshAABBTree3>()
933     Вызывает AppliedTree->SetMesh(Target->AppliedCanonical.Get(), false)
934     Вызывает AppliedTree->Build()
935     Вызывает TreeStore->Set(Target->AppliedCanonical.Get(), AppliedTree, Target)
937   Вызывает AppliedMeshSpatials.Add(AppliedTree)
```

<a id="sym-183239"></a>

## UUVEditorMeshSelectionMechanic::SetTargets::__anon50bc764c1902

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 921 · function

```
UUVEditorMeshSelectionMechanic::SetTargets::__anon50bc764c1902(int Depth, const FAxisAlignedBox3d&)
```

Лямбда AST · строки 921–921

```
921 Захват лямбды — []
921 Возвращает Depth % 2
```

<a id="sym-183240"></a>

## UUVEditorMeshSelectionMechanic::GetMeshSpatial

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 942 · function

```
TSharedPtr<FDynamicMeshAABBTree3> UUVEditorMeshSelectionMechanic::GetMeshSpatial(int32 TargetId,bool bUseUnwrap) const
```

AST · строки 942–952

```
944 Если (bUseUnwrap)
946   Возвращает UnwrapMeshSpatials[TargetId]
948 Иначе
950   Возвращает AppliedMeshSpatials[TargetId]
```

<a id="sym-183241"></a>

## UUVEditorMeshSelectionMechanic::Render

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 954 · function

```
void UUVEditorMeshSelectionMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 954–960

```
956 Вызывает MarqueeMechanic->Render(RenderAPI)
959 Вызывает GetParentTool()->GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
```

<a id="sym-183242"></a>

## UUVEditorMeshSelectionMechanic::DrawHUD

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 962 · function

```
void UUVEditorMeshSelectionMechanic::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

Передаёт управление MarqueeMechanic->DrawHUD с аргументами Canvas, RenderAPI. Сам вызов записан как отдельная инструкция.

AST · строки 962–965

```
964 Вызывает MarqueeMechanic->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-183243"></a>

## UUVEditorMeshSelectionMechanic::LivePreviewRender

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 967 · function

```
void UUVEditorMeshSelectionMechanic::LivePreviewRender(IToolsContextRenderAPI * RenderAPI)
```

Передаёт управление LivePreviewMarqueeMechanic->Render с аргументами RenderAPI. Сам вызов записан как отдельная инструкция.

AST · строки 967–970

```
969 Вызывает LivePreviewMarqueeMechanic->Render(RenderAPI)
```

<a id="sym-183244"></a>

## UUVEditorMeshSelectionMechanic::LivePreviewDrawHUD

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 972 · function

```
void UUVEditorMeshSelectionMechanic::LivePreviewDrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

Передаёт управление LivePreviewMarqueeMechanic->DrawHUD с аргументами Canvas, RenderAPI. Сам вызов записан как отдельная инструкция.

AST · строки 972–975

```
974 Вызывает LivePreviewMarqueeMechanic->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-183245"></a>

## UUVEditorMeshSelectionMechanic::IsHitByClick

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 977 · function

```
FInputRayHit UUVEditorMeshSelectionMechanic::IsHitByClick(const FInputDeviceRay & ClickPos,bool bSourceIsLivePreview)
```

AST · строки 977–984

```
979 Объявляет — FInputRayHit Hit;
982 Записывает в Hit.bHit значение bIsEnabled && SelectionMode != ESelectionMode::None
983 Возвращает Hit
```

<a id="sym-183246"></a>

## UUVEditorMeshSelectionMechanic::SetSelectionMode

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 987 · function

```
void UUVEditorMeshSelectionMechanic::SetSelectionMode(ESelectionMode TargetMode,const FModeChangeOptions & Options)
```

AST · строки 987–1082

```
990 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshSelectionMechanic_ChangeSelectionMode)
992 Объявляет — const FText TransactionName = LOCTEXT("ChangeSelectionMode", "Change Selection Mode");
994 Объявляет — using namespace UVEditorMeshSelectionMechanicLocals;
996 Объявляет — ESelectionMode OldMode = SelectionMode;
997 Если (OldMode == TargetMode)
999   Завершает вызов без значения
1001 Записывает в SelectionMode значение TargetMode
1003 Если (SelectionAPI == nullptr)
1005   Завершает вызов без значения
1009 Если (ViewportButtonsAPI)
1015   Вызывает ViewportButtonsAPI->SetSelectionMode(SelectionMode, false)
1018 Если (Options.bEmitChanges)
1020   Вызывает EmitChangeAPI->BeginUndoTransaction(TransactionName)
1021   Вызывает EmitChangeAPI->EmitToolIndependentChange(this, MakeUnique<FModeChange>(OldMode, SelectionMode), TransactionName)
1024 Вызывает MarqueeMechanic->SetIsEnabled(bIsEnabled && SelectionMode != ESelectionMode::None)
1027 Объявляет — FUVToolSelection::EType ExpectedSelectionType = ToCompatibleDynamicMeshSelectionType(SelectionMode);
1028 Объявляет — FUVToolSelection::EType CurrentSelectionType = SelectionAPI->GetSelectionsType();
1029 Если ((!SelectionAPI->HaveSelections() && !SelectionAPI->HaveUnsetElementAppliedMeshSelections()) || ExpectedSelectionType == CurrentSelectionType || !Options.bConvertExisting || SelectionMode == ESelectionMode::None)
1034   Если (Options.bEmitChanges)
1036     Вызывает EmitChangeAPI->EndUndoTransaction()
1038   Завершает вызов без значения
1042 Объявляет — const TArray<FUVToolSelection>& OriginalSelections = SelectionAPI->GetSelections();
1043 Объявляет — const TArray<FUVToolSelection>& OriginalUnsetSelections = SelectionAPI->GetUnsetElementAppliedMeshSelections();
1045 Объявляет — TArray<FUVToolSelection> NewSelections, NewUnsetSelections;
1046 Вызывает NewSelections.Reserve(OriginalSelections.Num())
1047 Вызывает NewUnsetSelections.Reserve(OriginalUnsetSelections.Num())
1048 Перебор — for (const FUVToolSelection& OriginalSelection : OriginalSelections)
1050   Вызывает NewSelections.Add(OriginalSelection.GetConvertedSelection(*OriginalSelection.Target->UnwrapCanonical, ExpectedSelectionType))
1052 Перебор — for (const FUVToolSelection& OriginalUnsetSelection : OriginalUnsetSelections)
1054   Вызывает NewUnsetSelections.Add(OriginalUnsetSelection.GetConvertedSelection(*OriginalUnsetSelection.Target->AppliedCanonical, ExpectedSelectionType))
1058 Вызывает NewSelections.RemoveAll([](const FUVToolSelection& Selection) { return Selection.SelectedIDs.IsEmpty() && !(Selection.Type == FUVToolSelection::EType::Edge && Selection.HasStableEdgeIdentifiers()); })
1063 Вызывает NewUnsetSelections.RemoveAll([](const FUVToolSelection& Selection) { return Selection.SelectedIDs.IsEmpty() && !(Selection.Type == FUVToolSelection::EType::Edge && Selection.HasStableEdgeIdentifiers()); })
1069 Вызывает SelectionAPI->BeginChange()
1070 Вызывает SelectionAPI->ClearSelections(false, false)
1071 Вызывает SelectionAPI->ClearUnsetElementAppliedMeshSelections(false, false)
1072 Вызывает SelectionAPI->SetSelections(NewSelections, false, false)
1073 Вызывает SelectionAPI->SetUnsetElementAppliedMeshSelections(NewUnsetSelections, false, false)
1074 Вызывает SelectionAPI->EndChangeAndEmitIfModified(Options.bBroadcastIfConverted)
1076 Если (Options.bEmitChanges)
1078   Вызывает EmitChangeAPI->EndUndoTransaction()
1081 Завершает вызов без значения
```

<a id="sym-183247"></a>

## UUVEditorMeshSelectionMechanic::SetSelectionMode::__anon50bc764c1a02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1058 · function

```
UUVEditorMeshSelectionMechanic::SetSelectionMode::__anon50bc764c1a02(const FUVToolSelection& Selection)
```

Лямбда AST · строки 1058–1061

```
1058 Захват лямбды — []
1059 Возвращает Selection.SelectedIDs.IsEmpty() && !(Selection.Type == FUVToolSelection::EType::Edge && Selection.HasStableEdgeIdentifiers())
```

<a id="sym-183248"></a>

## UUVEditorMeshSelectionMechanic::SetSelectionMode::__anon50bc764c1b02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1063 · function

```
UUVEditorMeshSelectionMechanic::SetSelectionMode::__anon50bc764c1b02(const FUVToolSelection& Selection)
```

Лямбда AST · строки 1063–1066

```
1063 Захват лямбды — []
1064 Возвращает Selection.SelectedIDs.IsEmpty() && !(Selection.Type == FUVToolSelection::EType::Edge && Selection.HasStableEdgeIdentifiers())
```

<a id="sym-183249"></a>

## UUVEditorMeshSelectionMechanic::ModifyExistingSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1084 · function

```
void UUVEditorMeshSelectionMechanic::ModifyExistingSelection(TSet<int32> & SelectionSetToModify,const TArray<int32> & SelectedIDs)
```

AST · строки 1084–1111

```
1087 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshSelectionMechanic_UpdateCurrentSelection)
1089 Объявляет — using namespace UVEditorMeshSelectionMechanicLocals;
1091 Если (ShouldAddToSelection())
1093   Вызывает SelectionSetToModify.Append(SelectedIDs)
1095 Иначе
1095   Если (ShouldToggleFromSelection())
1097     Перебор — for (int32 ID : SelectedIDs)
1099       Вызывает ToggleItem(SelectionSetToModify, ID)
1102   Иначе
1102     Если (ShouldRemoveFromSelection())
1104       Записывает в SelectionSetToModify значение SelectionSetToModify.Difference(TSet<int32>(SelectedIDs))
1106     Иначе
1109       Вызывает ensure(false)
```

<a id="sym-183250"></a>

## UUVEditorMeshSelectionMechanic::OnClicked

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1113 · function

```
void UUVEditorMeshSelectionMechanic::OnClicked(const FInputDeviceRay & ClickPos,bool bSourceIsLivePreview)
```

AST · строки 1113–1213

```
1115 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshSelectionMechanic_OnClicked)
1117 Объявляет — using namespace UVEditorMeshSelectionMechanicLocals;
1120 Если (!ensure(bIsEnabled))
1122   Завершает вызов без значения
1125 Объявляет — FUVToolSelection::EType ElementType = ToCompatibleDynamicMeshSelectionType(SelectionMode);
1127 Объявляет — int32 HitAssetID = IndexConstants::InvalidID;
1128 Объявляет — int32 HitTid = IndexConstants::InvalidID;
1129 Объявляет — int32 ExistingSelectionIndex = IndexConstants::InvalidID;
1130 Объявляет — TArray<int32> NewIDs, NewUnsetIDs;
1132 Объявляет — bool bTidIsHit = GetHitTid(ClickPos, HitTid, HitAssetID, !bSourceIsLivePreview, &ExistingSelectionIndex);
1133 Объявляет — bool bHitConversionSucceeded = false;
1134 Если (bTidIsHit)
1136   Объявляет — FDynamicMesh3* UnwrapMesh = Targets[HitAssetID]->UnwrapCanonical.Get();
1137   Объявляет — FDynamicMesh3* AppliedMesh = Targets[HitAssetID]->AppliedCanonical.Get();
1138   Объявляет — FDynamicMesh3* Mesh = bSourceIsLivePreview ? AppliedMesh : UnwrapMesh;
1139   Объявляет — FDynamicMeshUVOverlay& UVOverlay = *Mesh->Attributes()->GetUVLayer(Targets[HitAssetID]->UVLayerIndex);
1140   Записывает в bHitConversionSucceeded значение ConvertToHitElementList(SelectionMode, *Mesh, *UnwrapMesh, UVOverlay, HitTid, CameraState, ClickPos.WorldRay, NewIDs)
1142   Если (bSourceIsLivePreview)
1144     Записывает в NewIDs значение Convert3DHitsTo2DHits(SelectionMode, *UnwrapMesh, *AppliedMesh, UVOverlay, NewIDs, NewUnsetIDs)
1147 Если (!bTidIsHit || !bHitConversionSucceeded)
1150   Если (ShouldRestartSelection())
1152     Вызывает SelectionAPI->BeginChange()
1153     Если (SelectionAPI->HaveSelections())
1155       Вызывает SelectionAPI->ClearSelections(false, false)
1157     Если (SelectionAPI->HaveUnsetElementAppliedMeshSelections())
1159       Вызывает SelectionAPI->ClearUnsetElementAppliedMeshSelections(false, false)
1161     Вызывает SelectionAPI->EndChangeAndEmitIfModified(true)
1163   Завершает вызов без значения
1166 Объявляет — TArray<FUVToolSelection> NewSelections;
1167 Объявляет — TArray<FUVToolSelection> NewUnsetSelections;
1168 Если (!ShouldRestartSelection())
1170   Записывает в NewSelections значение SelectionAPI->GetSelections()
1171   Записывает в NewUnsetSelections значение SelectionAPI->GetUnsetElementAppliedMeshSelections()
1174 Объявляет — auto ProcessNewSelections = [this, &ExistingSelectionIndex, &HitAssetID, &ElementType](const TArray<int32>& IdsIn, TArray<FUVToolSelection>& Selections) { if (IdsIn.IsEmpty()) { // Nothing to add or modify. } else if (ShouldRestartSelection() || (ExistingSelectionIndex == IndexConstants::InvalidID && !ShouldRemoveFromSelection())) { // Make a new selection object Selections.Emplace(); Selections.Last().Target = Targets[HitAssetID]; Selections.Last().Type = ElementType; Selections.Last().SelectedIDs.Append(IdsIn); } else if (ExistingSelectionIndex != IndexConstants::InvalidID) { // Modify the existing selection object ModifyExistingSelection(Selections[ExistingSelectionIndex].SelectedIDs, IdsIn); // Object may end up empty due to subtraction or toggle, in which case it needs to be removed. if (Selections[ExistingSelectionIndex].IsEmpty()) { Selections.RemoveAt(ExistingSelectionIndex); } } else { // The only way we can get here is if didn't have an existing selection and were trying // to remove selection, in which case we do nothing. ensure(ExistingSelectionIndex == IndexConstants::InvalidID && ShouldRemoveFromSelection()); } };
1207 Вызывает ProcessNewSelections(NewIDs, NewSelections)
1208 Вызывает ProcessNewSelections(NewUnsetIDs, NewUnsetSelections)
1209 Вызывает SelectionAPI->BeginChange()
1210 Вызывает SelectionAPI->SetSelections(NewSelections, false, false)
1211 Вызывает SelectionAPI->SetUnsetElementAppliedMeshSelections(NewUnsetSelections, false, false)
1212 Вызывает SelectionAPI->EndChangeAndEmitIfModified(true)
```

<a id="sym-183251"></a>

## UUVEditorMeshSelectionMechanic::OnClicked::__anon50bc764c1c02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1175 · function

```
UUVEditorMeshSelectionMechanic::OnClicked::__anon50bc764c1c02(const TArray<int32>& IdsIn, TArray<FUVToolSelection>& Selections)
```

Лямбда AST · строки 1175–1206

```
1174 Захват лямбды — [this, &ExistingSelectionIndex, &HitAssetID, &ElementType]
1176 Если (IdsIn.IsEmpty())
1180 Иначе
1180   Если (ShouldRestartSelection() || (ExistingSelectionIndex == IndexConstants::InvalidID && !ShouldRemoveFromSelection()))
1184     Вызывает Selections.Emplace()
1185     Записывает в Selections.Last().Target значение Targets[HitAssetID]
1186     Записывает в Selections.Last().Type значение ElementType
1187     Вызывает Selections.Last().SelectedIDs.Append(IdsIn)
1189   Иначе
1189     Если (ExistingSelectionIndex != IndexConstants::InvalidID)
1192       Вызывает ModifyExistingSelection(Selections[ExistingSelectionIndex].SelectedIDs, IdsIn)
1195       Если (Selections[ExistingSelectionIndex].IsEmpty())
1197         Вызывает Selections.RemoveAt(ExistingSelectionIndex)
1200     Иначе
1204       Вызывает ensure(ExistingSelectionIndex == IndexConstants::InvalidID && ShouldRemoveFromSelection())
```

<a id="sym-183252"></a>

## UUVEditorMeshSelectionMechanic::GetHitTid

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1216 · function

```
bool UUVEditorMeshSelectionMechanic::GetHitTid(const FInputDeviceRay & ClickPos,int32 & TidOut,int32 & AssetIDOut,bool bUseUnwrap,int32 * ExistingSelectionObjectIndexOut)
```

AST · строки 1216–1236

```
1219 Объявляет — FRaycastResult HitResult;
1220 Объявляет — bool bSuccess = RaycastCanonicals(ClickPos.WorldRay, bUseUnwrap, true, HitResult);
1221 Записывает в AssetIDOut значение HitResult.AssetID
1222 Записывает в TidOut значение HitResult.Tid
1223 Если (ExistingSelectionObjectIndexOut)
1225   Записывает в *ExistingSelectionObjectIndexOut значение IndexConstants::InvalidID
1226   Если (bSuccess)
1228     Объявляет — const TArray<FUVToolSelection>& Selections = SelectionAPI->GetSelections();
1229     Записывает в *ExistingSelectionObjectIndexOut значение Selections.IndexOfByPredicate([this, AssetIDOut](const FUVToolSelection& Selection) { return Selection.Target == Targets[AssetIDOut]; })
1235 Возвращает TidOut != IndexConstants::InvalidID
```

<a id="sym-183253"></a>

## UUVEditorMeshSelectionMechanic::GetHitTid::__anon50bc764c1d02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1230 · function

```
UUVEditorMeshSelectionMechanic::GetHitTid::__anon50bc764c1d02(const FUVToolSelection& Selection)
```

Лямбда AST · строки 1230–1232

```
1229 Захват лямбды — [this, AssetIDOut]
1231 Возвращает Selection.Target == Targets[AssetIDOut]
```

<a id="sym-183254"></a>

## UUVEditorMeshSelectionMechanic::RaycastCanonicals

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1238 · function

```
bool UUVEditorMeshSelectionMechanic::RaycastCanonicals(const FRay & WorldRay,bool bRaycastIsForUnwrap,bool bPreferSelected,FRaycastResult & HitOut) const
```

AST · строки 1238–1301

```
1241 Объявляет — auto RayCastSpatial = [this, &WorldRay, &HitOut, bRaycastIsForUnwrap](int32 AssetID) { FTransform3d TargetTransform; if (bRaycastIsForUnwrap) { TargetTransform = Targets[AssetID]->UnwrapPreview->PreviewMesh->GetTransform(); } else { TargetTransform = Targets[AssetID]->AppliedPreview->PreviewMesh->GetTransform(); } FRay3d LocalRay( (FVector3d)TargetTransform.InverseTransformPosition(WorldRay.Origin), (FVector3d)TargetTransform.InverseTransformVector(WorldRay.Direction)); double RayT = 0; if (GetMeshSpatial(AssetID, bRaycastIsForUnwrap)->FindNearestHitTriangle(LocalRay, RayT, HitOut.Tid)) { HitOut.AssetID = AssetID; HitOut.HitPosition = TargetTransform.TransformPosition(LocalRay.PointAt(RayT)); return true; } return false; };
1267 Объявляет — TArray<bool> SpatialTriedFlags;
1268 Вызывает SpatialTriedFlags.SetNum(Targets.Num())
1269 Объявляет — const TArray<FUVToolSelection>& Selections = SelectionAPI->GetSelections();
1271 Если (bPreferSelected)
1273   Цикл — for (int32 SelectionIndex = 0; SelectionIndex < Selections.Num(); ++SelectionIndex)
1275     Объявляет — const FUVToolSelection& Selection = Selections[SelectionIndex];
1276     Если (ensure(Selection.Target.IsValid() && Selection.Target->AssetID < Targets.Num()))
1278       Если (RayCastSpatial(Selection.Target->AssetID))
1280         Возвращает true
1282       Записывает в SpatialTriedFlags[Selection.Target->AssetID] значение true
1288 Цикл — for (int32 AssetID = 0; AssetID < Targets.Num(); ++AssetID)
1290   Если (SpatialTriedFlags[AssetID])
1292     Переходит к следующей итерации — continue;
1294   Если (RayCastSpatial(AssetID))
1296     Возвращает true
1300 Возвращает false
```

<a id="sym-183255"></a>

## UUVEditorMeshSelectionMechanic::RaycastCanonicals::__anon50bc764c1e02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1241 · function

```
UUVEditorMeshSelectionMechanic::RaycastCanonicals::__anon50bc764c1e02(int32 AssetID)
```

Лямбда AST · строки 1241–1264

```
1241 Захват лямбды — [this, &WorldRay, &HitOut, bRaycastIsForUnwrap]
1242 Объявляет — FTransform3d TargetTransform;
1243 Если (bRaycastIsForUnwrap)
1245   Записывает в TargetTransform значение Targets[AssetID]->UnwrapPreview->PreviewMesh->GetTransform()
1247 Иначе
1249   Записывает в TargetTransform значение Targets[AssetID]->AppliedPreview->PreviewMesh->GetTransform()
1252 Объявляет — FRay3d LocalRay( (FVector3d)TargetTransform.InverseTransformPosition(WorldRay.Origin), (FVector3d)TargetTransform.InverseTransformVector(WorldRay.Direction));
1256 Объявляет — double RayT = 0;
1257 Если (GetMeshSpatial(AssetID, bRaycastIsForUnwrap)->FindNearestHitTriangle(LocalRay, RayT, HitOut.Tid))
1259   Записывает в HitOut.AssetID значение AssetID
1260   Записывает в HitOut.HitPosition значение TargetTransform.TransformPosition(LocalRay.PointAt(RayT))
1261   Возвращает true
1263 Возвращает false
```

<a id="sym-183256"></a>

## UUVEditorMeshSelectionMechanic::OnDragRectangleStarted

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1303 · function

```
void UUVEditorMeshSelectionMechanic::OnDragRectangleStarted()
```

AST · строки 1303–1342

```
1305 Объявляет — using namespace UVEditorMeshSelectionMechanicLocals;
1307 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshSelectionMechanic_OnDragRectangleStarted)
1309 Записывает в PreDragSelections значение SelectionAPI->GetSelections()
1310 Записывает в PreDragUnsetSelections значение SelectionAPI->GetUnsetElementAppliedMeshSelections()
1311 Вызывает SelectionAPI->BeginChange()
1313 Вызывает AssetIDToPreDragSelection.Reset()
1314 Вызывает AssetIDToPreDragUnsetSelection.Reset()
1315 Вызывает AssetIDToPreDragSelection.SetNumZeroed(Targets.Num())
1316 Вызывает AssetIDToPreDragUnsetSelection.SetNumZeroed(Targets.Num())
1317 Объявляет — FUVToolSelection::EType ExpectedSelectionType = ToCompatibleDynamicMeshSelectionType(SelectionMode);
1319 Если (SelectionAPI->HaveSelections() && SelectionAPI->GetSelectionsType() == ExpectedSelectionType)
1322   Перебор — for (FUVToolSelection& Selection : PreDragSelections)
1324     Если (ensure(Selection.Type == ExpectedSelectionType))
1326       Записывает в AssetIDToPreDragSelection[Selection.Target->AssetID] значение &Selection
1330 Если (SelectionAPI->HaveUnsetElementAppliedMeshSelections() && SelectionAPI->GetSelectionsType() == ExpectedSelectionType)
1333   Перебор — for (FUVToolSelection& Selection : PreDragUnsetSelections)
1335     Если (ensure(Selection.Type == ExpectedSelectionType))
1337       Записывает в AssetIDToPreDragUnsetSelection[Selection.Target->AssetID] значение &Selection
```

<a id="sym-183257"></a>

## UUVEditorMeshSelectionMechanic::OnDragRectangleChanged

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1344 · function

```
void UUVEditorMeshSelectionMechanic::OnDragRectangleChanged(const FCameraRectangle & CurrentRectangle,bool bSourceIsLivePreview)
```

AST · строки 1344–1552

```
1346 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshSelectionMechanic_OnDragRectangleChanged)
1348 Объявляет — using namespace UVEditorMeshSelectionMechanicLocals;
1350 Объявляет — TArray<FUVToolSelection> NewSelections, NewUnsetSelections;
1351 Объявляет — FUVToolSelection::EType SelectionType = ToCompatibleDynamicMeshSelectionType(SelectionMode);
1354 Цикл — for (int32 AssetID = 0; AssetID < Targets.Num(); ++AssetID)
1357   Объявляет — FAxisAlignedBox2d RectangleXY = GetRectangleXY(CurrentRectangle);
1362   Объявляет — FTransform3d TargetTransform = Targets[AssetID]->AppliedPreview->PreviewMesh->GetTransform();
1363   Объявляет — FConvexVolume WorldSpaceFrustum = CurrentRectangle.FrustumAsConvexVolume();
1364   Объявляет — FMatrix InverseTargetTransform(FTransform(TargetTransform).ToInverseMatrixWithScale());
1365   Объявляет — FConvexVolume LocalFrustum;
1366   Вызывает LocalFrustum.Planes.Empty(6)
1367   Перебор — for (const FPlane& Plane : WorldSpaceFrustum.Planes)
1369     Вызывает LocalFrustum.Planes.Add(Plane.TransformBy(InverseTargetTransform))
1371   Вызывает LocalFrustum.Init()
1373   Объявляет — const FDynamicMesh3& Mesh = *Targets[AssetID]->AppliedCanonical;
1374   Объявляет — const FDynamicMesh3& UnwrapMesh = *Targets[AssetID]->UnwrapCanonical;
1375   Объявляет — const FDynamicMeshUVOverlay& UVOverlay = *Mesh.Attributes()->GetUVLayer(Targets[AssetID]->UVLayerIndex);
1377   Объявляет — TArray<int32> RectangleSelectedIDs, UnsetRectangleSelectedIDs;
1378   Объявляет — const FDynamicMeshAABBTree3& Tree = *GetMeshSpatial(AssetID, !bSourceIsLivePreview);
1380   Если (SelectionMode == ESelectionMode::Vertex)
1382     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshSelectionMechanic_OnDragRectangleChanged_Vertex)
1384     Если (bSourceIsLivePreview)
1386       Записывает в RectangleSelectedIDs значение FindAllIntersections( Tree, LocalFrustum, AppendVertexIDs, AppendVertexIDsIfIntersectedFrustum)
1389     Иначе
1391       Записывает в RectangleSelectedIDs значение FindAllIntersections( Tree, RectangleXY, AppendVertexIDs, AppendVertexIDsIfIntersectedRectangle)
1395   Иначе
1395     Если (SelectionMode == ESelectionMode::Edge)
1397       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshSelectionMechanic_OnDragRectangleChanged_Edge)
1399       Если (bSourceIsLivePreview)
1401         Записывает в RectangleSelectedIDs значение FindAllIntersections( Tree, LocalFrustum, AppendEdgeIDs, AppendEdgeIDsIfIntersectedFrustum)
1404       Иначе
1406         Записывает в RectangleSelectedIDs значение FindAllIntersections( Tree, RectangleXY, AppendEdgeIDs, AppendEdgeIDsIfIntersectedRectangle)
1410     Иначе
1410       Если (SelectionMode == ESelectionMode::Triangle)
1412         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshSelectionMechanic_OnDragRectangleChanged_Triangle)
1414         Если (bSourceIsLivePreview)
1416           Записывает в RectangleSelectedIDs значение FindAllIntersections( Tree, LocalFrustum, AppendTriangleID, AppendTriangleIDIfIntersectedFrustum)
1419         Иначе
1421           Записывает в RectangleSelectedIDs значение FindAllIntersections( Tree, RectangleXY, AppendTriangleID, AppendTriangleIDIfIntersectedRectangle)
1425       Иначе
1425         Если (SelectionMode == ESelectionMode::Island)
1427           Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshSelectionMechanic_OnDragRectangleChanged_Component)
1429           Объявляет — TArray<int32> SeedTriangles;
1430           Если (bSourceIsLivePreview)
1432             Записывает в SeedTriangles значение FindAllIntersections( Tree, LocalFrustum, AppendTriangleID, AppendTriangleIDIfIntersectedFrustum)
1435           Иначе
1437             Записывает в SeedTriangles значение FindAllIntersections( Tree, RectangleXY, AppendTriangleID, AppendTriangleIDIfIntersectedRectangle)
1444           Объявляет — FMeshConnectedComponents MeshSelectedComponent(Tree.GetMesh());
1445           Объявляет — auto ConnectedComponentsPredicate = [&UnwrapMesh](int32 TriangleA, int32 TriangleB) { if (UnwrapMesh.IsTriangle(TriangleA)) { return UnwrapMesh.GetTriNeighbourTris(TriangleA).Contains(TriangleB); } else { return !UnwrapMesh.IsTriangle(TriangleB); } };
1456           Если (bSourceIsLivePreview)
1458             Вызывает MeshSelectedComponent.FindTrianglesConnectedToSeeds(SeedTriangles, ConnectedComponentsPredicate)
1460           Иначе
1462             Вызывает MeshSelectedComponent.FindTrianglesConnectedToSeeds(SeedTriangles)
1464           Цикл — for (int ComponentIndex = 0; ComponentIndex < MeshSelectedComponent.Components.Num(); ComponentIndex++)
1466             Вызывает RectangleSelectedIDs.Append(MoveTemp(MeshSelectedComponent.Components[ComponentIndex].Indices))
1469         Иначе
1469           Если (SelectionMode == ESelectionMode::Mesh)
1471             Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshSelectionMechanic_OnDragRectangleChanged_Mesh)
1475             Объявляет — TArray<int32> SelectedIDs;
1476             Если (bSourceIsLivePreview)
1478               Записывает в SelectedIDs значение FindAllIntersections( Tree, LocalFrustum, AppendTriangleID, AppendTriangleIDIfIntersectedFrustum)
1481             Иначе
1483               Записывает в SelectedIDs значение FindAllIntersections( Tree, RectangleXY, AppendTriangleID, AppendTriangleIDIfIntersectedRectangle)
1486             Если (!SelectedIDs.IsEmpty())
1488               Перебор — for (int32 Tid : Tree.GetMesh()->TriangleIndicesItr())
1490                 Вызывает RectangleSelectedIDs.Add(Tid)
1494           Иначе
1496             Вызывает checkSlow(false)
1499   Если (bSourceIsLivePreview)
1501     Записывает в RectangleSelectedIDs значение Convert3DHitsTo2DHits(SelectionMode, UnwrapMesh, Mesh, UVOverlay, RectangleSelectedIDs, UnsetRectangleSelectedIDs)
1505   Объявляет — const FUVToolSelection* PreDragSelection = AssetIDToPreDragSelection[AssetID];
1506   Объявляет — const FUVToolSelection* PreDragUnsetSelection = AssetIDToPreDragUnsetSelection[AssetID];
1508   Объявляет — auto ProcessSelection = [this, &AssetID, &SelectionType](const TArray<int32>& IdsIn, const FUVToolSelection* OldSelection, TArray<FUVToolSelection>& Selections) { if (IdsIn.IsEmpty()) { if (!ShouldRestartSelection() && OldSelection) { // Keep the existing selection object with no modification. Selections.Emplace(*OldSelection); } } else if (ShouldRestartSelection() || (!OldSelection && !ShouldRemoveFromSelection())) { // Make a new selection object Selections.Emplace(); Selections.Last().Target = Targets[AssetID]; Selections.Last().Type = SelectionType; Selections.Last().SelectedIDs.Append(IdsIn); } else if (OldSelection) { // Modify the existing selection object FUVToolSelection NewSelection(*OldSelection); ModifyExistingSelection(NewSelection.SelectedIDs, IdsIn); // The object may become empty from a removal or toggle, in which case don't add it.
				if (!NewSelection.IsEmpty())
				{
					Selections.Add(MoveTemp(NewSelection));
				}
			}
			else
			{
				// The only way we can get here is if didn't have an existing selection and were trying // to remove selection, in which case we do nothing. ensure(!OldSelection && ShouldRemoveFromSelection()); } };
1545   Вызывает ProcessSelection(RectangleSelectedIDs, PreDragSelection, NewSelections)
1546   Вызывает ProcessSelection(UnsetRectangleSelectedIDs, PreDragUnsetSelection, NewUnsetSelections)
1549 Вызывает SelectionAPI->SetSelections(NewSelections, false, false)
1550 Вызывает SelectionAPI->SetUnsetElementAppliedMeshSelections(NewUnsetSelections, false, false)
1551 Вызывает OnDragSelectionChanged.Broadcast()
```

<a id="sym-183258"></a>

## UUVEditorMeshSelectionMechanic::OnDragRectangleChanged::__anon50bc764c1f02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1446 · function

```
UUVEditorMeshSelectionMechanic::OnDragRectangleChanged::__anon50bc764c1f02(int32 TriangleA, int32 TriangleB)
```

Лямбда AST · строки 1446–1455

```
1445 Захват лямбды — [&UnwrapMesh]
1447 Если (UnwrapMesh.IsTriangle(TriangleA))
1449   Возвращает UnwrapMesh.GetTriNeighbourTris(TriangleA).Contains(TriangleB)
1451 Иначе
1453   Возвращает !UnwrapMesh.IsTriangle(TriangleB)
```

<a id="sym-183259"></a>

## UUVEditorMeshSelectionMechanic::OnDragRectangleChanged::__anon50bc764c2002

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1509 · function

```
UUVEditorMeshSelectionMechanic::OnDragRectangleChanged::__anon50bc764c2002(const TArray<int32>& IdsIn, const FUVToolSelection* OldSelection, TArray<FUVToolSelection>& Selections)
```

Лямбда AST · строки 1509–1544

```
1508 Захват лямбды — [this, &AssetID, &SelectionType]
1510 Если (IdsIn.IsEmpty())
1512   Если (!ShouldRestartSelection() && OldSelection)
1515     Вызывает Selections.Emplace(*OldSelection)
1518 Иначе
1518   Если (ShouldRestartSelection() || (!OldSelection && !ShouldRemoveFromSelection()))
1521     Вызывает Selections.Emplace()
1522     Записывает в Selections.Last().Target значение Targets[AssetID]
1523     Записывает в Selections.Last().Type значение SelectionType
1524     Вызывает Selections.Last().SelectedIDs.Append(IdsIn)
1526   Иначе
1526     Если (OldSelection)
1529       Объявляет — FUVToolSelection NewSelection(*OldSelection);
1530       Вызывает ModifyExistingSelection(NewSelection.SelectedIDs, IdsIn)
1533       Если (!NewSelection.IsEmpty())
1535         Вызывает Selections.Add(MoveTemp(NewSelection))
1538     Иначе
1542       Вызывает ensure(!OldSelection && ShouldRemoveFromSelection())
```

<a id="sym-183260"></a>

## UUVEditorMeshSelectionMechanic::OnDragRectangleFinished

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1555 · function

```
void UUVEditorMeshSelectionMechanic::OnDragRectangleFinished(const FCameraRectangle & CurrentRectangle,bool bCancelled,bool bSourceIsLivePreview)
```

AST · строки 1555–1567

```
1557 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshSelectionMechanic_OnDragRectangleFinished)
1561 Вызывает OnDragRectangleChanged(CurrentRectangle, bSourceIsLivePreview)
1563 Если (!bCancelled)
1565   Вызывает SelectionAPI->EndChangeAndEmitIfModified(true)
```

<a id="sym-183261"></a>

## UUVEditorMeshSelectionMechanic::OnUpdateModifierState

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1569 · function

```
void UUVEditorMeshSelectionMechanic::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 1569–1582

```
1571 Выбор ветви — switch (ModifierID)
1573   Ветка ShiftModifierID
1574     Записывает в bShiftToggle значение bIsOn
1575     Выходит из ближайшего цикла или switch — break;
1576   Ветка CtrlModifierID
1577     Записывает в bCtrlToggle значение bIsOn
1578     Выходит из ближайшего цикла или switch — break;
1579   Ветка default
1580     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-183262"></a>

## UUVEditorMeshSelectionMechanic::BeginHoverSequenceHitTest

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1584 · function

```
FInputRayHit UUVEditorMeshSelectionMechanic::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos,bool bSourceIsLivePreview)
```

AST · строки 1584–1605

```
1586 Объявляет — FInputRayHit Hit;
1587 Если (!bIsEnabled || !bShowHoveredElements || SelectionMode == ESelectionMode::None)
1589   Записывает в Hit.bHit значение false
1590   Возвращает Hit
1593 Объявляет — ESelectionMode Mode = SelectionMode;
1594 Если (Mode != ESelectionMode::Vertex && Mode != ESelectionMode::Edge)
1596   Записывает в Mode значение ESelectionMode::Triangle
1600 Объявляет — int32 Tid = IndexConstants::InvalidID;
1601 Объявляет — int32 AssetID = IndexConstants::InvalidID;
1602 Записывает в Hit.bHit значение GetHitTid(PressPos, Tid, AssetID, !bSourceIsLivePreview)
1604 Возвращает Hit
```

<a id="sym-183263"></a>

## UUVEditorMeshSelectionMechanic::OnBeginHover

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1607 · function

```
void UUVEditorMeshSelectionMechanic::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 1607–1609

```
1608 Пустое тело функции.
```

<a id="sym-183264"></a>

## UUVEditorMeshSelectionMechanic::OnUpdateHover

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1611 · function

```
bool UUVEditorMeshSelectionMechanic::OnUpdateHover(const FInputDeviceRay & DevicePos,bool bSourceIsLivePreview)
```

AST · строки 1611–1737

```
1613 Объявляет — using namespace UVEditorMeshSelectionMechanicLocals;
1615 Если (!IsEnabled())
1617   Возвращает false
1620 Объявляет — ESelectionMode Mode = SelectionMode;
1621 Если (SelectionMode != ESelectionMode::Vertex && SelectionMode != ESelectionMode::Edge)
1623   Записывает в Mode значение ESelectionMode::Triangle
1626 Вызывает HoverPointSet->Clear()
1627 Вызывает HoverLineSet->Clear()
1628 Вызывает HoverTriangleSet->Clear()
1629 Вызывает LivePreviewHoverPointSet->Clear()
1630 Вызывает LivePreviewHoverLineSet->Clear()
1631 Вызывает LivePreviewHoverTriangleSet->Clear()
1633 Объявляет — int32 Tid = IndexConstants::InvalidID;
1634 Объявляет — int32 AssetID = IndexConstants::InvalidID;
1635 Если (!GetHitTid(DevicePos, Tid, AssetID, !bSourceIsLivePreview))
1637   Возвращает false
1639 Объявляет — FDynamicMesh3* UnwrapMesh = Targets[AssetID]->UnwrapCanonical.Get();
1640 Объявляет — FDynamicMesh3* AppliedMesh = Targets[AssetID]->AppliedCanonical.Get();
1641 Объявляет — FTransform3d AppliedTargetTransform = Targets[AssetID]->AppliedPreview->PreviewMesh->GetTransform();
1642 Объявляет — FDynamicMesh3* Mesh = bSourceIsLivePreview ? AppliedMesh : UnwrapMesh;
1643 Объявляет — FDynamicMeshUVOverlay& UVOverlay = *AppliedMesh->Attributes()->GetUVLayer(Targets[AssetID]->UVLayerIndex);
1645 Объявляет — TArray<int32> Converted3DIDs, Unset3DIDs;
1646 Объявляет — TArray<int32> Converted2DIDs;
1647 Если (SelectionMode == ESelectionMode::Vertex || SelectionMode == ESelectionMode::Edge)
1649   Если (bSourceIsLivePreview)
1651     Вызывает ConvertToHitElementList(SelectionMode, *Mesh, *UnwrapMesh, UVOverlay, Tid, CameraState, DevicePos.WorldRay, Converted3DIDs)
1653     Записывает в Converted2DIDs значение Convert3DHitsTo2DHits(SelectionMode, *UnwrapMesh, *AppliedMesh, UVOverlay, Converted3DIDs, Unset3DIDs)
1655   Иначе
1657     Вызывает ConvertToHitElementList(SelectionMode, *Mesh, *UnwrapMesh, UVOverlay, Tid, CameraState, DevicePos.WorldRay, Converted2DIDs)
1659     Записывает в Converted3DIDs значение Convert2DHitsTo3DHits(SelectionMode, *UnwrapMesh, *AppliedMesh, UVOverlay, Converted2DIDs)
1664 Объявляет — auto SetupVertexHighlight = [](TArray<int32>& IDs, FDynamicMesh3& Mesh, UPointSetComponent& PointSet, FTransform3d Transform = FTransform3d::Identity) { for (int32 ID : IDs) { const FVector3d P = Transform.TransformPosition(Mesh.GetVertexRef(ID)); const FRenderablePoint PointToRender(P, FUVEditorUXSettings::SelectionHoverTriangleWireframeColor, FUVEditorUXSettings::SelectionPointThickness); PointSet.AddPoint(PointToRender); } };
1677 Объявляет — auto SetupEdgeHighlight = [](TArray<int32>& IDs, FDynamicMesh3& Mesh, ULineSetComponent& LineSet, FTransform3d Transform = FTransform3d::Identity) { for (int32 ID : IDs) { const FIndex2i EdgeVids = Mesh.GetEdgeV(ID); const FVector A = Transform.TransformPosition(Mesh.GetVertexRef(EdgeVids.A)); const FVector B = Transform.TransformPosition(Mesh.GetVertexRef(EdgeVids.B)); LineSet.AddLine(A, B, FUVEditorUXSettings::SelectionHoverTriangleWireframeColor, FUVEditorUXSettings::SelectionLineThickness, FUVEditorUXSettings::SelectionHoverWireframeDepthBias); } };
1692 Объявляет — auto SetupTriangleHighlight = [this, &UnwrapMesh, &Tid](FDynamicMesh3& Mesh, ULineSetComponent& LineSet, UTriangleSetComponent& TriangleSet, FTransform3d Transform = FTransform3d::Identity) { if (!UnwrapMesh->IsTriangle(Tid)) { return; } const FIndex3i Vids = Mesh.GetTriangle(Tid); const FVector A = Transform.TransformPosition(Mesh.GetVertex(Vids[0])); const FVector B = Transform.TransformPosition(Mesh.GetVertex(Vids[1])); const FVector C = Transform.TransformPosition(Mesh.GetVertex(Vids[2])); LineSet.AddLine(A, B, FUVEditorUXSettings::SelectionHoverTriangleWireframeColor, FUVEditorUXSettings::SelectionLineThickness, FUVEditorUXSettings::SelectionHoverWireframeDepthBias); LineSet.AddLine(B, C, FUVEditorUXSettings::SelectionHoverTriangleWireframeColor, FUVEditorUXSettings::SelectionLineThickness, FUVEditorUXSettings::SelectionHoverWireframeDepthBias); LineSet.AddLine(C, A, FUVEditorUXSettings::SelectionHoverTriangleWireframeColor, FUVEditorUXSettings::SelectionLineThickness, FUVEditorUXSettings::SelectionHoverWireframeDepthBias); TriangleSet.AddTriangle(A, B, C, FVector::ZAxisVector, FUVEditorUXSettings::SelectionHoverTriangleFillColor, HoverTriangleSetMaterial); };
1718 Если (SelectionMode == ESelectionMode::Vertex)
1720   Вызывает SetupVertexHighlight(Converted2DIDs, *UnwrapMesh, *HoverPointSet)
1721   Вызывает SetupVertexHighlight(Converted3DIDs, *AppliedMesh, *LivePreviewHoverPointSet, AppliedTargetTransform)
1722   Вызывает SetupVertexHighlight(Unset3DIDs, *AppliedMesh, *LivePreviewHoverPointSet, AppliedTargetTransform)
1724 Иначе
1724   Если (SelectionMode == ESelectionMode::Edge)
1726     Вызывает SetupEdgeHighlight(Converted2DIDs, *UnwrapMesh, *HoverLineSet)
1727     Вызывает SetupEdgeHighlight(Converted3DIDs, *AppliedMesh, *LivePreviewHoverLineSet, AppliedTargetTransform)
1728     Вызывает SetupEdgeHighlight(Unset3DIDs, *AppliedMesh, *LivePreviewHoverLineSet, AppliedTargetTransform)
1730   Иначе
1732     Вызывает SetupTriangleHighlight(*UnwrapMesh, *HoverLineSet, *HoverTriangleSet)
1733     Вызывает SetupTriangleHighlight(*AppliedMesh, *LivePreviewHoverLineSet, *LivePreviewHoverTriangleSet, AppliedTargetTransform)
1736 Возвращает true
```

<a id="sym-183265"></a>

## UUVEditorMeshSelectionMechanic::OnUpdateHover::__anon50bc764c2102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1665 · function

```
UUVEditorMeshSelectionMechanic::OnUpdateHover::__anon50bc764c2102(TArray<int32>& IDs, FDynamicMesh3& Mesh, UPointSetComponent& PointSet, FTransform3d Transform = FTransform3d::Identity)
```

Лямбда AST · строки 1665–1675

```
1664 Захват лямбды — []
1666 Перебор — for (int32 ID : IDs)
1668   Объявляет — const FVector3d P = Transform.TransformPosition(Mesh.GetVertexRef(ID));
1669   Объявляет — const FRenderablePoint PointToRender(P, FUVEditorUXSettings::SelectionHoverTriangleWireframeColor, FUVEditorUXSettings::SelectionPointThickness);
1673   Вызывает PointSet.AddPoint(PointToRender)
```

<a id="sym-183266"></a>

## UUVEditorMeshSelectionMechanic::OnUpdateHover::__anon50bc764c2202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1678 · function

```
UUVEditorMeshSelectionMechanic::OnUpdateHover::__anon50bc764c2202(TArray<int32>& IDs, FDynamicMesh3& Mesh, ULineSetComponent& LineSet, FTransform3d Transform = FTransform3d::Identity)
```

Лямбда AST · строки 1678–1690

```
1677 Захват лямбды — []
1679 Перебор — for (int32 ID : IDs)
1681   Объявляет — const FIndex2i EdgeVids = Mesh.GetEdgeV(ID);
1682   Объявляет — const FVector A = Transform.TransformPosition(Mesh.GetVertexRef(EdgeVids.A));
1683   Объявляет — const FVector B = Transform.TransformPosition(Mesh.GetVertexRef(EdgeVids.B));
1685   Вызывает LineSet.AddLine(A, B, FUVEditorUXSettings::SelectionHoverTriangleWireframeColor, FUVEditorUXSettings::SelectionLineThickness, FUVEditorUXSettings::SelectionHoverWireframeDepthBias)
```

<a id="sym-183267"></a>

## UUVEditorMeshSelectionMechanic::OnUpdateHover::__anon50bc764c2302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1693 · function

```
UUVEditorMeshSelectionMechanic::OnUpdateHover::__anon50bc764c2302(FDynamicMesh3& Mesh, ULineSetComponent& LineSet, UTriangleSetComponent& TriangleSet, FTransform3d Transform = FTransform3d::Identity)
```

Лямбда AST · строки 1693–1712

```
1692 Захват лямбды — [this, &UnwrapMesh, &Tid]
1694 Если (!UnwrapMesh->IsTriangle(Tid))
1696   Завершает вызов без значения
1699 Объявляет — const FIndex3i Vids = Mesh.GetTriangle(Tid);
1700 Объявляет — const FVector A = Transform.TransformPosition(Mesh.GetVertex(Vids[0]));
1701 Объявляет — const FVector B = Transform.TransformPosition(Mesh.GetVertex(Vids[1]));
1702 Объявляет — const FVector C = Transform.TransformPosition(Mesh.GetVertex(Vids[2]));
1704 Вызывает LineSet.AddLine(A, B, FUVEditorUXSettings::SelectionHoverTriangleWireframeColor, FUVEditorUXSettings::SelectionLineThickness, FUVEditorUXSettings::SelectionHoverWireframeDepthBias)
1706 Вызывает LineSet.AddLine(B, C, FUVEditorUXSettings::SelectionHoverTriangleWireframeColor, FUVEditorUXSettings::SelectionLineThickness, FUVEditorUXSettings::SelectionHoverWireframeDepthBias)
1708 Вызывает LineSet.AddLine(C, A, FUVEditorUXSettings::SelectionHoverTriangleWireframeColor, FUVEditorUXSettings::SelectionLineThickness, FUVEditorUXSettings::SelectionHoverWireframeDepthBias)
1710 Вызывает TriangleSet.AddTriangle(A, B, C, FVector::ZAxisVector, FUVEditorUXSettings::SelectionHoverTriangleFillColor, HoverTriangleSetMaterial)
```

<a id="sym-183268"></a>

## UUVEditorMeshSelectionMechanic::OnEndHover

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVEditorMeshSelectionMechanic.cpp, строка 1739 · function

```
void UUVEditorMeshSelectionMechanic::OnEndHover()
```

AST · строки 1739–1765

```
1741 Если (ensure(HoverPointSet.IsValid()))
1743   Вызывает HoverPointSet->Clear()
1745 Если (ensure(HoverLineSet.IsValid()))
1747   Вызывает HoverLineSet->Clear()
1749 Если (ensure(HoverTriangleSet.IsValid()))
1751   Вызывает HoverTriangleSet->Clear()
1753 Если (ensure(LivePreviewHoverPointSet.IsValid()))
1755   Вызывает LivePreviewHoverPointSet->Clear()
1757 Если (ensure(LivePreviewHoverLineSet.IsValid()))
1759   Вызывает LivePreviewHoverLineSet->Clear()
1761 Если (ensure(LivePreviewHoverTriangleSet.IsValid()))
1763   Вызывает LivePreviewHoverTriangleSet->Clear()
```

<a id="sym-183269"></a>

## FUVToolSelection::SaveStableEdgeIdentifiers

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 9 · function

```
void FUVToolSelection::SaveStableEdgeIdentifiers(const FDynamicMesh3 & Mesh)
```

AST · строки 9–15

```
11 Если (Type == EType::Edge)
13   Вызывает StableEdgeIDs.InitializeFromEdgeIDs(Mesh, SelectedIDs)
```

<a id="sym-183270"></a>

## FUVToolSelection::RestoreFromStableEdgeIdentifiers

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 17 · function

```
void FUVToolSelection::RestoreFromStableEdgeIdentifiers(const FDynamicMesh3 & Mesh)
```

AST · строки 17–23

```
19 Если (Type == EType::Edge)
21   Вызывает StableEdgeIDs.GetEdgeIDs(Mesh, SelectedIDs)
```

<a id="sym-183271"></a>

## FUVToolSelection::AreElementsPresentInMesh

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 25 · function

```
bool FUVToolSelection::AreElementsPresentInMesh(const FDynamicMesh3 & Mesh) const
```

AST · строки 25–58

```
27 Выбор ветви — switch (Type)
29   Ветка EType::Vertex
30     Перебор — for (int32 Vid : SelectedIDs)
32       Если (!Mesh.IsVertex(Vid))
34         Возвращает false
37     Выходит из ближайшего цикла или switch — break;
38   Ветка EType::Edge
39     Перебор — for (int32 Eid : SelectedIDs)
41       Если (!Mesh.IsEdge(Eid))
43         Возвращает false
46     Выходит из ближайшего цикла или switch — break;
47   Ветка EType::Triangle
48     Перебор — for (int32 Tid : SelectedIDs)
50       Если (!Mesh.IsTriangle(Tid))
52         Возвращает false
55     Выходит из ближайшего цикла или switch — break;
57 Возвращает true
```

<a id="sym-183272"></a>

## FUVToolSelection::SelectAll

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 60 · function

```
void FUVToolSelection::SelectAll(const FDynamicMesh3 & Mesh,EType TypeIn)
```

AST · строки 60–91

```
62 Записывает в Type значение TypeIn
63 Вызывает StableEdgeIDs.Reset()
64 Вызывает SelectedIDs.Reset()
65 Выбор ветви — switch (Type)
67   Ветка EType::Vertex
68     Вызывает SelectedIDs.Reserve(Mesh.VertexCount())
69     Перебор — for (int32 Vid : Mesh.VertexIndicesItr())
71       Вызывает SelectedIDs.Add(Vid)
73     Выходит из ближайшего цикла или switch — break;
74   Ветка EType::Edge
75     Вызывает SelectedIDs.Reserve(Mesh.EdgeCount())
76     Перебор — for (int32 Eid : Mesh.EdgeIndicesItr())
78       Вызывает SelectedIDs.Add(Eid)
80     Выходит из ближайшего цикла или switch — break;
81   Ветка EType::Triangle
82     Вызывает SelectedIDs.Reserve(Mesh.TriangleCount())
83     Перебор — for (int32 Tid : Mesh.TriangleIndicesItr())
85       Вызывает SelectedIDs.Add(Tid)
87     Выходит из ближайшего цикла или switch — break;
88   Ветка default
89     Вызывает ensure(false)
```

<a id="sym-183273"></a>

## FUVToolSelection::IsAllSelected

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 93 · function

```
bool FUVToolSelection::IsAllSelected(const FDynamicMesh3 & Mesh) const
```

AST · строки 93–120

```
95 Выбор ветви — switch (Type)
97   Ветка EType::Vertex
98     Если (SelectedIDs.Num() != Mesh.VertexCount())
100       Возвращает false
102     Выходит из ближайшего цикла или switch — break;
103   Ветка EType::Edge
104     Если (SelectedIDs.Num() != Mesh.EdgeCount())
106       Возвращает false
108     Выходит из ближайшего цикла или switch — break;
109   Ветка EType::Triangle
110     Если (SelectedIDs.Num() != Mesh.TriangleCount())
112       Возвращает false
114     Выходит из ближайшего цикла или switch — break;
115   Ветка default
116     Вызывает ensure(false)
119 Возвращает AreElementsPresentInMesh(Mesh)
```

<a id="sym-183274"></a>

## FUVToolSelection::ToBoundingBox

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 122 · function

```
FAxisAlignedBox3d FUVToolSelection::ToBoundingBox(const FDynamicMesh3 & Mesh,const FTransform3d Transform) const
```

AST · строки 122–160

```
124 Объявляет — FAxisAlignedBox3d BoundingBox;
126 Выбор ветви — switch (Type)
128   Ветка EType::Vertex
129     Перебор — for (int32 Vid : SelectedIDs)
131       Если (Mesh.IsVertex(Vid))
133         Вызывает BoundingBox.Contain(Transform.TransformPosition(Mesh.GetVertexRef(Vid)))
136     Выходит из ближайшего цикла или switch — break;
137   Ветка EType::Edge
138     Перебор — for (int32 Eid : SelectedIDs)
140       Если (Mesh.IsEdge(Eid))
142         Вызывает BoundingBox.Contain(Transform.TransformPosition(Mesh.GetVertexRef(Mesh.GetEdgeRef(Eid).Vert.A)))
143         Вызывает BoundingBox.Contain(Transform.TransformPosition(Mesh.GetVertexRef(Mesh.GetEdgeRef(Eid).Vert.B)))
146     Выходит из ближайшего цикла или switch — break;
147   Ветка EType::Triangle
148     Перебор — for (int32 Tid : SelectedIDs)
150       Если (Mesh.IsTriangle(Tid))
152         Вызывает BoundingBox.Contain(Transform.TransformPosition(Mesh.GetVertexRef(Mesh.GetTriangleRef(Tid).A)))
153         Вызывает BoundingBox.Contain(Transform.TransformPosition(Mesh.GetVertexRef(Mesh.GetTriangleRef(Tid).B)))
154         Вызывает BoundingBox.Contain(Transform.TransformPosition(Mesh.GetVertexRef(Mesh.GetTriangleRef(Tid).C)))
157     Выходит из ближайшего цикла или switch — break;
159 Возвращает BoundingBox
```

<a id="sym-183275"></a>

## FUVToolSelection::GetConvertedSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 162 · function

```
FUVToolSelection FUVToolSelection::GetConvertedSelection(const FDynamicMesh3 & Mesh,FUVToolSelection::EType ExpectedSelectionType) const
```

AST · строки 162–337

```
164 Если (Type == ExpectedSelectionType)
166   Возвращает *this
169 Объявляет — FUVToolSelection NewSelection;
170 Записывает в NewSelection.Target значение Target
171 Записывает в NewSelection.Type значение ExpectedSelectionType
173 Объявляет — const TSet<int32>& OriginalIDs = SelectedIDs;
174 Объявляет — TSet<int32>& NewIDs = NewSelection.SelectedIDs;
176 Объявляет — auto VerticesToEdges = [&Mesh, &OriginalIDs, &NewIDs]() { TRACE_CPUPROFILER_EVENT_SCOPE(ToolSelection_GetConvertedSelection_VerticesToEdges); for (int32 Vid : OriginalIDs) { for (int32 Eid : Mesh.VtxEdgesItr(Vid)) { if (!NewIDs.Contains(Eid)) { FIndex2i Verts = Mesh.GetEdgeV(Eid); if (OriginalIDs.Contains(Verts.A) && OriginalIDs.Contains(Verts.B)) { NewIDs.Add(Eid); } } } } };
197 Объявляет — auto VerticesToTriangles = [&Mesh, &OriginalIDs, &NewIDs]() { TRACE_CPUPROFILER_EVENT_SCOPE(ToolSelection_GetConvertedSelection_VerticesToTriangles); for (int32 Vid : OriginalIDs) { for (int32 Tid : Mesh.VtxTrianglesItr(Vid)) { if (!NewIDs.Contains(Tid)) { FIndex3i Verts = Mesh.GetTriangle(Tid); if (OriginalIDs.Contains(Verts.A) && OriginalIDs.Contains(Verts.B) && OriginalIDs.Contains(Verts.C)) { NewIDs.Add(Tid); } } } } };
219 Объявляет — auto EdgesToVertices = [&Mesh, &OriginalIDs, &NewIDs]() { TRACE_CPUPROFILER_EVENT_SCOPE(ToolSelection_GetConvertedSelection_EdgesToVertices); for (int32 Eid : OriginalIDs) { FIndex2i Verts = Mesh.GetEdgeV(Eid); NewIDs.Add(Verts.A); NewIDs.Add(Verts.B); } };
232 Объявляет — auto EdgesToTriangles = [&Mesh, &OriginalIDs, &NewIDs]() { TRACE_CPUPROFILER_EVENT_SCOPE(ToolSelection_GetConvertedSelection_EdgesToTriangles); TArray<int32> FoundTriangles; for (int32 Eid : OriginalIDs) { FIndex2i Tris = Mesh.GetEdgeT(Eid); FoundTriangles.Add(Tris.A); if (Tris.B != IndexConstants::InvalidID) { FoundTriangles.Add(Tris.B); } } if (FoundTriangles.Num() < 2) { return; } Algo::Sort(FoundTriangles); for (int I = 0; I < FoundTriangles.Num() - 1; I++) { if (FoundTriangles[I] == FoundTriangles[I + 1]) { NewIDs.Add(FoundTriangles[I]); I++; } } };
264 Объявляет — auto TrianglesToVertices = [&Mesh, &OriginalIDs, &NewIDs]() { TRACE_CPUPROFILER_EVENT_SCOPE(ToolSelection_GetConvertedSelection_TrianglesToVertices); for (int32 Tid : OriginalIDs) { FIndex3i Verts = Mesh.GetTriangle(Tid); NewIDs.Add(Verts.A); NewIDs.Add(Verts.B); NewIDs.Add(Verts.C); } };
277 Объявляет — auto TrianglesToEdges = [Mesh, &OriginalIDs, &NewIDs]() { TRACE_CPUPROFILER_EVENT_SCOPE(ToolSelection_GetConvertedSelection_TrianglesToEdges); for (int32 Tid : OriginalIDs) { FIndex3i Edges = Mesh.GetTriEdgesRef(Tid); NewIDs.Add(Edges.A); NewIDs.Add(Edges.B); NewIDs.Add(Edges.C); } };
290 Выбор ветви — switch (Type)
292   Ветка FUVToolSelection::EType::Vertex
293     Выбор ветви — switch (ExpectedSelectionType)
295       Ветка FUVToolSelection::EType::Vertex
296         Вызывает ensure(false)
297         Выходит из ближайшего цикла или switch — break;
298       Ветка FUVToolSelection::EType::Edge
299         Вызывает VerticesToEdges()
300         Выходит из ближайшего цикла или switch — break;
301       Ветка FUVToolSelection::EType::Triangle
302         Вызывает VerticesToTriangles()
303         Выходит из ближайшего цикла или switch — break;
305     Выходит из ближайшего цикла или switch — break;
306   Ветка FUVToolSelection::EType::Edge
307     Выбор ветви — switch (ExpectedSelectionType)
309       Ветка FUVToolSelection::EType::Vertex
310         Вызывает EdgesToVertices()
311         Выходит из ближайшего цикла или switch — break;
312       Ветка FUVToolSelection::EType::Edge
313         Вызывает ensure(false)
314         Выходит из ближайшего цикла или switch — break;
315       Ветка FUVToolSelection::EType::Triangle
316         Вызывает EdgesToTriangles()
317         Выходит из ближайшего цикла или switch — break;
319     Выходит из ближайшего цикла или switch — break;
320   Ветка FUVToolSelection::EType::Triangle
321     Выбор ветви — switch (ExpectedSelectionType)
323       Ветка FUVToolSelection::EType::Vertex
324         Вызывает TrianglesToVertices()
325         Выходит из ближайшего цикла или switch — break;
326       Ветка FUVToolSelection::EType::Edge
327         Вызывает TrianglesToEdges()
328         Выходит из ближайшего цикла или switch — break;
329       Ветка FUVToolSelection::EType::Triangle
330         Вызывает ensure(false)
331         Выходит из ближайшего цикла или switch — break;
333     Выходит из ближайшего цикла или switch — break;
336 Возвращает NewSelection
```

<a id="sym-183276"></a>

## FUVToolSelection::GetConvertedSelection::__anon4ffdab1e0102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 177 · function

```
FUVToolSelection::GetConvertedSelection::__anon4ffdab1e0102()
```

Лямбда AST · строки 177–195

```
176 Захват лямбды — [&Mesh, &OriginalIDs, &NewIDs]
178 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ToolSelection_GetConvertedSelection_VerticesToEdges)
180 Перебор — for (int32 Vid : OriginalIDs)
182   Перебор — for (int32 Eid : Mesh.VtxEdgesItr(Vid))
184     Если (!NewIDs.Contains(Eid))
186       Объявляет — FIndex2i Verts = Mesh.GetEdgeV(Eid);
187       Если (OriginalIDs.Contains(Verts.A) && OriginalIDs.Contains(Verts.B))
190         Вызывает NewIDs.Add(Eid)
```

<a id="sym-183277"></a>

## FUVToolSelection::GetConvertedSelection::__anon4ffdab1e0202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 198 · function

```
FUVToolSelection::GetConvertedSelection::__anon4ffdab1e0202()
```

Лямбда AST · строки 198–217

```
197 Захват лямбды — [&Mesh, &OriginalIDs, &NewIDs]
199 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ToolSelection_GetConvertedSelection_VerticesToTriangles)
201 Перебор — for (int32 Vid : OriginalIDs)
203   Перебор — for (int32 Tid : Mesh.VtxTrianglesItr(Vid))
205     Если (!NewIDs.Contains(Tid))
207       Объявляет — FIndex3i Verts = Mesh.GetTriangle(Tid);
208       Если (OriginalIDs.Contains(Verts.A) && OriginalIDs.Contains(Verts.B) && OriginalIDs.Contains(Verts.C))
212         Вызывает NewIDs.Add(Tid)
```

<a id="sym-183278"></a>

## FUVToolSelection::GetConvertedSelection::__anon4ffdab1e0302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 220 · function

```
FUVToolSelection::GetConvertedSelection::__anon4ffdab1e0302()
```

Лямбда AST · строки 220–229

```
219 Захват лямбды — [&Mesh, &OriginalIDs, &NewIDs]
221 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ToolSelection_GetConvertedSelection_EdgesToVertices)
223 Перебор — for (int32 Eid : OriginalIDs)
225   Объявляет — FIndex2i Verts = Mesh.GetEdgeV(Eid);
226   Вызывает NewIDs.Add(Verts.A)
227   Вызывает NewIDs.Add(Verts.B)
```

<a id="sym-183279"></a>

## FUVToolSelection::GetConvertedSelection::__anon4ffdab1e0402

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 233 · function

```
FUVToolSelection::GetConvertedSelection::__anon4ffdab1e0402()
```

Лямбда AST · строки 233–262

```
232 Захват лямбды — [&Mesh, &OriginalIDs, &NewIDs]
234 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ToolSelection_GetConvertedSelection_EdgesToTriangles)
236 Объявляет — TArray<int32> FoundTriangles;
237 Перебор — for (int32 Eid : OriginalIDs)
239   Объявляет — FIndex2i Tris = Mesh.GetEdgeT(Eid);
240   Вызывает FoundTriangles.Add(Tris.A)
241   Если (Tris.B != IndexConstants::InvalidID)
243     Вызывает FoundTriangles.Add(Tris.B)
247 Если (FoundTriangles.Num() < 2)
249   Завершает вызов без значения
252 Вызывает Algo::Sort(FoundTriangles)
254 Цикл — for (int I = 0; I < FoundTriangles.Num() - 1; I++)
256   Если (FoundTriangles[I] == FoundTriangles[I + 1])
258     Вызывает NewIDs.Add(FoundTriangles[I])
259     Операция — I++
```

<a id="sym-183280"></a>

## FUVToolSelection::GetConvertedSelection::__anon4ffdab1e0502

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 265 · function

```
FUVToolSelection::GetConvertedSelection::__anon4ffdab1e0502()
```

Лямбда AST · строки 265–275

```
264 Захват лямбды — [&Mesh, &OriginalIDs, &NewIDs]
266 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ToolSelection_GetConvertedSelection_TrianglesToVertices)
268 Перебор — for (int32 Tid : OriginalIDs)
270   Объявляет — FIndex3i Verts = Mesh.GetTriangle(Tid);
271   Вызывает NewIDs.Add(Verts.A)
272   Вызывает NewIDs.Add(Verts.B)
273   Вызывает NewIDs.Add(Verts.C)
```

<a id="sym-183281"></a>

## FUVToolSelection::GetConvertedSelection::__anon4ffdab1e0602

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 278 · function

```
FUVToolSelection::GetConvertedSelection::__anon4ffdab1e0602()
```

Лямбда AST · строки 278–288

```
277 Захват лямбды — [Mesh, &OriginalIDs, &NewIDs]
279 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ToolSelection_GetConvertedSelection_TrianglesToEdges)
281 Перебор — for (int32 Tid : OriginalIDs)
283   Объявляет — FIndex3i Edges = Mesh.GetTriEdgesRef(Tid);
284   Вызывает NewIDs.Add(Edges.A)
285   Вызывает NewIDs.Add(Edges.B)
286   Вызывает NewIDs.Add(Edges.C)
```

<a id="sym-183282"></a>

## FUVToolSelection::GetConvertedSelectionForUnwrappedMesh

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 339 · function

```
FUVToolSelection FUVToolSelection::GetConvertedSelectionForUnwrappedMesh() const
```

AST · строки 339–355

```
341 Если (!Target.IsValid() || !Target->IsValid())
343   Вызывает ensure(false)
344   Возвращает FUVToolSelection()
347 Объявляет — TArray<int32> UnsetAppliedIds;
347 Операция — ;
348 Объявляет — FUVToolSelection NewSelection;
349 Записывает в NewSelection.Target значение Target
350 Записывает в NewSelection.Type значение Type
351 Записывает в NewSelection.SelectedIDs значение TSet<int32>(ConvertAppliedElementIdsToUnwrappedElementIds(Type, *Target->AppliedCanonical, *Target->UnwrapCanonical, *Target->AppliedCanonical->Attributes()->GetUVLayer(Target->UVLayerIndex), SelectedIDs.Array(), UnsetAppliedIds))
354 Возвращает NewSelection
```

<a id="sym-183283"></a>

## FUVToolSelection::GetConvertedSelectionForAppliedMesh

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 357 · function

```
FUVToolSelection FUVToolSelection::GetConvertedSelectionForAppliedMesh() const
```

AST · строки 357–372

```
359 Если (!Target.IsValid() || !Target->IsValid())
361   Вызывает ensure(false)
362   Возвращает FUVToolSelection()
365 Объявляет — FUVToolSelection NewSelection;
366 Записывает в NewSelection.Target значение Target
367 Записывает в NewSelection.Type значение Type
368 Записывает в NewSelection.SelectedIDs значение TSet<int32>(ConvertUnwrappedElementIdsToAppliedElementIds(Type, *Target->UnwrapCanonical, *Target->AppliedCanonical, *Target->AppliedCanonical->Attributes()->GetUVLayer(Target->UVLayerIndex), SelectedIDs.Array()))
371 Возвращает NewSelection
```

<a id="sym-183284"></a>

## FUVToolSelection::ConvertUnwrappedElementIdsToAppliedElementIds

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 374 · function

```
TArray<int32> FUVToolSelection::ConvertUnwrappedElementIdsToAppliedElementIds(EType SelectionMode,const FDynamicMesh3 & UnwrapMesh,const FDynamicMesh3 & AppliedMesh,const FDynamicMeshUVOverlay & UVOverlay,const TArray<int32> & IDsIn)
```

AST · строки 374–419

```
377 Объявляет — TArray<int32> IDsOut;
379 Объявляет — auto FindAppliedEdge = [&UnwrapMesh, &AppliedMesh, &UVOverlay](int32 Eid) { int32 Vid1, Vid2; FDynamicMesh3::FEdge EdgeInfo = UnwrapMesh.GetEdge(Eid); Vid1 = UVOverlay.GetParentVertex(EdgeInfo.Vert[0]); Vid2 = UVOverlay.GetParentVertex(EdgeInfo.Vert[1]); if (Vid1 != IndexConstants::InvalidID && Vid2 != IndexConstants::InvalidID) { return AppliedMesh.FindEdge(Vid1, Vid2); } else { return IndexConstants::InvalidID; } };
395 Выбор ветви — switch (SelectionMode)
397   Ветка EType::Triangle
398     Возвращает IDsIn
399   Ветка EType::Edge
400     Перебор — for (int32 Eid : IDsIn)
402       Объявляет — int32 AppliedEid = FindAppliedEdge(Eid);
403       Если (AppliedEid != IndexConstants::InvalidID)
405         Вызывает IDsOut.Add(AppliedEid)
408     Возвращает IDsOut
409   Ветка EType::Vertex
410     Перебор — for (int32 Vid : IDsIn)
412       Вызывает IDsOut.Add(UVOverlay.GetParentVertex(Vid))
414     Возвращает IDsOut
415   Ветка default
416     Вызывает ensure(false)
417     Возвращает IDsOut
```

<a id="sym-183285"></a>

## FUVToolSelection::ConvertUnwrappedElementIdsToAppliedElementIds::__anon4ffdab1e0702

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 380 · function

```
FUVToolSelection::ConvertUnwrappedElementIdsToAppliedElementIds::__anon4ffdab1e0702(int32 Eid)
```

Лямбда AST · строки 380–393

```
379 Захват лямбды — [&UnwrapMesh, &AppliedMesh, &UVOverlay]
381 Объявляет — int32 Vid1, Vid2;
382 Объявляет — FDynamicMesh3::FEdge EdgeInfo = UnwrapMesh.GetEdge(Eid);
383 Записывает в Vid1 значение UVOverlay.GetParentVertex(EdgeInfo.Vert[0])
384 Записывает в Vid2 значение UVOverlay.GetParentVertex(EdgeInfo.Vert[1])
385 Если (Vid1 != IndexConstants::InvalidID && Vid2 != IndexConstants::InvalidID)
387   Возвращает AppliedMesh.FindEdge(Vid1, Vid2)
389 Иначе
391   Возвращает IndexConstants::InvalidID
```

<a id="sym-183286"></a>

## FUVToolSelection::ConvertAppliedElementIdsToUnwrappedElementIds

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 421 · function

```
TArray<int32> FUVToolSelection::ConvertAppliedElementIdsToUnwrappedElementIds(EType SelectionMode,const FDynamicMesh3 & AppliedMesh,const FDynamicMesh3 & UnwrapMesh,const FDynamicMeshUVOverlay & UVOverlay,const TArray<int32> & IDsIn,TArray<int32> & AppliedMeshOnlyIDsOut)
```

AST · строки 421–487

```
424 Объявляет — TSet<int32> IDsOut;
425 Вызывает AppliedMeshOnlyIDsOut.Empty()
427 Объявляет — auto FindUnwrapEdges = [&AppliedMesh, &UnwrapMesh](int32 Eid, TSet<int32>& OutUnwrapEdges) { bool bFoundEdges = false; FIndex2i Triangles = AppliedMesh.GetEdgeT(Eid); int32 Triangle0EdgeIndex = AppliedMesh.GetTriEdges(Triangles[0]).IndexOf(Eid); int32 Triangle1EdgeIndex = Triangles[1] == IndexConstants::InvalidID ? IndexConstants::InvalidID : AppliedMesh.GetTriEdges(Triangles[1]).IndexOf(Eid); if (UnwrapMesh.IsTriangle(Triangles[0])) { OutUnwrapEdges.Add(UnwrapMesh.GetTriEdge(Triangles[0], Triangle0EdgeIndex)); bFoundEdges = true; } if (UnwrapMesh.IsTriangle(Triangles[1])) { OutUnwrapEdges.Add(UnwrapMesh.GetTriEdge(Triangles[1], Triangle1EdgeIndex)); bFoundEdges = true; } return bFoundEdges; };
446 Выбор ветви — switch (SelectionMode)
448   Ветка EType::Triangle
449     Перебор — for (int32 Tid : IDsIn)
451       Если (UVOverlay.IsSetTriangle(Tid))
453         Вызывает IDsOut.Add(Tid)
455       Иначе
457         Вызывает AppliedMeshOnlyIDsOut.Add(Tid)
460     Выходит из ближайшего цикла или switch — break;
461   Ветка EType::Edge
462     Перебор — for (int32 Eid : IDsIn)
464       Если (!FindUnwrapEdges(Eid, IDsOut))
466         Вызывает AppliedMeshOnlyIDsOut.Add(Eid)
469     Выходит из ближайшего цикла или switch — break;
470   Ветка EType::Vertex
471     Перебор — for (int32 Vid : IDsIn)
473       Объявляет — TArray<int32> ElementsForVid;
474       Вызывает UVOverlay.GetVertexElements(Vid, ElementsForVid)
475       Вызывает IDsOut.Append(ElementsForVid)
476       Если (ElementsForVid.IsEmpty())
478         Вызывает AppliedMeshOnlyIDsOut.Add(Vid)
481     Выходит из ближайшего цикла или switch — break;
482   Ветка default
483     Вызывает ensure(false)
484     Выходит из ближайшего цикла или switch — break;
486 Возвращает IDsOut.Array()
```

<a id="sym-183287"></a>

## FUVToolSelection::ConvertAppliedElementIdsToUnwrappedElementIds::__anon4ffdab1e0802

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelection.cpp, строка 428 · function

```
FUVToolSelection::ConvertAppliedElementIdsToUnwrappedElementIds::__anon4ffdab1e0802(int32 Eid, TSet<int32>& OutUnwrapEdges)
```

Лямбда AST · строки 428–444

```
427 Захват лямбды — [&AppliedMesh, &UnwrapMesh]
429 Объявляет — bool bFoundEdges = false;
430 Объявляет — FIndex2i Triangles = AppliedMesh.GetEdgeT(Eid);
431 Объявляет — int32 Triangle0EdgeIndex = AppliedMesh.GetTriEdges(Triangles[0]).IndexOf(Eid);
432 Объявляет — int32 Triangle1EdgeIndex = Triangles[1] == IndexConstants::InvalidID ? IndexConstants::InvalidID : AppliedMesh.GetTriEdges(Triangles[1]).IndexOf(Eid);
433 Если (UnwrapMesh.IsTriangle(Triangles[0]))
435   Вызывает OutUnwrapEdges.Add(UnwrapMesh.GetTriEdge(Triangles[0], Triangle0EdgeIndex))
436   Записывает в bFoundEdges значение true
438 Если (UnwrapMesh.IsTriangle(Triangles[1]))
440   Вызывает OutUnwrapEdges.Add(UnwrapMesh.GetTriEdge(Triangles[1], Triangle1EdgeIndex))
441   Записывает в bFoundEdges значение true
443 Возвращает bFoundEdges
```

<a id="sym-183288"></a>

## UVToolSelectionAPILocals::DoSelectionSetsDiffer

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 21 · function

```
auto UVToolSelectionAPILocals::DoSelectionSetsDiffer(const TArray<FUVToolSelection> & OldSelections,const TArray<FUVToolSelection> & NewSelections)
```

AST · строки 21–40

```
23 Если (NewSelections.Num() != OldSelections.Num())
25   Возвращает true
28 Перебор — for (const FUVToolSelection& Selection : NewSelections)
31   Объявляет — const FUVToolSelection* FoundSelection = OldSelections.FindByPredicate( [&Selection](const FUVToolSelection& OldSelection) { return OldSelection.Target == Selection.Target; } );
34   Если (!FoundSelection || *FoundSelection != Selection)
36     Возвращает true
39 Возвращает false
```

<a id="sym-183289"></a>

## UVToolSelectionAPILocals::DoSelectionSetsDiffer::__anon900e84180102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 32 · function

```
UVToolSelectionAPILocals::DoSelectionSetsDiffer::__anon900e84180102(const FUVToolSelection& OldSelection)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — [&Selection]
32 Возвращает OldSelection.Target == Selection.Target
```

<a id="sym-183290"></a>

## UUVToolSelectionAPI::Initialize

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 43 · function

```
void UUVToolSelectionAPI::Initialize(UInteractiveToolManager * ToolManagerIn,UWorld * UnwrapWorld,UInputRouter * UnwrapInputRouterIn,UUVToolLivePreviewAPI * LivePreviewAPI,UUVToolEmitChangeAPI * EmitChangeAPIIn)
```

AST · строки 43–66

```
49 Записывает в UnwrapInputRouter значение UnwrapInputRouterIn
50 Записывает в EmitChangeAPI значение EmitChangeAPIIn
52 Записывает в MechanicAdapter значение NewObject<UUVEditorMechanicAdapterTool>()
53 Записывает в MechanicAdapter->ToolManager значение ToolManagerIn
55 Записывает в HighlightMechanic значение NewObject<UUVToolSelectionHighlightMechanic>()
56 Вызывает HighlightMechanic->Setup(MechanicAdapter)
57 Вызывает HighlightMechanic->Initialize(UnwrapWorld, LivePreviewAPI->GetLivePreviewWorld())
59 Записывает в SelectionMechanic значение NewObject<UUVEditorMeshSelectionMechanic>()
60 Вызывает SelectionMechanic->Setup(MechanicAdapter)
61 Вызывает SelectionMechanic->Initialize(UnwrapWorld, LivePreviewAPI->GetLivePreviewWorld(), this)
63 Вызывает UnwrapInputRouter->RegisterSource(MechanicAdapter)
65 Записывает в bIsActive значение true
```

<a id="sym-183291"></a>

## UUVToolSelectionAPI::SetTargets

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 68 · function

```
void UUVToolSelectionAPI::SetTargets(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn)
```

AST · строки 68–90

```
70 Записывает в Targets значение TargetsIn
71 Вызывает SelectionMechanic->SetTargets(Targets)
73 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
75   Вызывает Target->OnCanonicalModified.AddWeakLambda(this, [this](UUVEditorToolMeshInput* Target, const UUVEditorToolMeshInput::FCanonicalModifiedInfo ModifiedInfo) { FUVToolSelection* TargetSelection = CurrentSelections.FindByPredicate( [Target](const FUVToolSelection& CandidateSelection) { return CandidateSelection.Target == Target; }); if (TargetSelection) { bCachedUnwrapSelectionBoundingBoxCenterValid = false; if (TargetSelection->Type == FUVToolSelection::EType::Edge) { TargetSelection->RestoreFromStableEdgeIdentifiers(*Target->UnwrapCanonical); } } })
```

<a id="sym-183292"></a>

## UUVToolSelectionAPI::SetTargets::__anon900e84180202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 77 · function

```
UUVToolSelectionAPI::SetTargets::__anon900e84180202(UUVEditorToolMeshInput* Target, const UUVEditorToolMeshInput::FCanonicalModifiedInfo ModifiedInfo)
```

Лямбда AST · строки 77–88

```
75 Захват лямбды — [this]
78 Объявляет — FUVToolSelection* TargetSelection = CurrentSelections.FindByPredicate( [Target](const FUVToolSelection& CandidateSelection) { return CandidateSelection.Target == Target; });
80 Если (TargetSelection)
82   Записывает в bCachedUnwrapSelectionBoundingBoxCenterValid значение false
83   Если (TargetSelection->Type == FUVToolSelection::EType::Edge)
85     Вызывает TargetSelection->RestoreFromStableEdgeIdentifiers(*Target->UnwrapCanonical)
```

<a id="sym-183293"></a>

## UUVToolSelectionAPI::SetTargets::__anon900e84180202::__anon900e84180302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 79 · function

```
UUVToolSelectionAPI::SetTargets::__anon900e84180202::__anon900e84180302(const FUVToolSelection& CandidateSelection)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [Target]
79 Возвращает CandidateSelection.Target == Target
```

<a id="sym-183294"></a>

## UUVToolSelectionAPI::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 92 · function

```
void UUVToolSelectionAPI::Shutdown()
```

AST · строки 92–117

```
94 Если (UnwrapInputRouter.IsValid())
98   Вызывает UnwrapInputRouter->DeregisterSource(MechanicAdapter)
99   Записывает в UnwrapInputRouter значение nullptr
102 Вызывает HighlightMechanic->Shutdown()
103 Вызывает SelectionMechanic->Shutdown()
105 Вызывает MechanicAdapter->Shutdown(EToolShutdownType::Completed)
106 Записывает в HighlightMechanic значение nullptr
107 Записывает в SelectionMechanic значение nullptr
108 Записывает в MechanicAdapter значение nullptr
110 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
112   Вызывает Target->OnCanonicalModified.RemoveAll(this)
114 Вызывает Targets.Empty()
116 Записывает в bIsActive значение false
```

<a id="sym-183295"></a>

## UUVToolSelectionAPI::ClearSelections

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 119 · function

```
void UUVToolSelectionAPI::ClearSelections(bool bBroadcast,bool bEmitChange)
```

AST · строки 119–122

```
121 Вызывает SetSelections(TArray<FUVToolSelection>(), bBroadcast, bEmitChange)
```

<a id="sym-183296"></a>

## UUVToolSelectionAPI::OnToolEnded

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 124 · function

```
void UUVToolSelectionAPI::OnToolEnded(UInteractiveTool * DeadTool)
```

AST · строки 124–147

```
126 Если (SelectionMechanic)
128   Вызывает SetSelectionMechanicOptions(FSelectionMechanicOptions())
129   Вызывает SelectionMechanic->SetIsEnabled(false)
131 Если (HighlightMechanic)
133   Вызывает SetHighlightVisible(false, false)
134   Вызывает SetHighlightOptions(FHighlightOptions())
137 Вызывает OnSelectionChanged.RemoveAll(DeadTool)
138 Вызывает OnPreSelectionChange.RemoveAll(DeadTool)
139 Вызывает OnDragSelectionChanged.RemoveAll(DeadTool)
141 Если (UnwrapInputRouter.IsValid())
144   Вызывает UnwrapInputRouter->ForceTerminateSource(MechanicAdapter)
```

<a id="sym-183297"></a>

## UUVToolSelectionAPI::SetLivePreviewSelectionUXSettings

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 149 · function

```
void UUVToolSelectionAPI::SetLivePreviewSelectionUXSettings(const FLivePreviewSelectionUXSettings & Settings) const
```

AST · строки 149–165

```
151 Если (Settings.SelectionColor)
153   Вызывает HighlightMechanic->SetColor(Settings.SelectionColor.GetValue())
156 Если (Settings.LineThickness)
158   Вызывает HighlightMechanic->SetLineThickness(Settings.LineThickness.GetValue())
161 Если (Settings.PointSize)
163   Вызывает HighlightMechanic->SetPointSize(Settings.PointSize.GetValue())
```

<a id="sym-183298"></a>

## UUVToolSelectionAPI::SetSelections

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 167 · function

```
void UUVToolSelectionAPI::SetSelections(const TArray<FUVToolSelection> & SelectionsIn,bool bBroadcast,bool bEmitChange)
```

AST · строки 167–268

```
169 Объявляет — using namespace UVToolSelectionAPILocals;
171 Объявляет — bool bUsingExistingTransaction = bEmitChange;
172 Если (bEmitChange && ensureMsgf(!PendingSelectionChange && !PendingUnsetSelectionChange, TEXT("SetSelections called with bEmitChange while an existing SelectionAPI change transaction is already open. This should be safe but bEmitChange does not need to be explicitly set.")))
175   Вызывает BeginChange()
176   Записывает в bUsingExistingTransaction значение false
179 Записывает в bCachedUnwrapSelectionBoundingBoxCenterValid значение false
182 Если (CurrentUnsetSelections.Num() > 0 && SelectionsIn.Num() > 0 && SelectionsIn[0].Type != CurrentUnsetSelections[0].Type)
184   Вызывает CurrentUnsetSelections.Empty()
187 Объявляет — TArray<FUVToolSelection> NewSelections;
188 Перебор — for (const FUVToolSelection& NewSelection : SelectionsIn)
190   Если (ensure(NewSelection.Target.IsValid() && NewSelection.Target->AreMeshesValid()) // All of the selections should match type && ensure(NewSelections.Num() == 0 || NewSelection.Type == NewSelections[0].Type) // Selection must not be empty, unless it's an edge selection stored as stable identifiers
			&& ensure(!NewSelection.IsEmpty() 
				|| (NewSelection.Type == FUVToolSelection::EType::Edge && NewSelection.HasStableEdgeIdentifiers()))
			// Shouldn't have selection objects pointing to same target && ensure(!NewSelections.FindByPredicate( [&NewSelection](const FUVToolSelection& ExistingSelectionElement) { return NewSelection.Target == ExistingSelectionElement.Target; })))
202     Вызывает NewSelections.Add(NewSelection)
204     Если (NewSelection.Target.IsValid() && ensure(NewSelection.Target->UnwrapCanonical))
206       Вызывает checkSlow(NewSelection.AreElementsPresentInMesh(*NewSelection.Target->UnwrapCanonical))
208       Если (NewSelection.Type == FUVToolSelection::EType::Edge)
210         Вызывает NewSelections.Last().SaveStableEdgeIdentifiers(*NewSelection.Target->UnwrapCanonical)
224 Объявляет — bool bWillCallEndChange = bEmitChange && !bUsingExistingTransaction;
226 Объявляет — bool bSelectionsDiffer = false;
227 Если (!bWillCallEndChange)
229   Записывает в bSelectionsDiffer значение DoSelectionSetsDiffer(CurrentSelections, NewSelections)
231   Если (bBroadcast && bSelectionsDiffer)
233     Вызывает OnPreSelectionChange.Broadcast(bEmitChange, (uint32)(ESelectionChangeTypeFlag::SelectionChanged))
237 Записывает в CurrentSelections значение MoveTemp(NewSelections)
239 Если (bWillCallEndChange)
241   Записывает в bSelectionsDiffer значение EndChangeAndEmitIfModified(bBroadcast)
243 Иначе
245   Если (bBroadcast && bSelectionsDiffer)
247     Вызывает OnSelectionChanged.Broadcast(bEmitChange, (uint32)(ESelectionChangeTypeFlag::SelectionChanged))
251 Если (bSelectionsDiffer)
254   Если (HighlightOptions.bAutoUpdateUnwrap)
256     Объявляет — FTransform Transform = FTransform::Identity;
257     Если (HighlightOptions.bUseCentroidForUnwrapAutoUpdate)
259       Записывает в Transform значение FTransform(GetUnwrapSelectionBoundingBoxCenter())
261     Вызывает RebuildUnwrapHighlight(Transform)
263   Если (HighlightOptions.bAutoUpdateApplied)
265     Вызывает RebuildAppliedPreviewHighlight()
```

<a id="sym-183299"></a>

## UUVToolSelectionAPI::SetSelections::__anon900e84180402

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 198 · function

```
UUVToolSelectionAPI::SetSelections::__anon900e84180402(const FUVToolSelection& ExistingSelectionElement)
```

Лямбда AST · строки 198–200

```
198 Захват лямбды — [&NewSelection]
199 Возвращает NewSelection.Target == ExistingSelectionElement.Target
```

<a id="sym-183300"></a>

## UUVToolSelectionAPI::SetSelectionMechanicOptions

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 270 · function

```
void UUVToolSelectionAPI::SetSelectionMechanicOptions(const FSelectionMechanicOptions & Options)
```

Передаёт управление SelectionMechanic->SetShowHoveredElements с аргументами Options.bShowHoveredElements. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает SelectionMechanic->SetShowHoveredElements(Options.bShowHoveredElements)
```

<a id="sym-183301"></a>

## UUVToolSelectionAPI::SetSelectionMechanicEnabled

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 275 · function

```
void UUVToolSelectionAPI::SetSelectionMechanicEnabled(bool bIsEnabled)
```

Передаёт управление SelectionMechanic->SetIsEnabled с аргументами bIsEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает SelectionMechanic->SetIsEnabled(bIsEnabled)
```

<a id="sym-183302"></a>

## UUVToolSelectionAPI::SetSelectionMechanicMode

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 280 · function

```
void UUVToolSelectionAPI::SetSelectionMechanicMode(EUVEditorSelectionMode Mode,const FSelectionMechanicModeChangeOptions & Options)
```

Передаёт управление SelectionMechanic->SetSelectionMode с аргументами Mode, Options. Сам вызов записан как отдельная инструкция.

AST · строки 280–284

```
283 Вызывает SelectionMechanic->SetSelectionMode(Mode, Options)
```

<a id="sym-183303"></a>

## UUVToolSelectionAPI::GetUnwrapSelectionBoundingBoxCenter

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 286 · function

```
FVector3d UUVToolSelectionAPI::GetUnwrapSelectionBoundingBoxCenter(bool bForceRecalculate)
```

AST · строки 286–306

```
288 Если (bCachedUnwrapSelectionBoundingBoxCenterValid && !bForceRecalculate)
290   Возвращает CachedUnwrapSelectionBoundingBoxCenter
293 Объявляет — FVector3d& Center = CachedUnwrapSelectionBoundingBoxCenter;
295 Объявляет — FAxisAlignedBox3d AllSelectionsBoundingBox;
296 Объявляет — double Divisor = 0;
297 Перебор — for (const FUVToolSelection& Selection : GetSelections())
299   Объявляет — FDynamicMesh3* Mesh = Selection.Target->UnwrapCanonical.Get();
300   Вызывает AllSelectionsBoundingBox.Contain(Selection.ToBoundingBox(*Mesh))
302 Записывает в Center значение AllSelectionsBoundingBox.Center()
304 Записывает в bCachedUnwrapSelectionBoundingBoxCenterValid значение true
305 Возвращает Center
```

<a id="sym-183304"></a>

## UUVToolSelectionAPI::HaveUnsetElementAppliedMeshSelections

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 309 · function

```
bool UUVToolSelectionAPI::HaveUnsetElementAppliedMeshSelections() const
```

AST · строки 309–312

```
311 Возвращает CurrentUnsetSelections.Num() > 0
```

<a id="sym-183305"></a>

## UUVToolSelectionAPI::SetUnsetElementAppliedMeshSelections

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 314 · function

```
void UUVToolSelectionAPI::SetUnsetElementAppliedMeshSelections(const TArray<FUVToolSelection> & UnsetSelectionsIn,bool bBroadcast,bool bEmitChange)
```

AST · строки 314–398

```
316 Объявляет — using namespace UVToolSelectionAPILocals;
318 Объявляет — bool bUsingExistingTransaction = bEmitChange;
319 Если (bEmitChange && ensureMsgf(!PendingSelectionChange && !PendingUnsetSelectionChange, TEXT("SetUnsetSelections called with bEmitChange while an existing SelectionAPI change transaction is already open. This should be safe but bEmitChange does not need to be explicitly set.")))
322   Вызывает BeginChange()
323   Записывает в bUsingExistingTransaction значение false
327 Если (CurrentSelections.Num() > 0 && UnsetSelectionsIn.Num() > 0 && UnsetSelectionsIn[0].Type != CurrentSelections[0].Type)
329   Вызывает CurrentSelections.Empty()
332 Объявляет — TArray<FUVToolSelection> NewUnsetSelections;
333 Перебор — for (const FUVToolSelection& NewUnsetSelection : UnsetSelectionsIn)
335   Если (ensure(NewUnsetSelection.Target.IsValid() && NewUnsetSelection.Target->AreMeshesValid()) // All of the unset selections should match type && ensure(NewUnsetSelections.Num() == 0 || NewUnsetSelection.Type == NewUnsetSelections[0].Type) // Unset selection must not be empty && ensure(!NewUnsetSelection.IsEmpty()) // Shouldn't have unset selection objects pointing to same target && ensure(!NewUnsetSelections.FindByPredicate( [&NewUnsetSelection](const FUVToolSelection& ExistingSelectionElement) { return NewUnsetSelection.Target == ExistingSelectionElement.Target; })))
346     Вызывает NewUnsetSelections.Add(NewUnsetSelection)
348     Если (NewUnsetSelection.Target.IsValid() && ensure(NewUnsetSelection.Target->UnwrapCanonical))
351       Вызывает checkSlow(!NewUnsetSelection.AreElementsPresentInMesh(*NewUnsetSelection.Target->UnwrapCanonical))
364 Объявляет — bool bWillCallEndChange = bEmitChange && !bUsingExistingTransaction;
366 Объявляет — bool bSelectionsDiffer = false;
367 Если (!bWillCallEndChange)
369   Записывает в bSelectionsDiffer значение DoSelectionSetsDiffer(CurrentUnsetSelections, NewUnsetSelections)
371   Если (bBroadcast && bSelectionsDiffer)
373     Вызывает OnPreSelectionChange.Broadcast(bEmitChange, (uint32)(ESelectionChangeTypeFlag::UnsetSelectionChanged))
377 Записывает в CurrentUnsetSelections значение MoveTemp(NewUnsetSelections)
379 Если (bWillCallEndChange)
381   Записывает в bSelectionsDiffer значение EndChangeAndEmitIfModified(bBroadcast)
383 Иначе
385   Если (bBroadcast && bSelectionsDiffer)
387     Вызывает OnSelectionChanged.Broadcast(bEmitChange, (uint32)(ESelectionChangeTypeFlag::UnsetSelectionChanged))
391 Если (bSelectionsDiffer)
393   Если (HighlightOptions.bAutoUpdateApplied)
395     Вызывает RebuildAppliedPreviewHighlight()
```

<a id="sym-183306"></a>

## UUVToolSelectionAPI::SetUnsetElementAppliedMeshSelections::__anon900e84180502

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 342 · function

```
UUVToolSelectionAPI::SetUnsetElementAppliedMeshSelections::__anon900e84180502(const FUVToolSelection& ExistingSelectionElement)
```

Лямбда AST · строки 342–344

```
342 Захват лямбды — [&NewUnsetSelection]
343 Возвращает NewUnsetSelection.Target == ExistingSelectionElement.Target
```

<a id="sym-183307"></a>

## UUVToolSelectionAPI::ClearUnsetElementAppliedMeshSelections

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 400 · function

```
void UUVToolSelectionAPI::ClearUnsetElementAppliedMeshSelections(bool bBroadcast,bool bEmitChange)
```

AST · строки 400–403

```
402 Вызывает SetUnsetElementAppliedMeshSelections(TArray<FUVToolSelection>(), bBroadcast, bEmitChange)
```

<a id="sym-183308"></a>

## UUVToolSelectionAPI::SetHighlightVisible

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 405 · function

```
void UUVToolSelectionAPI::SetHighlightVisible(bool bUnwrapHighlightVisible,bool bAppliedHighlightVisible,bool bRebuild)
```

AST · строки 405–425

```
407 Вызывает HighlightMechanic->SetIsVisible(bUnwrapHighlightVisible, bAppliedHighlightVisible)
408 Если (bRebuild)
410   Вызывает ClearHighlight(!bUnwrapHighlightVisible, !bAppliedHighlightVisible)
411   Если (bUnwrapHighlightVisible)
413     Объявляет — FTransform UnwrapTransform = FTransform::Identity;
414     Если (HighlightOptions.bUseCentroidForUnwrapAutoUpdate)
416       Записывает в UnwrapTransform значение FTransform(GetUnwrapSelectionBoundingBoxCenter())
418     Вызывает RebuildUnwrapHighlight(UnwrapTransform)
420   Если (bAppliedHighlightVisible)
422     Вызывает RebuildAppliedPreviewHighlight()
```

<a id="sym-183309"></a>

## UUVToolSelectionAPI::SetHighlightOptions

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 427 · function

```
void UUVToolSelectionAPI::SetHighlightOptions(const FHighlightOptions & Options)
```

AST · строки 427–432

```
429 Записывает в HighlightOptions значение Options
431 Вызывает HighlightMechanic->SetEnablePairedEdgeHighlights(Options.bShowPairedEdgeHighlights)
```

<a id="sym-183310"></a>

## UUVToolSelectionAPI::ClearHighlight

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 434 · function

```
void UUVToolSelectionAPI::ClearHighlight(bool bClearForUnwrap,bool bClearForAppliedPreview)
```

AST · строки 434–444

```
436 Если (bClearForUnwrap)
438   Вызывает HighlightMechanic->RebuildUnwrapHighlight(TArray<FUVToolSelection>(), FTransform::Identity)
440 Если (bClearForAppliedPreview)
442   Вызывает HighlightMechanic->RebuildAppliedHighlightFromUnwrapSelection(TArray<FUVToolSelection>())
```

<a id="sym-183311"></a>

## UUVToolSelectionAPI::RebuildUnwrapHighlight

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 446 · function

```
void UUVToolSelectionAPI::RebuildUnwrapHighlight(const FTransform & StartTransform)
```

AST · строки 446–469

```
450 Если (HighlightOptions.bBaseHighlightOnPreviews && GetSelectionsType() == FUVToolSelection::EType::Edge)
455   Объявляет — TArray<FUVToolSelection> ConvertedSelections = CurrentSelections;
456   Перебор — for (FUVToolSelection& ConvertedSelection : ConvertedSelections)
458     Вызывает ConvertedSelection.SaveStableEdgeIdentifiers(*ConvertedSelection.Target->UnwrapCanonical)
459     Вызывает ConvertedSelection.RestoreFromStableEdgeIdentifiers(*ConvertedSelection.Target->UnwrapPreview->PreviewMesh->GetMesh())
461   Вызывает HighlightMechanic->RebuildUnwrapHighlight(ConvertedSelections, StartTransform, HighlightOptions.bBaseHighlightOnPreviews)
464 Иначе
466   Вызывает HighlightMechanic->RebuildUnwrapHighlight(CurrentSelections, StartTransform, HighlightOptions.bBaseHighlightOnPreviews)
```

<a id="sym-183312"></a>

## UUVToolSelectionAPI::SetUnwrapHighlightTransform

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 471 · function

```
void UUVToolSelectionAPI::SetUnwrapHighlightTransform(const FTransform & NewTransform)
```

Передаёт управление HighlightMechanic->SetUnwrapHighlightTransform с аргументами NewTransform, HighlightOptions.bShowPairedEdgeHighlights, HighlightOptions.bBaseHighlightOnPreviews. Сам вызов записан как отдельная инструкция.

AST · строки 471–475

```
473 Вызывает HighlightMechanic->SetUnwrapHighlightTransform(NewTransform, HighlightOptions.bShowPairedEdgeHighlights, HighlightOptions.bBaseHighlightOnPreviews)
```

<a id="sym-183313"></a>

## UUVToolSelectionAPI::GetUnwrapHighlightTransform

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 477 · function

```
FTransform UUVToolSelectionAPI::GetUnwrapHighlightTransform()
```

Возвращает результат HighlightMechanic->GetUnwrapHighlightTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает HighlightMechanic->GetUnwrapHighlightTransform()
```

<a id="sym-183314"></a>

## UUVToolSelectionAPI::RebuildAppliedPreviewHighlight

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 482 · function

```
void UUVToolSelectionAPI::RebuildAppliedPreviewHighlight()
```

AST · строки 482–505

```
486 Если (HighlightOptions.bBaseHighlightOnPreviews && GetSelectionsType() == FUVToolSelection::EType::Edge)
489   Объявляет — TArray<FUVToolSelection> ConvertedSelections = CurrentSelections;
490   Перебор — for (FUVToolSelection& ConvertedSelection : ConvertedSelections)
492     Вызывает ConvertedSelection.SaveStableEdgeIdentifiers(*ConvertedSelection.Target->UnwrapCanonical)
493     Вызывает ConvertedSelection.RestoreFromStableEdgeIdentifiers(*ConvertedSelection.Target->UnwrapPreview->PreviewMesh->GetMesh())
495   Вызывает HighlightMechanic->RebuildAppliedHighlightFromUnwrapSelection(ConvertedSelections, HighlightOptions.bBaseHighlightOnPreviews)
498 Иначе
500   Вызывает HighlightMechanic->RebuildAppliedHighlightFromUnwrapSelection(CurrentSelections, HighlightOptions.bBaseHighlightOnPreviews)
503 Вызывает HighlightMechanic->AppendAppliedHighlight(CurrentUnsetSelections, HighlightOptions.bBaseHighlightOnPreviews)
```

<a id="sym-183315"></a>

## UUVToolSelectionAPI::Render

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 507 · function

```
void UUVToolSelectionAPI::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 507–513

```
509 Если (SelectionMechanic)
511   Вызывает SelectionMechanic->Render(RenderAPI)
```

<a id="sym-183316"></a>

## UUVToolSelectionAPI::DrawHUD

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 514 · function

```
void UUVToolSelectionAPI::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 514–520

```
516 Если (SelectionMechanic)
518   Вызывает SelectionMechanic->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-183317"></a>

## UUVToolSelectionAPI::LivePreviewRender

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 521 · function

```
void UUVToolSelectionAPI::LivePreviewRender(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 521–527

```
523 Если (SelectionMechanic)
525   Вызывает SelectionMechanic->LivePreviewRender(RenderAPI)
```

<a id="sym-183318"></a>

## UUVToolSelectionAPI::LivePreviewDrawHUD

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 528 · function

```
void UUVToolSelectionAPI::LivePreviewDrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 528–534

```
530 Если (SelectionMechanic)
532   Вызывает SelectionMechanic->LivePreviewDrawHUD(Canvas, RenderAPI)
```

<a id="sym-183319"></a>

## UUVToolSelectionAPI::BeginChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 536 · function

```
void UUVToolSelectionAPI::BeginChange()
```

AST · строки 536–545

```
538 Записывает в PendingSelectionChange значение MakeUnique<FSelectionChange>()
539 Записывает в PendingUnsetSelectionChange значение MakeUnique<FUnsetSelectionChange>()
540 Объявляет — FSelectionChange* CastSelectionChange = static_cast<FSelectionChange*>(PendingSelectionChange.Get());
541 Вызывает CastSelectionChange->SetBefore(GetSelections())
542 Объявляет — FUnsetSelectionChange* CastUnsetSelectionChange = static_cast<FUnsetSelectionChange*>(PendingUnsetSelectionChange.Get());
543 Вызывает CastUnsetSelectionChange->SetBefore(GetUnsetElementAppliedMeshSelections())
```

<a id="sym-183320"></a>

## UUVToolSelectionAPI::EndChangeAndEmitIfModified

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 547 · function

```
bool UUVToolSelectionAPI::EndChangeAndEmitIfModified(bool bBroadcast)
```

AST · строки 547–606

```
549 Объявляет — using namespace UVToolSelectionAPILocals;
551 Если (!PendingSelectionChange && !PendingUnsetSelectionChange)
553   Возвращает false
556 Объявляет — FSelectionChange* CastSelectionChange = static_cast<FSelectionChange*>(PendingSelectionChange.Get());
557 Объявляет — FUnsetSelectionChange* CastUnsetSelectionChange = static_cast<FUnsetSelectionChange*>(PendingUnsetSelectionChange.Get());
559 Объявляет — bool bSelectionDiffer = true;
560 Объявляет — bool bUnsetSelectionDiffer = true;
562 Если (!DoSelectionSetsDiffer(CastSelectionChange->GetBefore(), GetSelections()))
564   Вызывает PendingSelectionChange.Reset()
565   Записывает в bSelectionDiffer значение false
567 Если (!DoSelectionSetsDiffer(CastUnsetSelectionChange->GetBefore(), GetUnsetElementAppliedMeshSelections()))
569   Вызывает PendingUnsetSelectionChange.Reset()
570   Записывает в bUnsetSelectionDiffer значение false
572 Если (!bSelectionDiffer && !bUnsetSelectionDiffer)
574   Возвращает false
577 Вызывает EmitChangeAPI->BeginUndoTransaction(SelectionChangeTransactionName)
578 Если (bBroadcast && (bSelectionDiffer || bUnsetSelectionDiffer))
580   Вызывает OnPreSelectionChange.Broadcast(true, (uint32)((bSelectionDiffer ? ESelectionChangeTypeFlag::SelectionChanged : ESelectionChangeTypeFlag::None) | (bUnsetSelectionDiffer ? ESelectionChangeTypeFlag::UnsetSelectionChanged : ESelectionChangeTypeFlag::None)))
583 Если (bSelectionDiffer)
585   Вызывает CastSelectionChange->SetAfter(GetSelections())
586   Вызывает EmitChangeAPI->EmitToolIndependentChange(this, MoveTemp(PendingSelectionChange), SelectionChangeTransactionName)
588   Вызывает PendingSelectionChange.Reset()
590 Если (bUnsetSelectionDiffer)
592   Вызывает CastUnsetSelectionChange->SetAfter(GetUnsetElementAppliedMeshSelections())
593   Вызывает EmitChangeAPI->EmitToolIndependentChange(this, MoveTemp(PendingUnsetSelectionChange), SelectionChangeTransactionName)
595   Вызывает PendingUnsetSelectionChange.Reset()
598 Если (bBroadcast && (bSelectionDiffer || bUnsetSelectionDiffer))
600   Вызывает OnSelectionChanged.Broadcast(true, (uint32)((bSelectionDiffer ? ESelectionChangeTypeFlag::SelectionChanged : ESelectionChangeTypeFlag::None) | (bUnsetSelectionDiffer ? ESelectionChangeTypeFlag::UnsetSelectionChanged : ESelectionChangeTypeFlag::None)))
603 Вызывает EmitChangeAPI->EndUndoTransaction()
605 Возвращает true
```

<a id="sym-183321"></a>

## UUVToolSelectionAPI::FSelectionChange::SetBefore

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 608 · function

```
void UUVToolSelectionAPI::FSelectionChange::SetBefore(TArray<FUVToolSelection> SelectionsIn)
```

Границы Ctags · строки 608–624

```
610 Записывает в Before значение MoveTemp(SelectionsIn)
611 Если (bUseStableUnwrapCanonicalIDsForEdges)
613   Перебор — for (FUVToolSelection& Selection : Before)
615     Если (Selection.Type == FUVToolSelection::EType::Edge && Selection.Target.IsValid() && Selection.Target->UnwrapCanonical)
619       Вызывает Selection.SaveStableEdgeIdentifiers(*Selection.Target->UnwrapCanonical)
620       Вызывает Selection.SelectedIDs.Empty()
```

<a id="sym-183322"></a>

## UUVToolSelectionAPI::FSelectionChange::SetAfter

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 626 · function

```
void UUVToolSelectionAPI::FSelectionChange::SetAfter(TArray<FUVToolSelection> SelectionsIn)
```

Границы Ctags · строки 626–642

```
628 Записывает в After значение MoveTemp(SelectionsIn)
629 Если (bUseStableUnwrapCanonicalIDsForEdges)
631   Перебор — for (FUVToolSelection& Selection : After)
633     Если (Selection.Type == FUVToolSelection::EType::Edge && Selection.Target.IsValid() && Selection.Target->UnwrapCanonical)
637       Вызывает Selection.SaveStableEdgeIdentifiers(*Selection.Target->UnwrapCanonical)
638       Вызывает Selection.SelectedIDs.Empty()
```

<a id="sym-183323"></a>

## UUVToolSelectionAPI::FSelectionChange::GetBefore

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 644 · function

```
TArray<FUVToolSelection> UUVToolSelectionAPI::FSelectionChange::GetBefore() const
```

Границы Ctags · строки 644–664

```
646 Объявляет — TArray<FUVToolSelection> SelectionsOut;
647 Перебор — for (const FUVToolSelection& Selection : Before)
649   Если (bUseStableUnwrapCanonicalIDsForEdges && Selection.Type == FUVToolSelection::EType::Edge && Selection.Target.IsValid() && Selection.Target->UnwrapCanonical)
654     Объявляет — FUVToolSelection UnpackedSelection = Selection;
655     Вызывает UnpackedSelection.RestoreFromStableEdgeIdentifiers(*Selection.Target->UnwrapCanonical)
656     Вызывает SelectionsOut.Add(UnpackedSelection)
658   Иначе
660     Вызывает SelectionsOut.Add(Selection)
663 Возвращает SelectionsOut
```

<a id="sym-183324"></a>

## UUVToolSelectionAPI::FSelectionChange::HasExpired

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 666 · function

```
bool UUVToolSelectionAPI::FSelectionChange::HasExpired(UObject * Object) const
```

Границы Ctags · строки 666–670

```
668 Объявляет — UUVToolSelectionAPI* SelectionAPI = Cast<UUVToolSelectionAPI>(Object);
669 Возвращает !(SelectionAPI && SelectionAPI->IsActive())
```

<a id="sym-183325"></a>

## UUVToolSelectionAPI::FSelectionChange::Apply

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 672 · function

```
void UUVToolSelectionAPI::FSelectionChange::Apply(UObject * Object)
```

Границы Ctags · строки 672–691

```
674 Объявляет — UUVToolSelectionAPI* SelectionAPI = Cast<UUVToolSelectionAPI>(Object);
675 Если (SelectionAPI)
677   Если (bUseStableUnwrapCanonicalIDsForEdges)
679     Перебор — for (FUVToolSelection& Selection : After)
681       Если (Selection.Type == FUVToolSelection::EType::Edge && Selection.Target.IsValid() && Selection.Target->UnwrapCanonical)
685         Вызывает Selection.RestoreFromStableEdgeIdentifiers(*Selection.Target->UnwrapCanonical)
689   Вызывает SelectionAPI->SetSelections(After, true, false)
```

<a id="sym-183326"></a>

## UUVToolSelectionAPI::FSelectionChange::Revert

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 693 · function

```
void UUVToolSelectionAPI::FSelectionChange::Revert(UObject * Object)
```

Границы Ctags · строки 693–712

```
695 Объявляет — UUVToolSelectionAPI* SelectionAPI = Cast<UUVToolSelectionAPI>(Object);
696 Если (SelectionAPI)
698   Если (bUseStableUnwrapCanonicalIDsForEdges)
700     Перебор — for (FUVToolSelection& Selection : Before)
702       Если (Selection.Type == FUVToolSelection::EType::Edge && Selection.Target.IsValid() && Selection.Target->UnwrapCanonical)
706         Вызывает Selection.RestoreFromStableEdgeIdentifiers(*Selection.Target->UnwrapCanonical)
710   Вызывает SelectionAPI->SetSelections(Before, true, false)
```

<a id="sym-183327"></a>

## UUVToolSelectionAPI::FSelectionChange::ToString

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 714 · function

```
FString UUVToolSelectionAPI::FSelectionChange::ToString() const
```

Возвращает результат TEXT с аргументами "UUVToolSelectionAPI::FSelectionChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 714–717

```
716 Возвращает TEXT("UUVToolSelectionAPI::FSelectionChange")
```

<a id="sym-183328"></a>

## UUVToolSelectionAPI::FUnsetSelectionChange::SetBefore

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 719 · function

```
void UUVToolSelectionAPI::FUnsetSelectionChange::SetBefore(TArray<FUVToolSelection> SelectionsIn)
```

Границы Ctags · строки 719–722

```
721 Записывает в Before значение MoveTemp(SelectionsIn)
```

<a id="sym-183329"></a>

## UUVToolSelectionAPI::FUnsetSelectionChange::SetAfter

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 724 · function

```
void UUVToolSelectionAPI::FUnsetSelectionChange::SetAfter(TArray<FUVToolSelection> SelectionsIn)
```

Границы Ctags · строки 724–727

```
726 Записывает в After значение MoveTemp(SelectionsIn)
```

<a id="sym-183330"></a>

## UUVToolSelectionAPI::FUnsetSelectionChange::GetBefore

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 729 · function

```
const TArray<FUVToolSelection> & UUVToolSelectionAPI::FUnsetSelectionChange::GetBefore() const
```

Границы Ctags · строки 729–732

```
731 Возвращает Before
```

<a id="sym-183331"></a>

## UUVToolSelectionAPI::FUnsetSelectionChange::HasExpired

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 734 · function

```
bool UUVToolSelectionAPI::FUnsetSelectionChange::HasExpired(UObject * Object) const
```

Границы Ctags · строки 734–738

```
736 Объявляет — UUVToolSelectionAPI* SelectionAPI = Cast<UUVToolSelectionAPI>(Object);
737 Возвращает !(SelectionAPI && SelectionAPI->IsActive())
```

<a id="sym-183332"></a>

## UUVToolSelectionAPI::FUnsetSelectionChange::Apply

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 740 · function

```
void UUVToolSelectionAPI::FUnsetSelectionChange::Apply(UObject * Object)
```

Границы Ctags · строки 740–747

```
742 Объявляет — UUVToolSelectionAPI* SelectionAPI = Cast<UUVToolSelectionAPI>(Object);
743 Если (SelectionAPI)
745   Вызывает SelectionAPI->SetUnsetElementAppliedMeshSelections(After, true, false)
```

<a id="sym-183333"></a>

## UUVToolSelectionAPI::FUnsetSelectionChange::Revert

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 749 · function

```
void UUVToolSelectionAPI::FUnsetSelectionChange::Revert(UObject * Object)
```

Границы Ctags · строки 749–756

```
751 Объявляет — UUVToolSelectionAPI* SelectionAPI = Cast<UUVToolSelectionAPI>(Object);
752 Если (SelectionAPI)
754   Вызывает SelectionAPI->SetUnsetElementAppliedMeshSelections(Before, true, false)
```

<a id="sym-183334"></a>

## UUVToolSelectionAPI::FUnsetSelectionChange::ToString

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionAPI.cpp, строка 758 · function

```
FString UUVToolSelectionAPI::FUnsetSelectionChange::ToString() const
```

Возвращает результат TEXT с аргументами "UUVToolSelectionAPI::FUnsetSelectionChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 758–761

```
760 Возвращает TEXT("UUVToolSelectionAPI::FUnsetSelectionChange")
```

<a id="sym-183335"></a>

## UVToolSelectionHighlightMechanicLocals::ToFVector2f

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionHighlightMechanic.cpp, строка 28 · function

```
FVector2f UVToolSelectionHighlightMechanicLocals::ToFVector2f(const FVector & VectorIn)
```

AST · строки 28–31

```
30 Возвращает FVector2f( static_cast<float>(VectorIn.X), static_cast<float>(VectorIn.Y) )
```

<a id="sym-183336"></a>

## UVToolSelectionHighlightMechanicLocals::ToFVector3f

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionHighlightMechanic.cpp, строка 33 · function

```
FVector3f UVToolSelectionHighlightMechanicLocals::ToFVector3f(const FVector3d & VectorIn)
```

AST · строки 33–36

```
35 Возвращает FVector3f( static_cast<float>(VectorIn.X), static_cast<float>(VectorIn.Y), static_cast<float>(VectorIn.Z))
```

<a id="sym-183337"></a>

## UUVToolSelectionHighlightMechanic::Initialize

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionHighlightMechanic.cpp, строка 39 · function

```
void UUVToolSelectionHighlightMechanic::Initialize(UWorld * UnwrapWorld,UWorld * LivePreviewWorld)
```

AST · строки 39–144

```
42 Если (!ensure(!UnwrapGeometryActor))
44   Вызывает UnwrapGeometryActor->Destroy()
46 Если (!ensure(!LivePreviewGeometryActor))
48   Вызывает LivePreviewGeometryActor->Destroy()
53 Записывает в UnwrapGeometryActor значение UnwrapWorld->SpawnActor<APreviewGeometryActor>( FVector::ZeroVector, FRotator(0, 0, 0), FActorSpawnParameters())
56 Записывает в UnwrapTriangleSet значение NewObject<UBasic2DTriangleSetComponent>(UnwrapGeometryActor)
59 Записывает в UnwrapTriangleSet->TranslucencySortPriority значение static_cast<int32>(FUVEditorUXSettings::SelectionTriangleDepthBias)
60 Записывает в TriangleSetMaterial значение ToolSetupUtil::GetCustomTwoSidedDepthOffsetMaterial(GetParentTool()->GetToolManager(), FUVEditorUXSettings::SelectionTriangleFillColor, FUVEditorUXSettings::SelectionTriangleDepthBias, FUVEditorUXSettings::SelectionTriangleOpacity)
64 Вызывает UnwrapTriangleSet->SetTriangleMaterial(TriangleSetMaterial)
65 Вызывает UnwrapTriangleSet->SetTriangleSetParameters(FUVEditorUXSettings::SelectionTriangleFillColor, FVector3f(0, 0, 1))
66 Вызывает UnwrapGeometryActor->SetRootComponent(UnwrapTriangleSet.Get())
67 Вызывает UnwrapTriangleSet->RegisterComponent()
69 Записывает в UnwrapLineSet значение NewObject<UBasic2DLineSetComponent>(UnwrapGeometryActor)
70 Вызывает UnwrapLineSet->SetLineMaterial(ToolSetupUtil::GetDefaultLineComponentMaterial(GetParentTool()->GetToolManager(), true))
71 Вызывает UnwrapLineSet->SetLineSetParameters(FUVEditorUXSettings::SelectionTriangleWireframeColor, FUVEditorUXSettings::SelectionLineThickness, FUVEditorUXSettings::SelectionWireframeDepthBias)
74 Вызывает UnwrapLineSet->AttachToComponent(UnwrapTriangleSet.Get(), FAttachmentTransformRules::KeepWorldTransform)
75 Вызывает UnwrapLineSet->RegisterComponent()
77 Записывает в UnwrapPairedEdgeLineSet значение NewObject<UBasic2DLineSetComponent>(UnwrapGeometryActor)
78 Вызывает UnwrapPairedEdgeLineSet->SetLineMaterial(ToolSetupUtil::GetDefaultLineComponentMaterial(GetParentTool()->GetToolManager(), true))
79 Вызывает UnwrapPairedEdgeLineSet->AttachToComponent(UnwrapTriangleSet.Get(), FAttachmentTransformRules::KeepWorldTransform)
80 Вызывает UnwrapPairedEdgeLineSet->RegisterComponent()
82 Записывает в SewEdgePairingLeftLineSet значение NewObject<UBasic2DLineSetComponent>(UnwrapGeometryActor)
83 Вызывает SewEdgePairingLeftLineSet->SetLineMaterial(ToolSetupUtil::GetDefaultLineComponentMaterial( GetParentTool()->GetToolManager(), /*bDepthTested*/ true))
85 Вызывает SewEdgePairingLeftLineSet->SetLineSetParameters(FUVEditorUXSettings::SewSideLeftColor, FUVEditorUXSettings::SewLineHighlightThickness, FUVEditorUXSettings::SewLineDepthOffset)
88 Вызывает SewEdgePairingLeftLineSet->AttachToComponent(UnwrapTriangleSet.Get(), FAttachmentTransformRules::KeepWorldTransform)
89 Вызывает SewEdgePairingLeftLineSet->RegisterComponent()
90 Вызывает SewEdgePairingLeftLineSet->SetVisibility(bPairedEdgeHighlightsEnabled)
92 Записывает в SewEdgePairingRightLineSet значение NewObject<UBasic2DLineSetComponent>(UnwrapGeometryActor)
93 Вызывает SewEdgePairingRightLineSet->SetLineMaterial(ToolSetupUtil::GetDefaultLineComponentMaterial( GetParentTool()->GetToolManager(), /*bDepthTested*/ true))
95 Вызывает SewEdgePairingRightLineSet->SetLineSetParameters(FUVEditorUXSettings::SewSideRightColor, FUVEditorUXSettings::SewLineHighlightThickness, FUVEditorUXSettings::SewLineDepthOffset)
98 Вызывает SewEdgePairingRightLineSet->AttachToComponent(UnwrapTriangleSet.Get(), FAttachmentTransformRules::KeepWorldTransform)
99 Вызывает SewEdgePairingRightLineSet->RegisterComponent()
100 Вызывает SewEdgePairingRightLineSet->SetVisibility(bPairedEdgeHighlightsEnabled)
103 Записывает в UnwrapStationaryGeometryActor значение UnwrapWorld->SpawnActor<APreviewGeometryActor>( FVector::ZeroVector, FRotator(0, 0, 0), FActorSpawnParameters())
105 Записывает в SewEdgeUnselectedPairingLineSet значение NewObject<UBasic2DLineSetComponent>(UnwrapStationaryGeometryActor)
106 Вызывает SewEdgeUnselectedPairingLineSet->SetLineMaterial(ToolSetupUtil::GetDefaultLineComponentMaterial( GetParentTool()->GetToolManager(), /*bDepthTested*/ true))
108 Вызывает SewEdgeUnselectedPairingLineSet->SetLineSetParameters(FUVEditorUXSettings::SewSideRightColor, FUVEditorUXSettings::SewLineHighlightThickness, FUVEditorUXSettings::SewLineDepthOffset)
111 Вызывает UnwrapStationaryGeometryActor->SetRootComponent(SewEdgeUnselectedPairingLineSet.Get())
112 Вызывает SewEdgeUnselectedPairingLineSet->RegisterComponent()
113 Вызывает SewEdgeUnselectedPairingLineSet->SetVisibility(bPairedEdgeHighlightsEnabled)
115 Записывает в UnwrapPointSet значение NewObject<UBasic2DPointSetComponent>(UnwrapGeometryActor)
116 Вызывает UnwrapPointSet->SetPointMaterial(ToolSetupUtil::GetDefaultPointComponentMaterial(GetParentTool()->GetToolManager(), true))
117 Вызывает UnwrapPointSet->SetPointSetParameters(FUVEditorUXSettings::SelectionTriangleWireframeColor, FUVEditorUXSettings::SelectionPointThickness, FUVEditorUXSettings::SelectionWireframeDepthBias)
120 Вызывает UnwrapPointSet->AttachToComponent(UnwrapTriangleSet.Get(), FAttachmentTransformRules::KeepWorldTransform)
121 Вызывает UnwrapPointSet->RegisterComponent()
124 Записывает в LivePreviewGeometryActor значение LivePreviewWorld->SpawnActor<APreviewGeometryActor>( FVector::ZeroVector, FRotator(0, 0, 0), FActorSpawnParameters())
127 Записывает в LivePreviewLineSet значение NewObject<UBasic3DLineSetComponent>(LivePreviewGeometryActor)
128 Вызывает LivePreviewLineSet->SetLineMaterial(ToolSetupUtil::GetDefaultLineComponentMaterial( GetParentTool()->GetToolManager(), /*bDepthTested*/ true))
130 Вызывает LivePreviewLineSet->SetLineSetParameters(FUVEditorUXSettings::SelectionTriangleWireframeColor, FUVEditorUXSettings::LivePreviewHighlightThickness, FUVEditorUXSettings::LivePreviewHighlightDepthOffset)
133 Вызывает LivePreviewGeometryActor->SetRootComponent(LivePreviewLineSet.Get())
134 Вызывает LivePreviewLineSet->RegisterComponent()
136 Записывает в LivePreviewPointSet значение NewObject<UBasic3DPointSetComponent>(LivePreviewGeometryActor)
137 Вызывает LivePreviewPointSet->SetPointMaterial(ToolSetupUtil::GetDefaultPointComponentMaterial( GetParentTool()->GetToolManager(), /*bDepthTested*/ true))
139 Вызывает LivePreviewPointSet->SetPointSetParameters(FUVEditorUXSettings::SelectionTriangleWireframeColor, FUVEditorUXSettings::LivePreviewHighlightPointSize, FUVEditorUXSettings::LivePreviewHighlightDepthOffset)
142 Вызывает LivePreviewPointSet->AttachToComponent(LivePreviewLineSet.Get(), FAttachmentTransformRules::KeepWorldTransform)
143 Вызывает LivePreviewPointSet->RegisterComponent()
```

<a id="sym-183338"></a>

## UUVToolSelectionHighlightMechanic::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionHighlightMechanic.cpp, строка 146 · function

```
void UUVToolSelectionHighlightMechanic::Shutdown()
```

AST · строки 146–165

```
148 Если (UnwrapGeometryActor)
150   Вызывает UnwrapGeometryActor->Destroy()
151   Записывает в UnwrapGeometryActor значение nullptr
153 Если (UnwrapStationaryGeometryActor)
155   Вызывает UnwrapStationaryGeometryActor->Destroy()
156   Записывает в UnwrapStationaryGeometryActor значение nullptr
158 Если (LivePreviewGeometryActor)
160   Вызывает LivePreviewGeometryActor->Destroy()
161   Записывает в LivePreviewGeometryActor значение nullptr
164 Записывает в TriangleSetMaterial значение nullptr
```

<a id="sym-183339"></a>

## UUVToolSelectionHighlightMechanic::SetIsVisible

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionHighlightMechanic.cpp, строка 167 · function

```
void UUVToolSelectionHighlightMechanic::SetIsVisible(bool bUnwrapHighlightVisible,bool bLivePreviewHighlightVisible)
```

AST · строки 167–181

```
169 Если (UnwrapGeometryActor)
171   Вызывает UnwrapGeometryActor->SetActorHiddenInGame(!bUnwrapHighlightVisible)
173 Если (UnwrapStationaryGeometryActor)
175   Вызывает UnwrapStationaryGeometryActor->SetActorHiddenInGame(!bUnwrapHighlightVisible)
177 Если (LivePreviewGeometryActor)
179   Вызывает LivePreviewGeometryActor->SetActorHiddenInGame(!bLivePreviewHighlightVisible)
```

<a id="sym-183340"></a>

## UUVToolSelectionHighlightMechanic::RebuildUnwrapHighlight

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionHighlightMechanic.cpp, строка 183 · function

```
void UUVToolSelectionHighlightMechanic::RebuildUnwrapHighlight(const TArray<FUVToolSelection> & Selections,const FTransform & StartTransform,bool bUsePreviews)
```

AST · строки 183–342

```
187 Объявляет — using namespace UVToolSelectionHighlightMechanicLocals;
189 Если (!ensure(UnwrapGeometryActor))
191   Завершает вызов без значения
194 Вызывает UnwrapTriangleSet->Clear()
195 Вызывает UnwrapLineSet->Clear()
196 Вызывает UnwrapPointSet->Clear()
197 Вызывает SewEdgePairingRightLineSet->Clear()
198 Вызывает SewEdgePairingLeftLineSet->Clear()
199 Вызывает SewEdgeUnselectedPairingLineSet->Clear()
200 Вызывает StaticPairedEdgeVidsPerMesh.Reset()
202 Вызывает UnwrapGeometryActor->SetActorTransform(StartTransform)
204 Перебор — for (const FUVToolSelection& Selection : Selections)
206   Если (!ensure(Selection.Target.IsValid() && Selection.Target->AreMeshesValid()))
208     Завершает вызов без значения
211   Объявляет — const FDynamicMesh3& Mesh = bUsePreviews ? *Selection.Target->UnwrapPreview->PreviewMesh->GetMesh() : *Selection.Target->UnwrapCanonical;
214   Если (Selection.Type == FUVToolSelection::EType::Triangle)
216     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UUVToolSelectionHighlightMechanic::AppendUnwrapHighlight_Triangle)
218     Объявляет — UBasic2DTriangleSetComponent* UnwrapTriangleSetPtr = UnwrapTriangleSet.Get();
219     Объявляет — UBasic2DLineSetComponent* UnwrapLineSetPtr = UnwrapLineSet.Get();
220     Вызывает UnwrapTriangleSetPtr->ReserveAdditionalElements(Selection.SelectedIDs.Num())
221     Вызывает UnwrapLineSetPtr->ReserveAdditionalElements(Selection.SelectedIDs.Num() * 3)
222     Перебор — for (int32 Tid : Selection.SelectedIDs)
224       Если (!ensure(Mesh.IsTriangle(Tid)))
226         Переходит к следующей итерации — continue;
229       Объявляет — FVector Points[3];
230       Вызывает Mesh.GetTriVertices(Tid, Points[0], Points[1], Points[2])
231       Цикл — for (int i = 0; i < 3; ++i)
233         Записывает в Points[i] значение StartTransform.InverseTransformPosition(Points[i])
235       Вызывает UnwrapTriangleSetPtr->AddElement(ToFVector2f(Points[0]),ToFVector2f(Points[1]),ToFVector2f(Points[2]))
237       Цикл — for (int i = 0; i < 3; ++i)
239         Объявляет — int NextIndex = (i + 1) % 3;
240         Вызывает UnwrapLineSetPtr->AddElement(ToFVector2f(Points[i]),ToFVector2f(Points[NextIndex]))
243     Вызывает UnwrapTriangleSetPtr->MarkRenderStateDirty()
244     Вызывает UnwrapLineSetPtr->MarkRenderStateDirty()
246   Иначе
246     Если (Selection.Type == FUVToolSelection::EType::Edge)
248       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshSelectionMechanic_RebuildDrawnElements_Edge)
250       Вызывает StaticPairedEdgeVidsPerMesh.Emplace()
251       Записывает в StaticPairedEdgeVidsPerMesh.Last().Key значение Selection.Target
253       Объявляет — const FDynamicMesh3& AppliedMesh = bUsePreviews ? *Selection.Target->AppliedPreview->PreviewMesh->GetMesh() : *Selection.Target->AppliedCanonical;
256       Объявляет — UBasic2DLineSetComponent* UnwrapLineSetPtr = UnwrapLineSet.Get();
257       Объявляет — UBasic2DLineSetComponent* SewEdgePairingLeftLineSetPtr = SewEdgePairingLeftLineSet.Get();
258       Объявляет — UBasic2DLineSetComponent* SewEdgePairingRightLineSetPtr = SewEdgePairingRightLineSet.Get();
259       Объявляет — UBasic2DLineSetComponent* SewEdgeUnselectedPairingLineSetPtr = SewEdgeUnselectedPairingLineSet.Get();
261       Вызывает UnwrapLineSetPtr->ReserveAdditionalElements(Selection.SelectedIDs.Num())
262       Вызывает SewEdgePairingLeftLineSetPtr->ReserveAdditionalElements(Selection.SelectedIDs.Num())
263       Вызывает SewEdgePairingRightLineSetPtr->ReserveAdditionalElements(Selection.SelectedIDs.Num())
264       Вызывает SewEdgeUnselectedPairingLineSetPtr->ReserveAdditionalElements(Selection.SelectedIDs.Num())
265       Перебор — for (int32 Eid : Selection.SelectedIDs)
267         Если (!ensure(Mesh.IsEdge(Eid)))
269           Переходит к следующей итерации — continue;
272         Объявляет — FVector Points[2];
273         Вызывает Mesh.GetEdgeV(Eid, Points[0], Points[1])
274         Записывает в Points[0] значение StartTransform.InverseTransformPosition(Points[0])
275         Записывает в Points[1] значение StartTransform.InverseTransformPosition(Points[1])
276         Вызывает UnwrapLineSetPtr->AddElement(ToFVector2f(Points[0]),ToFVector2f(Points[1]))
278         Если (bPairedEdgeHighlightsEnabled)
280           Объявляет — bool bWouldPreferReverse = false;
281           Объявляет — int32 PairedEid = UUVSeamSewAction::FindSewEdgeOppositePairing( Mesh, AppliedMesh, Selection.Target->UVLayerIndex, Eid, bWouldPreferReverse);
284           Объявляет — bool bPairedEdgeIsSelected = Selection.SelectedIDs.Contains(PairedEid);
286           Если (PairedEid == IndexConstants::InvalidID // When both sides are selected, merge order depends on adjacent tid values, so // deal with the pair starting with the other edge. || (bPairedEdgeIsSelected && bWouldPreferReverse))
291             Переходит к следующей итерации — continue;
294           Вызывает Mesh.GetEdgeV(Eid, Points[0], Points[1])
295           Записывает в Points[0] значение StartTransform.InverseTransformPosition(Points[0])
296           Записывает в Points[1] значение StartTransform.InverseTransformPosition(Points[1])
297           Вызывает SewEdgePairingLeftLineSetPtr->AddElement(ToFVector2f(Points[0]),ToFVector2f(Points[1]))
301           Объявляет — FIndex2i Vids2 = Mesh.GetEdgeV(PairedEid);
302           Вызывает Mesh.GetEdgeV(PairedEid, Points[0], Points[1])
303           Если (bPairedEdgeIsSelected)
305             Записывает в Points[0] значение StartTransform.InverseTransformPosition(Points[0])
306             Записывает в Points[1] значение StartTransform.InverseTransformPosition(Points[1])
307             Вызывает SewEdgePairingRightLineSetPtr->AddElement(ToFVector2f(Points[0]),ToFVector2f(Points[1]))
309           Иначе
311             Вызывает StaticPairedEdgeVidsPerMesh.Last().Value.Add(TPair<int32, int32>(Vids2.A, Vids2.B))
312             Вызывает SewEdgeUnselectedPairingLineSetPtr->AddElement(ToFVector2f(Points[0]), ToFVector2f(Points[1]))
317       Вызывает UnwrapLineSetPtr->MarkRenderStateDirty()
318       Вызывает SewEdgePairingLeftLineSetPtr->MarkRenderStateDirty()
319       Вызывает SewEdgePairingRightLineSetPtr->MarkRenderStateDirty()
320       Вызывает SewEdgeUnselectedPairingLineSetPtr->MarkRenderStateDirty()
322     Иначе
322       Если (Selection.Type == FUVToolSelection::EType::Vertex)
324         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshSelectionMechanic_RebuildDrawnElements_Vertex)
326         Объявляет — UBasic2DPointSetComponent* UnwrapPointSetPtr = UnwrapPointSet.Get();
327         Вызывает UnwrapPointSetPtr->ReserveAdditionalElements(Selection.SelectedIDs.Num())
329         Перебор — for (const int32 Vid : Selection.SelectedIDs)
331           Если (!ensure(Mesh.IsVertex(Vid)))
333             Переходит к следующей итерации — continue;
336           Объявляет — const FVector3d Position = StartTransform.InverseTransformPosition(Mesh.GetVertex(Vid));
337           Вызывает UnwrapPointSetPtr->AddElement(ToFVector2f(Position))
339         Вызывает UnwrapPointSetPtr->MarkRenderStateDirty()
```

<a id="sym-183341"></a>

## UUVToolSelectionHighlightMechanic::SetUnwrapHighlightTransform

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionHighlightMechanic.cpp, строка 344 · function

```
void UUVToolSelectionHighlightMechanic::SetUnwrapHighlightTransform(const FTransform & Transform,bool bRebuildStaticPairedEdges,bool bUsePreviews)
```

AST · строки 344–391

```
347 Объявляет — using namespace UVToolSelectionHighlightMechanicLocals;
349 Если (ensure(UnwrapGeometryActor))
351   Вызывает UnwrapGeometryActor->SetActorTransform(Transform)
353 Если (bPairedEdgeHighlightsEnabled && bRebuildStaticPairedEdges)
355   Объявляет — int32 PairedEdgeCount = 0;
356   Перебор — for (const TPair<TWeakObjectPtr<UUVEditorToolMeshInput>, TArray<TPair<int32, int32>>>& MeshVidPairs : StaticPairedEdgeVidsPerMesh)
359     Обновляет PairedEdgeCount операцией += с MeshVidPairs.Value.Num()
362   Объявляет — UBasic2DLineSetComponent* SewEdgeUnselectedPairingLineSetPtr = SewEdgeUnselectedPairingLineSet.Get();
363   Вызывает SewEdgeUnselectedPairingLineSetPtr->Clear()
364   Вызывает SewEdgeUnselectedPairingLineSetPtr->ReserveElements(PairedEdgeCount)
366   Перебор — for (const TPair<TWeakObjectPtr<UUVEditorToolMeshInput>, TArray<TPair<int32, int32>>>& MeshVidPairs : StaticPairedEdgeVidsPerMesh)
369     Объявляет — TWeakObjectPtr<UUVEditorToolMeshInput> Target = MeshVidPairs.Key;
370     Если (!ensure(Target.IsValid()))
372       Переходит к следующей итерации — continue;
375     Объявляет — const FDynamicMesh3& Mesh = bUsePreviews ? *Target->UnwrapPreview->PreviewMesh->GetMesh() : *Target->UnwrapCanonical;
378     Перебор — for (const TPair<int32, int32>& VidPair : MeshVidPairs.Value)
380       Если (!ensure(Mesh.IsVertex(VidPair.Key) && Mesh.IsVertex(VidPair.Value)))
382         Переходит к следующей итерации — continue;
384       Объявляет — FVector3d VertA = Mesh.GetVertex(VidPair.Key);
385       Объявляет — FVector3d VertB = Mesh.GetVertex(VidPair.Value);
386       Вызывает SewEdgeUnselectedPairingLineSetPtr->AddElement(ToFVector2f(VertA),ToFVector2f(VertB))
388     Вызывает SewEdgeUnselectedPairingLineSetPtr->MarkRenderStateDirty()
```

<a id="sym-183342"></a>

## UUVToolSelectionHighlightMechanic::GetUnwrapHighlightTransform

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionHighlightMechanic.cpp, строка 393 · function

```
FTransform UUVToolSelectionHighlightMechanic::GetUnwrapHighlightTransform()
```

AST · строки 393–400

```
395 Если (ensure(UnwrapGeometryActor))
397   Возвращает UnwrapGeometryActor->GetActorTransform()
399 Возвращает FTransform::Identity
```

<a id="sym-183343"></a>

## UUVToolSelectionHighlightMechanic::RebuildAppliedHighlightFromUnwrapSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionHighlightMechanic.cpp, строка 402 · function

```
void UUVToolSelectionHighlightMechanic::RebuildAppliedHighlightFromUnwrapSelection(const TArray<FUVToolSelection> & UnwrapSelections,bool bUsePreviews)
```

AST · строки 402–507

```
405 Объявляет — using namespace UVToolSelectionHighlightMechanicLocals;
406 Если (!ensure(LivePreviewGeometryActor))
408   Завершает вызов без значения
411 Объявляет — UBasic3DLineSetComponent* LivePreviewLineSetPtr = LivePreviewLineSet.Get();
412 Объявляет — UBasic3DPointSetComponent* LivePreviewPointSetPtr = LivePreviewPointSet.Get();
414 Вызывает LivePreviewLineSetPtr->Clear()
415 Вызывает LivePreviewPointSetPtr->Clear()
417 Перебор — for (const FUVToolSelection& Selection : UnwrapSelections)
419   Если (!ensure(Selection.Target.IsValid() && Selection.Target->AreMeshesValid()))
421     Завершает вызов без значения
424   Объявляет — UUVEditorToolMeshInput* Target = Selection.Target.Get();
426   Объявляет — const FDynamicMesh3& AppliedMesh = bUsePreviews ? *Target->AppliedPreview->PreviewMesh->GetMesh() : *Target->AppliedCanonical;
428   Объявляет — const FDynamicMesh3& UnwrapMesh = bUsePreviews ? *Target->UnwrapPreview->PreviewMesh->GetMesh() : *Target->UnwrapCanonical;
431   Объявляет — FTransform MeshTransform = Target->AppliedPreview->PreviewMesh->GetTransform();
433   Объявляет — auto AppendEdgeLine = [this, &AppliedMesh, &MeshTransform, LivePreviewLineSetPtr](int32 AppliedEid) { FVector Points[2]; AppliedMesh.GetEdgeV(AppliedEid, Points[0], Points[1]); Points[0] = MeshTransform.TransformPosition(Points[0]); Points[1] = MeshTransform.TransformPosition(Points[1]); LivePreviewLineSetPtr->AddElement(ToFVector3f(Points[0]),ToFVector3f(Points[1])); };
442   Если (Selection.Type == FUVToolSelection::EType::Triangle)
444     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Triangle)
446     Вызывает LivePreviewLineSetPtr->ReserveAdditionalElements(Selection.SelectedIDs.Num()*3)
447     Перебор — for (int32 Tid : Selection.SelectedIDs)
449       Если (!ensure(AppliedMesh.IsTriangle(Tid)))
451         Переходит к следующей итерации — continue;
455       Объявляет — FIndex3i TriEids = AppliedMesh.GetTriEdges(Tid);
456       Цикл — for (int i = 0; i < 3; ++i)
458         Объявляет — FIndex2i EdgeTids = AppliedMesh.GetEdgeT(TriEids[i]);
459         Цикл — for (int j = 0; j < 2; ++j)
461           Если (EdgeTids[j] != Tid && !Selection.SelectedIDs.Contains(EdgeTids[j]))
463             Вызывает AppendEdgeLine(TriEids[i])
464             Выходит из ближайшего цикла или switch — break;
469     Вызывает LivePreviewLineSetPtr->MarkRenderStateDirty()
471   Иначе
471     Если (Selection.Type == FUVToolSelection::EType::Edge)
473       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Edge)
474       Вызывает LivePreviewLineSetPtr->ReserveAdditionalElements(Selection.SelectedIDs.Num())
476       Перебор — for (int32 UnwrapEid : Selection.SelectedIDs)
478         Если (!ensure(UnwrapMesh.IsEdge(UnwrapEid)))
480           Переходит к следующей итерации — continue;
483         Объявляет — FDynamicMesh3::FEdge Edge = UnwrapMesh.GetEdge(UnwrapEid);
485         Объявляет — int32 AppliedEid = AppliedMesh.FindEdgeFromTri( Target->UnwrapVidToAppliedVid(Edge.Vert.A), Target->UnwrapVidToAppliedVid(Edge.Vert.B), Edge.Tri.A);
490         Вызывает AppendEdgeLine(AppliedEid)
492       Вызывает LivePreviewLineSetPtr->MarkRenderStateDirty()
494     Иначе
494       Если (Selection.Type == FUVToolSelection::EType::Vertex)
496         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Vertex)
498         Вызывает LivePreviewPointSetPtr->ReserveAdditionalElements(Selection.SelectedIDs.Num())
500         Перебор — for (const int32 UnwrapVid : Selection.SelectedIDs)
502           Вызывает LivePreviewPointSetPtr->AddElement(static_cast<FVector3f>(AppliedMesh.GetVertex(Target->UnwrapVidToAppliedVid(UnwrapVid))))
504         Вызывает LivePreviewPointSetPtr->MarkRenderStateDirty()
```

<a id="sym-183344"></a>

## UUVToolSelectionHighlightMechanic::RebuildAppliedHighlightFromUnwrapSelection::__anon736621ae0102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionHighlightMechanic.cpp, строка 434 · function

```
UUVToolSelectionHighlightMechanic::RebuildAppliedHighlightFromUnwrapSelection::__anon736621ae0102(int32 AppliedEid)
```

Лямбда AST · строки 434–440

```
433 Захват лямбды — [this, &AppliedMesh, &MeshTransform, LivePreviewLineSetPtr]
435 Объявляет — FVector Points[2];
436 Вызывает AppliedMesh.GetEdgeV(AppliedEid, Points[0], Points[1])
437 Записывает в Points[0] значение MeshTransform.TransformPosition(Points[0])
438 Записывает в Points[1] значение MeshTransform.TransformPosition(Points[1])
439 Вызывает LivePreviewLineSetPtr->AddElement(ToFVector3f(Points[0]),ToFVector3f(Points[1]))
```

<a id="sym-183345"></a>

## UUVToolSelectionHighlightMechanic::AppendAppliedHighlight

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionHighlightMechanic.cpp, строка 509 · function

```
void UUVToolSelectionHighlightMechanic::AppendAppliedHighlight(const TArray<FUVToolSelection> & AppliedSelections,bool bUsePreviews)
```

AST · строки 509–601

```
511 Объявляет — using namespace UVToolSelectionHighlightMechanicLocals;
512 Если (!ensure(LivePreviewGeometryActor))
514   Завершает вызов без значения
517 Объявляет — UBasic3DLineSetComponent* LivePreviewLineSetPtr = LivePreviewLineSet.Get();
518 Объявляет — UBasic3DPointSetComponent* LivePreviewPointSetPtr = LivePreviewPointSet.Get();
520 Перебор — for (const FUVToolSelection& Selection : AppliedSelections)
522   Если (!ensure(Selection.Target.IsValid() && Selection.Target->IsValid()))
524     Завершает вызов без значения
527   Объявляет — UUVEditorToolMeshInput* Target = Selection.Target.Get();
529   Объявляет — const FDynamicMesh3& AppliedMesh = bUsePreviews ? *Target->AppliedPreview->PreviewMesh->GetMesh() : *Target->AppliedCanonical;
532   Объявляет — FTransform MeshTransform = Target->AppliedPreview->PreviewMesh->GetTransform();
534   Объявляет — auto AppendEdgeLine = [this, &AppliedMesh, &MeshTransform, LivePreviewLineSetPtr](int32 AppliedEid) { FVector Points[2]; AppliedMesh.GetEdgeV(AppliedEid, Points[0], Points[1]); Points[0] = MeshTransform.TransformPosition(Points[0]); Points[1] = MeshTransform.TransformPosition(Points[1]); LivePreviewLineSetPtr->AddElement(ToFVector3f(Points[0]),ToFVector3f(Points[1])); };
543   Если (Selection.Type == FUVToolSelection::EType::Triangle)
545     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Triangle)
547     Вызывает LivePreviewLineSetPtr->ReserveAdditionalElements(Selection.SelectedIDs.Num() * 3)
548     Перебор — for (int32 Tid : Selection.SelectedIDs)
550       Если (!ensure(AppliedMesh.IsTriangle(Tid)))
552         Переходит к следующей итерации — continue;
556       Объявляет — FIndex3i TriEids = AppliedMesh.GetTriEdges(Tid);
557       Цикл — for (int i = 0; i < 3; ++i)
559         Объявляет — FIndex2i EdgeTids = AppliedMesh.GetEdgeT(TriEids[i]);
560         Цикл — for (int j = 0; j < 2; ++j)
562           Если (EdgeTids[j] != Tid && !Selection.SelectedIDs.Contains(EdgeTids[j]))
564             Вызывает AppendEdgeLine(TriEids[i])
565             Выходит из ближайшего цикла или switch — break;
570     Вызывает LivePreviewLineSetPtr->MarkRenderStateDirty()
572   Иначе
572     Если (Selection.Type == FUVToolSelection::EType::Edge)
574       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Edge)
576       Вызывает LivePreviewLineSetPtr->ReserveAdditionalElements(Selection.SelectedIDs.Num())
577       Перебор — for (int32 Eid : Selection.SelectedIDs)
579         Если (!ensure(AppliedMesh.IsEdge(Eid)))
581           Переходит к следующей итерации — continue;
584         Вызывает AppendEdgeLine(Eid)
586       Вызывает LivePreviewLineSetPtr->MarkRenderStateDirty()
588     Иначе
588       Если (Selection.Type == FUVToolSelection::EType::Vertex)
590         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Vertex)
592         Вызывает LivePreviewPointSetPtr->ReserveAdditionalElements(Selection.SelectedIDs.Num())
594         Перебор — for (const int32 Vid : Selection.SelectedIDs)
596           Вызывает LivePreviewPointSetPtr->AddElement(static_cast<FVector3f>(AppliedMesh.GetVertex(Vid)))
598         Вызывает LivePreviewPointSetPtr->MarkRenderStateDirty()
```

<a id="sym-183346"></a>

## UUVToolSelectionHighlightMechanic::AppendAppliedHighlight::__anon736621ae0202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionHighlightMechanic.cpp, строка 535 · function

```
UUVToolSelectionHighlightMechanic::AppendAppliedHighlight::__anon736621ae0202(int32 AppliedEid)
```

Лямбда AST · строки 535–541

```
534 Захват лямбды — [this, &AppliedMesh, &MeshTransform, LivePreviewLineSetPtr]
536 Объявляет — FVector Points[2];
537 Вызывает AppliedMesh.GetEdgeV(AppliedEid, Points[0], Points[1])
538 Записывает в Points[0] значение MeshTransform.TransformPosition(Points[0])
539 Записывает в Points[1] значение MeshTransform.TransformPosition(Points[1])
540 Вызывает LivePreviewLineSetPtr->AddElement(ToFVector3f(Points[0]),ToFVector3f(Points[1]))
```

<a id="sym-183347"></a>

## UUVToolSelectionHighlightMechanic::SetEnablePairedEdgeHighlights

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionHighlightMechanic.cpp, строка 604 · function

```
void UUVToolSelectionHighlightMechanic::SetEnablePairedEdgeHighlights(bool bEnable)
```

AST · строки 604–610

```
606 Записывает в bPairedEdgeHighlightsEnabled значение bEnable
607 Вызывает SewEdgePairingLeftLineSet->SetVisibility(bEnable)
608 Вызывает SewEdgePairingRightLineSet->SetVisibility(bEnable)
609 Вызывает SewEdgeUnselectedPairingLineSet->SetVisibility(bEnable)
```

<a id="sym-183348"></a>

## UUVToolSelectionHighlightMechanic::SetColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionHighlightMechanic.cpp, строка 612 · function

```
void UUVToolSelectionHighlightMechanic::SetColor(const FColor Color) const
```

AST · строки 612–616

```
614 Вызывает LivePreviewLineSet->SetColor(Color)
615 Вызывает LivePreviewPointSet->SetColor(Color)
```

<a id="sym-183349"></a>

## UUVToolSelectionHighlightMechanic::SetLineThickness

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionHighlightMechanic.cpp, строка 618 · function

```
void UUVToolSelectionHighlightMechanic::SetLineThickness(const float LineSize) const
```

Передаёт управление LivePreviewLineSet->SetLineThickness с аргументами LineSize. Сам вызов записан как отдельная инструкция.

AST · строки 618–621

```
620 Вызывает LivePreviewLineSet->SetLineThickness(LineSize)
```

<a id="sym-183350"></a>

## UUVToolSelectionHighlightMechanic::SetPointSize

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/Selection/UVToolSelectionHighlightMechanic.cpp, строка 623 · function

```
void UUVToolSelectionHighlightMechanic::SetPointSize(const float PointSize) const
```

Передаёт управление LivePreviewPointSet->SetPointSize с аргументами PointSize. Сам вызов записан как отдельная инструкция.

AST · строки 623–626

```
625 Вызывает LivePreviewPointSet->SetPointSize(PointSize)
```

<a id="sym-183351"></a>

## UVEditorToolMeshInputLocals::NotifyUnwrapPreviewDeferredEditCompleted

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 25 · function

```
void UVEditorToolMeshInputLocals::NotifyUnwrapPreviewDeferredEditCompleted(UUVEditorToolMeshInput * InputObject,const TArray<int32> * ChangedVids,const TArray<int32> * ChangedConnectivityTids,const TArray<int32> * FastRenderUpdateTids,EMeshRenderAttributeFlags ChangedAttribs)
```

AST · строки 25–42

```
30 Если (ChangedConnectivityTids == nullptr || !ChangedConnectivityTids->IsEmpty())
32   Вызывает InputObject->UnwrapPreview->PreviewMesh->NotifyDeferredEditCompleted(UPreviewMesh::ERenderUpdateMode::FullUpdate, ChangedAttribs, true)
34 Иначе
34   Если (FastRenderUpdateTids)
36     Вызывает InputObject->UnwrapPreview->PreviewMesh->NotifyRegionDeferredEditCompleted(*FastRenderUpdateTids, ChangedAttribs)
38   Иначе
40     Вызывает InputObject->UnwrapPreview->PreviewMesh->NotifyDeferredEditCompleted(UPreviewMesh::ERenderUpdateMode::FastUpdate, ChangedAttribs, true)
```

<a id="sym-183352"></a>

## UVEditorToolMeshInputLocals::NotifyAppliedPreviewDeferredEditCompleted

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 44 · function

```
void UVEditorToolMeshInputLocals::NotifyAppliedPreviewDeferredEditCompleted(UUVEditorToolMeshInput * InputObject,const TArray<int32> * ChangedVids,const TArray<int32> * FastRenderUpdateTids,EMeshRenderAttributeFlags ChangedAttribs)
```

AST · строки 44–55

```
47 Если (FastRenderUpdateTids)
49   Вызывает InputObject->AppliedPreview->PreviewMesh->NotifyRegionDeferredEditCompleted(*FastRenderUpdateTids, ChangedAttribs)
51 Иначе
53   Вызывает InputObject->AppliedPreview->PreviewMesh->NotifyDeferredEditCompleted(UPreviewMesh::ERenderUpdateMode::FastUpdate, ChangedAttribs, false)
```

<a id="sym-183353"></a>

## UUVEditorToolMeshInput::AreMeshesValid

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 60 · function

```
bool UUVEditorToolMeshInput::AreMeshesValid() const
```

AST · строки 60–65

```
62 Возвращает UnwrapPreview && UnwrapPreview->IsValidLowLevel() && AppliedPreview && AppliedPreview->IsValidLowLevel() && UnwrapCanonical && AppliedCanonical
```

<a id="sym-183354"></a>

## UUVEditorToolMeshInput::IsToolTargetValid

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 67 · function

```
bool UUVEditorToolMeshInput::IsToolTargetValid() const
```

AST · строки 67–70

```
69 Возвращает SourceTarget && SourceTarget->IsValid()
```

<a id="sym-183355"></a>

## UUVEditorToolMeshInput::IsValid

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 72 · function

```
bool UUVEditorToolMeshInput::IsValid() const
```

AST · строки 72–77

```
74 Возвращает AreMeshesValid() && IsToolTargetValid() && UVLayerIndex >= 0
```

<a id="sym-183356"></a>

## UUVEditorToolMeshInput::InitializeMeshes

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 79 · function

```
bool UUVEditorToolMeshInput::InitializeMeshes(UToolTarget * Target,TSharedPtr<FDynamicMesh3> AppliedCanonicalIn,UMeshOpPreviewWithBackgroundCompute * AppliedPreviewIn,int32 AssetIDIn,int32 UVLayerIndexIn,UWorld * UnwrapWorld,UWorld * LivePreviewWorld,UMaterialInterface * WorkingMaterialIn,TFunction<FVector3d (const FVector2f &)> UVToVertPositionFuncIn,TFunction<FVector2f (const FVector3d &)> VertPositionToUVFuncIn)
```

AST · строки 79–121

```
89 Объявляет — using namespace UE::ToolTarget;
91 Записывает в SourceTarget значение Target
92 Записывает в AssetID значение AssetIDIn
93 Записывает в UVLayerIndex значение UVLayerIndexIn
94 Записывает в UVToVertPosition значение UVToVertPositionFuncIn
95 Записывает в VertPositionToUV значение VertPositionToUVFuncIn
98 Записывает в AppliedCanonical значение AppliedCanonicalIn
100 Если (!AppliedCanonical->HasAttributes() || UVLayerIndex >= AppliedCanonical->Attributes()->NumUVLayers())
103   Возвращает false
106 Записывает в AppliedPreview значение AppliedPreviewIn
109 Записывает в UnwrapCanonical значение MakeShared<FDynamicMesh3>()
110 Вызывает UVUnwrapMeshUtil::GenerateUVUnwrapMesh( *AppliedCanonical->Attributes()->GetUVLayer(UVLayerIndex), *UnwrapCanonical, UVToVertPosition)
113 Вызывает UnwrapCanonical->SetShapeChangeStampEnabled(true)
116 Записывает в UnwrapPreview значение NewObject<UMeshOpPreviewWithBackgroundCompute>()
117 Вызывает UnwrapPreview->Setup(UnwrapWorld)
118 Вызывает UnwrapPreview->PreviewMesh->UpdatePreview(UnwrapCanonical.Get())
120 Возвращает true
```

<a id="sym-183357"></a>

## UUVEditorToolMeshInput::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 124 · function

```
void UUVEditorToolMeshInput::Shutdown()
```

AST · строки 124–142

```
126 Если (WireframeDisplay)
128   Вызывает WireframeDisplay->Disconnect()
129   Записывает в WireframeDisplay значение nullptr
132 Записывает в UnwrapCanonical значение nullptr
133 Вызывает UnwrapPreview->Shutdown()
134 Записывает в UnwrapPreview значение nullptr
135 Записывает в AppliedCanonical значение nullptr
137 Записывает в AppliedPreview значение nullptr
139 Записывает в SourceTarget значение nullptr
141 Вызывает OnCanonicalModified.Clear()
```

<a id="sym-183358"></a>

## UUVEditorToolMeshInput::UpdateUnwrapPreviewOverlayFromPositions

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 144 · function

```
void UUVEditorToolMeshInput::UpdateUnwrapPreviewOverlayFromPositions(const TArray<int32> * ChangedVids,const TArray<int32> * ChangedConnectivityTids,const TArray<int32> * FastRenderUpdateTids)
```

AST · строки 144–164

```
147 Объявляет — using namespace UVEditorToolMeshInputLocals;
149 Вызывает UnwrapPreview->PreviewMesh->DeferredEditMesh([this, ChangedVids, ChangedConnectivityTids](FDynamicMesh3& Mesh) { FDynamicMeshUVOverlay* DestOverlay = Mesh.Attributes()->PrimaryUV(); UVUnwrapMeshUtil::UpdateUVOverlayFromUnwrapMesh(Mesh, *DestOverlay, VertPositionToUV, ChangedVids, ChangedConnectivityTids); }, false)
158 Вызывает NotifyUnwrapPreviewDeferredEditCompleted(this, ChangedVids, ChangedConnectivityTids, FastRenderUpdateTids, GetUnwrapUpdateAttributeFlags())
160 Если (WireframeDisplay)
162   Вызывает WireframeDisplay->NotifyMeshChanged()
```

<a id="sym-183359"></a>

## UUVEditorToolMeshInput::UpdateUnwrapPreviewOverlayFromPositions::__anon056eb9ae0102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 150 · function

```
UUVEditorToolMeshInput::UpdateUnwrapPreviewOverlayFromPositions::__anon056eb9ae0102(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 150–154

```
149 Захват лямбды — [this, ChangedVids, ChangedConnectivityTids]
151 Объявляет — FDynamicMeshUVOverlay* DestOverlay = Mesh.Attributes()->PrimaryUV();
152 Вызывает UVUnwrapMeshUtil::UpdateUVOverlayFromUnwrapMesh(Mesh, *DestOverlay, VertPositionToUV, ChangedVids, ChangedConnectivityTids)
```

<a id="sym-183360"></a>

## UUVEditorToolMeshInput::UpdateUnwrapCanonicalOverlayFromPositions

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 166 · function

```
void UUVEditorToolMeshInput::UpdateUnwrapCanonicalOverlayFromPositions(const TArray<int32> * ChangedVids,const TArray<int32> * ChangedConnectivityTids)
```

AST · строки 166–172

```
169 Объявляет — FDynamicMeshUVOverlay* DestOverlay = UnwrapCanonical->Attributes()->PrimaryUV();
170 Вызывает UVUnwrapMeshUtil::UpdateUVOverlayFromUnwrapMesh(*UnwrapCanonical, *DestOverlay, VertPositionToUV, ChangedVids, ChangedConnectivityTids)
```

<a id="sym-183361"></a>

## UUVEditorToolMeshInput::UpdateAppliedPreviewFromUnwrapPreview

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 174 · function

```
void UUVEditorToolMeshInput::UpdateAppliedPreviewFromUnwrapPreview(const TArray<int32> * ChangedVids,const TArray<int32> * ChangedConnectivityTids,const TArray<int32> * FastRenderUpdateTids)
```

AST · строки 174–192

```
177 Объявляет — using namespace UVEditorToolMeshInputLocals;
179 Объявляет — const FDynamicMesh3* SourceUnwrapMesh = UnwrapPreview->PreviewMesh->GetMesh();
183 Вызывает AppliedPreview->PreviewMesh->DeferredEditMesh([this, SourceUnwrapMesh, ChangedVids, ChangedConnectivityTids](FDynamicMesh3& Mesh) { const FDynamicMeshUVOverlay* SourceOverlay = SourceUnwrapMesh->Attributes()->PrimaryUV(); FDynamicMeshUVOverlay* DestOverlay = Mesh.Attributes()->GetUVLayer(UVLayerIndex); UVUnwrapMeshUtil::UpdateOverlayFromOverlay(*SourceOverlay, *DestOverlay, false, ChangedVids, ChangedConnectivityTids); }, false)
191 Вызывает NotifyAppliedPreviewDeferredEditCompleted(this, ChangedVids, FastRenderUpdateTids, GetAppliedUpdateAttributeFlags())
```

<a id="sym-183362"></a>

## UUVEditorToolMeshInput::UpdateAppliedPreviewFromUnwrapPreview::__anon056eb9ae0202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 184 · function

```
UUVEditorToolMeshInput::UpdateAppliedPreviewFromUnwrapPreview::__anon056eb9ae0202(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 184–189

```
183 Захват лямбды — [this, SourceUnwrapMesh, ChangedVids, ChangedConnectivityTids]
185 Объявляет — const FDynamicMeshUVOverlay* SourceOverlay = SourceUnwrapMesh->Attributes()->PrimaryUV();
186 Объявляет — FDynamicMeshUVOverlay* DestOverlay = Mesh.Attributes()->GetUVLayer(UVLayerIndex);
188 Вызывает UVUnwrapMeshUtil::UpdateOverlayFromOverlay(*SourceOverlay, *DestOverlay, false, ChangedVids, ChangedConnectivityTids)
```

<a id="sym-183363"></a>

## UUVEditorToolMeshInput::UpdateUnwrapPreviewFromAppliedPreview

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 194 · function

```
void UUVEditorToolMeshInput::UpdateUnwrapPreviewFromAppliedPreview(const TArray<int32> * ChangedElementIDs,const TArray<int32> * ChangedConnectivityTids,const TArray<int32> * FastRenderUpdateTids)
```

AST · строки 194–216

```
197 Объявляет — using namespace UVEditorToolMeshInputLocals;
200 Объявляет — const FDynamicMeshUVOverlay* SourceOverlay = AppliedPreview->PreviewMesh->GetMesh()->Attributes()->GetUVLayer(UVLayerIndex);
201 Вызывает UnwrapPreview->PreviewMesh->DeferredEditMesh([this, SourceOverlay, ChangedElementIDs, ChangedConnectivityTids](FDynamicMesh3& Mesh) { UVUnwrapMeshUtil::UpdateUVUnwrapMesh(*SourceOverlay, Mesh, UVToVertPosition, ChangedElementIDs, ChangedConnectivityTids); // Also copy the actual overlay FDynamicMeshUVOverlay* DestOverlay = Mesh.Attributes()->PrimaryUV(); UVUnwrapMeshUtil::UpdateOverlayFromOverlay(*SourceOverlay, *DestOverlay, false, ChangedElementIDs, ChangedConnectivityTids); }, false)
210 Вызывает NotifyUnwrapPreviewDeferredEditCompleted(this, ChangedElementIDs, ChangedConnectivityTids, FastRenderUpdateTids, GetUnwrapUpdateAttributeFlags())
212 Если (WireframeDisplay)
214   Вызывает WireframeDisplay->NotifyMeshChanged()
```

<a id="sym-183364"></a>

## UUVEditorToolMeshInput::UpdateUnwrapPreviewFromAppliedPreview::__anon056eb9ae0302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 202 · function

```
UUVEditorToolMeshInput::UpdateUnwrapPreviewFromAppliedPreview::__anon056eb9ae0302(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 202–208

```
201 Захват лямбды — [this, SourceOverlay, ChangedElementIDs, ChangedConnectivityTids]
203 Вызывает UVUnwrapMeshUtil::UpdateUVUnwrapMesh(*SourceOverlay, Mesh, UVToVertPosition, ChangedElementIDs, ChangedConnectivityTids)
206 Объявляет — FDynamicMeshUVOverlay* DestOverlay = Mesh.Attributes()->PrimaryUV();
207 Вызывает UVUnwrapMeshUtil::UpdateOverlayFromOverlay(*SourceOverlay, *DestOverlay, false, ChangedElementIDs, ChangedConnectivityTids)
```

<a id="sym-183365"></a>

## UUVEditorToolMeshInput::UpdateCanonicalFromPreviews

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 218 · function

```
void UUVEditorToolMeshInput::UpdateCanonicalFromPreviews(const TArray<int32> * ChangedVids,const TArray<int32> * ChangedConnectivityTids,bool bBroadcast)
```

AST · строки 218–233

```
222 Вызывает UVUnwrapMeshUtil::UpdateUVUnwrapMesh(*UnwrapPreview->PreviewMesh->GetMesh(), *UnwrapCanonical, ChangedVids, ChangedConnectivityTids)
225 Объявляет — const FDynamicMeshUVOverlay* SourceOverlay = AppliedPreview->PreviewMesh->GetMesh()->Attributes()->GetUVLayer(UVLayerIndex);
226 Объявляет — FDynamicMeshUVOverlay* DestOverlay = AppliedCanonical->Attributes()->GetUVLayer(UVLayerIndex);
227 Вызывает UVUnwrapMeshUtil::UpdateOverlayFromOverlay(*SourceOverlay, *DestOverlay, true, ChangedVids, ChangedConnectivityTids)
229 Если (bBroadcast)
231   Вызывает OnCanonicalModified.Broadcast(this, FCanonicalModifiedInfo())
```

<a id="sym-183366"></a>

## UUVEditorToolMeshInput::UpdatePreviewsFromCanonical

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 235 · function

```
void UUVEditorToolMeshInput::UpdatePreviewsFromCanonical(const TArray<int32> * ChangedVids,const TArray<int32> * ChangedConnectivityTids,const TArray<int32> * FastRenderUpdateTids)
```

AST · строки 235–259

```
237 Объявляет — using namespace UVEditorToolMeshInputLocals;
240 Вызывает UnwrapPreview->PreviewMesh->DeferredEditMesh([this, ChangedVids, ChangedConnectivityTids](FDynamicMesh3& Mesh) { UVUnwrapMeshUtil::UpdateUVUnwrapMesh(*UnwrapCanonical, Mesh, ChangedVids, ChangedConnectivityTids); }, false)
244 Вызывает NotifyUnwrapPreviewDeferredEditCompleted(this, ChangedVids, ChangedConnectivityTids, FastRenderUpdateTids, GetUnwrapUpdateAttributeFlags())
246 Если (WireframeDisplay)
248   Вызывает WireframeDisplay->NotifyMeshChanged()
252 Вызывает AppliedPreview->PreviewMesh->DeferredEditMesh([this, ChangedVids, ChangedConnectivityTids](FDynamicMesh3& Mesh) { const FDynamicMeshUVOverlay* SourceOverlay = AppliedCanonical->Attributes()->GetUVLayer(UVLayerIndex); FDynamicMeshUVOverlay* DestOverlay = Mesh.Attributes()->GetUVLayer(UVLayerIndex); UVUnwrapMeshUtil::UpdateOverlayFromOverlay(*SourceOverlay, *DestOverlay, true, ChangedVids, ChangedConnectivityTids); }, false)
258 Вызывает NotifyAppliedPreviewDeferredEditCompleted(this, ChangedVids, FastRenderUpdateTids, GetAppliedUpdateAttributeFlags())
```

<a id="sym-183367"></a>

## UUVEditorToolMeshInput::UpdatePreviewsFromCanonical::__anon056eb9ae0402

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 241 · function

```
UUVEditorToolMeshInput::UpdatePreviewsFromCanonical::__anon056eb9ae0402(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 241–243

```
240 Захват лямбды — [this, ChangedVids, ChangedConnectivityTids]
242 Вызывает UVUnwrapMeshUtil::UpdateUVUnwrapMesh(*UnwrapCanonical, Mesh, ChangedVids, ChangedConnectivityTids)
```

<a id="sym-183368"></a>

## UUVEditorToolMeshInput::UpdatePreviewsFromCanonical::__anon056eb9ae0502

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 253 · function

```
UUVEditorToolMeshInput::UpdatePreviewsFromCanonical::__anon056eb9ae0502(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 253–257

```
252 Захват лямбды — [this, ChangedVids, ChangedConnectivityTids]
254 Объявляет — const FDynamicMeshUVOverlay* SourceOverlay = AppliedCanonical->Attributes()->GetUVLayer(UVLayerIndex);
255 Объявляет — FDynamicMeshUVOverlay* DestOverlay = Mesh.Attributes()->GetUVLayer(UVLayerIndex);
256 Вызывает UVUnwrapMeshUtil::UpdateOverlayFromOverlay(*SourceOverlay, *DestOverlay, true, ChangedVids, ChangedConnectivityTids)
```

<a id="sym-183369"></a>

## UUVEditorToolMeshInput::UpdateAllFromUnwrapPreview

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 261 · function

```
void UUVEditorToolMeshInput::UpdateAllFromUnwrapPreview(const TArray<int32> * ChangedVids,const TArray<int32> * ChangedConnectivityTids,const TArray<int32> * FastRenderUpdateTids,bool bBroadcast)
```

AST · строки 261–271

```
264 Вызывает UpdateAppliedPreviewFromUnwrapPreview(ChangedVids, ChangedConnectivityTids, FastRenderUpdateTids)
265 Вызывает UpdateCanonicalFromPreviews(ChangedVids, ChangedConnectivityTids, false)
267 Если (bBroadcast)
269   Вызывает OnCanonicalModified.Broadcast(this, FCanonicalModifiedInfo())
```

<a id="sym-183370"></a>

## UUVEditorToolMeshInput::UpdateAllFromUnwrapCanonical

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 273 · function

```
void UUVEditorToolMeshInput::UpdateAllFromUnwrapCanonical(const TArray<int32> * ChangedVids,const TArray<int32> * ChangedConnectivityTids,const TArray<int32> * FastRenderUpdateTids,bool bBroadcast)
```

AST · строки 273–288

```
278 Объявляет — FDynamicMeshUVOverlay* SourceOverlay = UnwrapCanonical->Attributes()->PrimaryUV();
279 Объявляет — FDynamicMeshUVOverlay* DestOverlay = AppliedCanonical->Attributes()->GetUVLayer(UVLayerIndex);
280 Вызывает UVUnwrapMeshUtil::UpdateOverlayFromOverlay(*SourceOverlay, *DestOverlay, false, ChangedVids, ChangedConnectivityTids)
282 Вызывает UpdatePreviewsFromCanonical(ChangedVids, ChangedConnectivityTids, FastRenderUpdateTids)
284 Если (bBroadcast)
286   Вызывает OnCanonicalModified.Broadcast(this, FCanonicalModifiedInfo())
```

<a id="sym-183371"></a>

## UUVEditorToolMeshInput::UpdateAllFromAppliedCanonical

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 290 · function

```
void UUVEditorToolMeshInput::UpdateAllFromAppliedCanonical(const TArray<int32> * ChangedElementIDs,const TArray<int32> * ChangedConnectivityTids,const TArray<int32> * FastRenderUpdateTids,bool bBroadcast)
```

AST · строки 290–304

```
295 Объявляет — const FDynamicMeshUVOverlay* SourceOverlay = AppliedCanonical->Attributes()->GetUVLayer(UVLayerIndex);
296 Вызывает UVUnwrapMeshUtil::UpdateUVUnwrapMesh(*SourceOverlay, *UnwrapCanonical, UVToVertPosition, ChangedElementIDs, ChangedConnectivityTids)
298 Вызывает UpdatePreviewsFromCanonical(ChangedElementIDs, ChangedConnectivityTids, FastRenderUpdateTids)
300 Если (bBroadcast)
302   Вызывает OnCanonicalModified.Broadcast(this, FCanonicalModifiedInfo())
```

<a id="sym-183372"></a>

## UUVEditorToolMeshInput::UpdateAllFromAppliedPreview

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 306 · function

```
void UUVEditorToolMeshInput::UpdateAllFromAppliedPreview(const TArray<int32> * ChangedElementIDs,const TArray<int32> * ChangedConnectivityTids,const TArray<int32> * FastRenderUpdateTids,bool bBroadcast)
```

AST · строки 306–317

```
310 Вызывает UpdateUnwrapPreviewFromAppliedPreview(ChangedElementIDs, ChangedConnectivityTids, FastRenderUpdateTids)
311 Вызывает UpdateCanonicalFromPreviews(ChangedElementIDs, ChangedConnectivityTids, false)
313 Если (bBroadcast)
315   Вызывает OnCanonicalModified.Broadcast(this, FCanonicalModifiedInfo())
```

<a id="sym-183373"></a>

## UUVEditorToolMeshInput::UpdateFromCanonicalUnwrapUsingMeshChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 319 · function

```
void UUVEditorToolMeshInput::UpdateFromCanonicalUnwrapUsingMeshChange(const FDynamicMeshChange & UnwrapCanonicalMeshChange,bool bBroadcast)
```

AST · строки 319–352

```
329 Объявляет — TArray<int32> ChangedTids;
330 Вызывает UnwrapCanonicalMeshChange.GetSavedTriangleList(ChangedTids, true)
331 Объявляет — TSet<int32> ChangedTidSet(ChangedTids);
333 Вызывает ChangedTids.Reset()
334 Вызывает UnwrapCanonicalMeshChange.GetSavedTriangleList(ChangedTids, false)
335 Вызывает ChangedTidSet.Append(ChangedTids)
337 Записывает в ChangedTids значение ChangedTidSet.Array()
339 Объявляет — TArray<int32> ChangedVids;
340 Вызывает TriangleToVertexIDs(UnwrapCanonical.Get(), ChangedTids, ChangedVids)
342 Объявляет — TSet<int32> RenderUpdateTidsSet;
343 Вызывает VertexToTriangleOneRing(UnwrapCanonical.Get(), ChangedVids, RenderUpdateTidsSet)
344 Объявляет — TArray<int32> RenderUpdateTids = RenderUpdateTidsSet.Array();
346 Вызывает UpdateAllFromUnwrapCanonical(&ChangedVids, &ChangedTids, &RenderUpdateTids, false)
348 Если (bBroadcast)
350   Вызывает OnCanonicalModified.Broadcast(this, FCanonicalModifiedInfo())
```

<a id="sym-183374"></a>

## UUVEditorToolMeshInput::UnwrapVidToAppliedVid

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 354 · function

```
int32 UUVEditorToolMeshInput::UnwrapVidToAppliedVid(int32 UnwrapVid)
```

AST · строки 354–358

```
356 Объявляет — const FDynamicMeshUVOverlay* CanonicalOverlay = AppliedCanonical->Attributes()->GetUVLayer(UVLayerIndex);
357 Возвращает CanonicalOverlay->GetParentVertex(UnwrapVid)
```

<a id="sym-183375"></a>

## UUVEditorToolMeshInput::AppliedVidToUnwrapVids

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 360 · function

```
void UUVEditorToolMeshInput::AppliedVidToUnwrapVids(int32 AppliedVid,TArray<int32> & UnwrapVidsOut)
```

AST · строки 360–364

```
362 Объявляет — const FDynamicMeshUVOverlay* CanonicalOverlay = AppliedCanonical->Attributes()->GetUVLayer(UVLayerIndex);
363 Вызывает CanonicalOverlay->GetVertexElements(AppliedVid, UnwrapVidsOut)
```

<a id="sym-183376"></a>

## UUVEditorToolMeshInput::GetUnwrapUpdateAttributeFlags

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 366 · function

```
EMeshRenderAttributeFlags UUVEditorToolMeshInput::GetUnwrapUpdateAttributeFlags() const
```

AST · строки 366–376

```
368 Если (bEnableTriangleVertexColors)
370   Возвращает EMeshRenderAttributeFlags::Positions | EMeshRenderAttributeFlags::VertexUVs | EMeshRenderAttributeFlags::VertexColors
372 Иначе
374   Возвращает EMeshRenderAttributeFlags::Positions | EMeshRenderAttributeFlags::VertexUVs
```

<a id="sym-183377"></a>

## UUVEditorToolMeshInput::GetAppliedUpdateAttributeFlags

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/ToolTargets/UVEditorToolMeshInput.cpp, строка 378 · function

```
EMeshRenderAttributeFlags UUVEditorToolMeshInput::GetAppliedUpdateAttributeFlags() const
```

AST · строки 378–381

```
380 Возвращает EMeshRenderAttributeFlags::VertexUVs
```

<a id="sym-183378"></a>

## UVEditorBrushSelectToolLocals::UpdateSelections

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 30 · function

```
void UVEditorBrushSelectToolLocals::UpdateSelections(TArray<UUVToolSelectionAPI::FUVToolSelection> & Selections,TSet<int32> Tids,UUVEditorToolMeshInput * Target,bool bSubtract)
```

AST · строки 30–67

```
33 Если (Tids.IsEmpty())
35   Завершает вызов без значения
38 Объявляет — int32 ExistingSelectionIndex = Selections.IndexOfByPredicate([Target](const UUVToolSelectionAPI::FUVToolSelection& ExistingSelection) { return ExistingSelection.Target == Target; });
43 Если (ExistingSelectionIndex >= 0)
45   Объявляет — UUVToolSelectionAPI::FUVToolSelection& ExistingSelection = Selections[ExistingSelectionIndex];
46   Если (bSubtract)
48     Записывает в ExistingSelection.SelectedIDs значение ExistingSelection.SelectedIDs.Difference(Tids)
49     Если (ExistingSelection.SelectedIDs.IsEmpty())
51       Вызывает Selections.RemoveAtSwap(ExistingSelectionIndex)
54   Иначе
56     Вызывает ExistingSelection.SelectedIDs.Append(Tids)
60 Иначе
60   Если (!bSubtract)
62     Объявляет — UUVToolSelectionAPI::FUVToolSelection& NewSelection = Selections.Emplace_GetRef();
63     Записывает в NewSelection.Target значение Target
64     Записывает в NewSelection.Type значение UUVToolSelectionAPI::FUVToolSelection::EType::Triangle
65     Записывает в NewSelection.SelectedIDs значение Tids
```

<a id="sym-183379"></a>

## UVEditorBrushSelectToolLocals::UpdateSelections::__anon7090856e0102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 39 · function

```
UVEditorBrushSelectToolLocals::UpdateSelections::__anon7090856e0102(const UUVToolSelectionAPI::FUVToolSelection& ExistingSelection)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [Target]
40 Возвращает ExistingSelection.Target == Target
```

<a id="sym-183380"></a>

## UUVEditorBrushSelectTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 70 · function

```
void UUVEditorBrushSelectTool::Setup()
```

AST · строки 70–317

```
72 Объявляет — using namespace UVEditorBrushSelectToolLocals;
73 Объявляет — using namespace UE::Geometry;
75 Вызывает Super::Setup()
77 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Brush Select Tool"))
80 Записывает в Settings значение NewObject<UUVEditorBrushSelectToolProperties>(this)
81 Вызывает Settings->RestoreProperties(this)
82 Вызывает AddToolPropertySource(Settings)
84 Объявляет — UContextObjectStore* ContextStore = GetToolManager()->GetContextObjectStore();
85 Записывает в EmitChangeAPI значение ContextStore->FindContext<UUVToolEmitChangeAPI>()
86 Записывает в SelectionAPI значение ContextStore->FindContext<UUVToolSelectionAPI>()
87 Записывает в LivePreviewAPI значение ContextStore->FindContext<UUVToolLivePreviewAPI>()
89 Если (!ensure(SelectionAPI))
91   Вызывает GetToolManager()->DeactivateTool(EToolSide::Mouse, EToolShutdownType::Completed)
94 Записывает в SelectionMechanic значение SelectionAPI->GetSelectionMechanic()
96 Объявляет — UUVToolSelectionAPI::FHighlightOptions HighlightOptions;
97 Записывает в HighlightOptions.bAutoUpdateUnwrap значение true
98 Записывает в HighlightOptions.bAutoUpdateApplied значение true
99 Вызывает SelectionAPI->SetHighlightOptions(HighlightOptions)
100 Вызывает SelectionAPI->SetHighlightVisible(true, true)
103 Объявляет — ULocalClickDragInputBehavior* UnwrapClickDragBehavior = NewObject<ULocalClickDragInputBehavior>();
104 Вызывает UnwrapClickDragBehavior->Initialize()
107 Вызывает UnwrapClickDragBehavior->Modifiers.RegisterModifier(-1, FInputDeviceState::IsShiftKeyDown)
108 Вызывает UnwrapClickDragBehavior->Modifiers.RegisterModifier(-2, FInputDeviceState::IsCtrlKeyDown)
109 Записывает в UnwrapClickDragBehavior->CanBeginClickDragFunc значение [](const FInputDeviceRay&) { // Accept all hits return FInputRayHit(0.0); }
114 Записывает в UnwrapClickDragBehavior->OnClickPressFunc значение [this, UnwrapClickDragBehavior](const FInputDeviceRay& DragPos) { SelectionAPI->BeginChange(); if (Settings->bClearSelectionOnEachDrag && !bShiftToggle && !bCtrlToggle) { ClearSelections(); } bCurrentStrokeIsSubtracting = bCtrlToggle && !bShiftToggle; // See TODO in header file //bCurrentStrokeIsInverting = bCtrlToggle && bShiftToggle; UnwrapClickDragBehavior->OnClickDragFunc(DragPos); bHaveInteracted = true; }
128 Записывает в UnwrapClickDragBehavior->OnClickDragFunc значение [this](const FInputDeviceRay& DragPos) { bool bIntersects; FVector3d IntersectionPoint; GizmoMath::RayPlaneIntersectionPoint(FVector::Zero(), FVector::ZAxisVector, DragPos.WorldRay.Origin, DragPos.WorldRay.Direction, bIntersects, IntersectionPoint); PendingUnwrapHits.Add(FVector2d(IntersectionPoint)); UpdateViewportStateFromHoverOrDragEvent(/*bFromUnwrap*/ true, /*bIsEndEvent*/ false, /*bDragging*/ true); // Hover behaviors are terminated during drag, so update hover UnwrapBrushIndicator->Update(Settings->UnwrapBrushRadius * FUVEditorUXSettings::UVMeshScalingFactor, IntersectionPoint, FVector::ZAxisVector, /*Falloff*/ 0.0f, /*Strength*/ 1.0f); }
140 Записывает в UnwrapClickDragBehavior->OnClickReleaseFunc значение [this, UnwrapClickDragBehavior](const FInputDeviceRay&) { SelectionAPI->EndChangeAndEmitIfModified(true); UnwrapClickDragBehavior->OnTerminateFunc(); }
145 Записывает в UnwrapClickDragBehavior->OnTerminateFunc значение [this]() { PendingUnwrapHits.Reset(); UpdateViewportStateFromHoverOrDragEvent(/*bFromUnwrap*/ true, /*bIsEndEvent*/ true, /*bDragging*/ true); }
150 Вызывает AddInputBehavior(UnwrapClickDragBehavior)
152 Объявляет — ULocalMouseHoverBehavior* UnwrapHoverBehavior = NewObject<ULocalMouseHoverBehavior>();
153 Вызывает UnwrapHoverBehavior->Initialize()
154 Записывает в UnwrapHoverBehavior->BeginHitTestFunc значение [](const FInputDeviceRay& DragPos) { // Accept all hits return FInputRayHit(0.0); }
158 Записывает в UnwrapHoverBehavior->OnBeginHoverFunc значение [this, UnwrapHoverBehavior](const FInputDeviceRay& DragPos) { UnwrapHoverBehavior->OnUpdateHover(DragPos); }
162 Записывает в UnwrapHoverBehavior->OnUpdateHoverFunc значение [this](const FInputDeviceRay& DragPos) { bool bIntersects; FVector3d IntersectionPoint; GizmoMath::RayPlaneIntersectionPoint(FVector::Zero(), FVector::ZAxisVector, DragPos.WorldRay.Origin, DragPos.WorldRay.Direction, bIntersects, IntersectionPoint); UpdateViewportStateFromHoverOrDragEvent(/*bFromUnwrap*/ true, /*bIsEndEvent*/ false, /*bDragging*/ false); UnwrapBrushIndicator->Update(Settings->UnwrapBrushRadius * FUVEditorUXSettings::UVMeshScalingFactor, IntersectionPoint, FVector::ZAxisVector, /*Falloff*/ 0.0f, /*Strength*/ 1.0f); // Should always be true, actually, since we're shooting a ray down into the plane. But might // as well return this bool so that if something is incorrectly set up, we end hover. return bIntersects; }
176 Записывает в UnwrapHoverBehavior->OnEndHoverFunc значение [this]() { UpdateViewportStateFromHoverOrDragEvent(/*bFromUnwrap*/ true, /*bIsEndEvent*/ true, /*bDragging*/ false); }
180 Вызывает UnwrapHoverBehavior->Modifiers.RegisterModifier(ShiftModifierID, FInputDeviceState::IsShiftKeyDown)
181 Вызывает UnwrapHoverBehavior->Modifiers.RegisterModifier(CtrlModifierID, FInputDeviceState::IsCtrlKeyDown)
182 Объявляет — auto UpdateModifiers = [this](int ModifierID, bool bIsOn) { if (ModifierID == ShiftModifierID) { bShiftToggle = bIsOn; } else if (ModifierID == CtrlModifierID) { bCtrlToggle = bIsOn; } };
193 Записывает в UnwrapHoverBehavior->OnUpdateModifierStateFunc значение UpdateModifiers
194 Вызывает AddInputBehavior(UnwrapHoverBehavior)
196 Объявляет — ULocalClickDragInputBehavior* LivePreviewClickDragBehavior = NewObject<ULocalClickDragInputBehavior>();
197 Вызывает LivePreviewClickDragBehavior->Initialize()
200 Вызывает LivePreviewClickDragBehavior->Modifiers.RegisterModifier(-1, FInputDeviceState::IsShiftKeyDown)
201 Вызывает LivePreviewClickDragBehavior->Modifiers.RegisterModifier(-2, FInputDeviceState::IsCtrlKeyDown)
202 Записывает в LivePreviewClickDragBehavior->CanBeginClickDragFunc значение [this](const FInputDeviceRay& DragPos) { UUVEditorMeshSelectionMechanic::FRaycastResult HitResult; if (SelectionMechanic.IsValid() && SelectionMechanic->RaycastCanonicals(DragPos.WorldRay, false, false, HitResult)) { return FInputRayHit(DragPos.WorldRay.GetParameter(HitResult.HitPosition)); } return FInputRayHit(); }
211 Записывает в LivePreviewClickDragBehavior->OnClickPressFunc значение [this, LivePreviewClickDragBehavior](const FInputDeviceRay& DragPos) { SelectionAPI->BeginChange(); if (Settings->bClearSelectionOnEachDrag && !bShiftToggle && !bCtrlToggle) { ClearSelections(); } bCurrentStrokeIsSubtracting = bCtrlToggle && !bShiftToggle; // See TODO in header //bCurrentStrokeIsInverting = bCtrlToggle && bShiftToggle; LivePreviewClickDragBehavior->OnClickDragFunc(DragPos); bHaveInteracted = true; }
225 Записывает в LivePreviewClickDragBehavior->OnClickDragFunc значение [this](const FInputDeviceRay& DragPos) { UUVEditorMeshSelectionMechanic::FRaycastResult HitResult; if (SelectionMechanic.IsValid() && SelectionMechanic->RaycastCanonicals(DragPos.WorldRay, false, false, HitResult)) { PendingLivePreviewHits.Add(HitResult); FVector3d Normal = Targets[HitResult.AssetID]->AppliedCanonical->GetTriNormal(HitResult.Tid); UpdateViewportStateFromHoverOrDragEvent(/*bFromUnwrap*/ false, /*bIsEndEvent*/ false, /*bDragging*/ true); // Hover behaviors are terminated during drag, so update hover LivePreviewBrushIndicator->Update(Settings->LivePreviewBrushRadius, HitResult.HitPosition, Normal, /*Falloff*/ 0.0f, /*Strength*/ 1.0f); } }
239 Записывает в LivePreviewClickDragBehavior->OnClickReleaseFunc значение [this, LivePreviewClickDragBehavior](const FInputDeviceRay& DragPos) { SelectionAPI->EndChangeAndEmitIfModified(true); LivePreviewClickDragBehavior->OnTerminateFunc(); }
244 Записывает в LivePreviewClickDragBehavior->OnTerminateFunc значение [this]() { PendingLivePreviewHits.Reset(); UpdateViewportStateFromHoverOrDragEvent(/*bFromUnwrap*/ false, /*bIsEndEvent*/ true, /*bDragging*/ true); }
250 Объявляет — ULocalMouseHoverBehavior* LivePreviewHoverBehavior = NewObject<ULocalMouseHoverBehavior>();
251 Вызывает LivePreviewHoverBehavior->Initialize()
252 Записывает в LivePreviewHoverBehavior->BeginHitTestFunc значение [this](const FInputDeviceRay& DragPos) { UUVEditorMeshSelectionMechanic::FRaycastResult HitResult; if (SelectionMechanic.IsValid() && SelectionMechanic->RaycastCanonicals(DragPos.WorldRay, false, false, HitResult)) { return FInputRayHit(DragPos.WorldRay.GetParameter(HitResult.HitPosition)); } return FInputRayHit(); }
261 Записывает в LivePreviewHoverBehavior->OnBeginHoverFunc значение [this, LivePreviewHoverBehavior](const FInputDeviceRay& DragPos) { LivePreviewHoverBehavior->OnUpdateHover(DragPos); }
265 Записывает в LivePreviewHoverBehavior->OnUpdateHoverFunc значение [this](const FInputDeviceRay& DragPos) { UUVEditorMeshSelectionMechanic::FRaycastResult HitResult; if (SelectionMechanic.IsValid() && SelectionMechanic->RaycastCanonicals(DragPos.WorldRay, false, false, HitResult)) { FVector3d Normal = Targets[HitResult.AssetID]->AppliedCanonical->GetTriNormal(HitResult.Tid); UpdateViewportStateFromHoverOrDragEvent(/*bFromUnwrap*/ false, /*bIsEndEvent*/ false, /*bDragging*/ false); LivePreviewBrushIndicator->Update(Settings->LivePreviewBrushRadius, HitResult.HitPosition, Normal, /*Falloff*/ 0.0f, /*Strength*/ 1.0f); return true; } return false; }
278 Записывает в LivePreviewHoverBehavior->OnEndHoverFunc значение [this]() { UpdateViewportStateFromHoverOrDragEvent(/*bFromUnwrap*/ false, /*bIsEndEvent*/ true, /*bDragging*/ false); }
282 Вызывает LivePreviewHoverBehavior->Modifiers.RegisterModifier(ShiftModifierID, FInputDeviceState::IsShiftKeyDown)
283 Вызывает LivePreviewHoverBehavior->Modifiers.RegisterModifier(CtrlModifierID, FInputDeviceState::IsCtrlKeyDown)
284 Записывает в LivePreviewHoverBehavior->OnUpdateModifierStateFunc значение UpdateModifiers
286 Если (LivePreviewAPI)
288   Записывает в LivePreviewInputRouter значение LivePreviewAPI->GetLivePreviewInputRouter()
289   Записывает в LivePreviewBehaviorSet значение NewObject<UInputBehaviorSet>()
290   Записывает в LivePreviewBehaviorSource значение NewObject<ULocalInputBehaviorSource>()
291   Записывает в LivePreviewBehaviorSource->GetInputBehaviorsFunc значение [this]() { return LivePreviewBehaviorSet; }
292   Вызывает LivePreviewBehaviorSet->Add(LivePreviewClickDragBehavior, this)
293   Вызывает LivePreviewBehaviorSet->Add(LivePreviewHoverBehavior, this)
295   Если (ensure(LivePreviewInputRouter.IsValid()))
297     Вызывает LivePreviewInputRouter->RegisterSource(LivePreviewBehaviorSource)
301   Объявляет — UInteractiveGizmoManager* LivePreviewGizmoManager = LivePreviewAPI->GetGizmoManager();
302   Если (ensure(LivePreviewGizmoManager))
304     Вызывает LivePreviewGizmoManager->RegisterGizmoType(BrushIndicatorGizmoType, NewObject<UBrushStampIndicatorBuilder>())
305     Записывает в LivePreviewBrushIndicator значение LivePreviewGizmoManager->CreateGizmo<UBrushStampIndicator>( BrushIndicatorGizmoType, FString(), this)
311 Вызывает GetToolManager()->GetPairedGizmoManager()->RegisterGizmoType(BrushIndicatorGizmoType, NewObject<UBrushStampIndicatorBuilder>())
312 Записывает в UnwrapBrushIndicator значение GetToolManager()->GetPairedGizmoManager()->CreateGizmo<UBrushStampIndicator>(BrushIndicatorGizmoType, FString(), this)
314 Вызывает GetToolManager()->DisplayMessage(LOCTEXT("StatusBarMessage", "Shift adds to selection, Ctrl subtracts, both together toggle. [ and ] change brush size."), EToolMessageLevel::UserNotification)
```

<a id="sym-183381"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e0202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 110 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e0202(const FInputDeviceRay&)
```

Лямбда AST · строки 110–113

```
109 Захват лямбды — []
112 Возвращает FInputRayHit(0.0)
```

<a id="sym-183382"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e0302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 115 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e0302(const FInputDeviceRay& DragPos)
```

Лямбда AST · строки 115–127

```
114 Захват лямбды — [this, UnwrapClickDragBehavior]
116 Вызывает SelectionAPI->BeginChange()
117 Если (Settings->bClearSelectionOnEachDrag && !bShiftToggle && !bCtrlToggle)
119   Вызывает ClearSelections()
121 Записывает в bCurrentStrokeIsSubtracting значение bCtrlToggle && !bShiftToggle
125 Вызывает UnwrapClickDragBehavior->OnClickDragFunc(DragPos)
126 Записывает в bHaveInteracted значение true
```

<a id="sym-183383"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e0402

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 129 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e0402(const FInputDeviceRay& DragPos)
```

Лямбда AST · строки 129–139

```
128 Захват лямбды — [this]
130 Объявляет — bool bIntersects;
131 Объявляет — FVector3d IntersectionPoint;
132 Вызывает GizmoMath::RayPlaneIntersectionPoint(FVector::Zero(), FVector::ZAxisVector, DragPos.WorldRay.Origin, DragPos.WorldRay.Direction, bIntersects, IntersectionPoint)
134 Вызывает PendingUnwrapHits.Add(FVector2d(IntersectionPoint))
135 Вызывает UpdateViewportStateFromHoverOrDragEvent(/*bFromUnwrap*/ true, /*bIsEndEvent*/ false, /*bDragging*/ true)
137 Вызывает UnwrapBrushIndicator->Update(Settings->UnwrapBrushRadius * FUVEditorUXSettings::UVMeshScalingFactor, IntersectionPoint, FVector::ZAxisVector, /*Falloff*/ 0.0f, /*Strength*/ 1.0f)
```

<a id="sym-183384"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e0502

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 141 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e0502(const FInputDeviceRay&)
```

Лямбда AST · строки 141–144

```
140 Захват лямбды — [this, UnwrapClickDragBehavior]
142 Вызывает SelectionAPI->EndChangeAndEmitIfModified(true)
143 Вызывает UnwrapClickDragBehavior->OnTerminateFunc()
```

<a id="sym-183385"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e0602

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 146 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e0602()
```

Лямбда AST · строки 146–149

```
145 Захват лямбды — [this]
147 Вызывает PendingUnwrapHits.Reset()
148 Вызывает UpdateViewportStateFromHoverOrDragEvent(/*bFromUnwrap*/ true, /*bIsEndEvent*/ true, /*bDragging*/ true)
```

<a id="sym-183386"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e0702

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 154 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e0702(const FInputDeviceRay& DragPos)
```

Лямбда AST · строки 154–157

```
154 Захват лямбды — []
156 Возвращает FInputRayHit(0.0)
```

<a id="sym-183387"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e0802

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 159 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e0802(const FInputDeviceRay& DragPos)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [this, UnwrapHoverBehavior]
160 Вызывает UnwrapHoverBehavior->OnUpdateHover(DragPos)
```

<a id="sym-183388"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e0902

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 163 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e0902(const FInputDeviceRay& DragPos)
```

Лямбда AST · строки 163–175

```
162 Захват лямбды — [this]
164 Объявляет — bool bIntersects;
165 Объявляет — FVector3d IntersectionPoint;
166 Вызывает GizmoMath::RayPlaneIntersectionPoint(FVector::Zero(), FVector::ZAxisVector, DragPos.WorldRay.Origin, DragPos.WorldRay.Direction, bIntersects, IntersectionPoint)
168 Вызывает UpdateViewportStateFromHoverOrDragEvent(/*bFromUnwrap*/ true, /*bIsEndEvent*/ false, /*bDragging*/ false)
169 Вызывает UnwrapBrushIndicator->Update(Settings->UnwrapBrushRadius * FUVEditorUXSettings::UVMeshScalingFactor, IntersectionPoint, FVector::ZAxisVector, /*Falloff*/ 0.0f, /*Strength*/ 1.0f)
174 Возвращает bIntersects
```

<a id="sym-183389"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e0a02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 177 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e0a02()
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — [this]
178 Вызывает UpdateViewportStateFromHoverOrDragEvent(/*bFromUnwrap*/ true, /*bIsEndEvent*/ true, /*bDragging*/ false)
```

<a id="sym-183390"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e0b02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 183 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e0b02(int ModifierID, bool bIsOn)
```

Лямбда AST · строки 183–192

```
182 Захват лямбды — [this]
184 Если (ModifierID == ShiftModifierID)
186   Записывает в bShiftToggle значение bIsOn
188 Иначе
188   Если (ModifierID == CtrlModifierID)
190     Записывает в bCtrlToggle значение bIsOn
```

<a id="sym-183391"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e0c02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 203 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e0c02(const FInputDeviceRay& DragPos)
```

Лямбда AST · строки 203–210

```
202 Захват лямбды — [this]
204 Объявляет — UUVEditorMeshSelectionMechanic::FRaycastResult HitResult;
205 Если (SelectionMechanic.IsValid() && SelectionMechanic->RaycastCanonicals(DragPos.WorldRay, false, false, HitResult))
207   Возвращает FInputRayHit(DragPos.WorldRay.GetParameter(HitResult.HitPosition))
209 Возвращает FInputRayHit()
```

<a id="sym-183392"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e0d02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 212 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e0d02(const FInputDeviceRay& DragPos)
```

Лямбда AST · строки 212–224

```
211 Захват лямбды — [this, LivePreviewClickDragBehavior]
213 Вызывает SelectionAPI->BeginChange()
214 Если (Settings->bClearSelectionOnEachDrag && !bShiftToggle && !bCtrlToggle)
216   Вызывает ClearSelections()
218 Записывает в bCurrentStrokeIsSubtracting значение bCtrlToggle && !bShiftToggle
222 Вызывает LivePreviewClickDragBehavior->OnClickDragFunc(DragPos)
223 Записывает в bHaveInteracted значение true
```

<a id="sym-183393"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e0e02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 226 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e0e02(const FInputDeviceRay& DragPos)
```

Лямбда AST · строки 226–238

```
225 Захват лямбды — [this]
227 Объявляет — UUVEditorMeshSelectionMechanic::FRaycastResult HitResult;
228 Если (SelectionMechanic.IsValid() && SelectionMechanic->RaycastCanonicals(DragPos.WorldRay, false, false, HitResult))
230   Вызывает PendingLivePreviewHits.Add(HitResult)
232   Объявляет — FVector3d Normal = Targets[HitResult.AssetID]->AppliedCanonical->GetTriNormal(HitResult.Tid);
233   Вызывает UpdateViewportStateFromHoverOrDragEvent(/*bFromUnwrap*/ false, /*bIsEndEvent*/ false, /*bDragging*/ true)
235   Вызывает LivePreviewBrushIndicator->Update(Settings->LivePreviewBrushRadius, HitResult.HitPosition, Normal, /*Falloff*/ 0.0f, /*Strength*/ 1.0f)
```

<a id="sym-183394"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e0f02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 240 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e0f02(const FInputDeviceRay& DragPos)
```

Лямбда AST · строки 240–243

```
239 Захват лямбды — [this, LivePreviewClickDragBehavior]
241 Вызывает SelectionAPI->EndChangeAndEmitIfModified(true)
242 Вызывает LivePreviewClickDragBehavior->OnTerminateFunc()
```

<a id="sym-183395"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e1002

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 245 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e1002()
```

Лямбда AST · строки 245–248

```
244 Захват лямбды — [this]
246 Вызывает PendingLivePreviewHits.Reset()
247 Вызывает UpdateViewportStateFromHoverOrDragEvent(/*bFromUnwrap*/ false, /*bIsEndEvent*/ true, /*bDragging*/ true)
```

<a id="sym-183396"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e1102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 253 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e1102(const FInputDeviceRay& DragPos)
```

Лямбда AST · строки 253–260

```
252 Захват лямбды — [this]
254 Объявляет — UUVEditorMeshSelectionMechanic::FRaycastResult HitResult;
255 Если (SelectionMechanic.IsValid() && SelectionMechanic->RaycastCanonicals(DragPos.WorldRay, false, false, HitResult))
257   Возвращает FInputRayHit(DragPos.WorldRay.GetParameter(HitResult.HitPosition))
259 Возвращает FInputRayHit()
```

<a id="sym-183397"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e1202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 262 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e1202(const FInputDeviceRay& DragPos)
```

Лямбда AST · строки 262–264

```
261 Захват лямбды — [this, LivePreviewHoverBehavior]
263 Вызывает LivePreviewHoverBehavior->OnUpdateHover(DragPos)
```

<a id="sym-183398"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e1302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 266 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e1302(const FInputDeviceRay& DragPos)
```

Лямбда AST · строки 266–277

```
265 Захват лямбды — [this]
267 Объявляет — UUVEditorMeshSelectionMechanic::FRaycastResult HitResult;
268 Если (SelectionMechanic.IsValid() && SelectionMechanic->RaycastCanonicals(DragPos.WorldRay, false, false, HitResult))
270   Объявляет — FVector3d Normal = Targets[HitResult.AssetID]->AppliedCanonical->GetTriNormal(HitResult.Tid);
271   Вызывает UpdateViewportStateFromHoverOrDragEvent(/*bFromUnwrap*/ false, /*bIsEndEvent*/ false, /*bDragging*/ false)
272   Вызывает LivePreviewBrushIndicator->Update(Settings->LivePreviewBrushRadius, HitResult.HitPosition, Normal, /*Falloff*/ 0.0f, /*Strength*/ 1.0f)
274   Возвращает true
276 Возвращает false
```

<a id="sym-183399"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e1402

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 279 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e1402()
```

Лямбда AST · строки 279–281

```
278 Захват лямбды — [this]
280 Вызывает UpdateViewportStateFromHoverOrDragEvent(/*bFromUnwrap*/ false, /*bIsEndEvent*/ true, /*bDragging*/ false)
```

<a id="sym-183400"></a>

## UUVEditorBrushSelectTool::Setup::__anon7090856e1502

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 291 · function

```
UUVEditorBrushSelectTool::Setup::__anon7090856e1502()
```

Лямбда AST · строки 291–291

```
291 Захват лямбды — [this]
291 Возвращает LivePreviewBehaviorSet
```

<a id="sym-183401"></a>

## UUVEditorBrushSelectTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 319 · function

```
void UUVEditorBrushSelectTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 319–360

```
321 Объявляет — using namespace UVEditorBrushSelectToolLocals;
323 Если (LivePreviewInputRouter.IsValid())
327   Вызывает LivePreviewInputRouter->DeregisterSource(LivePreviewBehaviorSource)
330 Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyGizmo(UnwrapBrushIndicator)
331 Вызывает GetToolManager()->GetPairedGizmoManager()->DeregisterGizmoType(BrushIndicatorGizmoType)
332 Записывает в UnwrapBrushIndicator значение nullptr
334 Если (LivePreviewAPI)
336   Если (UInteractiveGizmoManager* LivePreviewGizmoManager = LivePreviewAPI->GetGizmoManager())
338     Вызывает LivePreviewGizmoManager->DestroyGizmo(LivePreviewBrushIndicator)
339     Вызывает LivePreviewGizmoManager->DeregisterGizmoType(BrushIndicatorGizmoType)
342 Записывает в LivePreviewBrushIndicator значение nullptr
344 Вызывает ProcessPendingUnwrapHits()
345 Вызывает ProcessPendingLivePreviewHits()
346 Вызывает SelectionAPI->EndChangeAndEmitIfModified(true)
348 Вызывает LivePreviewBehaviorSet->RemoveAll()
349 Записывает в LivePreviewBehaviorSet значение nullptr
350 Записывает в LivePreviewBehaviorSource значение nullptr
352 Вызывает Settings->SaveProperties(this)
353 Записывает в Settings значение nullptr
355 Записывает в SelectionAPI значение nullptr
356 Записывает в EmitChangeAPI значение nullptr
357 Записывает в LivePreviewAPI значение nullptr
359 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-183402"></a>

## UUVEditorBrushSelectTool::Render

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 362 · function

```
void UUVEditorBrushSelectTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 362–364

```
363 Пустое тело функции.
```

<a id="sym-183403"></a>

## UUVEditorBrushSelectTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 366 · function

```
void UUVEditorBrushSelectTool::OnTick(float DeltaTime)
```

AST · строки 366–370

```
368 Вызывает ProcessPendingUnwrapHits()
369 Вызывает ProcessPendingLivePreviewHits()
```

<a id="sym-183404"></a>

## UUVEditorBrushSelectTool::ClearSelections

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 372 · function

```
void UUVEditorBrushSelectTool::ClearSelections(bool bBroadcastAndEmit)
```

AST · строки 372–384

```
374 Если (bBroadcastAndEmit)
376   Вызывает EmitChangeAPI->BeginUndoTransaction(LOCTEXT("ClearSelectionTransaction", "Clear Selection"))
378 Вызывает SelectionAPI->ClearUnsetElementAppliedMeshSelections(bBroadcastAndEmit, bBroadcastAndEmit)
379 Вызывает SelectionAPI->ClearSelections(bBroadcastAndEmit, bBroadcastAndEmit)
380 Если (bBroadcastAndEmit)
382   Вызывает EmitChangeAPI->EndUndoTransaction()
```

<a id="sym-183405"></a>

## UUVEditorBrushSelectTool::ProcessPendingUnwrapHits

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 386 · function

```
void UUVEditorBrushSelectTool::ProcessPendingUnwrapHits()
```

AST · строки 386–420

```
388 Объявляет — using namespace UE::Geometry;
389 Объявляет — using namespace UVEditorBrushSelectToolLocals;
391 Если (!SelectionMechanic.IsValid() || PendingUnwrapHits.IsEmpty())
393   Завершает вызов без значения
396 Объявляет — TArray<FUVToolSelection> SelectionsToSet = SelectionAPI->GetSelections();
398 Перебор — for (const FVector2d& WorldHitPoint : PendingUnwrapHits)
400   Перебор — for (FUVToolSelection& Selection : SelectionMechanic->GetAllCanonicalTrianglesInUnwrapRadius( WorldHitPoint, Settings->UnwrapBrushRadius * FUVEditorUXSettings::UVMeshScalingFactor))
403     Если (Settings->bExpandToIslands)
405       Объявляет — TArray<int32> ExpandedTids;
406       Вызывает FMeshConnectedComponents::GrowToConnectedTriangles( Selection.Target->UnwrapCanonical.Get(), Selection.SelectedIDs.Array(), ExpandedTids, &TempROIBuffer)
409       Вызывает Selection.SelectedIDs.Append(ExpandedTids)
412     Вызывает UpdateSelections(SelectionsToSet, Selection.SelectedIDs, Selection.Target.Get(), bCurrentStrokeIsSubtracting)
417 Вызывает SelectionAPI->SetSelections(SelectionsToSet, false, false)
419 Вызывает PendingUnwrapHits.Reset()
```

<a id="sym-183406"></a>

## UUVEditorBrushSelectTool::ProcessPendingLivePreviewHits

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 422 · function

```
void UUVEditorBrushSelectTool::ProcessPendingLivePreviewHits()
```

AST · строки 422–488

```
424 Объявляет — using namespace UE::Geometry;
425 Объявляет — using namespace UVEditorBrushSelectToolLocals;
427 Если (!SelectionMechanic.IsValid() || PendingLivePreviewHits.IsEmpty())
429   Завершает вызов без значения
432 Объявляет — TArray<FUVToolSelection> SelectionsToSet = SelectionAPI->GetSelections();
433 Объявляет — TArray<FUVToolSelection> UnsetSelectionsToSet = SelectionAPI->GetUnsetElementAppliedMeshSelections();
435 Перебор — for (const UUVEditorMeshSelectionMechanic::FRaycastResult& Hit : PendingLivePreviewHits)
437   Объявляет — const FDynamicMesh3* Mesh = Targets[Hit.AssetID]->AppliedCanonical.Get();
438   Объявляет — const FDynamicMeshUVOverlay* UVOverlay = Mesh->Attributes()->GetUVLayer(Targets[Hit.AssetID]->UVLayerIndex);
440   Если (Mesh->IsTriangle(Hit.Tid))
442     Объявляет — double RadiusSquared = Settings->LivePreviewBrushRadius * Settings->LivePreviewBrushRadius;
444     Объявляет — TFunction<bool(int32, int32)> GrowPredicate = [Mesh, &Hit, RadiusSquared](int t1, int t2) { return (Mesh->GetTriCentroid(t2) - Hit.HitPosition).SquaredLength() <= RadiusSquared; };
448     Если (Settings->bExpandToIslands)
450       Записывает в GrowPredicate значение [Mesh, UVOverlay, &Hit, RadiusSquared](int t1, int t2) { int32 Edge = Mesh->FindEdgeFromTriPair(t1, t2); return !UVOverlay->IsSeamEdge(Edge) || (Mesh->GetTriCentroid(t2) - Hit.HitPosition).SquaredLength() <= RadiusSquared; }
458     Объявляет — TArray<int32> StartSet { Hit.Tid };
459     Объявляет — TSet<int32> GrownAppliedTids;
460     Вызывает FMeshConnectedComponents::GrowToConnectedTriangles(Mesh, StartSet, GrownAppliedTids, &TempROIBuffer, GrowPredicate)
462     Объявляет — const FDynamicMesh3* UnwrapMesh = Targets[Hit.AssetID]->UnwrapCanonical.Get();
463     Объявляет — TSet<int32> UnwrapTids;
464     Объявляет — TSet<int32> UnsetTids;
465     Перебор — for (int32 Tid : GrownAppliedTids)
467       Если (UnwrapMesh->IsTriangle(Tid))
469         Вызывает UnwrapTids.Add(Tid)
471       Иначе
473         Вызывает UnsetTids.Add(Tid)
477     Вызывает UpdateSelections(SelectionsToSet, UnwrapTids, Targets[Hit.AssetID], bCurrentStrokeIsSubtracting)
479     Вызывает UpdateSelections(UnsetSelectionsToSet, UnsetTids, Targets[Hit.AssetID], bCurrentStrokeIsSubtracting)
484 Вызывает SelectionAPI->SetSelections(SelectionsToSet, false, false)
485 Вызывает SelectionAPI->SetUnsetElementAppliedMeshSelections(UnsetSelectionsToSet, false, false)
487 Вызывает PendingLivePreviewHits.Reset()
```

<a id="sym-183407"></a>

## UUVEditorBrushSelectTool::ProcessPendingLivePreviewHits::__anon7090856e1602

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 445 · function

```
UUVEditorBrushSelectTool::ProcessPendingLivePreviewHits::__anon7090856e1602(int t1, int t2)
```

Лямбда AST · строки 445–447

```
444 Захват лямбды — [Mesh, &Hit, RadiusSquared]
446 Возвращает (Mesh->GetTriCentroid(t2) - Hit.HitPosition).SquaredLength() <= RadiusSquared
```

<a id="sym-183408"></a>

## UUVEditorBrushSelectTool::ProcessPendingLivePreviewHits::__anon7090856e1702

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 451 · function

```
UUVEditorBrushSelectTool::ProcessPendingLivePreviewHits::__anon7090856e1702(int t1, int t2)
```

Лямбда AST · строки 451–455

```
450 Захват лямбды — [Mesh, UVOverlay, &Hit, RadiusSquared]
452 Объявляет — int32 Edge = Mesh->FindEdgeFromTriPair(t1, t2);
453 Возвращает !UVOverlay->IsSeamEdge(Edge) || (Mesh->GetTriCentroid(t2) - Hit.HitPosition).SquaredLength() <= RadiusSquared
```

<a id="sym-183409"></a>

## UUVEditorBrushSelectTool::RegisterActions

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 490 · function

```
void UUVEditorBrushSelectTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 490–511

```
492 Объявляет — int32 ActionID = (int32)EStandardToolActions::BaseClientDefinedActionID + 1;
498 Вызывает ActionSet.RegisterAction(this, ActionID++, TEXT("IncreaseRadius"), LOCTEXT("IncreaseRadius", "Increase Radius"), LOCTEXT("IncreaseRadiusTooltip", "Increase Brush Radius"), EModifierKey::None, EKeys::RightBracket, [this]() { IncreaseBrushRadiusAction(); })
505 Вызывает ActionSet.RegisterAction(this, ActionID++, TEXT("DecreaseRadius"), LOCTEXT("DecreaseRadius", "Decrease Radius"), LOCTEXT("DecreaseRadiusTooltip", "Decrease Brush Radius"), EModifierKey::None, EKeys::LeftBracket, [this]() { DecreaseBrushRadiusAction(); })
```

<a id="sym-183410"></a>

## UUVEditorBrushSelectTool::RegisterActions::__anon7090856e1802

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 503 · function

```
UUVEditorBrushSelectTool::RegisterActions::__anon7090856e1802()
```

Лямбда AST · строки 503–503

```
503 Захват лямбды — [this]
503 Вызывает IncreaseBrushRadiusAction()
```

<a id="sym-183411"></a>

## UUVEditorBrushSelectTool::RegisterActions::__anon7090856e1902

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 510 · function

```
UUVEditorBrushSelectTool::RegisterActions::__anon7090856e1902()
```

Лямбда AST · строки 510–510

```
510 Захват лямбды — [this]
510 Вызывает DecreaseBrushRadiusAction()
```

<a id="sym-183412"></a>

## UUVEditorBrushSelectTool::UpdateViewportStateFromHoverOrDragEvent

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 517 · function

```
void UUVEditorBrushSelectTool::UpdateViewportStateFromHoverOrDragEvent(bool bFromUnwrap,bool bIsEndEvent,bool bDragging)
```

AST · строки 517–569

```
519 Если (!bIsEndEvent)
523   Записывает в bHoveringUnwrap значение bFromUnwrap
524   Записывает в bHoveringLivePreview значение !bFromUnwrap
525   Если (bDragging)
527     Записывает в bDraggingUnwrap значение bFromUnwrap
528     Записывает в bDraggingLivePreview значение !bFromUnwrap
535 Иначе
535   Если (bDragging)
537     Если (bFromUnwrap)
539       Записывает в bDraggingUnwrap значение false
540       Записывает в bHoveringUnwrap значение false
542     Иначе
544       Записывает в bDraggingLivePreview значение false
545       Записывает в bHoveringLivePreview значение false
548   Иначе
550     Если (bFromUnwrap)
552       Записывает в bHoveringUnwrap значение bDraggingUnwrap
554     Иначе
556       Записывает в bHoveringLivePreview значение bDraggingLivePreview
561 Если (UnwrapBrushIndicator)
563   Записывает в UnwrapBrushIndicator->bVisible значение bHoveringUnwrap
565 Если (LivePreviewBrushIndicator)
567   Записывает в LivePreviewBrushIndicator->bVisible значение bHoveringLivePreview
```

<a id="sym-183413"></a>

## UUVEditorBrushSelectTool::IncreaseBrushRadiusAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 573 · function

```
void UUVEditorBrushSelectTool::IncreaseBrushRadiusAction()
```

AST · строки 573–587

```
575 Объявляет — using namespace UVEditorBrushSelectToolLocals;
577 Если (bHoveringLivePreview)
579   Записывает в Settings->LivePreviewBrushRadius значение Settings->LivePreviewBrushRadius <= 0 ? MinLivePreviewBrushRadius : Settings->LivePreviewBrushRadius * 2
582 Если (bHoveringUnwrap)
584   Записывает в Settings->UnwrapBrushRadius значение Settings->UnwrapBrushRadius <= 0 ? MinUnwrapBrushRadius : Settings->UnwrapBrushRadius * 2
```

<a id="sym-183414"></a>

## UUVEditorBrushSelectTool::DecreaseBrushRadiusAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 588 · function

```
void UUVEditorBrushSelectTool::DecreaseBrushRadiusAction()
```

AST · строки 588–602

```
590 Объявляет — using namespace UVEditorBrushSelectToolLocals;
592 Если (bHoveringLivePreview)
594   Записывает в Settings->LivePreviewBrushRadius значение Settings->LivePreviewBrushRadius < MinLivePreviewBrushRadius + KINDA_SMALL_NUMBER ? 0.0 : Settings->LivePreviewBrushRadius / 2
597 Если (bHoveringUnwrap)
599   Записывает в Settings->UnwrapBrushRadius значение Settings->UnwrapBrushRadius < MinUnwrapBrushRadius + KINDA_SMALL_NUMBER ? 0.0 : Settings->UnwrapBrushRadius / 2
```

<a id="sym-183415"></a>

## UUVEditorBrushSelectTool::CanCurrentlyNestedCancel

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 604 · function

```
bool UUVEditorBrushSelectTool::CanCurrentlyNestedCancel()
```

AST · строки 604–608

```
606 Возвращает bHaveInteracted && (SelectionAPI->HaveSelections() || SelectionAPI->HaveUnsetElementAppliedMeshSelections())
```

<a id="sym-183416"></a>

## UUVEditorBrushSelectTool::ExecuteNestedCancelCommand

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorBrushSelectTool.cpp, строка 610 · function

```
bool UUVEditorBrushSelectTool::ExecuteNestedCancelCommand()
```

AST · строки 610–618

```
612 Если (CanCurrentlyNestedCancel())
614   Вызывает ClearSelections(true)
615   Возвращает true
617 Возвращает false
```

<a id="sym-183417"></a>

## UUVEditorChannelEditLocals::DeleteChannel

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 32 · function

```
void UUVEditorChannelEditLocals::DeleteChannel(UUVEditorToolMeshInput * Target,int32 DeletedUVChannelIndex,UUVToolAssetAndChannelAPI * AssetAndChannelAPI,bool bClearInstead)
```

AST · строки 32–61

```
35 Объявляет — FDynamicMeshUVEditor DynamicMeshUVEditor(Target->AppliedCanonical.Get(), DeletedUVChannelIndex, false);
37 Объявляет — int32 NewChannelIndex = DeletedUVChannelIndex;
38 Если (bClearInstead)
40   Вызывает DynamicMeshUVEditor.SetPerTriangleUVs(0.0, nullptr)
42 Иначе
44   Записывает в NewChannelIndex значение DynamicMeshUVEditor.RemoveUVLayer()
47 Если (NewChannelIndex != Target->UVLayerIndex)
50   Вызывает AssetAndChannelAPI->NotifyOfAssetChannelCountChange(Target->AssetID)
51   Объявляет — TArray<int32> ChannelPerAsset = AssetAndChannelAPI->GetCurrentChannelVisibility();
52   Записывает в ChannelPerAsset[Target->AssetID] значение NewChannelIndex
53   Вызывает AssetAndChannelAPI->RequestChannelVisibilityChange(ChannelPerAsset, false)
55 Иначе
59   Вызывает Target->UpdateAllFromAppliedCanonical()
```

<a id="sym-183418"></a>

## UUVEditorChannelEditLocals::FInputObjectUVChannelAdd::FInputObjectUVChannelAdd

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 66 · function

```
UUVEditorChannelEditLocals::FInputObjectUVChannelAdd::FInputObjectUVChannelAdd(TObjectPtr<UUVEditorToolMeshInput> & TargetIn,int32 AddedUVChannelIndexIn)
```

AST · строки 66–70

```
67 Инициализирует — : Target(TargetIn) , AddedUVChannelIndex(AddedUVChannelIndexIn)
69 Пустое тело функции.
```

<a id="sym-183419"></a>

## UUVEditorChannelEditLocals::FInputObjectUVChannelAdd::Apply

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 72 · function

```
void UUVEditorChannelEditLocals::FInputObjectUVChannelAdd::Apply(UObject * Object)
```

AST · строки 72–93

```
74 Объявляет — UInteractiveToolManager* InteractiveToolManager = Cast<UUVEditorChannelEditTool>(Object)->GetToolManager();
75 Если (!ensure(InteractiveToolManager))
77   Завершает вызов без значения
79 Объявляет — UUVToolAssetAndChannelAPI* AssetAndChannelAPI = InteractiveToolManager->GetContextObjectStore()->FindContext<UUVToolAssetAndChannelAPI>();
81 Объявляет — FDynamicMeshUVEditor DynamicMeshUVEditor(Target->AppliedCanonical.Get(), AddedUVChannelIndex-1, false);
82 Объявляет — int32 NewChannelIndex = DynamicMeshUVEditor.AddUVLayer();
83 Вызывает check(NewChannelIndex == AddedUVChannelIndex)
85 Если (NewChannelIndex != -1)
87   Вызывает Target->AppliedPreview->PreviewMesh->UpdatePreview(Target->AppliedCanonical.Get())
89   Вызывает AssetAndChannelAPI->NotifyOfAssetChannelCountChange(Target->AssetID)
90   Вызывает Target->OnCanonicalModified.Broadcast(Target.Get(), UUVEditorToolMeshInput::FCanonicalModifiedInfo())
```

<a id="sym-183420"></a>

## UUVEditorChannelEditLocals::FInputObjectUVChannelAdd::Revert

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 95 · function

```
void UUVEditorChannelEditLocals::FInputObjectUVChannelAdd::Revert(UObject * Object)
```

AST · строки 95–109

```
97 Объявляет — UInteractiveToolManager* InteractiveToolManager = Cast<UUVEditorChannelEditTool>(Object)->GetToolManager();
98 Если (!ensure(InteractiveToolManager))
100   Завершает вызов без значения
102 Объявляет — UUVToolAssetAndChannelAPI* AssetAndChannelAPI = InteractiveToolManager->GetContextObjectStore()->FindContext<UUVToolAssetAndChannelAPI>();
104 Объявляет — FDynamicMeshUVEditor DynamicMeshUVEditor(Target->AppliedCanonical.Get(), AddedUVChannelIndex, false);
105 Объявляет — int32 NewChannelIndex = DynamicMeshUVEditor.RemoveUVLayer();
106 Вызывает Target->AppliedPreview->PreviewMesh->UpdatePreview(Target->AppliedCanonical.Get())
107 Вызывает AssetAndChannelAPI->NotifyOfAssetChannelCountChange(Target->AssetID)
108 Вызывает Target->OnCanonicalModified.Broadcast(Target.Get(), UUVEditorToolMeshInput::FCanonicalModifiedInfo())
```

<a id="sym-183421"></a>

## UUVEditorChannelEditLocals::FInputObjectUVChannelAdd::HasExpired

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 111 · function

```
bool UUVEditorChannelEditLocals::FInputObjectUVChannelAdd::HasExpired(UObject * Object) const
```

AST · строки 111–114

```
113 Возвращает !(Target.IsValid() && Target->IsValid())
```

<a id="sym-183422"></a>

## UUVEditorChannelEditLocals::FInputObjectUVChannelAdd::ToString

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 116 · function

```
FString UUVEditorChannelEditLocals::FInputObjectUVChannelAdd::ToString() const
```

Возвращает результат TEXT с аргументами "UVEditorModeLocals::FInputObjectUVChannelAdd". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает TEXT("UVEditorModeLocals::FInputObjectUVChannelAdd")
```

<a id="sym-183423"></a>

## UUVEditorChannelEditLocals::FInputObjectUVChannelCopy::FInputObjectUVChannelCopy

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 129 · function

```
UUVEditorChannelEditLocals::FInputObjectUVChannelCopy::FInputObjectUVChannelCopy(const TObjectPtr<UUVEditorToolMeshInput> & TargetIn,int32 SourceUVChannelIndexIn,int32 TargetUVChannelIndexIn,const FDynamicMeshUVOverlay & OriginalUVChannelIn)
```

AST · строки 129–136

```
131 Инициализирует — : Target(TargetIn) , SourceUVChannelIndex(SourceUVChannelIndexIn) , TargetUVChannelIndex(TargetUVChannelIndexIn) , OriginalUVChannel(OriginalUVChannelIn)
135 Пустое тело функции.
```

<a id="sym-183424"></a>

## UUVEditorChannelEditLocals::FInputObjectUVChannelCopy::Apply

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 138 · function

```
void UUVEditorChannelEditLocals::FInputObjectUVChannelCopy::Apply(UObject * Object)
```

AST · строки 138–149

```
140 Объявляет — UInteractiveToolManager* InteractiveToolManager = Cast<UUVEditorChannelEditTool>(Object)->GetToolManager();
141 Если (!ensure(InteractiveToolManager))
143   Завершает вызов без значения
146 Объявляет — FDynamicMeshUVEditor DynamicMeshUVEditor(Target->AppliedCanonical.Get(), TargetUVChannelIndex, false);
147 Вызывает DynamicMeshUVEditor.CopyUVLayer(Target->AppliedCanonical->Attributes()->GetUVLayer(SourceUVChannelIndex))
148 Вызывает Target->UpdateAllFromAppliedCanonical()
```

<a id="sym-183425"></a>

## UUVEditorChannelEditLocals::FInputObjectUVChannelCopy::Revert

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 151 · function

```
void UUVEditorChannelEditLocals::FInputObjectUVChannelCopy::Revert(UObject * Object)
```

AST · строки 151–162

```
153 Объявляет — UInteractiveToolManager* InteractiveToolManager = Cast<UUVEditorChannelEditTool>(Object)->GetToolManager();
154 Если (!ensure(InteractiveToolManager))
156   Завершает вызов без значения
159 Объявляет — FDynamicMeshUVEditor DynamicMeshUVEditor(Target->AppliedCanonical.Get(), TargetUVChannelIndex, false);
160 Вызывает DynamicMeshUVEditor.CopyUVLayer(&OriginalUVChannel)
161 Вызывает Target->UpdateAllFromAppliedCanonical()
```

<a id="sym-183426"></a>

## UUVEditorChannelEditLocals::FInputObjectUVChannelCopy::HasExpired

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 164 · function

```
bool UUVEditorChannelEditLocals::FInputObjectUVChannelCopy::HasExpired(UObject * Object) const
```

AST · строки 164–167

```
166 Возвращает !(Target.IsValid() && Target->IsValid())
```

<a id="sym-183427"></a>

## UUVEditorChannelEditLocals::FInputObjectUVChannelCopy::ToString

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 169 · function

```
FString UUVEditorChannelEditLocals::FInputObjectUVChannelCopy::ToString() const
```

Возвращает результат TEXT с аргументами "UVEditorModeLocals::FInputObjectUVChannelCopy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает TEXT("UVEditorModeLocals::FInputObjectUVChannelCopy")
```

<a id="sym-183428"></a>

## UUVEditorChannelEditLocals::FInputObjectUVChannelDelete::FInputObjectUVChannelDelete

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 184 · function

```
UUVEditorChannelEditLocals::FInputObjectUVChannelDelete::FInputObjectUVChannelDelete(const TObjectPtr<UUVEditorToolMeshInput> & TargetIn,int32 DeletedUVChannelIndexIn,const FDynamicMeshUVOverlay & OriginalUVChannelIn,bool bClearedInsteadIn)
```

AST · строки 184–191

```
186 Инициализирует — : Target(TargetIn) , DeletedUVChannelIndex(DeletedUVChannelIndexIn) , OriginalUVChannel(OriginalUVChannelIn) , bClearedInstead(bClearedInsteadIn)
190 Пустое тело функции.
```

<a id="sym-183429"></a>

## UUVEditorChannelEditLocals::FInputObjectUVChannelDelete::Apply

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 193 · function

```
void UUVEditorChannelEditLocals::FInputObjectUVChannelDelete::Apply(UObject * Object)
```

AST · строки 193–203

```
195 Объявляет — UInteractiveToolManager* InteractiveToolManager = Cast<UUVEditorChannelEditTool>(Object)->GetToolManager();
196 Если (!ensure(InteractiveToolManager))
198   Завершает вызов без значения
200 Объявляет — UUVToolAssetAndChannelAPI* AssetAndChannelAPI = InteractiveToolManager->GetContextObjectStore()->FindContext<UUVToolAssetAndChannelAPI>();
202 Вызывает DeleteChannel(Target.Get(), DeletedUVChannelIndex, AssetAndChannelAPI, bClearedInstead)
```

<a id="sym-183430"></a>

## UUVEditorChannelEditLocals::FInputObjectUVChannelDelete::Revert

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 205 · function

```
void UUVEditorChannelEditLocals::FInputObjectUVChannelDelete::Revert(UObject * Object)
```

AST · строки 205–245

```
207 Объявляет — UInteractiveToolManager* InteractiveToolManager = Cast<UUVEditorChannelEditTool>(Object)->GetToolManager();
208 Если (!ensure(InteractiveToolManager))
210   Завершает вызов без значения
212 Объявляет — UUVToolAssetAndChannelAPI* AssetAndChannelAPI = InteractiveToolManager->GetContextObjectStore()->FindContext<UUVToolAssetAndChannelAPI>();
214 Объявляет — FDynamicMeshUVEditor DynamicMeshUVEditor(Target->AppliedCanonical.Get(), 0, false);
215 Если (!bClearedInstead)
217   Объявляет — int32 NewChannelIndex = DynamicMeshUVEditor.AddUVLayer();
221   Цикл — for (int32 ChannelIndex = NewChannelIndex; ChannelIndex > DeletedUVChannelIndex; --ChannelIndex)
223     Вызывает DynamicMeshUVEditor.SwitchActiveLayer(ChannelIndex)
224     Вызывает DynamicMeshUVEditor.CopyUVLayer(Target->AppliedCanonical->Attributes()->GetUVLayer(ChannelIndex - 1))
229 Вызывает DynamicMeshUVEditor.SwitchActiveLayer(DeletedUVChannelIndex)
230 Вызывает DynamicMeshUVEditor.CopyUVLayer(&OriginalUVChannel)
232 Если (DeletedUVChannelIndex != Target->UVLayerIndex)
235   Вызывает AssetAndChannelAPI->NotifyOfAssetChannelCountChange(Target->AssetID)
236   Объявляет — TArray<int32> ChannelPerAsset = AssetAndChannelAPI->GetCurrentChannelVisibility();
237   Записывает в ChannelPerAsset[Target->AssetID] значение DeletedUVChannelIndex
238   Вызывает AssetAndChannelAPI->RequestChannelVisibilityChange(ChannelPerAsset, false)
240 Иначе
243   Вызывает Target->UpdateAllFromAppliedCanonical()
```

<a id="sym-183431"></a>

## UUVEditorChannelEditLocals::FInputObjectUVChannelDelete::HasExpired

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 247 · function

```
bool UUVEditorChannelEditLocals::FInputObjectUVChannelDelete::HasExpired(UObject * Object) const
```

AST · строки 247–250

```
249 Возвращает !(Target.IsValid() && Target->IsValid())
```

<a id="sym-183432"></a>

## UUVEditorChannelEditLocals::FInputObjectUVChannelDelete::ToString

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 252 · function

```
FString UUVEditorChannelEditLocals::FInputObjectUVChannelDelete::ToString() const
```

Возвращает результат TEXT с аргументами "UVEditorModeLocals::FInputObjectUVChannelDelete". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает TEXT("UVEditorModeLocals::FInputObjectUVChannelDelete")
```

<a id="sym-183433"></a>

## UUVEditorChannelEditToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 267 · function

```
bool UUVEditorChannelEditToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 267–270

```
269 Возвращает Targets && Targets->Num() > 0
```

<a id="sym-183434"></a>

## UUVEditorChannelEditToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 272 · function

```
UInteractiveTool * UUVEditorChannelEditToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 272–278

```
274 Объявляет — UUVEditorChannelEditTool* NewTool = NewObject<UUVEditorChannelEditTool>(SceneState.ToolManager);
275 Вызывает NewTool->SetTargets(*Targets)
277 Возвращает NewTool
```

<a id="sym-183435"></a>

## UUVEditorChannelEditTargetProperties::Initialize

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 280 · function

```
void UUVEditorChannelEditTargetProperties::Initialize(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn,bool bInitializeSelection)
```

AST · строки 280–304

```
284 Вызывает UVAssetNames.Reset(TargetsIn.Num())
285 Вызывает NumUVChannelsPerAsset.Reset(TargetsIn.Num())
287 Цикл — for (int i = 0; i < TargetsIn.Num(); ++i)
289   Вызывает UVAssetNames.Add(UE::ToolTarget::GetHumanReadableName(TargetsIn[i]->SourceTarget))
291   Объявляет — int32 NumUVChannels = TargetsIn[i]->AppliedCanonical->HasAttributes() ? TargetsIn[i]->AppliedCanonical->Attributes()->NumUVLayers() : 0;
294   Вызывает NumUVChannelsPerAsset.Add(NumUVChannels)
297 Если (bInitializeSelection)
299   Записывает в Asset значение UVAssetNames[0]
300   Вызывает GetUVChannelNames()
301   Записывает в TargetChannel значение UVChannelNames.Num() > 0 ? UVChannelNames[0] : TEXT("")
302   Записывает в ReferenceChannel значение UVChannelNames.Num() > 0 ? UVChannelNames[0] : TEXT("")
```

<a id="sym-183436"></a>

## UUVEditorChannelEditTargetProperties::GetAssetNames

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 306 · function

```
const TArray<FString> & UUVEditorChannelEditTargetProperties::GetAssetNames()
```

Границы Ctags · строки 306–309

```
308 Возвращает UVAssetNames
```

<a id="sym-183437"></a>

## UUVEditorChannelEditTargetProperties::GetUVChannelNames

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 311 · function

```
const TArray<FString> & UUVEditorChannelEditTargetProperties::GetUVChannelNames()
```

Границы Ctags · строки 311–331

```
313 Объявляет — int32 FoundAssetIndex = UVAssetNames.IndexOfByKey(Asset);
315 Если (FoundAssetIndex == INDEX_NONE)
317   Вызывает UVChannelNames.Reset()
318   Возвращает UVChannelNames
321 Если (UVChannelNames.Num() != NumUVChannelsPerAsset[FoundAssetIndex])
323   Вызывает UVChannelNames.Reset()
324   Цикл — for (int32 i = 0; i < NumUVChannelsPerAsset[FoundAssetIndex]; ++i)
326     Вызывает UVChannelNames.Add(FString::Printf(TEXT("UV%d"), i))
330 Возвращает UVChannelNames
```

<a id="sym-183438"></a>

## UUVEditorChannelEditTargetProperties::ValidateUVAssetSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 333 · function

```
bool UUVEditorChannelEditTargetProperties::ValidateUVAssetSelection(bool bUpdateIfInvalid)
```

AST · строки 333–345

```
335 Объявляет — int32 FoundIndex = UVAssetNames.IndexOfByKey(Asset);
336 Если (FoundIndex == INDEX_NONE)
338   Если (bUpdateIfInvalid)
340     Записывает в Asset значение (UVAssetNames.Num() > 0) ? UVAssetNames[0] : TEXT("")
342   Возвращает false
344 Возвращает true
```

<a id="sym-183439"></a>

## UUVEditorChannelEditTargetProperties::ValidateUVChannelSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 347 · function

```
bool UUVEditorChannelEditTargetProperties::ValidateUVChannelSelection(bool bUpdateIfInvalid)
```

AST · строки 347–384

```
349 Объявляет — bool bValid = ValidateUVAssetSelection(bUpdateIfInvalid);
351 Объявляет — int32 FoundAssetIndex = UVAssetNames.IndexOfByKey(Asset);
352 Если (FoundAssetIndex == INDEX_NONE)
354   Если (bUpdateIfInvalid)
356     Записывает в TargetChannel значение TEXT("")
357     Записывает в ReferenceChannel значение TEXT("")
359   Возвращает false
362 Объявляет — auto CheckAndUpdateChannel = [this, FoundAssetIndex, bUpdateIfInvalid](FString& UVChannel) { int32 FoundIndex = UVChannelNames.IndexOfByKey(UVChannel); if (FoundIndex >= NumUVChannelsPerAsset[FoundAssetIndex]) { FoundIndex = INDEX_NONE; } if (FoundIndex == INDEX_NONE) { if (bUpdateIfInvalid) { UVChannel = (NumUVChannelsPerAsset[FoundAssetIndex] > 0) ? UVChannelNames[0] : TEXT(""); } return false; } return true; };
381 Обновляет bValid операцией &= с CheckAndUpdateChannel(TargetChannel)
383 Возвращает bValid
```

<a id="sym-183440"></a>

## UUVEditorChannelEditTargetProperties::ValidateUVChannelSelection::__anond9f369ad0102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 363 · function

```
UUVEditorChannelEditTargetProperties::ValidateUVChannelSelection::__anond9f369ad0102(FString& UVChannel)
```

Лямбда AST · строки 363–379

```
362 Захват лямбды — [this, FoundAssetIndex, bUpdateIfInvalid]
364 Объявляет — int32 FoundIndex = UVChannelNames.IndexOfByKey(UVChannel);
365 Если (FoundIndex >= NumUVChannelsPerAsset[FoundAssetIndex])
367   Записывает в FoundIndex значение INDEX_NONE
370 Если (FoundIndex == INDEX_NONE)
372   Если (bUpdateIfInvalid)
374     Записывает в UVChannel значение (NumUVChannelsPerAsset[FoundAssetIndex] > 0) ? UVChannelNames[0] : TEXT("")
376   Возвращает false
378 Возвращает true
```

<a id="sym-183441"></a>

## UUVEditorChannelEditTargetProperties::GetSelectedAssetID

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 386 · function

```
int32 UUVEditorChannelEditTargetProperties::GetSelectedAssetID()
```

AST · строки 386–394

```
388 Объявляет — int32 FoundIndex = UVAssetNames.IndexOfByKey(Asset);
389 Если (FoundIndex == INDEX_NONE)
391   Возвращает INDEX_NONE
393 Возвращает FoundIndex
```

<a id="sym-183442"></a>

## UUVEditorChannelEditTargetProperties::GetSelectedChannelIndex

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 396 · function

```
int32 UUVEditorChannelEditTargetProperties::GetSelectedChannelIndex(bool bForceToZeroOnFailure,bool bUseReference)
```

AST · строки 396–412

```
398 Объявляет — int32 FoundAssetIndex = UVAssetNames.IndexOfByKey(Asset);
399 Если (FoundAssetIndex == INDEX_NONE)
401   Возвращает INDEX_NONE
404 Объявляет — FString UVChannel = bUseReference ? ReferenceChannel : TargetChannel;
406 Объявляет — int32 FoundUVIndex = UVChannelNames.IndexOfByKey(UVChannel);
407 Если (!ensure(FoundUVIndex < NumUVChannelsPerAsset[FoundAssetIndex]))
409   Возвращает INDEX_NONE
411 Возвращает FoundUVIndex
```

<a id="sym-183443"></a>

## UUVEditorChannelEditTargetProperties::SetUsageFlags

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 414 · function

```
void UUVEditorChannelEditTargetProperties::SetUsageFlags(EChannelEditToolAction Action)
```

AST · строки 414–438

```
415 Выбор ветви — switch (Action)
417   Ветка EChannelEditToolAction::Add
418     Записывает в bActionNeedsAsset значение true
419     Записывает в bActionNeedsReference значение false
420     Записывает в bActionNeedsTarget значение false
421     Выходит из ближайшего цикла или switch — break;
422   Ветка EChannelEditToolAction::Copy
423     Записывает в bActionNeedsAsset значение true
424     Записывает в bActionNeedsReference значение true
425     Записывает в bActionNeedsTarget значение true
426     Выходит из ближайшего цикла или switch — break;
427   Ветка EChannelEditToolAction::Delete
428     Записывает в bActionNeedsAsset значение true
429     Записывает в bActionNeedsReference значение false
430     Записывает в bActionNeedsTarget значение true
431     Выходит из ближайшего цикла или switch — break;
432   Ветка default
433     Записывает в bActionNeedsAsset значение false
434     Записывает в bActionNeedsReference значение false
435     Записывает в bActionNeedsTarget значение false
436     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-183444"></a>

## UUVEditorChannelEditToolActionPropertySet::Apply

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 445 · function

```
void UUVEditorChannelEditToolActionPropertySet::Apply()
```

AST · строки 445–453

```
447 Если (ParentTool.IsValid())
449   Вызывает PostAction(ParentTool->ActiveAction())
450   Завершает вызов без значения
452 Вызывает PostAction(EChannelEditToolAction::NoAction)
```

<a id="sym-183445"></a>

## UUVEditorChannelEditToolActionPropertySet::PostAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 456 · function

```
void UUVEditorChannelEditToolActionPropertySet::PostAction(EChannelEditToolAction Action)
```

AST · строки 456–462

```
458 Если (ParentTool.IsValid())
460   Вызывает ParentTool->RequestAction(Action)
```

<a id="sym-183446"></a>

## UUVEditorChannelEditTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 466 · function

```
void UUVEditorChannelEditTool::Setup()
```

AST · строки 466–521

```
468 Вызывает check(Targets.Num() > 0)
470 Записывает в ToolStartTimeAnalytics значение FDateTime::UtcNow()
472 Вызывает UInteractiveTool::Setup()
474 Записывает в EmitChangeAPI значение GetToolManager()->GetContextObjectStore()->FindContext<UUVToolEmitChangeAPI>()
476 Записывает в ActionSelectionProperties значение NewObject<UUVEditorChannelEditSettings>(this)
477 Вызывает ActionSelectionProperties->WatchProperty(ActionSelectionProperties->Action, [this](EChannelEditToolAction Action) { if (SourceChannelProperties) { SourceChannelProperties->SetUsageFlags(Action); NotifyOfPropertyChangeByTool(SourceChannelProperties); } })
484 Вызывает AddToolPropertySource(ActionSelectionProperties)
486 Записывает в SourceChannelProperties значение NewObject<UUVEditorChannelEditTargetProperties>(this)
487 Вызывает SourceChannelProperties->Initialize(Targets,true)
488 Вызывает SourceChannelProperties->WatchProperty(SourceChannelProperties->Asset, [this](FString UVAsset) {ApplyVisbleChannelChange(); })
489 Вызывает SourceChannelProperties->WatchProperty(SourceChannelProperties->TargetChannel, [this](FString UVChannel) {ApplyVisbleChannelChange(); })
492 Вызывает AddToolPropertySource(SourceChannelProperties)
494 Записывает в AddActionProperties значение NewObject<UUVEditorChannelEditAddProperties>(this)
495 Вызывает AddToolPropertySource(AddActionProperties)
497 Записывает в CopyActionProperties значение NewObject<UUVEditorChannelEditCopyProperties>(this)
498 Вызывает AddToolPropertySource(CopyActionProperties)
500 Записывает в DeleteActionProperties значение NewObject<UUVEditorChannelEditDeleteProperties>(this)
501 Вызывает AddToolPropertySource(DeleteActionProperties)
503 Записывает в ToolActions значение NewObject<UUVEditorChannelEditToolActionPropertySet>(this)
504 Вызывает ToolActions->Initialize(this)
505 Вызывает AddToolPropertySource(ToolActions)
507 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "UV Channel Edit"))
508 Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnStartUVChannelEditTool", "Add, copy or delete UV channels"), EToolMessageLevel::UserNotification)
511 Цикл — for (int32 i = 0; i < Targets.Num(); ++i)
513   Вызывает Targets[i]->OnCanonicalModified.AddWeakLambda(this, [this, i] (UUVEditorToolMeshInput* InputObject, const UUVEditorToolMeshInput::FCanonicalModifiedInfo&) { UpdateChannelSelectionProperties(i); })
520 Записывает в InputTargetAnalytics значение UVEditorAnalytics::CollectTargetAnalytics(Targets)
```

<a id="sym-183447"></a>

## UUVEditorChannelEditTool::Setup::__anond9f369ad0202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 477 · function

```
UUVEditorChannelEditTool::Setup::__anond9f369ad0202(EChannelEditToolAction Action)
```

Лямбда AST · строки 477–483

```
477 Захват лямбды — [this]
478 Если (SourceChannelProperties)
480   Вызывает SourceChannelProperties->SetUsageFlags(Action)
481   Вызывает NotifyOfPropertyChangeByTool(SourceChannelProperties)
```

<a id="sym-183448"></a>

## UUVEditorChannelEditTool::Setup::__anond9f369ad0302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 488 · function

```
UUVEditorChannelEditTool::Setup::__anond9f369ad0302(FString UVAsset)
```

Лямбда AST · строки 488–488

```
488 Захват лямбды — [this]
488 Вызывает ApplyVisbleChannelChange()
```

<a id="sym-183449"></a>

## UUVEditorChannelEditTool::Setup::__anond9f369ad0402

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 489 · function

```
UUVEditorChannelEditTool::Setup::__anond9f369ad0402(FString UVChannel)
```

Лямбда AST · строки 489–489

```
489 Захват лямбды — [this]
489 Вызывает ApplyVisbleChannelChange()
```

<a id="sym-183450"></a>

## UUVEditorChannelEditTool::Setup::__anond9f369ad0502

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 514 · function

```
UUVEditorChannelEditTool::Setup::__anond9f369ad0502(UUVEditorToolMeshInput* InputObject, const UUVEditorToolMeshInput::FCanonicalModifiedInfo&)
```

Лямбда AST · строки 514–516

```
513 Захват лямбды — [this, i]
515 Вызывает UpdateChannelSelectionProperties(i)
```

<a id="sym-183451"></a>

## UUVEditorChannelEditTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 523 · function

```
void UUVEditorChannelEditTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 523–534

```
525 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
527   Вызывает Target->OnCanonicalModified.RemoveAll(this)
530 Вызывает Targets.Empty()
533 Вызывает RecordAnalytics()
```

<a id="sym-183452"></a>

## UUVEditorChannelEditTool::UpdateChannelSelectionProperties

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 536 · function

```
void UUVEditorChannelEditTool::UpdateChannelSelectionProperties(int32 ChangingAsset)
```

AST · строки 536–550

```
538 Вызывает SourceChannelProperties->Initialize(Targets, false)
540 Объявляет — UUVToolAssetAndChannelAPI* AssetAndChannelAPI = GetToolManager()->GetContextObjectStore()->FindContext<UUVToolAssetAndChannelAPI>();
541 Если (AssetAndChannelAPI)
543   Записывает в ActiveChannel значение AssetAndChannelAPI->GetCurrentChannelVisibility()[ChangingAsset]
545   Записывает в SourceChannelProperties->Asset значение SourceChannelProperties->UVAssetNames[ChangingAsset]
546   Записывает в SourceChannelProperties->TargetChannel значение SourceChannelProperties->GetUVChannelNames()[ActiveChannel]
547   Вызывает SourceChannelProperties->ValidateUVChannelSelection(true)
548   Вызывает SourceChannelProperties->SilentUpdateWatched()
```

<a id="sym-183453"></a>

## UUVEditorChannelEditTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 552 · function

```
void UUVEditorChannelEditTool::OnTick(float DeltaTime)
```

AST · строки 552–586

```
554 Если (PendingAction != EChannelEditToolAction::NoAction)
556   Записывает в ActiveAsset значение SourceChannelProperties->GetSelectedAssetID()
557   Записывает в ActiveChannel значение SourceChannelProperties->GetSelectedChannelIndex(true, false)
558   Записывает в ReferenceChannel значение SourceChannelProperties->GetSelectedChannelIndex(true, true)
560   Выбор ветви — switch (PendingAction)
562     Ветка EChannelEditToolAction::Add
564       Вызывает AddChannel()
566       Выходит из ближайшего цикла или switch — break;
568     Ветка EChannelEditToolAction::Copy
570       Вызывает CopyChannel()
572       Выходит из ближайшего цикла или switch — break;
574     Ветка EChannelEditToolAction::Delete
576       Вызывает DeleteChannel()
578       Выходит из ближайшего цикла или switch — break;
580     Ветка default
581       Вызывает checkSlow(false)
584   Записывает в PendingAction значение EChannelEditToolAction::NoAction
```

<a id="sym-183454"></a>

## UUVEditorChannelEditTool::ApplyVisbleChannelChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 588 · function

```
void UUVEditorChannelEditTool::ApplyVisbleChannelChange()
```

AST · строки 588–603

```
590 Вызывает SourceChannelProperties->ValidateUVAssetSelection(true)
591 Вызывает SourceChannelProperties->ValidateUVChannelSelection(true)
593 Записывает в ActiveAsset значение SourceChannelProperties->GetSelectedAssetID()
594 Записывает в ActiveChannel значение SourceChannelProperties->GetSelectedChannelIndex(true, false)
596 Объявляет — UUVToolAssetAndChannelAPI* AssetAndChannelAPI = GetToolManager()->GetContextObjectStore()->FindContext<UUVToolAssetAndChannelAPI>();
597 Если (AssetAndChannelAPI)
599   Объявляет — TArray<int32> ChannelPerAsset = AssetAndChannelAPI->GetCurrentChannelVisibility();
600   Записывает в ChannelPerAsset[ActiveAsset] значение ActiveChannel
601   Вызывает AssetAndChannelAPI->RequestChannelVisibilityChange(ChannelPerAsset, true)
```

<a id="sym-183455"></a>

## UUVEditorChannelEditTool::OnPropertyModified

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 605 · function

```
void UUVEditorChannelEditTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 605–609

```
607 Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnStartUVChannelEditTool", "Add, copy or delete UV channels"), EToolMessageLevel::UserNotification)
```

<a id="sym-183456"></a>

## UUVEditorChannelEditTool::ActiveAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 611 · function

```
EChannelEditToolAction UUVEditorChannelEditTool::ActiveAction() const
```

AST · строки 611–618

```
613 Если (ActionSelectionProperties)
615   Возвращает ActionSelectionProperties->Action
617 Возвращает EChannelEditToolAction::NoAction
```

<a id="sym-183457"></a>

## UUVEditorChannelEditTool::RequestAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 620 · function

```
void UUVEditorChannelEditTool::RequestAction(EChannelEditToolAction ActionType)
```

Выполняет присваивание PendingAction из ActionType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 620–623

```
622 Записывает в PendingAction значение ActionType
```

<a id="sym-183458"></a>

## UUVEditorChannelEditTool::AddChannel

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 625 · function

```
void UUVEditorChannelEditTool::AddChannel()
```

AST · строки 625–658

```
627 Объявляет — UUVToolAssetAndChannelAPI* AssetAndChannelAPI = GetToolManager()->GetContextObjectStore()->FindContext<UUVToolAssetAndChannelAPI>();
628 Объявляет — FDynamicMeshUVEditor DynamicMeshUVEditor(Targets[ActiveAsset]->AppliedCanonical.Get(), ActiveChannel, false);
629 Объявляет — int32 NewChannelIndex = DynamicMeshUVEditor.AddUVLayer();
631 Если (NewChannelIndex != -1)
634   Объявляет — FActionHistoryItem Item;
635   Записывает в Item.ActionType значение EChannelEditToolAction::Add
636   Записывает в Item.FirstOperandIndex значение NewChannelIndex
637   Вызывает AnalyticsActionHistory.Add(Item)
639   Вызывает Targets[ActiveAsset]->AppliedPreview->PreviewMesh->UpdatePreview(Targets[ActiveAsset]->AppliedCanonical.Get())
641   Вызывает EmitChangeAPI->BeginUndoTransaction(UUVEditorChannelEditLocals::UVChannelAddTransactionName)
642   Вызывает EmitChangeAPI->EmitToolIndependentChange(this, MakeUnique<UUVEditorChannelEditLocals::FInputObjectUVChannelAdd>(Targets[ActiveAsset], NewChannelIndex), UUVEditorChannelEditLocals::UVChannelAddTransactionName)
646   Вызывает AssetAndChannelAPI->NotifyOfAssetChannelCountChange(ActiveAsset)
647   Объявляет — TArray<int32> ChannelPerAsset = AssetAndChannelAPI->GetCurrentChannelVisibility();
648   Записывает в ChannelPerAsset[ActiveAsset] значение NewChannelIndex
649   Вызывает AssetAndChannelAPI->RequestChannelVisibilityChange(ChannelPerAsset, true)
651   Вызывает EmitChangeAPI->EndUndoTransaction()
653   Вызывает SourceChannelProperties->Initialize(Targets, false)
654   Записывает в SourceChannelProperties->TargetChannel значение SourceChannelProperties->GetUVChannelNames()[NewChannelIndex]
657 Вызывает GetToolManager()->DisplayMessage(LOCTEXT("AddChannelNotification", "New UV Channel added."), EToolMessageLevel::UserNotification)
```

<a id="sym-183459"></a>

## UUVEditorChannelEditTool::CopyChannel

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 660 · function

```
void UUVEditorChannelEditTool::CopyChannel()
```

AST · строки 660–681

```
663 Объявляет — FActionHistoryItem Item;
664 Записывает в Item.ActionType значение EChannelEditToolAction::Copy
665 Записывает в Item.FirstOperandIndex значение ReferenceChannel
666 Записывает в Item.SecondOperandIndex значение ActiveChannel
667 Вызывает AnalyticsActionHistory.Add(Item)
669 Вызывает EmitChangeAPI->EmitToolIndependentChange(this, MakeUnique<UUVEditorChannelEditLocals::FInputObjectUVChannelCopy>(Targets[ActiveAsset], ReferenceChannel, ActiveChannel, *Targets[ActiveAsset]->AppliedCanonical->Attributes()->GetUVLayer(ActiveChannel)), UUVEditorChannelEditLocals::UVChannelCopyTransactionName)
674 Объявляет — FDynamicMeshUVEditor DynamicMeshUVEditor(Targets[ActiveAsset]->AppliedCanonical.Get(), ActiveChannel, false);
675 Вызывает DynamicMeshUVEditor.CopyUVLayer(Targets[ActiveAsset]->AppliedCanonical->Attributes()->GetUVLayer(ReferenceChannel))
676 Вызывает Targets[ActiveAsset]->UpdateAllFromAppliedCanonical()
678 Вызывает SourceChannelProperties->Initialize(Targets, false)
680 Вызывает GetToolManager()->DisplayMessage(LOCTEXT("CopyChannelNotification", "UV Channel copied."), EToolMessageLevel::UserNotification)
```

<a id="sym-183460"></a>

## UUVEditorChannelEditTool::DeleteChannel

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 683 · function

```
void UUVEditorChannelEditTool::DeleteChannel()
```

AST · строки 683–708

```
685 Объявляет — UUVToolAssetAndChannelAPI* AssetAndChannelAPI = GetToolManager()->GetContextObjectStore()->FindContext<UUVToolAssetAndChannelAPI>();
687 Объявляет — int32 TotalLayerCount = Targets[ActiveAsset]->AppliedCanonical->Attributes()->NumUVLayers();
688 Объявляет — bool bClearInstead = TotalLayerCount == 1;
691 Объявляет — FActionHistoryItem Item;
692 Записывает в Item.ActionType значение EChannelEditToolAction::Delete
693 Записывает в Item.FirstOperandIndex значение ActiveChannel
694 Записывает в Item.bDeleteActionWasActuallyClear значение bClearInstead
695 Вызывает AnalyticsActionHistory.Add(Item)
697 Вызывает EmitChangeAPI->EmitToolIndependentChange(this, MakeUnique<UUVEditorChannelEditLocals::FInputObjectUVChannelDelete>(Targets[ActiveAsset], ActiveChannel, *Targets[ActiveAsset]->AppliedCanonical->Attributes()->GetUVLayer(ActiveChannel), bClearInstead), UUVEditorChannelEditLocals::UVChannelDeleteTransactionName)
702 Вызывает UUVEditorChannelEditLocals::DeleteChannel(Targets[ActiveAsset], ActiveChannel, AssetAndChannelAPI, bClearInstead)
704 Вызывает SourceChannelProperties->Initialize(Targets, false)
705 Записывает в SourceChannelProperties->TargetChannel значение SourceChannelProperties->GetUVChannelNames()[Targets[ActiveAsset]->UVLayerIndex]
707 Вызывает GetToolManager()->DisplayMessage(LOCTEXT("DeleteChannelNotification", "UV Channel deleted."), EToolMessageLevel::UserNotification)
```

<a id="sym-183461"></a>

## UUVEditorChannelEditTool::RecordAnalytics

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 710 · function

```
void UUVEditorChannelEditTool::RecordAnalytics()
```

AST · строки 710–758

```
712 Объявляет — using namespace UVEditorAnalytics;
714 Если (!FEngineAnalytics::IsAvailable())
716   Завершает вызов без значения
719 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
720 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Timestamp"), FDateTime::UtcNow().ToString()))
723 Вызывает InputTargetAnalytics.AppendToAttributes(Attributes, "Input")
726 Объявляет — auto MaybeAppendStatsToAttributes = [this, &Attributes](EChannelEditToolAction ActionType) { // For now we only care about the number of times actions were issued int32 NumActions = 0; for (const FActionHistoryItem& Item : AnalyticsActionHistory) { if (Item.ActionType == ActionType) { NumActions += 1; } } if (NumActions > 0) { const FString ActionName = StaticEnum<EChannelEditToolAction>()->GetNameStringByIndex(static_cast<int>(ActionType)); Attributes.Add(FAnalyticsEventAttribute(FString::Printf(TEXT("Stats.%sAction.NumActions"), *ActionName), NumActions)); } };
744 Вызывает MaybeAppendStatsToAttributes(EChannelEditToolAction::Add)
745 Вызывает MaybeAppendStatsToAttributes(EChannelEditToolAction::Delete)
746 Вызывает MaybeAppendStatsToAttributes(EChannelEditToolAction::Copy)
747 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Stats.ToolActiveDuration"), (FDateTime::UtcNow() - ToolStartTimeAnalytics).ToString()))
749 Вызывает FEngineAnalytics::GetProvider().RecordEvent(UVEditorAnalyticsEventName(TEXT("ChannelEditTool")), Attributes)
751 Если (false)
753   Перебор — for (const FAnalyticsEventAttribute& Attr : Attributes)
755     Вызывает UE_LOGF(LogGeometry, Log, "Debug %ls.%ls = %ls", *UVEditorAnalyticsEventName(TEXT("ChannelEditTool")), *Attr.GetName(), *Attr.GetValue())
```

<a id="sym-183462"></a>

## UUVEditorChannelEditTool::RecordAnalytics::__anond9f369ad0602

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayerEditTool.cpp, строка 727 · function

```
UUVEditorChannelEditTool::RecordAnalytics::__anond9f369ad0602(EChannelEditToolAction ActionType)
```

Лямбда AST · строки 727–743

```
726 Захват лямбды — [this, &Attributes]
729 Объявляет — int32 NumActions = 0;
731 Перебор — for (const FActionHistoryItem& Item : AnalyticsActionHistory)
733   Если (Item.ActionType == ActionType)
734     Обновляет NumActions операцией += с 1
738 Если (NumActions > 0)
740   Объявляет — const FString ActionName = StaticEnum<EChannelEditToolAction>()->GetNameStringByIndex(static_cast<int>(ActionType));
741   Вызывает Attributes.Add(FAnalyticsEventAttribute(FString::Printf(TEXT("Stats.%sAction.NumActions"), *ActionName), NumActions))
```

<a id="sym-183463"></a>

## UUVEditorLayoutToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayoutTool.cpp, строка 27 · function

```
bool UUVEditorLayoutToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 27–30

```
29 Возвращает Targets && Targets->Num() > 0
```

<a id="sym-183464"></a>

## UUVEditorLayoutToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayoutTool.cpp, строка 32 · function

```
UInteractiveTool * UUVEditorLayoutToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 32–38

```
34 Объявляет — UUVEditorLayoutTool* NewTool = NewObject<UUVEditorLayoutTool>(SceneState.ToolManager);
35 Вызывает NewTool->SetTargets(*Targets)
37 Возвращает NewTool
```

<a id="sym-183465"></a>

## UUVEditorLayoutTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayoutTool.cpp, строка 41 · function

```
void UUVEditorLayoutTool::Setup()
```

AST · строки 41–122

```
43 Вызывает check(Targets.Num() > 0)
45 Записывает в ToolStartTimeAnalytics значение FDateTime::UtcNow()
47 Вызывает UInteractiveTool::Setup()
49 Записывает в Settings значение NewObject<UUVLayoutProperties>(this)
50 Вызывает Settings->RestoreProperties(this)
51 Записывает в Settings->bUDIMCVAREnabled значение (FUVEditorUXSettings::CVarEnablePrototypeUDIMSupport.GetValueOnGameThread() > 0)
52 Вызывает AddToolPropertySource(Settings)
54 Объявляет — UContextObjectStore* ContextStore = GetToolManager()->GetContextObjectStore();
55 Записывает в UVToolSelectionAPI значение ContextStore->FindContext<UUVToolSelectionAPI>()
57 Записывает в UVTool2DViewportAPI значение ContextStore->FindContext<UUVTool2DViewportAPI>()
59 Объявляет — UUVToolSelectionAPI::FHighlightOptions HighlightOptions;
60 Записывает в HighlightOptions.bBaseHighlightOnPreviews значение true
61 Записывает в HighlightOptions.bAutoUpdateUnwrap значение true
62 Вызывает UVToolSelectionAPI->SetHighlightOptions(HighlightOptions)
63 Вызывает UVToolSelectionAPI->SetHighlightVisible(true, false, true)
65 Объявляет — auto SetupOpFactory = [this](UUVEditorToolMeshInput& Target, const FUVToolSelection* Selection) { TObjectPtr<UUVLayoutOperatorFactory> Factory = NewObject<UUVLayoutOperatorFactory>(); Factory->TargetTransform = Target.AppliedPreview->PreviewMesh->GetTransform(); Factory->Settings = Settings; Factory->OriginalMesh = Target.AppliedCanonical; Factory->GetSelectedUVChannel = [&Target]() { return Target.UVLayerIndex; }; if (Selection) { Factory->Selection.Emplace(Selection->GetConvertedSelection(*Selection->Target->UnwrapCanonical, UE::Geometry::FUVToolSelection::EType::Triangle).SelectedIDs); } if (UVTool2DViewportAPI) { TMap<int32, int32> TextureResolutionPerUDIM; for (const FUDIMBlock& UDIM : UVTool2DViewportAPI->GetUDIMBlocks()) { TextureResolutionPerUDIM.Add(UDIM.UDIM, UDIM.TextureResolution); } Factory->TextureResolutionPerUDIM = TextureResolutionPerUDIM; } Target.AppliedPreview->ChangeOpFactory(Factory); Target.AppliedPreview->OnMeshUpdated.AddWeakLambda(this, [this, &Target](UMeshOpPreviewWithBackgroundCompute* Preview) { Target.UpdateUnwrapPreviewFromAppliedPreview(); this->UVToolSelectionAPI->RebuildUnwrapHighlight(Preview->PreviewMesh->GetTransform()); }); Target.AppliedPreview->InvalidateResult(); return Factory; };
99 Если (UVToolSelectionAPI->HaveSelections())
101   Вызывает Factories.Reserve(UVToolSelectionAPI->GetSelections().Num())
102   Перебор — for (FUVToolSelection Selection : UVToolSelectionAPI->GetSelections())
104     Вызывает Factories.Add(SetupOpFactory(*Selection.Target, &Selection))
107 Иначе
109   Вызывает Factories.Reserve(Targets.Num())
110   Цикл — for (int32 TargetIndex = 0; TargetIndex < Targets.Num(); ++TargetIndex)
112     Вызывает Factories.Add(SetupOpFactory(*Targets[TargetIndex], nullptr))
116 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "UV Layout"))
117 Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnStartUVLayoutTool", "Translate, rotate or scale existing UV Charts using various strategies"), EToolMessageLevel::UserNotification)
121 Записывает в InputTargetAnalytics значение UVEditorAnalytics::CollectTargetAnalytics(Targets)
```

<a id="sym-183466"></a>

## UUVEditorLayoutTool::Setup::__anon4b9fd5880102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayoutTool.cpp, строка 66 · function

```
UUVEditorLayoutTool::Setup::__anon4b9fd5880102(UUVEditorToolMeshInput& Target, const FUVToolSelection* Selection)
```

Лямбда AST · строки 66–97

```
65 Захват лямбды — [this]
67 Объявляет — TObjectPtr<UUVLayoutOperatorFactory> Factory = NewObject<UUVLayoutOperatorFactory>();
68 Записывает в Factory->TargetTransform значение Target.AppliedPreview->PreviewMesh->GetTransform()
69 Записывает в Factory->Settings значение Settings
70 Записывает в Factory->OriginalMesh значение Target.AppliedCanonical
71 Записывает в Factory->GetSelectedUVChannel значение [&Target]() { return Target.UVLayerIndex; }
72 Если (Selection)
74   Вызывает Factory->Selection.Emplace(Selection->GetConvertedSelection(*Selection->Target->UnwrapCanonical, UE::Geometry::FUVToolSelection::EType::Triangle).SelectedIDs)
78 Если (UVTool2DViewportAPI)
80   Объявляет — TMap<int32, int32> TextureResolutionPerUDIM;
81   Перебор — for (const FUDIMBlock& UDIM : UVTool2DViewportAPI->GetUDIMBlocks())
83     Вызывает TextureResolutionPerUDIM.Add(UDIM.UDIM, UDIM.TextureResolution)
85   Записывает в Factory->TextureResolutionPerUDIM значение TextureResolutionPerUDIM
88 Вызывает Target.AppliedPreview->ChangeOpFactory(Factory)
89 Вызывает Target.AppliedPreview->OnMeshUpdated.AddWeakLambda(this, [this, &Target](UMeshOpPreviewWithBackgroundCompute* Preview) { Target.UpdateUnwrapPreviewFromAppliedPreview(); this->UVToolSelectionAPI->RebuildUnwrapHighlight(Preview->PreviewMesh->GetTransform()); })
95 Вызывает Target.AppliedPreview->InvalidateResult()
96 Возвращает Factory
```

<a id="sym-183467"></a>

## UUVEditorLayoutTool::Setup::__anon4b9fd5880102::__anon4b9fd5880202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayoutTool.cpp, строка 71 · function

```
UUVEditorLayoutTool::Setup::__anon4b9fd5880102::__anon4b9fd5880202()
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [&Target]
71 Возвращает Target.UVLayerIndex
```

<a id="sym-183468"></a>

## UUVEditorLayoutTool::Setup::__anon4b9fd5880102::__anon4b9fd5880302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayoutTool.cpp, строка 89 · function

```
UUVEditorLayoutTool::Setup::__anon4b9fd5880102::__anon4b9fd5880302(UMeshOpPreviewWithBackgroundCompute* Preview)
```

Лямбда AST · строки 89–93

```
89 Захват лямбды — [this, &Target]
90 Вызывает Target.UpdateUnwrapPreviewFromAppliedPreview()
92 Вызывает this->UVToolSelectionAPI->RebuildUnwrapHighlight(Preview->PreviewMesh->GetTransform())
```

<a id="sym-183469"></a>

## UUVEditorLayoutTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayoutTool.cpp, строка 124 · function

```
void UUVEditorLayoutTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 124–185

```
126 Вызывает Settings->SaveProperties(this)
127 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
129   Вызывает Target->AppliedPreview->OnMeshUpdated.RemoveAll(this)
132 Если (ShutdownType == EToolShutdownType::Accept)
134   Объявляет — UUVToolEmitChangeAPI* ChangeAPI = GetToolManager()->GetContextObjectStore()->FindContext<UUVToolEmitChangeAPI>();
135   Объявляет — const FText TransactionName(LOCTEXT("LayoutTransactionName", "Layout Tool"));
136   Вызывает ChangeAPI->BeginUndoTransaction(TransactionName)
138   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
144     Объявляет — FDynamicMeshChangeTracker ChangeTracker(Target->UnwrapCanonical.Get());
145     Вызывает ChangeTracker.BeginChange()
147     Перебор — for (int32 Tid : Target->UnwrapCanonical->TriangleIndicesItr())
149       Вызывает ChangeTracker.SaveTriangle(Tid, true)
153     Вызывает Target->UpdateCanonicalFromPreviews()
155     Вызывает ChangeAPI->EmitToolIndependentUnwrapCanonicalChange(Target, ChangeTracker.EndChange(), LOCTEXT("ApplyLayoutTool", "Layout Tool"))
158   Вызывает ChangeAPI->EndUndoTransaction()
161   Вызывает RecordAnalytics()
163 Иначе
166   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
168     Вызывает Target->UpdatePreviewsFromCanonical()
173 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
175   Вызывает Target->AppliedPreview->ClearOpFactory()
178 Цикл — for (int32 FactoryIndex = 0; FactoryIndex < Factories.Num(); ++FactoryIndex)
180   Записывает в Factories[FactoryIndex] значение nullptr
183 Записывает в Settings значение nullptr
184 Вызывает Targets.Empty()
```

<a id="sym-183470"></a>

## UUVEditorLayoutTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayoutTool.cpp, строка 187 · function

```
void UUVEditorLayoutTool::OnTick(float DeltaTime)
```

AST · строки 187–193

```
189 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
191   Вызывает Target->AppliedPreview->Tick(DeltaTime)
```

<a id="sym-183471"></a>

## UUVEditorLayoutTool::OnPropertyModified

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayoutTool.cpp, строка 197 · function

```
void UUVEditorLayoutTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 197–203

```
199 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
201   Вызывает Target->AppliedPreview->InvalidateResult()
```

<a id="sym-183472"></a>

## UUVEditorLayoutTool::CanAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayoutTool.cpp, строка 205 · function

```
bool UUVEditorLayoutTool::CanAccept() const
```

AST · строки 205–228

```
207 Если (UVToolSelectionAPI->HaveSelections())
209   Перебор — for (FUVToolSelection Selection : UVToolSelectionAPI->GetSelections())
211     Если (!Selection.Target->AppliedPreview->HaveValidResult())
213       Возвращает false
217 Иначе
219   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
221     Если (!Target->AppliedPreview->HaveValidResult())
223       Возвращает false
227 Возвращает true
```

<a id="sym-183473"></a>

## UUVEditorLayoutTool::RecordAnalytics

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLayoutTool.cpp, строка 230 · function

```
void UUVEditorLayoutTool::RecordAnalytics()
```

AST · строки 230–275

```
232 Объявляет — using namespace UVEditorAnalytics;
234 Если (!FEngineAnalytics::IsAvailable())
236   Завершает вызов без значения
239 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
240 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Timestamp"), FDateTime::UtcNow().ToString()))
243 Вызывает InputTargetAnalytics.AppendToAttributes(Attributes, "Input")
246 Если (CanAccept())
248   Объявляет — TArray<double> PerAssetValidResultComputeTimes;
249   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
252     Вызывает PerAssetValidResultComputeTimes.Add(Target->AppliedPreview->GetValidResultComputeTime())
254   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Stats.PerAsset.ComputeTimeSeconds"), PerAssetValidResultComputeTimes))
256 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Stats.ToolActiveDuration"), (FDateTime::UtcNow() - ToolStartTimeAnalytics).ToString()))
259 Вызывает Attributes.Add(AnalyticsEventAttributeEnum(TEXT("Settings.LayoutType"), Settings->LayoutType))
260 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.TextureResolution"), Settings->TextureResolution))
261 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.Scale"), Settings->Scale))
262 Объявляет — const TArray<FVector2D::FReal> TranslationArray({Settings->Translation.X, Settings->Translation.Y});
263 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.Translation"), TranslationArray))
264 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.AllowFlips"), Settings->bAllowFlips))
266 Вызывает FEngineAnalytics::GetProvider().RecordEvent(UVEditorAnalyticsEventName(TEXT("LayoutTool")), Attributes)
268 Если (false)
270   Перебор — for (const FAnalyticsEventAttribute& Attr : Attributes)
272     Вызывает UE_LOGF(LogGeometry, Log, "Debug %ls.%ls = %ls", *UVEditorAnalyticsEventName(TEXT("LayoutTool")), *Attr.GetName(), *Attr.GetValue())
```

<a id="sym-183474"></a>

## DEFINE_LOG_CATEGORY

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorLogging.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogUVEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-183475"></a>

## UUVEditorRecomputeUVsToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorRecomputeUVsTool.cpp, строка 29 · function

```
bool UUVEditorRecomputeUVsToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 29–32

```
31 Возвращает Targets && Targets->Num() > 0
```

<a id="sym-183476"></a>

## UUVEditorRecomputeUVsToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorRecomputeUVsTool.cpp, строка 34 · function

```
UInteractiveTool * UUVEditorRecomputeUVsToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 34–40

```
36 Объявляет — UUVEditorRecomputeUVsTool* NewTool = NewObject<UUVEditorRecomputeUVsTool>(SceneState.ToolManager);
37 Вызывает NewTool->SetTargets(*Targets)
39 Возвращает NewTool
```

<a id="sym-183477"></a>

## UUVEditorRecomputeUVsTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorRecomputeUVsTool.cpp, строка 48 · function

```
void UUVEditorRecomputeUVsTool::Setup()
```

AST · строки 48–140

```
50 Записывает в ToolStartTimeAnalytics значение FDateTime::UtcNow()
52 Вызывает UInteractiveTool::Setup()
56 Записывает в Settings значение NewObject<URecomputeUVsToolProperties>(this)
57 Вызывает Settings->RestoreProperties(this)
58 Записывает в Settings->bUDIMCVAREnabled значение (FUVEditorUXSettings::CVarEnablePrototypeUDIMSupport.GetValueOnGameThread() > 0)
59 Вызывает AddToolPropertySource(Settings)
61 Объявляет — UContextObjectStore* ContextStore = GetToolManager()->GetContextObjectStore();
62 Записывает в UVToolSelectionAPI значение ContextStore->FindContext<UUVToolSelectionAPI>()
64 Объявляет — UUVToolSelectionAPI::FHighlightOptions HighlightOptions;
65 Записывает в HighlightOptions.bBaseHighlightOnPreviews значение true
66 Записывает в HighlightOptions.bAutoUpdateUnwrap значение true
68 Вызывает UVToolSelectionAPI->SetHighlightOptions(HighlightOptions)
69 Вызывает UVToolSelectionAPI->SetHighlightVisible(true, false, true)
72 Если (Targets.Num() == 1)
74   Записывает в PolygroupLayerProperties значение NewObject<UPolygroupLayersProperties>(this)
75   Вызывает PolygroupLayerProperties->RestoreProperties(this, TEXT("UVEditorRecomputeUVsTool"))
76   Вызывает PolygroupLayerProperties->InitializeGroupLayers(Targets[0]->AppliedCanonical.Get())
77   Вызывает PolygroupLayerProperties->WatchProperty(PolygroupLayerProperties->ActiveGroupLayer, [&](FName) { OnSelectedGroupLayerChanged(); })
78   Вызывает AddToolPropertySource(PolygroupLayerProperties)
80 Иначе
82   Записывает в Settings->bEnablePolygroupSupport значение false
83   Записывает в Settings->IslandGeneration значение ERecomputeUVsPropertiesIslandMode::ExistingUVs
85 Вызывает UpdateActiveGroupLayer(false)
87 Объявляет — auto SetupOpFactory = [this](UUVEditorToolMeshInput& Target, const FUVToolSelection* Selection) { TObjectPtr<URecomputeUVsOpFactory> Factory = NewObject<URecomputeUVsOpFactory>(); Factory->TargetTransform = (FTransform3d)Target.AppliedPreview->PreviewMesh->GetTransform(); Factory->Settings = Settings; Factory->OriginalMesh = Target.AppliedCanonical; Factory->InputGroups = ActiveGroupSet; Factory->GetSelectedUVChannel = [&Target]() { return Target.UVLayerIndex; }; if (Selection) { Factory->Selection.Emplace(Selection->GetConvertedSelection(*Selection->Target->UnwrapCanonical, UE::Geometry::FUVToolSelection::EType::Triangle).SelectedIDs); } Target.AppliedPreview->ChangeOpFactory(Factory); Target.AppliedPreview->OnMeshUpdated.AddWeakLambda(this, [this, &Target](UMeshOpPreviewWithBackgroundCompute* Preview) { if (Preview->HaveValidNonEmptyResult()) { Target.UpdateUnwrapPreviewFromAppliedPreview(); this->UVToolSelectionAPI->RebuildUnwrapHighlight(Preview->PreviewMesh->GetTransform()); } }); Target.AppliedPreview->InvalidateResult(); return Factory; };
115 Если (UVToolSelectionAPI->HaveSelections())
117   Вызывает Factories.Reserve(UVToolSelectionAPI->GetSelections().Num())
118   Перебор — for (FUVToolSelection Selection : UVToolSelectionAPI->GetSelections())
120     Вызывает Factories.Add(SetupOpFactory(*Selection.Target, &Selection))
123 Иначе
125   Вызывает Factories.Reserve(Targets.Num())
126   Цикл — for (int32 TargetIndex = 0; TargetIndex < Targets.Num(); ++TargetIndex)
128     Вызывает Factories.Add(SetupOpFactory(*Targets[TargetIndex], nullptr))
133 Вызывает SetToolDisplayName(LOCTEXT("ToolNameLocal", "UV Unwrap"))
134 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool_Regions", "Generate UVs for PolyGroups or existing UV islands of the mesh using various strategies."), EToolMessageLevel::UserNotification)
139 Записывает в InputTargetAnalytics значение UVEditorAnalytics::CollectTargetAnalytics(Targets)
```

<a id="sym-183478"></a>

## UUVEditorRecomputeUVsTool::Setup::__anona3397e1c0102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorRecomputeUVsTool.cpp, строка 77 · function

```
UUVEditorRecomputeUVsTool::Setup::__anona3397e1c0102(FName)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [&]
77 Вызывает OnSelectedGroupLayerChanged()
```

<a id="sym-183479"></a>

## UUVEditorRecomputeUVsTool::Setup::__anona3397e1c0202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorRecomputeUVsTool.cpp, строка 88 · function

```
UUVEditorRecomputeUVsTool::Setup::__anona3397e1c0202(UUVEditorToolMeshInput& Target, const FUVToolSelection* Selection)
```

Лямбда AST · строки 88–113

```
87 Захват лямбды — [this]
89 Объявляет — TObjectPtr<URecomputeUVsOpFactory> Factory = NewObject<URecomputeUVsOpFactory>();
90 Записывает в Factory->TargetTransform значение (FTransform3d)Target.AppliedPreview->PreviewMesh->GetTransform()
91 Записывает в Factory->Settings значение Settings
92 Записывает в Factory->OriginalMesh значение Target.AppliedCanonical
93 Записывает в Factory->InputGroups значение ActiveGroupSet
94 Записывает в Factory->GetSelectedUVChannel значение [&Target]() { return Target.UVLayerIndex; }
95 Если (Selection)
97   Вызывает Factory->Selection.Emplace(Selection->GetConvertedSelection(*Selection->Target->UnwrapCanonical, UE::Geometry::FUVToolSelection::EType::Triangle).SelectedIDs)
101 Вызывает Target.AppliedPreview->ChangeOpFactory(Factory)
102 Вызывает Target.AppliedPreview->OnMeshUpdated.AddWeakLambda(this, [this, &Target](UMeshOpPreviewWithBackgroundCompute* Preview) { if (Preview->HaveValidNonEmptyResult()) { Target.UpdateUnwrapPreviewFromAppliedPreview(); this->UVToolSelectionAPI->RebuildUnwrapHighlight(Preview->PreviewMesh->GetTransform()); } })
111 Вызывает Target.AppliedPreview->InvalidateResult()
112 Возвращает Factory
```

<a id="sym-183480"></a>

## UUVEditorRecomputeUVsTool::Setup::__anona3397e1c0202::__anona3397e1c0302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorRecomputeUVsTool.cpp, строка 94 · function

```
UUVEditorRecomputeUVsTool::Setup::__anona3397e1c0202::__anona3397e1c0302()
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — [&Target]
94 Возвращает Target.UVLayerIndex
```

<a id="sym-183481"></a>

## UUVEditorRecomputeUVsTool::Setup::__anona3397e1c0202::__anona3397e1c0402

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorRecomputeUVsTool.cpp, строка 102 · function

```
UUVEditorRecomputeUVsTool::Setup::__anona3397e1c0202::__anona3397e1c0402(UMeshOpPreviewWithBackgroundCompute* Preview)
```

Лямбда AST · строки 102–109

```
102 Захват лямбды — [this, &Target]
103 Если (Preview->HaveValidNonEmptyResult())
105   Вызывает Target.UpdateUnwrapPreviewFromAppliedPreview()
107   Вызывает this->UVToolSelectionAPI->RebuildUnwrapHighlight(Preview->PreviewMesh->GetTransform())
```

<a id="sym-183482"></a>

## UUVEditorRecomputeUVsTool::OnPropertyModified

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorRecomputeUVsTool.cpp, строка 143 · function

```
void UUVEditorRecomputeUVsTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 143–153

```
145 Если (PropertySet == Settings )
148   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
150     Вызывает Target->AppliedPreview->InvalidateResult()
```

<a id="sym-183483"></a>

## UUVEditorRecomputeUVsTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorRecomputeUVsTool.cpp, строка 156 · function

```
void UUVEditorRecomputeUVsTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 156–209

```
158 Вызывает Settings->SaveProperties(this)
159 Если (PolygroupLayerProperties)
160   Вызывает PolygroupLayerProperties->RestoreProperties(this, TEXT("UVEditorRecomputeUVsTool"))
163 Если (ShutdownType == EToolShutdownType::Accept)
165   Объявляет — UUVToolEmitChangeAPI* ChangeAPI = GetToolManager()->GetContextObjectStore()->FindContext<UUVToolEmitChangeAPI>();
167   Объявляет — const FText TransactionName(LOCTEXT("RecomputeUVsTransactionName", "Recompute UVs"));
168   Вызывает ChangeAPI->BeginUndoTransaction(TransactionName)
169   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
172     Объявляет — FDynamicMeshChangeTracker ChangeTracker(Target->UnwrapCanonical.Get());
173     Вызывает ChangeTracker.BeginChange()
175     Перебор — for (int32 Tid : Target->UnwrapCanonical->TriangleIndicesItr())
177       Вызывает ChangeTracker.SaveTriangle(Tid, true)
180     Вызывает Target->UpdateCanonicalFromPreviews()
182     Вызывает ChangeAPI->EmitToolIndependentUnwrapCanonicalChange(Target, ChangeTracker.EndChange(), LOCTEXT("ApplyRecomputeUVsTool", "Unwrap Tool"))
185   Вызывает ChangeAPI->EndUndoTransaction()
188   Вызывает RecordAnalytics()
190 Иначе
193   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
195     Вызывает Target->UpdatePreviewsFromCanonical()
199 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
201   Вызывает Target->AppliedPreview->ClearOpFactory()
203 Цикл — for (int32 FactoryIndex = 0; FactoryIndex < Factories.Num(); ++FactoryIndex)
205   Записывает в Factories[FactoryIndex] значение nullptr
207 Записывает в Settings значение nullptr
208 Вызывает Targets.Empty()
```

<a id="sym-183484"></a>

## UUVEditorRecomputeUVsTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorRecomputeUVsTool.cpp, строка 211 · function

```
void UUVEditorRecomputeUVsTool::OnTick(float DeltaTime)
```

AST · строки 211–217

```
213 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
215   Вызывает Target->AppliedPreview->Tick(DeltaTime)
```

<a id="sym-183485"></a>

## UUVEditorRecomputeUVsTool::Render

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorRecomputeUVsTool.cpp, строка 219 · function

```
void UUVEditorRecomputeUVsTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 219–221

```
220 Пустое тело функции.
```

<a id="sym-183486"></a>

## UUVEditorRecomputeUVsTool::CanAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorRecomputeUVsTool.cpp, строка 225 · function

```
bool UUVEditorRecomputeUVsTool::CanAccept() const
```

AST · строки 225–248

```
227 Если (UVToolSelectionAPI->HaveSelections())
229   Перебор — for (FUVToolSelection Selection : UVToolSelectionAPI->GetSelections())
231     Если (!Selection.Target->AppliedPreview->HaveValidResult())
233       Возвращает false
237 Иначе
239   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
241     Если (!Target->AppliedPreview->HaveValidResult())
243       Возвращает false
247 Возвращает true
```

<a id="sym-183487"></a>

## UUVEditorRecomputeUVsTool::OnSelectedGroupLayerChanged

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorRecomputeUVsTool.cpp, строка 251 · function

```
void UUVEditorRecomputeUVsTool::OnSelectedGroupLayerChanged()
```

AST · строки 251–258

```
253 Вызывает UpdateActiveGroupLayer()
254 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
256   Вызывает Target->AppliedPreview->InvalidateResult()
```

<a id="sym-183488"></a>

## UUVEditorRecomputeUVsTool::UpdateActiveGroupLayer

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorRecomputeUVsTool.cpp, строка 261 · function

```
void UUVEditorRecomputeUVsTool::UpdateActiveGroupLayer(bool bUpdateFactories)
```

AST · строки 261–289

```
263 Если (Targets.Num() == 1)
265   Если (PolygroupLayerProperties->HasSelectedPolygroup() == false)
267     Записывает в ActiveGroupSet значение MakeShared<UE::Geometry::FPolygroupSet, ESPMode::ThreadSafe>(Targets[0]->AppliedCanonical.Get())
269   Иначе
271     Объявляет — FName SelectedName = PolygroupLayerProperties->ActiveGroupLayer;
272     Объявляет — FDynamicMeshPolygroupAttribute* FoundAttrib = UE::Geometry::FindPolygroupLayerByName(*Targets[0]->AppliedCanonical, SelectedName);
273     Вызывает ensureMsgf(FoundAttrib, TEXT("Selected attribute not found! Falling back to Default group layer."))
274     Записывает в ActiveGroupSet значение MakeShared<UE::Geometry::FPolygroupSet, ESPMode::ThreadSafe>(Targets[0]->AppliedCanonical.Get(), FoundAttrib)
277 Иначе
279   Записывает в ActiveGroupSet значение nullptr
282 Если (bUpdateFactories)
284   Цикл — for (int32 FactoryIdx = 0; FactoryIdx < Factories.Num(); ++FactoryIdx)
286     Записывает в Factories[FactoryIdx]->InputGroups значение ActiveGroupSet
```

<a id="sym-183489"></a>

## UUVEditorRecomputeUVsTool::RecordAnalytics

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorRecomputeUVsTool.cpp, строка 292 · function

```
void UUVEditorRecomputeUVsTool::RecordAnalytics()
```

AST · строки 292–360

```
294 Объявляет — using namespace UVEditorAnalytics;
296 Если (!FEngineAnalytics::IsAvailable())
298   Завершает вызов без значения
301 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
302 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Timestamp"), FDateTime::UtcNow().ToString()))
305 Вызывает InputTargetAnalytics.AppendToAttributes(Attributes, "Input")
308 Объявляет — const FTargetAnalytics OutputTargetAnalytics = CollectTargetAnalytics(Targets);
309 Вызывает OutputTargetAnalytics.AppendToAttributes(Attributes, "Output")
312 Если (CanAccept())
314   Объявляет — TArray<double> PerAssetValidResultComputeTimes;
315   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
318     Вызывает PerAssetValidResultComputeTimes.Add(Target->AppliedPreview->GetValidResultComputeTime())
320   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Stats.PerAsset.ComputeTimeSeconds"), PerAssetValidResultComputeTimes))
322 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Stats.ToolActiveDuration"), (FDateTime::UtcNow() - ToolStartTimeAnalytics).ToString()))
326 Вызывает Attributes.Add(AnalyticsEventAttributeEnum(TEXT("Settings.IslandGeneration"), Settings->IslandGeneration))
327 Вызывает Attributes.Add(AnalyticsEventAttributeEnum(TEXT("Settings.AutoRotation"), Settings->AutoRotation))
329 Вызывает Attributes.Add(AnalyticsEventAttributeEnum(TEXT("Settings.UnwrapType"), Settings->UnwrapType))
330 Если (Settings->UnwrapType == ERecomputeUVsPropertiesUnwrapType::IslandMerging || Settings->UnwrapType == ERecomputeUVsPropertiesUnwrapType::ExpMap)
332   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.SmoothingSteps"), Settings->SmoothingSteps))
333   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.SmoothingAlpha"), Settings->SmoothingAlpha))
335 Если (Settings->UnwrapType == ERecomputeUVsPropertiesUnwrapType::IslandMerging)
337   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.MergingDistortionThreshold"), Settings->MergingDistortionThreshold))
338   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.MergingAngleThreshold"), Settings->MergingAngleThreshold))
341 Вызывает Attributes.Add(AnalyticsEventAttributeEnum(TEXT("Settings.LayoutType"), Settings->LayoutType))
342 Если (Settings->LayoutType == ERecomputeUVsPropertiesLayoutType::Repack)
344   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.TextureResolution"), Settings->TextureResolution))
346 Если (Settings->LayoutType == ERecomputeUVsPropertiesLayoutType::NormalizeToBounds || Settings->LayoutType == ERecomputeUVsPropertiesLayoutType::NormalizeToWorld)
348   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.NormalizeScale"), Settings->NormalizeScale))
351 Вызывает FEngineAnalytics::GetProvider().RecordEvent(UVEditorAnalyticsEventName(TEXT("UnwrapTool")), Attributes)
353 Если (false)
355   Перебор — for (const FAnalyticsEventAttribute& Attr : Attributes)
357     Вызывает UE_LOGF(LogGeometry, Log, "Debug %ls.%ls = %ls", *UVEditorAnalyticsEventName(TEXT("UnwrapTool")), *Attr.GetName(), *Attr.GetValue())
```

<a id="sym-183490"></a>

## UVEditorSeamToolLocals::AddDisplayedPoints

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 44 · function

```
void UVEditorSeamToolLocals::AddDisplayedPoints(UUVEditorToolMeshInput * InputObject,UPointSetComponent * UnwrapPointSet,UPointSetComponent * AppliedPointSet,int32 AppliedVid,const TArray<int32> & UnwrapVids,const FColor & Color,float DepthBias)
```

AST · строки 44–58

```
48 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddDisplayedPoints)
50 Объявляет — const FTransform AppliedTransform = InputObject->AppliedPreview->PreviewMesh->GetTransform();
51 Вызывает AppliedPointSet->AddPoint(FRenderablePoint( AppliedTransform.TransformPosition(InputObject->AppliedCanonical->GetVertex(AppliedVid)), Color, FUVEditorUXSettings::ToolPointSize, DepthBias))
53 Перебор — for (const int32 UnwrapVid : UnwrapVids)
55   Вызывает UnwrapPointSet->AddPoint(FRenderablePoint( InputObject->UnwrapCanonical->GetVertex(UnwrapVid), Color, FUVEditorUXSettings::ToolPointSize, DepthBias))
```

<a id="sym-183491"></a>

## UVEditorSeamToolLocals::AddDisplayedPath

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 60 · function

```
void UVEditorSeamToolLocals::AddDisplayedPath(UUVEditorToolMeshInput * InputObject,ULineSetComponent * UnwrapLineSet,ULineSetComponent * AppliedLineSet,const TArray<int32> & NewPathVids,bool bPathIsFromUnwrap,bool bForceDisplaySeamPaths,const FColor & Color,float Thickness,float DepthBias)
```

AST · строки 60–167

```
65 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddDisplayedPath)
67 Объявляет — FTransform AppliedTransform = InputObject->AppliedPreview->PreviewMesh->GetTransform();
68 Если (NewPathVids.Num() < 2)
70   Завершает вызов без значения
74 Объявляет — auto AddSimplePath = [&NewPathVids, Color, Thickness, DepthBias](ULineSetComponent* LineSet, TFunctionRef<FVector3d(int32)> VidToPosition) { FVector3d Vec1, Vec2; FVector3d* EndPoint1 = &Vec1; FVector3d* EndPoint2 = &Vec2; *EndPoint1 = VidToPosition(NewPathVids[0]); for (int32 i = 1; i < NewPathVids.Num(); ++i) { *EndPoint2 = VidToPosition(NewPathVids[i]); LineSet->AddLine(FRenderableLine((FVector)*EndPoint1, (FVector)*EndPoint2, Color, Thickness, DepthBias)); Swap(EndPoint1, EndPoint2); } };
93 Объявляет — TUniqueFunction<FVector3d(int32)> VidToAppliedMeshPosition = [InputObject, &AppliedTransform](int32 Vid) { return AppliedTransform.TransformPosition(InputObject->AppliedCanonical->GetVertex(Vid)); };
96 Если (bPathIsFromUnwrap)
98   Записывает в VidToAppliedMeshPosition значение [InputObject, &AppliedTransform](int32 Vid) { return AppliedTransform.TransformPosition( InputObject->AppliedCanonical->GetVertex( InputObject->UnwrapVidToAppliedVid(Vid))); }
104 Вызывает AddSimplePath(AppliedLineSet, VidToAppliedMeshPosition)
109 Если (bPathIsFromUnwrap)
112   Объявляет — TUniqueFunction<FVector3d(int32)> VidToUnwrapPosition = [InputObject](int32 Vid) { return InputObject->UnwrapCanonical->GetVertex(Vid); };
115   Вызывает AddSimplePath(UnwrapLineSet, VidToUnwrapPosition)
117 Иначе
121   Объявляет — auto GetUnwrapEids = [InputObject](const TArray<int32>& Vids1, const TArray<int32>& Vids2) { TArray<int32> Eids; for (int32 Vid1 : Vids1) { for (int32 Vid2 : Vids2) { int32 Eid = InputObject->UnwrapCanonical->FindEdge(Vid1, Vid2); if (Eid != IndexConstants::InvalidID) { Eids.Add(Eid); } } } Eids.Sort(); Eids.SetNum(Algo::Unique(Eids)); return Eids; };
140   Объявляет — TArray<int32> Vids1, Vids2;
141   Объявляет — TArray<int32>* EndPoints1 = &Vids1;
142   Объявляет — TArray<int32>* EndPoints2 = &Vids2;
144   Вызывает InputObject->AppliedVidToUnwrapVids(NewPathVids[0], *EndPoints1)
145   Цикл — for (int32 i = 1; i < NewPathVids.Num(); ++i)
147     Вызывает InputObject->AppliedVidToUnwrapVids(NewPathVids[i], *EndPoints2)
148     Объявляет — TArray<int32> UnwrapEids = GetUnwrapEids(*EndPoints1, *EndPoints2);
153     Если (bForceDisplaySeamPaths || UnwrapEids.Num() == 1)
155       Перебор — for (int32 UnwrapEid : UnwrapEids)
157         Объявляет — FIndex2i EdgeVids = InputObject->UnwrapCanonical->GetEdgeV(UnwrapEid);
158         Вызывает UnwrapLineSet->AddLine(FRenderableLine( (FVector)InputObject->UnwrapCanonical->GetVertex(EdgeVids.A), (FVector)InputObject->UnwrapCanonical->GetVertex(EdgeVids.B), Color, Thickness, DepthBias))
164     Вызывает Swap(EndPoints1, EndPoints2)
```

<a id="sym-183492"></a>

## UVEditorSeamToolLocals::AddDisplayedPath::__anonf3937e900102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 76 · function

```
UVEditorSeamToolLocals::AddDisplayedPath::__anonf3937e900102(ULineSetComponent* LineSet, TFunctionRef<FVector3d(int32)> VidToPosition)
```

Лямбда AST · строки 76–89

```
74 Захват лямбды — [&NewPathVids, Color, Thickness, DepthBias]
77 Объявляет — FVector3d Vec1, Vec2;
78 Объявляет — FVector3d* EndPoint1 = &Vec1;
79 Объявляет — FVector3d* EndPoint2 = &Vec2;
81 Записывает в *EndPoint1 значение VidToPosition(NewPathVids[0])
82 Цикл — for (int32 i = 1; i < NewPathVids.Num(); ++i)
84   Записывает в *EndPoint2 значение VidToPosition(NewPathVids[i])
85   Вызывает LineSet->AddLine(FRenderableLine((FVector)*EndPoint1, (FVector)*EndPoint2, Color, Thickness, DepthBias))
87   Вызывает Swap(EndPoint1, EndPoint2)
```

<a id="sym-183493"></a>

## UVEditorSeamToolLocals::AddDisplayedPath::__anonf3937e900202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 93 · function

```
UVEditorSeamToolLocals::AddDisplayedPath::__anonf3937e900202(int32 Vid)
```

Лямбда AST · строки 93–95

```
93 Захват лямбды — [InputObject, &AppliedTransform]
94 Возвращает AppliedTransform.TransformPosition(InputObject->AppliedCanonical->GetVertex(Vid))
```

<a id="sym-183494"></a>

## UVEditorSeamToolLocals::AddDisplayedPath::__anonf3937e900302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 98 · function

```
UVEditorSeamToolLocals::AddDisplayedPath::__anonf3937e900302(int32 Vid)
```

Лямбда AST · строки 98–102

```
98 Захват лямбды — [InputObject, &AppliedTransform]
99 Возвращает AppliedTransform.TransformPosition( InputObject->AppliedCanonical->GetVertex( InputObject->UnwrapVidToAppliedVid(Vid)))
```

<a id="sym-183495"></a>

## UVEditorSeamToolLocals::AddDisplayedPath::__anonf3937e900402

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 112 · function

```
UVEditorSeamToolLocals::AddDisplayedPath::__anonf3937e900402(int32 Vid)
```

Лямбда AST · строки 112–114

```
112 Захват лямбды — [InputObject]
113 Возвращает InputObject->UnwrapCanonical->GetVertex(Vid)
```

<a id="sym-183496"></a>

## UVEditorSeamToolLocals::AddDisplayedPath::__anonf3937e900502

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 122 · function

```
UVEditorSeamToolLocals::AddDisplayedPath::__anonf3937e900502(const TArray<int32>& Vids1, const TArray<int32>& Vids2)
```

Лямбда AST · строки 122–138

```
121 Захват лямбды — [InputObject]
123 Объявляет — TArray<int32> Eids;
124 Перебор — for (int32 Vid1 : Vids1)
126   Перебор — for (int32 Vid2 : Vids2)
128     Объявляет — int32 Eid = InputObject->UnwrapCanonical->FindEdge(Vid1, Vid2);
129     Если (Eid != IndexConstants::InvalidID)
131       Вызывает Eids.Add(Eid)
135 Вызывает Eids.Sort()
136 Вызывает Eids.SetNum(Algo::Unique(Eids))
137 Возвращает Eids
```

<a id="sym-183497"></a>

## UVEditorSeamToolLocals::FPathChange::FPathChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 180 · function

```
UVEditorSeamToolLocals::FPathChange::FPathChange(const TArray<int32> PathVidsIn,bool bRemovedIn,int32 MeshIndexIn,bool bIgnoreFirstPathVid=false)
```

AST · строки 180–189

```
182 Инициализирует — : bRemoved(bRemovedIn) , MeshIndex(MeshIndexIn)
185 Цикл — for (int32 i = bIgnoreFirstPathVid ? 1 : 0; i < PathVidsIn.Num(); ++i)
187   Вызывает PathVids.Add(PathVidsIn[i])
```

<a id="sym-183498"></a>

## UVEditorSeamToolLocals::FPathChange::Apply

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 191 · function

```
void UVEditorSeamToolLocals::FPathChange::Apply(UObject * Object)
```

AST · строки 191–209

```
193 Объявляет — UUVEditorSeamTool* Tool = Cast<UUVEditorSeamTool>(Object);
194 Если (bRemoved)
196   Вызывает Tool->EditLockedPath([this](TArray<int32>& Path) { if (ensure(Path.Num() >= PathVids.Num())) { Path.SetNum(Path.Num() - PathVids.Num()); } }, MeshIndex)
203 Иначе
205   Вызывает Tool->EditLockedPath([this](TArray<int32>& Path) { Path.Append(PathVids); }, MeshIndex)
```

<a id="sym-183499"></a>

## UVEditorSeamToolLocals::FPathChange::Apply::__anonf3937e900602

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 196 · function

```
UVEditorSeamToolLocals::FPathChange::Apply::__anonf3937e900602(TArray<int32>& Path)
```

Лямбда AST · строки 196–201

```
196 Захват лямбды — [this]
197 Если (ensure(Path.Num() >= PathVids.Num()))
199   Вызывает Path.SetNum(Path.Num() - PathVids.Num())
```

<a id="sym-183500"></a>

## UVEditorSeamToolLocals::FPathChange::Apply::__anonf3937e900702

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 205 · function

```
UVEditorSeamToolLocals::FPathChange::Apply::__anonf3937e900702(TArray<int32>& Path)
```

Лямбда AST · строки 205–207

```
205 Захват лямбды — [this]
206 Вызывает Path.Append(PathVids)
```

<a id="sym-183501"></a>

## UVEditorSeamToolLocals::FPathChange::Revert

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 211 · function

```
void UVEditorSeamToolLocals::FPathChange::Revert(UObject * Object)
```

AST · строки 211–229

```
213 Объявляет — UUVEditorSeamTool* Tool = Cast<UUVEditorSeamTool>(Object);
214 Если (bRemoved)
216   Вызывает Tool->EditLockedPath([this](TArray<int32>& Path) { Path.Append(PathVids); }, MeshIndex)
220 Иначе
222   Вызывает Tool->EditLockedPath([this](TArray<int32>& Path) { if (ensure(Path.Num() >= PathVids.Num())) { Path.SetNum(Path.Num() - PathVids.Num()); } }, MeshIndex)
```

<a id="sym-183502"></a>

## UVEditorSeamToolLocals::FPathChange::Revert::__anonf3937e900802

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 216 · function

```
UVEditorSeamToolLocals::FPathChange::Revert::__anonf3937e900802(TArray<int32>& Path)
```

Лямбда AST · строки 216–218

```
216 Захват лямбды — [this]
217 Вызывает Path.Append(PathVids)
```

<a id="sym-183503"></a>

## UVEditorSeamToolLocals::FPathChange::Revert::__anonf3937e900902

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 222 · function

```
UVEditorSeamToolLocals::FPathChange::Revert::__anonf3937e900902(TArray<int32>& Path)
```

Лямбда AST · строки 222–227

```
222 Захват лямбды — [this]
223 Если (ensure(Path.Num() >= PathVids.Num()))
225   Вызывает Path.SetNum(Path.Num() - PathVids.Num())
```

<a id="sym-183504"></a>

## UVEditorSeamToolLocals::FPathChange::ToString

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 231 · function

```
FString UVEditorSeamToolLocals::FPathChange::ToString() const
```

Возвращает результат TEXT с аргументами "UVEditorSeamToolLocals::FPathChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает TEXT("UVEditorSeamToolLocals::FPathChange")
```

<a id="sym-183505"></a>

## UUVEditorSeamToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 243 · function

```
bool UUVEditorSeamToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 243–246

```
245 Возвращает Targets && Targets->Num() > 0
```

<a id="sym-183506"></a>

## UUVEditorSeamToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 248 · function

```
UInteractiveTool * UUVEditorSeamToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 248–254

```
250 Объявляет — UUVEditorSeamTool* NewTool = NewObject<UUVEditorSeamTool>(SceneState.ToolManager);
251 Вызывает NewTool->SetTargets(*Targets)
253 Возвращает NewTool
```

<a id="sym-183507"></a>

## UUVEditorSeamTool::SetTargets

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 256 · function

```
void UUVEditorSeamTool::SetTargets(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn)
```

Выполняет присваивание Targets из TargetsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 256–259

```
258 Записывает в Targets значение TargetsIn
```

<a id="sym-183508"></a>

## UUVEditorSeamTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 261 · function

```
void UUVEditorSeamTool::Setup()
```

AST · строки 261–488

```
263 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVEditorSeamTool_Setup)
265 Записывает в ToolStartTimeAnalytics значение FDateTime::UtcNow()
267 Объявляет — using namespace UVEditorSeamToolLocals;
269 Вызывает UInteractiveTool::Setup()
273 Вызывает UnwrapMaxDims.SetNum(Targets.Num())
274 Вызывает AppliedMeshMaxDims.SetNum(Targets.Num())
275 Цикл — for (int32 i = 0; i < Targets.Num(); ++i)
277   Записывает в UnwrapMaxDims[i] значение Targets[i]->UnwrapCanonical->GetBounds(true).MaxDim()
278   Записывает в AppliedMeshMaxDims[i] значение Targets[i]->AppliedCanonical->GetBounds(true).MaxDim()
281 Записывает в Settings значение NewObject<UUVEditorSeamToolProperties>()
282 Вызывает Settings->RestoreProperties(this)
283 Вызывает Settings->WatchProperty(Settings->Mode, [&](EUVEditorSeamMode) { OnSeamModeChanged(); })
284 Вызывает AddToolPropertySource(Settings)
286 Объявляет — UContextObjectStore* ContextStore = GetToolManager()->GetContextObjectStore();
287 Записывает в EmitChangeAPI значение ContextStore->FindContext<UUVToolEmitChangeAPI>()
288 Записывает в LivePreviewAPI значение ContextStore->FindContext<UUVToolLivePreviewAPI>()
289 Вызывает checkSlow(EmitChangeAPI && LivePreviewAPI)
292 Записывает в LivePreviewBehaviorSet значение NewObject<UInputBehaviorSet>()
293 Записывает в LivePreviewBehaviorSource значение NewObject<ULocalInputBehaviorSource>()
294 Записывает в LivePreviewBehaviorSource->GetInputBehaviorsFunc значение [this]() { return LivePreviewBehaviorSet; }
298 Объявляет — ULocalSingleClickInputBehavior* UnwrapClickBehavior = NewObject<ULocalSingleClickInputBehavior>();
299 Вызывает UnwrapClickBehavior->Initialize()
302 Вызывает UnwrapClickBehavior->Modifiers.RegisterModifier(-1, FInputDeviceState::IsShiftKeyDown)
303 Записывает в UnwrapClickBehavior->IsHitByClickFunc значение [this](const FInputDeviceRay& InputRay) { FInputRayHit HitResult; HitResult.bHit = Get2DHitVertex(InputRay.WorldRay) != IndexConstants::InvalidID; // We don't bother with the depth since there aren't competing click behaviors return HitResult; }
309 Записывает в UnwrapClickBehavior->OnClickedFunc значение [this](const FInputDeviceRay& ClickPos) { int32 IndexOfMesh = IndexConstants::InvalidID; int32 Vid = Get2DHitVertex(ClickPos.WorldRay, &IndexOfMesh); if (Vid != IndexConstants::InvalidID) { OnMeshVertexClicked(Vid, IndexOfMesh, true); } }
317 Вызывает AddInputBehavior(UnwrapClickBehavior)
319 Объявляет — ULocalMouseHoverBehavior* UnwrapHoverBehavior = NewObject<ULocalMouseHoverBehavior>();
320 Вызывает UnwrapHoverBehavior->Initialize()
321 Записывает в UnwrapHoverBehavior->BeginHitTestFunc значение [this](const FInputDeviceRay& PressPos) { FInputRayHit HitResult; HitResult.bHit = Get2DHitVertex(PressPos.WorldRay) != IndexConstants::InvalidID; // We don't bother with the depth since there aren't competing hover behaviors return HitResult; }
327 Записывает в UnwrapHoverBehavior->OnUpdateHoverFunc значение [this](const FInputDeviceRay& DevicePos) { int32 IndexOfMesh = IndexConstants::InvalidID; int32 Vid = Get2DHitVertex(DevicePos.WorldRay, &IndexOfMesh); if (Vid != IndexConstants::InvalidID) { OnMeshVertexHovered(Vid, IndexOfMesh, true); return true; } return false; }
338 Записывает в UnwrapHoverBehavior->OnEndHoverFunc значение [this]() { ClearHover(); }
342 Вызывает UnwrapHoverBehavior->Modifiers.RegisterModifier(TemporaryModeToggleModifierID, FInputDeviceState::IsShiftKeyDown)
343 Записывает в UnwrapHoverBehavior->OnUpdateModifierStateFunc значение [this](int ModifierID, bool bIsOn) { if (ModifierID == TemporaryModeToggleModifierID && bModeIsTemporarilyToggled != bIsOn) { bModeIsTemporarilyToggled = bIsOn; ClearHover(); UpdateHover(); ResetPreviewColors(); } }
352 Вызывает AddInputBehavior(UnwrapHoverBehavior)
355 Объявляет — ULocalSingleClickInputBehavior* LivePreviewClickBehavior = NewObject<ULocalSingleClickInputBehavior>();
356 Вызывает LivePreviewClickBehavior->Initialize()
359 Вызывает LivePreviewClickBehavior->Modifiers.RegisterModifier(-1, FInputDeviceState::IsShiftKeyDown)
360 Записывает в LivePreviewClickBehavior->IsHitByClickFunc значение [this](const FInputDeviceRay& InputRay) { FInputRayHit HitResult; HitResult.bHit = Get3DHitVertex(InputRay.WorldRay) != IndexConstants::InvalidID; // We don't bother with the depth since there aren't competing click behaviors return HitResult; }
366 Записывает в LivePreviewClickBehavior->OnClickedFunc значение [this](const FInputDeviceRay& ClickPos) { int32 IndexOfMesh = IndexConstants::InvalidID; int32 Vid = Get3DHitVertex(ClickPos.WorldRay, &IndexOfMesh); if (Vid != IndexConstants::InvalidID) { OnMeshVertexClicked(Vid, IndexOfMesh, false); } }
375 Вызывает LivePreviewBehaviorSet->Add(LivePreviewClickBehavior, this)
377 Объявляет — ULocalMouseHoverBehavior* LivePreviewHoverBehavior = NewObject<ULocalMouseHoverBehavior>();
378 Вызывает LivePreviewHoverBehavior->Initialize()
379 Записывает в LivePreviewHoverBehavior->BeginHitTestFunc значение [this](const FInputDeviceRay& PressPos) { FInputRayHit HitResult; HitResult.bHit = Get3DHitVertex(PressPos.WorldRay) != IndexConstants::InvalidID; // We don't bother with the depth since there aren't competing hover behaviors return HitResult; }
385 Записывает в LivePreviewHoverBehavior->OnUpdateHoverFunc значение [this](const FInputDeviceRay& DevicePos) { int32 IndexOfMesh = IndexConstants::InvalidID; int32 Vid = Get3DHitVertex(DevicePos.WorldRay, &IndexOfMesh); if (Vid != IndexConstants::InvalidID) { OnMeshVertexHovered(Vid, IndexOfMesh, false); return true; } return false; }
396 Записывает в LivePreviewHoverBehavior->OnEndHoverFunc значение [this]() { ClearHover(); }
400 Вызывает LivePreviewHoverBehavior->Modifiers.RegisterModifier(TemporaryModeToggleModifierID, FInputDeviceState::IsShiftKeyDown)
401 Записывает в LivePreviewHoverBehavior->OnUpdateModifierStateFunc значение [this](int ModifierID, bool bIsOn) { if (ModifierID == TemporaryModeToggleModifierID && bModeIsTemporarilyToggled != bIsOn) { bModeIsTemporarilyToggled = bIsOn; ClearHover(); UpdateHover(); ResetPreviewColors(); } }
411 Вызывает LivePreviewBehaviorSet->Add(LivePreviewHoverBehavior, this)
414 Если (LivePreviewAPI)
416   Записывает в LivePreviewInputRouter значение LivePreviewAPI->GetLivePreviewInputRouter()
417   Вызывает LivePreviewInputRouter->RegisterSource(LivePreviewBehaviorSource)
421 Записывает в UnwrapGeometry значение NewObject<UPreviewGeometry>()
422 Вызывает UnwrapGeometry->CreateInWorld(Targets[0]->UnwrapPreview->GetWorld(), FTransform::Identity)
424 Записывает в LivePreviewGeometry значение NewObject<UPreviewGeometry>()
425 Вызывает LivePreviewGeometry->CreateInWorld(Targets[0]->AppliedPreview->GetWorld(), FTransform::Identity)
428 Вызывает UnwrapGeometry->AddPointSet(LockedPointSetID)
429 Вызывает UnwrapGeometry->AddLineSet(LockedLineSetID)
430 Вызывает LivePreviewGeometry->AddPointSet(LockedPointSetID)
431 Вызывает LivePreviewGeometry->AddLineSet(LockedLineSetID)
435 Вызывает UnwrapGeometry->AddPointSet(StartPointSetID)
436 Вызывает LivePreviewGeometry->AddPointSet(StartPointSetID)
439 Вызывает UnwrapGeometry->AddPointSet(HoverPointSetID)
440 Вызывает UnwrapGeometry->AddLineSet(HoverLineSetID)
441 Вызывает LivePreviewGeometry->AddPointSet(HoverPointSetID)
442 Вызывает LivePreviewGeometry->AddLineSet(HoverLineSetID)
445 Вызывает LivePreviewGeometry->AddLineSet(ExistingSeamsID)
446 Вызывает ReconstructExistingSeamsVisualization()
449 Объявляет — UUVToolAABBTreeStorage* TreeStore = ContextStore->FindContext<UUVToolAABBTreeStorage>();
450 Если (!TreeStore)
452   Записывает в TreeStore значение NewObject<UUVToolAABBTreeStorage>()
453   Вызывает ContextStore->AddContextObject(TreeStore)
457 Цикл — for (int32 i = 0; i < Targets.Num(); ++i)
459   Объявляет — TSharedPtr<FDynamicMeshAABBTree3> Tree2d = TreeStore->Get(Targets[i]->UnwrapCanonical.Get());
460   Если (!Tree2d)
462     Записывает в Tree2d значение MakeShared<FDynamicMeshAABBTree3>()
463     Вызывает Tree2d->SetMesh(Targets[i]->UnwrapCanonical.Get())
464     Вызывает TreeStore->Set(Targets[i]->UnwrapCanonical.Get(), Tree2d, Targets[i])
466   Вызывает Spatials2D.Add(Tree2d)
468   Объявляет — TSharedPtr<FDynamicMeshAABBTree3> Tree3d = TreeStore->Get(Targets[i]->AppliedCanonical.Get());
469   Если (!Tree3d)
471     Записывает в Tree3d значение MakeShared<FDynamicMeshAABBTree3>()
472     Вызывает Tree3d->SetMesh(Targets[i]->AppliedCanonical.Get())
473     Вызывает TreeStore->Set(Targets[i]->AppliedCanonical.Get(), Tree3d, Targets[i])
475   Вызывает Spatials3D.Add(Tree3d)
478   Вызывает Targets[i]->OnCanonicalModified.AddWeakLambda(this, [this] (UUVEditorToolMeshInput* InputObject, const UUVEditorToolMeshInput::FCanonicalModifiedInfo& Info) { ReconstructExistingSeamsVisualization(); })
484 Вызывает UpdateToolMessage()
487 Записывает в InputTargetAnalytics значение UVEditorAnalytics::CollectTargetAnalytics(Targets)
```

<a id="sym-183509"></a>

## UUVEditorSeamTool::Setup::__anonf3937e900a02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 283 · function

```
UUVEditorSeamTool::Setup::__anonf3937e900a02(EUVEditorSeamMode)
```

Лямбда AST · строки 283–283

```
283 Захват лямбды — [&]
283 Вызывает OnSeamModeChanged()
```

<a id="sym-183510"></a>

## UUVEditorSeamTool::Setup::__anonf3937e900b02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 294 · function

```
UUVEditorSeamTool::Setup::__anonf3937e900b02()
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — [this]
294 Возвращает LivePreviewBehaviorSet
```

<a id="sym-183511"></a>

## UUVEditorSeamTool::Setup::__anonf3937e900c02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 303 · function

```
UUVEditorSeamTool::Setup::__anonf3937e900c02(const FInputDeviceRay& InputRay)
```

Лямбда AST · строки 303–308

```
303 Захват лямбды — [this]
304 Объявляет — FInputRayHit HitResult;
305 Записывает в HitResult.bHit значение Get2DHitVertex(InputRay.WorldRay) != IndexConstants::InvalidID
307 Возвращает HitResult
```

<a id="sym-183512"></a>

## UUVEditorSeamTool::Setup::__anonf3937e900d02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 309 · function

```
UUVEditorSeamTool::Setup::__anonf3937e900d02(const FInputDeviceRay& ClickPos)
```

Лямбда AST · строки 309–316

```
309 Захват лямбды — [this]
310 Объявляет — int32 IndexOfMesh = IndexConstants::InvalidID;
311 Объявляет — int32 Vid = Get2DHitVertex(ClickPos.WorldRay, &IndexOfMesh);
312 Если (Vid != IndexConstants::InvalidID)
314   Вызывает OnMeshVertexClicked(Vid, IndexOfMesh, true)
```

<a id="sym-183513"></a>

## UUVEditorSeamTool::Setup::__anonf3937e900e02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 321 · function

```
UUVEditorSeamTool::Setup::__anonf3937e900e02(const FInputDeviceRay& PressPos)
```

Лямбда AST · строки 321–326

```
321 Захват лямбды — [this]
322 Объявляет — FInputRayHit HitResult;
323 Записывает в HitResult.bHit значение Get2DHitVertex(PressPos.WorldRay) != IndexConstants::InvalidID
325 Возвращает HitResult
```

<a id="sym-183514"></a>

## UUVEditorSeamTool::Setup::__anonf3937e900f02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 328 · function

```
UUVEditorSeamTool::Setup::__anonf3937e900f02(const FInputDeviceRay& DevicePos)
```

Лямбда AST · строки 328–337

```
327 Захват лямбды — [this]
329 Объявляет — int32 IndexOfMesh = IndexConstants::InvalidID;
330 Объявляет — int32 Vid = Get2DHitVertex(DevicePos.WorldRay, &IndexOfMesh);
331 Если (Vid != IndexConstants::InvalidID)
333   Вызывает OnMeshVertexHovered(Vid, IndexOfMesh, true)
334   Возвращает true
336 Возвращает false
```

<a id="sym-183515"></a>

## UUVEditorSeamTool::Setup::__anonf3937e901002

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 339 · function

```
UUVEditorSeamTool::Setup::__anonf3937e901002()
```

Лямбда AST · строки 339–341

```
338 Захват лямбды — [this]
340 Вызывает ClearHover()
```

<a id="sym-183516"></a>

## UUVEditorSeamTool::Setup::__anonf3937e901102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 343 · function

```
UUVEditorSeamTool::Setup::__anonf3937e901102(int ModifierID, bool bIsOn)
```

Лямбда AST · строки 343–351

```
343 Захват лямбды — [this]
344 Если (ModifierID == TemporaryModeToggleModifierID && bModeIsTemporarilyToggled != bIsOn)
346   Записывает в bModeIsTemporarilyToggled значение bIsOn
347   Вызывает ClearHover()
348   Вызывает UpdateHover()
349   Вызывает ResetPreviewColors()
```

<a id="sym-183517"></a>

## UUVEditorSeamTool::Setup::__anonf3937e901202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 360 · function

```
UUVEditorSeamTool::Setup::__anonf3937e901202(const FInputDeviceRay& InputRay)
```

Лямбда AST · строки 360–365

```
360 Захват лямбды — [this]
361 Объявляет — FInputRayHit HitResult;
362 Записывает в HitResult.bHit значение Get3DHitVertex(InputRay.WorldRay) != IndexConstants::InvalidID
364 Возвращает HitResult
```

<a id="sym-183518"></a>

## UUVEditorSeamTool::Setup::__anonf3937e901302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 366 · function

```
UUVEditorSeamTool::Setup::__anonf3937e901302(const FInputDeviceRay& ClickPos)
```

Лямбда AST · строки 366–373

```
366 Захват лямбды — [this]
367 Объявляет — int32 IndexOfMesh = IndexConstants::InvalidID;
368 Объявляет — int32 Vid = Get3DHitVertex(ClickPos.WorldRay, &IndexOfMesh);
369 Если (Vid != IndexConstants::InvalidID)
371   Вызывает OnMeshVertexClicked(Vid, IndexOfMesh, false)
```

<a id="sym-183519"></a>

## UUVEditorSeamTool::Setup::__anonf3937e901402

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 379 · function

```
UUVEditorSeamTool::Setup::__anonf3937e901402(const FInputDeviceRay& PressPos)
```

Лямбда AST · строки 379–384

```
379 Захват лямбды — [this]
380 Объявляет — FInputRayHit HitResult;
381 Записывает в HitResult.bHit значение Get3DHitVertex(PressPos.WorldRay) != IndexConstants::InvalidID
383 Возвращает HitResult
```

<a id="sym-183520"></a>

## UUVEditorSeamTool::Setup::__anonf3937e901502

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 386 · function

```
UUVEditorSeamTool::Setup::__anonf3937e901502(const FInputDeviceRay& DevicePos)
```

Лямбда AST · строки 386–395

```
385 Захват лямбды — [this]
387 Объявляет — int32 IndexOfMesh = IndexConstants::InvalidID;
388 Объявляет — int32 Vid = Get3DHitVertex(DevicePos.WorldRay, &IndexOfMesh);
389 Если (Vid != IndexConstants::InvalidID)
391   Вызывает OnMeshVertexHovered(Vid, IndexOfMesh, false)
392   Возвращает true
394 Возвращает false
```

<a id="sym-183521"></a>

## UUVEditorSeamTool::Setup::__anonf3937e901602

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 397 · function

```
UUVEditorSeamTool::Setup::__anonf3937e901602()
```

Лямбда AST · строки 397–399

```
396 Захват лямбды — [this]
398 Вызывает ClearHover()
```

<a id="sym-183522"></a>

## UUVEditorSeamTool::Setup::__anonf3937e901702

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 402 · function

```
UUVEditorSeamTool::Setup::__anonf3937e901702(int ModifierID, bool bIsOn)
```

Лямбда AST · строки 402–410

```
401 Захват лямбды — [this]
403 Если (ModifierID == TemporaryModeToggleModifierID && bModeIsTemporarilyToggled != bIsOn)
405   Записывает в bModeIsTemporarilyToggled значение bIsOn
406   Вызывает ClearHover()
407   Вызывает UpdateHover()
408   Вызывает ResetPreviewColors()
```

<a id="sym-183523"></a>

## UUVEditorSeamTool::Setup::__anonf3937e901802

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 479 · function

```
UUVEditorSeamTool::Setup::__anonf3937e901802(UUVEditorToolMeshInput* InputObject, const UUVEditorToolMeshInput::FCanonicalModifiedInfo& Info)
```

Лямбда AST · строки 479–481

```
478 Захват лямбды — [this]
480 Вызывает ReconstructExistingSeamsVisualization()
```

<a id="sym-183524"></a>

## UUVEditorSeamTool::ReconstructExistingSeamsVisualization

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 490 · function

```
void UUVEditorSeamTool::ReconstructExistingSeamsVisualization()
```

AST · строки 490–516

```
492 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVEditorSeamTool_ReconstructExistingSeamsVisualization)
494 Объявляет — using namespace UVEditorSeamToolLocals;
496 Объявляет — ULineSetComponent* SeamLines = LivePreviewGeometry->FindLineSet(ExistingSeamsID);
497 Вызывает SeamLines->Clear()
498 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
500   Объявляет — FDynamicMesh3* Mesh = Target->AppliedCanonical.Get();
501   Объявляет — FDynamicMeshUVOverlay* Overlay = Target->AppliedCanonical->Attributes()->GetUVLayer(Target->UVLayerIndex);
502   Объявляет — FTransform Transform = Target->AppliedPreview->PreviewMesh->GetTransform();
503   Перебор — for (int32 Eid : Mesh->EdgeIndicesItr())
505     Если (Overlay->IsSeamEdge(Eid))
507       Объявляет — FIndex2i EdgeVids = Mesh->GetEdgeV(Eid);
508       Вызывает SeamLines->AddLine((FVector)Transform.TransformPosition(Mesh->GetVertex(EdgeVids.A)), (FVector)Transform.TransformPosition(Mesh->GetVertex(EdgeVids.B)), FUVEditorUXSettings::LivePreviewExistingSeamColor, FUVEditorUXSettings::LivePreviewExistingSeamThickness, FUVEditorUXSettings::LivePreviewExistingSeamDepthBias)
```

<a id="sym-183525"></a>

## UUVEditorSeamTool::ReconstructLockedPathVisualization

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 518 · function

```
void UUVEditorSeamTool::ReconstructLockedPathVisualization()
```

AST · строки 518–557

```
520 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVEditorSeamTool_ReconstructLockedPathVisualization)
522 Объявляет — using namespace UVEditorSeamToolLocals;
524 Объявляет — UPointSetComponent* UnwrapPointSet = UnwrapGeometry->FindPointSet(LockedPointSetID);
525 Объявляет — UPointSetComponent* AppliedPointSet = LivePreviewGeometry->FindPointSet(LockedPointSetID);
526 Объявляет — ULineSetComponent* UnwrapLineSet = UnwrapGeometry->FindLineSet(LockedLineSetID);
527 Объявляет — ULineSetComponent* AppliedLineSet = LivePreviewGeometry->FindLineSet(LockedLineSetID);
528 Объявляет — UPointSetComponent* UnwrapStartPoints = UnwrapGeometry->FindPointSet(StartPointSetID);
529 Объявляет — UPointSetComponent* AppliedStartPoints = LivePreviewGeometry->FindPointSet(StartPointSetID);
531 Вызывает UnwrapLineSet->Clear()
532 Вызывает AppliedLineSet->Clear()
533 Вызывает UnwrapPointSet->Clear()
534 Вызывает AppliedPointSet->Clear()
535 Вызывает UnwrapStartPoints->Clear()
536 Вызывает AppliedStartPoints->Clear()
538 Если (ClickedMeshIndex != IndexConstants::InvalidID)
540   Объявляет — UUVEditorToolMeshInput* ClickedTarget = Targets[ClickedMeshIndex];
542   Вызывает AddDisplayedPath(ClickedTarget, UnwrapLineSet, AppliedLineSet, LockedPath, false, IsInJoinMode(), GetLockedPathColor(), FUVEditorUXSettings::ToolLockedPathThickness, FUVEditorUXSettings::ToolLockedPathDepthBias)
547   Объявляет — TArray<int32> UnwrapVids;
548   Вызывает ClickedTarget->AppliedVidToUnwrapVids(LastLockedAppliedVid, UnwrapVids)
549   Вызывает AddDisplayedPoints(ClickedTarget, UnwrapPointSet, AppliedPointSet, LastLockedAppliedVid, UnwrapVids, GetLockedPathColor(), FUVEditorUXSettings::ToolLockedPathDepthBias)
552   Вызывает UnwrapVids.Reset()
553   Вызывает ClickedTarget->AppliedVidToUnwrapVids(SeamStartAppliedVid, UnwrapVids)
554   Вызывает AddDisplayedPoints(ClickedTarget, UnwrapStartPoints, AppliedStartPoints, SeamStartAppliedVid, UnwrapVids, GetLockedPathColor(), FUVEditorUXSettings::ToolLockedPathDepthBias)
```

<a id="sym-183526"></a>

## UUVEditorSeamTool::UpdateToolMessage

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 559 · function

```
void UUVEditorSeamTool::UpdateToolMessage()
```

AST · строки 559–576

```
561 Выбор ветви — switch (State)
563   Ветка EState::WaitingToStart
564     Вызывает GetToolManager()->DisplayMessage(LOCTEXT("StartSeamMessage", "Click to start a seam in the 2D or 3D viewport."), EToolMessageLevel::UserNotification)
566     Выходит из ближайшего цикла или switch — break;
567   Ветка EState::SeamInProgress
568     Вызывает GetToolManager()->DisplayMessage(LOCTEXT("CompleteSeamMessage", "To complete the seam, press Enter or click either on the first or the last point. Press Esc to cancel."), EToolMessageLevel::UserNotification)
570     Выходит из ближайшего цикла или switch — break;
571   Ветка default
572     Вызывает ensure(false)
573     Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserNotification)
574     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-183527"></a>

## UUVEditorSeamTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 578 · function

```
void UUVEditorSeamTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 578–619

```
580 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVEditorSeamTool_Shutdown)
582 Если (LivePreviewInputRouter.IsValid())
586   Вызывает LivePreviewInputRouter->DeregisterSource(LivePreviewBehaviorSource)
590 Если (ShutdownType != EToolShutdownType::Cancel && LockedPath.Num() > 0)
592   Вызывает ApplySeam(LockedPath)
595 Вызывает UInteractiveTool::Shutdown(ShutdownType)
597 Записывает в EmitChangeAPI значение nullptr
598 Записывает в LivePreviewAPI значение nullptr
600 Вызывает LivePreviewBehaviorSet->RemoveAll()
601 Записывает в LivePreviewBehaviorSet значение nullptr
602 Записывает в LivePreviewBehaviorSource значение nullptr
604 Вызывает UnwrapGeometry->Disconnect()
605 Вызывает LivePreviewGeometry->Disconnect()
606 Записывает в UnwrapGeometry значение nullptr
607 Записывает в LivePreviewGeometry значение nullptr
609 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
611   Вызывает Target->OnCanonicalModified.RemoveAll(this)
614 Вызывает Spatials2D.Reset()
615 Вызывает Spatials3D.Reset()
618 Вызывает RecordAnalytics()
```

<a id="sym-183528"></a>

## UUVEditorSeamTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 621 · function

```
void UUVEditorSeamTool::OnTick(float DeltaTime)
```

AST · строки 621–640

```
623 Объявляет — using namespace UVEditorSeamToolLocals;
625 Если (LivePreviewAPI)
627   Вызывает LivePreviewAPI->GetLivePreviewCameraState(LivePreviewCameraState)
632 Вызывает UpdateHover()
635 Если (ClickedVid != IndexConstants::InvalidID)
637   Вызывает ApplyClick()
638   Записывает в ClickedVid значение IndexConstants::InvalidID
```

<a id="sym-183529"></a>

## UUVEditorSeamTool::UpdateHover

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 642 · function

```
void UUVEditorSeamTool::UpdateHover()
```

AST · строки 642–722

```
644 Объявляет — using namespace UVEditorSeamToolLocals;
646 Если (bLastHoverVidWasFromUnwrap == bHoverVidIsFromUnwrap && LastHoverMeshIndex == HoverMeshIndex && LastHoverVid == HoverVid)
650   Завершает вызов без значения
653 Записывает в bLastHoverVidWasFromUnwrap значение bHoverVidIsFromUnwrap
654 Записывает в LastHoverMeshIndex значение HoverMeshIndex
655 Записывает в LastHoverVid значение HoverVid
657 Вызывает ClearHover(false)
659 Если (HoverVid == IndexConstants::InvalidID)
661   Завершает вызов без значения
664 Объявляет — int32 AppliedVid = bHoverVidIsFromUnwrap ? Targets[HoverMeshIndex]->UnwrapVidToAppliedVid(HoverVid) : HoverVid;
665 Объявляет — TArray<int32> UnwrapVids;
666 Вызывает Targets[HoverMeshIndex]->AppliedVidToUnwrapVids(AppliedVid, UnwrapVids)
668 Объявляет — UPointSetComponent* UnwrapPointSet = UnwrapGeometry->FindPointSet(HoverPointSetID);
669 Объявляет — UPointSetComponent* AppliedPointSet = LivePreviewGeometry->FindPointSet(HoverPointSetID);
671 Если (State == EState::WaitingToStart)
674   Вызывает AddDisplayedPoints(Targets[HoverMeshIndex], UnwrapPointSet, AppliedPointSet, AppliedVid, UnwrapVids, GetExtendPathColor(), FUVEditorUXSettings::ToolExtendPathDepthBias)
676   Завершает вызов без значения
680 Объявляет — TArray<int32> NewPathVids;
681 Если (AppliedVid != LastLockedAppliedVid)
683   Если (bHoverVidIsFromUnwrap)
685     Объявляет — TArray<int32> LastLockedUnwrapVids;
686     Вызывает Targets[HoverMeshIndex]->AppliedVidToUnwrapVids(LastLockedAppliedVid, LastLockedUnwrapVids)
687     Вызывает GetVidPath(*Targets[HoverMeshIndex], bHoverVidIsFromUnwrap, LastLockedUnwrapVids, HoverVid, NewPathVids)
690   Иначе
692     Вызывает ensure(LastLockedAppliedVid != IndexConstants::InvalidID)
693     Вызывает GetVidPath(*Targets[HoverMeshIndex], bHoverVidIsFromUnwrap, { LastLockedAppliedVid }, HoverVid, NewPathVids)
699 Если (NewPathVids.Num() > 0)
701   Объявляет — ULineSetComponent* UnwrapLineSet = UnwrapGeometry->FindLineSet(HoverLineSetID);
702   Объявляет — ULineSetComponent* AppliedLineSet = LivePreviewGeometry->FindLineSet(HoverLineSetID);
703   Вызывает AddDisplayedPath(Targets[HoverMeshIndex], UnwrapLineSet, AppliedLineSet, NewPathVids, bHoverVidIsFromUnwrap, IsInJoinMode(), GetExtendPathColor(), FUVEditorUXSettings::ToolExtendPathThickness, FUVEditorUXSettings::ToolExtendPathDepthBias)
709 Если (AppliedVid == LastLockedAppliedVid || AppliedVid == SeamStartAppliedVid)
711   Записывает в bCompletionColorOverride значение true
712   Вызывает ResetPreviewColors()
714 Иначе
714   Если (NewPathVids.Num() > 0)
719     Вызывает AddDisplayedPoints(Targets[HoverMeshIndex], UnwrapPointSet, AppliedPointSet, AppliedVid, UnwrapVids, GetExtendPathColor(), FUVEditorUXSettings::ToolExtendPathDepthBias)
```

<a id="sym-183530"></a>

## UUVEditorSeamTool::ClearHover

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 724 · function

```
void UUVEditorSeamTool::ClearHover(bool bClearHoverInfo)
```

AST · строки 724–746

```
726 Объявляет — using namespace UVEditorSeamToolLocals;
728 Вызывает UnwrapGeometry->FindPointSet(HoverPointSetID)->Clear()
729 Вызывает LivePreviewGeometry->FindPointSet(HoverPointSetID)->Clear()
730 Вызывает UnwrapGeometry->FindLineSet(HoverLineSetID)->Clear()
731 Вызывает LivePreviewGeometry->FindLineSet(HoverLineSetID)->Clear()
733 Если (bClearHoverInfo)
735   Записывает в HoverVid значение IndexConstants::InvalidID
736   Записывает в HoverMeshIndex значение IndexConstants::InvalidID
737   Записывает в LastHoverVid значение HoverVid
738   Записывает в LastHoverMeshIndex значение HoverMeshIndex
741 Если (bCompletionColorOverride)
743   Записывает в bCompletionColorOverride значение false
744   Вызывает ResetPreviewColors()
```

<a id="sym-183531"></a>

## UUVEditorSeamTool::ResetPreviewColors

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 748 · function

```
void UUVEditorSeamTool::ResetPreviewColors()
```

AST · строки 748–769

```
750 Объявляет — using namespace UVEditorSeamToolLocals;
752 Объявляет — FColor Color = bCompletionColorOverride ? FUVEditorUXSettings::ToolCompletionPathColor : GetExtendPathColor();
755 Вызывает UnwrapGeometry->FindPointSet(HoverPointSetID)->SetAllPointsColor(Color)
756 Вызывает LivePreviewGeometry->FindPointSet(HoverPointSetID)->SetAllPointsColor(Color)
757 Вызывает UnwrapGeometry->FindLineSet(HoverLineSetID)->SetAllLinesColor(Color)
758 Вызывает LivePreviewGeometry->FindLineSet(HoverLineSetID)->SetAllLinesColor(Color)
760 Записывает в Color значение bCompletionColorOverride ? FUVEditorUXSettings::ToolCompletionPathColor : GetLockedPathColor()
763 Вызывает UnwrapGeometry->FindPointSet(LockedPointSetID)->SetAllPointsColor(Color)
764 Вызывает LivePreviewGeometry->FindPointSet(LockedPointSetID)->SetAllPointsColor(Color)
765 Вызывает UnwrapGeometry->FindLineSet(LockedLineSetID)->SetAllLinesColor(Color)
766 Вызывает LivePreviewGeometry->FindLineSet(LockedLineSetID)->SetAllLinesColor(Color)
767 Вызывает UnwrapGeometry->FindPointSet(StartPointSetID)->SetAllPointsColor(Color)
768 Вызывает LivePreviewGeometry->FindPointSet(StartPointSetID)->SetAllPointsColor(Color)
```

<a id="sym-183532"></a>

## UUVEditorSeamTool::ApplyClick

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 771 · function

```
void UUVEditorSeamTool::ApplyClick()
```

AST · строки 771–875

```
773 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVEditorSeamTool_ApplyClick)
775 Объявляет — using namespace UVEditorSeamToolLocals;
777 Вызывает ClearHover()
779 Объявляет — UUVEditorToolMeshInput* ClickedTarget = Targets[ClickedMeshIndex];
780 Объявляет — FTransform AppliedTransform = ClickedTarget->AppliedPreview->PreviewMesh->GetTransform();
782 Объявляет — int32 AppliedVid = bClickWasInUnwrap ? ClickedTarget->UnwrapVidToAppliedVid(ClickedVid) : ClickedVid;
783 Объявляет — TArray<int32> UnwrapVids;
784 Вызывает ClickedTarget->AppliedVidToUnwrapVids(AppliedVid, UnwrapVids)
786 Если (State == EState::WaitingToStart)
788   Записывает в SeamStartAppliedVid значение AppliedVid
789   Записывает в LastLockedAppliedVid значение SeamStartAppliedVid
791   Объявляет — UPointSetComponent* UnwrapPointSet = UnwrapGeometry->FindPointSet(StartPointSetID);
792   Объявляет — UPointSetComponent* AppliedPointSet = LivePreviewGeometry->FindPointSet(StartPointSetID);
793   Вызывает AddDisplayedPoints(ClickedTarget, UnwrapPointSet, AppliedPointSet, AppliedVid, UnwrapVids, GetLockedPathColor(), FUVEditorUXSettings::ToolLockedPathDepthBias)
796   Вызывает LockedPath.Add(AppliedVid)
797   Вызывает EmitChangeAPI->EmitToolDependentChange(this, MakeUnique<FPathChange>(LockedPath, false, ClickedMeshIndex), EditSeamTransactionName)
801   Записывает в State значение EState::SeamInProgress
802   Вызывает UpdateToolMessage()
803   Завершает вызов без значения
808 Объявляет — TArray<int32> VidPath;
809 Объявляет — TArray<int32>* AppliedVidPath = &VidPath;
810 Объявляет — TArray<int32> TempStorage;
811 Если (bClickWasInUnwrap)
813   Объявляет — TArray<int32> LastLockedUnwrapVids;
814   Вызывает ClickedTarget->AppliedVidToUnwrapVids(LastLockedAppliedVid, LastLockedUnwrapVids)
815   Вызывает GetVidPath(*ClickedTarget, bClickWasInUnwrap, LastLockedUnwrapVids, ClickedVid, VidPath)
816   Перебор — for (int32 Vid : VidPath)
818     Вызывает TempStorage.Add(ClickedTarget->UnwrapVidToAppliedVid(Vid))
820   Записывает в AppliedVidPath значение &TempStorage
822 Иначе
824   Вызывает GetVidPath(*ClickedTarget, bClickWasInUnwrap, { LastLockedAppliedVid }, ClickedVid, VidPath)
827 Если (VidPath.Num() == 0)
830   Завершает вызов без значения
834 Если (AppliedVid == LastLockedAppliedVid || AppliedVid == SeamStartAppliedVid)
839   Объявляет — TArray<int32> SeamVids = LockedPath;
840   Если (ensure(SeamVids.Num() > 0))
842     Вызывает SeamVids.Pop()
844   Вызывает SeamVids.Append(*AppliedVidPath)
846   Вызывает ApplySeam(SeamVids)
847   Завершает вызов без значения
851 Если (ensure(LockedPath.Num() > 0))
853   Вызывает LockedPath.Pop()
855 Вызывает LockedPath.Append(*AppliedVidPath)
857 Объявляет — UPointSetComponent* UnwrapPointSet = UnwrapGeometry->FindPointSet(LockedPointSetID);
858 Объявляет — UPointSetComponent* AppliedPointSet = LivePreviewGeometry->FindPointSet(LockedPointSetID);
859 Объявляет — ULineSetComponent* UnwrapLineSet = UnwrapGeometry->FindLineSet(LockedLineSetID);
860 Объявляет — ULineSetComponent* AppliedLineSet = LivePreviewGeometry->FindLineSet(LockedLineSetID);
861 Вызывает AddDisplayedPath(ClickedTarget, UnwrapLineSet, AppliedLineSet, VidPath, bClickWasInUnwrap, IsInJoinMode(), GetLockedPathColor(), FUVEditorUXSettings::ToolLockedPathThickness, FUVEditorUXSettings::ToolLockedPathDepthBias)
865 Вызывает UnwrapPointSet->Clear()
866 Вызывает AppliedPointSet->Clear()
867 Вызывает AddDisplayedPoints(ClickedTarget, UnwrapPointSet, AppliedPointSet, AppliedVid, UnwrapVids, GetLockedPathColor(), FUVEditorUXSettings::ToolLockedPathDepthBias)
870 Вызывает EmitChangeAPI->EmitToolDependentChange(this, MakeUnique<FPathChange>(*AppliedVidPath, false, ClickedMeshIndex, true), EditSeamTransactionName)
874 Записывает в LastLockedAppliedVid значение AppliedVid
```

<a id="sym-183533"></a>

## UUVEditorSeamTool::ApplySeam

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 877 · function

```
void UUVEditorSeamTool::ApplySeam(const TArray<int32> & AppliedVidsIn)
```

AST · строки 877–947

```
879 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVEditorSeamTool_ApplySeam)
881 Объявляет — using namespace UVEditorSeamToolLocals;
883 Объявляет — UUVEditorToolMeshInput* ClickedTarget = Targets[ClickedMeshIndex];
885 Объявляет — FDynamicMeshUVOverlay* UVOverlay = ClickedTarget->AppliedCanonical.Get()->Attributes()->GetUVLayer(ClickedTarget->UVLayerIndex);
886 Объявляет — FDynamicMeshUVEditor UVEditor(ClickedTarget->AppliedCanonical.Get(), UVOverlay);
892 Объявляет — TSet<int32> EidSet;
893 Цикл — for (int32 i = 0; i < AppliedVidsIn.Num() - 1; ++i)
895   Объявляет — int32 Eid = ClickedTarget->AppliedCanonical->FindEdge(AppliedVidsIn[i], AppliedVidsIn[i + 1]);
896   Если (ensure(Eid != IndexConstants::InvalidID))
898     Вызывает EidSet.Add(Eid)
902 Объявляет — TSet<int32> TidSet;
903 Объявляет — TArray<int32> VidSet;
904 Если (IsInJoinMode())
906   Вызывает UVEditor.RemoveSeamsAtEdges(EidSet)
909   Перебор — for (int32 Vid : AppliedVidsIn)
911     Объявляет — FDynamicMesh3::FLocalIntArray VertTids;
912     Вызывает ClickedTarget->AppliedCanonical->GetVtxTriangles(Vid, VertTids)
913     Вызывает TidSet.Append(VertTids)
916 Иначе
918   Объявляет — FUVEditResult UVEditResult;
919   Вызывает UVEditor.CreateSeamsAtEdges(EidSet, &UVEditResult)
921   Перебор — for (int32 UnwrapVid : UVEditResult.NewUVElements)
923     Объявляет — FDynamicMesh3::FLocalIntArray VertTids;
924     Вызывает ClickedTarget->AppliedCanonical->GetVtxTriangles(ClickedTarget->UnwrapVidToAppliedVid(UnwrapVid), VertTids)
925     Вызывает TidSet.Append(VertTids)
927   Записывает в VidSet значение UVEditResult.NewUVElements
930 Объявляет — FDynamicMeshChangeTracker ChangeTracker(ClickedTarget->UnwrapCanonical.Get());
931 Вызывает ChangeTracker.BeginChange()
932 Вызывает ChangeTracker.SaveTriangles(TidSet, true)
934 Объявляет — TArray<int32> AppliedTids = TidSet.Array();
935 Вызывает ClickedTarget->UpdateAllFromAppliedCanonical(&VidSet, &AppliedTids, &AppliedTids)
936 Вызывает Spatials2D[ClickedMeshIndex]->Build()
939 Вызывает EmitChangeAPI->BeginUndoTransaction(ApplySeamTransactionName)
941 Вызывает ClearLockedPath()
942 Вызывает EmitChangeAPI->EmitToolIndependentUnwrapCanonicalChange( ClickedTarget, ChangeTracker.EndChange(), EditSeamTransactionName)
944 Вызывает EmitChangeAPI->EndUndoTransaction()
946 Вызывает ReconstructExistingSeamsVisualization()
```

<a id="sym-183534"></a>

## UUVEditorSeamTool::ClearLockedPath

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 949 · function

```
void UUVEditorSeamTool::ClearLockedPath(bool bEmitChange)
```

AST · строки 949–979

```
951 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVEditorSeamTool_ClearLockedPath)
953 Объявляет — using namespace UVEditorSeamToolLocals;
955 Если (bEmitChange)
957   Вызывает EmitChangeAPI->EmitToolDependentChange(this, MakeUnique<FPathChange>(LockedPath, true, ClickedMeshIndex), EditSeamTransactionName)
961 Вызывает LockedPath.Reset()
963 Вызывает UnwrapGeometry->FindPointSet(LockedPointSetID)->Clear()
964 Вызывает LivePreviewGeometry->FindPointSet(LockedPointSetID)->Clear()
965 Вызывает UnwrapGeometry->FindLineSet(LockedLineSetID)->Clear()
966 Вызывает LivePreviewGeometry->FindLineSet(LockedLineSetID)->Clear()
967 Вызывает UnwrapGeometry->FindPointSet(StartPointSetID)->Clear()
968 Вызывает LivePreviewGeometry->FindPointSet(StartPointSetID)->Clear()
970 Вызывает ClearHover()
972 Записывает в ClickedMeshIndex значение IndexConstants::InvalidID
973 Записывает в ClickedVid значение IndexConstants::InvalidID
974 Записывает в SeamStartAppliedVid значение IndexConstants::InvalidID
975 Записывает в LastLockedAppliedVid значение IndexConstants::InvalidID
977 Записывает в State значение EState::WaitingToStart
978 Вызывает UpdateToolMessage()
```

<a id="sym-183535"></a>

## UUVEditorSeamTool::Get2DHitVertex

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 981 · function

```
int32 UUVEditorSeamTool::Get2DHitVertex(const FRay & WorldRayIn,int32 * IndexOf2DSpatialOut)
```

AST · строки 981–1059

```
983 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVEditorSeamTool_Get2DHitVertex)
985 Если (!ensure(WorldRayIn.Direction.Z != 0))
987   Возвращает IndexConstants::InvalidID
991 Объявляет — double PlaneHitT = WorldRayIn.Origin.Z / -WorldRayIn.Direction.Z;
992 Объявляет — FVector3d PlanePoint = WorldRayIn.PointAt(PlaneHitT);
994 Объявляет — int32 Result = IndexConstants::InvalidID;
995 Если (State == EState::WaitingToStart)
1000   Объявляет — double Tolerance = ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD() * WorldRayIn.Origin.Z / 45;
1002   Объявляет — double MinDistSquared = TNumericLimits<double>::Max();
1003   Цикл — for (int32 i = 0; i < Spatials2D.Num(); ++i)
1005     Объявляет — double DistSquared = TNumericLimits<double>::Max();
1006     Объявляет — int32 Vid = Spatials2D[i]->FindNearestVertex(PlanePoint, DistSquared, Tolerance);
1008     Если (DistSquared >= 0 && DistSquared < MinDistSquared)
1010       Записывает в MinDistSquared значение DistSquared
1011       Записывает в Result значение Vid
1012       Если (IndexOf2DSpatialOut)
1014         Записывает в *IndexOf2DSpatialOut значение i
1019 Иначе
1019   Если (State == EState::SeamInProgress)
1033     Объявляет — double Distance = -1;
1034     Объявляет — int32 Tid = Spatials2D[ClickedMeshIndex]->FindNearestTriangle(PlanePoint, Distance);
1035     Если (Distance >= 0)
1037       Объявляет — TArray<FVector3d> VertPositions;
1038       Вызывает VertPositions.SetNum(3)
1039       Вызывает Targets[ClickedMeshIndex]->UnwrapCanonical->GetTriVertices(Tid, VertPositions[0], VertPositions[1], VertPositions[2])
1040       Объявляет — FIndex3i Vids = Targets[ClickedMeshIndex]->UnwrapCanonical->GetTriangle(Tid);
1041       Записывает в Distance значение TNumericLimits<double>::Max()
1042       Цикл — for (uint32 VIndex = 0; VIndex < 3; ++VIndex)
1044         Если (FVector3d::DistSquared(VertPositions[VIndex], PlanePoint) < Distance)
1046           Записывает в Distance значение FVector3d::DistSquared(VertPositions[VIndex], PlanePoint)
1047           Записывает в Result значение Vids[VIndex]
1051       Если (IndexOf2DSpatialOut)
1053         Записывает в *IndexOf2DSpatialOut значение ClickedMeshIndex
1058 Возвращает Result
```

<a id="sym-183536"></a>

## UUVEditorSeamTool::Get3DHitVertex

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1061 · function

```
int32 UUVEditorSeamTool::Get3DHitVertex(const FRay & WorldRayIn,int32 * IndexOf3DSpatialOut)
```

AST · строки 1061–1173

```
1063 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVEditorSeamTool_Get3DHitVertex)
1068 Объявляет — auto GetBestSnappedVert = [this](FDynamicMeshAABBTree3& Tree, const FTransform& MeshTransform, const FVector3d& HitPoint, int32 Tid, double& BestSnapMetricOut) { const FDynamicMesh3* Mesh = Tree.GetMesh(); FIndex3i TriVids = Mesh->GetTriangle(Tid); double Unused = 0; // dummy variable for function call int32 VidCandidates[4] = { TriVids.A, TriVids.B, TriVids.C, Tree.FindNearestVertex(HitPoint, Unused) }; FVector3d VertCandidates[4]; Mesh->GetTriVertices(Tid, VertCandidates[0], VertCandidates[1], VertCandidates[2]); VertCandidates[3] = Mesh->GetVertex(VidCandidates[3]); BestSnapMetricOut = TNumericLimits<double>::Max(); int32 BestVid = IndexConstants::InvalidID; for (int i = 0; i < 3; ++i) { double SnapMetric = ToolSceneQueriesUtil::PointSnapMetric( LivePreviewCameraState, HitPoint, MeshTransform.TransformPosition(VertCandidates[i])); if (SnapMetric < BestSnapMetricOut) { BestSnapMetricOut = SnapMetric; BestVid = VidCandidates[i]; } } return BestVid; };
1099 Если (State == EState::WaitingToStart)
1102   Объявляет — int32 IndexOfBestSpatial = IndexConstants::InvalidID;
1103   Объявляет — double BestRayT = TNumericLimits<double>::Max();
1104   Объявляет — int32 BestTid = IndexConstants::InvalidID;
1105   Цикл — for (int32 i = 0; i < Spatials3D.Num(); ++i)
1107     Объявляет — FTransform Transform = Targets[i]->AppliedPreview->PreviewMesh->GetTransform();
1108     Объявляет — FRay3d LocalRay( (FVector3d)Transform.InverseTransformPosition(WorldRayIn.Origin), (FVector3d)Transform.InverseTransformVector(WorldRayIn.Direction));
1112     Объявляет — int32 Tid = IndexConstants::InvalidID;
1113     Объявляет — double RayT = TNumericLimits<double>::Max();
1114     Если (Spatials3D[i]->FindNearestHitTriangle(LocalRay, RayT, Tid))
1116       Если (RayT >= 0 && RayT < BestRayT)
1118         Записывает в BestRayT значение RayT
1119         Записывает в BestTid значение Tid
1120         Записывает в IndexOfBestSpatial значение i
1125   Если (BestTid == IndexConstants::InvalidID)
1128     Возвращает IndexConstants::InvalidID
1132   Объявляет — double BestSnapMetric = TNumericLimits<double>::Max();
1133   Объявляет — FTransform Transform = Targets[IndexOfBestSpatial]->AppliedPreview->PreviewMesh->GetTransform();
1134   Объявляет — int32 BestVid = GetBestSnappedVert(*Spatials3D[IndexOfBestSpatial], Transform, WorldRayIn.PointAt(BestRayT), BestTid, BestSnapMetric);
1137   Если (BestSnapMetric <= ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD())
1139     Если (IndexOf3DSpatialOut)
1141       Записывает в *IndexOf3DSpatialOut значение IndexOfBestSpatial
1143     Возвращает BestVid
1145   Возвращает IndexConstants::InvalidID
1147 Иначе
1147   Если (State == EState::SeamInProgress)
1150     Объявляет — FTransform Transform = Targets[ClickedMeshIndex]->AppliedPreview->PreviewMesh->GetTransform();
1151     Объявляет — FRay3d LocalRay( (FVector3d)Transform.InverseTransformPosition(WorldRayIn.Origin), (FVector3d)Transform.InverseTransformVector(WorldRayIn.Direction));
1155     Объявляет — double RayT = TNumericLimits<double>::Max();
1156     Объявляет — int32 Tid = IndexConstants::InvalidID;
1157     Если (Spatials3D[ClickedMeshIndex]->FindNearestHitTriangle(LocalRay, RayT, Tid))
1159       Объявляет — double BestSnapMetric = TNumericLimits<double>::Max();
1160       Если (IndexOf3DSpatialOut)
1162         Записывает в *IndexOf3DSpatialOut значение ClickedMeshIndex
1164       Возвращает GetBestSnappedVert(*Spatials3D[ClickedMeshIndex], Transform, WorldRayIn.PointAt(RayT), Tid, BestSnapMetric)
1167     Возвращает IndexConstants::InvalidID
1171 Вызывает ensure(false)
1172 Возвращает IndexConstants::InvalidID
```

<a id="sym-183537"></a>

## UUVEditorSeamTool::Get3DHitVertex::__anonf3937e901902

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1070 · function

```
UUVEditorSeamTool::Get3DHitVertex::__anonf3937e901902(FDynamicMeshAABBTree3& Tree, const FTransform& MeshTransform, const FVector3d& HitPoint, int32 Tid, double& BestSnapMetricOut)
```

Лямбда AST · строки 1070–1096

```
1068 Захват лямбды — [this]
1071 Объявляет — const FDynamicMesh3* Mesh = Tree.GetMesh();
1072 Объявляет — FIndex3i TriVids = Mesh->GetTriangle(Tid);
1074 Объявляет — double Unused = 0;
1075 Объявляет — int32 VidCandidates[4] = { TriVids.A, TriVids.B, TriVids.C, Tree.FindNearestVertex(HitPoint, Unused) };
1077 Объявляет — FVector3d VertCandidates[4];
1078 Вызывает Mesh->GetTriVertices(Tid, VertCandidates[0], VertCandidates[1], VertCandidates[2])
1079 Записывает в VertCandidates[3] значение Mesh->GetVertex(VidCandidates[3])
1081 Записывает в BestSnapMetricOut значение TNumericLimits<double>::Max()
1082 Объявляет — int32 BestVid = IndexConstants::InvalidID;
1083 Цикл — for (int i = 0; i < 3; ++i)
1085   Объявляет — double SnapMetric = ToolSceneQueriesUtil::PointSnapMetric( LivePreviewCameraState, HitPoint, MeshTransform.TransformPosition(VertCandidates[i]));
1088   Если (SnapMetric < BestSnapMetricOut)
1090     Записывает в BestSnapMetricOut значение SnapMetric
1091     Записывает в BestVid значение VidCandidates[i]
1095 Возвращает BestVid
```

<a id="sym-183538"></a>

## UUVEditorSeamTool::OnMeshVertexClicked

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1175 · function

```
void UUVEditorSeamTool::OnMeshVertexClicked(int32 Vid,int32 IndexOfMesh,bool bVidIsFromUnwrap)
```

AST · строки 1175–1189

```
1177 Объявляет — using namespace UVEditorSeamToolLocals;
1179 Если (ClickedVid != IndexConstants::InvalidID)
1182   Завершает вызов без значения
1186 Записывает в ClickedVid значение Vid
1187 Записывает в ClickedMeshIndex значение IndexOfMesh
1188 Записывает в bClickWasInUnwrap значение bVidIsFromUnwrap
```

<a id="sym-183539"></a>

## UUVEditorSeamTool::OnMeshVertexHovered

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1191 · function

```
void UUVEditorSeamTool::OnMeshVertexHovered(int32 Vid,int32 IndexOfMesh,bool bVidIsFromUnwrap)
```

AST · строки 1191–1199

```
1193 Объявляет — using namespace UVEditorSeamToolLocals;
1196 Записывает в HoverVid значение Vid
1197 Записывает в HoverMeshIndex значение IndexOfMesh
1198 Записывает в bHoverVidIsFromUnwrap значение bVidIsFromUnwrap
```

<a id="sym-183540"></a>

## UUVEditorSeamTool::EditLockedPath

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1201 · function

```
void UUVEditorSeamTool::EditLockedPath(TUniqueFunction<void (TArray<int32> & LockedPathInOut)> EditFunction,int32 MeshIndex)
```

AST · строки 1201–1215

```
1204 Вызывает EditFunction(LockedPath)
1206 Объявляет — bool bPathNotEmpty = LockedPath.Num() > 0;
1207 Записывает в State значение bPathNotEmpty ? EState::SeamInProgress : EState::WaitingToStart
1208 Вызывает UpdateToolMessage()
1209 Записывает в ClickedMeshIndex значение bPathNotEmpty ? MeshIndex : IndexConstants::InvalidID
1210 Записывает в LastLockedAppliedVid значение bPathNotEmpty ? LockedPath.Last() : IndexConstants::InvalidID
1211 Записывает в SeamStartAppliedVid значение bPathNotEmpty ? LockedPath[0] : IndexConstants::InvalidID
1213 Вызывает ReconstructLockedPathVisualization()
1214 Вызывает ClearHover()
```

<a id="sym-183541"></a>

## UUVEditorSeamTool::CanCurrentlyNestedCancel

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1217 · function

```
bool UUVEditorSeamTool::CanCurrentlyNestedCancel()
```

AST · строки 1217–1220

```
1219 Возвращает LockedPath.Num() > 0
```

<a id="sym-183542"></a>

## UUVEditorSeamTool::ExecuteNestedCancelCommand

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1222 · function

```
bool UUVEditorSeamTool::ExecuteNestedCancelCommand()
```

AST · строки 1222–1230

```
1224 Если (LockedPath.Num() > 0)
1226   Вызывает ClearLockedPath()
1227   Возвращает true
1229 Возвращает false
```

<a id="sym-183543"></a>

## UUVEditorSeamTool::CanCurrentlyNestedAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1232 · function

```
bool UUVEditorSeamTool::CanCurrentlyNestedAccept()
```

AST · строки 1232–1235

```
1234 Возвращает LockedPath.Num() > 0
```

<a id="sym-183544"></a>

## UUVEditorSeamTool::ExecuteNestedAcceptCommand

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1237 · function

```
bool UUVEditorSeamTool::ExecuteNestedAcceptCommand()
```

AST · строки 1237–1245

```
1239 Если (LockedPath.Num() > 0)
1241   Вызывает ApplySeam(LockedPath)
1242   Возвращает true
1244 Возвращает false
```

<a id="sym-183545"></a>

## UUVEditorSeamTool::GetLockedPathColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1247 · function

```
FColor UUVEditorSeamTool::GetLockedPathColor() const
```

AST · строки 1247–1251

```
1249 Возвращает !IsInJoinMode() ? FUVEditorUXSettings::ToolLockedCutPathColor : FUVEditorUXSettings::ToolLockedJoinPathColor
```

<a id="sym-183546"></a>

## UUVEditorSeamTool::GetExtendPathColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1254 · function

```
FColor UUVEditorSeamTool::GetExtendPathColor() const
```

AST · строки 1254–1258

```
1256 Возвращает !IsInJoinMode() ? FUVEditorUXSettings::ToolExtendCutPathColor : FUVEditorUXSettings::ToolExtendJoinPathColor
```

<a id="sym-183547"></a>

## UUVEditorSeamTool::IsInJoinMode

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1260 · function

```
bool UUVEditorSeamTool::IsInJoinMode() const
```

AST · строки 1260–1264

```
1262 Объявляет — bool bIsJoinMode = Settings && Settings->Mode == EUVEditorSeamMode::Join;
1263 Возвращает bModeIsTemporarilyToggled ? !bIsJoinMode : bIsJoinMode
```

<a id="sym-183548"></a>

## UUVEditorSeamTool::OnSeamModeChanged

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1266 · function

```
void UUVEditorSeamTool::OnSeamModeChanged()
```

AST · строки 1266–1270

```
1268 Записывает в bModeIsTemporarilyToggled значение false
1269 Вызывает ResetPreviewColors()
```

<a id="sym-183549"></a>

## UUVEditorSeamTool::RecordAnalytics

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1272 · function

```
void UUVEditorSeamTool::RecordAnalytics()
```

AST · строки 1272–1303

```
1274 Объявляет — using namespace UVEditorAnalytics;
1276 Если (!FEngineAnalytics::IsAvailable())
1278   Завершает вызов без значения
1281 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1282 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Timestamp"), FDateTime::UtcNow().ToString()))
1285 Вызывает InputTargetAnalytics.AppendToAttributes(Attributes, "Input")
1288 Объявляет — const FTargetAnalytics OutputTargetAnalytics = CollectTargetAnalytics(Targets);
1289 Вызывает OutputTargetAnalytics.AppendToAttributes(Attributes, "Output")
1292 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Stats.ToolActiveDuration"), (FDateTime::UtcNow() - ToolStartTimeAnalytics).ToString()))
1294 Вызывает FEngineAnalytics::GetProvider().RecordEvent(UVEditorAnalyticsEventName(TEXT("SeamTool")), Attributes)
1296 Если (false)
1298   Перебор — for (const FAnalyticsEventAttribute& Attr : Attributes)
1300     Вызывает UE_LOGF(LogGeometry, Log, "Debug %ls.%ls = %ls", *UVEditorAnalyticsEventName(TEXT("SeamTool")), *Attr.GetName(), *Attr.GetValue())
```

<a id="sym-183550"></a>

## UUVEditorSeamTool::GetVidPath

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1305 · function

```
void UUVEditorSeamTool::GetVidPath(const UUVEditorToolMeshInput & Target,bool bUnwrapMeshSource,const TArray<int32> & StartVids,int32 EndVid,TArray<int32> & VidPathOut)
```

AST · строки 1305–1412

```
1308 Вызывает VidPathOut.Reset()
1309 Если (StartVids.Contains(EndVid))
1311   Вызывает VidPathOut.Add(EndVid)
1312   Завершает вызов без значения
1315 Объявляет — FDynamicMesh3* Mesh = bUnwrapMeshSource ? Target.UnwrapCanonical.Get() : Target.AppliedCanonical.Get();
1317 Объявляет — UE::Geometry::TMeshDijkstra<FDynamicMesh3> PathFinder(Mesh);
1318 Объявляет — TArray<TMeshDijkstra<FDynamicMesh3>::FSeedPoint> SeedPoints;
1319 Перебор — for (int32 StartVid : StartVids)
1321   Вызывает SeedPoints.Add({ StartVid, StartVid, 0 })
1325 Если (IsInJoinMode() || Settings->PathSimilarityWeight > 0)
1327   Записывает в PathFinder.bEnableDistanceWeighting значение true
1330   Объявляет — TUniqueFunction<double(int32 FromVID, int32 ToVID, int32 SeedVID, double EuclideanDistance)> PathMetric = [](int32 FromVid, int32 ToVid, int32 SeedVid, double EuclideanDistance) { return EuclideanDistance; };
1336   Объявляет — double MeshMaxDim = bUnwrapMeshSource ? UnwrapMaxDims[Target.AssetID] : AppliedMeshMaxDims[Target.AssetID];
1337   Если (Settings->PathSimilarityWeight > 0 && MeshMaxDim > 0)
1341     Объявляет — TArray<FLine3d> DirectLines;
1342     Объявляет — FVector3d EndPosition = Mesh->GetVertex(EndVid);
1343     Перебор — for (int32 StartVid : StartVids)
1345       Вызывает DirectLines.Add(FLine3d::FromPoints(Mesh->GetVertex(StartVid), EndPosition))
1349     Записывает в PathMetric значение [PathSimilarityWeight = Settings->PathSimilarityWeight, Mesh, MeshMaxDim, Lines = MoveTemp(DirectLines)] (int32 FromVid, int32 ToVid, int32 SeedVid, double EuclideanDistance) { // Get the lowest integrated squared distance from the lines double SimilarityMetric = TNumericLimits<double>::Max(); for (const FLine3d& Line : Lines) { SimilarityMetric = FMath::Min(SimilarityMetric, SquaredDistanceFromLineIntegratedAlongSegment( Line, FSegment3d(Mesh->GetVertex(FromVid), Mesh->GetVertex(ToVid)))); } // We want the relative path weights to not change if the mesh is uniformly scaled by a positive scalar s. // Our similarity metric is proportional to s^3, so divide by max dim squared to make it proportional // to s like EuclideanDistance, so that the final result is just scaled by s. We don't do cube root // because our adjustment needs to be distributive, to avoid being sensitive to path tesselation. SimilarityMetric /= (MeshMaxDim * MeshMaxDim); return EuclideanDistance + PathSimilarityWeight * SimilarityMetric; }
1371   Если (IsInJoinMode())
1373     Объявляет — constexpr double SeamEuclideanDistanceMultiplier = 0.01;
1374     Если (bUnwrapMeshSource)
1376       Записывает в PathFinder.GetWeightedDistanceFunc значение [Mesh, PathMetric = MoveTemp(PathMetric)](int32 FromVid, int32 ToVid, int32 SeedVid, double EuclideanDistance) { double Metric = PathMetric(FromVid, ToVid, SeedVid, EuclideanDistance); if (Mesh->IsBoundaryEdge(Mesh->FindEdge(FromVid, ToVid))) { return Metric * SeamEuclideanDistanceMultiplier; } return Metric; }
1386     Иначе
1388       Объявляет — const FDynamicMeshUVOverlay* Overlay = Mesh->Attributes()->GetUVLayer(Target.UVLayerIndex);
1389       Записывает в PathFinder.GetWeightedDistanceFunc значение [Overlay, Mesh, PathMetric = MoveTemp(PathMetric)](int32 FromVid, int32 ToVid, int32 SeedVid, double EuclideanDistance) { double Metric = PathMetric(FromVid, ToVid, SeedVid, EuclideanDistance); if (Overlay->IsSeamEdge(Mesh->FindEdge(FromVid, ToVid))) { return Metric * SeamEuclideanDistanceMultiplier; } return Metric; }
1401   Иначе
1403     Записывает в PathFinder.GetWeightedDistanceFunc значение MoveTemp(PathMetric)
1407 Если (PathFinder.ComputeToTargetPoint(SeedPoints, EndVid))
1409   Вызывает PathFinder.FindPathToNearestSeed(EndVid, VidPathOut)
1411 Вызывает Algo::Reverse(VidPathOut)
```

<a id="sym-183551"></a>

## UUVEditorSeamTool::GetVidPath::__anonf3937e901a02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1332 · function

```
UUVEditorSeamTool::GetVidPath::__anonf3937e901a02(int32 FromVid, int32 ToVid, int32 SeedVid, double EuclideanDistance)
```

Лямбда AST · строки 1332–1334

```
1331 Захват лямбды — []
1333 Возвращает EuclideanDistance
```

<a id="sym-183552"></a>

## UUVEditorSeamTool::GetVidPath::__anonf3937e901b02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1351 · function

```
UUVEditorSeamTool::GetVidPath::__anonf3937e901b02(int32 FromVid, int32 ToVid, int32 SeedVid, double EuclideanDistance)
```

Лямбда AST · строки 1351–1367

```
1349 Захват лямбды — [PathSimilarityWeight = Settings->PathSimilarityWeight, Mesh, MeshMaxDim, Lines = MoveTemp(DirectLines)]
1353 Объявляет — double SimilarityMetric = TNumericLimits<double>::Max();
1354 Перебор — for (const FLine3d& Line : Lines)
1356   Записывает в SimilarityMetric значение FMath::Min(SimilarityMetric, SquaredDistanceFromLineIntegratedAlongSegment( Line, FSegment3d(Mesh->GetVertex(FromVid), Mesh->GetVertex(ToVid))))
1364 Обновляет SimilarityMetric операцией /= с (MeshMaxDim * MeshMaxDim)
1366 Возвращает EuclideanDistance + PathSimilarityWeight * SimilarityMetric
```

<a id="sym-183553"></a>

## UUVEditorSeamTool::GetVidPath::__anonf3937e901c02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1377 · function

```
UUVEditorSeamTool::GetVidPath::__anonf3937e901c02(int32 FromVid, int32 ToVid, int32 SeedVid, double EuclideanDistance)
```

Лямбда AST · строки 1377–1384

```
1376 Захват лямбды — [Mesh, PathMetric = MoveTemp(PathMetric)]
1378 Объявляет — double Metric = PathMetric(FromVid, ToVid, SeedVid, EuclideanDistance);
1379 Если (Mesh->IsBoundaryEdge(Mesh->FindEdge(FromVid, ToVid)))
1381   Возвращает Metric * SeamEuclideanDistanceMultiplier
1383 Возвращает Metric
```

<a id="sym-183554"></a>

## UUVEditorSeamTool::GetVidPath::__anonf3937e901d02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorSeamTool.cpp, строка 1390 · function

```
UUVEditorSeamTool::GetVidPath::__anonf3937e901d02(int32 FromVid, int32 ToVid, int32 SeedVid, double EuclideanDistance)
```

Лямбда AST · строки 1390–1398

```
1389 Захват лямбды — [Overlay, Mesh, PathMetric = MoveTemp(PathMetric)]
1391 Объявляет — double Metric = PathMetric(FromVid, ToVid, SeedVid, EuclideanDistance);
1393 Если (Overlay->IsSeamEdge(Mesh->FindEdge(FromVid, ToVid)))
1395   Возвращает Metric * SeamEuclideanDistanceMultiplier
1397 Возвращает Metric
```

<a id="sym-183555"></a>

## FUVEditorStyle::FUVEditorStyle

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorStyle.cpp, строка 13 · function

```
FUVEditorStyle::FUVEditorStyle()
```

AST · строки 13–102

```
14 Инициализирует — : FSlateStyleSet(StyleName)
18 Объявляет — const FVector2D IconSize(16.0f, 16.0f);
19 Объявляет — const FVector2D ToolbarIconSize(20.0f, 20.0f);
21 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Editor/UVEditor/Content/Icons"))
22 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate") )
24 Вызывает Set("UVEditor.OpenUVEditor", new IMAGE_BRUSH_SVG("UVEditor", IconSize))
26 Вызывает Set("UVEditor.BeginSelectTool", new FSlateVectorImageBrush(FPaths::EngineContentDir() / TEXT("Slate/Starship/Common/edit.svg"), ToolbarIconSize))
27 Вызывает Set("UVEditor.BeginLayoutTool", new IMAGE_BRUSH_SVG("UVLayout", ToolbarIconSize))
28 Вызывает Set("UVEditor.BeginParameterizeMeshTool", new IMAGE_BRUSH_SVG("AutoUnwrap", ToolbarIconSize))
29 Вызывает Set("UVEditor.BeginChannelEditTool", new IMAGE_BRUSH_SVG("AttributeEditor", ToolbarIconSize))
30 Вызывает Set("UVEditor.BeginSeamTool", new IMAGE_BRUSH_SVG("ModelingUVSeamEdit", ToolbarIconSize))
31 Вызывает Set("UVEditor.BeginRecomputeUVsTool", new IMAGE_BRUSH_SVG("GroupUnwrap", ToolbarIconSize))
32 Вызывает Set("UVEditor.BeginTransformTool", new IMAGE_BRUSH_SVG("TransformUVs", ToolbarIconSize))
33 Вызывает Set("UVEditor.BeginAlignTool", new IMAGE_BRUSH_SVG("AlignLeft", ToolbarIconSize))
34 Вызывает Set("UVEditor.BeginDistributeTool", new IMAGE_BRUSH_SVG("DistributeHorizontally", ToolbarIconSize))
35 Вызывает Set("UVEditor.BeginTexelDensityTool", new IMAGE_BRUSH_SVG("TexelDensity", ToolbarIconSize))
36 Вызывает Set("UVEditor.BeginBrushSelectTool", new IMAGE_BRUSH("MeshSelect_40x", ToolbarIconSize))
37 Вызывает Set("UVEditor.BeginBrushSelectTool.Small", new IMAGE_BRUSH("MeshSelect_40x", ToolbarIconSize))
38 Вызывает Set("UVEditor.BeginUVSnapshotTool", new IMAGE_BRUSH_SVG("UVSnapshot", ToolbarIconSize))
41 Вызывает Set("UVEditor.SewAction", new IMAGE_BRUSH_SVG("UVSew", ToolbarIconSize))
42 Вызывает Set("UVEditor.SplitAction", new IMAGE_BRUSH_SVG("UVCut", ToolbarIconSize))
43 Вызывает Set("UVEditor.MakeIslandAction", new IMAGE_BRUSH_SVG("SelectionIslands", ToolbarIconSize))
44 Вызывает Set("UVEditor.IslandConformalUnwrapAction", new IMAGE_BRUSH_SVG("UVUnwrap", ToolbarIconSize))
47 Вызывает Set("UVEditor.ApplyChanges", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Apply", ToolbarIconSize))
48 Вызывает Set("UVEditor.ChannelSettings", new CORE_IMAGE_BRUSH_SVG("Starship/Common/SetDrawUVs", ToolbarIconSize))
49 Вызывает Set("UVEditor.BackgroundSettings", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Sprite", ToolbarIconSize))
52 Вызывает Set("UVEditor.OrbitCamera", new CORE_IMAGE_BRUSH_SVG("Starship/EditorViewport/rotate", ToolbarIconSize))
53 Вызывает Set("UVEditor.FlyCamera", new CORE_IMAGE_BRUSH_SVG("Starship/EditorViewport/camera", ToolbarIconSize))
54 Вызывает Set("UVEditor.FocusCamera", new CORE_IMAGE_BRUSH_SVG("Starship/Actors/snap-view-to-object", ToolbarIconSize))
56 Вызывает Set("UVEditor.ElementSelection", new IMAGE_BRUSH_SVG("MeshSelect_16", ToolbarIconSize))
57 Вызывает Set("UVEditor.VertexSelection", new IMAGE_BRUSH_SVG("SelectionVertices", ToolbarIconSize))
58 Вызывает Set("UVEditor.EdgeSelection", new IMAGE_BRUSH_SVG("SelectionLine", ToolbarIconSize))
59 Вызывает Set("UVEditor.TriangleSelection", new IMAGE_BRUSH_SVG("SelectionTriangle", ToolbarIconSize))
60 Вызывает Set("UVEditor.IslandSelection", new IMAGE_BRUSH_SVG("SelectionIslands", ToolbarIconSize))
61 Вызывает Set("UVEditor.FullMeshSelection", new IMAGE_BRUSH_SVG("SelectionMulti", ToolbarIconSize))
64 Вызывает Set("UVEditor.DistributeSpaceVertically", new IMAGE_BRUSH_SVG("DistributeVertical", ToolbarIconSize))
65 Вызывает Set("UVEditor.DistributeSpaceHorizontally", new IMAGE_BRUSH_SVG("DistributeHorizontal", ToolbarIconSize))
66 Вызывает Set("UVEditor.DistributeTopEdges", new IMAGE_BRUSH_SVG("DistributeEdgesTop", ToolbarIconSize))
67 Вызывает Set("UVEditor.DistributeBottomEdges", new IMAGE_BRUSH_SVG("DistributeEdgesBottom", ToolbarIconSize))
68 Вызывает Set("UVEditor.DistributeLeftEdges", new IMAGE_BRUSH_SVG("DistributeEdgesLeft", ToolbarIconSize))
69 Вызывает Set("UVEditor.DistributeRightEdges", new IMAGE_BRUSH_SVG("DistributeEdgesRight", ToolbarIconSize))
70 Вызывает Set("UVEditor.DistributeCentersHorizontally", new IMAGE_BRUSH_SVG("DistributeCentersHorizontal", ToolbarIconSize))
71 Вызывает Set("UVEditor.DistributeCentersVertically", new IMAGE_BRUSH_SVG("DistributeCentersVertical", ToolbarIconSize))
72 Вызывает Set("UVEditor.DistributeRemoveOverlap", new IMAGE_BRUSH_SVG("RemoveOverlap", ToolbarIconSize))
75 Вызывает Set("UVEditor.AlignDirectionBottomEdges", new IMAGE_BRUSH_SVG("AlignEdgesBottom", ToolbarIconSize))
76 Вызывает Set("UVEditor.AlignDirectionTopEdges", new IMAGE_BRUSH_SVG("AlignEdgesTop", ToolbarIconSize))
77 Вызывает Set("UVEditor.AlignDirectionLeftEdges", new IMAGE_BRUSH_SVG("AlignEdgesLeft", ToolbarIconSize))
78 Вызывает Set("UVEditor.AlignDirectionRightEdges", new IMAGE_BRUSH_SVG("AlignEdgesRight", ToolbarIconSize))
79 Вызывает Set("UVEditor.AlignDirectionCentersHorizontally", new IMAGE_BRUSH_SVG("AlignCentersHorizontal", ToolbarIconSize))
80 Вызывает Set("UVEditor.AlignDirectionCentersVertically", new IMAGE_BRUSH_SVG("AlignCentersVertical", ToolbarIconSize))
85 Вызывает Set("SeamTool.ModeToolbar", FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("EditorViewportToolBar"))
88 Объявляет — FCheckBoxStyle ToggleButtonStart = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("EditorViewportToolBar.ToggleButton.Start");
89 Вызывает ToggleButtonStart.SetPadding(FMargin(9, 7, 6, 7))
90 Вызывает Set("SeamTool.ModeToolbar.ToggleButton.Start", ToggleButtonStart)
92 Объявляет — FCheckBoxStyle ToggleButtonMiddle = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("EditorViewportToolBar.ToggleButton.Middle");
93 Вызывает ToggleButtonMiddle.SetPadding(FMargin(9, 7, 6, 7))
94 Вызывает Set("SeamTool.ModeToolbar.ToggleButton.Middle", ToggleButtonMiddle)
96 Объявляет — FCheckBoxStyle ToggleButtonEnd = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("EditorViewportToolBar.ToggleButton.End");
97 Вызывает ToggleButtonEnd.SetPadding(FMargin(7, 7, 8, 7))
98 Вызывает Set("SeamTool.ModeToolbar.ToggleButton.End", ToggleButtonEnd)
101 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-183556"></a>

## FUVEditorStyle::~FUVEditorStyle

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorStyle.cpp, строка 104 · function

```
FUVEditorStyle::~FUVEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-183557"></a>

## FUVEditorStyle::Get

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorStyle.cpp, строка 109 · function

```
FUVEditorStyle & FUVEditorStyle::Get()
```

Границы Ctags · строки 109–113

```
111 Объявляет — static FUVEditorStyle Inst;
112 Возвращает Inst
```

<a id="sym-183558"></a>

## UUVEditorTexelDensityToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 31 · function

```
bool UUVEditorTexelDensityToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 31–34

```
33 Возвращает Targets && Targets->Num() > 0
```

<a id="sym-183559"></a>

## UUVEditorTexelDensityToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 36 · function

```
UInteractiveTool * UUVEditorTexelDensityToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 36–42

```
38 Объявляет — UUVEditorTexelDensityTool* NewTool = NewObject<UUVEditorTexelDensityTool>(SceneState.ToolManager);
39 Вызывает NewTool->SetTargets(*Targets)
41 Возвращает NewTool
```

<a id="sym-183560"></a>

## UUVEditorTexelDensityActionSettings::PostAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 44 · function

```
void UUVEditorTexelDensityActionSettings::PostAction(ETexelDensityToolAction Action)
```

Передаёт управление ParentTool->RequestAction с аргументами Action. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает ParentTool->RequestAction(Action)
```

<a id="sym-183561"></a>

## UUVEditorTexelDensityActionSettings::SampleTexelDensity

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 50 · function

```
void UUVEditorTexelDensityActionSettings::SampleTexelDensity()
```

Передаёт управление PostAction с аргументами ETexelDensityToolAction::BeginSamping. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает PostAction(ETexelDensityToolAction::BeginSamping)
```

<a id="sym-183562"></a>

## UUVEditorTexelDensityToolSettings::InSamplingMode

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 56 · function

```
bool UUVEditorTexelDensityToolSettings::InSamplingMode() const
```

AST · строки 56–63

```
58 Если (ParentTool.IsValid())
60   Возвращает ParentTool->ActiveAction() == ETexelDensityToolAction::Sampling || ParentTool->ActiveAction() == ETexelDensityToolAction::BeginSamping
62 Возвращает true
```

<a id="sym-183563"></a>

## UUVEditorTexelDensityTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 65 · function

```
void UUVEditorTexelDensityTool::Setup()
```

AST · строки 65–310

```
67 Вызывает check(Targets.Num() > 0)
69 Записывает в ToolStartTimeAnalytics значение FDateTime::UtcNow()
71 Вызывает UInteractiveTool::Setup()
72 Объявляет — UContextObjectStore* ContextStore = GetToolManager()->GetContextObjectStore();
74 Записывает в Settings значение NewObject<UUVEditorTexelDensityToolSettings>(this)
75 Записывает в ActionSettings значение NewObject<UUVEditorTexelDensityActionSettings>(this)
76 Вызывает ActionSettings->Initialize(this)
77 Вызывает Cast<UUVEditorTexelDensityToolSettings>(Settings)->Initialize(this)
78 Вызывает Settings->RestoreProperties(this)
79 Вызывает AddToolPropertySource(Settings)
80 Вызывает AddToolPropertySource(ActionSettings)
82 Записывает в UVToolSelectionAPI значение ContextStore->FindContext<UUVToolSelectionAPI>()
83 Записывает в UVTool2DViewportAPI значение ContextStore->FindContext<UUVTool2DViewportAPI>()
84 Записывает в LivePreviewAPI значение ContextStore->FindContext<UUVToolLivePreviewAPI>()
86 Объявляет — UUVToolSelectionAPI::FHighlightOptions HighlightOptions;
87 Записывает в HighlightOptions.bBaseHighlightOnPreviews значение true
88 Записывает в HighlightOptions.bAutoUpdateUnwrap значение true
89 Вызывает UVToolSelectionAPI->SetHighlightOptions(HighlightOptions)
90 Вызывает UVToolSelectionAPI->SetHighlightVisible(true, false, true)
92 Объявляет — auto SetupOpFactory = [this](UUVEditorToolMeshInput& Target, const FUVToolSelection* Selection) { int32 TargetIndex = Targets.Find(&Target); TObjectPtr<UUVTexelDensityOperatorFactory> Factory = NewObject<UUVTexelDensityOperatorFactory>(); Factory->TargetTransform = Target.AppliedPreview->PreviewMesh->GetTransform(); Factory->Settings = Settings; Factory->OriginalMesh = Target.AppliedCanonical; Factory->GetSelectedUVChannel = [&Target]() { return Target.UVLayerIndex; }; if (Selection) { Factory->Selection.Emplace(Selection->GetConvertedSelection(*Target.UnwrapCanonical, FUVToolSelection::EType::Triangle).SelectedIDs); } if (UVTool2DViewportAPI) { TMap<int32, int32> TextureResolutionPerUDIM; for (const FUDIMBlock& UDIM : UVTool2DViewportAPI->GetUDIMBlocks()) { TextureResolutionPerUDIM.Add(UDIM.UDIM, UDIM.TextureResolution); } Factory->TextureResolutionPerUDIM = TextureResolutionPerUDIM; } Target.AppliedPreview->ChangeOpFactory(Factory); Target.AppliedPreview->OnMeshUpdated.AddWeakLambda(this, [this, &Target](UMeshOpPreviewWithBackgroundCompute* Preview) { Target.UpdateUnwrapPreviewFromAppliedPreview(); this->UVToolSelectionAPI->RebuildUnwrapHighlight(Target.UnwrapPreview->PreviewMesh->GetTransform()); }); Target.AppliedPreview->OnOpCompleted.AddWeakLambda(this, [this, TargetIndex](const FDynamicMeshOperator* Op) { RemainingTargetsToProcess--; } ); Target.AppliedPreview->InvalidateResult(); return Factory; };
134 Записывает в RemainingTargetsToProcess значение 0
135 Если (UVToolSelectionAPI->HaveSelections())
137   Вызывает Factories.Reserve(UVToolSelectionAPI->GetSelections().Num())
138   Перебор — for (FUVToolSelection Selection : UVToolSelectionAPI->GetSelections())
140     Операция — RemainingTargetsToProcess++
141     Вызывает Factories.Add(SetupOpFactory(*Selection.Target, &Selection))
144 Иначе
146   Вызывает Factories.Reserve(Targets.Num())
147   Цикл — for (int32 TargetIndex = 0; TargetIndex < Targets.Num(); ++TargetIndex)
149     Операция — RemainingTargetsToProcess++
150     Вызывает Factories.Add(SetupOpFactory(*Targets[TargetIndex], nullptr))
155 Записывает в LivePreviewBehaviorSet значение NewObject<UInputBehaviorSet>()
156 Записывает в LivePreviewBehaviorSource значение NewObject<ULocalInputBehaviorSource>()
157 Записывает в LivePreviewBehaviorSource->GetInputBehaviorsFunc значение [this]() { return LivePreviewBehaviorSet; }
161 Объявляет — ULocalSingleClickInputBehavior* UnwrapClickBehavior = NewObject<ULocalSingleClickInputBehavior>();
162 Вызывает UnwrapClickBehavior->Initialize()
163 Записывает в UnwrapClickBehavior->IsHitByClickFunc значение [this](const FInputDeviceRay& InputRay) { FInputRayHit HitResult; HitResult.bHit = Get2DHitTriangle(InputRay.WorldRay) != IndexConstants::InvalidID; // We don't bother with the depth since there aren't competing click behaviors return HitResult; }
169 Записывает в UnwrapClickBehavior->OnClickedFunc значение [this](const FInputDeviceRay& ClickPos) { int32 IndexOfMesh = IndexConstants::InvalidID; int32 Tid = Get2DHitTriangle(ClickPos.WorldRay, &IndexOfMesh); if (Tid != IndexConstants::InvalidID) { OnMeshTriangleClicked(Tid, IndexOfMesh, true); } }
177 Вызывает AddInputBehavior(UnwrapClickBehavior)
179 Объявляет — ULocalMouseHoverBehavior* UnwrapHoverBehavior = NewObject<ULocalMouseHoverBehavior>();
180 Вызывает UnwrapHoverBehavior->Initialize()
181 Записывает в UnwrapHoverBehavior->BeginHitTestFunc значение [this](const FInputDeviceRay& PressPos) { FInputRayHit HitResult; HitResult.bHit = Get2DHitTriangle(PressPos.WorldRay) != IndexConstants::InvalidID; // We don't bother with the depth since there aren't competing hover behaviors return HitResult; }
187 Записывает в UnwrapHoverBehavior->OnUpdateHoverFunc значение [this](const FInputDeviceRay& DevicePos) { int32 IndexOfMesh = IndexConstants::InvalidID; int32 Tid = Get2DHitTriangle(DevicePos.WorldRay, &IndexOfMesh); if (Tid != IndexConstants::InvalidID) { OnMeshTriangleHovered(Tid, IndexOfMesh, true); return true; } return false; }
198 Записывает в UnwrapHoverBehavior->OnEndHoverFunc значение [this]() { ClearHover(); }
202 Вызывает AddInputBehavior(UnwrapHoverBehavior)
205 Объявляет — ULocalSingleClickInputBehavior* LivePreviewClickBehavior = NewObject<ULocalSingleClickInputBehavior>();
206 Вызывает LivePreviewClickBehavior->Initialize()
207 Записывает в LivePreviewClickBehavior->IsHitByClickFunc значение [this](const FInputDeviceRay& InputRay) { FInputRayHit HitResult; HitResult.bHit = Get3DHitTriangle(InputRay.WorldRay) != IndexConstants::InvalidID; // We don't bother with the depth since there aren't competing click behaviors return HitResult; }
213 Записывает в LivePreviewClickBehavior->OnClickedFunc значение [this](const FInputDeviceRay& ClickPos) { int32 IndexOfMesh = IndexConstants::InvalidID; int32 Tid = Get3DHitTriangle(ClickPos.WorldRay, &IndexOfMesh); if (Tid != IndexConstants::InvalidID) { OnMeshTriangleClicked(Tid, IndexOfMesh, false); } }
222 Вызывает LivePreviewBehaviorSet->Add(LivePreviewClickBehavior, this)
224 Объявляет — ULocalMouseHoverBehavior* LivePreviewHoverBehavior = NewObject<ULocalMouseHoverBehavior>();
225 Вызывает LivePreviewHoverBehavior->Initialize()
226 Записывает в LivePreviewHoverBehavior->BeginHitTestFunc значение [this](const FInputDeviceRay& PressPos) { FInputRayHit HitResult; HitResult.bHit = Get3DHitTriangle(PressPos.WorldRay) != IndexConstants::InvalidID; // We don't bother with the depth since there aren't competing hover behaviors return HitResult; }
232 Записывает в LivePreviewHoverBehavior->OnUpdateHoverFunc значение [this](const FInputDeviceRay& DevicePos) { int32 IndexOfMesh = IndexConstants::InvalidID; int32 Tid = Get3DHitTriangle(DevicePos.WorldRay, &IndexOfMesh); if (Tid != IndexConstants::InvalidID) { OnMeshTriangleHovered(Tid, IndexOfMesh, false); return true; } return false; }
243 Записывает в LivePreviewHoverBehavior->OnEndHoverFunc значение [this]() { ClearHover(); }
247 Вызывает LivePreviewBehaviorSet->Add(LivePreviewHoverBehavior, this)
250 Если (LivePreviewAPI)
252   Записывает в LivePreviewInputRouter значение LivePreviewAPI->GetLivePreviewInputRouter()
253   Вызывает LivePreviewInputRouter->RegisterSource(LivePreviewBehaviorSource)
257 Записывает в UnwrapGeometry значение NewObject<UPreviewGeometry>()
258 Вызывает UnwrapGeometry->CreateInWorld(Targets[0]->UnwrapPreview->GetWorld(), FTransform::Identity)
260 Записывает в LivePreviewGeometry значение NewObject<UPreviewGeometry>()
261 Вызывает LivePreviewGeometry->CreateInWorld(Targets[0]->AppliedPreview->GetWorld(), FTransform::Identity)
264 Вызывает UnwrapGeometry->AddTriangleSet(UVEditorTexelDensityToolLocals::HoverTriangleSetID)
265 Вызывает UnwrapGeometry->AddLineSet(UVEditorTexelDensityToolLocals::HoverLineSetID)
266 Вызывает LivePreviewGeometry->AddTriangleSet(UVEditorTexelDensityToolLocals::HoverTriangleSetID)
267 Вызывает LivePreviewGeometry->AddLineSet(UVEditorTexelDensityToolLocals::HoverLineSetID)
269 Записывает в TriangleSetMaterial значение ToolSetupUtil::GetCustomTwoSidedDepthOffsetMaterial(this->GetToolManager(), FUVEditorUXSettings::SelectionHoverTriangleFillColor, FUVEditorUXSettings::SelectionHoverTriangleDepthBias, FUVEditorUXSettings::SelectionHoverTriangleOpacity)
274 Объявляет — UUVToolAABBTreeStorage* TreeStore = ContextStore->FindContext<UUVToolAABBTreeStorage>();
275 Если (!TreeStore)
277   Записывает в TreeStore значение NewObject<UUVToolAABBTreeStorage>()
278   Вызывает ContextStore->AddContextObject(TreeStore)
282 Цикл — for (int32 i = 0; i < Targets.Num(); ++i)
284   Объявляет — TSharedPtr<FDynamicMeshAABBTree3> Tree2d = TreeStore->Get(Targets[i]->UnwrapCanonical.Get());
285   Если (!Tree2d)
287     Записывает в Tree2d значение MakeShared<FDynamicMeshAABBTree3>()
288     Вызывает Tree2d->SetMesh(Targets[i]->UnwrapCanonical.Get())
289     Вызывает TreeStore->Set(Targets[i]->UnwrapCanonical.Get(), Tree2d, Targets[i])
291   Вызывает Spatials2D.Add(Tree2d)
293   Объявляет — TSharedPtr<FDynamicMeshAABBTree3> Tree3d = TreeStore->Get(Targets[i]->AppliedCanonical.Get());
294   Если (!Tree3d)
296     Записывает в Tree3d значение MakeShared<FDynamicMeshAABBTree3>()
297     Вызывает Tree3d->SetMesh(Targets[i]->AppliedCanonical.Get())
298     Вызывает TreeStore->Set(Targets[i]->AppliedCanonical.Get(), Tree3d, Targets[i])
300   Вызывает Spatials3D.Add(Tree3d)
305 Вызывает SetToolDisplayName(LOCTEXT("ToolNameLocal", "Texel Density"))
306 Вызывает UpdateToolMessage()
309 Записывает в InputTargetAnalytics значение UVEditorAnalytics::CollectTargetAnalytics(Targets)
```

<a id="sym-183564"></a>

## UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 93 · function

```
UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0102(UUVEditorToolMeshInput& Target, const FUVToolSelection* Selection)
```

Лямбда AST · строки 93–132

```
92 Захват лямбды — [this]
94 Объявляет — int32 TargetIndex = Targets.Find(&Target);
96 Объявляет — TObjectPtr<UUVTexelDensityOperatorFactory> Factory = NewObject<UUVTexelDensityOperatorFactory>();
97 Записывает в Factory->TargetTransform значение Target.AppliedPreview->PreviewMesh->GetTransform()
98 Записывает в Factory->Settings значение Settings
99 Записывает в Factory->OriginalMesh значение Target.AppliedCanonical
100 Записывает в Factory->GetSelectedUVChannel значение [&Target]() { return Target.UVLayerIndex; }
101 Если (Selection)
103   Вызывает Factory->Selection.Emplace(Selection->GetConvertedSelection(*Target.UnwrapCanonical, FUVToolSelection::EType::Triangle).SelectedIDs)
106 Если (UVTool2DViewportAPI)
108   Объявляет — TMap<int32, int32> TextureResolutionPerUDIM;
109   Перебор — for (const FUDIMBlock& UDIM : UVTool2DViewportAPI->GetUDIMBlocks())
111     Вызывает TextureResolutionPerUDIM.Add(UDIM.UDIM, UDIM.TextureResolution)
113   Записывает в Factory->TextureResolutionPerUDIM значение TextureResolutionPerUDIM
116 Вызывает Target.AppliedPreview->ChangeOpFactory(Factory)
117 Вызывает Target.AppliedPreview->OnMeshUpdated.AddWeakLambda(this, [this, &Target](UMeshOpPreviewWithBackgroundCompute* Preview) { Target.UpdateUnwrapPreviewFromAppliedPreview(); this->UVToolSelectionAPI->RebuildUnwrapHighlight(Target.UnwrapPreview->PreviewMesh->GetTransform()); })
123 Вызывает Target.AppliedPreview->OnOpCompleted.AddWeakLambda(this, [this, TargetIndex](const FDynamicMeshOperator* Op) { RemainingTargetsToProcess--; } )
130 Вызывает Target.AppliedPreview->InvalidateResult()
131 Возвращает Factory
```

<a id="sym-183565"></a>

## UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0102::__anona6d0e9ac0202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 100 · function

```
UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0102::__anona6d0e9ac0202()
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — [&Target]
100 Возвращает Target.UVLayerIndex
```

<a id="sym-183566"></a>

## UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0102::__anona6d0e9ac0302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 117 · function

```
UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0102::__anona6d0e9ac0302(UMeshOpPreviewWithBackgroundCompute* Preview)
```

Лямбда AST · строки 117–121

```
117 Захват лямбды — [this, &Target]
118 Вызывает Target.UpdateUnwrapPreviewFromAppliedPreview()
120 Вызывает this->UVToolSelectionAPI->RebuildUnwrapHighlight(Target.UnwrapPreview->PreviewMesh->GetTransform())
```

<a id="sym-183567"></a>

## UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0102::__anona6d0e9ac0402

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 125 · function

```
UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0102::__anona6d0e9ac0402(const FDynamicMeshOperator* Op)
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — [this, TargetIndex]
126 Операция — RemainingTargetsToProcess--
```

<a id="sym-183568"></a>

## UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0502

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 157 · function

```
UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0502()
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [this]
157 Возвращает LivePreviewBehaviorSet
```

<a id="sym-183569"></a>

## UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0602

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 163 · function

```
UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0602(const FInputDeviceRay& InputRay)
```

Лямбда AST · строки 163–168

```
163 Захват лямбды — [this]
164 Объявляет — FInputRayHit HitResult;
165 Записывает в HitResult.bHit значение Get2DHitTriangle(InputRay.WorldRay) != IndexConstants::InvalidID
167 Возвращает HitResult
```

<a id="sym-183570"></a>

## UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0702

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 169 · function

```
UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0702(const FInputDeviceRay& ClickPos)
```

Лямбда AST · строки 169–176

```
169 Захват лямбды — [this]
170 Объявляет — int32 IndexOfMesh = IndexConstants::InvalidID;
171 Объявляет — int32 Tid = Get2DHitTriangle(ClickPos.WorldRay, &IndexOfMesh);
172 Если (Tid != IndexConstants::InvalidID)
174   Вызывает OnMeshTriangleClicked(Tid, IndexOfMesh, true)
```

<a id="sym-183571"></a>

## UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0802

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 181 · function

```
UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0802(const FInputDeviceRay& PressPos)
```

Лямбда AST · строки 181–186

```
181 Захват лямбды — [this]
182 Объявляет — FInputRayHit HitResult;
183 Записывает в HitResult.bHit значение Get2DHitTriangle(PressPos.WorldRay) != IndexConstants::InvalidID
185 Возвращает HitResult
```

<a id="sym-183572"></a>

## UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0902

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 188 · function

```
UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0902(const FInputDeviceRay& DevicePos)
```

Лямбда AST · строки 188–197

```
187 Захват лямбды — [this]
189 Объявляет — int32 IndexOfMesh = IndexConstants::InvalidID;
190 Объявляет — int32 Tid = Get2DHitTriangle(DevicePos.WorldRay, &IndexOfMesh);
191 Если (Tid != IndexConstants::InvalidID)
193   Вызывает OnMeshTriangleHovered(Tid, IndexOfMesh, true)
194   Возвращает true
196 Возвращает false
```

<a id="sym-183573"></a>

## UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0a02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 199 · function

```
UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0a02()
```

Лямбда AST · строки 199–201

```
198 Захват лямбды — [this]
200 Вызывает ClearHover()
```

<a id="sym-183574"></a>

## UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0b02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 207 · function

```
UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0b02(const FInputDeviceRay& InputRay)
```

Лямбда AST · строки 207–212

```
207 Захват лямбды — [this]
208 Объявляет — FInputRayHit HitResult;
209 Записывает в HitResult.bHit значение Get3DHitTriangle(InputRay.WorldRay) != IndexConstants::InvalidID
211 Возвращает HitResult
```

<a id="sym-183575"></a>

## UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0c02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 213 · function

```
UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0c02(const FInputDeviceRay& ClickPos)
```

Лямбда AST · строки 213–220

```
213 Захват лямбды — [this]
214 Объявляет — int32 IndexOfMesh = IndexConstants::InvalidID;
215 Объявляет — int32 Tid = Get3DHitTriangle(ClickPos.WorldRay, &IndexOfMesh);
216 Если (Tid != IndexConstants::InvalidID)
218   Вызывает OnMeshTriangleClicked(Tid, IndexOfMesh, false)
```

<a id="sym-183576"></a>

## UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0d02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 226 · function

```
UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0d02(const FInputDeviceRay& PressPos)
```

Лямбда AST · строки 226–231

```
226 Захват лямбды — [this]
227 Объявляет — FInputRayHit HitResult;
228 Записывает в HitResult.bHit значение Get3DHitTriangle(PressPos.WorldRay) != IndexConstants::InvalidID
230 Возвращает HitResult
```

<a id="sym-183577"></a>

## UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0e02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 233 · function

```
UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0e02(const FInputDeviceRay& DevicePos)
```

Лямбда AST · строки 233–242

```
232 Захват лямбды — [this]
234 Объявляет — int32 IndexOfMesh = IndexConstants::InvalidID;
235 Объявляет — int32 Tid = Get3DHitTriangle(DevicePos.WorldRay, &IndexOfMesh);
236 Если (Tid != IndexConstants::InvalidID)
238   Вызывает OnMeshTriangleHovered(Tid, IndexOfMesh, false)
239   Возвращает true
241 Возвращает false
```

<a id="sym-183578"></a>

## UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0f02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 244 · function

```
UUVEditorTexelDensityTool::Setup::__anona6d0e9ac0f02()
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [this]
245 Вызывает ClearHover()
```

<a id="sym-183579"></a>

## UUVEditorTexelDensityTool::Get2DHitTriangle

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 312 · function

```
int32 UUVEditorTexelDensityTool::Get2DHitTriangle(const FRay & WorldRayIn,int32 * IndexOf2DSpatialOut)
```

AST · строки 312–348

```
314 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVEditorTexelDensityTool_Get2DHitTriangle)
316 Если (!ensure(WorldRayIn.Direction.Z != 0))
318   Возвращает IndexConstants::InvalidID
322 Объявляет — double PlaneHitT = WorldRayIn.Origin.Z / -WorldRayIn.Direction.Z;
323 Объявляет — FVector3d PlanePoint = WorldRayIn.PointAt(PlaneHitT);
325 Объявляет — int32 Result = IndexConstants::InvalidID;
329 Объявляет — double Tolerance = ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD() * WorldRayIn.Origin.Z / 45;
331 Объявляет — double MinDistSquared = TNumericLimits<double>::Max();
332 Цикл — for (int32 i = 0; i < Spatials2D.Num(); ++i)
334   Объявляет — double DistSquared = TNumericLimits<double>::Max();
335   Объявляет — int32 Tid = Spatials2D[i]->FindNearestTriangle(PlanePoint, DistSquared);
336   Если (DistSquared >= 0 && DistSquared < MinDistSquared)
338     Записывает в MinDistSquared значение DistSquared
339     Записывает в Result значение Tid
340     Если (IndexOf2DSpatialOut)
342       Записывает в *IndexOf2DSpatialOut значение i
347 Возвращает Result
```

<a id="sym-183580"></a>

## UUVEditorTexelDensityTool::Get3DHitTriangle

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 350 · function

```
int32 UUVEditorTexelDensityTool::Get3DHitTriangle(const FRay & WorldRayIn,int32 * IndexOf3DSpatialOut)
```

AST · строки 350–386

```
352 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVEditorTexelDensityTool_Get3DHitTriangle)
354 Объявляет — double BestRayT = TNumericLimits<double>::Max();
355 Объявляет — int32 BestTid = IndexConstants::InvalidID;
356 Цикл — for (int32 i = 0; i < Spatials3D.Num(); ++i)
358   Объявляет — FTransform Transform = Targets[i]->AppliedPreview->PreviewMesh->GetTransform();
359   Объявляет — FRay3d LocalRay( (FVector3d)Transform.InverseTransformPosition(WorldRayIn.Origin), (FVector3d)Transform.InverseTransformVector(WorldRayIn.Direction));
363   Объявляет — int32 Tid = IndexConstants::InvalidID;
364   Объявляет — double RayT = TNumericLimits<double>::Max();
365   Если (Spatials3D[i]->FindNearestHitTriangle(LocalRay, RayT, Tid))
367     Если (RayT >= 0 && RayT < BestRayT)
369       Записывает в BestRayT значение RayT
370       Записывает в BestTid значение Tid
371       Если (IndexOf3DSpatialOut)
373         Записывает в *IndexOf3DSpatialOut значение i
379 Если (BestTid == IndexConstants::InvalidID)
382   Возвращает IndexConstants::InvalidID
385 Возвращает BestTid
```

<a id="sym-183581"></a>

## UUVEditorTexelDensityTool::OnMeshTriangleClicked

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 388 · function

```
void UUVEditorTexelDensityTool::OnMeshTriangleClicked(int32 Tid,int32 IndexOfMesh,bool bTidIsFromUnwrap)
```

AST · строки 388–402

```
390 Объявляет — using namespace UVEditorTexelDensityToolLocals;
392 Если (ClickedTid != IndexConstants::InvalidID)
395   Завершает вызов без значения
399 Записывает в ClickedTid значение Tid
400 Записывает в ClickedMeshIndex значение IndexOfMesh
401 Записывает в bClickWasInUnwrap значение bTidIsFromUnwrap
```

<a id="sym-183582"></a>

## UUVEditorTexelDensityTool::OnMeshTriangleHovered

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 404 · function

```
void UUVEditorTexelDensityTool::OnMeshTriangleHovered(int32 Tid,int32 IndexOfMesh,bool bTidIsFromUnwrap)
```

AST · строки 404–412

```
406 Объявляет — using namespace UVEditorTexelDensityToolLocals;
409 Записывает в HoverTid значение Tid
410 Записывает в HoverMeshIndex значение IndexOfMesh
411 Записывает в bHoverTidIsFromUnwrap значение bTidIsFromUnwrap
```

<a id="sym-183583"></a>

## UUVEditorTexelDensityTool::UpdateHover

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 414 · function

```
void UUVEditorTexelDensityTool::UpdateHover()
```

AST · строки 414–464

```
416 Объявляет — using namespace UVEditorTexelDensityToolLocals;
418 Если (bLastHoverTidWasFromUnwrap == bHoverTidIsFromUnwrap && LastHoverMeshIndex == HoverMeshIndex && LastHoverTid == HoverTid)
422   Завершает вызов без значения
425 Записывает в bLastHoverTidWasFromUnwrap значение bHoverTidIsFromUnwrap
426 Записывает в LastHoverMeshIndex значение HoverMeshIndex
427 Записывает в LastHoverTid значение HoverTid
429 Вызывает ClearHover(false)
431 Если (HoverTid == IndexConstants::InvalidID)
433   Завершает вызов без значения
436 Объявляет — UTriangleSetComponent* UnwrapTriangleSet = UnwrapGeometry->FindTriangleSet(HoverTriangleSetID);
437 Объявляет — UTriangleSetComponent* AppliedTriangleSet = LivePreviewGeometry->FindTriangleSet(HoverTriangleSetID);
439 Объявляет — FVector VertA, VertB, VertC;
441 Вызывает Targets[HoverMeshIndex]->UnwrapCanonical->GetTriVertices(HoverTid, VertA, VertB, VertC)
442 Вызывает UnwrapTriangleSet->AddTriangle(FRenderableTriangle( TriangleSetMaterial, { VertA, FVector2D(), FVector(0,0,1), FColor() }, { VertB, FVector2D(), FVector(0,0,1), FColor() }, { VertC, FVector2D(), FVector(0,0,1), FColor() } ))
449 Объявляет — FTransform3d Transform = Targets[HoverMeshIndex]->AppliedPreview->PreviewMesh->GetTransform();
453 Вызывает Targets[HoverMeshIndex]->AppliedCanonical->GetTriVertices(HoverTid, VertA, VertB, VertC)
457 Вызывает AppliedTriangleSet->AddTriangle(FRenderableTriangle( TriangleSetMaterial, { Transform.TransformPosition(VertA), FVector2D(), FVector(0,0,1), FColor() }, { Transform.TransformPosition(VertB), FVector2D(), FVector(0,0,1), FColor() }, { Transform.TransformPosition(VertC), FVector2D(), FVector(0,0,1), FColor() } ))
```

<a id="sym-183584"></a>

## UUVEditorTexelDensityTool::ClearHover

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 466 · function

```
void UUVEditorTexelDensityTool::ClearHover(bool bClearHoverInfo)
```

AST · строки 466–482

```
468 Объявляет — using namespace UVEditorTexelDensityToolLocals;
470 Вызывает UnwrapGeometry->FindTriangleSet(HoverTriangleSetID)->Clear()
471 Вызывает LivePreviewGeometry->FindTriangleSet(HoverTriangleSetID)->Clear()
472 Вызывает UnwrapGeometry->FindLineSet(HoverLineSetID)->Clear()
473 Вызывает LivePreviewGeometry->FindLineSet(HoverLineSetID)->Clear()
475 Если (bClearHoverInfo)
477   Записывает в HoverTid значение IndexConstants::InvalidID
478   Записывает в HoverMeshIndex значение IndexConstants::InvalidID
479   Записывает в LastHoverTid значение HoverTid
480   Записывает в LastHoverMeshIndex значение HoverMeshIndex
```

<a id="sym-183585"></a>

## UUVEditorTexelDensityTool::ApplyClick

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 484 · function

```
void UUVEditorTexelDensityTool::ApplyClick()
```

AST · строки 484–498

```
486 Объявляет — const TObjectPtr<UUVEditorToolMeshInput>& Target = Targets[ClickedMeshIndex];
488 Объявляет — bool bValidUVTid = Target->AppliedCanonical->Attributes()->GetUVLayer(Target->UVLayerIndex)->IsSetTriangle(ClickedTid);
490 Если (!bValidUVTid)
492   Завершает вызов без значения
495 Объявляет — double TexelDensity = FUVMetrics::TexelDensity(*Target->AppliedCanonical, Target->UVLayerIndex, ClickedTid, Settings->TextureResolution);
497 Записывает в Settings->TargetWorldUnits значение Settings->TargetPixelCount / TexelDensity
```

<a id="sym-183586"></a>

## UUVEditorTexelDensityTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 501 · function

```
void UUVEditorTexelDensityTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 501–573

```
503 Вызывает Settings->SaveProperties(this)
505 Если (LivePreviewInputRouter.IsValid())
509   Вызывает LivePreviewInputRouter->DeregisterSource(LivePreviewBehaviorSource)
512 Если (ShutdownType == EToolShutdownType::Accept)
514   Объявляет — UUVToolEmitChangeAPI* ChangeAPI = GetToolManager()->GetContextObjectStore()->FindContext<UUVToolEmitChangeAPI>();
516   Объявляет — const FText TransactionName(LOCTEXT("TexelDensityTransactionName", "Texel Density"));
517   Вызывает ChangeAPI->BeginUndoTransaction(TransactionName)
518   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
521     Объявляет — FDynamicMeshChangeTracker ChangeTracker(Target->UnwrapCanonical.Get());
522     Вызывает ChangeTracker.BeginChange()
524     Перебор — for (int32 Tid : Target->UnwrapCanonical->TriangleIndicesItr())
526       Вызывает ChangeTracker.SaveTriangle(Tid, true)
529     Вызывает Target->UpdateCanonicalFromPreviews()
531     Вызывает ChangeAPI->EmitToolIndependentUnwrapCanonicalChange(Target, ChangeTracker.EndChange(), LOCTEXT("ApplyTexelDensityTool", "Texel Density Tool"))
534   Вызывает ChangeAPI->EndUndoTransaction()
537   Вызывает RecordAnalytics()
539 Иначе
542   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
544     Вызывает Target->UpdatePreviewsFromCanonical()
548 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
550   Вызывает Target->AppliedPreview->ClearOpFactory()
552 Цикл — for (int32 FactoryIndex = 0; FactoryIndex < Factories.Num(); ++FactoryIndex)
554   Записывает в Factories[FactoryIndex] значение nullptr
557 Записывает в LivePreviewAPI значение nullptr
559 Вызывает LivePreviewBehaviorSet->RemoveAll()
560 Записывает в LivePreviewBehaviorSet значение nullptr
561 Записывает в LivePreviewBehaviorSource значение nullptr
563 Вызывает UnwrapGeometry->Disconnect()
564 Вызывает LivePreviewGeometry->Disconnect()
565 Записывает в UnwrapGeometry значение nullptr
566 Записывает в LivePreviewGeometry значение nullptr
568 Вызывает Spatials2D.Reset()
569 Вызывает Spatials3D.Reset()
571 Записывает в Settings значение nullptr
572 Вызывает Targets.Empty()
```

<a id="sym-183587"></a>

## UUVEditorTexelDensityTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 575 · function

```
void UUVEditorTexelDensityTool::OnTick(float DeltaTime)
```

AST · строки 575–631

```
577 Объявляет — UToolsContextCursorAPI* ToolsContextCursorAPI = GetToolManager()->GetContextObjectStore()->FindContext<UToolsContextCursorAPI>();
579 Если (PendingAction == ETexelDensityToolAction::BeginSamping)
581   Если (ToolsContextCursorAPI)
583     Вызывает ToolsContextCursorAPI->SetCursorOverride(EMouseCursor::EyeDropper)
585   Вызывает LivePreviewAPI->SetCursorOverride(EMouseCursor::EyeDropper)
587   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
589     Вызывает Target->UpdatePreviewsFromCanonical()
590     Вызывает this->UVToolSelectionAPI->RebuildUnwrapHighlight(Target->UnwrapPreview->PreviewMesh->GetTransform())
593   Записывает в PendingAction значение ETexelDensityToolAction::Sampling
595 Иначе
595   Если ( PendingAction == ETexelDensityToolAction::Sampling)
597     Вызывает UpdateHover()
600     Если (ClickedTid != IndexConstants::InvalidID)
602       Вызывает ApplyClick()
603       Записывает в ClickedTid значение IndexConstants::InvalidID
605       Если (ToolsContextCursorAPI)
607         Вызывает ToolsContextCursorAPI->ClearCursorOverride()
609       Вызывает LivePreviewAPI->ClearCursorOverride()
611       Записывает в PendingAction значение ETexelDensityToolAction::NoAction
612       Вызывает PerformBackgroundScalingTask()
615   Иначе
617     Вызывает ClearHover()
620 Если (PendingAction == ETexelDensityToolAction::Processing && RemainingTargetsToProcess == 0)
622   Записывает в PendingAction значение ETexelDensityToolAction::NoAction
625 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
627   Вызывает Target->AppliedPreview->Tick(DeltaTime)
630 Вызывает UpdateToolMessage()
```

<a id="sym-183588"></a>

## UUVEditorTexelDensityTool::Render

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 633 · function

```
void UUVEditorTexelDensityTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 633–636

```
634 Пустое тело функции.
```

<a id="sym-183589"></a>

## UUVEditorTexelDensityTool::CanAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 638 · function

```
bool UUVEditorTexelDensityTool::CanAccept() const
```

AST · строки 638–661

```
640 Если (UVToolSelectionAPI->HaveSelections())
642   Перебор — for (FUVToolSelection Selection : UVToolSelectionAPI->GetSelections())
644     Если (!Selection.Target->AppliedPreview->HaveValidResult())
646       Возвращает false
650 Иначе
652   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
654     Если (!Target->AppliedPreview->HaveValidResult())
656       Возвращает false
660 Возвращает true
```

<a id="sym-183590"></a>

## UUVEditorTexelDensityTool::OnPropertyModified

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 663 · function

```
void UUVEditorTexelDensityTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 663–678

```
665 Если (PendingAction == ETexelDensityToolAction::Sampling)
667   Записывает в PendingAction значение ETexelDensityToolAction::NoAction
668   Вызывает UpdateToolMessage()
671 Если (PendingAction == ETexelDensityToolAction::NoAction || PendingAction == ETexelDensityToolAction::Processing)
673   Если (PropertySet == Settings)
675     Вызывает PerformBackgroundScalingTask()
```

<a id="sym-183591"></a>

## UUVEditorTexelDensityTool::RequestAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 680 · function

```
void UUVEditorTexelDensityTool::RequestAction(ETexelDensityToolAction ActionType)
```

AST · строки 680–688

```
682 Если (PendingAction == ETexelDensityToolAction::NoAction)
684   Записывает в PendingAction значение ActionType
687 Вызывает UpdateToolMessage()
```

<a id="sym-183592"></a>

## UUVEditorTexelDensityTool::ActiveAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 690 · function

```
ETexelDensityToolAction UUVEditorTexelDensityTool::ActiveAction() const
```

AST · строки 690–693

```
692 Возвращает PendingAction
```

<a id="sym-183593"></a>

## UUVEditorTexelDensityTool::PerformBackgroundScalingTask

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 695 · function

```
void UUVEditorTexelDensityTool::PerformBackgroundScalingTask()
```

AST · строки 695–717

```
697 Записывает в PendingAction значение ETexelDensityToolAction::Processing
698 Вызывает UpdateToolMessage()
700 Записывает в RemainingTargetsToProcess значение 0
701 Если (UVToolSelectionAPI->HaveSelections())
703   Перебор — for (FUVToolSelection Selection : UVToolSelectionAPI->GetSelections())
705     Операция — RemainingTargetsToProcess++
706     Вызывает Selection.Target->AppliedPreview->InvalidateResult()
709 Иначе
711   Цикл — for (int32 TargetIndex = 0; TargetIndex < Targets.Num(); ++TargetIndex)
713     Операция — RemainingTargetsToProcess++
714     Вызывает Targets[TargetIndex]->AppliedPreview->InvalidateResult()
```

<a id="sym-183594"></a>

## UUVEditorTexelDensityTool::UpdateToolMessage

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 719 · function

```
void UUVEditorTexelDensityTool::UpdateToolMessage()
```

AST · строки 719–741

```
721 Выбор ветви — switch (PendingAction)
723   Ветка ETexelDensityToolAction::NoAction
724     Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnStartTool_TexelDensity", "Read and rescale UVs based on texel density values."), EToolMessageLevel::UserNotification)
726     Выходит из ближайшего цикла или switch — break;
727   Ветка ETexelDensityToolAction::Processing
728     Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnProcessing_TexelDensity", "Applying texel density scaling. Please wait..."), EToolMessageLevel::UserNotification)
730     Выходит из ближайшего цикла или switch — break;
731   Ветка ETexelDensityToolAction::BeginSamping
732   Ветка ETexelDensityToolAction::Sampling
733     Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnSampling_TexelDensity", "Click on a triangle in the UV or 3D preview viewport to set the tool's current texel density ratio to be equal to that triangle."), EToolMessageLevel::UserNotification)
735     Выходит из ближайшего цикла или switch — break;
736   Ветка default
737     Вызывает ensure(false)
738     Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserNotification)
739     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-183595"></a>

## UUVEditorTexelDensityTool::RecordAnalytics

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTexelDensityTool.cpp, строка 743 · function

```
void UUVEditorTexelDensityTool::RecordAnalytics()
```

AST · строки 743–776

```
745 Объявляет — using namespace UVEditorAnalytics;
747 Если (!FEngineAnalytics::IsAvailable())
749   Завершает вызов без значения
752 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
753 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Timestamp"), FDateTime::UtcNow().ToString()))
756 Вызывает InputTargetAnalytics.AppendToAttributes(Attributes, "Input")
759 Объявляет — const FTargetAnalytics OutputTargetAnalytics = CollectTargetAnalytics(Targets);
760 Вызывает OutputTargetAnalytics.AppendToAttributes(Attributes, "Output")
763 Если (CanAccept())
765   Объявляет — TArray<double> PerAssetValidResultComputeTimes;
766   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
769     Вызывает PerAssetValidResultComputeTimes.Add(Target->AppliedPreview->GetValidResultComputeTime())
771   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Stats.PerAsset.ComputeTimeSeconds"), PerAssetValidResultComputeTimes))
773 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Stats.ToolActiveDuration"), (FDateTime::UtcNow() - ToolStartTimeAnalytics).ToString()))
775 Вызывает FEngineAnalytics::GetProvider().RecordEvent(UVEditorAnalyticsEventName(TEXT("TexelDensityTool")), Attributes)
```

<a id="sym-183596"></a>

## UE::Geometry::UVEditorAnalytics::UVEditorAnalyticsEventName

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorToolAnalyticsUtils.cpp, строка 16 · function

```
FString UE::Geometry::UVEditorAnalytics::UVEditorAnalyticsEventName(const FString & ToolEventName)
```

AST · строки 16–19

```
18 Возвращает FString::Printf(TEXT("Editor.Usage.UVEditor.%s"), *ToolEventName)
```

<a id="sym-183597"></a>

## UE::Geometry::UVEditorAnalytics::FTargetAnalytics::AppendToAttributes

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorToolAnalyticsUtils.cpp, строка 21 · function

```
void UE::Geometry::UVEditorAnalytics::FTargetAnalytics::AppendToAttributes(TArray<FAnalyticsEventAttribute> & Attributes,FString Prefix) const
```

AST · строки 21–38

```
23 Если (!Prefix.IsEmpty())
25   Обновляет Prefix операцией += с "."
28 Вызывает Attributes.Add(FAnalyticsEventAttribute(Prefix + TEXT("AllAssets.NumVertices"), AllAssetsNumVertices))
29 Вызывает Attributes.Add(FAnalyticsEventAttribute(Prefix + TEXT("AllAssets.NumTriangles"), AllAssetsNumTriangles))
30 Вызывает Attributes.Add(FAnalyticsEventAttribute(Prefix + TEXT("AllAssets.NumUVLayers"), AllAssetsNumUVLayers))
32 Вызывает Attributes.Add(FAnalyticsEventAttribute(Prefix + TEXT("PerAsset.NumVertices"), PerAssetNumVertices))
33 Вызывает Attributes.Add(FAnalyticsEventAttribute(Prefix + TEXT("PerAsset.NumTriangles"), PerAssetNumTriangles))
34 Вызывает Attributes.Add(FAnalyticsEventAttribute(Prefix + TEXT("PerAsset.NumUVLayers"), PerAssetNumUVLayers))
35 Вызывает Attributes.Add(FAnalyticsEventAttribute(Prefix + TEXT("PerAsset.ActiveUVChannel.Index"), PerAssetActiveUVChannelIndex))
36 Вызывает Attributes.Add(FAnalyticsEventAttribute(Prefix + TEXT("PerAsset.ActiveUVChannel.NumVertices"), PerAssetActiveUVChannelNumVertices))
37 Вызывает Attributes.Add(FAnalyticsEventAttribute(Prefix + TEXT("PerAsset.ActiveUVChannel.NumTriangles"), PerAssetActiveUVChannelNumTriangles))
```

<a id="sym-183598"></a>

## UE::Geometry::UVEditorAnalytics::CollectTargetAnalytics

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorToolAnalyticsUtils.cpp, строка 40 · function

```
FTargetAnalytics UE::Geometry::UVEditorAnalytics::CollectTargetAnalytics(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & Targets)
```

AST · строки 40–69

```
42 Объявляет — FTargetAnalytics Result;
44 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
46   Объявляет — const int NumVertices = Target->AppliedCanonical->VertexCount();
47   Объявляет — const int NumTriangles = Target->AppliedCanonical->TriangleCount();
48   Объявляет — const int NumUVLayers = Target->AppliedCanonical->HasAttributes() ? Target->AppliedCanonical->Attributes()->NumUVLayers() : 0;
50   Обновляет Result.AllAssetsNumVertices операцией += с NumVertices
51   Обновляет Result.AllAssetsNumTriangles операцией += с NumTriangles
52   Обновляет Result.AllAssetsNumUVLayers операцией += с NumUVLayers
54   Вызывает Result.PerAssetNumVertices.Add(NumVertices)
55   Вызывает Result.PerAssetNumTriangles.Add(NumTriangles)
56   Вызывает Result.PerAssetNumUVLayers.Add(NumUVLayers)
58   Вызывает Result.PerAssetActiveUVChannelIndex.Add(Target->UVLayerIndex)
59   Если (Target->UnwrapCanonical)
61     Объявляет — const int NumVerticesActiveUVChannel = Target->UnwrapCanonical->VertexCount();
62     Объявляет — const int NumTrianglesActiveUVChannel = Target->UnwrapCanonical->TriangleCount();
63     Вызывает Result.PerAssetActiveUVChannelNumVertices.Add(NumVerticesActiveUVChannel)
64     Вызывает Result.PerAssetActiveUVChannelNumTriangles.Add(NumTrianglesActiveUVChannel)
68 Возвращает Result
```

<a id="sym-183599"></a>

## UGenericUVEditorToolBuilder::Initialize

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorToolBase.cpp, строка 11 · function

```
void UGenericUVEditorToolBuilder::Initialize(TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn,TSubclassOf<UInteractiveTool> ToolClassIn)
```

AST · строки 11–18

```
13 Записывает в Targets значение &TargetsIn
14 Если (ensure(ToolClassIn && ToolClassIn->ImplementsInterface(UUVEditorGenericBuildableTool::StaticClass())))
16   Записывает в ToolClass значение ToolClassIn
```

<a id="sym-183600"></a>

## UGenericUVEditorToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorToolBase.cpp, строка 20 · function

```
bool UGenericUVEditorToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 20–23

```
22 Возвращает ToolClass && Targets && Targets->Num() > 0
```

<a id="sym-183601"></a>

## UGenericUVEditorToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorToolBase.cpp, строка 25 · function

```
UInteractiveTool * UGenericUVEditorToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 25–34

```
27 Объявляет — UInteractiveTool* NewTool = NewObject<UInteractiveTool>(SceneState.ToolManager, ToolClass.Get());
28 Объявляет — IUVEditorGenericBuildableTool* CastTool = Cast<IUVEditorGenericBuildableTool>(NewTool);
29 Если (ensure(CastTool))
31   Вызывает CastTool->SetTargets(*Targets)
33 Возвращает NewTool
```

<a id="sym-183602"></a>

## FUVEditorToolsModule::StartupModule

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorToolsModule.cpp, строка 7 · function

```
void FUVEditorToolsModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-183603"></a>

## FUVEditorToolsModule::ShutdownModule

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorToolsModule.cpp, строка 12 · function

```
void FUVEditorToolsModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-183604"></a>

## TransformToolLocals::ToolName

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 28 · function

```
FText TransformToolLocals::ToolName(EUVEditorUVTransformType Mode)
```

AST · строки 28–42

```
30 Выбор ветви — switch (Mode)
32   Ветка EUVEditorUVTransformType::Transform
33     Возвращает LOCTEXT("ToolNameTransform", "UV Transform")
34   Ветка EUVEditorUVTransformType::Align
35     Возвращает LOCTEXT("ToolNameAlign", "UV Align")
36   Ветка EUVEditorUVTransformType::Distribute
37     Возвращает LOCTEXT("ToolNameDistribute", "UV Distribute")
38   Ветка default
39     Вызывает ensure(false)
40     Возвращает FText()
```

<a id="sym-183605"></a>

## TransformToolLocals::ToolDescription

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 44 · function

```
FText TransformToolLocals::ToolDescription(EUVEditorUVTransformType Mode)
```

AST · строки 44–58

```
46 Выбор ветви — switch (Mode)
48   Ветка EUVEditorUVTransformType::Transform
49     Возвращает LOCTEXT("OnStartToolTransform", "Translate, rotate or scale existing UV Charts using various strategies")
50   Ветка EUVEditorUVTransformType::Align
51     Возвращает LOCTEXT("OnStartToolAlign", "Align UV elements relative to various positions and with various strategies")
52   Ветка EUVEditorUVTransformType::Distribute
53     Возвращает LOCTEXT("OnStartToolDistribute", "Distribute UV elements spatially with various strategies")
54   Ветка default
55     Вызывает ensure(false)
56     Возвращает FText()
```

<a id="sym-183606"></a>

## TransformToolLocals::ToolTransaction

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 60 · function

```
FText TransformToolLocals::ToolTransaction(EUVEditorUVTransformType Mode)
```

AST · строки 60–74

```
62 Выбор ветви — switch (Mode)
64   Ветка EUVEditorUVTransformType::Transform
65     Возвращает LOCTEXT("TransactionNameTransform", "Transform Tool")
66   Ветка EUVEditorUVTransformType::Align
67     Возвращает LOCTEXT("TransactionNameAlign", "Align Tool")
68   Ветка EUVEditorUVTransformType::Distribute
69     Возвращает LOCTEXT("TransactionNameDistribute", "Distribute Tool")
70   Ветка default
71     Вызывает ensure(false)
72     Возвращает FText()
```

<a id="sym-183607"></a>

## TransformToolLocals::ToolConfirmation

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 76 · function

```
FText TransformToolLocals::ToolConfirmation(EUVEditorUVTransformType Mode)
```

AST · строки 76–90

```
78 Выбор ветви — switch (Mode)
80   Ветка EUVEditorUVTransformType::Transform
81     Возвращает LOCTEXT("ApplyToolTransform", "Transform Tool")
82   Ветка EUVEditorUVTransformType::Align
83     Возвращает LOCTEXT("ApplyToolAlign", "Align Tool")
84   Ветка EUVEditorUVTransformType::Distribute
85     Возвращает LOCTEXT("ApplyToolDistribute", "Distribute Tool")
86   Ветка default
87     Вызывает ensure(false)
88     Возвращает FText()
```

<a id="sym-183608"></a>

## UUVEditorBaseTransformToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 97 · function

```
bool UUVEditorBaseTransformToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 97–100

```
99 Возвращает Targets && Targets->Num() > 0
```

<a id="sym-183609"></a>

## UUVEditorBaseTransformToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 102 · function

```
UInteractiveTool * UUVEditorBaseTransformToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 102–107

```
104 Объявляет — UUVEditorTransformTool* NewTool = NewObject<UUVEditorTransformTool>(SceneState.ToolManager);
105 Вызывает ConfigureTool(NewTool)
106 Возвращает NewTool
```

<a id="sym-183610"></a>

## UUVEditorBaseTransformToolBuilder::ConfigureTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 109 · function

```
void UUVEditorBaseTransformToolBuilder::ConfigureTool(UUVEditorTransformTool * NewTool) const
```

Передаёт управление NewTool->SetTargets с аргументами *Targets. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает NewTool->SetTargets(*Targets)
```

<a id="sym-183611"></a>

## UUVEditorTransformToolBuilder::ConfigureTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 114 · function

```
void UUVEditorTransformToolBuilder::ConfigureTool(UUVEditorTransformTool * NewTool) const
```

AST · строки 114–118

```
116 Вызывает UUVEditorBaseTransformToolBuilder::ConfigureTool(NewTool)
117 Вызывает NewTool->SetToolMode(EUVEditorUVTransformType::Transform)
```

<a id="sym-183612"></a>

## UUVEditorAlignToolBuilder::ConfigureTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 120 · function

```
void UUVEditorAlignToolBuilder::ConfigureTool(UUVEditorTransformTool * NewTool) const
```

AST · строки 120–124

```
122 Вызывает UUVEditorBaseTransformToolBuilder::ConfigureTool(NewTool)
123 Вызывает NewTool->SetToolMode(EUVEditorUVTransformType::Align)
```

<a id="sym-183613"></a>

## UUVEditorDistributeToolBuilder::ConfigureTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 126 · function

```
void UUVEditorDistributeToolBuilder::ConfigureTool(UUVEditorTransformTool * NewTool) const
```

AST · строки 126–130

```
128 Вызывает UUVEditorBaseTransformToolBuilder::ConfigureTool(NewTool)
129 Вызывает NewTool->SetToolMode(EUVEditorUVTransformType::Distribute)
```

<a id="sym-183614"></a>

## UUVEditorTransformTool::SetToolMode

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 132 · function

```
void UUVEditorTransformTool::SetToolMode(const EUVEditorUVTransformType & Mode)
```

Выполняет присваивание ToolMode из Mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в ToolMode значение Mode
```

<a id="sym-183615"></a>

## UUVEditorTransformTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 137 · function

```
void UUVEditorTransformTool::Setup()
```

AST · строки 137–263

```
139 Вызывает check(Targets.Num() > 0)
141 Записывает в ToolStartTimeAnalytics значение FDateTime::UtcNow()
143 Вызывает UInteractiveTool::Setup()
144 Объявляет — UContextObjectStore* ContextStore = GetToolManager()->GetContextObjectStore();
146 Выбор ветви — switch(ToolMode.Get(EUVEditorUVTransformType::Transform))
148   Ветка EUVEditorUVTransformType::Transform
149     Записывает в Settings значение NewObject<UUVEditorUVTransformProperties>(this)
150     Выходит из ближайшего цикла или switch — break;
151   Ветка EUVEditorUVTransformType::Align
152     Записывает в Settings значение NewObject<UUVEditorUVAlignProperties>(this)
153     Выходит из ближайшего цикла или switch — break;
154   Ветка EUVEditorUVTransformType::Distribute
155     Записывает в Settings значение NewObject<UUVEditorUVDistributeProperties>(this)
156     Выходит из ближайшего цикла или switch — break;
157   Ветка default
158     Вызывает ensure(false)
160 Вызывает Settings->RestoreProperties(this)
162 Вызывает AddToolPropertySource(Settings)
164 Записывает в DisplaySettings значение NewObject<UUVEditorTransformToolDisplayProperties>(this)
165 Вызывает DisplaySettings->RestoreProperties(this)
166 Вызывает DisplaySettings->GetOnModified().AddLambda([this](UObject* PropertySetArg, FProperty* PropertyArg) { OnPropertyModified(PropertySetArg, PropertyArg); })
170 Объявляет — UUVEditorToolPropertiesAPI* PropertiesAPI = ContextStore->FindContext<UUVEditorToolPropertiesAPI>();
171 Если (PropertiesAPI)
173   Вызывает PropertiesAPI->SetToolDisplayProperties(DisplaySettings)
176 Записывает в UVToolSelectionAPI значение ContextStore->FindContext<UUVToolSelectionAPI>()
178 Объявляет — UUVToolSelectionAPI::FHighlightOptions HighlightOptions;
179 Записывает в HighlightOptions.bBaseHighlightOnPreviews значение true
180 Записывает в HighlightOptions.bAutoUpdateUnwrap значение true
181 Вызывает UVToolSelectionAPI->SetHighlightOptions(HighlightOptions)
182 Вызывает UVToolSelectionAPI->SetHighlightVisible(true, false, true)
184 Вызывает PerTargetPivotLocations.SetNum(Targets.Num())
186 Объявляет — auto SetupOpFactory = [this](UUVEditorToolMeshInput& Target, const FUVToolSelection* Selection) { int32 TargetIndex = Targets.Find(&Target); TObjectPtr<UUVEditorUVTransformOperatorFactory> Factory = NewObject<UUVEditorUVTransformOperatorFactory>(); Factory->TargetTransform = Target.UnwrapPreview->PreviewMesh->GetTransform(); Factory->Settings = Settings; Factory->TransformType = ToolMode.Get(EUVEditorUVTransformType::Transform); Factory->OriginalMesh = Target.UnwrapCanonical; Factory->GetSelectedUVChannel = [&Target]() { return 0; /*Since we're passing in the unwrap mesh, the UV index is always zero.*/ }; if (Selection) { // Generate vertex and edge selection sets for the operation. These are needed to differentiate // between islands, whether they are composed of triangles, edges or isolated points. FUVToolSelection UnwrapVertexSelection; FUVToolSelection UnwrapEdgeSelection; switch (Selection->Type) { case FUVToolSelection::EType::Vertex: Factory->VertexSelection.Emplace(Selection->SelectedIDs); Factory->EdgeSelection.Emplace(Selection->GetConvertedSelection(*Target.UnwrapCanonical, FUVToolSelection::EType::Edge).SelectedIDs); break; case FUVToolSelection::EType::Edge: Factory->VertexSelection.Emplace(Selection->GetConvertedSelection(*Target.UnwrapCanonical, FUVToolSelection::EType::Vertex).SelectedIDs); Factory->EdgeSelection.Emplace(Selection->SelectedIDs); break; case FUVToolSelection::EType::Triangle: Factory->VertexSelection.Emplace(Selection->GetConvertedSelection(*Target.UnwrapCanonical, FUVToolSelection::EType::Vertex).SelectedIDs); Factory->EdgeSelection.Emplace(Selection->GetConvertedSelection(*Target.UnwrapCanonical, FUVToolSelection::EType::Edge).SelectedIDs); break; } } Target.UnwrapPreview->ChangeOpFactory(Factory); Target.UnwrapPreview->OnMeshUpdated.AddWeakLambda(this, [this, &Target](UMeshOpPreviewWithBackgroundCompute* Preview) { Target.UpdateUnwrapPreviewOverlayFromPositions(); Target.UpdateAppliedPreviewFromUnwrapPreview(); this->UVToolSelectionAPI->RebuildUnwrapHighlight(Target.UnwrapPreview->PreviewMesh->GetTransform()); }); Target.UnwrapPreview->OnOpCompleted.AddWeakLambda(this, [this, TargetIndex](const FDynamicMeshOperator* Op) { const FUVEditorUVTransformBaseOp* TransformBaseOp = (const FUVEditorUVTransformBaseOp*)(Op); PerTargetPivotLocations[TargetIndex] = TransformBaseOp->GetPivotLocations(); } ); Target.UnwrapPreview->InvalidateResult(); return Factory; };
240 Если (UVToolSelectionAPI->HaveSelections())
242   Вызывает Factories.Reserve(UVToolSelectionAPI->GetSelections().Num())
243   Перебор — for (FUVToolSelection Selection : UVToolSelectionAPI->GetSelections())
245     Вызывает Factories.Add(SetupOpFactory(*Selection.Target, &Selection))
248 Иначе
250   Вызывает Factories.Reserve(Targets.Num())
251   Цикл — for (int32 TargetIndex = 0; TargetIndex < Targets.Num(); ++TargetIndex)
253     Вызывает Factories.Add(SetupOpFactory(*Targets[TargetIndex], nullptr))
257 Вызывает SetToolDisplayName(TransformToolLocals::ToolName(ToolMode.Get(EUVEditorUVTransformType::Transform)))
258 Вызывает GetToolManager()->DisplayMessage(TransformToolLocals::ToolDescription(ToolMode.Get(EUVEditorUVTransformType::Transform)), EToolMessageLevel::UserNotification)
262 Записывает в InputTargetAnalytics значение UVEditorAnalytics::CollectTargetAnalytics(Targets)
```

<a id="sym-183616"></a>

## UUVEditorTransformTool::Setup::__anon558b9a260102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 167 · function

```
UUVEditorTransformTool::Setup::__anon558b9a260102(UObject* PropertySetArg, FProperty* PropertyArg)
```

Лямбда AST · строки 167–169

```
166 Захват лямбды — [this]
168 Вызывает OnPropertyModified(PropertySetArg, PropertyArg)
```

<a id="sym-183617"></a>

## UUVEditorTransformTool::Setup::__anon558b9a260202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 187 · function

```
UUVEditorTransformTool::Setup::__anon558b9a260202(UUVEditorToolMeshInput& Target, const FUVToolSelection* Selection)
```

Лямбда AST · строки 187–238

```
186 Захват лямбды — [this]
188 Объявляет — int32 TargetIndex = Targets.Find(&Target);
190 Объявляет — TObjectPtr<UUVEditorUVTransformOperatorFactory> Factory = NewObject<UUVEditorUVTransformOperatorFactory>();
191 Записывает в Factory->TargetTransform значение Target.UnwrapPreview->PreviewMesh->GetTransform()
192 Записывает в Factory->Settings значение Settings
193 Записывает в Factory->TransformType значение ToolMode.Get(EUVEditorUVTransformType::Transform)
194 Записывает в Factory->OriginalMesh значение Target.UnwrapCanonical
195 Записывает в Factory->GetSelectedUVChannel значение [&Target]() { return 0; /*Since we're passing in the unwrap mesh, the UV index is always zero.*/ }
196 Если (Selection)
200   Объявляет — FUVToolSelection UnwrapVertexSelection;
201   Объявляет — FUVToolSelection UnwrapEdgeSelection;
202   Выбор ветви — switch (Selection->Type)
204     Ветка FUVToolSelection::EType::Vertex
205       Вызывает Factory->VertexSelection.Emplace(Selection->SelectedIDs)
206       Вызывает Factory->EdgeSelection.Emplace(Selection->GetConvertedSelection(*Target.UnwrapCanonical, FUVToolSelection::EType::Edge).SelectedIDs)
207       Выходит из ближайшего цикла или switch — break;
208     Ветка FUVToolSelection::EType::Edge
209       Вызывает Factory->VertexSelection.Emplace(Selection->GetConvertedSelection(*Target.UnwrapCanonical, FUVToolSelection::EType::Vertex).SelectedIDs)
210       Вызывает Factory->EdgeSelection.Emplace(Selection->SelectedIDs)
211       Выходит из ближайшего цикла или switch — break;
212     Ветка FUVToolSelection::EType::Triangle
213       Вызывает Factory->VertexSelection.Emplace(Selection->GetConvertedSelection(*Target.UnwrapCanonical, FUVToolSelection::EType::Vertex).SelectedIDs)
214       Вызывает Factory->EdgeSelection.Emplace(Selection->GetConvertedSelection(*Target.UnwrapCanonical, FUVToolSelection::EType::Edge).SelectedIDs)
215       Выходит из ближайшего цикла или switch — break;
219 Вызывает Target.UnwrapPreview->ChangeOpFactory(Factory)
220 Вызывает Target.UnwrapPreview->OnMeshUpdated.AddWeakLambda(this, [this, &Target](UMeshOpPreviewWithBackgroundCompute* Preview) { Target.UpdateUnwrapPreviewOverlayFromPositions(); Target.UpdateAppliedPreviewFromUnwrapPreview(); this->UVToolSelectionAPI->RebuildUnwrapHighlight(Target.UnwrapPreview->PreviewMesh->GetTransform()); })
228 Вызывает Target.UnwrapPreview->OnOpCompleted.AddWeakLambda(this, [this, TargetIndex](const FDynamicMeshOperator* Op) { const FUVEditorUVTransformBaseOp* TransformBaseOp = (const FUVEditorUVTransformBaseOp*)(Op); PerTargetPivotLocations[TargetIndex] = TransformBaseOp->GetPivotLocations(); } )
236 Вызывает Target.UnwrapPreview->InvalidateResult()
237 Возвращает Factory
```

<a id="sym-183618"></a>

## UUVEditorTransformTool::Setup::__anon558b9a260202::__anon558b9a260302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 195 · function

```
UUVEditorTransformTool::Setup::__anon558b9a260202::__anon558b9a260302()
```

Лямбда AST · строки 195–195

```
195 Захват лямбды — [&Target]
195 Возвращает 0
```

<a id="sym-183619"></a>

## UUVEditorTransformTool::Setup::__anon558b9a260202::__anon558b9a260402

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 220 · function

```
UUVEditorTransformTool::Setup::__anon558b9a260202::__anon558b9a260402(UMeshOpPreviewWithBackgroundCompute* Preview)
```

Лямбда AST · строки 220–226

```
220 Захват лямбды — [this, &Target]
221 Вызывает Target.UpdateUnwrapPreviewOverlayFromPositions()
222 Вызывает Target.UpdateAppliedPreviewFromUnwrapPreview()
225 Вызывает this->UVToolSelectionAPI->RebuildUnwrapHighlight(Target.UnwrapPreview->PreviewMesh->GetTransform())
```

<a id="sym-183620"></a>

## UUVEditorTransformTool::Setup::__anon558b9a260202::__anon558b9a260502

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 230 · function

```
UUVEditorTransformTool::Setup::__anon558b9a260202::__anon558b9a260502(const FDynamicMeshOperator* Op)
```

Лямбда AST · строки 230–233

```
229 Захват лямбды — [this, TargetIndex]
231 Объявляет — const FUVEditorUVTransformBaseOp* TransformBaseOp = (const FUVEditorUVTransformBaseOp*)(Op);
232 Записывает в PerTargetPivotLocations[TargetIndex] значение TransformBaseOp->GetPivotLocations()
```

<a id="sym-183621"></a>

## UUVEditorTransformTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 265 · function

```
void UUVEditorTransformTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 265–329

```
267 Вызывает Settings->SaveProperties(this)
268 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
270   Вызывает Target->UnwrapPreview->OnMeshUpdated.RemoveAll(this)
271   Вызывает Target->UnwrapPreview->OnOpCompleted.RemoveAll(this)
274 Если (ShutdownType == EToolShutdownType::Accept)
276   Объявляет — UUVToolEmitChangeAPI* ChangeAPI = GetToolManager()->GetContextObjectStore()->FindContext<UUVToolEmitChangeAPI>();
277   Объявляет — const FText TransactionName(TransformToolLocals::ToolTransaction(ToolMode.Get(EUVEditorUVTransformType::Transform)));
278   Вызывает ChangeAPI->BeginUndoTransaction(TransactionName)
280   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
286     Объявляет — FDynamicMeshChangeTracker ChangeTracker(Target->UnwrapCanonical.Get());
287     Вызывает ChangeTracker.BeginChange()
289     Перебор — for (int32 Tid : Target->UnwrapCanonical->TriangleIndicesItr())
291       Вызывает ChangeTracker.SaveTriangle(Tid, true)
295     Вызывает Target->UpdateCanonicalFromPreviews()
297     Вызывает ChangeAPI->EmitToolIndependentUnwrapCanonicalChange(Target, ChangeTracker.EndChange(), TransformToolLocals::ToolConfirmation(ToolMode.Get(EUVEditorUVTransformType::Transform)))
301   Вызывает ChangeAPI->EndUndoTransaction()
304   Вызывает RecordAnalytics()
306 Иначе
309   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
311     Вызывает Target->UpdatePreviewsFromCanonical()
316 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
318   Вызывает Target->UnwrapPreview->ClearOpFactory()
321 Цикл — for (int32 FactoryIndex = 0; FactoryIndex < Factories.Num(); ++FactoryIndex)
323   Записывает в Factories[FactoryIndex] значение nullptr
326 Записывает в Settings значение nullptr
327 Записывает в DisplaySettings значение nullptr
328 Вызывает Targets.Empty()
```

<a id="sym-183622"></a>

## UUVEditorTransformTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 331 · function

```
void UUVEditorTransformTool::OnTick(float DeltaTime)
```

AST · строки 331–337

```
333 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
335   Вызывает Target->UnwrapPreview->Tick(DeltaTime)
```

<a id="sym-183623"></a>

## UUVEditorTransformTool::OnPropertyModified

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 339 · function

```
void UUVEditorTransformTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 339–350

```
341 Если (PropertySet == DisplaySettings)
343   Завершает вызов без значения
346 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
348   Вызывает Target->UnwrapPreview->InvalidateResult()
```

<a id="sym-183624"></a>

## UUVEditorTransformTool::CanAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 352 · function

```
bool UUVEditorTransformTool::CanAccept() const
```

AST · строки 352–376

```
355 Если (UVToolSelectionAPI->HaveSelections())
357   Перебор — for (FUVToolSelection Selection : UVToolSelectionAPI->GetSelections())
359     Если (!Selection.Target->UnwrapPreview->HaveValidResult())
361       Возвращает false
365 Иначе
367   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
369     Если (!Target->UnwrapPreview->HaveValidResult())
371       Возвращает false
375 Возвращает true
```

<a id="sym-183625"></a>

## UUVEditorTransformTool::DrawHUD

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 378 · function

```
void UUVEditorTransformTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 378–421

```
382 Объявляет — auto ConvertUVToPixel = [RenderAPI](const FVector2D& UVIn, FVector2D& PixelOut) { FVector WorldPoint = FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition((FVector2f)UVIn); FVector4 TestProjectedHomogenous = RenderAPI->GetSceneView()->WorldToScreen(WorldPoint); bool bValid = RenderAPI->GetSceneView()->ScreenToPixel(TestProjectedHomogenous, PixelOut); return bValid; };
390 Если (DisplaySettings->bDrawPivots)
392   Цикл — for (int32 TargetIndex = 0; TargetIndex < Targets.Num(); ++TargetIndex)
394     Перебор — for (const FVector2D& PivotLocation : PerTargetPivotLocations[TargetIndex])
396       Объявляет — FVector2D PivotLocationPixel;
397       Вызывает ConvertUVToPixel(PivotLocation, PivotLocationPixel)
399       Объявляет — const int32 NumSides = FUVEditorUXSettings::PivotCircleNumSides;
400       Объявляет — const float Radius = FUVEditorUXSettings::PivotCircleRadius;
401       Объявляет — const float LineThickness = FUVEditorUXSettings::PivotLineThickness;
402       Объявляет — const FColor LineColor = FUVEditorUXSettings::PivotLineColor;
404       Объявляет — const float AngleDelta = 2.0f * UE_PI / NumSides;
405       Объявляет — FVector2D AxisX(1.f, 0.f);
406       Объявляет — FVector2D AxisY(0.f, -1.f);
407       Объявляет — FVector2D LastVertex = PivotLocationPixel + AxisX * Radius;
409       Цикл — for (int32 SideIndex = 0; SideIndex < NumSides; SideIndex++)
411         Объявляет — const FVector2D Vertex = PivotLocationPixel + (AxisX * FMath::Cos(AngleDelta * (SideIndex + 1)) + AxisY * FMath::Sin(AngleDelta * (SideIndex + 1))) * Radius;
412         Объявляет — FCanvasLineItem LineItem(LastVertex, Vertex);
413         Записывает в LineItem.LineThickness значение LineThickness
414         Вызывает LineItem.SetColor(LineColor)
415         Вызывает Canvas->DrawItem(LineItem)
416         Записывает в LastVertex значение Vertex
```

<a id="sym-183626"></a>

## UUVEditorTransformTool::DrawHUD::__anon558b9a260602

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 383 · function

```
UUVEditorTransformTool::DrawHUD::__anon558b9a260602(const FVector2D& UVIn, FVector2D& PixelOut)
```

Лямбда AST · строки 383–388

```
382 Захват лямбды — [RenderAPI]
384 Объявляет — FVector WorldPoint = FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition((FVector2f)UVIn);
385 Объявляет — FVector4 TestProjectedHomogenous = RenderAPI->GetSceneView()->WorldToScreen(WorldPoint);
386 Объявляет — bool bValid = RenderAPI->GetSceneView()->ScreenToPixel(TestProjectedHomogenous, PixelOut);
387 Возвращает bValid
```

<a id="sym-183627"></a>

## UUVEditorTransformTool::RecordAnalytics

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorTransformTool.cpp, строка 424 · function

```
void UUVEditorTransformTool::RecordAnalytics()
```

AST · строки 424–469

```
426 Объявляет — using namespace UVEditorAnalytics;
428 Если (!FEngineAnalytics::IsAvailable())
430   Завершает вызов без значения
433 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
434 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Timestamp"), FDateTime::UtcNow().ToString()))
437 Вызывает InputTargetAnalytics.AppendToAttributes(Attributes, "Input")
440 Если (CanAccept())
442   Объявляет — TArray<double> PerAssetValidResultComputeTimes;
443   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
446     Вызывает PerAssetValidResultComputeTimes.Add(Target->UnwrapPreview->GetValidResultComputeTime())
448   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Stats.PerAsset.ComputeTimeSeconds"), PerAssetValidResultComputeTimes))
450 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Stats.ToolActiveDuration"), (FDateTime::UtcNow() - ToolStartTimeAnalytics).ToString()))
460 Вызывает FEngineAnalytics::GetProvider().RecordEvent(UVEditorAnalyticsEventName(TEXT("TransformTool")), Attributes)
462 Если (false)
464   Перебор — for (const FAnalyticsEventAttribute& Attr : Attributes)
466     Вызывает UE_LOGF(LogGeometry, Log, "Debug %ls.%ls = %ls", *UVEditorAnalyticsEventName(TEXT("TransformTool")), *Attr.GetName(), *Attr.GetValue())
```

<a id="sym-183628"></a>

## UUVEditorUVSnapshotToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 26 · function

```
bool UUVEditorUVSnapshotToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 26–30

```
29 Возвращает Targets && Targets->Num() == 1
```

<a id="sym-183629"></a>

## UUVEditorUVSnapshotToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 31 · function

```
UInteractiveTool * UUVEditorUVSnapshotToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 31–36

```
33 Объявляет — UUVEditorUVSnapshotTool* NewTool = NewObject<UUVEditorUVSnapshotTool>(SceneState.ToolManager);
34 Вызывает NewTool->SetTarget((*Targets)[0])
35 Возвращает NewTool
```

<a id="sym-183630"></a>

## FMeshUVMapBakerOp::CalculateResult

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 55 · function

```
void FMeshUVMapBakerOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 55–74

```
57 Записывает в Baker значение MakeUnique<FMeshMapBaker>()
58 Записывает в Baker->CancelF значение [Progress]() { return Progress && Progress->Cancelled(); }
61 Вызывает Baker->SetTargetMesh(BaseMesh.Get())
62 Вызывает Baker->SetTargetMeshUVLayer(UVShellEval->UVLayer)
63 Вызывает Baker->SetDimensions(BakerDimensions)
64 Вызывает Baker->SetSamplesPerPixel(BakerSamplesPerPixel)
66 Объявляет — FMeshBakerDynamicMeshSampler DetailSampler(BaseMesh.Get(), DetailSpatial.Get(), nullptr);
67 Вызывает Baker->SetDetailSampler(&DetailSampler)
69 Записывает в UVShellEval->TexelSize значение BakerDimensions.GetTexelSize()
71 Вызывает Baker->AddEvaluator(UVShellEval)
72 Вызывает Baker->Bake()
73 Вызывает SetResult(MoveTemp(Baker))
```

<a id="sym-183631"></a>

## FMeshUVMapBakerOp::CalculateResult::__anon6faeda250102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 58 · function

```
FMeshUVMapBakerOp::CalculateResult::__anon6faeda250102()
```

Лямбда AST · строки 58–60

```
58 Захват лямбды — [Progress]
59 Возвращает Progress && Progress->Cancelled()
```

<a id="sym-183632"></a>

## UUVEditorUVSnapshotTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 80 · function

```
void UUVEditorUVSnapshotTool::Setup()
```

AST · строки 80–133

```
82 Вызывает UInteractiveTool::Setup()
85 Записывает в UVShellSettings значение NewObject<UUVEditorBakeUVShellProperties>(this)
86 Вызывает UVShellSettings->RestoreProperties(this)
87 Вызывает AddToolPropertySource(UVShellSettings)
89 Объявляет — const int16 NumUVLayers = Target->AppliedCanonical->Attributes()->NumUVLayers();
90 Вызывает InitializeUVLayerNames(UVShellSettings->TargetUVLayerNamesList, NumUVLayers)
93 Записывает в UVShellSettings->UVLayer значение UVShellSettings->TargetUVLayerNamesList[Target->UVLayerIndex]
94 Вызывает UVShellSettings->WatchProperty(UVShellSettings->UVLayer, [this](FString) { Compute->InvalidateResult(); })
96 Вызывает UVShellSettings->WatchProperty(UVShellSettings->SamplesPerPixel, [this](EBakeTextureSamplesPerPixel) { Compute->InvalidateResult(); })
97 Вызывает UVShellSettings->WatchProperty(UVShellSettings->Resolution, [this](EBakeTextureResolution) { Compute->InvalidateResult(); })
98 Вызывает UVShellSettings->WatchProperty(UVShellSettings->WireframeThickness, [this](float) { Compute->InvalidateResult(); })
99 Вызывает UVShellSettings->WatchProperty(UVShellSettings->WireframeColor, [this](FLinearColor) { Compute->InvalidateResult(); })
100 Вызывает UVShellSettings->WatchProperty(UVShellSettings->ShellColor, [this](FLinearColor) { Compute->InvalidateResult(); })
101 Вызывает UVShellSettings->WatchProperty(UVShellSettings->BackgroundColor, [this](FLinearColor) {Compute->InvalidateResult(); })
102 Записывает в UVShellSettings->Result значение nullptr
103 Вызывает SetToolPropertySourceEnabled(UVShellSettings, true)
106 Объявляет — FDynamicMesh3 DetailMeshGet;
107 Вызывает Target->AppliedPreview->GetCurrentResultCopy(DetailMeshGet, false)
108 Записывает в DetailMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(DetailMeshGet)
110 Записывает в DetailSpatial значение MakeShared<FDynamicMeshAABBTree3, ESPMode::ThreadSafe>()
111 Вызывает DetailSpatial->SetMesh(DetailMesh.Get(), true)
114 Записывает в PreviewGeoBackgroundQuad значение NewObject<UPreviewGeometry>(this)
115 Вызывает PreviewGeoBackgroundQuad->CreateInWorld(Target->UnwrapPreview->GetWorld(), FTransform::Identity)
116 Вызывает PreviewGeoBackgroundQuad->AddTriangleSet("UVShellMap")
117 Вызывает PreviewGeoBackgroundQuad->SetAllVisible(false)
119 Вызывает SetUpPreviewQuad()
122 Записывает в Compute значение MakeUnique<TGenericDataBackgroundCompute<FMeshMapBaker>>()
123 Вызывает Compute->Setup(this)
124 Вызывает Compute->OnResultUpdated.AddLambda([this](const TUniquePtr<FMeshMapBaker>& NewResult) { OnMapUpdated(NewResult); })
126 Вызывает Compute->InvalidateResult()
128 Вызывает SetToolDisplayName(LOCTEXT("ToolNameLocal", "UV Snapshot"))
129 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartUVSnapshotTool", "Export a texture asset of a UV Layout."), EToolMessageLevel::UserNotification)
```

<a id="sym-183633"></a>

## UUVEditorUVSnapshotTool::Setup::__anon6faeda250202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 94 · function

```
UUVEditorUVSnapshotTool::Setup::__anon6faeda250202(FString)
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — [this]
94 Вызывает Compute->InvalidateResult()
```

<a id="sym-183634"></a>

## UUVEditorUVSnapshotTool::Setup::__anon6faeda250302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 96 · function

```
UUVEditorUVSnapshotTool::Setup::__anon6faeda250302(EBakeTextureSamplesPerPixel)
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — [this]
96 Вызывает Compute->InvalidateResult()
```

<a id="sym-183635"></a>

## UUVEditorUVSnapshotTool::Setup::__anon6faeda250402

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 97 · function

```
UUVEditorUVSnapshotTool::Setup::__anon6faeda250402(EBakeTextureResolution)
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — [this]
97 Вызывает Compute->InvalidateResult()
```

<a id="sym-183636"></a>

## UUVEditorUVSnapshotTool::Setup::__anon6faeda250502

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 98 · function

```
UUVEditorUVSnapshotTool::Setup::__anon6faeda250502(float)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [this]
98 Вызывает Compute->InvalidateResult()
```

<a id="sym-183637"></a>

## UUVEditorUVSnapshotTool::Setup::__anon6faeda250602

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 99 · function

```
UUVEditorUVSnapshotTool::Setup::__anon6faeda250602(FLinearColor)
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [this]
99 Вызывает Compute->InvalidateResult()
```

<a id="sym-183638"></a>

## UUVEditorUVSnapshotTool::Setup::__anon6faeda250702

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 100 · function

```
UUVEditorUVSnapshotTool::Setup::__anon6faeda250702(FLinearColor)
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — [this]
100 Вызывает Compute->InvalidateResult()
```

<a id="sym-183639"></a>

## UUVEditorUVSnapshotTool::Setup::__anon6faeda250802

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 101 · function

```
UUVEditorUVSnapshotTool::Setup::__anon6faeda250802(FLinearColor)
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — [this]
101 Вызывает Compute->InvalidateResult()
```

<a id="sym-183640"></a>

## UUVEditorUVSnapshotTool::Setup::__anon6faeda250902

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 124 · function

```
UUVEditorUVSnapshotTool::Setup::__anon6faeda250902(const TUniquePtr<FMeshMapBaker>& NewResult)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [this]
124 Вызывает OnMapUpdated(NewResult)
```

<a id="sym-183641"></a>

## UUVEditorUVSnapshotTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 134 · function

```
void UUVEditorUVSnapshotTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 134–163

```
136 Если (ShutdownType == EToolShutdownType::Accept)
138   Вызывает CreateTextureAsset(UVShellSettings->Result)
141 Вызывает UVShellSettings->SaveProperties(this)
142 Если (UVShellSettings)
144   Вызывает UVShellSettings->RestoreProperties(this, TEXT("UVEditorUVSnapshotTool"))
145   Записывает в UVShellSettings значение nullptr
147 Если (Compute)
149   Вызывает Compute->Shutdown()
152 Если (PreviewGeoBackgroundQuad)
154   Вызывает PreviewGeoBackgroundQuad->Disconnect()
155   Записывает в PreviewGeoBackgroundQuad значение nullptr
158 Записывает в Target->WireframeDisplay->Settings->bVisible значение true
159 Вызывает Target->UnwrapPreview->SetVisibility(true)
162 Записывает в Target->AppliedPreview->OverrideMaterial значение nullptr
```

<a id="sym-183642"></a>

## UUVEditorUVSnapshotTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 164 · function

```
void UUVEditorUVSnapshotTool::OnTick(float DeltaTime)
```

AST · строки 164–190

```
166 Если (Compute)
168   Вызывает Compute->Tick(DeltaTime)
172 Объявляет — FText Message = FText();
174 Если (Compute->HaveValidResult())
176   Вызывает PreviewGeoBackgroundQuad->SetAllVisible(true)
178 Иначе
180   Записывает в Message значение FText(LOCTEXT("Computing", "Computing..."))
183   Вызывает PreviewGeoBackgroundQuad->SetAllVisible(false)
185   Записывает в Target->AppliedPreview->OverrideMaterial значение ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager())
189 Вызывает GetToolManager()->DisplayMessage(Message, EToolMessageLevel::UserWarning)
```

<a id="sym-183643"></a>

## UUVEditorUVSnapshotTool::CanAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 192 · function

```
bool UUVEditorUVSnapshotTool::CanAccept() const
```

Возвращает результат Compute->HaveValidResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–196

```
195 Возвращает Compute->HaveValidResult()
```

<a id="sym-183644"></a>

## UUVEditorUVSnapshotTool::MakeNewOperator

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 198 · function

```
TUniquePtr<UE::Geometry::TGenericDataOperator<UE::Geometry::FMeshMapBaker>> UUVEditorUVSnapshotTool::MakeNewOperator()
```

AST · строки 198–216

```
200 Объявляет — TUniquePtr<FMeshUVMapBakerOp> Op = MakeUnique<FMeshUVMapBakerOp>();
201 Записывает в Op->DetailSpatial значение DetailSpatial
202 Записывает в Op->BaseMesh значение DetailMesh
204 Объявляет — const int32 ImageSize = (int32)UVShellSettings->Resolution;
205 Объявляет — const FImageDimensions ImgDimensions(ImageSize, ImageSize);
206 Записывает в Op->BakerDimensions значение ImgDimensions
207 Записывает в Op->BakerSamplesPerPixel значение (int32)UVShellSettings->SamplesPerPixel
209 Записывает в Op->UVShellEval->UVLayer значение UVShellSettings->TargetUVLayerNamesList.IndexOfByKey(UVShellSettings->UVLayer)
210 Записывает в Op->UVShellEval->WireframeThickness значение UVShellSettings->WireframeThickness
211 Записывает в Op->UVShellEval->WireframeColor значение UVShellSettings->WireframeColor
212 Записывает в Op->UVShellEval->ShellColor значение UVShellSettings->ShellColor
213 Записывает в Op->UVShellEval->BackgroundColor значение UVShellSettings->BackgroundColor
215 Возвращает Op
```

<a id="sym-183645"></a>

## UUVEditorUVSnapshotTool::OnMapUpdated

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 218 · function

```
void UUVEditorUVSnapshotTool::OnMapUpdated(const TUniquePtr<UE::Geometry::FMeshMapBaker> & NewResult)
```

AST · строки 218–237

```
220 Объявляет — const FImageDimensions BakeDimensions = NewResult->GetDimensions();
221 Объявляет — FTexture2DBuilder TextureBuilder;
222 Вызывает TextureBuilder.Initialize(FTexture2DBuilder::ETextureType::Color, BakeDimensions)
223 Вызывает TextureBuilder.Copy(*NewResult->GetBakeResults(0)[0], true)
224 Вызывает TextureBuilder.Commit(false)
231 Объявляет — constexpr ETextureSourceFormat SourceDataFormat = TSF_BGRA8;
232 Вызывает TextureBuilder.CopyImageToSourceData(*NewResult->GetBakeResults(0)[0], SourceDataFormat, true)
234 Записывает в CachedUVMap значение TextureBuilder.GetTexture2D()
235 Вызывает UpdateVisualization()
236 Вызывает GetToolManager()->PostInvalidation()
```

<a id="sym-183646"></a>

## UUVEditorUVSnapshotTool::UpdateVisualization

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 239 · function

```
void UUVEditorUVSnapshotTool::UpdateVisualization()
```

AST · строки 239–254

```
241 Записывает в UVShellSettings->Result значение CachedUVMap
243 Объявляет — UTriangleSetComponent* TriangleSet = PreviewGeoBackgroundQuad->FindTriangleSet("UVShellMap");
244 Вызывает TriangleSet->SetAllTrianglesMaterial(GetMaterialForQuad())
247 Объявляет — UMaterialInstanceDynamic* Result3DMaterial = UMaterialInstanceDynamic::Create(LoadObject<UMaterial>(nullptr, TEXT("/UVEditor/Materials/UVEditorBackground")), this);
248 Вызывает Result3DMaterial->SetTextureParameterValue(TEXT("BackgroundBaseMap_Color"), UVShellSettings->Result)
249 Записывает в Target->AppliedPreview->OverrideMaterial значение Result3DMaterial
253 Вызывает PreviewGeoBackgroundQuad->SetAllVisible(true)
```

<a id="sym-183647"></a>

## UUVEditorUVSnapshotTool::SetUpPreviewQuad

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 256 · function

```
void UUVEditorUVSnapshotTool::SetUpPreviewQuad()
```

AST · строки 256–291

```
259 Записывает в Target->WireframeDisplay->Settings->bVisible значение false
260 Вызывает Target->UnwrapPreview->SetVisibility(false)
262 Объявляет — const FVector Normal(0, 0, 1);
263 Объявляет — const FColor BackgroundColor = FColor::Black;
266 Объявляет — FIndex2i UDimBlockToRender = FIndex2i(0,0);
268 Объявляет — auto MakeQuadVert = [&UDimBlockToRender, &Normal, &BackgroundColor](int32 CornerX, int32 CornerY) { FVector2f ExternalUV(static_cast<float>(UDimBlockToRender.A + CornerX), static_cast<float>(UDimBlockToRender.B + CornerY)); return FRenderableTriangleVertex(FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(ExternalUV), (FVector2D)FUVEditorUXSettings::ExternalUVToInternalUV(ExternalUV), Normal, BackgroundColor); };
277 Объявляет — FRenderableTriangleVertex V00 = MakeQuadVert(0,0);
278 Объявляет — FRenderableTriangleVertex V10 = MakeQuadVert(1, 0);
279 Объявляет — FRenderableTriangleVertex V11 = MakeQuadVert(1, 1);
280 Объявляет — FRenderableTriangleVertex V01 = MakeQuadVert(0,1);
283 Объявляет — UTriangleSetComponent* TriangleSet = PreviewGeoBackgroundQuad->FindTriangleSet("UVShellMap");
284 Вызывает TriangleSet->Clear()
286 Объявляет — UMaterialInstanceDynamic* QuadMaterial = GetMaterialForQuad();
289 Вызывает TriangleSet->AddTriangle(FRenderableTriangle(QuadMaterial, V00, V10, V11))
290 Вызывает TriangleSet->AddTriangle(FRenderableTriangle(QuadMaterial, V00, V11, V01))
```

<a id="sym-183648"></a>

## UUVEditorUVSnapshotTool::SetUpPreviewQuad::__anon6faeda250a02

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 269 · function

```
UUVEditorUVSnapshotTool::SetUpPreviewQuad::__anon6faeda250a02(int32 CornerX, int32 CornerY)
```

Лямбда AST · строки 269–275

```
268 Захват лямбды — [&UDimBlockToRender, &Normal, &BackgroundColor]
270 Объявляет — FVector2f ExternalUV(static_cast<float>(UDimBlockToRender.A + CornerX), static_cast<float>(UDimBlockToRender.B + CornerY));
272 Возвращает FRenderableTriangleVertex(FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(ExternalUV), (FVector2D)FUVEditorUXSettings::ExternalUVToInternalUV(ExternalUV), Normal, BackgroundColor)
```

<a id="sym-183649"></a>

## UUVEditorUVSnapshotTool::GetMaterialForQuad

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 293 · function

```
UMaterialInstanceDynamic * UUVEditorUVSnapshotTool::GetMaterialForQuad()
```

AST · строки 293–301

```
296 Объявляет — UMaterialInstanceDynamic* QuadMat = UMaterialInstanceDynamic::Create(LoadObject<UMaterial>(nullptr, TEXT("/UVEditor/Materials/UVEditorBackground")), this);
297 Вызывает QuadMat->SetTextureParameterValue(TEXT("BackgroundBaseMap_Color"), UVShellSettings->Result)
298 Вызывает QuadMat->SetScalarParameterValue(TEXT("BackgroundPixelDepthOffset"), FUVEditorUXSettings::BackgroundQuadDepthOffset - 1.0f)
300 Возвращает QuadMat
```

<a id="sym-183650"></a>

## UUVEditorUVSnapshotTool::CreateTextureAsset

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 303 · function

```
void UUVEditorUVSnapshotTool::CreateTextureAsset(const TObjectPtr<UTexture2D> & Texture) const
```

AST · строки 303–343

```
305 Объявляет — bool bCreatedAssetOK = true;
306 Объявляет — FString ObjName = UE::ToolTarget::GetHumanReadableName(Target->SourceTarget);
307 Объявляет — FString UVLayerAsString = UVShellSettings->UVLayer;
308 Вызывает UVLayerAsString.RemoveSpacesInline()
309 Объявляет — FString NewAssetName = FString::Printf(TEXT("%s_UVShell_%s"), *ObjName, *UVLayerAsString);
312 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
314 Объявляет — FSaveAssetDialogConfig Config;
315 Записывает в Config.DefaultAssetName значение NewAssetName
316 Записывает в Config.DialogTitleOverride значение LOCTEXT("GenerateStaticMeshActorPathDialogWarning", "Choose Folder Path and Name for New Asset. Cancel to Discard New Asset.")
318 Записывает в Config.DefaultPath значение UVShellSettings->SavedPath.IsEmpty() ? FString() : UVShellSettings->SavedPath
320 Объявляет — const FString SelectedPath = ContentBrowser.CreateModalSaveAssetDialog(Config);
323 Если (SelectedPath.IsEmpty() == false)
326   Записывает в UVShellSettings->SavedPath значение FPaths::GetPath(SelectedPath)
327   Записывает в NewAssetName значение FPaths::GetBaseFilename(SelectedPath, true)
329   Объявляет — FString PackageNameOut, AssetNameOut;
330   Объявляет — const FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
331   Вызывает AssetToolsModule.Get().CreateUniqueAssetName( FPaths::Combine(UVShellSettings->SavedPath, NewAssetName), TEXT(""), PackageNameOut, AssetNameOut)
336   Объявляет — FCreateTextureObjectParams TexParams;
337   Записывает в TexParams.FullAssetPath значение PackageNameOut
338   Записывает в TexParams.GeneratedTransientTexture значение Texture
339   Записывает в bCreatedAssetOK значение bCreatedAssetOK && UE::Modeling::CreateTextureObject( GetToolManager(),FCreateTextureObjectParams(TexParams)).IsOK()
342 Вызывает ensure(bCreatedAssetOK)
```

<a id="sym-183651"></a>

## UUVEditorUVSnapshotTool::InitializeUVLayerNames

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUVSnapshotTool.cpp, строка 345 · function

```
void UUVEditorUVSnapshotTool::InitializeUVLayerNames(TArray<FString> & UVLayerNamesList,const int16 NumUVLayers)
```

AST · строки 345–352

```
347 Вызывает UVLayerNamesList.Reset()
348 Цикл — for (int16 k = 0; k < NumUVLayers; ++k)
350   Вызывает UVLayerNamesList.Add(FString::Printf(TEXT("UV %d"), k))
```

<a id="sym-183652"></a>

## FUVEditorUXSettings::SewSideLeftColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 55 · prototype

```
const FColor FUVEditorUXSettings::SewSideLeftColor(FColor::Red)
```

Реализация для этой записи пока не установлена.

<a id="sym-183653"></a>

## FUVEditorUXSettings::SewSideRightColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 56 · prototype

```
const FColor FUVEditorUXSettings::SewSideRightColor(FColor::Green)
```

Реализация для этой записи пока не установлена.

<a id="sym-183654"></a>

## FUVEditorUXSettings::ToolLockedCutPathColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 58 · prototype

```
const FColor FUVEditorUXSettings::ToolLockedCutPathColor(FColor::Green)
```

Реализация для этой записи пока не установлена.

<a id="sym-183655"></a>

## FUVEditorUXSettings::ToolExtendCutPathColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 59 · prototype

```
const FColor FUVEditorUXSettings::ToolExtendCutPathColor(FColor::Green)
```

Реализация для этой записи пока не установлена.

<a id="sym-183656"></a>

## FUVEditorUXSettings::ToolLockedJoinPathColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 60 · prototype

```
const FColor FUVEditorUXSettings::ToolLockedJoinPathColor(FColor::Turquoise)
```

Реализация для этой записи пока не установлена.

<a id="sym-183657"></a>

## FUVEditorUXSettings::ToolExtendJoinPathColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 61 · prototype

```
const FColor FUVEditorUXSettings::ToolExtendJoinPathColor(FColor::Turquoise)
```

Реализация для этой записи пока не установлена.

<a id="sym-183658"></a>

## FUVEditorUXSettings::ToolCompletionPathColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 62 · prototype

```
const FColor FUVEditorUXSettings::ToolCompletionPathColor(FColor::Orange)
```

Реализация для этой записи пока не установлена.

<a id="sym-183659"></a>

## FUVEditorUXSettings::LivePreviewExistingSeamColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 64 · prototype

```
const FColor FUVEditorUXSettings::LivePreviewExistingSeamColor(FColor::Green)
```

Реализация для этой записи пока не установлена.

<a id="sym-183660"></a>

## FUVEditorUXSettings::XAxisColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 66 · prototype

```
const FColor FUVEditorUXSettings::XAxisColor(FColor::Red)
```

Реализация для этой записи пока не установлена.

<a id="sym-183661"></a>

## FUVEditorUXSettings::YAxisColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 67 · prototype

```
const FColor FUVEditorUXSettings::YAxisColor(FColor::Green)
```

Реализация для этой записи пока не установлена.

<a id="sym-183662"></a>

## FUVEditorUXSettings::PivotLineColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 72 · prototype

```
const FColor FUVEditorUXSettings::PivotLineColor(FColor::Cyan)
```

Реализация для этой записи пока не установлена.

<a id="sym-183663"></a>

## FUVEditorUXSettings::GetTriangleColorByTargetIndex

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 107 · function

```
FLinearColor FUVEditorUXSettings::GetTriangleColorByTargetIndex(int32 TargetIndex)
```

AST · строки 107–115

```
109 Объявляет — double GoldenAngle = 137.50776405;
111 Объявляет — FLinearColor BaseColorHSV = FLinearColor::FromSRGBColor(UnwrapTriangleFillColor).LinearRGBToHSV();
112 Записывает в BaseColorHSV.R значение static_cast<float>(FMath::Fmod(BaseColorHSV.R + (GoldenAngle / 2.0 * TargetIndex), 360))
114 Возвращает BaseColorHSV.HSVToLinearRGB()
```

<a id="sym-183664"></a>

## FUVEditorUXSettings::GetWireframeColorByTargetIndex

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 117 · function

```
FLinearColor FUVEditorUXSettings::GetWireframeColorByTargetIndex(int32 TargetIndex)
```

AST · строки 117–120

```
119 Возвращает FLinearColor::FromSRGBColor(UnwrapTriangleWireframeColor)
119 Операция — ;
```

<a id="sym-183665"></a>

## FUVEditorUXSettings::GetBoundaryColorByTargetIndex

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 122 · function

```
FLinearColor FUVEditorUXSettings::GetBoundaryColorByTargetIndex(int32 TargetIndex)
```

AST · строки 122–130

```
124 Объявляет — FLinearColor BaseColorHSV = GetTriangleColorByTargetIndex(TargetIndex).LinearRGBToHSV();
125 Объявляет — FLinearColor BoundaryColorHSV = BaseColorHSV;
126 Записывает в BoundaryColorHSV.R значение FMath::Fmod((BoundaryColorHSV.R + UnwrapBoundaryHueShift), 360)
127 Записывает в BoundaryColorHSV.G значение UnwrapBoundarySaturation
128 Записывает в BoundaryColorHSV.B значение UnwrapBoundaryValue
129 Возвращает BoundaryColorHSV.HSVToLinearRGB()
```

<a id="sym-183666"></a>

## FUVEditorUXSettings::MakeCividisColorFromScalar

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 132 · function

```
FColor FUVEditorUXSettings::MakeCividisColorFromScalar(float Scalar)
```

AST · строки 132–197

```
138 Объявляет — static const float RComponents[256] = { 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0000f, 0.0055f, 0.0236f, 0.0416f, 0.0576f, 0.0710f, 0.0827f, 0.0932f, 0.1030f, 0.1120f, 0.1204f, 0.1283f, 0.1359f, 0.1431f, 0.1500f, 0.1566f, 0.1630f, 0.1692f, 0.1752f, 0.1811f, 0.1868f, 0.1923f, 0.1977f, 0.2030f, 0.2082f, 0.2133f, 0.2183f, 0.2232f, 0.2281f, 0.2328f, 0.2375f, 0.2421f, 0.2466f, 0.2511f, 0.2556f, 0.2599f, 0.2643f, 0.2686f, 0.2728f, 0.2770f, 0.2811f, 0.2853f, 0.2894f, 0.2934f, 0.2974f, 0.3014f, 0.3054f, 0.3093f, 0.3132f, 0.3170f, 0.3209f, 0.3247f, 0.3285f, 0.3323f, 0.3361f, 0.3398f, 0.3435f, 0.3472f, 0.3509f, 0.3546f, 0.3582f, 0.3619f, 0.3655f, 0.3691f, 0.3727f, 0.3763f, 0.3798f, 0.3834f, 0.3869f, 0.3905f, 0.3940f, 0.3975f, 0.4010f, 0.4045f, 0.4080f, 0.4114f, 0.4149f, 0.4183f, 0.4218f, 0.4252f, 0.4286f, 0.4320f, 0.4354f, 0.4388f, 0.4422f, 0.4456f, 0.4489f, 0.4523f, 0.4556f, 0.4589f, 0.4622f, 0.4656f, 0.4689f, 0.4722f, 0.4756f, 0.4790f, 0.4825f, 0.4861f, 0.4897f, 0.4934f, 0.4971f, 0.5008f, 0.5045f, 0.5083f, 0.5121f, 0.5158f, 0.5196f, 0.5234f, 0.5272f, 0.5310f, 0.5349f, 0.5387f, 0.5425f, 0.5464f, 0.5502f, 0.5541f, 0.5579f, 0.5618f, 0.5657f, 0.5696f, 0.5735f, 0.5774f, 0.5813f, 0.5852f, 0.5892f, 0.5931f, 0.5970f, 0.6010f, 0.6050f, 0.6089f, 0.6129f, 0.6168f, 0.6208f, 0.6248f, 0.6288f, 0.6328f, 0.6368f, 0.6408f, 0.6449f, 0.6489f, 0.6529f, 0.6570f, 0.6610f, 0.6651f, 0.6691f, 0.6732f, 0.6773f, 0.6813f, 0.6854f, 0.6895f, 0.6936f, 0.6977f, 0.7018f, 0.7060f, 0.7101f, 0.7142f, 0.7184f, 0.7225f, 0.7267f, 0.7308f, 0.7350f, 0.7392f, 0.7434f, 0.7476f, 0.7518f, 0.7560f, 0.7602f, 0.7644f, 0.7686f, 0.7729f, 0.7771f, 0.7814f, 0.7856f, 0.7899f, 0.7942f, 0.7985f, 0.8027f, 0.8070f, 0.8114f, 0.8157f, 0.8200f, 0.8243f, 0.8287f, 0.8330f, 0.8374f, 0.8417f, 0.8461f, 0.8505f, 0.8548f, 0.8592f, 0.8636f, 0.8681f, 0.8725f, 0.8769f, 0.8813f, 0.8858f, 0.8902f, 0.8947f, 0.8992f, 0.9037f, 0.9082f, 0.9127f, 0.9172f, 0.9217f, 0.9262f, 0.9308f, 0.9353f, 0.9399f, 0.9444f, 0.9490f, 0.9536f, 0.9582f, 0.9628f, 0.9674f, 0.9721f, 0.9767f, 0.9814f, 0.9860f, 0.9907f, 0.9954f, 1.0000f, 1.0000f, 1.0000f, 1.0000f, 1.0000f, 1.0000f};
155 Объявляет — static const float GComponents[256] = { 0.1262f, 0.1292f, 0.1321f, 0.1350f, 0.1379f, 0.1408f, 0.1437f, 0.1465f, 0.1492f, 0.1519f, 0.1546f, 0.1574f, 0.1601f, 0.1629f, 0.1657f, 0.1685f, 0.1714f, 0.1743f, 0.1773f, 0.1798f, 0.1817f, 0.1834f, 0.1852f, 0.1872f, 0.1901f, 0.1930f, 0.1958f, 0.1987f, 0.2015f, 0.2044f, 0.2073f, 0.2101f, 0.2130f, 0.2158f, 0.2187f, 0.2215f, 0.2244f, 0.2272f, 0.2300f, 0.2329f, 0.2357f, 0.2385f, 0.2414f, 0.2442f, 0.2470f, 0.2498f, 0.2526f, 0.2555f, 0.2583f, 0.2611f, 0.2639f, 0.2667f, 0.2695f, 0.2723f, 0.2751f, 0.2780f, 0.2808f, 0.2836f, 0.2864f, 0.2892f, 0.2920f, 0.2948f, 0.2976f, 0.3004f, 0.3032f, 0.3060f, 0.3088f, 0.3116f, 0.3144f, 0.3172f, 0.3200f, 0.3228f, 0.3256f, 0.3284f, 0.3312f, 0.3340f, 0.3368f, 0.3396f, 0.3424f, 0.3453f, 0.3481f, 0.3509f, 0.3537f, 0.3565f, 0.3593f, 0.3622f, 0.3650f, 0.3678f, 0.3706f, 0.3734f, 0.3763f, 0.3791f, 0.3819f, 0.3848f, 0.3876f, 0.3904f, 0.3933f, 0.3961f, 0.3990f, 0.4018f, 0.4047f, 0.4075f, 0.4104f, 0.4132f, 0.4161f, 0.4189f, 0.4218f, 0.4247f, 0.4275f, 0.4304f, 0.4333f, 0.4362f, 0.4390f, 0.4419f, 0.4448f, 0.4477f, 0.4506f, 0.4535f, 0.4564f, 0.4593f, 0.4622f, 0.4651f, 0.4680f, 0.4709f, 0.4738f, 0.4767f, 0.4797f, 0.4826f, 0.4856f, 0.4886f, 0.4915f, 0.4945f, 0.4975f, 0.5005f, 0.5035f, 0.5065f, 0.5095f, 0.5125f, 0.5155f, 0.5186f, 0.5216f, 0.5246f, 0.5277f, 0.5307f, 0.5338f, 0.5368f, 0.5399f, 0.5430f, 0.5461f, 0.5491f, 0.5522f, 0.5553f, 0.5584f, 0.5615f, 0.5646f, 0.5678f, 0.5709f, 0.5740f, 0.5772f, 0.5803f, 0.5835f, 0.5866f, 0.5898f, 0.5929f, 0.5961f, 0.5993f, 0.6025f, 0.6057f, 0.6089f, 0.6121f, 0.6153f, 0.6185f, 0.6217f, 0.6250f, 0.6282f, 0.6315f, 0.6347f, 0.6380f, 0.6412f, 0.6445f, 0.6478f, 0.6511f, 0.6544f, 0.6577f, 0.6610f, 0.6643f, 0.6676f, 0.6710f, 0.6743f, 0.6776f, 0.6810f, 0.6844f, 0.6877f, 0.6911f, 0.6945f, 0.6979f, 0.7013f, 0.7047f, 0.7081f, 0.7115f, 0.7150f, 0.7184f, 0.7218f, 0.7253f, 0.7288f, 0.7322f, 0.7357f, 0.7392f, 0.7427f, 0.7462f, 0.7497f, 0.7532f, 0.7568f, 0.7603f, 0.7639f, 0.7674f, 0.7710f, 0.7745f, 0.7781f, 0.7817f, 0.7853f, 0.7889f, 0.7926f, 0.7962f, 0.7998f, 0.8035f, 0.8071f, 0.8108f, 0.8145f, 0.8182f, 0.8219f, 0.8256f, 0.8293f, 0.8330f, 0.8367f, 0.8405f, 0.8442f, 0.8480f, 0.8518f, 0.8556f, 0.8593f, 0.8632f, 0.8670f, 0.8708f, 0.8746f, 0.8785f, 0.8823f, 0.8862f, 0.8901f, 0.8940f, 0.8979f, 0.9018f, 0.9057f, 0.9094f, 0.9131f, 0.9169f};
172 Объявляет — static const float BComponents[256] = { 0.3015f, 0.3077f, 0.3142f, 0.3205f, 0.3269f, 0.3334f, 0.3400f, 0.3467f, 0.3537f, 0.3606f, 0.3676f, 0.3746f, 0.3817f, 0.3888f, 0.3960f, 0.4031f, 0.4102f, 0.4172f, 0.4241f, 0.4307f, 0.4347f, 0.4363f, 0.4368f, 0.4368f, 0.4365f, 0.4361f, 0.4356f, 0.4349f, 0.4343f, 0.4336f, 0.4329f, 0.4322f, 0.4314f, 0.4308f, 0.4301f, 0.4293f, 0.4287f, 0.4280f, 0.4274f, 0.4268f, 0.4262f, 0.4256f, 0.4251f, 0.4245f, 0.4241f, 0.4236f, 0.4232f, 0.4228f, 0.4224f, 0.4220f, 0.4217f, 0.4214f, 0.4212f, 0.4209f, 0.4207f, 0.4205f, 0.4204f, 0.4203f, 0.4202f, 0.4201f, 0.4200f, 0.4200f, 0.4200f, 0.4201f, 0.4201f, 0.4202f, 0.4203f, 0.4205f, 0.4206f, 0.4208f, 0.4210f, 0.4212f, 0.4215f, 0.4218f, 0.4221f, 0.4224f, 0.4227f, 0.4231f, 0.4236f, 0.4240f, 0.4244f, 0.4249f, 0.4254f, 0.4259f, 0.4264f, 0.4270f, 0.4276f, 0.4282f, 0.4288f, 0.4294f, 0.4302f, 0.4308f, 0.4316f, 0.4322f, 0.4331f, 0.4338f, 0.4346f, 0.4355f, 0.4364f, 0.4372f, 0.4381f, 0.4390f, 0.4400f, 0.4409f, 0.4419f, 0.4430f, 0.4440f, 0.4450f, 0.4462f, 0.4473f, 0.4485f, 0.4496f, 0.4508f, 0.4521f, 0.4534f, 0.4547f, 0.4561f, 0.4575f, 0.4589f, 0.4604f, 0.4620f, 0.4635f, 0.4650f, 0.4665f, 0.4679f, 0.4691f, 0.4701f, 0.4707f, 0.4714f, 0.4719f, 0.4723f, 0.4727f, 0.4730f, 0.4732f, 0.4734f, 0.4736f, 0.4737f, 0.4738f, 0.4739f, 0.4739f, 0.4738f, 0.4739f, 0.4738f, 0.4736f, 0.4735f, 0.4733f, 0.4732f, 0.4729f, 0.4727f, 0.4723f, 0.4720f, 0.4717f, 0.4714f, 0.4709f, 0.4705f, 0.4701f, 0.4696f, 0.4691f, 0.4685f, 0.4680f, 0.4673f, 0.4668f, 0.4662f, 0.4655f, 0.4649f, 0.4641f, 0.4632f, 0.4625f, 0.4617f, 0.4609f, 0.4600f, 0.4591f, 0.4583f, 0.4573f, 0.4562f, 0.4553f, 0.4543f, 0.4532f, 0.4521f, 0.4511f, 0.4499f, 0.4487f, 0.4475f, 0.4463f, 0.4450f, 0.4437f, 0.4424f, 0.4409f, 0.4396f, 0.4382f, 0.4368f, 0.4352f, 0.4338f, 0.4322f, 0.4307f, 0.4290f, 0.4273f, 0.4258f, 0.4241f, 0.4223f, 0.4205f, 0.4188f, 0.4168f, 0.4150f, 0.4129f, 0.4111f, 0.4090f, 0.4070f, 0.4049f, 0.4028f, 0.4007f, 0.3984f, 0.3961f, 0.3938f, 0.3915f, 0.3892f, 0.3869f, 0.3843f, 0.3818f, 0.3793f, 0.3766f, 0.3739f, 0.3712f, 0.3684f, 0.3657f, 0.3627f, 0.3599f, 0.3569f, 0.3538f, 0.3507f, 0.3474f, 0.3442f, 0.3409f, 0.3374f, 0.3340f, 0.3306f, 0.3268f, 0.3232f, 0.3195f, 0.3155f, 0.3116f, 0.3076f, 0.3034f, 0.2990f, 0.2947f, 0.2901f, 0.2856f, 0.2807f, 0.2759f, 0.2708f, 0.2655f, 0.2600f, 0.2593f, 0.2634f, 0.2680f, 0.2731f};
190 Объявляет — const float RedSclr = FMath::Clamp<float>(Scalar, 0.f, 1.f);
191 Объявляет — const float GreenSclr = FMath::Clamp<float>(Scalar, 0.f, 1.f);
192 Объявляет — const float BlueSclr = FMath::Clamp<float>(Scalar, 0.f, 1.f);
193 Объявляет — const uint8 R = (uint8)FMath::TruncToInt(254 * RComponents[(uint8)FMath::TruncToInt(254 * RedSclr)]);
194 Объявляет — const uint8 G = (uint8)FMath::TruncToInt(254 * GComponents[(uint8)FMath::TruncToInt(254 * GreenSclr)]);
195 Объявляет — const uint8 B = (uint8)FMath::TruncToInt(254 * BComponents[(uint8)FMath::TruncToInt(254 * BlueSclr)]);
196 Возвращает FColor(R, G, B)
```

<a id="sym-183667"></a>

## FUVEditorUXSettings::MakeTurboColorFromScalar

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 199 · function

```
FColor FUVEditorUXSettings::MakeTurboColorFromScalar(float Scalar)
```

AST · строки 199–264

```
204 Объявляет — static const float TurboSRGB[256][3] = { {0.18995f,0.07176f,0.23217f},{0.19483f,0.08339f,0.26149f},{0.19956f,0.09498f,0.29024f},{0.20415f,0.10652f,0.31844f}, {0.20860f,0.11802f,0.34607f},{0.21291f,0.12947f,0.37314f},{0.21708f,0.14087f,0.39964f},{0.22111f,0.15223f,0.42558f},{0.22500f,0.16354f,0.45096f}, {0.22875f,0.17481f,0.47578f},{0.23236f,0.18603f,0.50004f},{0.23582f,0.19720f,0.52373f},{0.23915f,0.20833f,0.54686f},{0.24234f,0.21941f,0.56942f}, {0.24539f,0.23044f,0.59142f},{0.24830f,0.24143f,0.61286f},{0.25107f,0.25237f,0.63374f},{0.25369f,0.26327f,0.65406f},{0.25618f,0.27412f,0.67381f}, {0.25853f,0.28492f,0.69300f},{0.26074f,0.29568f,0.71162f},{0.26280f,0.30639f,0.72968f},{0.26473f,0.31706f,0.74718f},{0.26652f,0.32768f,0.76412f}, {0.26816f,0.33825f,0.78050f},{0.26967f,0.34878f,0.79631f},{0.27103f,0.35926f,0.81156f},{0.27226f,0.36970f,0.82624f},{0.27334f,0.38008f,0.84037f}, {0.27429f,0.39043f,0.85393f},{0.27509f,0.40072f,0.86692f},{0.27576f,0.41097f,0.87936f},{0.27628f,0.42118f,0.89123f},{0.27667f,0.43134f,0.90254f}, {0.27691f,0.44145f,0.91328f},{0.27701f,0.45152f,0.92347f},{0.27698f,0.46153f,0.93309f},{0.27680f,0.47151f,0.94214f},{0.27648f,0.48144f,0.95064f}, {0.27603f,0.49132f,0.95857f},{0.27543f,0.50115f,0.96594f},{0.27469f,0.51094f,0.97275f},{0.27381f,0.52069f,0.97899f},{0.27273f,0.53040f,0.98461f}, {0.27106f,0.54015f,0.98930f},{0.26878f,0.54995f,0.99303f},{0.26592f,0.55979f,0.99583f},{0.26252f,0.56967f,0.99773f},{0.25862f,0.57958f,0.99876f}, {0.25425f,0.58950f,0.99896f},{0.24946f,0.59943f,0.99835f},{0.24427f,0.60937f,0.99697f},{0.23874f,0.61931f,0.99485f},{0.23288f,0.62923f,0.99202f}, {0.22676f,0.63913f,0.98851f},{0.22039f,0.64901f,0.98436f},{0.21382f,0.65886f,0.97959f},{0.20708f,0.66866f,0.97423f},{0.20021f,0.67842f,0.96833f}, {0.19326f,0.68812f,0.96190f},{0.18625f,0.69775f,0.95498f},{0.17923f,0.70732f,0.94761f},{0.17223f,0.71680f,0.93981f},{0.16529f,0.72620f,0.93161f}, {0.15844f,0.73551f,0.92305f},{0.15173f,0.74472f,0.91416f},{0.14519f,0.75381f,0.90496f},{0.13886f,0.76279f,0.89550f},{0.13278f,0.77165f,0.88580f}, {0.12698f,0.78037f,0.87590f},{0.12151f,0.78896f,0.86581f},{0.11639f,0.79740f,0.85559f},{0.11167f,0.80569f,0.84525f},{0.10738f,0.81381f,0.83484f}, {0.10357f,0.82177f,0.82437f},{0.10026f,0.82955f,0.81389f},{0.09750f,0.83714f,0.80342f},{0.09532f,0.84455f,0.79299f},{0.09377f,0.85175f,0.78264f}, {0.09287f,0.85875f,0.77240f},{0.09267f,0.86554f,0.76230f},{0.09320f,0.87211f,0.75237f},{0.09451f,0.87844f,0.74265f},{0.09662f,0.88454f,0.73316f}, {0.09958f,0.89040f,0.72393f},{0.10342f,0.89600f,0.71500f},{0.10815f,0.90142f,0.70599f},{0.11374f,0.90673f,0.69651f},{0.12014f,0.91193f,0.68660f}, {0.12733f,0.91701f,0.67627f},{0.13526f,0.92197f,0.66556f},{0.14391f,0.92680f,0.65448f},{0.15323f,0.93151f,0.64308f},{0.16319f,0.93609f,0.63137f}, {0.17377f,0.94053f,0.61938f},{0.18491f,0.94484f,0.60713f},{0.19659f,0.94901f,0.59466f},{0.20877f,0.95304f,0.58199f},{0.22142f,0.95692f,0.56914f}, {0.23449f,0.96065f,0.55614f},{0.24797f,0.96423f,0.54303f},{0.26180f,0.96765f,0.52981f},{0.27597f,0.97092f,0.51653f},{0.29042f,0.97403f,0.50321f}, {0.30513f,0.97697f,0.48987f},{0.32006f,0.97974f,0.47654f},{0.33517f,0.98234f,0.46325f},{0.35043f,0.98477f,0.45002f},{0.36581f,0.98702f,0.43688f}, {0.38127f,0.98909f,0.42386f},{0.39678f,0.99098f,0.41098f},{0.41229f,0.99268f,0.39826f},{0.42778f,0.99419f,0.38575f},{0.44321f,0.99551f,0.37345f}, {0.45854f,0.99663f,0.36140f},{0.47375f,0.99755f,0.34963f},{0.48879f,0.99828f,0.33816f},{0.50362f,0.99879f,0.32701f},{0.51822f,0.99910f,0.31622f}, {0.53255f,0.99919f,0.30581f},{0.54658f,0.99907f,0.29581f},{0.56026f,0.99873f,0.28623f},{0.57357f,0.99817f,0.27712f},{0.58646f,0.99739f,0.26849f}, {0.59891f,0.99638f,0.26038f},{0.61088f,0.99514f,0.25280f},{0.62233f,0.99366f,0.24579f},{0.63323f,0.99195f,0.23937f},{0.64362f,0.98999f,0.23356f}, {0.65394f,0.98775f,0.22835f},{0.66428f,0.98524f,0.22370f},{0.67462f,0.98246f,0.21960f},{0.68494f,0.97941f,0.21602f},{0.69525f,0.97610f,0.21294f}, {0.70553f,0.97255f,0.21032f},{0.71577f,0.96875f,0.20815f},{0.72596f,0.96470f,0.20640f},{0.73610f,0.96043f,0.20504f},{0.74617f,0.95593f,0.20406f}, {0.75617f,0.95121f,0.20343f},{0.76608f,0.94627f,0.20311f},{0.77591f,0.94113f,0.20310f},{0.78563f,0.93579f,0.20336f},{0.79524f,0.93025f,0.20386f}, {0.80473f,0.92452f,0.20459f},{0.81410f,0.91861f,0.20552f},{0.82333f,0.91253f,0.20663f},{0.83241f,0.90627f,0.20788f},{0.84133f,0.89986f,0.20926f}, {0.85010f,0.89328f,0.21074f},{0.85868f,0.88655f,0.21230f},{0.86709f,0.87968f,0.21391f},{0.87530f,0.87267f,0.21555f},{0.88331f,0.86553f,0.21719f}, {0.89112f,0.85826f,0.21880f},{0.89870f,0.85087f,0.22038f},{0.90605f,0.84337f,0.22188f},{0.91317f,0.83576f,0.22328f},{0.92004f,0.82806f,0.22456f}, {0.92666f,0.82025f,0.22570f},{0.93301f,0.81236f,0.22667f},{0.93909f,0.80439f,0.22744f},{0.94489f,0.79634f,0.22800f},{0.95039f,0.78823f,0.22831f}, {0.95560f,0.78005f,0.22836f},{0.96049f,0.77181f,0.22811f},{0.96507f,0.76352f,0.22754f},{0.96931f,0.75519f,0.22663f},{0.97323f,0.74682f,0.22536f}, {0.97679f,0.73842f,0.22369f},{0.98000f,0.73000f,0.22161f},{0.98289f,0.72140f,0.21918f},{0.98549f,0.71250f,0.21650f},{0.98781f,0.70330f,0.21358f}, {0.98986f,0.69382f,0.21043f},{0.99163f,0.68408f,0.20706f},{0.99314f,0.67408f,0.20348f},{0.99438f,0.66386f,0.19971f},{0.99535f,0.65341f,0.19577f}, {0.99607f,0.64277f,0.19165f},{0.99654f,0.63193f,0.18738f},{0.99675f,0.62093f,0.18297f},{0.99672f,0.60977f,0.17842f},{0.99644f,0.59846f,0.17376f}, {0.99593f,0.58703f,0.16899f},{0.99517f,0.57549f,0.16412f},{0.99419f,0.56386f,0.15918f},{0.99297f,0.55214f,0.15417f},{0.99153f,0.54036f,0.14910f}, {0.98987f,0.52854f,0.14398f},{0.98799f,0.51667f,0.13883f},{0.98590f,0.50479f,0.13367f},{0.98360f,0.49291f,0.12849f},{0.98108f,0.48104f,0.12332f}, {0.97837f,0.46920f,0.11817f},{0.97545f,0.45740f,0.11305f},{0.97234f,0.44565f,0.10797f},{0.96904f,0.43399f,0.10294f},{0.96555f,0.42241f,0.09798f}, {0.96187f,0.41093f,0.09310f},{0.95801f,0.39958f,0.08831f},{0.95398f,0.38836f,0.08362f},{0.94977f,0.37729f,0.07905f},{0.94538f,0.36638f,0.07461f}, {0.94084f,0.35566f,0.07031f},{0.93612f,0.34513f,0.06616f},{0.93125f,0.33482f,0.06218f},{0.92623f,0.32473f,0.05837f},{0.92105f,0.31489f,0.05475f}, {0.91572f,0.30530f,0.05134f},{0.91024f,0.29599f,0.04814f},{0.90463f,0.28696f,0.04516f},{0.89888f,0.27824f,0.04243f},{0.89298f,0.26981f,0.03993f}, {0.88691f,0.26152f,0.03753f},{0.88066f,0.25334f,0.03521f},{0.87422f,0.24526f,0.03297f},{0.86760f,0.23730f,0.03082f},{0.86079f,0.22945f,0.02875f}, {0.85380f,0.22170f,0.02677f},{0.84662f,0.21407f,0.02487f},{0.83926f,0.20654f,0.02305f},{0.83172f,0.19912f,0.02131f},{0.82399f,0.19182f,0.01966f}, {0.81608f,0.18462f,0.01809f},{0.80799f,0.17753f,0.01660f},{0.79971f,0.17055f,0.01520f},{0.79125f,0.16368f,0.01387f},{0.78260f,0.15693f,0.01264f}, {0.77377f,0.15028f,0.01148f},{0.76476f,0.14374f,0.01041f},{0.75556f,0.13731f,0.00942f},{0.74617f,0.13098f,0.00851f},{0.73661f,0.12477f,0.00769f}, {0.72686f,0.11867f,0.00695f},{0.71692f,0.11268f,0.00629f},{0.70680f,0.10680f,0.00571f},{0.69650f,0.10102f,0.00522f},{0.68602f,0.09536f,0.00481f}, {0.67535f,0.08980f,0.00449f},{0.66449f,0.08436f,0.00424f},{0.65345f,0.07902f,0.00408f},{0.64223f,0.07380f,0.00401f},{0.63082f,0.06868f,0.00401f}, {0.61923f,0.06367f,0.00410f},{0.60746f,0.05878f,0.00427f},{0.59550f,0.05399f,0.00453f},{0.58336f,0.04931f,0.00486f},{0.57103f,0.04474f,0.00529f}, {0.55852f,0.04028f,0.00579f},{0.54583f,0.03593f,0.00638f},{0.53295f,0.03169f,0.00705f},{0.51989f,0.02756f,0.00780f},{0.50664f,0.02354f,0.00863f}, {0.49321f,0.01963f,0.00955f},{0.47960f,0.01583f,0.01055f} };
257 Объявляет — const float ClampedScalar = FMath::Clamp<float>(Scalar, -0.5f, 0.5f);
258 Объявляет — const uint8 RampIndex = (uint8)FMath::TruncToInt(255 * (ClampedScalar + 0.5f));
259 Объявляет — const uint8 R = (uint8)FMath::TruncToInt(255 * TurboSRGB[RampIndex][0]);
260 Объявляет — const uint8 G = (uint8)FMath::TruncToInt(255 * TurboSRGB[RampIndex][1]);
261 Объявляет — const uint8 B = (uint8)FMath::TruncToInt(255 * TurboSRGB[RampIndex][2]);
262 Объявляет — FLinearColor LinearColor = FLinearColor::FromSRGBColor(FColor(R, G, B));
263 Возвращает LinearColor.ToFColor(false)
```

<a id="sym-183668"></a>

## FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 270 · function

```
FVector3d FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(const FVector2f & UV)
```

Возвращает результат FVector3d с аргументами UV.X * UVMeshScalingFactor, -UV.Y * UVMeshScalingFactor, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает FVector3d(UV.X * UVMeshScalingFactor, -UV.Y * UVMeshScalingFactor, 0)
```

<a id="sym-183669"></a>

## FUVEditorUXSettings::UnwrapWorldPositionToExternalUV

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 274 · function

```
FVector2f FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(const FVector3d & VertPosition)
```

AST · строки 274–277

```
276 Возвращает FVector2f(static_cast<float>(VertPosition.X) / UVMeshScalingFactor, -(static_cast<float>(VertPosition.Y) / UVMeshScalingFactor))
```

<a id="sym-183670"></a>

## FUVEditorUXSettings::ExternalUVToInternalUV

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 280 · function

```
FVector2f FUVEditorUXSettings::ExternalUVToInternalUV(const FVector2f & UV)
```

Возвращает результат FVector2f с аргументами UV.X, 1-UV.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает FVector2f(UV.X, 1-UV.Y)
```

<a id="sym-183671"></a>

## FUVEditorUXSettings::InternalUVToExternalUV

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 284 · function

```
FVector2f FUVEditorUXSettings::InternalUVToExternalUV(const FVector2f & UV)
```

Возвращает результат FVector2f с аргументами UV.X, 1-UV.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает FVector2f(UV.X, 1-UV.Y)
```

<a id="sym-183672"></a>

## FUVEditorUXSettings::UVToVertPosition

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 291 · function

```
FVector3d FUVEditorUXSettings::UVToVertPosition(const FVector2f & UV)
```

AST · строки 291–294

```
293 Возвращает FVector3d(UV.X * UVMeshScalingFactor, (UV.Y - 1) * UVMeshScalingFactor, 0)
```

<a id="sym-183673"></a>

## FUVEditorUXSettings::VertPositionToUV

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 298 · function

```
FVector2f FUVEditorUXSettings::VertPositionToUV(const FVector3d & VertPosition)
```

AST · строки 298–301

```
300 Возвращает FVector2f(static_cast<float>(VertPosition.X) / UVMeshScalingFactor, 1.0 + (static_cast<float>(VertPosition.Y) / UVMeshScalingFactor))
```

<a id="sym-183674"></a>

## FUVEditorUXSettings::LocationSnapValue

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 304 · function

```
float FUVEditorUXSettings::LocationSnapValue(int32 LocationSnapMenuIndex)
```

AST · строки 304–322

```
306 Выбор ветви — switch (LocationSnapMenuIndex)
308   Ветка 0
309     Возвращает 1.0
310   Ветка 1
311     Возвращает 0.5
312   Ветка 2
313     Возвращает 0.25
314   Ветка 3
315     Возвращает 0.125
316   Ветка 4
317     Возвращает 0.0625
318   Ветка default
319     Вызывает ensure(false)
320     Возвращает 0
```

<a id="sym-183675"></a>

## FUVEditorUXSettings::MaxLocationSnapValue

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVEditorUXSettings.cpp, строка 324 · function

```
int32 FUVEditorUXSettings::MaxLocationSnapValue()
```

AST · строки 324–327

```
326 Возвращает 5
```

<a id="sym-183676"></a>

## UVSelectToolLocals::FGizmoChange::FGizmoChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 40 · function

```
UVSelectToolLocals::FGizmoChange::FGizmoChange(const FTransform & GizmoBeforeIn)
```

AST · строки 40–43

```
41 Инициализирует — : GizmoBefore(GizmoBeforeIn)
42 Пустое тело функции.
```

<a id="sym-183677"></a>

## UVSelectToolLocals::FGizmoChange::Apply

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 45 · function

```
void UVSelectToolLocals::FGizmoChange::Apply(UObject * Object)
```

AST · строки 45–54

```
48 Объявляет — UInteractiveToolManager* ToolManager = Cast<UInteractiveToolManager>(Object);
49 Объявляет — UUVSelectTool* SelectTool = Cast<UUVSelectTool>(ToolManager->GetActiveTool(EToolSide::Mouse));
50 Если (ensure(SelectTool))
52   Вызывает SelectTool->SetGizmoTransform(GizmoAfter)
```

<a id="sym-183678"></a>

## UVSelectToolLocals::FGizmoChange::Revert

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 56 · function

```
void UVSelectToolLocals::FGizmoChange::Revert(UObject * Object)
```

AST · строки 56–69

```
59 Объявляет — UInteractiveToolManager* ToolManager = Cast<UInteractiveToolManager>(Object);
60 Объявляет — UUVSelectTool* SelectTool = Cast<UUVSelectTool>(ToolManager->GetActiveTool(EToolSide::Mouse));
61 Если (ensure(SelectTool))
66   Записывает в GizmoAfter значение SelectTool->GetGizmoTransform()
67   Вызывает SelectTool->SetGizmoTransform(GizmoBefore)
```

<a id="sym-183679"></a>

## UVSelectToolLocals::FGizmoChange::HasExpired

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 71 · function

```
bool UVSelectToolLocals::FGizmoChange::HasExpired(UObject * Object) const
```

AST · строки 71–76

```
74 Объявляет — UInteractiveToolManager* ToolManager = Cast<UInteractiveToolManager>(Object);
75 Возвращает Cast<UUVSelectTool>(ToolManager->GetActiveTool(EToolSide::Mouse)) == nullptr
```

<a id="sym-183680"></a>

## UVSelectToolLocals::FGizmoChange::ToString

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 79 · function

```
FString UVSelectToolLocals::FGizmoChange::ToString() const
```

Возвращает результат TEXT с аргументами "UVSelectToolLocals::FGizmoChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает TEXT("UVSelectToolLocals::FGizmoChange")
```

<a id="sym-183681"></a>

## UVSelectToolLocals::FGizmoMeshChange::FGizmoMeshChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 106 · function

```
UVSelectToolLocals::FGizmoMeshChange::FGizmoMeshChange(UUVEditorToolMeshInput * UVToolInputObjectIn,TUniquePtr<UE::Geometry::FDynamicMeshChange> UnwrapCanonicalMeshChangeIn,const FTransform & GizmoBeforeIn,const FTransform & GizmoAfterIn)
```

AST · строки 106–117

```
110 Инициализирует — : UVToolInputObject(UVToolInputObjectIn) , UnwrapCanonicalMeshChange(MoveTemp(UnwrapCanonicalMeshChangeIn)) , GizmoBefore(GizmoBeforeIn) , GizmoAfter(GizmoAfterIn)
115 Вызывает ensure(UVToolInputObjectIn)
116 Вызывает ensure(UnwrapCanonicalMeshChange)
```

<a id="sym-183682"></a>

## UVSelectToolLocals::FGizmoMeshChange::Apply

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 119 · function

```
void UVSelectToolLocals::FGizmoMeshChange::Apply(UObject * Object)
```

AST · строки 119–131

```
121 Вызывает UnwrapCanonicalMeshChange->Apply(UVToolInputObject->UnwrapCanonical.Get(), false)
122 Вызывает UVToolInputObject->UpdateFromCanonicalUnwrapUsingMeshChange(*UnwrapCanonicalMeshChange)
124 Объявляет — UInteractiveToolManager* ToolManager = Cast<UInteractiveToolManager>(Object);
125 Объявляет — UUVSelectTool* SelectTool = Cast<UUVSelectTool>(ToolManager->GetActiveTool(EToolSide::Mouse));
126 Если (SelectTool)
128   Вызывает SelectTool->SetGizmoTransform(GizmoAfter)
```

<a id="sym-183683"></a>

## UVSelectToolLocals::FGizmoMeshChange::Revert

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 133 · function

```
void UVSelectToolLocals::FGizmoMeshChange::Revert(UObject * Object)
```

AST · строки 133–144

```
135 Вызывает UnwrapCanonicalMeshChange->Apply(UVToolInputObject->UnwrapCanonical.Get(), true)
136 Вызывает UVToolInputObject->UpdateFromCanonicalUnwrapUsingMeshChange(*UnwrapCanonicalMeshChange)
138 Объявляет — UInteractiveToolManager* ToolManager = Cast<UInteractiveToolManager>(Object);
139 Объявляет — UUVSelectTool* SelectTool = Cast<UUVSelectTool>(ToolManager->GetActiveTool(EToolSide::Mouse));
140 Если (SelectTool)
142   Вызывает SelectTool->SetGizmoTransform(GizmoBefore)
```

<a id="sym-183684"></a>

## UVSelectToolLocals::FGizmoMeshChange::HasExpired

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 146 · function

```
bool UVSelectToolLocals::FGizmoMeshChange::HasExpired(UObject * Object) const
```

AST · строки 146–149

```
148 Возвращает !(UVToolInputObject.IsValid() && UVToolInputObject->IsValid() && UnwrapCanonicalMeshChange)
```

<a id="sym-183685"></a>

## UVSelectToolLocals::FGizmoMeshChange::ToString

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 152 · function

```
FString UVSelectToolLocals::FGizmoMeshChange::ToString() const
```

Возвращает результат TEXT с аргументами "UVSelectToolLocals::FGizmoMeshChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает TEXT("UVSelectToolLocals::FGizmoMeshChange")
```

<a id="sym-183686"></a>

## UUVSelectToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 171 · function

```
bool UUVSelectToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 171–174

```
173 Возвращает Targets && Targets->Num() > 0
```

<a id="sym-183687"></a>

## UUVSelectToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 176 · function

```
UInteractiveTool * UUVSelectToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 176–182

```
178 Объявляет — UUVSelectTool* NewTool = NewObject<UUVSelectTool>(SceneState.ToolManager);
179 Вызывает NewTool->SetTargets(*Targets)
181 Возвращает NewTool
```

<a id="sym-183688"></a>

## UUVSelectTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 184 · function

```
void UUVSelectTool::Setup()
```

AST · строки 184–302

```
186 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVSelectTool_Setup)
188 Объявляет — using namespace UVSelectToolLocals;
190 Вызывает check(Targets.Num() > 0)
192 Вызывает UInteractiveTool::Setup()
194 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "UV Select Tool"))
197 Объявляет — UContextObjectStore* ContextStore = GetToolManager()->GetContextObjectStore();
198 Записывает в EmitChangeAPI значение ContextStore->FindContext<UUVToolEmitChangeAPI>()
199 Записывает в ViewportButtonsAPI значение ContextStore->FindContext<UUVToolViewportButtonsAPI>()
200 Записывает в SelectionAPI значение ContextStore->FindContext<UUVToolSelectionAPI>()
202 Вызывает ViewportButtonsAPI->SetGizmoButtonsEnabled(true)
203 Вызывает ViewportButtonsAPI->OnGizmoModeChange.AddWeakLambda(this, [this](UUVToolViewportButtonsAPI::EGizmoMode NewGizmoMode) { UpdateGizmo(); })
208 Вызывает SelectionAPI->OnSelectionChanged.AddUObject(this, &UUVSelectTool::OnSelectionChanged)
209 Вызывает SelectionAPI->OnPreSelectionChange.AddWeakLambda(this, [this](bool bEmitChange, uint32 SelectionChangeType) { if (bEmitChange) { EmitChangeAPI->EmitToolIndependentChange(GetToolManager(), MakeUnique<FGizmoChange>(TransformGizmo->GetGizmoTransform()), GizmoChangeTransactionName); } })
222 Цикл — for (int32 i = 0; i < Targets.Num(); ++i)
224   Вызывает Targets[i]->OnCanonicalModified.AddWeakLambda(this, [this] (UUVEditorToolMeshInput* InputObject, const UUVEditorToolMeshInput::FCanonicalModifiedInfo& Info) { if (bUpdateGizmoOnCanonicalChange) // Used to avoid reacting to broadcasts that we ourselves caused via gizmo movement { // We update the gizmo with 'true' here to have the selection api recompute the // centroid because it may not yet be notified that the mesh has changed. ReinitializeFromSelection(true); SelectionAPI->RebuildUnwrapHighlight(TransformGizmo->GetGizmoTransform()); } })
238 Объявляет — UInteractiveGizmoManager* GizmoManager = GetToolManager()->GetPairedGizmoManager();
239 Объявляет — UTransformProxy* TransformProxy = NewObject<UTransformProxy>(this);
240 Записывает в TransformGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GizmoManager, ETransformGizmoSubElements::TranslateAxisX | ETransformGizmoSubElements::TranslateAxisY | ETransformGizmoSubElements::TranslatePlaneXY | ETransformGizmoSubElements::ScaleAxisX | ETransformGizmoSubElements::ScaleAxisY | ETransformGizmoSubElements::ScalePlaneXY | ETransformGizmoSubElements::RotateAxisZ, this)
245 Вызывает TransformProxy->OnBeginTransformEdit.AddUObject(this, &UUVSelectTool::GizmoTransformStarted)
246 Вызывает TransformProxy->OnTransformChanged.AddUObject(this, &UUVSelectTool::GizmoTransformChanged)
247 Вызывает TransformProxy->OnEndTransformEdit.AddUObject(this, &UUVSelectTool::GizmoTransformEnded)
254 Записывает в TransformGizmo->bSnapToWorldGrid значение false
255 Записывает в TransformGizmo->bSnapToWorldRotGrid значение false
256 Записывает в TransformGizmo->bUseContextCoordinateSystem значение false
257 Записывает в TransformGizmo->bSnapToScaleGrid значение false
259 Вызывает TransformGizmo->SetActiveTarget(TransformProxy, GetToolManager())
265 Перебор — for (UActorComponent* Component : TransformGizmo->GetGizmoActor()->GetComponents())
267   Объявляет — UGizmoBaseComponent* GizmoComponent = Cast<UGizmoBaseComponent>(Component);
268   Если (GizmoComponent)
270     Записывает в GizmoComponent->bUseEditorCompositing значение true
274 Вызывает SelectionAPI->SetSelectionMechanicEnabled(true)
277 Вызывает SelectionAPI->SetHighlightVisible(true, true)
278 Объявляет — UUVToolSelectionAPI::FHighlightOptions HighlightOptions;
279 Записывает в HighlightOptions.bBaseHighlightOnPreviews значение true
280 Записывает в HighlightOptions.bAutoUpdateApplied значение true
281 Записывает в HighlightOptions.bAutoUpdateUnwrap значение true
282 Записывает в HighlightOptions.bUseCentroidForUnwrapAutoUpdate значение true
283 Записывает в HighlightOptions.bShowPairedEdgeHighlights значение true
284 Вызывает SelectionAPI->SetHighlightOptions(HighlightOptions)
286 Если (SelectionAPI->HaveSelections())
289   Вызывает OnSelectionChanged(false, (uint32)ESelectionChangeTypeFlag::SelectionChanged)
290   Вызывает SelectionAPI->RebuildUnwrapHighlight(TransformGizmo->GetGizmoTransform())
291   Вызывает SelectionAPI->RebuildAppliedPreviewHighlight()
293 Иначе
296   Вызывает UpdateGizmo()
299 Вызывает GetToolManager()->DisplayMessage(LOCTEXT("SelectToolStatusBarMessage", "Select elements in the viewport. Activate transform gizmo in viewport to transform them."), EToolMessageLevel::UserNotification)
```

<a id="sym-183689"></a>

## UUVSelectTool::Setup::__anon5cc7e3230102

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 204 · function

```
UUVSelectTool::Setup::__anon5cc7e3230102(UUVToolViewportButtonsAPI::EGizmoMode NewGizmoMode)
```

Лямбда AST · строки 204–206

```
204 Захват лямбды — [this]
205 Вызывает UpdateGizmo()
```

<a id="sym-183690"></a>

## UUVSelectTool::Setup::__anon5cc7e3230202

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 210 · function

```
UUVSelectTool::Setup::__anon5cc7e3230202(bool bEmitChange, uint32 SelectionChangeType)
```

Лямбда AST · строки 210–217

```
210 Захват лямбды — [this]
211 Если (bEmitChange)
213   Вызывает EmitChangeAPI->EmitToolIndependentChange(GetToolManager(), MakeUnique<FGizmoChange>(TransformGizmo->GetGizmoTransform()), GizmoChangeTransactionName)
```

<a id="sym-183691"></a>

## UUVSelectTool::Setup::__anon5cc7e3230302

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 226 · function

```
UUVSelectTool::Setup::__anon5cc7e3230302(UUVEditorToolMeshInput* InputObject, const UUVEditorToolMeshInput::FCanonicalModifiedInfo& Info)
```

Лямбда AST · строки 226–234

```
224 Захват лямбды — [this]
227 Если (bUpdateGizmoOnCanonicalChange)
231   Вызывает ReinitializeFromSelection(true)
232   Вызывает SelectionAPI->RebuildUnwrapHighlight(TransformGizmo->GetGizmoTransform())
```

<a id="sym-183692"></a>

## UUVSelectTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 304 · function

```
void UUVSelectTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 304–337

```
306 Объявляет — using namespace UVSelectToolLocals;
308 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVSelectTool_Shutdown)
312 Если (SelectionAPI->HaveSelections() && !TransformGizmo->GetGizmoTransform().RotationEquals(FTransform::Identity))
314   Вызывает EmitChangeAPI->EmitToolIndependentChange(GetToolManager(), MakeUnique<FGizmoChange>(TransformGizmo->GetGizmoTransform()), GizmoChangeTransactionName)
319 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
321   Вызывает Target->OnCanonicalModified.RemoveAll(this)
325 Вызывает SelectionAPI->SetSelectionMechanicEnabled(false)
326 Вызывает SelectionAPI->SetHighlightVisible(false, false)
329 Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
331 Вызывает ViewportButtonsAPI->OnGizmoModeChange.RemoveAll(this)
332 Вызывает ViewportButtonsAPI->SetGizmoButtonsEnabled(false)
334 Записывает в ViewportButtonsAPI значение nullptr
335 Записывает в EmitChangeAPI значение nullptr
336 Записывает в SelectionAPI значение nullptr
```

<a id="sym-183693"></a>

## UUVSelectTool::GetGizmoTransform

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 339 · function

```
FTransform UUVSelectTool::GetGizmoTransform() const
```

Возвращает результат TransformGizmo->GetGizmoTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает TransformGizmo->GetGizmoTransform()
```

<a id="sym-183694"></a>

## UUVSelectTool::SetGizmoTransform

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 344 · function

```
void UUVSelectTool::SetGizmoTransform(const FTransform & NewTransform)
```

AST · строки 344–348

```
346 Вызывает TransformGizmo->ReinitializeGizmoTransform(NewTransform)
347 Вызывает SelectionAPI->RebuildUnwrapHighlight(NewTransform)
```

<a id="sym-183695"></a>

## UUVSelectTool::OnPropertyModified

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 350 · function

```
void UUVSelectTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 350–352

```
351 Пустое тело функции.
```

<a id="sym-183696"></a>

## UUVSelectTool::UpdateGizmo

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 354 · function

```
void UUVSelectTool::UpdateGizmo(bool bForceRecomputeSelectionCenters)
```

AST · строки 354–364

```
356 Если (SelectionAPI->HaveSelections())
358   Вызывает TransformGizmo->ReinitializeGizmoTransform(FTransform(SelectionAPI->GetUnwrapSelectionBoundingBoxCenter(bForceRecomputeSelectionCenters)))
361 Вызывает TransformGizmo->SetVisibility( ViewportButtonsAPI->GetGizmoMode() != UUVToolViewportButtonsAPI::EGizmoMode::Select && SelectionAPI->HaveSelections())
```

<a id="sym-183697"></a>

## UUVSelectTool::OnSelectionChanged

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 366 · function

```
void UUVSelectTool::OnSelectionChanged(bool,uint32 SelectionChangeType)
```

AST · строки 366–378

```
368 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVSelectTool_OnSelectionChanged)
370 Объявляет — using namespace UVSelectToolLocals;
372 Если (!(SelectionChangeType & (uint32)ESelectionChangeTypeFlag::SelectionChanged))
374   Завершает вызов без значения
377 Вызывает ReinitializeFromSelection(false)
```

<a id="sym-183698"></a>

## UUVSelectTool::ReinitializeFromSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 380 · function

```
void UUVSelectTool::ReinitializeFromSelection(bool bForceRecomputeCachedSelectionCentroid)
```

AST · строки 380–484

```
382 Вызывает MovingVidsPerSelection.Reset()
383 Вызывает MovingVertOriginalPositionsPerSelection.Reset()
384 Вызывает RenderUpdateTidsPerSelection.Reset()
386 Записывает в CurrentSelections значение SelectionAPI->GetSelections()
390 Перебор — for (const FUVToolSelection& Selection : CurrentSelections)
392   Если (!ensure(Selection.Target.IsValid() && Selection.AreElementsPresentInMesh(*Selection.Target->UnwrapCanonical)))
399     Вызывает SelectionAPI->ClearSelections(false, false)
400     Выходит из ближайшего цикла или switch — break;
404 Цикл — for (int32 SelectionIndex = 0; SelectionIndex < CurrentSelections.Num(); ++SelectionIndex)
406   Объявляет — const FUVToolSelection& Selection = CurrentSelections[SelectionIndex];
407   Объявляет — const UUVEditorToolMeshInput* Target = Selection.Target.Get();
408   Объявляет — const FDynamicMesh3* UnwrapMesh = Target->UnwrapCanonical.Get();
411   Объявляет — TArray<int32> VidSet;
412   Объявляет — TArray<int32> TidSet;
413   Если (Selection.Type == FUVToolSelection::EType::Triangle)
415     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Triangle)
417     Вызывает VidSet.SetNumUninitialized(Selection.SelectedIDs.Num() * 3)
418     Вызывает TidSet.SetNumUninitialized(Selection.SelectedIDs.Num())
420     Объявляет — int32 TIndex = 0;
421     Перебор — for (const int32 Tid : Selection.SelectedIDs)
423       Объявляет — const FIndex3i TriVids = UnwrapMesh->GetTriangle(Tid);
424       Записывает в VidSet[TIndex * 3 + 0] значение TriVids[0]
425       Записывает в VidSet[TIndex * 3 + 1] значение TriVids[1]
426       Записывает в VidSet[TIndex * 3 + 2] значение TriVids[2]
427       Записывает в TidSet[TIndex++] значение Tid
430   Иначе
430     Если (Selection.Type == FUVToolSelection::EType::Edge)
432       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Edge)
434       Вызывает VidSet.SetNumUninitialized(Selection.SelectedIDs.Num() * 2)
435       Вызывает TidSet.Reserve(Selection.SelectedIDs.Num())
437       Объявляет — int32 VIndex = 0;
438       Объявляет — TArray<int> Tids;
439       Перебор — for (const int32 Eid : Selection.SelectedIDs)
441         Объявляет — const FIndex2i EdgeVids = UnwrapMesh->GetEdgeV(Eid);
442         Записывает в VidSet[VIndex++] значение EdgeVids[0]
443         Записывает в VidSet[VIndex++] значение EdgeVids[1]
445         Вызывает Tids.Reset()
446         Вызывает UnwrapMesh->GetVtxTriangles(EdgeVids[0], Tids)
447         Вызывает UnwrapMesh->GetVtxTriangles(EdgeVids[1], Tids)
448         Вызывает TidSet.Append(Tids)
451     Иначе
451       Если (Selection.Type == FUVToolSelection::EType::Vertex)
453         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Vertex)
455         Вызывает VidSet.SetNumUninitialized(Selection.SelectedIDs.Num())
457         Объявляет — int32 VIndex = 0;
458         Объявляет — FDynamicMesh3::FLocalIntArray Tids;
459         Перебор — for (const int32 Vid : Selection.SelectedIDs)
461           Записывает в VidSet[VIndex++] значение Vid
463           Вызывает Tids.Reset()
464           Вызывает UnwrapMesh->GetVtxTriangles(Vid, Tids)
465           Вызывает TidSet.Append(Tids)
468       Иначе
470         Вызывает ensure(false)
474   Вызывает VidSet.Sort()
475   Вызывает VidSet.SetNum(Algo::Unique(VidSet))
476   Вызывает TidSet.Sort()
477   Вызывает TidSet.SetNum(Algo::Unique(TidSet))
479   Вызывает MovingVidsPerSelection.Emplace(VidSet)
480   Вызывает RenderUpdateTidsPerSelection.Emplace(TidSet)
483 Вызывает UpdateGizmo(bForceRecomputeCachedSelectionCentroid)
```

<a id="sym-183699"></a>

## UUVSelectTool::GizmoTransformStarted

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 486 · function

```
void UUVSelectTool::GizmoTransformStarted(UTransformProxy * Proxy)
```

AST · строки 486–510

```
488 Записывает в bInDrag значение true
490 Записывает в InitialGizmoFrame значение FFrame3d(TransformGizmo->ActiveTarget->GetTransform())
492 Вызывает MovingVertOriginalPositionsPerSelection.Reset()
494 Цикл — for (int32 SelectionIndex = 0; SelectionIndex < CurrentSelections.Num(); ++SelectionIndex)
496   Объявляет — FDynamicMesh3* Mesh = CurrentSelections[SelectionIndex].Target->UnwrapCanonical.Get();
497   Объявляет — const TArray<int32>& MovingVids = MovingVidsPerSelection[SelectionIndex];
499   Вызывает MovingVertOriginalPositionsPerSelection.Emplace()
500   Объявляет — TArray<FVector3d>& MovingVertOriginalPositions = MovingVertOriginalPositionsPerSelection.Last();
501   Вызывает MovingVertOriginalPositions.SetNum(MovingVids.Num())
505   Цикл — for (int32 i = 0; i < MovingVids.Num(); ++i)
507     Записывает в MovingVertOriginalPositions[i] значение InitialGizmoFrame.ToFramePoint(Mesh->GetVertex(MovingVids[i]))
```

<a id="sym-183700"></a>

## UUVSelectTool::GizmoTransformChanged

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 512 · function

```
void UUVSelectTool::GizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

AST · строки 512–586

```
517 Если (!bInDrag)
519   Завершает вызов без значения
522 Объявляет — FTransform DeltaTransform = Transform.GetRelativeTransform(InitialGizmoFrame.ToFTransform());
524 Если (!DeltaTransform.GetTranslation().IsNearlyZero() || !DeltaTransform.GetRotation().IsIdentity() || Transform.GetScale3D() != FVector::One())
527   Объявляет — FTransform SnappedDeltaTransform = DeltaTransform;
528   Объявляет — bool bSnapExecuted = false;
530   Если (!DeltaTransform.GetTranslation().IsNearlyZero() && ViewportButtonsAPI->GetSnapEnabled(UUVToolViewportButtonsAPI::ESnapTypeFlag::Location))
533     Объявляет — float SnapValue = ViewportButtonsAPI->GetSnapValue(UUVToolViewportButtonsAPI::ESnapTypeFlag::Location);
534     Объявляет — FVector Translation = DeltaTransform.GetTranslation();
535     Записывает в Translation значение Translation.GridSnap(SnapValue * FUVEditorUXSettings::UVMeshScalingFactor)
536     Записывает в Translation значение Transform.GetRotation() * Translation
537     Вызывает SnappedDeltaTransform.SetTranslation(Translation)
538     Записывает в bSnapExecuted значение true
541   Если (!DeltaTransform.GetRotation().IsIdentity() && ViewportButtonsAPI->GetSnapEnabled(UUVToolViewportButtonsAPI::ESnapTypeFlag::Rotation))
544     Объявляет — float SnapValue = ViewportButtonsAPI->GetSnapValue(UUVToolViewportButtonsAPI::ESnapTypeFlag::Rotation);
545     Объявляет — FQuat DeltaRotation = DeltaTransform.GetRotation();
546     Объявляет — FVector DeltaPosition = InitialGizmoFrame.Origin;
548     Объявляет — FRotator Rotator(DeltaTransform.GetRotation());
549     Объявляет — FRotator RotGrid(SnapValue, SnapValue, SnapValue);
550     Записывает в Rotator значение Rotator.GridSnap(RotGrid)
551     Записывает в DeltaPosition значение ( Rotator.Quaternion() * -DeltaPosition ) + DeltaPosition
553     Вызывает SnappedDeltaTransform.SetRotation(Rotator.Quaternion())
554     Вызывает SnappedDeltaTransform.SetLocation(DeltaPosition)
555     Записывает в bSnapExecuted значение true
558   Если (Transform.GetScale3D() != FVector::One() && ViewportButtonsAPI->GetSnapEnabled(UUVToolViewportButtonsAPI::ESnapTypeFlag::Scale))
561     Объявляет — float SnapValue = ViewportButtonsAPI->GetSnapValue(UUVToolViewportButtonsAPI::ESnapTypeFlag::Scale);
562     Объявляет — FVector DeltaScale = DeltaTransform.GetScale3D();
563     Объявляет — FVector DeltaPosition = InitialGizmoFrame.Origin;
564     Записывает в DeltaScale значение DeltaScale.GridSnap(SnapValue)
565     Записывает в DeltaPosition значение (DeltaScale * -DeltaPosition) + DeltaPosition
567     Вызывает SnappedDeltaTransform.SetScale3D(DeltaScale)
568     Вызывает SnappedDeltaTransform.SetLocation(DeltaPosition)
569     Записывает в bSnapExecuted значение true
573   Объявляет — FTransform SnappedTransform = InitialGizmoFrame.ToFTransform() * SnappedDeltaTransform;
575   Если (bSnapExecuted)
577     Записывает в UnappliedGizmoTransform значение SnappedTransform
578     Вызывает TransformGizmo->ReinitializeGizmoTransform(SnappedTransform)
580   Иначе
582     Записывает в UnappliedGizmoTransform значение Transform
584   Записывает в bGizmoTransformNeedsApplication значение true
```

<a id="sym-183701"></a>

## UUVSelectTool::GizmoTransformEnded

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 588 · function

```
void UUVSelectTool::GizmoTransformEnded(UTransformProxy * Proxy)
```

AST · строки 588–634

```
590 Записывает в bInDrag значение false
592 Объявляет — const FText TransactionName(LOCTEXT("DragCompleteTransactionName", "Move Items"));
593 Вызывает EmitChangeAPI->BeginUndoTransaction(TransactionName)
595 Цикл — for (int32 SelectionIndex = 0; SelectionIndex < CurrentSelections.Num(); ++SelectionIndex)
597   Объявляет — UUVEditorToolMeshInput* Target = CurrentSelections[SelectionIndex].Target.Get();
598   Объявляет — const TArray<int32>& MovingVids = MovingVidsPerSelection[SelectionIndex];
605   Объявляет — FDynamicMeshChangeTracker ChangeTracker(Target->UnwrapCanonical.Get());
606   Вызывает ChangeTracker.BeginChange()
607   Вызывает ChangeTracker.SaveTriangles(RenderUpdateTidsPerSelection[SelectionIndex], true)
610   Если (bGizmoTransformNeedsApplication)
612     Вызывает ApplyGizmoTransform()
619   Объявляет — TGuardValue<bool> GizmoUpdateGuard(bUpdateGizmoOnCanonicalChange, false);
621   Вызывает Target->UpdateCanonicalFromPreviews(&MovingVids, UUVEditorToolMeshInput::NONE_CHANGED_ARG)
624   Вызывает EmitChangeAPI->EmitToolIndependentChange(GetToolManager(), MakeUnique<UVSelectToolLocals::FGizmoMeshChange>( Target, ChangeTracker.EndChange(), InitialGizmoFrame.ToFTransform(), TransformGizmo->GetGizmoTransform()), TransactionName)
629   Вызывает TransformGizmo->SetNewChildScale(FVector::One())
631   Вызывает SelectionAPI->RebuildUnwrapHighlight(TransformGizmo->GetGizmoTransform())
633 Вызывает EmitChangeAPI->EndUndoTransaction()
```

<a id="sym-183702"></a>

## UUVSelectTool::ApplyGizmoTransform

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 640 · function

```
void UUVSelectTool::ApplyGizmoTransform()
```

AST · строки 640–666

```
642 Объявляет — FTransformSRT3d TransformToApply(UnappliedGizmoTransform);
644 Цикл — for (int32 SelectionIndex = 0; SelectionIndex < CurrentSelections.Num(); ++SelectionIndex)
646   Объявляет — UUVEditorToolMeshInput* Target = CurrentSelections[SelectionIndex].Target.Get();
647   Объявляет — const TArray<int32>& MovingVids = MovingVidsPerSelection[SelectionIndex];
648   Объявляет — const TArray<FVector3d>& MovingVertOriginalPositions = MovingVertOriginalPositionsPerSelection[SelectionIndex];
650   Вызывает Target->UnwrapPreview->PreviewMesh->DeferredEditMesh([&TransformToApply, &MovingVids, &MovingVertOriginalPositions](FDynamicMesh3& MeshIn) { for (int32 i = 0; i < MovingVids.Num(); ++i) { MeshIn.SetVertex(MovingVids[i], TransformToApply.TransformPosition(MovingVertOriginalPositions[i])); } }, false)
658   Вызывает Target->UpdateUnwrapPreviewOverlayFromPositions(&MovingVids, UUVEditorToolMeshInput::NONE_CHANGED_ARG, &RenderUpdateTidsPerSelection[SelectionIndex])
660   Вызывает Target->UpdateAppliedPreviewFromUnwrapPreview(&MovingVids, UUVEditorToolMeshInput::NONE_CHANGED_ARG, &RenderUpdateTidsPerSelection[SelectionIndex])
664 Вызывает SelectionAPI->SetUnwrapHighlightTransform((FTransform)TransformToApply)
665 Записывает в bGizmoTransformNeedsApplication значение false
```

<a id="sym-183703"></a>

## UUVSelectTool::ApplyGizmoTransform::__anon5cc7e3230402

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 651 · function

```
UUVSelectTool::ApplyGizmoTransform::__anon5cc7e3230402(FDynamicMesh3& MeshIn)
```

Лямбда AST · строки 651–656

```
650 Захват лямбды — [&TransformToApply, &MovingVids, &MovingVertOriginalPositions]
652 Цикл — for (int32 i = 0; i < MovingVids.Num(); ++i)
654   Вызывает MeshIn.SetVertex(MovingVids[i], TransformToApply.TransformPosition(MovingVertOriginalPositions[i]))
```

<a id="sym-183704"></a>

## UUVSelectTool::Render

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 668 · function

```
void UUVSelectTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 668–670

```
669 Пустое тело функции.
```

<a id="sym-183705"></a>

## UUVSelectTool::DrawHUD

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 672 · function

```
void UUVSelectTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 672–674

```
673 Пустое тело функции.
```

<a id="sym-183706"></a>

## UUVSelectTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 676 · function

```
void UUVSelectTool::OnTick(float DeltaTime)
```

AST · строки 676–682

```
678 Если (bGizmoTransformNeedsApplication)
680   Вызывает ApplyGizmoTransform()
```

<a id="sym-183707"></a>

## UUVSelectTool::CanCurrentlyNestedCancel

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 684 · function

```
bool UUVSelectTool::CanCurrentlyNestedCancel()
```

AST · строки 684–687

```
686 Возвращает CurrentSelections.Num() > 0
```

<a id="sym-183708"></a>

## UUVSelectTool::ExecuteNestedCancelCommand

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 689 · function

```
bool UUVSelectTool::ExecuteNestedCancelCommand()
```

AST · строки 689–702

```
691 Если (CurrentSelections.Num() > 0)
693   Вызывает SelectionAPI->BeginChange()
694   Вызывает SelectionAPI->ClearSelections(false, false)
695   Вызывает SelectionAPI->ClearUnsetElementAppliedMeshSelections(false, false)
696   Вызывает SelectionAPI->EndChangeAndEmitIfModified(true)
698   Возвращает true
701 Возвращает false
```

<a id="sym-183709"></a>

## UUVSelectTool::SelectAll

Plugins/Editor/UVEditor/Source/UVEditorTools/Private/UVSelectTool.cpp, строка 704 · function

```
void UUVSelectTool::SelectAll()
```

AST · строки 704–744

```
706 Объявляет — UUVToolSelectionAPI::EUVEditorSelectionMode CurrentSelectionMode = ViewportButtonsAPI->GetSelectionMode();
707 Объявляет — FUVToolSelection::EType SelectionType = FUVToolSelection::EType::Triangle;
708 Если (CurrentSelectionMode == UUVToolSelectionAPI::EUVEditorSelectionMode::None)
710   Завершает вызов без значения
713 Выбор ветви — switch (CurrentSelectionMode)
715   Ветка UUVToolSelectionAPI::EUVEditorSelectionMode::Vertex
716     Записывает в SelectionType значение FUVToolSelection::EType::Vertex
717     Выходит из ближайшего цикла или switch — break;
718   Ветка UUVToolSelectionAPI::EUVEditorSelectionMode::Edge
719     Записывает в SelectionType значение FUVToolSelection::EType::Edge
720     Выходит из ближайшего цикла или switch — break;
721   Ветка UUVToolSelectionAPI::EUVEditorSelectionMode::Triangle
722   Ветка UUVToolSelectionAPI::EUVEditorSelectionMode::Island
723   Ветка UUVToolSelectionAPI::EUVEditorSelectionMode::Mesh
724     Записывает в SelectionType значение FUVToolSelection::EType::Triangle
725     Выходит из ближайшего цикла или switch — break;
726   Ветка default
727     Вызывает ensure(false)
730 Вызывает SelectionAPI->BeginChange()
731 Вызывает SelectionAPI->ClearSelections(false, false)
732 Вызывает SelectionAPI->ClearUnsetElementAppliedMeshSelections(false, false)
734 Объявляет — TArray<FUVToolSelection> AllSelections;
735 Вызывает AllSelections.SetNum(Targets.Num())
736 Цикл — for (int32 AssetID = 0; AssetID < Targets.Num(); ++AssetID)
738   Записывает в AllSelections[AssetID].Target значение Targets[AssetID]
739   Вызывает AllSelections[AssetID].SelectAll(*Targets[AssetID]->UnwrapCanonical, SelectionType)
741 Вызывает SelectionAPI->SetSelections(AllSelections, false, false)
743 Вызывает SelectionAPI->EndChangeAndEmitIfModified(true)
```

<a id="sym-183710"></a>

## UUVMakeIslandAction::CanExecuteAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Actions/UVMakeIslandAction.h, строка 26 · prototype

```
UE_API bool UUVMakeIslandAction::CanExecuteAction() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183055)

<a id="sym-183711"></a>

## UUVMakeIslandAction::ExecuteAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Actions/UVMakeIslandAction.h, строка 27 · prototype

```
UE_API bool UUVMakeIslandAction::ExecuteAction()
```

[Разбор связанной реализации](symbols-0184.md#sym-183056)

<a id="sym-183712"></a>

## PREDECLARE_GEOMETRY

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Actions/UVSeamSewAction.h, строка 17 · prototype

```
PREDECLARE_GEOMETRY(class FUVEditorDynamicMeshSelection)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-183713"></a>

## PREDECLARE_GEOMETRY

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Actions/UVSeamSewAction.h, строка 18 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-183714"></a>

## UUVSeamSewAction::CanExecuteAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Actions/UVSeamSewAction.h, строка 30 · prototype

```
UE_API bool UUVSeamSewAction::CanExecuteAction() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183059)

<a id="sym-183715"></a>

## UUVSeamSewAction::ExecuteAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Actions/UVSeamSewAction.h, строка 31 · prototype

```
UE_API bool UUVSeamSewAction::ExecuteAction()
```

[Разбор связанной реализации](symbols-0184.md#sym-183060)

<a id="sym-183716"></a>

## UUVSeamSewAction::FindSewEdgeOppositePairing

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Actions/UVSeamSewAction.h, строка 33 · prototype

```
UE_API int32 UUVSeamSewAction::FindSewEdgeOppositePairing(const FDynamicMesh3 & UnwrapMesh,const FDynamicMesh3 & AppliedMesh,int32 UVLayerIndex,int32 UnwrapEid,bool & bWouldPreferOppositeOrderOut)
```

[Разбор связанной реализации](symbols-0184.md#sym-183058)

<a id="sym-183717"></a>

## UUVSplitAction::CanExecuteAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Actions/UVSplitAction.h, строка 18 · prototype

```
UE_API bool UUVSplitAction::CanExecuteAction() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183064)

<a id="sym-183718"></a>

## UUVSplitAction::ExecuteAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Actions/UVSplitAction.h, строка 19 · prototype

```
UE_API bool UUVSplitAction::ExecuteAction()
```

[Разбор связанной реализации](symbols-0184.md#sym-183065)

<a id="sym-183719"></a>

## UUVToolAction::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Actions/UVToolAction.h, строка 21 · prototype

```
UE_API void UUVToolAction::Setup(UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0184.md#sym-183066)

<a id="sym-183720"></a>

## UUVToolAction::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Actions/UVToolAction.h, строка 22 · prototype

```
UE_API void UUVToolAction::Shutdown()
```

[Разбор связанной реализации](symbols-0184.md#sym-183067)

<a id="sym-183721"></a>

## UUVToolAction::CanExecuteAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Actions/UVToolAction.h, строка 23 · function

```
bool UUVToolAction::CanExecuteAction() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-183722"></a>

## UUVToolAction::ExecuteAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Actions/UVToolAction.h, строка 24 · function

```
bool UUVToolAction::ExecuteAction()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-183723"></a>

## UUVToolAction::GetToolManager

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Actions/UVToolAction.h, строка 35 · function

```
UInteractiveToolManager * UUVToolAction::GetToolManager() const
```

Возвращает результат ToolManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает ToolManager.Get()
```

<a id="sym-183724"></a>

## UUVToolAssetInputsContext::Initialize

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolAssetInputsContext.h, строка 20 · function

```
void UUVToolAssetInputsContext::Initialize(TArray<TObjectPtr<UObject>> AssetsIn,TArray<FTransform> TransformsIn)
```

AST · строки 20–25

```
22 Записывает в Assets значение MoveTemp(AssetsIn)
23 Записывает в Transforms значение MoveTemp(TransformsIn)
24 Вызывает ensure(Transforms.Num() == Assets.Num())
```

<a id="sym-183725"></a>

## UUVToolAssetInputsContext::GetAssetInputs

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolAssetInputsContext.h, строка 27 · function

```
void UUVToolAssetInputsContext::GetAssetInputs(TArray<TObjectPtr<UObject>> & AssetsOut,TArray<FTransform> & TransformsOut) const
```

AST · строки 27–31

```
29 Записывает в AssetsOut значение Assets
30 Записывает в TransformsOut значение Transforms
```

<a id="sym-183726"></a>

## PREDECLARE_GEOMETRY

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 18 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-183727"></a>

## UUVToolContextObject::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 39 · function

```
void UUVToolContextObject::Shutdown()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-183728"></a>

## UUVToolContextObject::OnToolEnded

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 45 · function

```
void UUVToolContextObject::OnToolEnded(UInteractiveTool * DeadTool)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-183729"></a>

## UUVToolEmitChangeAPI::Initialize

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 58 · function

```
void UUVToolEmitChangeAPI::Initialize(TObjectPtr<UInteractiveToolManager> ToolManagerIn)
```

Выполняет присваивание ToolManager из ToolManagerIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–61

```
60 Записывает в ToolManager значение ToolManagerIn
```

<a id="sym-183730"></a>

## UUVToolEmitChangeAPI::BeginUndoTransaction

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 63 · function

```
void UUVToolEmitChangeAPI::BeginUndoTransaction(const FText & Description)
```

Передаёт управление ToolManager->BeginUndoTransaction с аргументами Description. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает ToolManager->BeginUndoTransaction(Description)
```

<a id="sym-183731"></a>

## UUVToolEmitChangeAPI::EndUndoTransaction

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 67 · function

```
void UUVToolEmitChangeAPI::EndUndoTransaction()
```

Передаёт управление ToolManager->EndUndoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает ToolManager->EndUndoTransaction()
```

<a id="sym-183732"></a>

## UUVToolEmitChangeAPI::EmitToolIndependentChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 83 · prototype

```
UE_API void UUVToolEmitChangeAPI::EmitToolIndependentChange(UObject * TargetObject,TUniquePtr<FToolCommandChange> Change,const FText & Description)
```

[Разбор связанной реализации](symbols-0184.md#sym-183073)

Комментарий исходника

```
Emit a change that can be undone even if we leave the tool from which it is emitted (as
long as that UV editor instance is still open). 
Minor note: because we undo "out of" tools into a default tool and never out of a default tool,
in practice, tool-independent changes will only ever be applied/reverted in the same tool 
invocation that they were emitted or in the default tool, not in other arbitrary tools.

Since tool-independent changes usually operate on UV editor mesh input object, it is probably
preferable to use EmitToolIndependentUnwrapCanonicalChange, which will set up a proper transaction
for you.
```

<a id="sym-183733"></a>

## UUVToolEmitChangeAPI::EmitToolIndependentUnwrapCanonicalChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 90 · prototype

```
UE_API void UUVToolEmitChangeAPI::EmitToolIndependentUnwrapCanonicalChange(UUVEditorToolMeshInput * InputObject,TUniquePtr<UE::Geometry::FDynamicMeshChange> UnwrapCanonicalMeshChange,const FText & Description)
```

Комментарий исходника

```
A convenience function that is like EmitToolIndependentChange, but uses a FDynamicMeshChange
that operates on the UnwrapCanonical of an input to create a change object that updates the other
views and issues an OnUndoRedo broadcast on the input object.
```

<a id="sym-183734"></a>

## UUVToolEmitChangeAPI::EmitToolDependentChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 97 · prototype

```
UE_API void UUVToolEmitChangeAPI::EmitToolDependentChange(UObject * TargetObject,TUniquePtr<FToolCommandChange> Change,const FText & Description)
```

[Разбор связанной реализации](symbols-0184.md#sym-183075)

Комментарий исходника

```
Emits a change that is considered expired when the active tool does not match the tool that was active
when it was emitted.
```

<a id="sym-183735"></a>

## UUVToolLivePreviewAPI::Initialize

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 113 · prototype

```
UE_API void UUVToolLivePreviewAPI::Initialize(UWorld * WorldIn,UInputRouter * RouterIn,TUniqueFunction<void (FViewCameraState & CameraStateOut)> GetLivePreviewCameraStateFuncIn,TUniqueFunction<void (const UE::Geometry::FAxisAlignedBox3d & BoundingBox)> SetLivePreviewCameraToLookAtVolumeFuncIn,TUniqueFunction<void (const EMouseCursor::Type Cursor,bool bEnableOverride)> SetCursorOverrideFuncIn,UInteractiveGizmoManager * GizmoManager=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-183736"></a>

## UUVToolLivePreviewAPI::GetLivePreviewWorld

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 119 · function

```
UWorld * UUVToolLivePreviewAPI::GetLivePreviewWorld()
```

Возвращает результат World.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает World.Get()
```

<a id="sym-183737"></a>

## UUVToolLivePreviewAPI::GetLivePreviewInputRouter

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 120 · function

```
UInputRouter * UUVToolLivePreviewAPI::GetLivePreviewInputRouter()
```

Возвращает результат InputRouter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает InputRouter.Get()
```

<a id="sym-183738"></a>

## UUVToolLivePreviewAPI::GetGizmoManager

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 121 · function

```
UInteractiveGizmoManager * UUVToolLivePreviewAPI::GetGizmoManager()
```

Возвращает результат GizmoManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает GizmoManager.Get()
```

<a id="sym-183739"></a>

## UUVToolLivePreviewAPI::GetLivePreviewCameraState

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 122 · function

```
void UUVToolLivePreviewAPI::GetLivePreviewCameraState(FViewCameraState & CameraStateOut)
```

AST · строки 122–128

```
124 Если (GetLivePreviewCameraStateFunc)
126   Вызывает GetLivePreviewCameraStateFunc(CameraStateOut)
```

<a id="sym-183740"></a>

## UUVToolLivePreviewAPI::SetLivePreviewCameraToLookAtVolume

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 130 · function

```
void UUVToolLivePreviewAPI::SetLivePreviewCameraToLookAtVolume(const UE::Geometry::FAxisAlignedBox3d & BoundingBox)
```

AST · строки 130–136

```
132 Если (SetLivePreviewCameraToLookAtVolumeFunc)
134   Вызывает SetLivePreviewCameraToLookAtVolumeFunc(BoundingBox)
```

<a id="sym-183741"></a>

## UUVToolLivePreviewAPI::SetCursorOverride

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 138 · function

```
void UUVToolLivePreviewAPI::SetCursorOverride(const EMouseCursor::Type Cursor)
```

AST · строки 138–144

```
140 Если (SetCursorOverrideFunc)
142   Вызывает SetCursorOverrideFunc(Cursor, true)
```

<a id="sym-183742"></a>

## UUVToolLivePreviewAPI::ClearCursorOverride

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 146 · function

```
void UUVToolLivePreviewAPI::ClearCursorOverride()
```

AST · строки 146–152

```
148 Если (SetCursorOverrideFunc)
150   Вызывает SetCursorOverrideFunc(EMouseCursor::Default, false)
```

<a id="sym-183743"></a>

## UUVToolLivePreviewAPI::OnToolEnded

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 154 · prototype

```
UE_API void UUVToolLivePreviewAPI::OnToolEnded(UInteractiveTool * DeadTool)
```

[Разбор связанной реализации](symbols-0184.md#sym-183077)

<a id="sym-183744"></a>

## UUVToolLivePreviewAPI::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 160 · prototype

```
UUVToolLivePreviewAPI::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRender,IToolsContextRenderAPI * RenderAPI)
```

Явное объявление · строки 160–160

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRender,IToolsContextRenderAPI * RenderAPI). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-183745"></a>

## UUVToolLivePreviewAPI::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 167 · prototype

```
UUVToolLivePreviewAPI::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnDrawHUD,FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

Явное объявление · строки 167–167

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDrawHUD,FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-183746"></a>

## FUDIMBlock::BlockU

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 196 · prototype

```
UE_API int32 FUDIMBlock::BlockU() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183078)

<a id="sym-183747"></a>

## FUDIMBlock::BlockV

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 197 · prototype

```
UE_API int32 FUDIMBlock::BlockV() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183079)

<a id="sym-183748"></a>

## FUDIMBlock::SetFromBlocks

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 198 · prototype

```
UE_API void FUDIMBlock::SetFromBlocks(int32 BlockU,int32 BlockV)
```

[Разбор связанной реализации](symbols-0184.md#sym-183080)

<a id="sym-183749"></a>

## UUVTool2DViewportAPI::SetUDIMBlocks

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 210 · function

```
void UUVTool2DViewportAPI::SetUDIMBlocks(TArray<FUDIMBlock> & BlocksIn,bool bBroadcast=true)
```

AST · строки 210–217

```
212 Записывает в UDIMBlocks значение BlocksIn
213 Если (bBroadcast)
215   Вызывает OnUDIMBlockChange.Broadcast(UDIMBlocks)
```

<a id="sym-183750"></a>

## UUVTool2DViewportAPI::GetUDIMBlocks

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 219 · function

```
const TArray<FUDIMBlock> & UUVTool2DViewportAPI::GetUDIMBlocks() const
```

Границы Ctags · строки 219–222

```
221 Возвращает UDIMBlocks
```

<a id="sym-183751"></a>

## UUVTool2DViewportAPI::SetDrawGrid

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 224 · function

```
void UUVTool2DViewportAPI::SetDrawGrid(bool bDrawGridIn,bool bBroadcast=true)
```

AST · строки 224–231

```
226 Записывает в bDrawGrid значение bDrawGridIn
227 Если (bBroadcast)
229   Вызывает OnDrawGridChange.Broadcast(bDrawGrid)
```

<a id="sym-183752"></a>

## UUVTool2DViewportAPI::GetDrawGrid

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 233 · function

```
const bool UUVTool2DViewportAPI::GetDrawGrid() const
```

AST · строки 233–236

```
235 Возвращает bDrawGrid
```

<a id="sym-183753"></a>

## UUVTool2DViewportAPI::SetDrawRulers

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 238 · function

```
void UUVTool2DViewportAPI::SetDrawRulers(bool bDrawRulersIn,bool bBroadcast=true)
```

AST · строки 238–245

```
240 Записывает в bDrawRulers значение bDrawRulersIn
241 Если (bBroadcast)
243   Вызывает OnDrawRulersChange.Broadcast(bDrawRulers)
```

<a id="sym-183754"></a>

## UUVTool2DViewportAPI::GetDrawRulers

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 247 · function

```
const bool UUVTool2DViewportAPI::GetDrawRulers() const
```

AST · строки 247–250

```
249 Возвращает bDrawRulers
```

<a id="sym-183755"></a>

## UUVTool2DViewportAPI::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 253 · prototype

```
UUVTool2DViewportAPI::DECLARE_MULTICAST_DELEGATE_OneParam(FOnUDIMBlockChange,const TArray<FUDIMBlock> & UDIMBlocks)
```

Явное объявление · строки 253–253

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUDIMBlockChange,const TArray<FUDIMBlock> & UDIMBlocks). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-183756"></a>

## UUVTool2DViewportAPI::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 256 · prototype

```
UUVTool2DViewportAPI::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDrawGridChange,bool bDrawGrid)
```

Явное объявление · строки 256–256

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDrawGridChange,bool bDrawGrid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-183757"></a>

## UUVTool2DViewportAPI::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 259 · prototype

```
UUVTool2DViewportAPI::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDrawRulersChange,bool bDrawRulers)
```

Явное объявление · строки 259–259

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDrawRulersChange,bool bDrawRulers). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-183758"></a>

## UUVToolAssetAndChannelAPI::GetCurrentChannelVisibility

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 284 · function

```
TArray<int32> UUVToolAssetAndChannelAPI::GetCurrentChannelVisibility()
```

AST · строки 284–291

```
286 Если (GetCurrentChannelVisibilityFunc)
288   Возвращает GetCurrentChannelVisibilityFunc()
290 Возвращает TArray<int32>()
```

<a id="sym-183759"></a>

## UUVToolAssetAndChannelAPI::RequestChannelVisibilityChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 293 · function

```
void UUVToolAssetAndChannelAPI::RequestChannelVisibilityChange(const TArray<int32> & ChannelPerAsset,bool bEmitUndoTransaction=true)
```

AST · строки 293–299

```
295 Если (RequestChannelVisibilityChangeFunc)
297   Вызывает RequestChannelVisibilityChangeFunc(ChannelPerAsset, bEmitUndoTransaction)
```

<a id="sym-183760"></a>

## UUVToolAssetAndChannelAPI::NotifyOfAssetChannelCountChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 301 · function

```
void UUVToolAssetAndChannelAPI::NotifyOfAssetChannelCountChange(int32 AssetID)
```

AST · строки 301–307

```
303 Если (NotifyOfAssetChannelCountChangeFunc)
305   Вызывает NotifyOfAssetChannelCountChangeFunc(AssetID)
```

<a id="sym-183761"></a>

## UUVToolAABBTreeStorage::Set

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 330 · prototype

```
UE_API void UUVToolAABBTreeStorage::Set(FDynamicMesh3 * MeshKey,TSharedPtr<FDynamicMeshAABBTree3> Tree,UUVEditorToolMeshInput * InputObject)
```

[Разбор связанной реализации](symbols-0184.md#sym-183081)

<a id="sym-183762"></a>

## UUVToolAABBTreeStorage::Get

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 333 · prototype

```
UE_API TSharedPtr<FDynamicMeshAABBTree3> UUVToolAABBTreeStorage::Get(FDynamicMesh3 * MeshKey)
```

[Разбор связанной реализации](symbols-0184.md#sym-183083)

<a id="sym-183763"></a>

## UUVToolAABBTreeStorage::Remove

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 335 · prototype

```
UE_API void UUVToolAABBTreeStorage::Remove(FDynamicMesh3 * MeshKey)
```

[Разбор связанной реализации](symbols-0184.md#sym-183084)

<a id="sym-183764"></a>

## UUVToolAABBTreeStorage::RemoveByPredicate

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 337 · prototype

```
UE_API void UUVToolAABBTreeStorage::RemoveByPredicate(TUniqueFunction<bool (const FDynamicMesh3 * Mesh,TWeakObjectPtr<UUVEditorToolMeshInput> InputObject,TSharedPtr<FDynamicMeshAABBTree3> Tree)> Predicate)
```

[Разбор связанной реализации](symbols-0184.md#sym-183085)

<a id="sym-183765"></a>

## UUVToolAABBTreeStorage::Empty

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 341 · prototype

```
UE_API void UUVToolAABBTreeStorage::Empty()
```

[Разбор связанной реализации](symbols-0184.md#sym-183086)

<a id="sym-183766"></a>

## UUVToolAABBTreeStorage::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 343 · prototype

```
UE_API void UUVToolAABBTreeStorage::Shutdown()
```

[Разбор связанной реализации](symbols-0184.md#sym-183087)

<a id="sym-183767"></a>

## UUVEditorToolPropertiesAPI::SetToolDisplayProperties

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 365 · function

```
void UUVEditorToolPropertiesAPI::SetToolDisplayProperties(UObject * ToolDisplayPropertesIn)
```

Выполняет присваивание ToolDisplayProperties из ToolDisplayPropertesIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 365–368

```
367 Записывает в ToolDisplayProperties значение ToolDisplayPropertesIn
```

<a id="sym-183768"></a>

## UUVEditorToolPropertiesAPI::GetToolDisplayProperties

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 370 · function

```
UObject * UUVEditorToolPropertiesAPI::GetToolDisplayProperties()
```

AST · строки 370–376

```
371 Если (ToolDisplayProperties)
373   Возвращает ToolDisplayProperties
375 Возвращает nullptr
```

<a id="sym-183769"></a>

## UUVEditorToolPropertiesAPI::OnToolEnded

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolContextObjects.h, строка 378 · function

```
void UUVEditorToolPropertiesAPI::OnToolEnded(UInteractiveTool * DeadTool)
```

Выполняет присваивание ToolDisplayProperties из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 378–380

```
379 Записывает в ToolDisplayProperties значение nullptr
```

<a id="sym-183770"></a>

## UUVToolViewportButtonsAPI::SetGizmoButtonsEnabled

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 36 · function

```
void UUVToolViewportButtonsAPI::SetGizmoButtonsEnabled(bool bOn)
```

Выполняет присваивание bGizmoButtonsEnabled из bOn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в bGizmoButtonsEnabled значение bOn
```

<a id="sym-183771"></a>

## UUVToolViewportButtonsAPI::AreGizmoButtonsEnabled

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 41 · function

```
bool UUVToolViewportButtonsAPI::AreGizmoButtonsEnabled() const
```

AST · строки 41–44

```
43 Возвращает bGizmoButtonsEnabled
```

<a id="sym-183772"></a>

## UUVToolViewportButtonsAPI::SetGizmoMode

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 46 · function

```
void UUVToolViewportButtonsAPI::SetGizmoMode(EGizmoMode ModeIn,bool bBroadcast=true)
```

AST · строки 46–53

```
48 Записывает в GizmoMode значение ModeIn
49 Если (bBroadcast)
51   Вызывает OnGizmoModeChange.Broadcast(GizmoMode)
```

<a id="sym-183773"></a>

## UUVToolViewportButtonsAPI::GetGizmoMode

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 55 · function

```
EGizmoMode UUVToolViewportButtonsAPI::GetGizmoMode() const
```

AST · строки 55–58

```
57 Возвращает GizmoMode
```

<a id="sym-183774"></a>

## UUVToolViewportButtonsAPI::SetSelectionButtonsEnabled

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 61 · function

```
void UUVToolViewportButtonsAPI::SetSelectionButtonsEnabled(bool bOn)
```

Выполняет присваивание bSelectionButtonsEnabled из bOn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в bSelectionButtonsEnabled значение bOn
```

<a id="sym-183775"></a>

## UUVToolViewportButtonsAPI::AreSelectionButtonsEnabled

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 66 · function

```
bool UUVToolViewportButtonsAPI::AreSelectionButtonsEnabled() const
```

AST · строки 66–69

```
68 Возвращает bSelectionButtonsEnabled
```

<a id="sym-183776"></a>

## UUVToolViewportButtonsAPI::SetSelectionMode

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 71 · function

```
void UUVToolViewportButtonsAPI::SetSelectionMode(ESelectionMode ModeIn,bool bBroadcast=true)
```

AST · строки 71–78

```
73 Записывает в SelectionMode значение ModeIn
74 Если (bBroadcast)
76   Вызывает OnSelectionModeChange.Broadcast(SelectionMode)
```

<a id="sym-183777"></a>

## UUVToolViewportButtonsAPI::GetSelectionMode

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 80 · function

```
ESelectionMode UUVToolViewportButtonsAPI::GetSelectionMode() const
```

AST · строки 80–83

```
82 Возвращает SelectionMode
```

<a id="sym-183778"></a>

## UUVToolViewportButtonsAPI::InitiateFocusCameraOnSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 85 · function

```
void UUVToolViewportButtonsAPI::InitiateFocusCameraOnSelection() const
```

Передаёт управление OnInitiateFocusCameraOnSelection.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает OnInitiateFocusCameraOnSelection.Broadcast()
```

<a id="sym-183779"></a>

## UUVToolViewportButtonsAPI::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 90 · prototype

```
UUVToolViewportButtonsAPI::DECLARE_MULTICAST_DELEGATE_OneParam(FOnGizmoModeChange,EGizmoMode NewGizmoMode)
```

Явное объявление · строки 90–90

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGizmoModeChange,EGizmoMode NewGizmoMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-183780"></a>

## UUVToolViewportButtonsAPI::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 93 · prototype

```
UUVToolViewportButtonsAPI::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSelectionModeChange,ESelectionMode NewSelectionMode)
```

Явное объявление · строки 93–93

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionModeChange,ESelectionMode NewSelectionMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-183781"></a>

## UUVToolViewportButtonsAPI::DECLARE_MULTICAST_DELEGATE

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 96 · prototype

```
UUVToolViewportButtonsAPI::DECLARE_MULTICAST_DELEGATE(FOnInitiateFocusCameraOnSelection)
```

Явное объявление · строки 96–96

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInitiateFocusCameraOnSelection). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-183782"></a>

## UUVToolViewportButtonsAPI::OnToolEnded

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 99 · function

```
void UUVToolViewportButtonsAPI::OnToolEnded(UInteractiveTool * DeadTool)
```

AST · строки 99–103

```
101 Вызывает OnGizmoModeChange.RemoveAll(DeadTool)
102 Вызывает OnSelectionModeChange.RemoveAll(DeadTool)
```

<a id="sym-183783"></a>

## UUVToolViewportButtonsAPI::SetSnappingActive

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 106 · function

```
void UUVToolViewportButtonsAPI::SetSnappingActive(bool bInEnabled)
```

Выполняет присваивание bSnappingActive из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–109

```
108 Записывает в bSnappingActive значение bInEnabled
```

<a id="sym-183784"></a>

## UUVToolViewportButtonsAPI::IsSnappingActive

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 111 · function

```
bool UUVToolViewportButtonsAPI::IsSnappingActive() const
```

AST · строки 111–114

```
113 Возвращает bSnappingActive
```

<a id="sym-183785"></a>

## UUVToolViewportButtonsAPI::ToggleSnapEnabled

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 116 · function

```
void UUVToolViewportButtonsAPI::ToggleSnapEnabled(ESnapTypeFlag SnapMode)
```

AST · строки 116–119

```
118 Обновляет SnapEnabled операцией ^= с (uint8)SnapMode
```

<a id="sym-183786"></a>

## UUVToolViewportButtonsAPI::GetSnapEnabled

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 121 · function

```
bool UUVToolViewportButtonsAPI::GetSnapEnabled(ESnapTypeFlag SnapMode) const
```

AST · строки 121–124

```
123 Возвращает SnapEnabled & (uint8)SnapMode
```

<a id="sym-183787"></a>

## UUVToolViewportButtonsAPI::IsSnapActive

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 127 · function

```
bool UUVToolViewportButtonsAPI::IsSnapActive(ESnapTypeFlag SnapMode) const
```

AST · строки 127–130

```
129 Возвращает bSnappingActive && GetSnapEnabled(SnapMode)
```

<a id="sym-183788"></a>

## UUVToolViewportButtonsAPI::SetSnapValue

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 132 · function

```
void UUVToolViewportButtonsAPI::SetSnapValue(ESnapTypeFlag SnapMode,float SnapValue)
```

AST · строки 132–148

```
134 Выбор ветви — switch (SnapMode)
136   Ветка ESnapTypeFlag::Location
137     Записывает в LocationSnap значение SnapValue
138     Выходит из ближайшего цикла или switch — break;
139   Ветка ESnapTypeFlag::Rotation
140     Записывает в RotationSnap значение SnapValue
141     Выходит из ближайшего цикла или switch — break;
142   Ветка ESnapTypeFlag::Scale
143     Записывает в ScaleSnap значение SnapValue
144     Выходит из ближайшего цикла или switch — break;
145   Ветка default
146     Вызывает ensure(false)
```

<a id="sym-183789"></a>

## UUVToolViewportButtonsAPI::GetSnapValue

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ContextObjects/UVToolViewportButtonsAPI.h, строка 150 · function

```
float UUVToolViewportButtonsAPI::GetSnapValue(ESnapTypeFlag SnapMode) const
```

AST · строки 150–164

```
152 Выбор ветви — switch (SnapMode)
154   Ветка ESnapTypeFlag::Location
155     Возвращает LocationSnap
156   Ветка ESnapTypeFlag::Rotation
157     Возвращает RotationSnap
158   Ветка ESnapTypeFlag::Scale
159     Возвращает ScaleSnap
160   Ветка default
161     Вызывает ensure(false)
162     Возвращает 0.0
```

<a id="sym-183790"></a>

## TBasicElementSet::operator []

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicElementSet.h, строка 31 · function

```
VectorType & TBasicElementSet::operator [](int32 Index)
```

Возвращает результат индексирования Elements значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Elements.

Границы Ctags · строки 31–34

```
33 Возвращает Elements[Index]
```

<a id="sym-183791"></a>

## TBasicElementSet::operator []

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicElementSet.h, строка 36 · function

```
const VectorType & TBasicElementSet::operator [](int32 Index) const
```

Возвращает результат индексирования Elements значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Elements.

Границы Ctags · строки 36–39

```
38 Возвращает Elements[Index]
```

<a id="sym-183792"></a>

## TBasicElementSet::NumElements

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicElementSet.h, строка 42 · function

```
int32 TBasicElementSet::NumElements() const
```

AST · строки 42–45

```
44 Возвращает Num
```

<a id="sym-183793"></a>

## TBasicElementSet::ReserveElements

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicElementSet.h, строка 48 · function

```
void TBasicElementSet::ReserveElements(const int32 MaxNum)
```

Передаёт управление Elements.SetNumUninitialized с аргументами MaxNum * ElementDataSize. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает Elements.SetNumUninitialized(MaxNum * ElementDataSize)
```

<a id="sym-183794"></a>

## TBasicElementSet::ReserveAdditionalElements

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicElementSet.h, строка 54 · function

```
void TBasicElementSet::ReserveAdditionalElements(const int32 AdditionalNum)
```

AST · строки 54–57

```
56 Вызывает Elements.SetNumUninitialized(Elements.Num() + AdditionalNum * ElementDataSize)
```

<a id="sym-183795"></a>

## TBasicElementSet::AddElement

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicElementSet.h, строка 61 · function

```
void TBasicElementSet::AddElement(Targs...ElementPoints)
```

AST · строки 61–68

```
63 Операция — static_assert(sizeof...(Targs) == ElementDataSize);
64 Вызывает checkSlow(Num < Elements.Num())
65 Вызывает AddElementInternal(ElementPoints...)
66 Операция — Num++
67 Записывает в bElementsDirty значение true
```

<a id="sym-183796"></a>

## TBasicElementSet::ClearElements

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicElementSet.h, строка 70 · function

```
void TBasicElementSet::ClearElements()
```

AST · строки 70–75

```
72 Вызывает Elements.Reset()
73 Записывает в Num значение 0
74 Записывает в bElementsDirty значение true
```

<a id="sym-183797"></a>

## TBasicElementSet::AddElementInternal

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicElementSet.h, строка 80 · function

```
void TBasicElementSet::AddElementInternal(const T & ElementPoint,Targs...ElementPoints)
```

AST · строки 80–85

```
82 Объявляет — int32 Offset = (ElementDataSize - sizeof...(Targs));
83 Записывает в Elements[Num * ElementDataSize + Offset - 1] значение ElementPoint
84 Вызывает AddElementInternal(ElementPoints...)
```

<a id="sym-183798"></a>

## TBasicElementSet::AddElementInternal

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicElementSet.h, строка 88 · function

```
void TBasicElementSet::AddElementInternal(const T & ElementPoint)
```

AST · строки 88–91

```
90 Записывает в Elements[Num* ElementDataSize + ElementDataSize-1] значение ElementPoint
```

<a id="sym-183799"></a>

## TBasicElementSet::CalcElementsBox

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicElementSet.h, строка 93 · function

```
FBox TBasicElementSet::CalcElementsBox() const
```

AST · строки 93–105

```
95 Объявляет — FBox Box(ForceInit);
96 Цикл — for (int32 i = 0; i < Num; ++i)
98   Цикл — for (int32 j = 0; j < ElementDataSize; ++j)
101     Вызывает AddPointToBox(Elements[i*ElementDataSize + j], Box)
104 Возвращает Box
```

<a id="sym-183800"></a>

## TBasicElementSet::AddPointToBox

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicElementSet.h, строка 115 · prototype

```
void TBasicElementSet::AddPointToBox(const VectorType & Point,FBox & Box)
```

Комментарий исходника

```
Helper function to generically add a point to an FBox.
```

<a id="sym-183801"></a>

## TBasicElementSet::AddPointToBox

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicElementSet.h, строка 119 · function

```
void TBasicElementSet::AddPointToBox(const FVector2f & Point,FBox & Box)
```

AST · строки 119–119

```
119 Обновляет Box операцией += с FVector3d(Point.X, Point.Y, 0.0)
```

<a id="sym-183802"></a>

## TBasicElementSet::AddPointToBox

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicElementSet.h, строка 120 · function

```
void TBasicElementSet::AddPointToBox(const FVector3f & Point,FBox & Box)
```

AST · строки 120–120

```
120 Обновляет Box операцией += с static_cast<FVector3d>(Point)
```

<a id="sym-183803"></a>

## TBasicElementSet::AddPointToBox

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicElementSet.h, строка 121 · function

```
void TBasicElementSet::AddPointToBox(const FVector2f & Point,FBox & Box)
```

AST · строки 121–121

```
121 Обновляет Box операцией += с FVector3d(Point.X, Point.Y, 0.0)
```

<a id="sym-183804"></a>

## TBasicElementSet::AddPointToBox

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicElementSet.h, строка 122 · function

```
void TBasicElementSet::AddPointToBox(const FVector3f & Point,FBox & Box)
```

AST · строки 122–122

```
122 Обновляет Box операцией += с static_cast<FVector3d>(Point)
```

<a id="sym-183805"></a>

## TBasicElementSet::AddPointToBox

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicElementSet.h, строка 123 · function

```
void TBasicElementSet::AddPointToBox(const FVector2f & Point,FBox & Box)
```

AST · строки 123–123

```
123 Обновляет Box операцией += с FVector3d(Point.X, Point.Y, 0.0)
```

<a id="sym-183806"></a>

## TBasicElementSet::AddPointToBox

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicElementSet.h, строка 124 · function

```
void TBasicElementSet::AddPointToBox(const FVector3f & Point,FBox & Box)
```

AST · строки 124–124

```
124 Обновляет Box операцией += с static_cast<FVector3d>(Point)
```

<a id="sym-183807"></a>

## UBasicLineSetComponentBase::UBasicLineSetComponentBase

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicLineSetComponent.h, строка 38 · prototype

```
UE_API UBasicLineSetComponentBase::UBasicLineSetComponentBase()
```

[Разбор связанной реализации](symbols-0184.md#sym-183099)

<a id="sym-183808"></a>

## UBasicLineSetComponentBase::ClearComponent

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicLineSetComponent.h, строка 41 · prototype

```
UE_API void UBasicLineSetComponentBase::ClearComponent()
```

[Разбор связанной реализации](symbols-0184.md#sym-183100)

Комментарий исходника

```
Clears the component state and marks component as dirty.
```

<a id="sym-183809"></a>

## UBasicLineSetComponentBase::SetLineMaterial

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicLineSetComponent.h, строка 44 · prototype

```
UE_API void UBasicLineSetComponentBase::SetLineMaterial(UMaterialInterface * InLineMaterial)
```

[Разбор связанной реализации](symbols-0184.md#sym-183101)

Комментарий исходника

```
Specify material that handles lines.
```

<a id="sym-183810"></a>

## UBasicLineSetComponentBase::SetLineSetParameters

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicLineSetComponent.h, строка 47 · prototype

```
UE_API void UBasicLineSetComponentBase::SetLineSetParameters(FColor InColor,float InSize,float InDepthBias)
```

[Разбор связанной реализации](symbols-0184.md#sym-183102)

Комментарий исходника

```
Set per line material parameters that are uniform for all lines.
```

<a id="sym-183811"></a>

## UBasicLineSetComponentBase::SetColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicLineSetComponent.h, строка 50 · prototype

```
UE_API void UBasicLineSetComponentBase::SetColor(FColor InColor)
```

[Разбор связанной реализации](symbols-0184.md#sym-183103)

Комментарий исходника

```
Set per line material Line Color parameter that is uniform for all lines
```

<a id="sym-183812"></a>

## UBasicLineSetComponentBase::SetLineThickness

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicLineSetComponent.h, строка 53 · prototype

```
UE_API void UBasicLineSetComponentBase::SetLineThickness(float InSize)
```

[Разбор связанной реализации](symbols-0184.md#sym-183104)

Комментарий исходника

```
Set per line material Line Size/Thickness parameter that is uniform for all lines
```

<a id="sym-183813"></a>

## UBasicLineSetComponentBase::GetNumMaterials

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicLineSetComponent.h, строка 58 · function

```
int32 UBasicLineSetComponentBase::GetNumMaterials() const
```

AST · строки 58–58

```
58 Возвращает 1
```

<a id="sym-183814"></a>

## UBasicLineSetComponentBase::UpdateComponentBounds

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicLineSetComponent.h, строка 63 · function

```
FBoxSphereBounds UBasicLineSetComponentBase::UpdateComponentBounds(const FTransform & LocalToWorld,bool bLinesDirty,CalcLineBoxFn && CalcLineBox) const
```

AST · строки 63–88

```
65 Обновляет bBoundsDirty операцией |= с bLinesDirty
66 Если (bBoundsDirty)
69   Объявляет — const FBox Box = CalcLineBox();
71   Записывает в Bounds значение FBoxSphereBounds(Box)
72   Записывает в bBoundsDirty значение false
82   Если (Box.IsValid)
84     Записывает в Bounds значение Bounds.ExpandBy(Size)
87 Возвращает Bounds.TransformBy(LocalToWorld)
```

<a id="sym-183815"></a>

## UBasic2DLineSetComponent::Clear

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicLineSetComponent.h, строка 117 · function

```
void UBasic2DLineSetComponent::Clear()
```

AST · строки 117–121

```
119 Вызывает ClearElements()
120 Вызывает ClearComponent()
```

<a id="sym-183816"></a>

## UBasic2DLineSetComponent::CreateSceneProxy

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicLineSetComponent.h, строка 126 · prototype

```
UE_API FPrimitiveSceneProxy * UBasic2DLineSetComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0184.md#sym-183105)

Комментарий исходника

```
~ UPrimitiveComponent Interface.
```

<a id="sym-183817"></a>

## UBasic2DLineSetComponent::CalcBounds

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicLineSetComponent.h, строка 129 · function

```
FBoxSphereBounds UBasic2DLineSetComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 129–133

```
132 Возвращает UpdateComponentBounds(LocalToWorld, bElementsDirty, [this]() { return CalcElementsBox(); })
```

<a id="sym-183818"></a>

## UBasic2DLineSetComponent::CalcBounds::__anonbe7e46470102

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicLineSetComponent.h, строка 132 · function

```
UBasic2DLineSetComponent::CalcBounds::__anonbe7e46470102()
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — [this]
132 Возвращает CalcElementsBox()
```

<a id="sym-183819"></a>

## UBasic3DLineSetComponent::Clear

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicLineSetComponent.h, строка 146 · function

```
void UBasic3DLineSetComponent::Clear()
```

AST · строки 146–150

```
148 Вызывает ClearElements()
149 Вызывает ClearComponent()
```

<a id="sym-183820"></a>

## UBasic3DLineSetComponent::CreateSceneProxy

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicLineSetComponent.h, строка 155 · prototype

```
UE_API FPrimitiveSceneProxy * UBasic3DLineSetComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0184.md#sym-183106)

Комментарий исходника

```
~ UPrimitiveComponent Interface.
```

<a id="sym-183821"></a>

## UBasic3DLineSetComponent::CalcBounds

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicLineSetComponent.h, строка 158 · function

```
FBoxSphereBounds UBasic3DLineSetComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 158–162

```
161 Возвращает UpdateComponentBounds(LocalToWorld, bElementsDirty, [this]() { return CalcElementsBox(); })
```

<a id="sym-183822"></a>

## UBasic3DLineSetComponent::CalcBounds::__anonbe7e46470202

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicLineSetComponent.h, строка 161 · function

```
UBasic3DLineSetComponent::CalcBounds::__anonbe7e46470202()
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — [this]
161 Возвращает CalcElementsBox()
```

<a id="sym-183823"></a>

## UBasicPointSetComponentBase::UBasicPointSetComponentBase

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicPointSetComponent.h, строка 38 · prototype

```
UE_API UBasicPointSetComponentBase::UBasicPointSetComponentBase()
```

[Разбор связанной реализации](symbols-0184.md#sym-183118)

<a id="sym-183824"></a>

## UBasicPointSetComponentBase::ClearComponent

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicPointSetComponent.h, строка 41 · prototype

```
UE_API void UBasicPointSetComponentBase::ClearComponent()
```

[Разбор связанной реализации](symbols-0184.md#sym-183119)

Комментарий исходника

```
Clears the component state and marks component as dirty.
```

<a id="sym-183825"></a>

## UBasicPointSetComponentBase::SetPointMaterial

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicPointSetComponent.h, строка 44 · prototype

```
UE_API void UBasicPointSetComponentBase::SetPointMaterial(UMaterialInterface * InPointMaterial)
```

[Разбор связанной реализации](symbols-0184.md#sym-183120)

Комментарий исходника

```
Specify material that handles points.
```

<a id="sym-183826"></a>

## UBasicPointSetComponentBase::SetPointSetParameters

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicPointSetComponent.h, строка 47 · prototype

```
UE_API void UBasicPointSetComponentBase::SetPointSetParameters(FColor InColor,float InSize,float InDepthBias)
```

[Разбор связанной реализации](symbols-0184.md#sym-183121)

Комментарий исходника

```
Set per point material parameters that are uniform for all points.
```

<a id="sym-183827"></a>

## UBasicPointSetComponentBase::SetColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicPointSetComponent.h, строка 50 · prototype

```
UE_API void UBasicPointSetComponentBase::SetColor(const FColor InColor)
```

[Разбор связанной реализации](symbols-0184.md#sym-183122)

Комментарий исходника

```
Set per point material Color parameter that is uniform for all points.
```

<a id="sym-183828"></a>

## UBasicPointSetComponentBase::SetPointSize

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicPointSetComponent.h, строка 53 · prototype

```
UE_API void UBasicPointSetComponentBase::SetPointSize(const float InSize)
```

[Разбор связанной реализации](symbols-0184.md#sym-183123)

Комментарий исходника

```
Set per point material Size parameter tat is uniform for all points.
```

<a id="sym-183829"></a>

## UBasicPointSetComponentBase::GetNumMaterials

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicPointSetComponent.h, строка 58 · function

```
int32 UBasicPointSetComponentBase::GetNumMaterials() const
```

AST · строки 58–58

```
58 Возвращает 1
```

<a id="sym-183830"></a>

## UBasicPointSetComponentBase::UpdateComponentBounds

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicPointSetComponent.h, строка 63 · function

```
FBoxSphereBounds UBasicPointSetComponentBase::UpdateComponentBounds(const FTransform & LocalToWorld,bool bPointsDirty,CalcPointBoxFn && CalcPointBox) const
```

AST · строки 63–88

```
65 Обновляет bBoundsDirty операцией |= с bPointsDirty
66 Если (bBoundsDirty)
69   Объявляет — const FBox Box = CalcPointBox();
71   Записывает в Bounds значение FBoxSphereBounds(Box)
72   Записывает в bBoundsDirty значение false
82   Если (Box.IsValid)
84     Записывает в Bounds значение Bounds.ExpandBy(Size)
87 Возвращает Bounds.TransformBy(LocalToWorld)
```

<a id="sym-183831"></a>

## UBasic2DPointSetComponent::Clear

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicPointSetComponent.h, строка 117 · function

```
void UBasic2DPointSetComponent::Clear()
```

AST · строки 117–121

```
119 Вызывает ClearElements()
120 Вызывает ClearComponent()
```

<a id="sym-183832"></a>

## UBasic2DPointSetComponent::CreateSceneProxy

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicPointSetComponent.h, строка 126 · prototype

```
UE_API FPrimitiveSceneProxy * UBasic2DPointSetComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0184.md#sym-183124)

Комментарий исходника

```
~ UPrimitiveComponent Interface.
```

<a id="sym-183833"></a>

## UBasic2DPointSetComponent::CalcBounds

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicPointSetComponent.h, строка 129 · function

```
FBoxSphereBounds UBasic2DPointSetComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 129–133

```
132 Возвращает UpdateComponentBounds(LocalToWorld, bElementsDirty, [this]() { return CalcElementsBox(); })
```

<a id="sym-183834"></a>

## UBasic2DPointSetComponent::CalcBounds::__anon1bcceca90102

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicPointSetComponent.h, строка 132 · function

```
UBasic2DPointSetComponent::CalcBounds::__anon1bcceca90102()
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — [this]
132 Возвращает CalcElementsBox()
```

<a id="sym-183835"></a>

## UBasic3DPointSetComponent::Clear

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicPointSetComponent.h, строка 146 · function

```
void UBasic3DPointSetComponent::Clear()
```

AST · строки 146–150

```
148 Вызывает ClearElements()
149 Вызывает ClearComponent()
```

<a id="sym-183836"></a>

## UBasic3DPointSetComponent::CreateSceneProxy

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicPointSetComponent.h, строка 155 · prototype

```
UE_API FPrimitiveSceneProxy * UBasic3DPointSetComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0184.md#sym-183125)

Комментарий исходника

```
~ UPrimitiveComponent Interface.
```

<a id="sym-183837"></a>

## UBasic3DPointSetComponent::CalcBounds

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicPointSetComponent.h, строка 158 · function

```
FBoxSphereBounds UBasic3DPointSetComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 158–162

```
161 Возвращает UpdateComponentBounds(LocalToWorld, bElementsDirty, [this]() { return CalcElementsBox(); })
```

<a id="sym-183838"></a>

## UBasic3DPointSetComponent::CalcBounds::__anon1bcceca90202

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicPointSetComponent.h, строка 161 · function

```
UBasic3DPointSetComponent::CalcBounds::__anon1bcceca90202()
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — [this]
161 Возвращает CalcElementsBox()
```

<a id="sym-183839"></a>

## UBasicTriangleSetComponentBase::UBasicTriangleSetComponentBase

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicTriangleSetComponent.h, строка 38 · prototype

```
UE_API UBasicTriangleSetComponentBase::UBasicTriangleSetComponentBase()
```

[Разбор связанной реализации](symbols-0184.md#sym-183137)

<a id="sym-183840"></a>

## UBasicTriangleSetComponentBase::ClearComponent

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicTriangleSetComponent.h, строка 41 · prototype

```
UE_API void UBasicTriangleSetComponentBase::ClearComponent()
```

[Разбор связанной реализации](symbols-0184.md#sym-183138)

Комментарий исходника

```
Clears the component state and marks component as dirty.
```

<a id="sym-183841"></a>

## UBasicTriangleSetComponentBase::SetTriangleMaterial

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicTriangleSetComponent.h, строка 44 · prototype

```
UE_API void UBasicTriangleSetComponentBase::SetTriangleMaterial(UMaterialInterface * InTriangleMaterial)
```

[Разбор связанной реализации](symbols-0184.md#sym-183139)

Комментарий исходника

```
Specify material that handles lines.
```

<a id="sym-183842"></a>

## UBasicTriangleSetComponentBase::SetTriangleSetParameters

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicTriangleSetComponent.h, строка 47 · prototype

```
UE_API void UBasicTriangleSetComponentBase::SetTriangleSetParameters(FColor InColor,const FVector3f & NormalIn)
```

[Разбор связанной реализации](symbols-0184.md#sym-183140)

Комментарий исходника

```
Set per line material parameters that are uniform for all lines.
```

<a id="sym-183843"></a>

## UBasicTriangleSetComponentBase::GetNumMaterials

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicTriangleSetComponent.h, строка 52 · function

```
int32 UBasicTriangleSetComponentBase::GetNumMaterials() const
```

AST · строки 52–52

```
52 Возвращает 1
```

<a id="sym-183844"></a>

## UBasicTriangleSetComponentBase::UpdateComponentBounds

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicTriangleSetComponent.h, строка 57 · function

```
FBoxSphereBounds UBasicTriangleSetComponentBase::UpdateComponentBounds(const FTransform & LocalToWorld,bool bTrianglesDirty,CalcTriangleBoxFn && CalcTriangleBox) const
```

AST · строки 57–69

```
59 Обновляет bBoundsDirty операцией |= с bTrianglesDirty
60 Если (bBoundsDirty)
63   Объявляет — const FBox Box = CalcTriangleBox();
65   Записывает в Bounds значение FBoxSphereBounds(Box)
66   Записывает в bBoundsDirty значение false
68 Возвращает Bounds.TransformBy(LocalToWorld)
```

<a id="sym-183845"></a>

## UBasic2DTriangleSetComponent::Clear

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicTriangleSetComponent.h, строка 95 · function

```
void UBasic2DTriangleSetComponent::Clear()
```

AST · строки 95–99

```
97 Вызывает ClearElements()
98 Вызывает ClearComponent()
```

<a id="sym-183846"></a>

## UBasic2DTriangleSetComponent::CreateSceneProxy

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicTriangleSetComponent.h, строка 104 · prototype

```
UE_API FPrimitiveSceneProxy * UBasic2DTriangleSetComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0184.md#sym-183141)

Комментарий исходника

```
~ UPrimitiveComponent Interface.
```

<a id="sym-183847"></a>

## UBasic2DTriangleSetComponent::CalcBounds

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicTriangleSetComponent.h, строка 107 · function

```
FBoxSphereBounds UBasic2DTriangleSetComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 107–111

```
110 Возвращает UpdateComponentBounds(LocalToWorld, bElementsDirty, [this]() { return CalcElementsBox(); })
```

<a id="sym-183848"></a>

## UBasic2DTriangleSetComponent::CalcBounds::__anon7a7ce2950102

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicTriangleSetComponent.h, строка 110 · function

```
UBasic2DTriangleSetComponent::CalcBounds::__anon7a7ce2950102()
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — [this]
110 Возвращает CalcElementsBox()
```

<a id="sym-183849"></a>

## UBasic3DTriangleSetComponent::Clear

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicTriangleSetComponent.h, строка 124 · function

```
void UBasic3DTriangleSetComponent::Clear()
```

AST · строки 124–128

```
126 Вызывает ClearElements()
127 Вызывает ClearComponent()
```

<a id="sym-183850"></a>

## UBasic3DTriangleSetComponent::CreateSceneProxy

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicTriangleSetComponent.h, строка 133 · prototype

```
UE_API FPrimitiveSceneProxy * UBasic3DTriangleSetComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0184.md#sym-183142)

Комментарий исходника

```
~ UPrimitiveComponent Interface.
```

<a id="sym-183851"></a>

## UBasic3DTriangleSetComponent::CalcBounds

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicTriangleSetComponent.h, строка 136 · function

```
FBoxSphereBounds UBasic3DTriangleSetComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 136–140

```
139 Возвращает UpdateComponentBounds(LocalToWorld, bElementsDirty, [this]() { return CalcElementsBox(); })
```

<a id="sym-183852"></a>

## UBasic3DTriangleSetComponent::CalcBounds::__anon7a7ce2950202

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Drawing/BasicTriangleSetComponent.h, строка 139 · function

```
UBasic3DTriangleSetComponent::CalcBounds::__anon7a7ce2950202()
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [this]
139 Возвращает CalcElementsBox()
```

<a id="sym-183853"></a>

## UUVEditorUVTransformPropertiesBase::UUVEditorUVTransformPropertiesBase

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 121 · function

```
UUVEditorUVTransformPropertiesBase::UUVEditorUVTransformPropertiesBase()
```

Передаёт управление SetFlags с аргументами RF_Transactional. Сам вызов записан как отдельная инструкция.

AST · строки 121–129

```
128 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-183854"></a>

## UE::Geometry::FUVEditorUVTransformBaseOp::~FUVEditorUVTransformBaseOp

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 334 · prototype

```
UE::Geometry::FUVEditorUVTransformBaseOp::~FUVEditorUVTransformBaseOp()
```

Явное объявление · строки 334–334

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-183855"></a>

## UE::Geometry::FUVEditorUVTransformBaseOp::SetTransform

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 341 · prototype

```
UE_API void UE::Geometry::FUVEditorUVTransformBaseOp::SetTransform(const FTransformSRT3d & Transform)
```

[Разбор связанной реализации](symbols-0184.md#sym-183143)

<a id="sym-183856"></a>

## UE::Geometry::FUVEditorUVTransformBaseOp::SetSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 342 · prototype

```
UE_API void UE::Geometry::FUVEditorUVTransformBaseOp::SetSelection(const TSet<int32> & EdgeSelection,const TSet<int32> & VertexSelection)
```

[Разбор связанной реализации](symbols-0184.md#sym-183144)

<a id="sym-183857"></a>

## UE::Geometry::FUVEditorUVTransformBaseOp::CalculateResult

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 344 · prototype

```
UE_API void UE::Geometry::FUVEditorUVTransformBaseOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0184.md#sym-183152)

<a id="sym-183858"></a>

## UE::Geometry::FUVEditorUVTransformBaseOp::GetPivotLocations

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 345 · function

```
const TArray<FVector2D> & UE::Geometry::FUVEditorUVTransformBaseOp::GetPivotLocations() const
```

Границы Ctags · строки 345–345

```
345 Возвращает VisualizationPivots
```

<a id="sym-183859"></a>

## UE::Geometry::FUVEditorUVTransformBaseOp::HandleTransformationOp

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 348 · prototype

```
void UE::Geometry::FUVEditorUVTransformBaseOp::HandleTransformationOp(FProgressCancel * Progress)
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-183860"></a>

## UE::Geometry::FUVEditorUVTransformBaseOp::GetAlignmentPointFromBoundingBoxAndDirection

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 350 · prototype

```
UE_API FVector2f UE::Geometry::FUVEditorUVTransformBaseOp::GetAlignmentPointFromBoundingBoxAndDirection(EUVEditorAlignDirectionBackend Direction,const FAxisAlignedBox2d & BoundingBox)
```

[Разбор связанной реализации](symbols-0184.md#sym-183150)

<a id="sym-183861"></a>

## UE::Geometry::FUVEditorUVTransformBaseOp::GetAlignmentPointFromUDIMAndDirection

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 351 · prototype

```
UE_API FVector2f UE::Geometry::FUVEditorUVTransformBaseOp::GetAlignmentPointFromUDIMAndDirection(EUVEditorAlignDirectionBackend Direction,FVector2i UDIMTile)
```

[Разбор связанной реализации](symbols-0184.md#sym-183151)

<a id="sym-183862"></a>

## UE::Geometry::FUVEditorUVTransformBaseOp::RebuildBoundingBoxes

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 352 · prototype

```
UE_API void UE::Geometry::FUVEditorUVTransformBaseOp::RebuildBoundingBoxes()
```

[Разбор связанной реализации](symbols-0184.md#sym-183147)

<a id="sym-183863"></a>

## UE::Geometry::FUVEditorUVTransformBaseOp::CollectTransformElements

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 353 · prototype

```
UE_API void UE::Geometry::FUVEditorUVTransformBaseOp::CollectTransformElements()
```

[Разбор связанной реализации](symbols-0184.md#sym-183149)

<a id="sym-183864"></a>

## UE::Geometry::FUVEditorUVTransformBaseOp::SortComponentsByBoundingBox

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 354 · prototype

```
UE_API void UE::Geometry::FUVEditorUVTransformBaseOp::SortComponentsByBoundingBox(bool bSortXThenY=true)
```

[Разбор связанной реализации](symbols-0184.md#sym-183145)

<a id="sym-183865"></a>

## UE::Geometry::FUVEditorUVTransformOp::~FUVEditorUVTransformOp

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 375 · prototype

```
UE::Geometry::FUVEditorUVTransformOp::~FUVEditorUVTransformOp()
```

Явное объявление · строки 375–375

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-183866"></a>

## UE::Geometry::FUVEditorUVTransformOp::HandleTransformationOp

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 390 · prototype

```
UE_API void UE::Geometry::FUVEditorUVTransformOp::HandleTransformationOp(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0184.md#sym-183155)

<a id="sym-183867"></a>

## UE::Geometry::FUVEditorUVTransformOp::GetPivotFromMode

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 391 · prototype

```
UE_API FVector2f UE::Geometry::FUVEditorUVTransformOp::GetPivotFromMode(int32 ElementID,EUVEditorPivotTypeBackend Mode)
```

[Разбор связанной реализации](symbols-0184.md#sym-183154)

<a id="sym-183868"></a>

## UE::Geometry::FUVEditorUVAlignOp::~FUVEditorUVAlignOp

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 397 · prototype

```
UE::Geometry::FUVEditorUVAlignOp::~FUVEditorUVAlignOp()
```

Явное объявление · строки 397–397

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-183869"></a>

## UE::Geometry::FUVEditorUVAlignOp::HandleTransformationOp

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 404 · prototype

```
UE_API void UE::Geometry::FUVEditorUVAlignOp::HandleTransformationOp(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0184.md#sym-183163)

<a id="sym-183870"></a>

## UE::Geometry::FUVEditorUVDistributeOp::~FUVEditorUVDistributeOp

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 413 · prototype

```
UE::Geometry::FUVEditorUVDistributeOp::~FUVEditorUVDistributeOp()
```

Явное объявление · строки 413–413

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-183871"></a>

## UE::Geometry::FUVEditorUVDistributeOp::HandleTransformationOp

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 421 · prototype

```
UE_API void UE::Geometry::FUVEditorUVDistributeOp::HandleTransformationOp(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0184.md#sym-183171)

<a id="sym-183872"></a>

## UUVEditorUVTransformOperatorFactory::MakeNewOperator

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 442 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UUVEditorUVTransformOperatorFactory::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-183873"></a>

## UUVEditorUVTransformOperatorFactory::__anonaf766ca90102

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Operators/UVEditorUVTransformOp.h, строка 453 · function

```
UUVEditorUVTransformOperatorFactory::__anonaf766ca90102()
```

Лямбда AST · строки 453–453

```
453 Захват лямбды — []
453 Возвращает 0
```

<a id="sym-183874"></a>

## UUVEditorMeshSelectionMechanic::~UUVEditorMeshSelectionMechanic

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 44 · prototype

```
UUVEditorMeshSelectionMechanic::~UUVEditorMeshSelectionMechanic()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-183875"></a>

## UUVEditorMeshSelectionMechanic::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 46 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0184.md#sym-183213)

<a id="sym-183876"></a>

## UUVEditorMeshSelectionMechanic::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 47 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::Shutdown()
```

[Разбор связанной реализации](symbols-0184.md#sym-183237)

<a id="sym-183877"></a>

## UUVEditorMeshSelectionMechanic::Initialize

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 53 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::Initialize(UWorld * World,UWorld * LivePreviewWorld,UUVToolSelectionAPI * SelectionAPI)
```

[Разбор связанной реализации](symbols-0184.md#sym-183233)

Комментарий исходника

```
Initialization functions.
The selection API is provided as a parameter rather than being grabbed out of the context
store mainly because UVToolSelectionAPI itself sets up a selection mechanic, and is not
yet in the context store when it does this.
```

<a id="sym-183878"></a>

## UUVEditorMeshSelectionMechanic::SetTargets

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 54 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::SetTargets(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn)
```

[Разбор связанной реализации](symbols-0184.md#sym-183238)

<a id="sym-183879"></a>

## UUVEditorMeshSelectionMechanic::SetIsEnabled

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 56 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::SetIsEnabled(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0184.md#sym-183234)

<a id="sym-183880"></a>

## UUVEditorMeshSelectionMechanic::IsEnabled

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 57 · function

```
bool UUVEditorMeshSelectionMechanic::IsEnabled()
```

AST · строки 57–57

```
57 Возвращает bIsEnabled
```

<a id="sym-183881"></a>

## UUVEditorMeshSelectionMechanic::RaycastCanonicals

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 71 · prototype

```
UE_API bool UUVEditorMeshSelectionMechanic::RaycastCanonicals(const FRay & WorldRay,bool bRaycastIsForUnwrap,bool bPreferSelected,FRaycastResult & HitOut) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183254)

Комментарий исходника

```
This is a helper method that doesn't get used in normal selection mechanic operation, but
 can be used by clients if they need to raycast canonical meshes, since the mechanic already
 keeps aabb trees for them. The mechanic does not need to be enabled to use this (and typically
 will not be, if a tool is doing its own raycasting).
```

<a id="sym-183882"></a>

## UUVEditorMeshSelectionMechanic::GetAllCanonicalTrianglesInUnwrapRadius

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 74 · prototype

```
UE_API TArray<FUVToolSelection> UUVEditorMeshSelectionMechanic::GetAllCanonicalTrianglesInUnwrapRadius(const FVector2d & UnwrapWorldHitPoint,double Radius) const
```

Реализация для этой записи пока не установлена.

<a id="sym-183883"></a>

## UUVEditorMeshSelectionMechanic::SetShowHoveredElements

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 76 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::SetShowHoveredElements(bool bShow)
```

[Разбор связанной реализации](symbols-0184.md#sym-183236)

<a id="sym-183884"></a>

## UUVEditorMeshSelectionMechanic::SetSelectionMode

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 83 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::SetSelectionMode(ESelectionMode TargetMode,const FModeChangeOptions & Options=FModeChangeOptions ())
```

[Разбор связанной реализации](symbols-0184.md#sym-183246)

Комментарий исходника

```
Sets selection mode for the mechanic.
```

<a id="sym-183885"></a>

## UUVEditorMeshSelectionMechanic::Render

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 86 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0184.md#sym-183241)

<a id="sym-183886"></a>

## UUVEditorMeshSelectionMechanic::DrawHUD

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 87 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0184.md#sym-183242)

<a id="sym-183887"></a>

## UUVEditorMeshSelectionMechanic::LivePreviewRender

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 88 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::LivePreviewRender(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0184.md#sym-183243)

<a id="sym-183888"></a>

## UUVEditorMeshSelectionMechanic::LivePreviewDrawHUD

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 89 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::LivePreviewDrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0184.md#sym-183244)

<a id="sym-183889"></a>

## UUVEditorMeshSelectionMechanic::IsHitByClick

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 91 · prototype

```
UE_API FInputRayHit UUVEditorMeshSelectionMechanic::IsHitByClick(const FInputDeviceRay & ClickPos,bool bSourceIsLivePreview)
```

[Разбор связанной реализации](symbols-0184.md#sym-183245)

Комментарий исходника

```
IClickBehaviorTarget implementation
```

<a id="sym-183890"></a>

## UUVEditorMeshSelectionMechanic::OnClicked

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 92 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::OnClicked(const FInputDeviceRay & ClickPos,bool bSourceIsLivePreview)
```

[Разбор связанной реализации](symbols-0184.md#sym-183250)

<a id="sym-183891"></a>

## UUVEditorMeshSelectionMechanic::OnUpdateModifierState

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 95 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0184.md#sym-183261)

Комментарий исходника

```
IModifierToggleBehaviorTarget implementation
```

<a id="sym-183892"></a>

## UUVEditorMeshSelectionMechanic::BeginHoverSequenceHitTest

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 98 · prototype

```
UE_API FInputRayHit UUVEditorMeshSelectionMechanic::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos,bool bSourceIsLivePreview)
```

[Разбор связанной реализации](symbols-0184.md#sym-183262)

Комментарий исходника

```
IHoverBehaviorTarget implementation
```

<a id="sym-183893"></a>

## UUVEditorMeshSelectionMechanic::OnBeginHover

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 99 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0184.md#sym-183263)

<a id="sym-183894"></a>

## UUVEditorMeshSelectionMechanic::OnUpdateHover

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 100 · prototype

```
UE_API bool UUVEditorMeshSelectionMechanic::OnUpdateHover(const FInputDeviceRay & DevicePos,bool bSourceIsLivePreview)
```

[Разбор связанной реализации](symbols-0184.md#sym-183264)

<a id="sym-183895"></a>

## UUVEditorMeshSelectionMechanic::OnEndHover

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 101 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::OnEndHover()
```

[Разбор связанной реализации](symbols-0184.md#sym-183268)

<a id="sym-183896"></a>

## UUVEditorMeshSelectionMechanic::GetMeshSpatial

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 167 · prototype

```
UE_API TSharedPtr<FDynamicMeshAABBTree3> UUVEditorMeshSelectionMechanic::GetMeshSpatial(int32 TargetId,bool bUseUnwrap) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183240)

Комментарий исходника

```
Should be the same as the mode-level targets array, indexed by AssetID
```

<a id="sym-183897"></a>

## UUVEditorMeshSelectionMechanic::GetHitTid

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 176 · prototype

```
UE_API bool UUVEditorMeshSelectionMechanic::GetHitTid(const FInputDeviceRay & ClickPos,int32 & TidOut,int32 & AssetIDOut,bool bUseUnwrap,int32 * ExistingSelectionObjectIndexOut=nullptr)
```

[Разбор связанной реализации](symbols-0184.md#sym-183252)

<a id="sym-183898"></a>

## UUVEditorMeshSelectionMechanic::ModifyExistingSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 178 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::ModifyExistingSelection(TSet<int32> & SelectionSetToModify,const TArray<int32> & SelectedIDs)
```

[Разбор связанной реализации](symbols-0184.md#sym-183249)

<a id="sym-183899"></a>

## UUVEditorMeshSelectionMechanic::ShouldAddToSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 188 · function

```
bool UUVEditorMeshSelectionMechanic::ShouldAddToSelection() const
```

AST · строки 188–188

```
188 Возвращает !bCtrlToggle && bShiftToggle
```

<a id="sym-183900"></a>

## UUVEditorMeshSelectionMechanic::ShouldRemoveFromSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 189 · function

```
bool UUVEditorMeshSelectionMechanic::ShouldRemoveFromSelection() const
```

AST · строки 189–189

```
189 Возвращает bCtrlToggle && !bShiftToggle
```

<a id="sym-183901"></a>

## UUVEditorMeshSelectionMechanic::ShouldToggleFromSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 190 · function

```
bool UUVEditorMeshSelectionMechanic::ShouldToggleFromSelection() const
```

AST · строки 190–190

```
190 Возвращает bCtrlToggle && bShiftToggle
```

<a id="sym-183902"></a>

## UUVEditorMeshSelectionMechanic::ShouldRestartSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 191 · function

```
bool UUVEditorMeshSelectionMechanic::ShouldRestartSelection() const
```

AST · строки 191–191

```
191 Возвращает !bCtrlToggle && !bShiftToggle
```

<a id="sym-183903"></a>

## UUVEditorMeshSelectionMechanic::OnDragRectangleStarted

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 194 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::OnDragRectangleStarted()
```

[Разбор связанной реализации](symbols-0184.md#sym-183256)

Комментарий исходника

```
For marquee mechanic
```

<a id="sym-183904"></a>

## UUVEditorMeshSelectionMechanic::OnDragRectangleChanged

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 195 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::OnDragRectangleChanged(const FCameraRectangle & CurrentRectangle,bool bSourceIsLivePreview)
```

[Разбор связанной реализации](symbols-0184.md#sym-183257)

<a id="sym-183905"></a>

## UUVEditorMeshSelectionMechanic::OnDragRectangleFinished

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVEditorMeshSelectionMechanic.h, строка 196 · prototype

```
UE_API void UUVEditorMeshSelectionMechanic::OnDragRectangleFinished(const FCameraRectangle & Rectangle,bool bCancelled,bool bSourceIsLivePreview)
```

[Разбор связанной реализации](symbols-0184.md#sym-183260)

<a id="sym-183906"></a>

## UE::Geometry::FUVToolSelection::Clear

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelection.h, строка 34 · function

```
void UE::Geometry::FUVToolSelection::Clear()
```

AST · строки 34–39

```
36 Записывает в Target значение nullptr
37 Вызывает SelectedIDs.Reset()
38 Вызывает StableEdgeIDs.Reset()
```

<a id="sym-183907"></a>

## UE::Geometry::FUVToolSelection::SelectAll

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelection.h, строка 41 · prototype

```
UE_API void UE::Geometry::FUVToolSelection::SelectAll(const FDynamicMesh3 & Mesh,EType TypeIn)
```

[Разбор связанной реализации](symbols-0184.md#sym-183272)

<a id="sym-183908"></a>

## UE::Geometry::FUVToolSelection::IsAllSelected

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelection.h, строка 43 · prototype

```
UE_API bool UE::Geometry::FUVToolSelection::IsAllSelected(const FDynamicMesh3 & Mesh) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183273)

<a id="sym-183909"></a>

## UE::Geometry::FUVToolSelection::IsEmpty

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelection.h, строка 45 · function

```
bool UE::Geometry::FUVToolSelection::IsEmpty() const
```

Возвращает результат SelectedIDs.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает SelectedIDs.IsEmpty()
```

<a id="sym-183910"></a>

## UE::Geometry::FUVToolSelection::HasStableEdgeIdentifiers

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelection.h, строка 50 · function

```
bool UE::Geometry::FUVToolSelection::HasStableEdgeIdentifiers() const
```

AST · строки 50–53

```
52 Возвращает !StableEdgeIDs.IsEmpty()
```

<a id="sym-183911"></a>

## UE::Geometry::FUVToolSelection::operator ==

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelection.h, строка 55 · function

```
bool UE::Geometry::FUVToolSelection::operator ==(const FUVToolSelection & Other) const
```

AST · строки 55–62

```
57 Возвращает Target == Other.Target && Type == Other.Type && SelectedIDs.Num() == Other.SelectedIDs.Num() // Don't need to check the reverse because we checked Num above. && SelectedIDs.Includes(Other.SelectedIDs)
```

<a id="sym-183912"></a>

## UE::Geometry::FUVToolSelection::operator !=

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelection.h, строка 64 · function

```
bool UE::Geometry::FUVToolSelection::operator !=(const FUVToolSelection & Other) const
```

AST · строки 64–67

```
66 Возвращает !(*this == Other)
```

<a id="sym-183913"></a>

## UE::Geometry::FUVToolSelection::SaveStableEdgeIdentifiers

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelection.h, строка 69 · prototype

```
UE_API void UE::Geometry::FUVToolSelection::SaveStableEdgeIdentifiers(const FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0184.md#sym-183269)

<a id="sym-183914"></a>

## UE::Geometry::FUVToolSelection::RestoreFromStableEdgeIdentifiers

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelection.h, строка 71 · prototype

```
UE_API void UE::Geometry::FUVToolSelection::RestoreFromStableEdgeIdentifiers(const FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0184.md#sym-183270)

<a id="sym-183915"></a>

## UE::Geometry::FUVToolSelection::AreElementsPresentInMesh

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelection.h, строка 73 · prototype

```
UE_API bool UE::Geometry::FUVToolSelection::AreElementsPresentInMesh(const FDynamicMesh3 & Mesh) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183271)

<a id="sym-183916"></a>

## UE::Geometry::FUVToolSelection::ToBoundingBox

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelection.h, строка 75 · prototype

```
UE_API FAxisAlignedBox3d UE::Geometry::FUVToolSelection::ToBoundingBox(const FDynamicMesh3 & Mesh,const FTransform Transform=FTransform3d::Identity) const
```

Реализация для этой записи пока не установлена.

<a id="sym-183917"></a>

## UE::Geometry::FUVToolSelection::GetConvertedSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelection.h, строка 80 · prototype

```
UE_API FUVToolSelection UE::Geometry::FUVToolSelection::GetConvertedSelection(const FDynamicMesh3 & Mesh,FUVToolSelection::EType ExpectedSelectionType) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183275)

Комментарий исходника

```
Utility method to construct a new selection from an existing reference selection, only with a new geometry type.
```

<a id="sym-183918"></a>

## UE::Geometry::FUVToolSelection::GetConvertedSelectionForUnwrappedMesh

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelection.h, строка 87 · prototype

```
UE_API FUVToolSelection UE::Geometry::FUVToolSelection::GetConvertedSelectionForUnwrappedMesh() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183282)

Комментарий исходника

```
Utility method to construct a new selection from an existing reference Applied mesh selection, only for the equivalent Unwrap mesh geometry.

If the target for this selection is currently invalid or unset, this will return an empty selection.
```

<a id="sym-183919"></a>

## UE::Geometry::FUVToolSelection::GetConvertedSelectionForAppliedMesh

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelection.h, строка 94 · prototype

```
UE_API FUVToolSelection UE::Geometry::FUVToolSelection::GetConvertedSelectionForAppliedMesh() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183283)

Комментарий исходника

```
Utility method to construct a new selection from an existing reference Unwrap mesh selection, only for the equivalent Applied mesh geometry.

If the target for this selection is currently invalid or unset, this will return an empty selection.
```

<a id="sym-183920"></a>

## UE::Geometry::FUVToolSelection::ConvertUnwrappedElementIdsToAppliedElementIds

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelection.h, строка 105 · prototype

```
UE_API TArray<int32> UE::Geometry::FUVToolSelection::ConvertUnwrappedElementIdsToAppliedElementIds(EType SelectionMode,const FDynamicMesh3 & UnwrapMesh,const FDynamicMesh3 & AppliedMesh,const FDynamicMeshUVOverlay & UVOverlay,const TArray<int32> & IDsIn)
```

[Разбор связанной реализации](symbols-0184.md#sym-183284)

Комментарий исходника

```
Utility method to convert element ids from those belonging to the unwrapped mesh to those belonging to equivalent ids on the applied mesh

@param SelectionMode The type of element the input ids represent
@param UnwrapMesh A dynamic mesh instance representing the unwrapped mesh which the input ids belong to 
@param AppliedMesh A dynamic mesh instance representing the applied mesh for which the resulting ids will belong to
@param UVOverlay An overlay representing the current UV mapping linking the unwrapped and applied mesh
@param IDsIn The ids of the elements from the unwrapped mesh to convert to applied element ids
```

<a id="sym-183921"></a>

## UE::Geometry::FUVToolSelection::ConvertAppliedElementIdsToUnwrappedElementIds

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelection.h, строка 118 · prototype

```
UE_API TArray<int32> UE::Geometry::FUVToolSelection::ConvertAppliedElementIdsToUnwrappedElementIds(EType SelectionMode,const FDynamicMesh3 & AppliedMesh,const FDynamicMesh3 & UnwrapMesh,const FDynamicMeshUVOverlay & UVOverlay,const TArray<int32> & IDsIn,TArray<int32> & AppliedOnlyElementIds)
```

[Разбор связанной реализации](symbols-0184.md#sym-183286)

Комментарий исходника

```
Utility method to convert element ids from those belonging to the applied mesh to those belonging to equivalent ids on the unwrapped mesh

@param SelectionMode The type of element the input ids represent
@param AppliedMesh A dynamic mesh instance representing the applied mesh which the input ids belong to
@param UnwrapMesh A dynamic mesh instance representing the unwrapped mesh for which the resulting ids will belong to
@param UVOverlay An overlay representing the current UV mapping linking the unwrapped and applied mesh
@param IDsIn The ids of the elements from the unwrapped mesh to convert to applied element ids
@param AppliedOnlyElementIds The ids of any remaining elements that have no direct mappings, due to unset UVs, in the unwrapped mesh
```

<a id="sym-183922"></a>

## ENUM_CLASS_FLAGS

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 28 · prototype

```
ENUM_CLASS_FLAGS(ESelectionChangeTypeFlag)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-183923"></a>

## UUVToolSelectionAPI::HaveSelections

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 51 · function

```
bool UUVToolSelectionAPI::HaveSelections() const
```

AST · строки 51–51

```
51 Возвращает CurrentSelections.Num() > 0
```

<a id="sym-183924"></a>

## UUVToolSelectionAPI::GetSelections

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 61 · function

```
const TArray<FUVToolSelection> & UUVToolSelectionAPI::GetSelections() const
```

Границы Ctags · строки 61–61

```
61 Возвращает CurrentSelections
```

<a id="sym-183925"></a>

## UUVToolSelectionAPI::GetSelectionsType

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 66 · function

```
FUVToolSelection::EType UUVToolSelectionAPI::GetSelectionsType()
```

AST · строки 66–79

```
68 Если (CurrentSelections.Num() > 0)
70   Возвращает CurrentSelections[0].Type
72 Иначе
72   Если (CurrentUnsetSelections.Num() > 0)
74     Возвращает CurrentUnsetSelections[0].Type
76   Иначе
77     Возвращает FUVToolSelection::EType::Triangle
```

<a id="sym-183926"></a>

## UUVToolSelectionAPI::SetSelections

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 91 · prototype

```
UE_API void UUVToolSelectionAPI::SetSelections(const TArray<FUVToolSelection> & SelectionsIn,bool bBroadcast,bool bEmitChange)
```

[Разбор связанной реализации](symbols-0184.md#sym-183298)

Комментарий исходника

```
Sets the current selection. Selections should be same type, with no more than one selection
object per asset, and no empty selection objects. Selections should be referring to the
UnwrapCanonical of the associated target.

@param bBroadcast If true, broadcast OnPreSelectionChange and OnSelectionChanged
@param bEmitChange If true, emit an undo/redo transaction.
@param bAllowInconsistentSelectionTypes If true, allow setting selections with different selection types than any currently set UnsetElement selections.
Primarily useful during undo/redo
```

<a id="sym-183927"></a>

## UUVToolSelectionAPI::ClearSelections

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 96 · prototype

```
UE_API void UUVToolSelectionAPI::ClearSelections(bool bBroadcast,bool bEmitChange)
```

[Разбор связанной реализации](symbols-0184.md#sym-183295)

Комментарий исходника

```
Equivalent to calling SetSelections with an empty array.
```

<a id="sym-183928"></a>

## UUVToolSelectionAPI::GetUnwrapSelectionBoundingBoxCenter

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 107 · prototype

```
UE_API FVector3d UUVToolSelectionAPI::GetUnwrapSelectionBoundingBoxCenter(bool bForceRecalculate=false)
```

[Разбор связанной реализации](symbols-0184.md#sym-183303)

Комментарий исходника

```
Gets the bounding box center of the current selection. The center point is cached and
invalidated on the next SetSelection call, but can be forced to be
recalculated.

Note: you should call with bForceRecalculate = true whenever calling this from OnCanonicalModified,
because it is not guaranteed that the selection api will detect the mesh change (and therefore
invalidate the cached value) before your call site, due to the order of OnCanonicalModified broadcasts
```

<a id="sym-183929"></a>

## UUVToolSelectionAPI::HaveUnsetElementAppliedMeshSelections

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 115 · prototype

```
UE_API bool UUVToolSelectionAPI::HaveUnsetElementAppliedMeshSelections() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183304)

Комментарий исходника

```
These are functions that are used if a selection made in the applied mesh cannot be
converted to an unwrap mesh selection due to unset UV elements (meaning that the selected
portion does not exist in the unwrap mesh). Such selections are stored separately
from all those that are able to be converted (which get stored with the usual unwrap selections).
These "unset element" selections are ignored by many tools/actions but operated on
by some others.
```

<a id="sym-183930"></a>

## UUVToolSelectionAPI::GetUnsetElementAppliedMeshSelections

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 116 · function

```
const TArray<FUVToolSelection> & UUVToolSelectionAPI::GetUnsetElementAppliedMeshSelections()
```

Границы Ctags · строки 116–116

```
116 Возвращает CurrentUnsetSelections
```

<a id="sym-183931"></a>

## UUVToolSelectionAPI::SetUnsetElementAppliedMeshSelections

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 117 · prototype

```
UE_API void UUVToolSelectionAPI::SetUnsetElementAppliedMeshSelections(const TArray<FUVToolSelection> & SelectionsIn,bool bBroadcast,bool bEmitChange)
```

[Разбор связанной реализации](symbols-0184.md#sym-183305)

<a id="sym-183932"></a>

## UUVToolSelectionAPI::ClearUnsetElementAppliedMeshSelections

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 118 · prototype

```
UE_API void UUVToolSelectionAPI::ClearUnsetElementAppliedMeshSelections(bool bBroadcast,bool bEmitChange)
```

[Разбор связанной реализации](symbols-0184.md#sym-183307)

<a id="sym-183933"></a>

## UUVToolSelectionAPI::GetSelectionMechanic

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 141 · function

```
const UUVEditorMeshSelectionMechanic * UUVToolSelectionAPI::GetSelectionMechanic() const
```

AST · строки 141–141

```
141 Возвращает SelectionMechanic
```

<a id="sym-183934"></a>

## UUVToolSelectionAPI::SetSelectionMechanicEnabled

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 143 · prototype

```
UE_API void UUVToolSelectionAPI::SetSelectionMechanicEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0184.md#sym-183301)

<a id="sym-183935"></a>

## UUVToolSelectionAPI::SetSelectionMechanicOptions

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 149 · prototype

```
UE_API void UUVToolSelectionAPI::SetSelectionMechanicOptions(const FSelectionMechanicOptions & Options)
```

[Разбор связанной реализации](symbols-0184.md#sym-183300)

<a id="sym-183936"></a>

## UUVToolSelectionAPI::FSelectionMechanicModeChangeOptions::FSelectionMechanicModeChangeOptions

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 172 · function

```
UUVToolSelectionAPI::FSelectionMechanicModeChangeOptions::FSelectionMechanicModeChangeOptions()
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-183937"></a>

## UUVToolSelectionAPI::SetSelectionMechanicMode

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 177 · prototype

```
UE_API void UUVToolSelectionAPI::SetSelectionMechanicMode(EUVEditorSelectionMode Mode,const FSelectionMechanicModeChangeOptions & Options=FSelectionMechanicModeChangeOptions ())
```

[Разбор связанной реализации](symbols-0184.md#sym-183302)

Комментарий исходника

```
Sets the mechanic mode of operation.
```

<a id="sym-183938"></a>

## UUVToolSelectionAPI::SetHighlightVisible

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 185 · prototype

```
UE_API void UUVToolSelectionAPI::SetHighlightVisible(bool bUnwrapHighlightVisible,bool bAppliedHighlightVisible,bool bRebuild=true)
```

[Разбор связанной реализации](symbols-0184.md#sym-183308)

Комментарий исходника

```
Changes the visibility of the highlight.
```

<a id="sym-183939"></a>

## UUVToolSelectionAPI::SetHighlightOptions

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 209 · prototype

```
UE_API void UUVToolSelectionAPI::SetHighlightOptions(const FHighlightOptions & Options)
```

[Разбор связанной реализации](symbols-0184.md#sym-183309)

<a id="sym-183940"></a>

## UUVToolSelectionAPI::ClearHighlight

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 211 · prototype

```
UE_API void UUVToolSelectionAPI::ClearHighlight(bool bClearForUnwrap=true,bool bClearForAppliedPreview=true)
```

[Разбор связанной реализации](symbols-0184.md#sym-183310)

<a id="sym-183941"></a>

## UUVToolSelectionAPI::RebuildUnwrapHighlight

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 217 · prototype

```
UE_API void UUVToolSelectionAPI::RebuildUnwrapHighlight(const FTransform & StartTransform)
```

[Разбор связанной реализации](symbols-0184.md#sym-183311)

Комментарий исходника

```
Build up a highlight of the current selection in the Unwrap, with a given transform
considered as its start transform.
```

<a id="sym-183942"></a>

## UUVToolSelectionAPI::SetUnwrapHighlightTransform

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 225 · prototype

```
UE_API void UUVToolSelectionAPI::SetUnwrapHighlightTransform(const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-0184.md#sym-183312)

Комментарий исходника

```
Change the transform of the unwrap highlight without rebuilding it (for cheap movement
of the highlight when translating the elements). Note that unmoved paired edges (if 
paired edge highlighting is enabled) will still be rebuilt since their shape may be
changed by the movement of adjacent edges.
```

<a id="sym-183943"></a>

## UUVToolSelectionAPI::GetUnwrapHighlightTransform

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 227 · prototype

```
UE_API FTransform UUVToolSelectionAPI::GetUnwrapHighlightTransform()
```

[Разбор связанной реализации](symbols-0184.md#sym-183313)

<a id="sym-183944"></a>

## UUVToolSelectionAPI::RebuildAppliedPreviewHighlight

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 229 · prototype

```
UE_API void UUVToolSelectionAPI::RebuildAppliedPreviewHighlight()
```

[Разбор связанной реализации](symbols-0184.md#sym-183314)

<a id="sym-183945"></a>

## UUVToolSelectionAPI::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 240 · prototype

```
UUVToolSelectionAPI::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPreSelectionChange,bool bEmitChangeAllowed,uint32 SelectionChangeType)
```

Явное объявление · строки 240–240

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreSelectionChange,bool bEmitChangeAllowed,uint32 SelectionChangeType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-183946"></a>

## UUVToolSelectionAPI::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 252 · prototype

```
UUVToolSelectionAPI::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSelectionChanged,bool bEmitChangeAllowed,uint32 SelectionChangeType)
```

Явное объявление · строки 252–252

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChanged,bool bEmitChangeAllowed,uint32 SelectionChangeType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-183947"></a>

## UUVToolSelectionAPI::FSelectionChange::SetBefore

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 279 · prototype

```
void UUVToolSelectionAPI::FSelectionChange::SetBefore(TArray<FUVToolSelection> Selections)
```

[Разбор связанной реализации](symbols-0184.md#sym-183321)

<a id="sym-183948"></a>

## UUVToolSelectionAPI::FSelectionChange::SetAfter

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 280 · prototype

```
void UUVToolSelectionAPI::FSelectionChange::SetAfter(TArray<FUVToolSelection> Selections)
```

[Разбор связанной реализации](symbols-0184.md#sym-183322)

<a id="sym-183949"></a>

## UUVToolSelectionAPI::FSelectionChange::GetBefore

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 284 · prototype

```
TArray<FUVToolSelection> UUVToolSelectionAPI::FSelectionChange::GetBefore() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183323)

Комментарий исходника

```
Useful for storing a pending change and figuring out whether it needs to be
emitted. Respects bUseStableUnwrapCanonicalIDsForEdges.
```

<a id="sym-183950"></a>

## UUVToolSelectionAPI::FSelectionChange::HasExpired

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 286 · prototype

```
bool UUVToolSelectionAPI::FSelectionChange::HasExpired(UObject * Object) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183324)

<a id="sym-183951"></a>

## UUVToolSelectionAPI::FSelectionChange::Apply

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 287 · prototype

```
void UUVToolSelectionAPI::FSelectionChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0184.md#sym-183325)

<a id="sym-183952"></a>

## UUVToolSelectionAPI::FSelectionChange::Revert

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 288 · prototype

```
void UUVToolSelectionAPI::FSelectionChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0184.md#sym-183326)

<a id="sym-183953"></a>

## UUVToolSelectionAPI::FSelectionChange::ToString

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 289 · prototype

```
FString UUVToolSelectionAPI::FSelectionChange::ToString() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183327)

<a id="sym-183954"></a>

## UUVToolSelectionAPI::FUnsetSelectionChange::SetBefore

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 303 · prototype

```
void UUVToolSelectionAPI::FUnsetSelectionChange::SetBefore(TArray<FUVToolSelection> Selections)
```

[Разбор связанной реализации](symbols-0184.md#sym-183328)

<a id="sym-183955"></a>

## UUVToolSelectionAPI::FUnsetSelectionChange::SetAfter

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 304 · prototype

```
void UUVToolSelectionAPI::FUnsetSelectionChange::SetAfter(TArray<FUVToolSelection> Selections)
```

[Разбор связанной реализации](symbols-0184.md#sym-183329)

<a id="sym-183956"></a>

## UUVToolSelectionAPI::FUnsetSelectionChange::GetBefore

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 306 · prototype

```
const TArray<FUVToolSelection> & UUVToolSelectionAPI::FUnsetSelectionChange::GetBefore() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183330)

<a id="sym-183957"></a>

## UUVToolSelectionAPI::FUnsetSelectionChange::HasExpired

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 308 · prototype

```
bool UUVToolSelectionAPI::FUnsetSelectionChange::HasExpired(UObject * Object) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183331)

<a id="sym-183958"></a>

## UUVToolSelectionAPI::FUnsetSelectionChange::Apply

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 309 · prototype

```
void UUVToolSelectionAPI::FUnsetSelectionChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0184.md#sym-183332)

<a id="sym-183959"></a>

## UUVToolSelectionAPI::FUnsetSelectionChange::Revert

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 310 · prototype

```
void UUVToolSelectionAPI::FUnsetSelectionChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0184.md#sym-183333)

<a id="sym-183960"></a>

## UUVToolSelectionAPI::FUnsetSelectionChange::ToString

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 311 · prototype

```
FString UUVToolSelectionAPI::FUnsetSelectionChange::ToString() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183334)

<a id="sym-183961"></a>

## UUVToolSelectionAPI::IsActive

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 320 · function

```
bool UUVToolSelectionAPI::IsActive() const
```

AST · строки 320–320

```
320 Возвращает bIsActive
```

<a id="sym-183962"></a>

## UUVToolSelectionAPI::BeginChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 326 · prototype

```
UE_API void UUVToolSelectionAPI::BeginChange()
```

[Разбор связанной реализации](symbols-0184.md#sym-183319)

Комментарий исходника

```
Preps a selection change transaction, if the user wants more control on what the previous and
current selection is.
```

<a id="sym-183963"></a>

## UUVToolSelectionAPI::EndChangeAndEmitIfModified

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 331 · prototype

```
UE_API bool UUVToolSelectionAPI::EndChangeAndEmitIfModified(bool bBroadcast)
```

[Разбор связанной реализации](symbols-0184.md#sym-183320)

Комментарий исходника

```
Ends the active change and emits it via the EmitChangeAPI
```

<a id="sym-183964"></a>

## UUVToolSelectionAPI::Initialize

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 334 · prototype

```
UE_API void UUVToolSelectionAPI::Initialize(UInteractiveToolManager * ToolManagerIn,UWorld * UnwrapWorld,UInputRouter * UnwrapInputRouterIn,UUVToolLivePreviewAPI * LivePreviewAPI,UUVToolEmitChangeAPI * EmitChangeAPIIn)
```

[Разбор связанной реализации](symbols-0184.md#sym-183290)

Комментарий исходника

```
Initialization functions:
```

<a id="sym-183965"></a>

## UUVToolSelectionAPI::SetTargets

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 338 · prototype

```
UE_API void UUVToolSelectionAPI::SetTargets(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn)
```

[Разбор связанной реализации](symbols-0184.md#sym-183291)

Комментарий исходника

```
Should be called after Initialize()
```

<a id="sym-183966"></a>

## UUVToolSelectionAPI::Render

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 341 · prototype

```
UE_API void UUVToolSelectionAPI::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0184.md#sym-183315)

Комментарий исходника

```
Called by the owner of the API
```

<a id="sym-183967"></a>

## UUVToolSelectionAPI::DrawHUD

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 342 · prototype

```
UE_API void UUVToolSelectionAPI::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0184.md#sym-183316)

<a id="sym-183968"></a>

## UUVToolSelectionAPI::LivePreviewRender

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 345 · prototype

```
UE_API void UUVToolSelectionAPI::LivePreviewRender(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0184.md#sym-183317)

Комментарий исходника

```
Could have had the api place these into the LivePreviewAPI delegates, but decided against
it to align with Render() and DrawHUD() above. The owner will just call these directly.
```

<a id="sym-183969"></a>

## UUVToolSelectionAPI::LivePreviewDrawHUD

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 346 · prototype

```
UE_API void UUVToolSelectionAPI::LivePreviewDrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0184.md#sym-183318)

<a id="sym-183970"></a>

## UUVToolSelectionAPI::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 349 · prototype

```
UE_API void UUVToolSelectionAPI::Shutdown()
```

[Разбор связанной реализации](symbols-0184.md#sym-183294)

Комментарий исходника

```
UUVToolContextObject
```

<a id="sym-183971"></a>

## UUVToolSelectionAPI::OnToolEnded

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 350 · prototype

```
UE_API void UUVToolSelectionAPI::OnToolEnded(UInteractiveTool * DeadTool)
```

[Разбор связанной реализации](symbols-0184.md#sym-183296)

<a id="sym-183972"></a>

## UUVToolSelectionAPI::SetLivePreviewSelectionUXSettings

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 361 · prototype

```
UE_API void UUVToolSelectionAPI::SetLivePreviewSelectionUXSettings(const FLivePreviewSelectionUXSettings & Settings) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183297)

Комментарий исходника

```
Sets the UV Live Preview Selection settings
```

<a id="sym-183973"></a>

## IUVToolSupportsSelection::SupportsUnsetElementAppliedMeshSelections

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionAPI.h, строка 425 · function

```
bool IUVToolSupportsSelection::SupportsUnsetElementAppliedMeshSelections() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 425–425

```
425 Возвращает false
```

<a id="sym-183974"></a>

## PREDECLARE_GEOMETRY

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionHighlightMechanic.h, строка 14 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-183975"></a>

## PREDECLARE_GEOMETRY

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionHighlightMechanic.h, строка 15 · prototype

```
PREDECLARE_GEOMETRY(class FUVToolSelection)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-183976"></a>

## UUVToolSelectionHighlightMechanic::Initialize

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionHighlightMechanic.h, строка 39 · prototype

```
UE_API void UUVToolSelectionHighlightMechanic::Initialize(UWorld * UnwrapWorld,UWorld * LivePreviewWorld)
```

[Разбор связанной реализации](symbols-0184.md#sym-183337)

<a id="sym-183977"></a>

## UUVToolSelectionHighlightMechanic::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionHighlightMechanic.h, строка 40 · prototype

```
UE_API void UUVToolSelectionHighlightMechanic::Shutdown()
```

[Разбор связанной реализации](symbols-0184.md#sym-183338)

<a id="sym-183978"></a>

## UUVToolSelectionHighlightMechanic::SetIsVisible

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionHighlightMechanic.h, строка 42 · prototype

```
UE_API void UUVToolSelectionHighlightMechanic::SetIsVisible(bool bUnwrapHighlightVisible,bool bLivePreviewHighlightVisible)
```

[Разбор связанной реализации](symbols-0184.md#sym-183339)

<a id="sym-183979"></a>

## UUVToolSelectionHighlightMechanic::RebuildUnwrapHighlight

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionHighlightMechanic.h, строка 52 · prototype

```
UE_API void UUVToolSelectionHighlightMechanic::RebuildUnwrapHighlight(const TArray<FUVToolSelection> & Selections,const FTransform & StartTransform,bool bUsePreviews=false)
```

[Разбор связанной реализации](symbols-0184.md#sym-183340)

Комментарий исходника

```
Rebuilds the unwrap mesh highlights.

@param StartTransform The transform to consider as the start transform, so that the highlights
  can be repositioned easily later via SetUnwrapHighlightTransform().
@param bUsePreviews If true, the selected element positions will be gotten from the UnwrapPreview
  of each selection target rather than UnwrapCanonical.
```

<a id="sym-183980"></a>

## UUVToolSelectionHighlightMechanic::SetUnwrapHighlightTransform

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionHighlightMechanic.h, строка 65 · prototype

```
UE_API void UUVToolSelectionHighlightMechanic::SetUnwrapHighlightTransform(const FTransform & Transform,bool bRebuildStaticPairedEdges=true,bool bUsePreviews=false)
```

[Разбор связанной реализации](symbols-0184.md#sym-183341)

Комментарий исходника

```
Set the transform of the unwrap mesh highlights without rebuilding them, likely to 
follow the translation of the underlying elements via gizmo.

@param bRebuildStaticPairedEdges If true, and paired edge highlighting is enabled,
  unselected paired edges are rebuilt in the highlight. This is usually necessary
  because such edges may be attached to moving selected edges.
@param bUsePreviews If bRebuildStaticPairedEdges is true, this will prefer to use the
  previews rather than the unwrap canonical.
```

<a id="sym-183981"></a>

## UUVToolSelectionHighlightMechanic::GetUnwrapHighlightTransform

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionHighlightMechanic.h, строка 71 · prototype

```
UE_API FTransform UUVToolSelectionHighlightMechanic::GetUnwrapHighlightTransform()
```

[Разбор связанной реализации](symbols-0184.md#sym-183342)

Комментарий исходника

```
Get the current transform of the unwrap highlight.
```

<a id="sym-183982"></a>

## UUVToolSelectionHighlightMechanic::RebuildAppliedHighlightFromUnwrapSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionHighlightMechanic.h, строка 79 · prototype

```
UE_API void UUVToolSelectionHighlightMechanic::RebuildAppliedHighlightFromUnwrapSelection(const TArray<FUVToolSelection> & UnwrapSelections,bool bUsePreviews=false)
```

[Разбор связанной реализации](symbols-0184.md#sym-183343)

Комментарий исходника

```
Convert the unwrap selections to elements in the applied mesh, then highlight those there.

@param bUsePreviews If true, the previews are used rather than the canonicals both for converting
  over to applied mesh elements and to finding the highlight positions.
```

<a id="sym-183983"></a>

## UUVToolSelectionHighlightMechanic::AppendAppliedHighlight

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionHighlightMechanic.h, строка 87 · prototype

```
UE_API void UUVToolSelectionHighlightMechanic::AppendAppliedHighlight(const TArray<FUVToolSelection> & AppliedSelections,bool bUsePreviews=false)
```

[Разбор связанной реализации](symbols-0184.md#sym-183345)

Комментарий исходника

```
Adds additional highlighting elements based on selection information. This is used to extend selection
line sets for the unset selections if they are needed. 

@param bUsePreviews If true, the previews are used rather than the canonicals for finding the highlight positions.
```

<a id="sym-183984"></a>

## UUVToolSelectionHighlightMechanic::SetEnablePairedEdgeHighlights

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionHighlightMechanic.h, строка 94 · prototype

```
UE_API void UUVToolSelectionHighlightMechanic::SetEnablePairedEdgeHighlights(bool bEnable)
```

[Разбор связанной реализации](symbols-0184.md#sym-183347)

Комментарий исходника

```
When true, edge selections also highlight the edge pairings (i.e. edges that could weld with the
selected edges). Note that the call itself controls visibility and the next rebuild call, but 
won't cause an immediate rebuild on its own.
```

<a id="sym-183985"></a>

## UUVToolSelectionHighlightMechanic::SetColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionHighlightMechanic.h, строка 99 · prototype

```
UE_API void UUVToolSelectionHighlightMechanic::SetColor(const FColor Color) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183348)

Комментарий исходника

```
Directly set the Color property of the selection line and point set.
```

<a id="sym-183986"></a>

## UUVToolSelectionHighlightMechanic::SetLineThickness

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionHighlightMechanic.h, строка 104 · prototype

```
UE_API void UUVToolSelectionHighlightMechanic::SetLineThickness(const float LineSize) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183349)

Комментарий исходника

```
Directly set the Size/Thickness property of the selection line set.
```

<a id="sym-183987"></a>

## UUVToolSelectionHighlightMechanic::SetPointSize

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/Selection/UVToolSelectionHighlightMechanic.h, строка 109 · prototype

```
UE_API void UUVToolSelectionHighlightMechanic::SetPointSize(const float PointSize) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183350)

Комментарий исходника

```
directly set the Size property of the selection point set.
```

<a id="sym-183988"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/TargetInterfaces/UVUnwrapDynamicMesh.h, строка 12 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-183989"></a>

## IUVUnwrapDynamicMesh::GetNumUVLayers

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/TargetInterfaces/UVUnwrapDynamicMesh.h, строка 30 · prototype

```
int32 IUVUnwrapDynamicMesh::GetNumUVLayers()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-183990"></a>

## IUVUnwrapDynamicMesh::GetMesh

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/TargetInterfaces/UVUnwrapDynamicMesh.h, строка 31 · prototype

```
TSharedPtr<FDynamicMesh3> IUVUnwrapDynamicMesh::GetMesh(int32 LayerIndex)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-183991"></a>

## IUVUnwrapDynamicMesh::SaveBackToUVs

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/TargetInterfaces/UVUnwrapDynamicMesh.h, строка 32 · prototype

```
void IUVUnwrapDynamicMesh::SaveBackToUVs(const FDynamicMesh3 * MeshToSave,int32 LayerIndex)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-183992"></a>

## PREDECLARE_GEOMETRY

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 21 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-183993"></a>

## PREDECLARE_GEOMETRY

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 22 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMeshChange)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-183994"></a>

## UUVEditorToolMeshInput::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 118 · prototype

```
UUVEditorToolMeshInput::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnObjectModified,UUVEditorToolMeshInput * InputObject,const FCanonicalModifiedInfo &)
```

Явное объявление · строки 118–118

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnObjectModified,UUVEditorToolMeshInput * InputObject,const FCanonicalModifiedInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-183995"></a>

## UUVEditorToolMeshInput::InitializeMeshes

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 130 · prototype

```
UE_API bool UUVEditorToolMeshInput::InitializeMeshes(UToolTarget * Target,TSharedPtr<UE::Geometry::FDynamicMesh3> AppliedCanonicalIn,UMeshOpPreviewWithBackgroundCompute * AppliedPreviewIn,int32 AssetID,int32 UVLayerIndex,UWorld * UnwrapWorld,UWorld * LivePreviewWorld,UMaterialInterface * WorkingMaterialIn,TFunction<FVector3d (const FVector2f &)> UVToVertPositionFuncIn,TFunction<FVector2f (const FVector3d &)> VertPositionToUVFuncIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-183996"></a>

## UUVEditorToolMeshInput::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 139 · prototype

```
UE_API void UUVEditorToolMeshInput::Shutdown()
```

[Разбор связанной реализации](symbols-0184.md#sym-183357)

<a id="sym-183997"></a>

## UUVEditorToolMeshInput::UpdateUnwrapPreviewOverlayFromPositions

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 169 · prototype

```
UE_API void UUVEditorToolMeshInput::UpdateUnwrapPreviewOverlayFromPositions(const TArray<int32> * ChangedVids=nullptr,const TArray<int32> * ChangedConnectivityTids=nullptr,const TArray<int32> * FastRenderUpdateTids=nullptr)
```

[Разбор связанной реализации](symbols-0184.md#sym-183358)

Комментарий исходника

```
Updates UnwrapPreview UV Overlay from UnwrapPreview vert positions. Issues a NotifyDeferredEditCompleted
for both positions and UVs.
```

<a id="sym-183998"></a>

## UUVEditorToolMeshInput::UpdateUnwrapCanonicalOverlayFromPositions

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 179 · prototype

```
UE_API void UUVEditorToolMeshInput::UpdateUnwrapCanonicalOverlayFromPositions(const TArray<int32> * ChangedVids=nullptr,const TArray<int32> * ChangedConnectivityTids=nullptr)
```

[Разбор связанной реализации](symbols-0184.md#sym-183360)

Комментарий исходника

```
Updates UnwrapCanonical UV Overlay from UnwrapCanonical vert positions. Issues a NotifyDeferredEditCompleted
for both positions and UVs.

Doesn't broadcast because it is expected that this call is followed by another call that updates the rest of 
the input object.
```

<a id="sym-183999"></a>

## UUVEditorToolMeshInput::UpdateAppliedPreviewFromUnwrapPreview

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 187 · prototype

```
UE_API void UUVEditorToolMeshInput::UpdateAppliedPreviewFromUnwrapPreview(const TArray<int32> * ChangedVids=nullptr,const TArray<int32> * ChangedConnectivityTids=nullptr,const TArray<int32> * FastRenderUpdateTids=nullptr)
```

[Разбор связанной реализации](symbols-0184.md#sym-183361)

Комментарий исходника

```
Updates the AppliedPreview from UnwrapPreview, without updating the non-preview meshes. Useful for updates during
a drag, etc, when we only care about updating the visible items.
Assumes that the overlay in UnwrapPreview is already updated.
```

<a id="sym-184000"></a>

## UUVEditorToolMeshInput::UpdateUnwrapPreviewFromAppliedPreview

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 194 · prototype

```
UE_API void UUVEditorToolMeshInput::UpdateUnwrapPreviewFromAppliedPreview(const TArray<int32> * ChangedElementIDs=nullptr,const TArray<int32> * ChangedConnectivityTids=nullptr,const TArray<int32> * FastRenderUpdateTids=nullptr)
```

[Разбор связанной реализации](symbols-0184.md#sym-183363)

Комментарий исходника

```
Updates only the UnwrapPreview from AppliedPreview, without updating the non-preview meshes. Useful for transient
updates when we only care about updating the visible items.
```

