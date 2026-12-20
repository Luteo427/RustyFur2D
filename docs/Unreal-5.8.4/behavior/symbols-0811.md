# Записи 810001–811000

[По модулям](README.md) · [Предыдущий том](symbols-0810.md) · [Следующий том](symbols-0812.md)

<a id="sym-810001"></a>

## FDisplayClusterOperatorModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 27 · prototype

```
void FDisplayClusterOperatorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0810.md#sym-809984)

<a id="sym-810002"></a>

## FDisplayClusterOperatorModule::RegisterApp

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 31 · prototype

```
FDelegateHandle FDisplayClusterOperatorModule::RegisterApp(const FOnGetAppInstance & InGetAppInstanceDelegate)
```

[Разбор связанной реализации](symbols-0810.md#sym-809985)

Комментарий исходника

```
~ IDisplayClusterOperator interface
```

<a id="sym-810003"></a>

## FDisplayClusterOperatorModule::UnregisterApp

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 32 · prototype

```
void FDisplayClusterOperatorModule::UnregisterApp(const FDelegateHandle & InHandle)
```

[Разбор связанной реализации](symbols-0810.md#sym-809986)

<a id="sym-810004"></a>

## FDisplayClusterOperatorModule::GetOperatorViewModel

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 33 · prototype

```
TSharedRef<IDisplayClusterOperatorViewModel> FDisplayClusterOperatorModule::GetOperatorViewModel()
```

[Разбор связанной реализации](symbols-0810.md#sym-809987)

<a id="sym-810005"></a>

## FDisplayClusterOperatorModule::OnRegisterLayoutExtensions

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 34 · function

```
FOnRegisterLayoutExtensions & FDisplayClusterOperatorModule::OnRegisterLayoutExtensions()
```

Границы Ctags · строки 34–34

```
34 Возвращает RegisterLayoutExtensions
```

<a id="sym-810006"></a>

## FDisplayClusterOperatorModule::OnRegisterStatusBarExtensions

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 35 · function

```
FOnRegisterStatusBarExtensions & FDisplayClusterOperatorModule::OnRegisterStatusBarExtensions()
```

Границы Ctags · строки 35–35

```
35 Возвращает RegisterStatusBarExtensions
```

<a id="sym-810007"></a>

## FDisplayClusterOperatorModule::OnAppendOperatorPanelCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 36 · function

```
FOnAppendOperatorPanelCommands & FDisplayClusterOperatorModule::OnAppendOperatorPanelCommands()
```

Границы Ctags · строки 36–36

```
36 Возвращает AppendOperatorPanelCommands
```

<a id="sym-810008"></a>

## FDisplayClusterOperatorModule::GetPrimaryOperatorExtensionId

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 38 · prototype

```
FName FDisplayClusterOperatorModule::GetPrimaryOperatorExtensionId()
```

[Разбор связанной реализации](symbols-0810.md#sym-809988)

<a id="sym-810009"></a>

## FDisplayClusterOperatorModule::GetAuxilliaryOperatorExtensionId

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 39 · prototype

```
FName FDisplayClusterOperatorModule::GetAuxilliaryOperatorExtensionId()
```

[Разбор связанной реализации](symbols-0810.md#sym-809989)

<a id="sym-810010"></a>

## FDisplayClusterOperatorModule::GetDetailsTabId

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 40 · prototype

```
FName FDisplayClusterOperatorModule::GetDetailsTabId()
```

[Разбор связанной реализации](symbols-0810.md#sym-809990)

<a id="sym-810011"></a>

## FDisplayClusterOperatorModule::GetOperatorToolBarExtensibilityManager

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 41 · function

```
TSharedPtr<FExtensibilityManager> FDisplayClusterOperatorModule::GetOperatorToolBarExtensibilityManager()
```

AST · строки 41–41

```
41 Возвращает OperatorToolBarExtensibilityManager
```

<a id="sym-810012"></a>

## FDisplayClusterOperatorModule::GetOperatorMenuExtensibilityManager

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 42 · function

```
TSharedPtr<FExtensibilityManager> FDisplayClusterOperatorModule::GetOperatorMenuExtensibilityManager()
```

AST · строки 42–42

```
42 Возвращает OperatorMenuExtensibilityManager
```

<a id="sym-810013"></a>

## FDisplayClusterOperatorModule::GetRootActorLevelInstances

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 43 · prototype

```
void FDisplayClusterOperatorModule::GetRootActorLevelInstances(TArray<ADisplayClusterRootActor * > & OutRootActorInstances)
```

[Разбор связанной реализации](symbols-0810.md#sym-809991)

<a id="sym-810014"></a>

## FDisplayClusterOperatorModule::ToggleDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 44 · prototype

```
void FDisplayClusterOperatorModule::ToggleDrawer(const FName DrawerId)
```

[Разбор связанной реализации](symbols-0810.md#sym-809992)

<a id="sym-810015"></a>

## FDisplayClusterOperatorModule::ForceDismissDrawers

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 45 · prototype

```
void FDisplayClusterOperatorModule::ForceDismissDrawers()
```

[Разбор связанной реализации](symbols-0810.md#sym-809993)

<a id="sym-810016"></a>

## FDisplayClusterOperatorModule::GetRegisteredApps

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 49 · function

```
const TMap<FDelegateHandle,FOnGetAppInstance> & FDisplayClusterOperatorModule::GetRegisteredApps() const
```

Границы Ctags · строки 49–49

```
49 Возвращает RegisteredApps
```

<a id="sym-810017"></a>

## FDisplayClusterOperatorModule::OnAppUnregistered

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 52 · function

```
FOnAppUnregistered & FDisplayClusterOperatorModule::OnAppUnregistered()
```

Границы Ctags · строки 52–52

```
52 Возвращает AppUnregisteredEvent
```

<a id="sym-810018"></a>

## FDisplayClusterOperatorModule::RegisterTabSpawners

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 55 · prototype

```
void FDisplayClusterOperatorModule::RegisterTabSpawners()
```

[Разбор связанной реализации](symbols-0810.md#sym-809994)

<a id="sym-810019"></a>

## FDisplayClusterOperatorModule::UnregisterTabSpawners

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 56 · prototype

```
void FDisplayClusterOperatorModule::UnregisterTabSpawners()
```

[Разбор связанной реализации](symbols-0810.md#sym-809995)

<a id="sym-810020"></a>

## FDisplayClusterOperatorModule::SpawnOperatorPanelTab

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 58 · prototype

```
TSharedRef<SDockTab> FDisplayClusterOperatorModule::SpawnOperatorPanelTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0810.md#sym-809996)

<a id="sym-810021"></a>

## FDisplayClusterOperatorModule::OnOperatorPanelTabClosed

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 59 · prototype

```
void FDisplayClusterOperatorModule::OnOperatorPanelTabClosed(TSharedRef<SDockTab> Tab)
```

[Разбор связанной реализации](symbols-0810.md#sym-809997)

<a id="sym-810022"></a>

## FDisplayClusterOperatorStatusBarExtender::AddWidgetDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorStatusBarExtender.cpp, строка 7 · function

```
void FDisplayClusterOperatorStatusBarExtender::AddWidgetDrawer(const FWidgetDrawerConfig & InWidgetDrawerConfig,int32 SlotIndex)
```

AST · строки 7–10

```
9 Вызывает WidgetDrawers.Add(TPair<int32, FWidgetDrawerConfig>(SlotIndex, InWidgetDrawerConfig))
```

<a id="sym-810023"></a>

## FDisplayClusterOperatorStatusBarExtender::RegisterExtensions

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorStatusBarExtender.cpp, строка 12 · function

```
void FDisplayClusterOperatorStatusBarExtender::RegisterExtensions(TSharedRef<SDisplayClusterOperatorStatusBar> StatusBar)
```

AST · строки 12–18

```
14 Перебор — for (TPair<int32, FWidgetDrawerConfig>& DrawerConfigPair : WidgetDrawers)
16   Вызывает StatusBar->RegisterDrawer(MoveTemp(DrawerConfigPair.Value), DrawerConfigPair.Key)
```

<a id="sym-810024"></a>

## FDisplayClusterOperatorStyle::FDisplayClusterOperatorStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorStyle.cpp, строка 9 · function

```
FDisplayClusterOperatorStyle::FDisplayClusterOperatorStyle()
```

AST · строки 9–15

```
10 Инициализирует — : FSlateStyleSet(TEXT("DisplayClusterOperatorStyle"))
12 Вызывает Initialize()
14 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-810025"></a>

## FDisplayClusterOperatorStyle::~FDisplayClusterOperatorStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorStyle.cpp, строка 17 · function

```
FDisplayClusterOperatorStyle::~FDisplayClusterOperatorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-810026"></a>

## FDisplayClusterOperatorStyle::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorStyle.cpp, строка 27 · function

```
void FDisplayClusterOperatorStyle::Initialize()
```

AST · строки 27–47

```
29 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("nDisplay"));
30 Вызывает check(Plugin.IsValid())
31 Если (Plugin.IsValid())
33   Вызывает SetContentRoot(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Content")))
34   Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
39 Вызывает Set("OperatorPanel.Icon", new IMAGE_BRUSH_SVG("Icons/Components/nDisplayCamera", Icon16x16))
40 Вызывает Set("RootActorPanel.Icon", new IMAGE_BRUSH_SVG("Icons/RootActor/nDisplay", Icon16x16))
45 Вызывает Set("OperatorPanel.AssetColor", FLinearColor(0, 188, 212))
```

<a id="sym-810027"></a>

## FDisplayClusterOperatorStyle::FDisplayClusterOperatorStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorStyle.h, строка 10 · prototype

```
FDisplayClusterOperatorStyle::FDisplayClusterOperatorStyle()
```

[Разбор связанной реализации](symbols-0811.md#sym-810024)

<a id="sym-810028"></a>

## FDisplayClusterOperatorStyle::~FDisplayClusterOperatorStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorStyle.h, строка 11 · prototype

```
FDisplayClusterOperatorStyle::~FDisplayClusterOperatorStyle()
```

[Разбор связанной реализации](symbols-0811.md#sym-810025)

<a id="sym-810029"></a>

## FDisplayClusterOperatorStyle::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorStyle.h, строка 13 · function

```
FDisplayClusterOperatorStyle & FDisplayClusterOperatorStyle::Get()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static FDisplayClusterOperatorStyle Inst;
16 Возвращает Inst
```

<a id="sym-810030"></a>

## FDisplayClusterOperatorStyle::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorStyle.h, строка 20 · prototype

```
void FDisplayClusterOperatorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0811.md#sym-810026)

<a id="sym-810031"></a>

## FDisplayClusterOperatorViewModel::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.cpp, строка 11 · function

```
ADisplayClusterRootActor * FDisplayClusterOperatorViewModel::GetRootActor(bool bEvenIfPendingKill) const
```

AST · строки 11–19

```
13 Если (bEvenIfPendingKill)
15   Возвращает RootActor.IsValid(bEvenIfPendingKill) ? RootActor.GetEvenIfUnreachable() : nullptr
18 Возвращает RootActor.IsValid() ? RootActor.Get() : nullptr
```

<a id="sym-810032"></a>

## FDisplayClusterOperatorViewModel::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.cpp, строка 21 · function

```
void FDisplayClusterOperatorViewModel::SetRootActor(ADisplayClusterRootActor * InRootActor)
```

AST · строки 21–25

```
23 Записывает в RootActor значение InRootActor
24 Вызывает RootActorChanged.Broadcast(RootActor.Get())
```

<a id="sym-810033"></a>

## FDisplayClusterOperatorViewModel::ShowDetailsForObject

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.cpp, строка 27 · function

```
void FDisplayClusterOperatorViewModel::ShowDetailsForObject(UObject * Object)
```

Передаёт управление ShowDetailsForObjects с аргументами { Object }. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает ShowDetailsForObjects({ Object })
```

<a id="sym-810034"></a>

## FDisplayClusterOperatorViewModel::ShowDetailsForObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.cpp, строка 32 · function

```
void FDisplayClusterOperatorViewModel::ShowDetailsForObjects(const TArray<UObject * > & Objects)
```

AST · строки 32–58

```
34 Объявляет — bool bDetailObjectsChanged = false;
36 Если (DetailObjects.Num() == Objects.Num())
38   Перебор — for (UObject* NewObject : Objects)
40     Если (NewObject && !DetailObjects.Contains(NewObject))
42       Записывает в bDetailObjectsChanged значение true
43       Выходит из ближайшего цикла или switch — break;
47 Иначе
49   Записывает в bDetailObjectsChanged значение true
52 Если (bDetailObjectsChanged)
54   Вызывает DetailObjects.Empty()
55   Вызывает DetailObjects.Append(Objects)
56   Вызывает DetailObjectsChanged.Broadcast(Objects)
```

<a id="sym-810035"></a>

## FDisplayClusterOperatorViewModel::SelectActors

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.cpp, строка 60 · function

```
void FDisplayClusterOperatorViewModel::SelectActors(const TArray<AActor * > & Actors,bool bShouldSelect)
```

Передаёт управление ActorsSelectedExternally.Broadcast с аргументами Actors, bShouldSelect. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает ActorsSelectedExternally.Broadcast(Actors, bShouldSelect)
```

<a id="sym-810036"></a>

## FDisplayClusterOperatorViewModel::CreateTabManager

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.cpp, строка 65 · function

```
TSharedRef<FTabManager> FDisplayClusterOperatorViewModel::CreateTabManager(const TSharedRef<SDockTab> & MajorTabOwner)
```

AST · строки 65–70

```
67 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(MajorTabOwner)
68 Записывает в WorkspaceItem значение TabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("OperatorMenuGroupName", "In-Camera VFX"))
69 Возвращает TabManager.ToSharedRef()
```

<a id="sym-810037"></a>

## FDisplayClusterOperatorViewModel::ResetTabManager

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.cpp, строка 72 · function

```
void FDisplayClusterOperatorViewModel::ResetTabManager()
```

Передаёт управление TabManager.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает TabManager.Reset()
```

<a id="sym-810038"></a>

## FDisplayClusterOperatorViewModel::~FDisplayClusterOperatorViewModel

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.h, строка 16 · prototype

```
FDisplayClusterOperatorViewModel::~FDisplayClusterOperatorViewModel()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-810039"></a>

## FDisplayClusterOperatorViewModel::HasRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.h, строка 19 · function

```
bool FDisplayClusterOperatorViewModel::HasRootActor(bool bEvenIfPendingKill=false) const
```

Возвращает результат RootActor.IsValid с аргументами bEvenIfPendingKill. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает RootActor.IsValid(bEvenIfPendingKill)
```

<a id="sym-810040"></a>

## FDisplayClusterOperatorViewModel::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.h, строка 20 · prototype

```
ADisplayClusterRootActor * FDisplayClusterOperatorViewModel::GetRootActor(bool bEvenIfPendingKill=false) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810031)

<a id="sym-810041"></a>

## FDisplayClusterOperatorViewModel::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.h, строка 21 · prototype

```
void FDisplayClusterOperatorViewModel::SetRootActor(ADisplayClusterRootActor * InRootActor)
```

[Разбор связанной реализации](symbols-0811.md#sym-810032)

<a id="sym-810042"></a>

## FDisplayClusterOperatorViewModel::OnActiveRootActorChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.h, строка 22 · function

```
FOnActiveRootActorChanged & FDisplayClusterOperatorViewModel::OnActiveRootActorChanged()
```

Границы Ctags · строки 22–22

```
22 Возвращает RootActorChanged
```

<a id="sym-810043"></a>

## FDisplayClusterOperatorViewModel::GetDetailObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.h, строка 23 · function

```
const TArray<TWeakObjectPtr<UObject>> FDisplayClusterOperatorViewModel::GetDetailObjects()
```

AST · строки 23–23

```
23 Возвращает DetailObjects
```

<a id="sym-810044"></a>

## FDisplayClusterOperatorViewModel::ShowDetailsForObject

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.h, строка 24 · prototype

```
void FDisplayClusterOperatorViewModel::ShowDetailsForObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0811.md#sym-810033)

<a id="sym-810045"></a>

## FDisplayClusterOperatorViewModel::ShowDetailsForObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.h, строка 25 · prototype

```
void FDisplayClusterOperatorViewModel::ShowDetailsForObjects(const TArray<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-0811.md#sym-810034)

<a id="sym-810046"></a>

## FDisplayClusterOperatorViewModel::SelectActors

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.h, строка 26 · prototype

```
void FDisplayClusterOperatorViewModel::SelectActors(const TArray<AActor * > & Actors,bool bShouldSelect)
```

[Разбор связанной реализации](symbols-0811.md#sym-810035)

<a id="sym-810047"></a>

## FDisplayClusterOperatorViewModel::OnDetailObjectsChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.h, строка 27 · function

```
FOnDetailObjectsChanged & FDisplayClusterOperatorViewModel::OnDetailObjectsChanged()
```

Границы Ctags · строки 27–27

```
27 Возвращает DetailObjectsChanged
```

<a id="sym-810048"></a>

## FDisplayClusterOperatorViewModel::OnOutlinerSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.h, строка 28 · function

```
FOnOutlinerSelectionChanged & FDisplayClusterOperatorViewModel::OnOutlinerSelectionChanged()
```

Границы Ctags · строки 28–28

```
28 Возвращает OutlinerSelectionChanged
```

<a id="sym-810049"></a>

## FDisplayClusterOperatorViewModel::OnActorsSelectedExternally

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.h, строка 29 · function

```
FOnActorsSelected & FDisplayClusterOperatorViewModel::OnActorsSelectedExternally()
```

Границы Ctags · строки 29–29

```
29 Возвращает ActorsSelectedExternally
```

<a id="sym-810050"></a>

## FDisplayClusterOperatorViewModel::GetTabManager

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.h, строка 30 · function

```
TSharedPtr<FTabManager> FDisplayClusterOperatorViewModel::GetTabManager() const
```

AST · строки 30–30

```
30 Возвращает TabManager
```

<a id="sym-810051"></a>

## FDisplayClusterOperatorViewModel::GetWorkspaceMenuGroup

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.h, строка 32 · function

```
TSharedPtr<FWorkspaceItem> FDisplayClusterOperatorViewModel::GetWorkspaceMenuGroup() const
```

AST · строки 32–32

```
32 Возвращает WorkspaceItem
```

<a id="sym-810052"></a>

## FDisplayClusterOperatorViewModel::CreateTabManager

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.h, строка 35 · prototype

```
TSharedRef<FTabManager> FDisplayClusterOperatorViewModel::CreateTabManager(const TSharedRef<SDockTab> & MajorTabOwner)
```

[Разбор связанной реализации](symbols-0811.md#sym-810036)

<a id="sym-810053"></a>

## FDisplayClusterOperatorViewModel::ResetTabManager

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorViewModel.h, строка 36 · prototype

```
void FDisplayClusterOperatorViewModel::ResetTabManager()
```

[Разбор связанной реализации](symbols-0811.md#sym-810037)

<a id="sym-810054"></a>

## SDisplayClusterOperatorPanel::~SDisplayClusterOperatorPanel

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.cpp, строка 33 · function

```
SDisplayClusterOperatorPanel::~SDisplayClusterOperatorPanel()
```

AST · строки 33–38

```
35 Объявляет — FDisplayClusterOperatorModule& OperatorModule = FModuleManager::GetModuleChecked<FDisplayClusterOperatorModule>(IDisplayClusterOperator::ModuleName);
36 Вызывает OperatorModule.OnAppUnregistered().RemoveAll(this)
37 Вызывает OperatorModule.GetOperatorViewModel()->OnDetailObjectsChanged().Remove(DetailObjectsChangedHandle)
```

<a id="sym-810055"></a>

## SDisplayClusterOperatorPanel::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.cpp, строка 40 · function

```
void SDisplayClusterOperatorPanel::Construct(const FArguments & InArgs,const TSharedRef<FTabManager> & InTabManager,const TSharedPtr<SWindow> & WindowOwner)
```

AST · строки 40–205

```
42 Записывает в CommandList значение MakeShareable(new FUICommandList)
43 Вызывает BindCommands()
45 Записывает в TabManager значение InTabManager
46 Объявляет — const auto& PersistLayout = [](const TSharedRef<FTabManager::FLayout>& LayoutToSave) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, LayoutToSave); };
50 Вызывает TabManager->SetOnPersistLayout(FTabManager::FOnPersistLayout::CreateLambda(PersistLayout))
51 Вызывает TabManager->SetAllowWindowMenuBar(true)
53 Объявляет — const TSharedRef<IDisplayClusterOperatorViewModel> ViewModel = IDisplayClusterOperator::Get().GetOperatorViewModel();
54 Объявляет — const TSharedRef<FWorkspaceItem> AppMenuGroup = ViewModel->GetWorkspaceMenuGroup().ToSharedRef();
56 Вызывает TabManager->RegisterTabSpawner(DetailsTabId, FOnSpawnTab::CreateSP(this, &SDisplayClusterOperatorPanel::SpawnDetailsTab)) .SetDisplayName(LOCTEXT("DetailsTabTitle", "Details")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")) .SetGroup(AppMenuGroup)
61 Вызывает TabManager->RegisterTabSpawner(RootActorPanelId, FOnSpawnTab::CreateSP(this, &SDisplayClusterOperatorPanel::SpawnRootActorPanelTab)) .SetDisplayName(LOCTEXT("RootActorPanelTabTitle", "nDisplay Settings")) .SetIcon(FSlateIcon(FDisplayClusterOperatorStyle::Get().GetStyleSetName(), "RootActorPanel.Icon")) .SetGroup(AppMenuGroup)
68 Объявляет — FDisplayClusterOperatorModule& OperatorModule = FModuleManager::GetModuleChecked<FDisplayClusterOperatorModule>(IDisplayClusterOperator::ModuleName);
69 Вызывает OperatorModule.OnAppUnregistered().AddSP(this, &SDisplayClusterOperatorPanel::OnOperatorAppUnregistered)
70 Перебор — for (const TTuple<FDelegateHandle, IDisplayClusterOperator::FOnGetAppInstance>& RegisteredAppKeyVal : OperatorModule.GetRegisteredApps())
73   Если (RegisteredAppKeyVal.Value.IsBound())
75     Объявляет — TSharedRef<IDisplayClusterOperatorApp> AppInstance = RegisteredAppKeyVal.Value.Execute(ViewModel);
76     Вызывает AppInstances.Add(RegisteredAppKeyVal.Key, AppInstance)
81 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("nDisplayOperatorLayout_v2") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(EOrientation::Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.75f) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->SetExtensionId(PrimaryTabExtensionId) ) ->Split ( FTabManager::NewStack() ->SetExtensionId(AuxilliaryTabExtensionId) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.25f) ->Split ( FTabManager::NewStack() ->AddTab(DetailsTabId, ETabState::OpenedTab) ->AddTab(RootActorPanelId, ETabState::OpenedTab) ->SetForegroundTab(DetailsTabId) ->SetHideTabWell(false) ) ) ) );
125 Записывает в Layout значение FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, Layout)
127 Объявляет — static FName MenuName = "DisplayClusterOperator.MainMenu";
128 Объявляет — const FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
132 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
133 Объявляет — const FName ParentMenuName("MainFrame.MainMenu");
135 Если (!ToolMenus->IsMenuRegistered(MenuName))
137   Вызывает ToolMenus->RegisterMenu(MenuName, ParentMenuName)
141   Объявляет — UToolMenu* SubMenu = ToolMenus->RegisterMenu(*(MenuName.ToString() + TEXT(".File")), *(ParentMenuName.ToString() + TEXT(".File")));
142   Объявляет — const FToolMenuInsert InsertPos(NAME_None, EToolMenuInsertType::First);
143   Объявляет — FToolMenuSection& Section = SubMenu->FindOrAddSection("FileSave");
147   Объявляет — const FLevelEditorCommands& Commands = LevelEditor.GetLevelEditorCommands();
148   Записывает в Section.AddMenuEntry(Commands.Save).InsertPosition значение InsertPos
149   Записывает в Section.AddMenuEntry(Commands.SaveAs).InsertPosition значение InsertPos
152 Операция — ;
154 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
155 Вызывает IDisplayClusterOperator::Get().OnRegisterLayoutExtensions().Broadcast(*LayoutExtender)
156 Вызывает Layout->ProcessExtensions(*LayoutExtender)
158 Записывает в DetailObjectsChangedHandle значение IDisplayClusterOperator::Get().GetOperatorViewModel()->OnDetailObjectsChanged().AddSP(this, &SDisplayClusterOperatorPanel::DisplayObjectsInDetailsPanel)
160 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ToolbarContainer, SBox) ] +SVerticalBox::Slot() .Padding(4.0f, 2.f, 4.f, 2.f) .FillHeight(1.0f) [ TabManager->RestoreFrom(Layout, WindowOwner).ToSharedRef() ] +SVerticalBox::Slot() .Padding(0.0f, 2.0f, 0.0f, 0.0f) .AutoHeight() [ SAssignNew(StatusBar, SDisplayClusterOperatorStatusBar) ] ]
184 Объявляет — TArray<TSharedPtr<FExtender>> MenuExtenders;
185 Объявляет — const TSharedPtr<FExtender> MenuExtender = IDisplayClusterOperator::Get().GetOperatorMenuExtensibilityManager()->GetAllExtenders();
187 Вызывает CommandList->Append(LevelEditor.GetGlobalLevelEditorActions())
188 Объявляет — FToolMenuContext ToolMenuContext(CommandList, MenuExtender);
190 Объявляет — const IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
191 Вызывает MainFrameModule.MakeMainMenu(TabManager, MenuName, ToolMenuContext)
194 Объявляет — FDisplayClusterOperatorStatusBarExtender StatusBarExtender;
195 Вызывает IDisplayClusterOperator::Get().OnRegisterStatusBarExtensions().Broadcast(StatusBarExtender)
196 Вызывает StatusBarExtender.RegisterExtensions(StatusBar.ToSharedRef())
198 Если (ToolbarContainer.IsValid())
201   Вызывает ToolbarContainer->SetContent( SAssignNew(Toolbar, SDisplayClusterOperatorToolbar) .CommandList(CommandList))
```

<a id="sym-810056"></a>

## SDisplayClusterOperatorPanel::Construct::__anonb02a31310102

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.cpp, строка 47 · function

```
SDisplayClusterOperatorPanel::Construct::__anonb02a31310102(const TSharedRef<FTabManager::FLayout>& LayoutToSave)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — []
48 Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, LayoutToSave)
```

<a id="sym-810057"></a>

## SDisplayClusterOperatorPanel::OnKeyDown

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.cpp, строка 207 · function

```
FReply SDisplayClusterOperatorPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 207–215

```
209 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
211   Возвращает FReply::Handled()
214 Возвращает FReply::Unhandled()
```

<a id="sym-810058"></a>

## SDisplayClusterOperatorPanel::ToggleDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.cpp, строка 217 · function

```
void SDisplayClusterOperatorPanel::ToggleDrawer(const FName DrawerId)
```

AST · строки 217–240

```
219 Если (StatusBar.IsValid())
221   Объявляет — bool bWasDismissed = false;
223   Если (StatusBar->IsDrawerOpened(DrawerId))
225     Вызывает StatusBar->DismissDrawer(nullptr)
226     Записывает в bWasDismissed значение true
229   Если (!bWasDismissed)
231     Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateLambda([this, DrawerId]() { if (StatusBar.IsValid()) { StatusBar->OpenDrawer(DrawerId); } }))
```

<a id="sym-810059"></a>

## SDisplayClusterOperatorPanel::ToggleDrawer::__anonb02a31310202

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.cpp, строка 232 · function

```
SDisplayClusterOperatorPanel::ToggleDrawer::__anonb02a31310202()
```

Лямбда AST · строки 232–237

```
231 Захват лямбды — [this, DrawerId]
233 Если (StatusBar.IsValid())
235   Вызывает StatusBar->OpenDrawer(DrawerId)
```

<a id="sym-810060"></a>

## SDisplayClusterOperatorPanel::ForceDismissDrawers

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.cpp, строка 242 · function

```
void SDisplayClusterOperatorPanel::ForceDismissDrawers()
```

AST · строки 242–248

```
244 Если (StatusBar.IsValid())
246   Вызывает StatusBar->DismissDrawer(nullptr)
```

<a id="sym-810061"></a>

## SDisplayClusterOperatorPanel::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.cpp, строка 250 · function

```
void SDisplayClusterOperatorPanel::BindCommands()
```

AST · строки 250–256

```
252 Если (CommandList.IsValid())
254   Вызывает IDisplayClusterOperator::Get().OnAppendOperatorPanelCommands().Broadcast(CommandList.ToSharedRef())
```

<a id="sym-810062"></a>

## SDisplayClusterOperatorPanel::SpawnDetailsTab

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.cpp, строка 258 · function

```
TSharedRef<SDockTab> SDisplayClusterOperatorPanel::SpawnDetailsTab(const FSpawnTabArgs & Args)
```

AST · строки 258–268

```
260 Вызывает SAssignNew(DetailsView, SKismetInspector) .HideNameArea(true)
263 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ DetailsView.ToSharedRef() ]
```

<a id="sym-810063"></a>

## SDisplayClusterOperatorPanel::SpawnRootActorPanelTab

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.cpp, строка 270 · function

```
TSharedRef<SDockTab> SDisplayClusterOperatorPanel::SpawnRootActorPanelTab(const FSpawnTabArgs & Args)
```

AST · строки 270–279

```
272 Вызывает SAssignNew(RootActorPanel, SDisplayClusterOperatorRootActorPanel, TabManager, RootActorPanelId)
274 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ RootActorPanel.ToSharedRef() ]
```

<a id="sym-810064"></a>

## SDisplayClusterOperatorPanel::DisplayObjectsInDetailsPanel

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.cpp, строка 281 · function

```
void SDisplayClusterOperatorPanel::DisplayObjectsInDetailsPanel(const TArray<UObject * > & Objects)
```

AST · строки 281–289

```
283 Если (DetailsView.IsValid())
285   Объявляет — SKismetInspector::FShowDetailsOptions Options;
286   Записывает в Options.bShowComponents значение false
287   Вызывает DetailsView->ShowDetailsForObjects(Objects, MoveTemp(Options))
```

<a id="sym-810065"></a>

## SDisplayClusterOperatorPanel::OnOperatorAppUnregistered

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.cpp, строка 291 · function

```
void SDisplayClusterOperatorPanel::OnOperatorAppUnregistered(const FDelegateHandle & InHandle)
```

Передаёт управление AppInstances.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 291–294

```
293 Вызывает AppInstances.Remove(InHandle)
```

<a id="sym-810066"></a>

## SDisplayClusterOperatorPanel::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.h, строка 38 · function

```
SDisplayClusterOperatorPanel::SLATE_BEGIN_ARGS(SDisplayClusterOperatorPanel)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-810067"></a>

## SDisplayClusterOperatorPanel::~SDisplayClusterOperatorPanel

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.h, строка 41 · prototype

```
SLATE_END_ARGS () SDisplayClusterOperatorPanel::~SDisplayClusterOperatorPanel()
```

Реализация для этой записи пока не установлена.

<a id="sym-810068"></a>

## SDisplayClusterOperatorPanel::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.h, строка 43 · prototype

```
void SDisplayClusterOperatorPanel::Construct(const FArguments & InArgs,const TSharedRef<FTabManager> & InTabManager,const TSharedPtr<SWindow> & WindowOwner)
```

[Разбор связанной реализации](symbols-0811.md#sym-810055)

<a id="sym-810069"></a>

## SDisplayClusterOperatorPanel::OnKeyDown

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.h, строка 46 · prototype

```
FReply SDisplayClusterOperatorPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0811.md#sym-810057)

Комментарий исходника

```
~ SWidget interface
```

<a id="sym-810070"></a>

## SDisplayClusterOperatorPanel::ToggleDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.h, строка 50 · prototype

```
void SDisplayClusterOperatorPanel::ToggleDrawer(const FName DrawerId)
```

[Разбор связанной реализации](symbols-0811.md#sym-810058)

Комментарий исходника

```
Toggles the state of a drawer with the specified ID, closing the drawer if it is open, and opening the drawer if it is closed
```

<a id="sym-810071"></a>

## SDisplayClusterOperatorPanel::ForceDismissDrawers

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.h, строка 53 · prototype

```
void SDisplayClusterOperatorPanel::ForceDismissDrawers()
```

[Разбор связанной реализации](symbols-0811.md#sym-810060)

Комментарий исходника

```
Forces the operator panel to dismiss any open drawers
```

<a id="sym-810072"></a>

## SDisplayClusterOperatorPanel::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.h, строка 57 · prototype

```
void SDisplayClusterOperatorPanel::BindCommands()
```

[Разбор связанной реализации](symbols-0811.md#sym-810061)

Комментарий исходника

```
Binds any commands to the operator panel's command list, as well as allowing any external modules to register their own commands
```

<a id="sym-810073"></a>

## SDisplayClusterOperatorPanel::SpawnDetailsTab

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.h, строка 60 · prototype

```
TSharedRef<SDockTab> SDisplayClusterOperatorPanel::SpawnDetailsTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0811.md#sym-810062)

Комментарий исходника

```
Creates a tab with the details panel in it
```

<a id="sym-810074"></a>

## SDisplayClusterOperatorPanel::SpawnRootActorPanelTab

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.h, строка 63 · prototype

```
TSharedRef<SDockTab> SDisplayClusterOperatorPanel::SpawnRootActorPanelTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0811.md#sym-810063)

Комментарий исходника

```
Creates a tab with the root actor properties panel in it
```

<a id="sym-810075"></a>

## SDisplayClusterOperatorPanel::DisplayObjectsInDetailsPanel

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.h, строка 66 · prototype

```
void SDisplayClusterOperatorPanel::DisplayObjectsInDetailsPanel(const TArray<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-0811.md#sym-810064)

Комментарий исходника

```
Raised when something wants to display a list of objects in the operator's details panel
```

<a id="sym-810076"></a>

## SDisplayClusterOperatorPanel::OnOperatorAppUnregistered

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorPanel.h, строка 69 · prototype

```
void SDisplayClusterOperatorPanel::OnOperatorAppUnregistered(const FDelegateHandle & InHandle)
```

[Разбор связанной реализации](symbols-0811.md#sym-810065)

Комментарий исходника

```
Called when app is unregistered
```

<a id="sym-810077"></a>

## UE::DisplayClusterOperatorRootActorPanel::SWarningLabel::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 27 · function

```
UE::DisplayClusterOperatorRootActorPanel::SWarningLabel::SLATE_BEGIN_ARGS(SWarningLabel)
```

AST · строки 27–30

```
28 Инициализирует — : _WarningText() , _OnHyperlinkClicked()
30 Пустое тело функции.
```

<a id="sym-810078"></a>

## UE::DisplayClusterOperatorRootActorPanel::SWarningLabel::SLATE_ATTRIBUTE

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 33 · function

```
UE::DisplayClusterOperatorRootActorPanel::SWarningLabel::SLATE_ATTRIBUTE(FText,WarningText)
```

Границы Ctags · строки 33–72

```
43 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Warning")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2) [ SNew(SRichTextBlock) .DecoratorStyleSet(&FAppStyle::Get()) .Justification(ETextJustify::Left) .TextStyle(FAppStyle::Get(), "DetailsView.BPMessageTextStyle") .Text(InArgs._WarningText) .AutoWrapText(true) + SRichTextBlock::HyperlinkDecorator(TEXT("HyperlinkDecorator"), InArgs._OnHyperlinkClicked) ] ] ]
```

<a id="sym-810079"></a>

## SDisplayClusterOperatorRootActorPanel::~SDisplayClusterOperatorRootActorPanel

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 76 · function

```
SDisplayClusterOperatorRootActorPanel::~SDisplayClusterOperatorRootActorPanel()
```

AST · строки 76–94

```
78 Если (GEditor)
80   Вызывает GEditor->UnregisterForUndo(this)
83 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
85 Если (FLevelEditorModule* LevelEditor = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
87   Вызывает LevelEditor->OnComponentsEdited().RemoveAll(this)
90 Если (OperatorViewModel.IsValid())
92   Вызывает OperatorViewModel->OnActiveRootActorChanged().RemoveAll(this)
```

<a id="sym-810080"></a>

## SDisplayClusterOperatorRootActorPanel::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 96 · function

```
void SDisplayClusterOperatorRootActorPanel::Construct(const FArguments & InArgs,TSharedPtr<FTabManager> InTabManager,const FName & TabIdentifier)
```

AST · строки 96–227

```
98 Вызывает GEditor->RegisterForUndo(this)
100 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &SDisplayClusterOperatorRootActorPanel::OnObjectsReplaced)
102 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
103 Вызывает LevelEditor.OnComponentsEdited().AddSP(this, &SDisplayClusterOperatorRootActorPanel::OnComponentsEdited)
105 Записывает в OperatorViewModel значение IDisplayClusterOperator::Get().GetOperatorViewModel()
106 Вызывает OperatorViewModel->OnActiveRootActorChanged().AddSP(this, &SDisplayClusterOperatorRootActorPanel::OnRootActorChanged)
108 Объявляет — FDetailsViewArgs DetailsViewArgs;
109 Записывает в DetailsViewArgs.bUpdatesFromSelection значение true
110 Записывает в DetailsViewArgs.bLockable значение true
111 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение true
112 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ObjectsUseNameArea | FDetailsViewArgs::ComponentsAndActorsUseNameArea
113 Записывает в DetailsViewArgs.NotifyHook значение GUnrealEd
114 Записывает в DetailsViewArgs.ViewIdentifier значение TabIdentifier
115 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение true
116 Записывает в DetailsViewArgs.bCustomFilterAreaLocation значение true
117 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
118 Записывает в DetailsViewArgs.HostTabManager значение InTabManager
119 Записывает в DetailsViewArgs.bShowSectionSelector значение true
121 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
122 Записывает в DetailsView значение PropertyEditor.CreateDetailView(DetailsViewArgs)
124 Вызывает DetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateSP(this, &SDisplayClusterOperatorRootActorPanel::IsPropertyVisible))
125 Вызывает DetailsView->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateSP(this, &SDisplayClusterOperatorRootActorPanel::IsPropertyReadOnly))
126 Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &SDisplayClusterOperatorRootActorPanel::IsPropertyEditingEnabled))
128 Вызывает FModuleManager::LoadModuleChecked<FSubobjectEditorModule>("SubobjectEditor")
130 Записывает в SubobjectEditor значение SNew(SSubobjectInstanceEditor) .ObjectContext(this, &SDisplayClusterOperatorRootActorPanel::GetRootActorContextObject) .AllowEditing(this, &SDisplayClusterOperatorRootActorPanel::CanEditRootActorComponents) .OnSelectionUpdated(this, &SDisplayClusterOperatorRootActorPanel::OnSelectedSubobjectsChanged)
135 Объявляет — TSharedRef<SWidget> SubobjectButtonsBox = SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SubobjectEditor->GetToolButtonsBox().ToSharedRef() ];
143 Вызывает DetailsView->SetNameAreaCustomContent(SubobjectButtonsBox)
145 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(10.f, 4.f, 0.f, 0.f) .AutoHeight() [ DetailsView->GetNameAreaWidget().ToSharedRef() ] +SVerticalBox::Slot() [ SNew(SSplitter) .MinimumSlotHeight(80.0f) .Orientation(Orient_Vertical) .Style(FAppStyle::Get(), "SplitterDark") .PhysicalSplitterHandleSize(2.0f) +SSplitter::Slot() .Value(0.2f) [ SNew(SBox) .Padding(FMargin(2.0f, 0.0f, 2.0f, 0.0f)) .Visibility(this, &SDisplayClusterOperatorRootActorPanel::GetSubobjectEditorVisibility) [ SubobjectEditor.ToSharedRef() ] ] +SSplitter::Slot() [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() .Padding( FMargin(0,0,0,1) ) [ SNew(UE::DisplayClusterOperatorRootActorPanel::SWarningLabel) .Visibility(this, &SDisplayClusterOperatorRootActorPanel::GetUCSComponentWarningVisibility) .WarningText(LOCTEXT("BlueprintUCSComponentWarning", "Components created by the User Construction Script can only be edited in the <a id=\"HyperlinkDecorator\" style=\"DetailsView.BPMessageHyperlinkStyle\">Blueprint</>")) .OnHyperlinkClicked(this, &SDisplayClusterOperatorRootActorPanel::OnComponentBlueprintHyperlinkClicked) ] +SVerticalBox::Slot() .AutoHeight() .Padding( FMargin(0,0,0,1) ) [ SNew(UE::DisplayClusterOperatorRootActorPanel::SWarningLabel) .Visibility(this, &SDisplayClusterOperatorRootActorPanel::GetInheritedComponentWarningVisibility) .WarningText(LOCTEXT("BlueprintUneditableInheritedComponentWarning", "Components flagged as not editable when inherited must be edited in the <a id=\"HyperlinkDecorator\" style=\"DetailsView.BPMessageHyperlinkStyle\">Blueprint</>")) .OnHyperlinkClicked(this, &SDisplayClusterOperatorRootActorPanel::OnComponentBlueprintHyperlinkClicked) ] +SVerticalBox::Slot() .AutoHeight() .Padding( FMargin(0,0,0,1) ) [ SNew(UE::DisplayClusterOperatorRootActorPanel::SWarningLabel) .Visibility(this, &SDisplayClusterOperatorRootActorPanel::GetNativeComponentWarningVisibility) .WarningText(LOCTEXT("UneditableNativeComponentWarning", "Native components are editable when declared as a FProperty in <a id=\"HyperlinkDecorator\" style=\"DetailsView.BPMessageHyperlinkStyle\">C++</>")) .OnHyperlinkClicked(this, &SDisplayClusterOperatorRootActorPanel::OnComponentBlueprintHyperlinkClicked) ] + SVerticalBox::Slot() .AutoHeight() [ DetailsView->GetFilterAreaWidget().ToSharedRef() ] + SVerticalBox::Slot() [ DetailsView.ToSharedRef() ] ] ] ]
218 Если (OperatorViewModel->GetRootActor())
220   Вызывает DetailsView->SetObject(OperatorViewModel->GetRootActor())
222 Иначе
225   Вызывает DetailsView->SetObjects(TArray<UObject*>())
```

<a id="sym-810081"></a>

## SDisplayClusterOperatorRootActorPanel::PostUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 229 · function

```
void SDisplayClusterOperatorRootActorPanel::PostUndo(bool bSuccess)
```

AST · строки 229–256

```
231 Если (SubobjectEditor.IsValid())
233   Вызывает SubobjectEditor->UpdateTree()
236 Если (DetailsView.IsValid())
241   Если (!DetailsView->GetSelectedObjects().Num())
245     Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedSubobjects = SubobjectEditor->GetSelectedNodes();
246     Если (SelectedSubobjects.Num())
248       Вызывает OnSelectedSubobjectsChanged(SubobjectEditor->GetSelectedNodes())
250     Иначе
250       Если (OperatorViewModel->GetRootActor())
252         Вызывает DetailsView->SetObject(OperatorViewModel->GetRootActor())
```

<a id="sym-810082"></a>

## SDisplayClusterOperatorRootActorPanel::PostRedo

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 258 · function

```
void SDisplayClusterOperatorRootActorPanel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает PostUndo(bSuccess)
```

<a id="sym-810083"></a>

## SDisplayClusterOperatorRootActorPanel::GetRootActorContextObject

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 263 · function

```
UObject * SDisplayClusterOperatorRootActorPanel::GetRootActorContextObject() const
```

AST · строки 263–271

```
265 Если (OperatorViewModel.IsValid())
267   Возвращает OperatorViewModel->GetRootActor()
270 Возвращает nullptr
```

<a id="sym-810084"></a>

## SDisplayClusterOperatorRootActorPanel::GetSubobjectEditorVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 273 · function

```
EVisibility SDisplayClusterOperatorRootActorPanel::GetSubobjectEditorVisibility() const
```

AST · строки 273–276

```
275 Возвращает OperatorViewModel->HasRootActor() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-810085"></a>

## SDisplayClusterOperatorRootActorPanel::CanEditRootActorComponents

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 278 · function

```
bool SDisplayClusterOperatorRootActorPanel::CanEditRootActorComponents() const
```

Результат определяет оператор == для левого операнда GEditor->PlayWorld и правого операнда nullptr.

AST · строки 278–281

```
280 Возвращает GEditor->PlayWorld == nullptr
```

<a id="sym-810086"></a>

## SDisplayClusterOperatorRootActorPanel::IsPropertyVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 283 · function

```
bool SDisplayClusterOperatorRootActorPanel::IsPropertyVisible(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 283–291

```
285 Если (PropertyAndParent.Property.HasAllPropertyFlags(CPF_DisableEditOnInstance))
287   Возвращает false
290 Возвращает true
```

<a id="sym-810087"></a>

## SDisplayClusterOperatorRootActorPanel::IsPropertyReadOnly

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 293 · function

```
bool SDisplayClusterOperatorRootActorPanel::IsPropertyReadOnly(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 293–312

```
295 Объявляет — bool bIsReadOnly = false;
296 Перебор — for (const FSubobjectEditorTreeNodePtrType& Node : SubobjectEditor->GetSelectedNodes())
298   Объявляет — const UActorComponent* Component = Node->GetComponentTemplate();
299   Если (Component && Component->CreationMethod == EComponentCreationMethod::SimpleConstructionScript)
301     Объявляет — TSet<const FProperty*> UCSModifiedProperties;
302     Вызывает Component->GetUCSModifiedProperties(UCSModifiedProperties)
303     Если (UCSModifiedProperties.Contains(&PropertyAndParent.Property) || (PropertyAndParent.ParentProperties.Num() > 0 && UCSModifiedProperties.Contains(PropertyAndParent.ParentProperties[0])))
306       Записывает в bIsReadOnly значение true
307       Выходит из ближайшего цикла или switch — break;
311 Возвращает bIsReadOnly
```

<a id="sym-810088"></a>

## SDisplayClusterOperatorRootActorPanel::IsPropertyEditingEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 314 · function

```
bool SDisplayClusterOperatorRootActorPanel::IsPropertyEditingEnabled() const
```

AST · строки 314–335

```
316 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
317 Если (!LevelEditor.AreObjectsEditable(DetailsView->GetSelectedObjects()))
319   Возвращает false
322 Объявляет — bool bIsEditable = true;
323 Перебор — for (const FSubobjectEditorTreeNodePtrType& Node : SubobjectEditor->GetSelectedNodes())
325   Если (const FSubobjectData* Data = Node->GetDataSource())
327     Записывает в bIsEditable значение Data->CanEdit()
328     Если (!bIsEditable)
330       Выходит из ближайшего цикла или switch — break;
334 Возвращает bIsEditable
```

<a id="sym-810089"></a>

## SDisplayClusterOperatorRootActorPanel::IsBlueprintNotEditable

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 337 · function

```
bool SDisplayClusterOperatorRootActorPanel::IsBlueprintNotEditable(const UActorComponent * Component) const
```

AST · строки 337–359

```
340 Объявляет — UActorComponent* Archetype = CastChecked<UActorComponent>(Component->GetArchetype());
341 Цикл с условием — while (Archetype)
343   Если (Archetype->GetOuter()->IsA<UBlueprintGeneratedClass>() || Archetype->GetOuter()->GetClass()->HasAllClassFlags(CLASS_CompiledFromBlueprint))
345     Если (!Archetype->bEditableWhenInherited)
347       Возвращает true
350     Записывает в Archetype значение CastChecked<UActorComponent>(Archetype->GetArchetype())
352   Иначе
354     Записывает в Archetype значение nullptr
358 Возвращает false
```

<a id="sym-810090"></a>

## SDisplayClusterOperatorRootActorPanel::GetUCSComponentWarningVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 361 · function

```
EVisibility SDisplayClusterOperatorRootActorPanel::GetUCSComponentWarningVisibility() const
```

AST · строки 361–384

```
363 Объявляет — bool bIsUneditableBlueprintComponent = false;
366 Перебор — for (const FSubobjectEditorTreeNodePtrType& Node : SubobjectEditor->GetSelectedNodes())
368   Если (const FSubobjectData* Data = Node->GetDataSource())
370     Если (!Data->IsNativeComponent())
372       Объявляет — const UActorComponent* Component = Data->GetComponentTemplate();
373       Записывает в bIsUneditableBlueprintComponent значение Component ? Component->CreationMethod == EComponentCreationMethod::UserConstructionScript : false
374       Если (bIsUneditableBlueprintComponent)
376         Выходит из ближайшего цикла или switch — break;
383 Возвращает bIsUneditableBlueprintComponent ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-810091"></a>

## SDisplayClusterOperatorRootActorPanel::GetInheritedComponentWarningVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 386 · function

```
EVisibility SDisplayClusterOperatorRootActorPanel::GetInheritedComponentWarningVisibility() const
```

AST · строки 386–415

```
388 Объявляет — bool bIsUneditableBlueprintComponent = false;
391 Перебор — for (const FSubobjectEditorTreeNodePtrType& Node : SubobjectEditor->GetSelectedNodes())
393   Если (const FSubobjectData* Data = Node->GetDataSource())
395     Если (!Data->IsNativeComponent())
397       Если (const UActorComponent* Component = Data->GetComponentTemplate())
399         Если (!Component->IsEditableWhenInherited() && Component->CreationMethod == EComponentCreationMethod::SimpleConstructionScript)
401           Записывает в bIsUneditableBlueprintComponent значение true
402           Выходит из ближайшего цикла или switch — break;
406     Иначе
406       Если (!Data->CanEdit() && IsBlueprintNotEditable(Data->GetComponentTemplate()))
408         Записывает в bIsUneditableBlueprintComponent значение true
409         Выходит из ближайшего цикла или switch — break;
414 Возвращает bIsUneditableBlueprintComponent ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-810092"></a>

## SDisplayClusterOperatorRootActorPanel::GetNativeComponentWarningVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 417 · function

```
EVisibility SDisplayClusterOperatorRootActorPanel::GetNativeComponentWarningVisibility() const
```

AST · строки 417–435

```
419 Объявляет — bool bIsUneditableNative = false;
420 Перебор — for (const FSubobjectEditorTreeNodePtrType& Node : SubobjectEditor->GetSelectedNodes())
422   Если (const FSubobjectData* Data = Node->GetDataSource())
425     Если (Data->IsNativeComponent() && !Data->CanEdit() && !IsBlueprintNotEditable(Data->GetComponentTemplate()))
427       Записывает в bIsUneditableNative значение true
428       Выходит из ближайшего цикла или switch — break;
434 Возвращает bIsUneditableNative ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-810093"></a>

## SDisplayClusterOperatorRootActorPanel::OnComponentBlueprintHyperlinkClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 437 · function

```
void SDisplayClusterOperatorRootActorPanel::OnComponentBlueprintHyperlinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 437–445

```
439 Объявляет — UBlueprint* Blueprint = SubobjectEditor->GetBlueprint();
440 Если (Blueprint)
443   Вызывает GEditor->EditObject(Blueprint)
```

<a id="sym-810094"></a>

## SDisplayClusterOperatorRootActorPanel::OnRootActorChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 447 · function

```
void SDisplayClusterOperatorRootActorPanel::OnRootActorChanged(ADisplayClusterRootActor * RootActor)
```

AST · строки 447–466

```
449 Если (DetailsView.IsValid())
451   Если (RootActor)
453     Вызывает DetailsView->SetObject(RootActor)
455   Иначе
458     Вызывает DetailsView->SetObjects(TArray<UObject*>())
462 Если (SubobjectEditor.IsValid())
464   Вызывает SubobjectEditor->UpdateTree()
```

<a id="sym-810095"></a>

## SDisplayClusterOperatorRootActorPanel::OnSelectedSubobjectsChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 468 · function

```
void SDisplayClusterOperatorRootActorPanel::OnSelectedSubobjectsChanged(const TArray<TSharedPtr<FSubobjectEditorTreeNode>> & SelectedNodes)
```

AST · строки 468–517

```
470 Если (SelectedNodes.Num() == 0)
472   Завершает вызов без значения
475 Если (!DetailsView->IsLocked())
477   Объявляет — auto IsRootActor = [](const FSubobjectEditorTreeNodePtrType& Node) { if (Node.IsValid()) { if (FSubobjectData* Data = Node->GetDataSource()) { return Data->IsRootActor(); } } return false; };
490   Если (SelectedNodes.ContainsByPredicate(IsRootActor))
492     Вызывает DetailsView->SetObject(OperatorViewModel->GetRootActor())
494   Иначе
496     Объявляет — TArray<UObject*> Components;
497     Перебор — for (const FSubobjectEditorTreeNodePtrType& Node : SelectedNodes)
499       Если (Node.IsValid())
501         Если (FSubobjectData* Data = Node->GetDataSource())
503           Если (Data->IsComponent())
505             Если (const UActorComponent* Component = Data->FindComponentInstanceInActor(OperatorViewModel->GetRootActor()))
507               Вызывает Components.Add(const_cast<UActorComponent*>(Component))
514     Вызывает DetailsView->SetObjects(Components)
```

<a id="sym-810096"></a>

## SDisplayClusterOperatorRootActorPanel::OnSelectedSubobjectsChanged::__anonfd2896ce0102

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 478 · function

```
SDisplayClusterOperatorRootActorPanel::OnSelectedSubobjectsChanged::__anonfd2896ce0102(const FSubobjectEditorTreeNodePtrType& Node)
```

Лямбда AST · строки 478–488

```
477 Захват лямбды — []
479 Если (Node.IsValid())
481   Если (FSubobjectData* Data = Node->GetDataSource())
483     Возвращает Data->IsRootActor()
487 Возвращает false
```

<a id="sym-810097"></a>

## SDisplayClusterOperatorRootActorPanel::OnComponentsEdited

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 519 · function

```
void SDisplayClusterOperatorRootActorPanel::OnComponentsEdited()
```

AST · строки 519–523

```
521 Вызывает SubobjectEditor->UpdateTree()
522 Вызывает DetailsView->ForceRefresh()
```

<a id="sym-810098"></a>

## SDisplayClusterOperatorRootActorPanel::OnObjectsReplaced

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.cpp, строка 525 · function

```
void SDisplayClusterOperatorRootActorPanel::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementObjects)
```

Передаёт управление SubobjectEditor->UpdateTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 525–528

```
527 Вызывает SubobjectEditor->UpdateTree()
```

<a id="sym-810099"></a>

## SDisplayClusterOperatorRootActorPanel::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 27 · function

```
SDisplayClusterOperatorRootActorPanel::SLATE_BEGIN_ARGS(SDisplayClusterOperatorRootActorPanel)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-810100"></a>

## SDisplayClusterOperatorRootActorPanel::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 28 · prototype

```
SDisplayClusterOperatorRootActorPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-810101"></a>

## SDisplayClusterOperatorRootActorPanel::PostUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 34 · prototype

```
void SDisplayClusterOperatorRootActorPanel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0811.md#sym-810081)

Комментарий исходника

```
~ FEditorUndoClient Interface
```

<a id="sym-810102"></a>

## SDisplayClusterOperatorRootActorPanel::PostRedo

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 35 · prototype

```
void SDisplayClusterOperatorRootActorPanel::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0811.md#sym-810082)

<a id="sym-810103"></a>

## SDisplayClusterOperatorRootActorPanel::GetRootActorContextObject

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 39 · prototype

```
UObject * SDisplayClusterOperatorRootActorPanel::GetRootActorContextObject() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810083)

Комментарий исходника

```
Gets the root actor displayed by the subobject editor and the details panel
```

<a id="sym-810104"></a>

## SDisplayClusterOperatorRootActorPanel::GetSubobjectEditorVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 42 · prototype

```
EVisibility SDisplayClusterOperatorRootActorPanel::GetSubobjectEditorVisibility() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810084)

Комментарий исходника

```
Gets the visibility of the subobject editor
```

<a id="sym-810105"></a>

## SDisplayClusterOperatorRootActorPanel::CanEditRootActorComponents

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 45 · prototype

```
bool SDisplayClusterOperatorRootActorPanel::CanEditRootActorComponents() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810085)

Комментарий исходника

```
Gets whether the root actor's components can be edited
```

<a id="sym-810106"></a>

## SDisplayClusterOperatorRootActorPanel::IsPropertyVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 48 · prototype

```
bool SDisplayClusterOperatorRootActorPanel::IsPropertyVisible(const FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810086)

Комментарий исходника

```
Determines if a property is visible or not
```

<a id="sym-810107"></a>

## SDisplayClusterOperatorRootActorPanel::IsPropertyReadOnly

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 51 · prototype

```
bool SDisplayClusterOperatorRootActorPanel::IsPropertyReadOnly(const FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810087)

Комментарий исходника

```
Determines if a property is read only or not
```

<a id="sym-810108"></a>

## SDisplayClusterOperatorRootActorPanel::IsPropertyEditingEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 54 · prototype

```
bool SDisplayClusterOperatorRootActorPanel::IsPropertyEditingEnabled() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810088)

Комментарий исходника

```
Determines if property editing is enabled or not
```

<a id="sym-810109"></a>

## SDisplayClusterOperatorRootActorPanel::IsBlueprintNotEditable

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 57 · prototype

```
bool SDisplayClusterOperatorRootActorPanel::IsBlueprintNotEditable(const UActorComponent * Component) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810089)

Комментарий исходника

```
Determines if the component is set as not editable through its blueprint
```

<a id="sym-810110"></a>

## SDisplayClusterOperatorRootActorPanel::GetUCSComponentWarningVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 60 · prototype

```
EVisibility SDisplayClusterOperatorRootActorPanel::GetUCSComponentWarningVisibility() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810090)

Комментарий исходника

```
Gets the visibility of the warning label for user compile script generated components
```

<a id="sym-810111"></a>

## SDisplayClusterOperatorRootActorPanel::GetInheritedComponentWarningVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 63 · prototype

```
EVisibility SDisplayClusterOperatorRootActorPanel::GetInheritedComponentWarningVisibility() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810091)

Комментарий исходника

```
Gets the visibility of the warning label for inherited blueprint components
```

<a id="sym-810112"></a>

## SDisplayClusterOperatorRootActorPanel::GetNativeComponentWarningVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 66 · prototype

```
EVisibility SDisplayClusterOperatorRootActorPanel::GetNativeComponentWarningVisibility() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810092)

Комментарий исходника

```
Gets the visibility of the warning label for native components
```

<a id="sym-810113"></a>

## SDisplayClusterOperatorRootActorPanel::OnComponentBlueprintHyperlinkClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 69 · prototype

```
void SDisplayClusterOperatorRootActorPanel::OnComponentBlueprintHyperlinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

[Разбор связанной реализации](symbols-0811.md#sym-810093)

Комментарий исходника

```
Raised when a hyperlink is clicked in the warning labels for components
```

<a id="sym-810114"></a>

## SDisplayClusterOperatorRootActorPanel::OnRootActorChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 72 · prototype

```
void SDisplayClusterOperatorRootActorPanel::OnRootActorChanged(ADisplayClusterRootActor * RootActor)
```

[Разбор связанной реализации](symbols-0811.md#sym-810094)

Комментарий исходника

```
Raised when the operator panel's active root actor has been changed
```

<a id="sym-810115"></a>

## SDisplayClusterOperatorRootActorPanel::OnSelectedSubobjectsChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 75 · prototype

```
void SDisplayClusterOperatorRootActorPanel::OnSelectedSubobjectsChanged(const TArray<TSharedPtr<FSubobjectEditorTreeNode>> & SelectedNodes)
```

[Разбор связанной реализации](symbols-0811.md#sym-810095)

Комментарий исходника

```
Raised when the selection in the subobject editor is changed
```

<a id="sym-810116"></a>

## SDisplayClusterOperatorRootActorPanel::OnComponentsEdited

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 78 · prototype

```
void SDisplayClusterOperatorRootActorPanel::OnComponentsEdited()
```

[Разбор связанной реализации](symbols-0811.md#sym-810097)

Комментарий исходника

```
Raised by the level editor when any components in the world have been edited
```

<a id="sym-810117"></a>

## SDisplayClusterOperatorRootActorPanel::OnObjectsReplaced

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorRootActorPanel.h, строка 81 · prototype

```
void SDisplayClusterOperatorRootActorPanel::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementObjects)
```

[Разбор связанной реализации](symbols-0811.md#sym-810098)

Комментарий исходника

```
Raised when any objects in the editor are being destroyed and replaced with new instances
```

<a id="sym-810118"></a>

## SDisplayClusterOperatorStatusBar::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorStatusBar.cpp, строка 11 · function

```
void SDisplayClusterOperatorStatusBar::Construct(const FArguments & InArgs)
```

AST · строки 11–21

```
13 Операция — ChildSlot [ SNew(SBox) .HeightOverride(FAppStyle::Get().GetFloat("StatusBar.Height")) [ SAssignNew(WidgetDrawer, SWidgetDrawer, StatusBarId) ] ]
```

<a id="sym-810119"></a>

## SDisplayClusterOperatorStatusBar::RegisterDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorStatusBar.cpp, строка 23 · function

```
void SDisplayClusterOperatorStatusBar::RegisterDrawer(FWidgetDrawerConfig && Drawer,int32 SlotIndex)
```

AST · строки 23–26

```
25 Вызывает WidgetDrawer->RegisterDrawer(MoveTemp(Drawer), SlotIndex)
```

<a id="sym-810120"></a>

## SDisplayClusterOperatorStatusBar::IsDrawerOpened

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorStatusBar.cpp, строка 28 · function

```
bool SDisplayClusterOperatorStatusBar::IsDrawerOpened(const FName DrawerId) const
```

Возвращает результат WidgetDrawer->IsDrawerOpened с аргументами DrawerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает WidgetDrawer->IsDrawerOpened(DrawerId)
```

<a id="sym-810121"></a>

## SDisplayClusterOperatorStatusBar::OpenDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorStatusBar.cpp, строка 33 · function

```
void SDisplayClusterOperatorStatusBar::OpenDrawer(const FName DrawerId)
```

Передаёт управление WidgetDrawer->OpenDrawer с аргументами DrawerId. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает WidgetDrawer->OpenDrawer(DrawerId)
```

<a id="sym-810122"></a>

## SDisplayClusterOperatorStatusBar::DismissDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorStatusBar.cpp, строка 38 · function

```
bool SDisplayClusterOperatorStatusBar::DismissDrawer(const TSharedPtr<SWidget> & NewlyFocusedWidget)
```

Возвращает результат WidgetDrawer->DismissDrawer с аргументами NewlyFocusedWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает WidgetDrawer->DismissDrawer(NewlyFocusedWidget)
```

<a id="sym-810123"></a>

## SDisplayClusterOperatorStatusBar::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorStatusBar.h, строка 18 · function

```
SDisplayClusterOperatorStatusBar::SLATE_BEGIN_ARGS(SDisplayClusterOperatorStatusBar)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-810124"></a>

## SDisplayClusterOperatorStatusBar::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorStatusBar.h, строка 20 · prototype

```
SDisplayClusterOperatorStatusBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-810125"></a>

## SDisplayClusterOperatorStatusBar::SupportsKeyboardFocus

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorStatusBar.h, строка 25 · function

```
bool SDisplayClusterOperatorStatusBar::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-810126"></a>

## SDisplayClusterOperatorStatusBar::RegisterDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorStatusBar.h, строка 29 · prototype

```
void SDisplayClusterOperatorStatusBar::RegisterDrawer(FWidgetDrawerConfig && Drawer,int32 SlotIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0811.md#sym-810119)

Комментарий исходника

```
Registers a new drawer with this status bar. Registering will add a button to open and close the drawer
```

<a id="sym-810127"></a>

## SDisplayClusterOperatorStatusBar::IsDrawerOpened

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorStatusBar.h, строка 32 · prototype

```
bool SDisplayClusterOperatorStatusBar::IsDrawerOpened(const FName DrawerId) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810120)

Комментарий исходника

```
Gets whether a drawer with the specified ID is currently open
```

<a id="sym-810128"></a>

## SDisplayClusterOperatorStatusBar::OpenDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorStatusBar.h, строка 35 · prototype

```
void SDisplayClusterOperatorStatusBar::OpenDrawer(const FName DrawerId)
```

[Разбор связанной реализации](symbols-0811.md#sym-810121)

Комментарий исходника

```
Opens a drawer with the specified ID
```

<a id="sym-810129"></a>

## SDisplayClusterOperatorStatusBar::DismissDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorStatusBar.h, строка 43 · prototype

```
bool SDisplayClusterOperatorStatusBar::DismissDrawer(const TSharedPtr<SWidget> & NewlyFocusedWidget)
```

[Разбор связанной реализации](symbols-0811.md#sym-810122)

Комментарий исходника

```
Dismisses an open drawer with an animation.  The drawer contents are removed once the animation is complete

@param NewlyFocusedWidget Optional widget to focus
@return true if any open drawer was dismissed
```

<a id="sym-810130"></a>

## SDisplayClusterOperatorToolbar::~SDisplayClusterOperatorToolbar

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.cpp, строка 22 · function

```
SDisplayClusterOperatorToolbar::~SDisplayClusterOperatorToolbar()
```

AST · строки 22–49

```
24 Если (LevelActorDeletedHandle.IsValid() && GEngine != nullptr)
26   Вызывает GEngine->OnLevelActorDeleted().Remove(LevelActorDeletedHandle)
29 Если (MapChangedHandle.IsValid())
31   Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
32   Вызывает LevelEditor.OnMapChanged().Remove(MapChangedHandle)
35 Если (OnObjectTransactedHandle.IsValid())
37   Вызывает FCoreUObjectDelegates::OnObjectTransacted.Remove(OnObjectTransactedHandle)
40 Вызывает FEditorSupportDelegates::PrepareToCleanseEditorObject.RemoveAll(this)
42 Если (ADisplayClusterRootActor* ActiveRootActor = ViewModel->GetRootActor())
44   Если (UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(ActiveRootActor->GetClass()))
46     Вызывает Blueprint->OnCompiled().RemoveAll(this)
```

<a id="sym-810131"></a>

## SDisplayClusterOperatorToolbar::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.cpp, строка 51 · function

```
void SDisplayClusterOperatorToolbar::Construct(const FArguments & InArgs)
```

AST · строки 51–127

```
53 Записывает в ViewModel значение IDisplayClusterOperator::Get().GetOperatorViewModel()
54 Записывает в CommandList значение InArgs._CommandList
56 Вызывает FillRootActorList()
58 Операция — SAssignNew(RootActorComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&RootActorList) .OnSelectionChanged(this, &SDisplayClusterOperatorToolbar::OnRootActorChanged) .OnComboBoxOpening(this, &SDisplayClusterOperatorToolbar::OnRootActorComboBoxOpening) .OnGenerateWidget(this, &SDisplayClusterOperatorToolbar::GenerateRootActorComboBoxWidget) .Content() [ SNew(STextBlock) .Text(this, &SDisplayClusterOperatorToolbar::GetRootActorComboBoxText) ]
69 Объявляет — const TSharedPtr<FExtender> ToolBarExtender = IDisplayClusterOperator::Get().GetOperatorToolBarExtensibilityManager()->GetAllExtenders();
70 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(CommandList, FMultiBoxCustomization::None, ToolBarExtender);
71 Вызывает ToolBarBuilder.SetStyle(&FAppStyle::Get(), "AssetEditorToolbar")
73 Объявляет — const TSharedPtr<SHorizontalBox> RootActorSelectionBox = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("RootActorPickerLabel", "nDisplay Configuration")) ] +SHorizontalBox::Slot() .AutoWidth() [ RootActorComboBox.ToSharedRef() ];
88 Вызывает ToolBarBuilder.BeginSection("General")
92 Объявляет — const FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
93 Вызывает ToolBarBuilder.AddToolBarButton(LevelEditor.GetLevelEditorCommands().Save)
95 Вызывает ToolBarBuilder.AddSeparator()
97 Вызывает ToolBarBuilder.AddWidget(RootActorSelectionBox.ToSharedRef())
99 Вызывает ToolBarBuilder.EndSection()
101 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ ToolBarBuilder.MakeWidget() ] ]
111 Если (RootActorList.Num())
113   Вызывает RootActorComboBox->SetSelectedItem(RootActorList[0])
116 Если (GEngine != nullptr)
118   Записывает в LevelActorDeletedHandle значение GEngine->OnLevelActorDeleted().AddSP(this, &SDisplayClusterOperatorToolbar::OnLevelActorDeleted)
121 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
122 Записывает в MapChangedHandle значение LevelEditor.OnMapChanged().AddRaw(this, &SDisplayClusterOperatorToolbar::HandleMapChanged)
124 Вызывает FEditorSupportDelegates::PrepareToCleanseEditorObject.AddSP(this, &SDisplayClusterOperatorToolbar::OnPrepareToCleanseEditorObject)
126 Записывает в OnObjectTransactedHandle значение FCoreUObjectDelegates::OnObjectTransacted.AddSP(this, &SDisplayClusterOperatorToolbar::OnObjectTransacted)
```

<a id="sym-810132"></a>

## SDisplayClusterOperatorToolbar::FillRootActorList

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.cpp, строка 129 · function

```
TSharedPtr<FString> SDisplayClusterOperatorToolbar::FillRootActorList(const FString & InitiallySelectedRootActor)
```

AST · строки 129–149

```
131 Вызывает RootActorList.Empty()
133 Объявляет — TArray<ADisplayClusterRootActor*> RootActors;
134 Вызывает IDisplayClusterOperator::Get().GetRootActorLevelInstances(RootActors)
136 Объявляет — TSharedPtr<FString> SelectedItem = nullptr;
137 Перебор — for (ADisplayClusterRootActor* RootActor : RootActors)
139   Объявляет — TSharedPtr<FString> ActorName = MakeShared<FString>(RootActor->GetActorNameOrLabel());
140   Если (InitiallySelectedRootActor == *ActorName)
142     Записывает в SelectedItem значение ActorName
145   Вызывает RootActorList.Add(ActorName)
148 Возвращает SelectedItem
```

<a id="sym-810133"></a>

## SDisplayClusterOperatorToolbar::ClearSelectedRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.cpp, строка 151 · function

```
void SDisplayClusterOperatorToolbar::ClearSelectedRootActor()
```

AST · строки 151–164

```
153 Если (ADisplayClusterRootActor* ActiveRootActor = ViewModel->GetRootActor(/*bEvenIfPendingKill*/ true))
155   Если (UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(ActiveRootActor->GetClass()))
157     Вызывает Blueprint->OnCompiled().RemoveAll(this)
161 Вызывает ActiveRootActorName.Reset()
162 Вызывает ViewModel->SetRootActor(nullptr)
163 Вызывает RootActorComboBox->SetSelectedItem(nullptr)
```

<a id="sym-810134"></a>

## SDisplayClusterOperatorToolbar::OnRootActorChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.cpp, строка 166 · function

```
void SDisplayClusterOperatorToolbar::OnRootActorChanged(TSharedPtr<FString> ItemSelected,ESelectInfo::Type SelectInfo)
```

AST · строки 166–205

```
168 Записывает в ActiveRootActorName значение ItemSelected
169 Если (!ItemSelected.IsValid())
171   Завершает вызов без значения
174 Объявляет — TArray<ADisplayClusterRootActor*> RootActors;
175 Вызывает IDisplayClusterOperator::Get().GetRootActorLevelInstances(RootActors)
177 Объявляет — ADisplayClusterRootActor* SelectedRootActor = nullptr;
178 Перебор — for (ADisplayClusterRootActor* RootActor : RootActors)
180   Если (RootActor->GetActorNameOrLabel() == *ItemSelected)
182     Записывает в SelectedRootActor значение RootActor
183     Выходит из ближайшего цикла или switch — break;
187 Если (ADisplayClusterRootActor* ActiveRootActor = ViewModel->GetRootActor())
189   Если (UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(ActiveRootActor->GetClass()))
191     Вызывает Blueprint->OnCompiled().RemoveAll(this)
195 Если (SelectedRootActor)
197   Если (UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(SelectedRootActor->GetClass()))
199     Вызывает Blueprint->OnCompiled().RemoveAll(this)
200     Вызывает Blueprint->OnCompiled().AddSP(this, &SDisplayClusterOperatorToolbar::OnBlueprintCompiled)
204 Вызывает ViewModel->SetRootActor(SelectedRootActor)
```

<a id="sym-810135"></a>

## SDisplayClusterOperatorToolbar::OnBlueprintCompiled

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.cpp, строка 207 · function

```
void SDisplayClusterOperatorToolbar::OnBlueprintCompiled(UBlueprint * Blueprint)
```

AST · строки 207–215

```
209 Если (RootActorComboBox.IsValid() && ActiveRootActorName.IsValid())
212   Вызывает RootActorComboBox->SetSelectedItem(ActiveRootActorName)
213   Вызывает OnRootActorChanged(ActiveRootActorName, ESelectInfo::Direct)
```

<a id="sym-810136"></a>

## SDisplayClusterOperatorToolbar::OnRootActorComboBoxOpening

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.cpp, строка 217 · function

```
void SDisplayClusterOperatorToolbar::OnRootActorComboBoxOpening()
```

AST · строки 217–229

```
219 Объявляет — FString SelectedRootActor = "";
220 Если (TSharedPtr<FString> SelectedItem = RootActorComboBox->GetSelectedItem())
222   Записывает в SelectedRootActor значение *SelectedItem
225 Объявляет — TSharedPtr<FString> NewSelectedItem = FillRootActorList(SelectedRootActor);
227 Вызывает RootActorComboBox->RefreshOptions()
228 Вызывает RootActorComboBox->SetSelectedItem(NewSelectedItem)
```

<a id="sym-810137"></a>

## SDisplayClusterOperatorToolbar::GenerateRootActorComboBoxWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.cpp, строка 231 · function

```
TSharedRef<SWidget> SDisplayClusterOperatorToolbar::GenerateRootActorComboBoxWidget(TSharedPtr<FString> InItem) const
```

AST · строки 231–234

```
233 Возвращает SNew(STextBlock).Text(FText::FromString(*InItem.Get()))
```

<a id="sym-810138"></a>

## SDisplayClusterOperatorToolbar::GetRootActorComboBoxText

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.cpp, строка 236 · function

```
FText SDisplayClusterOperatorToolbar::GetRootActorComboBoxText() const
```

AST · строки 236–246

```
238 Объявляет — TSharedPtr<FString> SelectedRootActor = RootActorComboBox->GetSelectedItem();
240 Если (!SelectedRootActor.IsValid())
242   Возвращает LOCTEXT("NoRootActorSelectedLabel", "No nDisplay Actor Selected")
245 Возвращает FText::FromString(*RootActorComboBox->GetSelectedItem())
```

<a id="sym-810139"></a>

## SDisplayClusterOperatorToolbar::OnLevelActorDeleted

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.cpp, строка 248 · function

```
void SDisplayClusterOperatorToolbar::OnLevelActorDeleted(AActor * Actor)
```

AST · строки 248–261

```
250 Если (Actor == ViewModel->GetRootActor(/*bEvenIfPendingKill*/ true))
252   Если (Actor && Actor->GetClass()->HasAnyClassFlags(CLASS_NewerVersionExists))
256     Завершает вызов без значения
259   Вызывает ClearSelectedRootActor()
```

<a id="sym-810140"></a>

## SDisplayClusterOperatorToolbar::HandleMapChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.cpp, строка 263 · function

```
void SDisplayClusterOperatorToolbar::HandleMapChanged(UWorld * InWorld,EMapChangeType InMapChangeType)
```

AST · строки 263–270

```
265 Если (InMapChangeType == EMapChangeType::TearDownWorld && (!ViewModel->HasRootActor() || ViewModel->GetRootActor()->GetWorld() == InWorld))
268   Вызывает ClearSelectedRootActor()
```

<a id="sym-810141"></a>

## SDisplayClusterOperatorToolbar::OnPrepareToCleanseEditorObject

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.cpp, строка 272 · function

```
void SDisplayClusterOperatorToolbar::OnPrepareToCleanseEditorObject(UObject * Object)
```

AST · строки 272–284

```
274 Если (ULevel* Level = Cast<ULevel>(Object))
276   Объявляет — const bool bEvenIfPendingKill = true;
277   Если (Level->Actors.Contains(ViewModel->GetRootActor(bEvenIfPendingKill)))
281     Вызывает ClearSelectedRootActor()
```

<a id="sym-810142"></a>

## SDisplayClusterOperatorToolbar::OnObjectTransacted

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.cpp, строка 286 · function

```
void SDisplayClusterOperatorToolbar::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & TransactionObjectEvent)
```

AST · строки 286–295

```
288 Если (TransactionObjectEvent.GetEventType() == ETransactionObjectEventType::UndoRedo && TransactionObjectEvent.HasPendingKillChange() && Object == ViewModel->GetRootActor(/*bEvenIfPendingKill*/ true))
293   Вызывает ClearSelectedRootActor()
```

<a id="sym-810143"></a>

## SDisplayClusterOperatorToolbar::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.h, строка 23 · function

```
SDisplayClusterOperatorToolbar::SLATE_BEGIN_ARGS(SDisplayClusterOperatorToolbar)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-810144"></a>

## SDisplayClusterOperatorToolbar::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.h, строка 25 · prototype

```
SDisplayClusterOperatorToolbar::SLATE_ARGUMENT(TSharedPtr<FUICommandList>,CommandList)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-810145"></a>

## SDisplayClusterOperatorToolbar::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.h, строка 30 · prototype

```
void SDisplayClusterOperatorToolbar::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0811.md#sym-810131)

<a id="sym-810146"></a>

## SDisplayClusterOperatorToolbar::FillRootActorList

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.h, строка 39 · prototype

```
TSharedPtr<FString> SDisplayClusterOperatorToolbar::FillRootActorList(const FString & InitiallySelectedRootActor=TEXT (""))
```

[Разбор связанной реализации](symbols-0811.md#sym-810132)

Комментарий исходника

```
Constructs the list of root actors that exist on the current level to use for the root actor picker dropdown.

@param InitiallySelectedRootActor - The actor name of the root actor that should be initially selected in the combo box
@eturns The pointer to the item in the root actor list to pass to the combo box as the initially selected item
```

<a id="sym-810147"></a>

## SDisplayClusterOperatorToolbar::ClearSelectedRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.h, строка 42 · prototype

```
void SDisplayClusterOperatorToolbar::ClearSelectedRootActor()
```

[Разбор связанной реализации](symbols-0811.md#sym-810133)

Комментарий исходника

```
Deselect and clear the current root actor
```

<a id="sym-810148"></a>

## SDisplayClusterOperatorToolbar::OnRootActorChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.h, строка 45 · prototype

```
void SDisplayClusterOperatorToolbar::OnRootActorChanged(TSharedPtr<FString> ItemSelected,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0811.md#sym-810134)

Комментарий исходника

```
Raised when the user selects a new root actor from the root actor picker dropdown
```

<a id="sym-810149"></a>

## SDisplayClusterOperatorToolbar::OnBlueprintCompiled

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.h, строка 48 · prototype

```
void SDisplayClusterOperatorToolbar::OnBlueprintCompiled(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0811.md#sym-810135)

Комментарий исходника

```
When the root actor blueprint has been compiled
```

<a id="sym-810150"></a>

## SDisplayClusterOperatorToolbar::OnRootActorComboBoxOpening

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.h, строка 51 · prototype

```
void SDisplayClusterOperatorToolbar::OnRootActorComboBoxOpening()
```

[Разбор связанной реализации](symbols-0811.md#sym-810136)

Комментарий исходника

```
Raised when the root actor picker dropdown is being opened
```

<a id="sym-810151"></a>

## SDisplayClusterOperatorToolbar::GenerateRootActorComboBoxWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.h, строка 54 · prototype

```
TSharedRef<SWidget> SDisplayClusterOperatorToolbar::GenerateRootActorComboBoxWidget(TSharedPtr<FString> InItem) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810137)

Комментарий исходника

```
Creates the widget to display for the specified dropdown item
```

<a id="sym-810152"></a>

## SDisplayClusterOperatorToolbar::GetRootActorComboBoxText

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.h, строка 57 · prototype

```
FText SDisplayClusterOperatorToolbar::GetRootActorComboBoxText() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810138)

Комментарий исходника

```
Gets the text to display in the combo box for the selected root actor
```

<a id="sym-810153"></a>

## SDisplayClusterOperatorToolbar::OnLevelActorDeleted

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.h, строка 60 · prototype

```
void SDisplayClusterOperatorToolbar::OnLevelActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-0811.md#sym-810139)

Комментарий исходника

```
Raised when the user deletes an actor from the level
```

<a id="sym-810154"></a>

## SDisplayClusterOperatorToolbar::HandleMapChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.h, строка 63 · prototype

```
void SDisplayClusterOperatorToolbar::HandleMapChanged(UWorld * InWorld,EMapChangeType InMapChangeType)
```

[Разбор связанной реализации](symbols-0811.md#sym-810140)

Комментарий исходника

```
When the map changes
```

<a id="sym-810155"></a>

## SDisplayClusterOperatorToolbar::OnPrepareToCleanseEditorObject

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.h, строка 66 · prototype

```
void SDisplayClusterOperatorToolbar::OnPrepareToCleanseEditorObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0811.md#sym-810141)

Комментарий исходника

```
Raised when an editor object is going to be cleansed, usually used when a sublevel is about to be removed
```

<a id="sym-810156"></a>

## SDisplayClusterOperatorToolbar::OnObjectTransacted

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/SDisplayClusterOperatorToolbar.h, строка 69 · prototype

```
void SDisplayClusterOperatorToolbar::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & TransactionObjectEvent)
```

[Разбор связанной реализации](symbols-0811.md#sym-810142)

Комментарий исходника

```
Raised when any object is transacted
```

<a id="sym-810157"></a>

## FDisplayClusterOperatorStatusBarExtender::AddWidgetDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/DisplayClusterOperatorStatusBarExtender.h, строка 20 · prototype

```
void FDisplayClusterOperatorStatusBarExtender::AddWidgetDrawer(const FWidgetDrawerConfig & InWidgetDrawerConfig,int32 SlotIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0811.md#sym-810022)

Комментарий исходника

```
Adds a new widget drawer to the status bar

@param InWidgetDrawerConfig - The widget drawer config to create the widget drawer from
@param SlotIndex - An optional slot index of the widget drawer to add, which determines where the button for the widget drawer is placed on the status bar
```

<a id="sym-810158"></a>

## FDisplayClusterOperatorStatusBarExtender::RegisterExtensions

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/DisplayClusterOperatorStatusBarExtender.h, строка 23 · prototype

```
void FDisplayClusterOperatorStatusBarExtender::RegisterExtensions(TSharedRef<SDisplayClusterOperatorStatusBar> StatusBar)
```

[Разбор связанной реализации](symbols-0811.md#sym-810023)

Комментарий исходника

```
Registers any status bar extensions with the specified status bar
```

<a id="sym-810159"></a>

## IDisplayClusterOperator::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 26 · prototype

```
IDisplayClusterOperator::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRegisterLayoutExtensions,FLayoutExtender &)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRegisterLayoutExtensions,FLayoutExtender &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-810160"></a>

## IDisplayClusterOperator::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 27 · prototype

```
IDisplayClusterOperator::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRegisterStatusBarExtensions,FDisplayClusterOperatorStatusBarExtender &)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRegisterStatusBarExtensions,FDisplayClusterOperatorStatusBarExtender &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-810161"></a>

## IDisplayClusterOperator::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 28 · prototype

```
IDisplayClusterOperator::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAppendOperatorPanelCommands,TSharedRef<FUICommandList>)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAppendOperatorPanelCommands,TSharedRef<FUICommandList>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-810162"></a>

## IDisplayClusterOperator::~IDisplayClusterOperator

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 32 · prototype

```
IDisplayClusterOperator::~IDisplayClusterOperator()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-810163"></a>

## IDisplayClusterOperator::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 40 · function

```
IDisplayClusterOperator & IDisplayClusterOperator::Get()
```

Границы Ctags · строки 40–43

```
42 Возвращает FModuleManager::GetModuleChecked<IDisplayClusterOperator>(ModuleName)
```

<a id="sym-810164"></a>

## IDisplayClusterOperator::IsAvailable

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 50 · function

```
bool IDisplayClusterOperator::IsAvailable()
```

AST · строки 50–53

```
52 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-810165"></a>

## IDisplayClusterOperator::RegisterApp

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 56 · prototype

```
FDelegateHandle IDisplayClusterOperator::RegisterApp(const FOnGetAppInstance & InGetAppInstanceDelegate)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810166"></a>

## IDisplayClusterOperator::UnregisterApp

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 59 · prototype

```
void IDisplayClusterOperator::UnregisterApp(const FDelegateHandle & InHandle)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810167"></a>

## IDisplayClusterOperator::GetOperatorViewModel

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 62 · prototype

```
TSharedRef<IDisplayClusterOperatorViewModel> IDisplayClusterOperator::GetOperatorViewModel()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810168"></a>

## IDisplayClusterOperator::OnRegisterLayoutExtensions

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 65 · prototype

```
FOnRegisterLayoutExtensions & IDisplayClusterOperator::OnRegisterLayoutExtensions()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810169"></a>

## IDisplayClusterOperator::OnRegisterStatusBarExtensions

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 68 · prototype

```
FOnRegisterStatusBarExtensions & IDisplayClusterOperator::OnRegisterStatusBarExtensions()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810170"></a>

## IDisplayClusterOperator::OnAppendOperatorPanelCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 71 · prototype

```
FOnAppendOperatorPanelCommands & IDisplayClusterOperator::OnAppendOperatorPanelCommands()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810171"></a>

## IDisplayClusterOperator::GetPrimaryOperatorExtensionId

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 74 · prototype

```
FName IDisplayClusterOperator::GetPrimaryOperatorExtensionId()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810172"></a>

## IDisplayClusterOperator::GetAuxilliaryOperatorExtensionId

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 77 · prototype

```
FName IDisplayClusterOperator::GetAuxilliaryOperatorExtensionId()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810173"></a>

## IDisplayClusterOperator::GetDetailsTabId

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 80 · prototype

```
FName IDisplayClusterOperator::GetDetailsTabId()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810174"></a>

## IDisplayClusterOperator::GetOperatorToolBarExtensibilityManager

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 83 · prototype

```
TSharedPtr<FExtensibilityManager> IDisplayClusterOperator::GetOperatorToolBarExtensibilityManager()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810175"></a>

## IDisplayClusterOperator::GetOperatorMenuExtensibilityManager

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 86 · prototype

```
TSharedPtr<FExtensibilityManager> IDisplayClusterOperator::GetOperatorMenuExtensibilityManager()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810176"></a>

## IDisplayClusterOperator::GetRootActorLevelInstances

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 89 · prototype

```
void IDisplayClusterOperator::GetRootActorLevelInstances(TArray<ADisplayClusterRootActor * > & OutRootActorInstances)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810177"></a>

## IDisplayClusterOperator::ToggleDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 92 · prototype

```
void IDisplayClusterOperator::ToggleDrawer(const FName DrawerId)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810178"></a>

## IDisplayClusterOperator::ForceDismissDrawers

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperator.h, строка 95 · prototype

```
void IDisplayClusterOperator::ForceDismissDrawers()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810179"></a>

## IDisplayClusterOperatorApp::~IDisplayClusterOperatorApp

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperatorApp.h, строка 10 · prototype

```
IDisplayClusterOperatorApp::~IDisplayClusterOperatorApp()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-810180"></a>

## IDisplayClusterOperatorViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperatorViewModel.h, строка 17 · prototype

```
IDisplayClusterOperatorViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnActiveRootActorChanged,ADisplayClusterRootActor *)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActiveRootActorChanged,ADisplayClusterRootActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-810181"></a>

## IDisplayClusterOperatorViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperatorViewModel.h, строка 18 · prototype

```
IDisplayClusterOperatorViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDetailObjectsChanged,const TArray<UObject * > &)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDetailObjectsChanged,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-810182"></a>

## IDisplayClusterOperatorViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperatorViewModel.h, строка 19 · prototype

```
IDisplayClusterOperatorViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnOutlinerSelectionChanged,const TArray<AActor * > &)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOutlinerSelectionChanged,const TArray<AActor * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-810183"></a>

## IDisplayClusterOperatorViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperatorViewModel.h, строка 20 · prototype

```
IDisplayClusterOperatorViewModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnActorsSelected,const TArray<AActor * > &,bool bShouldSelect)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActorsSelected,const TArray<AActor * > &,bool bShouldSelect). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-810184"></a>

## IDisplayClusterOperatorViewModel::HasRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperatorViewModel.h, строка 24 · prototype

```
bool IDisplayClusterOperatorViewModel::HasRootActor(bool bEvenIfPendingKill=false) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810185"></a>

## IDisplayClusterOperatorViewModel::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperatorViewModel.h, строка 27 · prototype

```
ADisplayClusterRootActor * IDisplayClusterOperatorViewModel::GetRootActor(bool bEvenIfPendingKill=false) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810186"></a>

## IDisplayClusterOperatorViewModel::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperatorViewModel.h, строка 30 · prototype

```
void IDisplayClusterOperatorViewModel::SetRootActor(ADisplayClusterRootActor * InRootActor)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810187"></a>

## IDisplayClusterOperatorViewModel::OnActiveRootActorChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperatorViewModel.h, строка 33 · prototype

```
FOnActiveRootActorChanged & IDisplayClusterOperatorViewModel::OnActiveRootActorChanged()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810188"></a>

## IDisplayClusterOperatorViewModel::GetDetailObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperatorViewModel.h, строка 36 · prototype

```
const TArray<TWeakObjectPtr<UObject>> IDisplayClusterOperatorViewModel::GetDetailObjects()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810189"></a>

## IDisplayClusterOperatorViewModel::ShowDetailsForObject

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperatorViewModel.h, строка 39 · prototype

```
void IDisplayClusterOperatorViewModel::ShowDetailsForObject(UObject * Object)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810190"></a>

## IDisplayClusterOperatorViewModel::ShowDetailsForObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperatorViewModel.h, строка 42 · prototype

```
void IDisplayClusterOperatorViewModel::ShowDetailsForObjects(const TArray<UObject * > & Objects)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810191"></a>

## IDisplayClusterOperatorViewModel::SelectActors

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperatorViewModel.h, строка 45 · prototype

```
void IDisplayClusterOperatorViewModel::SelectActors(const TArray<AActor * > & Actors,bool bShouldSelect)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810192"></a>

## IDisplayClusterOperatorViewModel::OnDetailObjectsChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperatorViewModel.h, строка 48 · prototype

```
FOnDetailObjectsChanged & IDisplayClusterOperatorViewModel::OnDetailObjectsChanged()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810193"></a>

## IDisplayClusterOperatorViewModel::OnOutlinerSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperatorViewModel.h, строка 51 · prototype

```
FOnOutlinerSelectionChanged & IDisplayClusterOperatorViewModel::OnOutlinerSelectionChanged()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810194"></a>

## IDisplayClusterOperatorViewModel::OnActorsSelectedExternally

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperatorViewModel.h, строка 54 · prototype

```
FOnActorsSelected & IDisplayClusterOperatorViewModel::OnActorsSelectedExternally()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810195"></a>

## IDisplayClusterOperatorViewModel::GetTabManager

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperatorViewModel.h, строка 57 · prototype

```
TSharedPtr<FTabManager> IDisplayClusterOperatorViewModel::GetTabManager() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810196"></a>

## IDisplayClusterOperatorViewModel::GetWorkspaceMenuGroup

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Public/IDisplayClusterOperatorViewModel.h, строка 60 · prototype

```
TSharedPtr<FWorkspaceItem> IDisplayClusterOperatorViewModel::GetWorkspaceMenuGroup() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810197"></a>

## UDisplayClusterProjectionBlueprintAPIImpl::CameraPolicySetCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Blueprints/DisplayClusterProjectionBlueprintAPIImpl.cpp, строка 9 · function

```
void UDisplayClusterProjectionBlueprintAPIImpl::CameraPolicySetCamera(const FString & ViewportId,UCameraComponent * NewCamera,float FOVMultiplier)
```

Передаёт управление UDisplayClusterProjectionBlueprintLib::CameraPolicySetCamera с аргументами ViewportId, NewCamera, FOVMultiplier. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает UDisplayClusterProjectionBlueprintLib::CameraPolicySetCamera(ViewportId, NewCamera, FOVMultiplier)
```

<a id="sym-810198"></a>

## UDisplayClusterProjectionBlueprintAPIImpl::CameraPolicySetCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Blueprints/DisplayClusterProjectionBlueprintAPIImpl.h, строка 29 · prototype

```
void UDisplayClusterProjectionBlueprintAPIImpl::CameraPolicySetCamera(const FString & ViewportId,UCameraComponent * NewCamera,float FOVMultiplier=1.f)
```

[Разбор связанной реализации](symbols-0811.md#sym-810197)

Комментарий исходника

```
Sets active camera component for camera policy
```

<a id="sym-810199"></a>

## UDisplayClusterProjectionBlueprintLib::GetAPI

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Blueprints/DisplayClusterProjectionBlueprintLib.cpp, строка 18 · function

```
void UDisplayClusterProjectionBlueprintLib::GetAPI(TScriptInterface<IDisplayClusterProjectionBlueprintAPI> & OutAPI)
```

AST · строки 18–22

```
20 Объявляет — static UDisplayClusterProjectionBlueprintAPIImpl* Obj = NewObject<UDisplayClusterProjectionBlueprintAPIImpl>(GetTransientPackage(), NAME_None, RF_MarkAsRootSet);
21 Записывает в OutAPI значение Obj
```

<a id="sym-810200"></a>

## UDisplayClusterProjectionBlueprintLib::CameraPolicySetCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Blueprints/DisplayClusterProjectionBlueprintLib.cpp, строка 24 · function

```
void UDisplayClusterProjectionBlueprintLib::CameraPolicySetCamera(const FString & ViewportId,UCameraComponent * NewCamera,float FOVMultiplier)
```

AST · строки 24–40

```
26 Объявляет — IDisplayClusterRenderManager* RenderManager = IDisplayCluster::Get().GetRenderMgr();
27 Если (RenderManager && RenderManager->GetViewportManager())
29   Объявляет — IDisplayClusterViewport* Viewport = RenderManager->GetViewportManager()->FindViewport(ViewportId);
30   Если (Viewport != nullptr)
33     Объявляет — FDisplayClusterProjectionCameraPolicySettings Settings;
34     Записывает в Settings.FOVMultiplier значение FOVMultiplier
35     Записывает в Settings.bCameraOverrideDefaults значение true
37     Вызывает IDisplayClusterProjection::Get().CameraPolicySetCamera(Viewport->GetProjectionPolicy(), NewCamera, Settings)
```

<a id="sym-810201"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterProjection)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-810202"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterProjectionCamera)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-810203"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterProjectionDomeprojection)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-810204"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterProjectionEasyBlend)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-810205"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterProjectionManual)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-810206"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterProjectionMesh)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-810207"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterProjectionMPCDI)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-810208"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterProjectionSimple)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-810209"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterProjectionVIOSO)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-810210"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterProjectionReference)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-810211"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterProjection,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-810212"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterProjectionCamera,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-810213"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterProjectionDomeprojection,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-810214"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterProjectionEasyBlend,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-810215"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterProjectionManual,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-810216"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterProjectionMesh,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-810217"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterProjectionMPCDI,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-810218"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterProjectionSimple,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-810219"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterProjectionVIOSO,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-810220"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionLog.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterProjectionReference,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-810221"></a>

## FDisplayClusterProjectionModule::FDisplayClusterProjectionModule

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionModule.cpp, строка 33 · function

```
FDisplayClusterProjectionModule::FDisplayClusterProjectionModule()
```

AST · строки 33–71

```
35 Объявляет — TSharedPtr<IDisplayClusterProjectionPolicyFactory> Factory;
38 Записывает в Factory значение MakeShared<FDisplayClusterProjectionCameraPolicyFactory>()
39 Вызывает ProjectionPolicyFactories.Emplace(DisplayClusterProjectionStrings::projection::Camera, Factory)
42 Записывает в Factory значение MakeShared<FDisplayClusterProjectionDomeprojectionPolicyFactory>()
43 Вызывает ProjectionPolicyFactories.Emplace(DisplayClusterProjectionStrings::projection::Domeprojection, Factory)
46 Записывает в Factory значение MakeShared<FDisplayClusterProjectionEasyBlendPolicyFactory>()
47 Вызывает ProjectionPolicyFactories.Emplace(DisplayClusterProjectionStrings::projection::EasyBlend, Factory)
50 Записывает в Factory значение MakeShared<FDisplayClusterProjectionLinkPolicyFactory>()
51 Вызывает ProjectionPolicyFactories.Emplace(DisplayClusterProjectionStrings::projection::Link, Factory)
54 Записывает в Factory значение MakeShared<FDisplayClusterProjectionReferencePolicyFactory>()
55 Вызывает ProjectionPolicyFactories.Emplace(DisplayClusterProjectionStrings::projection::Reference, Factory)
58 Записывает в Factory значение MakeShared<FDisplayClusterProjectionManualPolicyFactory>()
59 Вызывает ProjectionPolicyFactories.Emplace(DisplayClusterProjectionStrings::projection::Manual, Factory)
62 Записывает в Factory значение MakeShared<FDisplayClusterProjectionMPCDIPolicyFactory>()
63 Вызывает ProjectionPolicyFactories.Emplace(DisplayClusterProjectionStrings::projection::MPCDI, Factory)
64 Вызывает ProjectionPolicyFactories.Emplace(DisplayClusterProjectionStrings::projection::Mesh, Factory)
67 Записывает в Factory значение MakeShared<FDisplayClusterProjectionVIOSOPolicyFactory>()
68 Вызывает ProjectionPolicyFactories.Emplace(DisplayClusterProjectionStrings::projection::VIOSO, Factory)
70 Вызывает UE_LOGF(LogDisplayClusterProjection, Log, "Projection module has been instantiated")
```

<a id="sym-810222"></a>

## FDisplayClusterProjectionModule::~FDisplayClusterProjectionModule

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionModule.cpp, строка 73 · function

```
FDisplayClusterProjectionModule::~FDisplayClusterProjectionModule()
```

Передаёт управление UE_LOGF с аргументами LogDisplayClusterProjection, Log, "Projection module has been destroyed". Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает UE_LOGF(LogDisplayClusterProjection, Log, "Projection module has been destroyed")
```

<a id="sym-810223"></a>

## FDisplayClusterProjectionModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionModule.cpp, строка 82 · function

```
void FDisplayClusterProjectionModule::StartupModule()
```

AST · строки 82–101

```
84 Вызывает UE_LOGF(LogDisplayClusterProjection, Log, "Projection module startup")
86 Объявляет — IDisplayClusterRenderManager* RenderMgr = IDisplayCluster::Get().GetRenderMgr();
87 Если (RenderMgr)
89   Цикл — for (auto it = ProjectionPolicyFactories.CreateIterator(); it; ++it)
91     Вызывает UE_LOGF(LogDisplayClusterProjection, Log, "Registering <%ls> projection policy factory...", *it->Key)
93     Если (!RenderMgr->RegisterProjectionPolicyFactory(it->Key, it->Value))
95       Вызывает UE_LOGF(LogDisplayClusterProjection, Warning, "Couldn't register <%ls> projection policy factory", *it->Key)
100 Вызывает UE_LOGF(LogDisplayClusterProjection, Log, "Projection module has started")
```

<a id="sym-810224"></a>

## FDisplayClusterProjectionModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionModule.cpp, строка 103 · function

```
void FDisplayClusterProjectionModule::ShutdownModule()
```

AST · строки 103–120

```
105 Вызывает UE_LOGF(LogDisplayClusterProjection, Log, "Projection module shutdown")
107 Объявляет — IDisplayClusterRenderManager* RenderMgr = IDisplayCluster::Get().GetRenderMgr();
108 Если (RenderMgr)
110   Цикл — for (auto it = ProjectionPolicyFactories.CreateConstIterator(); it; ++it)
112     Вызывает UE_LOGF(LogDisplayClusterProjection, Log, "Un-registering <%ls> projection factory...", *it->Key)
114     Если (!RenderMgr->UnregisterProjectionPolicyFactory(it->Key))
116       Вызывает UE_LOGF(LogDisplayClusterProjection, Warning, "An error occurred during un-registering the <%ls> projection factory", *it->Key)
```

<a id="sym-810225"></a>

## FDisplayClusterProjectionModule::GetSupportedProjectionTypes

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionModule.cpp, строка 125 · function

```
void FDisplayClusterProjectionModule::GetSupportedProjectionTypes(TArray<FString> & OutProjectionTypes)
```

Передаёт управление ProjectionPolicyFactories.GenerateKeyArray с аргументами OutProjectionTypes. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает ProjectionPolicyFactories.GenerateKeyArray(OutProjectionTypes)
```

<a id="sym-810226"></a>

## FDisplayClusterProjectionModule::GetProjectionFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionModule.cpp, строка 130 · function

```
TSharedPtr<IDisplayClusterProjectionPolicyFactory> FDisplayClusterProjectionModule::GetProjectionFactory(const FString & ProjectionType)
```

AST · строки 130–140

```
132 Если (ProjectionPolicyFactories.Contains(ProjectionType))
134   Возвращает ProjectionPolicyFactories[ProjectionType]
137 Вызывает UE_LOGF(LogDisplayClusterProjection, Warning, "No <%ls> projection factory available", *ProjectionType)
139 Возвращает nullptr
```

<a id="sym-810227"></a>

## FDisplayClusterProjectionModule::CameraPolicySetCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionModule.cpp, строка 142 · function

```
bool FDisplayClusterProjectionModule::CameraPolicySetCamera(const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InPolicy,UCameraComponent * const NewCamera,const FDisplayClusterProjectionCameraPolicySettings & CameraSettings)
```

AST · строки 142–154

```
144 Если (InPolicy.IsValid())
146   Если (FDisplayClusterProjectionCameraPolicy* CameraPolicyInstance = static_cast<FDisplayClusterProjectionCameraPolicy*>(InPolicy.Get()))
148     Вызывает CameraPolicyInstance->SetCamera(NewCamera, CameraSettings)
149     Возвращает true
153 Возвращает false
```

<a id="sym-810228"></a>

## FDisplayClusterProjectionModule::CameraPolicyGetCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionModule.cpp, строка 156 · function

```
UCameraComponent * FDisplayClusterProjectionModule::CameraPolicyGetCameraComponent(const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InPolicy)
```

AST · строки 156–167

```
158 Если (InPolicy.IsValid())
160   Если (FDisplayClusterProjectionCameraPolicy* CameraPolicyInstance = static_cast<FDisplayClusterProjectionCameraPolicy*>(InPolicy.Get()))
162     Возвращает CameraPolicyInstance->GetCameraComponent()
166 Возвращает nullptr
```

<a id="sym-810229"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionModule.cpp, строка 169 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterProjectionModule,DisplayClusterProjection)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-810230"></a>

## FDisplayClusterProjectionModule::FDisplayClusterProjectionModule

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionModule.h, строка 17 · prototype

```
FDisplayClusterProjectionModule::FDisplayClusterProjectionModule()
```

[Разбор связанной реализации](symbols-0811.md#sym-810221)

<a id="sym-810231"></a>

## FDisplayClusterProjectionModule::~FDisplayClusterProjectionModule

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionModule.h, строка 18 · prototype

```
FDisplayClusterProjectionModule::~FDisplayClusterProjectionModule()
```

[Разбор связанной реализации](symbols-0811.md#sym-810222)

<a id="sym-810232"></a>

## FDisplayClusterProjectionModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionModule.h, строка 24 · prototype

```
void FDisplayClusterProjectionModule::StartupModule()
```

[Разбор связанной реализации](symbols-0811.md#sym-810223)

Комментарий исходника

```

IModuleInterface
```

<a id="sym-810233"></a>

## FDisplayClusterProjectionModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionModule.h, строка 25 · prototype

```
void FDisplayClusterProjectionModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0811.md#sym-810224)

<a id="sym-810234"></a>

## FDisplayClusterProjectionModule::GetSupportedProjectionTypes

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionModule.h, строка 31 · prototype

```
void FDisplayClusterProjectionModule::GetSupportedProjectionTypes(TArray<FString> & OutProjectionTypes)
```

[Разбор связанной реализации](symbols-0811.md#sym-810225)

Комментарий исходника

```

IDisplayClusterProjection
```

<a id="sym-810235"></a>

## FDisplayClusterProjectionModule::GetProjectionFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionModule.h, строка 32 · prototype

```
TSharedPtr<IDisplayClusterProjectionPolicyFactory> FDisplayClusterProjectionModule::GetProjectionFactory(const FString & InProjectionType)
```

[Разбор связанной реализации](symbols-0811.md#sym-810226)

<a id="sym-810236"></a>

## FDisplayClusterProjectionModule::CameraPolicySetCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionModule.h, строка 34 · prototype

```
bool FDisplayClusterProjectionModule::CameraPolicySetCamera(const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InPolicy,UCameraComponent * const NewCamera,const FDisplayClusterProjectionCameraPolicySettings & CameraSettings)
```

[Разбор связанной реализации](symbols-0811.md#sym-810227)

<a id="sym-810237"></a>

## FDisplayClusterProjectionModule::CameraPolicyGetCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/DisplayClusterProjectionModule.h, строка 36 · prototype

```
UCameraComponent * FDisplayClusterProjectionModule::CameraPolicyGetCameraComponent(const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810228)

<a id="sym-810238"></a>

## FDisplayClusterProjectionCameraPolicy::FDisplayClusterProjectionCameraPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.cpp, строка 24 · function

```
FDisplayClusterProjectionCameraPolicy::FDisplayClusterProjectionCameraPolicy(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 24–27

```
25 Инициализирует — : FDisplayClusterProjectionPolicyBase(ProjectionPolicyId, InConfigurationProjectionPolicy)
26 Пустое тело функции.
```

<a id="sym-810239"></a>

## FDisplayClusterProjectionCameraPolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.cpp, строка 29 · function

```
const FString & FDisplayClusterProjectionCameraPolicy::GetType() const
```

Границы Ctags · строки 29–33

```
31 Объявляет — static const FString Type(DisplayClusterProjectionStrings::projection::Camera);
32 Возвращает Type
```

<a id="sym-810240"></a>

## FDisplayClusterProjectionCameraPolicy::UpdatePostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.cpp, строка 35 · function

```
void FDisplayClusterProjectionCameraPolicy::UpdatePostProcessSettings(IDisplayClusterViewport * InViewport)
```

AST · строки 35–50

```
40 Если (InViewport && !EnumHasAnyFlags(InViewport->GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InCamera))
42   Объявляет — const float DeltaTime = InViewport->GetConfiguration().GetRootActorWorldDeltaSeconds(EDisplayClusterRootActorType::Scene);
44   Объявляет — FMinimalViewInfo ViewInfo;
45   Если (ImplSetupProjectionViewPoint(InViewport, DeltaTime, ViewInfo) && ViewInfo.PostProcessBlendWeight > 0.0f)
47     Вызывает InViewport->GetViewport_CustomPostProcessSettings().AddCustomPostProcess(IDisplayClusterViewport_CustomPostProcessSettings::ERenderPass::Override, ViewInfo.PostProcessSettings, ViewInfo.PostProcessBlendWeight, true)
```

<a id="sym-810241"></a>

## FDisplayClusterProjectionCameraPolicy::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.cpp, строка 52 · function

```
bool FDisplayClusterProjectionCameraPolicy::HandleStartScene(IDisplayClusterViewport * InViewport)
```

AST · строки 52–57

```
54 Вызывает check(IsInGameThread())
56 Возвращает true
```

<a id="sym-810242"></a>

## FDisplayClusterProjectionCameraPolicy::HandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.cpp, строка 59 · function

```
void FDisplayClusterProjectionCameraPolicy::HandleEndScene(IDisplayClusterViewport * InViewport)
```

AST · строки 59–64

```
61 Вызывает check(IsInGameThread())
63 Вызывает CameraRef.ResetSceneComponent()
```

<a id="sym-810243"></a>

## FDisplayClusterProjectionCameraPolicy::SetupProjectionViewPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.cpp, строка 66 · function

```
void FDisplayClusterProjectionCameraPolicy::SetupProjectionViewPoint(IDisplayClusterViewport * InViewport,const float InDeltaTime,FMinimalViewInfo & InOutViewInfo,float * OutCustomNearClippingPlane)
```

AST · строки 66–74

```
69 Вызывает ImplSetupProjectionViewPoint(InViewport, InDeltaTime, InOutViewInfo, OutCustomNearClippingPlane)
72 Записывает в CameraFOVDegrees значение InOutViewInfo.FOV
73 Записывает в CameraAspectRatio значение InOutViewInfo.AspectRatio
```

<a id="sym-810244"></a>

## FDisplayClusterProjectionCameraPolicy::GetCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.cpp, строка 76 · function

```
UCameraComponent * FDisplayClusterProjectionCameraPolicy::GetCameraComponent() const
```

AST · строки 76–84

```
78 Если (USceneComponent* SceneComponent = CameraRef.GetOrFindSceneComponent())
80   Возвращает Cast<UCameraComponent>(SceneComponent)
83 Возвращает nullptr
```

<a id="sym-810245"></a>

## FDisplayClusterProjectionCameraPolicy::GetProjectionPolicyFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.cpp, строка 86 · function

```
EDisplayClusterProjectionPolicyFlags FDisplayClusterProjectionCameraPolicy::GetProjectionPolicyFlags(const IDisplayClusterViewport * InViewport,const uint32 InContextNum) const
```

AST · строки 86–95

```
88 Если (InViewport && EnumHasAnyFlags(InViewport->GetRenderSettingsICVFX().RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::InCamera))
91   Возвращает EDisplayClusterProjectionPolicyFlags::EnableFollowCameraFeature
94 Возвращает EDisplayClusterProjectionPolicyFlags::None
```

<a id="sym-810246"></a>

## FDisplayClusterProjectionCameraPolicy::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.cpp, строка 97 · function

```
bool FDisplayClusterProjectionCameraPolicy::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float NCP,const float FCP)
```

AST · строки 97–108

```
99 Вызывает check(IsInGameThread())
104 Записывает в ZNear значение NCP
105 Записывает в ZFar значение FCP
107 Возвращает true
```

<a id="sym-810247"></a>

## FDisplayClusterProjectionCameraPolicy::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.cpp, строка 111 · function

```
bool FDisplayClusterProjectionCameraPolicy::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

AST · строки 111–151

```
113 Вызывает check(IsInGameThread())
116 Объявляет — const float ScaledCameraFOVDegrees = CameraFOVDegrees * CameraSettings.FOVMultiplier;
119 Объявляет — const float ClampedCameraFOVDegrees = FMath::Clamp(ScaledCameraFOVDegrees, 1.f, 178.f);
120 Если (ClampedCameraFOVDegrees != ScaledCameraFOVDegrees && !IsEditorOperationMode(InViewport))
122   Вызывает UE_LOGF(LogDisplayClusterProjectionCamera, Warning, "CameraFOV clamped: '%f' -> '%f'. (FieldOfView='%f', FOVMultiplier='%f'", ScaledCameraFOVDegrees, ClampedCameraFOVDegrees, CameraFOVDegrees, CameraSettings.FOVMultiplier)
126 Объявляет — const float HalfFOVH = ZNear * FMath::Tan(FMath::DegreesToRadians(0.5 * ClampedCameraFOVDegrees));
127 Объявляет — const float HalfFOVV = HalfFOVH / CameraAspectRatio;
129 Если (InViewport)
131   Вызывает InViewport->CalculateProjectionMatrix(InContextNum, -HalfFOVH, HalfFOVH, HalfFOVV, -HalfFOVV, ZNear, ZFar, false)
132   Записывает в OutPrjMatrix значение InViewport->GetContexts()[InContextNum].ProjectionMatrix
134 Иначе
137   Записывает в OutPrjMatrix значение IDisplayClusterViewport::MakeProjectionMatrix(-HalfFOVH, HalfFOVH, HalfFOVV, -HalfFOVV, ZNear, ZFar)
140 Если (!CameraSettings.OffCenterProjectionOffset.IsZero())
142   Объявляет — const float Left = -1.0f + CameraSettings.OffCenterProjectionOffset.X;
143   Объявляет — const float Right = Left + 2.0f;
144   Объявляет — const float Bottom = -1.0f + CameraSettings.OffCenterProjectionOffset.Y;
145   Объявляет — const float Top = Bottom + 2.0f;
146   Записывает в OutPrjMatrix.M[2][0] значение (Left + Right) / (Left - Right)
147   Записывает в OutPrjMatrix.M[2][1] значение (Bottom + Top) / (Bottom - Top)
150 Возвращает true
```

<a id="sym-810248"></a>

## FDisplayClusterProjectionCameraPolicy::ImplSetupProjectionViewPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.cpp, строка 156 · function

```
bool FDisplayClusterProjectionCameraPolicy::ImplSetupProjectionViewPoint(IDisplayClusterViewport * InViewport,const float InDeltaTime,FMinimalViewInfo & InOutViewInfo,float * OutCustomNearClippingPlane) const
```

AST · строки 156–181

```
158 Если (OutCustomNearClippingPlane)
160   Записывает в *OutCustomNearClippingPlane значение -1
163 Объявляет — bool bResult = false;
164 Если (UCameraComponent* CameraComponent = GetCameraComponent())
168   Записывает в bResult значение IDisplayClusterViewport::GetCameraComponentView(CameraComponent, InDeltaTime, CameraSettings.bUseCameraPostprocess, InOutViewInfo, OutCustomNearClippingPlane)
170 Иначе
170   Если (UWorld* CurrentWorld = InViewport ? InViewport->GetConfiguration().GetCurrentWorld() : nullptr)
173     Записывает в bResult значение IDisplayClusterViewport::GetPlayerCameraView(CurrentWorld, CameraSettings.bUseCameraPostprocess, InOutViewInfo, OutCustomNearClippingPlane)
177 Обновляет InOutViewInfo.Location операцией += с CameraSettings.FrustumOffset
178 Обновляет InOutViewInfo.Rotation операцией += с CameraSettings.FrustumRotation
180 Возвращает bResult
```

<a id="sym-810249"></a>

## FDisplayClusterProjectionCameraPolicy::SetCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.cpp, строка 183 · function

```
void FDisplayClusterProjectionCameraPolicy::SetCamera(UCameraComponent * NewCamera,const FDisplayClusterProjectionCameraPolicySettings & InCameraSettings)
```

AST · строки 183–214

```
185 Если (CameraSettings.bCameraOverrideDefaults && InCameraSettings.bCameraOverrideDefaults == false)
188   Завершает вызов без значения
191 Записывает в CameraSettings значение InCameraSettings
193 Если (NewCamera)
195   Вызывает UE_LOGF(LogDisplayClusterProjectionCamera, Verbose, "New camera set: %ls", *NewCamera->GetFullName())
197   Вызывает CameraRef.SetSceneComponent(NewCamera)
199 Иначе
201   Если (InCameraSettings.bCameraOverrideDefaults == false)
203     Если (!IsEditorOperationMode(nullptr))
205       Вызывает UE_LOGF(LogDisplayClusterProjectionCamera, Warning, "Trying to set nullptr camera pointer")
209   Вызывает CameraRef.ResetSceneComponent()
212   Записывает в CameraSettings.bCameraOverrideDefaults значение false
```

<a id="sym-810250"></a>

## FDisplayClusterProjectionCameraPolicy::FDisplayClusterProjectionCameraPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.h, строка 16 · prototype

```
FDisplayClusterProjectionCameraPolicy::FDisplayClusterProjectionCameraPolicy(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810238)

<a id="sym-810251"></a>

## FDisplayClusterProjectionCameraPolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.h, строка 20 · prototype

```
const FString & FDisplayClusterProjectionCameraPolicy::GetType() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810239)

Комментарий исходника

```
~ Begin IDisplayClusterProjectionPolicy
```

<a id="sym-810252"></a>

## FDisplayClusterProjectionCameraPolicy::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.h, строка 22 · prototype

```
bool FDisplayClusterProjectionCameraPolicy::HandleStartScene(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810241)

<a id="sym-810253"></a>

## FDisplayClusterProjectionCameraPolicy::HandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.h, строка 23 · prototype

```
void FDisplayClusterProjectionCameraPolicy::HandleEndScene(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810242)

<a id="sym-810254"></a>

## FDisplayClusterProjectionCameraPolicy::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.h, строка 25 · prototype

```
bool FDisplayClusterProjectionCameraPolicy::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float NCP,const float FCP)
```

[Разбор связанной реализации](symbols-0811.md#sym-810246)

<a id="sym-810255"></a>

## FDisplayClusterProjectionCameraPolicy::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.h, строка 26 · prototype

```
bool FDisplayClusterProjectionCameraPolicy::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

[Разбор связанной реализации](symbols-0811.md#sym-810247)

<a id="sym-810256"></a>

## FDisplayClusterProjectionCameraPolicy::SetupProjectionViewPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.h, строка 27 · prototype

```
void FDisplayClusterProjectionCameraPolicy::SetupProjectionViewPoint(IDisplayClusterViewport * InViewport,const float InDeltaTime,FMinimalViewInfo & InOutViewInfo,float * OutCustomNearClippingPlane=nullptr)
```

[Разбор связанной реализации](symbols-0811.md#sym-810243)

<a id="sym-810257"></a>

## FDisplayClusterProjectionCameraPolicy::UpdatePostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.h, строка 29 · prototype

```
void FDisplayClusterProjectionCameraPolicy::UpdatePostProcessSettings(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810240)

<a id="sym-810258"></a>

## FDisplayClusterProjectionCameraPolicy::ShouldUseSourceTextureWithMips

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.h, строка 31 · function

```
bool FDisplayClusterProjectionCameraPolicy::ShouldUseSourceTextureWithMips(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-810259"></a>

## FDisplayClusterProjectionCameraPolicy::ShouldUseViewPointComponentPostProcesses

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.h, строка 36 · function

```
bool FDisplayClusterProjectionCameraPolicy::ShouldUseViewPointComponentPostProcesses(IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–41

```
40 Возвращает false
```

<a id="sym-810260"></a>

## FDisplayClusterProjectionCameraPolicy::GetProjectionPolicyFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.h, строка 43 · prototype

```
EDisplayClusterProjectionPolicyFlags FDisplayClusterProjectionCameraPolicy::GetProjectionPolicyFlags(const IDisplayClusterViewport * InViewport,const uint32 InContextNum) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810245)

<a id="sym-810261"></a>

## FDisplayClusterProjectionCameraPolicy::GetCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.h, строка 44 · prototype

```
UCameraComponent * FDisplayClusterProjectionCameraPolicy::GetCameraComponent() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810244)

<a id="sym-810262"></a>

## FDisplayClusterProjectionCameraPolicy::SetCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.h, строка 48 · prototype

```
void FDisplayClusterProjectionCameraPolicy::SetCamera(UCameraComponent * const NewCamera,const FDisplayClusterProjectionCameraPolicySettings & InCameraSettings)
```

Реализация для этой записи пока не установлена.

<a id="sym-810263"></a>

## FDisplayClusterProjectionCameraPolicy::ImplSetupProjectionViewPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicy.h, строка 51 · prototype

```
bool FDisplayClusterProjectionCameraPolicy::ImplSetupProjectionViewPoint(IDisplayClusterViewport * InViewport,const float InDeltaTime,FMinimalViewInfo & InOutViewInfo,float * OutCustomNearClippingPlane=nullptr) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810248)

<a id="sym-810264"></a>

## FDisplayClusterProjectionCameraPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicyFactory.cpp, строка 14 · function

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterProjectionCameraPolicyFactory::Create(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 14–27

```
16 Если (!InConfigurationProjectionPolicy)
18   Если (CanShowMsgOnce(ProjectionPolicyId))
20     Вызывает UE_LOGF(LogDisplayClusterProjectionCamera, Error, "Camera policy '%ls': null configuration", *ProjectionPolicyId)
22   Возвращает nullptr
25 Вызывает UE_LOGF(LogDisplayClusterProjectionCamera, Verbose, "Instantiating projection policy <%ls> id='%ls'", *InConfigurationProjectionPolicy->Type, *ProjectionPolicyId)
26 Возвращает MakeShared<FDisplayClusterProjectionCameraPolicy, ESPMode::ThreadSafe>(ProjectionPolicyId, InConfigurationProjectionPolicy)
```

<a id="sym-810265"></a>

## FDisplayClusterProjectionCameraPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Camera/DisplayClusterProjectionCameraPolicyFactory.h, строка 18 · prototype

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterProjectionCameraPolicyFactory::Create(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810264)

Комментарий исходника

```
~ Begin IDisplayClusterProjectionPolicyFactory
```

<a id="sym-810266"></a>

## UE::DisplayCluster::Projection::PolicyBaseHelpers::FindOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyBase.cpp, строка 17 · function

```
USceneComponent * UE::DisplayCluster::Projection::PolicyBaseHelpers::FindOriginComponent(IDisplayClusterViewport * InViewport,const EDisplayClusterRootActorType InRootActorType,const FString & OriginCompId,const FString & PolicyId,bool bAllowExtraLog)
```

AST · строки 17–41

```
19 Если (ADisplayClusterRootActor* InRootActor = InViewport->GetConfiguration().GetRootActor(InRootActorType))
22   Если (!OriginCompId.IsEmpty())
24     Вызывает UE_LOGF(LogDisplayClusterProjection, Verbose, "Looking for an origin component '%ls'...", *OriginCompId)
25     Если (USceneComponent* PolicyOriginComp = InRootActor->GetComponentByName<USceneComponent>(OriginCompId))
27       Возвращает PolicyOriginComp
30     Если (bAllowExtraLog)
32       Вызывает UE_LOGF(LogDisplayClusterProjection, Error, "No custom origin set or component '%ls' not found for policy '%ls'. VR root will be used.", *OriginCompId, *PolicyId)
37   Возвращает InRootActor->GetRootComponent()
40 Возвращает nullptr
```

<a id="sym-810267"></a>

## FDisplayClusterProjectionPolicyBase::FDisplayClusterProjectionPolicyBase

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyBase.cpp, строка 48 · function

```
FDisplayClusterProjectionPolicyBase::FDisplayClusterProjectionPolicyBase(const FString & InProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 48–52

```
49 Инициализирует — : PolicyInstanceId(InProjectionPolicyId)
51 Вызывает Parameters.Append(InConfigurationProjectionPolicy->Parameters)
```

<a id="sym-810268"></a>

## FDisplayClusterProjectionPolicyBase::IsEditorOperationMode_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyBase.cpp, строка 55 · function

```
bool FDisplayClusterProjectionPolicyBase::IsEditorOperationMode_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy)
```

AST · строки 55–65

```
57 Вызывает check(IsInRenderingThread())
59 Если (const bool bIsClusterOperationMode = IDisplayCluster::Get().GetOperationMode() == EDisplayClusterOperationMode::Cluster)
61   Возвращает false
64 Возвращает true
```

<a id="sym-810269"></a>

## FDisplayClusterProjectionPolicyBase::IsEditorOperationMode

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyBase.cpp, строка 67 · function

```
bool FDisplayClusterProjectionPolicyBase::IsEditorOperationMode(IDisplayClusterViewport * InViewport)
```

AST · строки 67–79

```
69 Вызывает check(IsInGameThread())
72 Если (const bool bIsClusterOperationMode = IDisplayCluster::Get().GetOperationMode() == EDisplayClusterOperationMode::Cluster)
74   Возвращает false
78 Возвращает InViewport && InViewport->GetConfiguration().IsCurrentWorldHasAnyType(EWorldType::Editor, EWorldType::EditorPreview)
```

<a id="sym-810270"></a>

## FDisplayClusterProjectionPolicyBase::IsConfigurationChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyBase.cpp, строка 81 · function

```
bool FDisplayClusterProjectionPolicyBase::IsConfigurationChanged(const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy) const
```

AST · строки 81–98

```
83 Если (InConfigurationProjectionPolicy->Parameters.Num() != Parameters.Num())
85   Возвращает true
88 Перебор — for (const TPair<FString, FString>& NewParamIt : InConfigurationProjectionPolicy->Parameters)
90   Объявляет — const FString* CurrentValue = Parameters.Find(NewParamIt.Key);
91   Если (CurrentValue==nullptr || CurrentValue->Compare(NewParamIt.Value, ESearchCase::IgnoreCase) != 0)
92     Возвращает true
97 Возвращает false
```

<a id="sym-810271"></a>

## FDisplayClusterProjectionPolicyBase::InitializeOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyBase.cpp, строка 100 · function

```
void FDisplayClusterProjectionPolicyBase::InitializeOriginComponent(IDisplayClusterViewport * InViewport,const FString & OriginCompId)
```

AST · строки 100–114

```
102 Объявляет — const bool bAllowExtraLog = !IsEditorOperationMode(InViewport);
104 Вызывает ReleaseOriginComponent()
106 Если (InViewport)
109   Вызывает PolicySceneOriginComponentRef.SetSceneComponent(PolicyBaseHelpers::FindOriginComponent(InViewport, EDisplayClusterRootActorType::Scene, OriginCompId, GetId(), bAllowExtraLog))
112   Вызывает PolicyPreviewMeshOriginComponentRef.SetSceneComponent(PolicyBaseHelpers::FindOriginComponent(InViewport, EDisplayClusterRootActorType::Preview, OriginCompId, GetId(), bAllowExtraLog))
```

<a id="sym-810272"></a>

## FDisplayClusterProjectionPolicyBase::ReleaseOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyBase.cpp, строка 116 · function

```
void FDisplayClusterProjectionPolicyBase::ReleaseOriginComponent()
```

AST · строки 116–120

```
118 Вызывает PolicySceneOriginComponentRef.ResetSceneComponent()
119 Вызывает PolicyPreviewMeshOriginComponentRef.ResetSceneComponent()
```

<a id="sym-810273"></a>

## FDisplayClusterProjectionPolicyBase::FDisplayClusterProjectionPolicyBase

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyBase.h, строка 20 · prototype

```
FDisplayClusterProjectionPolicyBase::FDisplayClusterProjectionPolicyBase(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810267)

<a id="sym-810274"></a>

## FDisplayClusterProjectionPolicyBase::GetId

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyBase.h, строка 24 · function

```
const FString & FDisplayClusterProjectionPolicyBase::GetId() const
```

Границы Ctags · строки 24–27

```
26 Возвращает PolicyInstanceId
```

<a id="sym-810275"></a>

## FDisplayClusterProjectionPolicyBase::GetOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyBase.h, строка 29 · function

```
USceneComponent * const FDisplayClusterProjectionPolicyBase::GetOriginComponent() const
```

Возвращает результат PolicySceneOriginComponentRef.GetOrFindSceneComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает PolicySceneOriginComponentRef.GetOrFindSceneComponent()
```

<a id="sym-810276"></a>

## FDisplayClusterProjectionPolicyBase::GetPreviewMeshOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyBase.h, строка 34 · function

```
USceneComponent * const FDisplayClusterProjectionPolicyBase::GetPreviewMeshOriginComponent(IDisplayClusterViewport * InViewport) const
```

Возвращает результат PolicyPreviewMeshOriginComponentRef.GetOrFindSceneComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает PolicyPreviewMeshOriginComponentRef.GetOrFindSceneComponent()
```

<a id="sym-810277"></a>

## FDisplayClusterProjectionPolicyBase::GetParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyBase.h, строка 39 · function

```
const TMap<FString,FString> & FDisplayClusterProjectionPolicyBase::GetParameters() const
```

Границы Ctags · строки 39–42

```
41 Возвращает Parameters
```

<a id="sym-810278"></a>

## FDisplayClusterProjectionPolicyBase::IsConfigurationChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyBase.h, строка 44 · prototype

```
bool FDisplayClusterProjectionPolicyBase::IsConfigurationChanged(const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810270)

<a id="sym-810279"></a>

## FDisplayClusterProjectionPolicyBase::IsEditorOperationMode

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyBase.h, строка 48 · prototype

```
bool FDisplayClusterProjectionPolicyBase::IsEditorOperationMode(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810269)

<a id="sym-810280"></a>

## FDisplayClusterProjectionPolicyBase::IsEditorOperationMode_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyBase.h, строка 49 · prototype

```
bool FDisplayClusterProjectionPolicyBase::IsEditorOperationMode_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810268)

<a id="sym-810281"></a>

## FDisplayClusterProjectionPolicyBase::InitializeOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyBase.h, строка 52 · prototype

```
void FDisplayClusterProjectionPolicyBase::InitializeOriginComponent(IDisplayClusterViewport * InViewport,const FString & OriginCopmId)
```

[Разбор связанной реализации](symbols-0811.md#sym-810271)

<a id="sym-810282"></a>

## FDisplayClusterProjectionPolicyBase::ReleaseOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyBase.h, строка 53 · prototype

```
void FDisplayClusterProjectionPolicyBase::ReleaseOriginComponent()
```

[Разбор связанной реализации](symbols-0811.md#sym-810272)

<a id="sym-810283"></a>

## FDisplayClusterProjectionPolicyFactoryBase::CanShowMsgOnce

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyFactoryBase.h, строка 21 · function

```
bool FDisplayClusterProjectionPolicyFactoryBase::CanShowMsgOnce(const FString & InMsgTag)
```

AST · строки 21–26

```
23 Объявляет — bool bAlreadyShown = false;
24 Вызывает ShownMsgTags.Add(InMsgTag, &bAlreadyShown)
25 Возвращает !bAlreadyShown
```

<a id="sym-810284"></a>

## FDisplayClusterProjectionPolicyFactoryBase::CanShowMsgOnce

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/DisplayClusterProjectionPolicyFactoryBase.h, строка 29 · function

```
bool FDisplayClusterProjectionPolicyFactoryBase::CanShowMsgOnce(const TCHAR * InMsgTag)
```

AST · строки 29–32

```
31 Возвращает CanShowMsgOnce(FString(InMsgTag))
```

<a id="sym-810285"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::FDisplayClusterProjectionDomeprojectionPolicyBase

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.cpp, строка 28 · function

```
FDisplayClusterProjectionDomeprojectionPolicyBase::FDisplayClusterProjectionDomeprojectionPolicyBase(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 28–31

```
29 Инициализирует — : FDisplayClusterProjectionPolicyBase(ProjectionPolicyId, InConfigurationProjectionPolicy)
30 Пустое тело функции.
```

<a id="sym-810286"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.cpp, строка 33 · function

```
const FString & FDisplayClusterProjectionDomeprojectionPolicyBase::GetType() const
```

Границы Ctags · строки 33–37

```
35 Объявляет — static const FString& Type(DisplayClusterProjectionStrings::projection::Domeprojection);
36 Возвращает Type
```

<a id="sym-810287"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.cpp, строка 39 · function

```
bool FDisplayClusterProjectionDomeprojectionPolicyBase::HandleStartScene(IDisplayClusterViewport * InViewport)
```

AST · строки 39–94

```
41 Вызывает check(IsInGameThread())
47 Объявляет — FString File;
48 Если (!ReadConfigData(InViewport, File, OriginCompId, DomeprojectionChannel, GeometryScale))
50   Если (!IsEditorOperationMode(InViewport))
52     Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Error, "Couldn't read Domeprojection configuration from the config file")
55   Возвращает false
58 Если (File.IsEmpty())
60   Если (!IsEditorOperationMode(InViewport))
62     Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Error, "Domeprojection configuration file is empty")
65   Возвращает false
69 Вызывает InitializeOriginComponent(InViewport, OriginCompId)
71 Объявляет — const FString FullFilePath = DisplayClusterHelpers::filesystem::GetFullPathForConfigResource(File);
72 Если (!FPaths::FileExists(FullFilePath))
74   Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Error, "Couldn't read Domeprojection configuration file: %ls", *FullFilePath)
75   Возвращает false
79 Объявляет — const int32 MaxViewsAmount = 2;
81 Записывает в ViewAdapter значение CreateViewAdapter(FDisplayClusterProjectionDomeprojectionViewAdapterBase::FInitParams{ MaxViewsAmount })
82 Если (!(ViewAdapter && ViewAdapter->Initialize(InViewport, FullFilePath)))
84   Если (!IsEditorOperationMode(InViewport))
86     Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Error, "An error occurred during Domeprojection viewport adapter initialization")
88   Возвращает false
91 Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "A Domeprojection viewport adapter has been initialized")
93 Возвращает true
```

<a id="sym-810288"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::HandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.cpp, строка 96 · function

```
void FDisplayClusterProjectionDomeprojectionPolicyBase::HandleEndScene(IDisplayClusterViewport * InViewport)
```

AST · строки 96–101

```
98 Вызывает check(IsInGameThread())
100 Вызывает ReleaseOriginComponent()
```

<a id="sym-810289"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::ApplyClippingPlanesOverrides

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.cpp, строка 103 · function

```
void FDisplayClusterProjectionDomeprojectionPolicyBase::ApplyClippingPlanesOverrides(const IDisplayClusterViewport * InViewport,float & InOutNCP,float & InOutFCP) const
```

AST · строки 103–113

```
106 Если (!GDisplayClusterProjectionDomeprojectionPolicyEnableNearClippingPlane)
108   Записывает в InOutNCP значение 1
111   Записывает в InOutFCP значение InOutNCP
```

<a id="sym-810290"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.cpp, строка 115 · function

```
bool FDisplayClusterProjectionDomeprojectionPolicyBase::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float InNCP,const float InFCP)
```

AST · строки 115–137

```
117 Вызывает check(IsInGameThread())
119 Если (!InViewport || !InViewport->GetContexts().IsValidIndex(InContextNum) || !ViewAdapter.IsValid())
121   Возвращает false
125 Записывает в InOutViewRotation значение FRotator::ZeroRotator
126 Если (!ViewAdapter->CalculateView(InViewport, InContextNum, DomeprojectionChannel, InOutViewLocation, InOutViewRotation, ViewOffset, WorldToMeters, InNCP, InFCP))
128   Если (!IsEditorOperationMode(InViewport))
130     Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Warning, "Couldn't compute view info for <%ls> viewport", *InViewport->GetId())
133   Возвращает false
136 Возвращает true
```

<a id="sym-810291"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.cpp, строка 139 · function

```
bool FDisplayClusterProjectionDomeprojectionPolicyBase::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

AST · строки 139–150

```
141 Вызывает check(IsInGameThread())
143 Если (!ViewAdapter.IsValid())
145   Возвращает false
149 Возвращает ViewAdapter->GetProjectionMatrix(InViewport, InContextNum, DomeprojectionChannel, OutPrjMatrix)
```

<a id="sym-810292"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::IsWarpBlendSupported

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.cpp, строка 152 · function

```
bool FDisplayClusterProjectionDomeprojectionPolicyBase::IsWarpBlendSupported(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 152–155

```
154 Возвращает true
```

<a id="sym-810293"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::IsWarpBlendSupported_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.cpp, строка 157 · function

```
bool FDisplayClusterProjectionDomeprojectionPolicyBase::IsWarpBlendSupported_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 157–160

```
159 Возвращает true
```

<a id="sym-810294"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.cpp, строка 162 · function

```
void FDisplayClusterProjectionDomeprojectionPolicyBase::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy)
```

AST · строки 162–170

```
164 Вызывает check(IsInRenderingThread())
166 Если (ViewAdapter.IsValid())
168   Вызывает ViewAdapter->ApplyWarpBlend_RenderThread(RHICmdList, InViewportProxy, DomeprojectionChannel)
```

<a id="sym-810295"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::ReadConfigData

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.cpp, строка 175 · function

```
bool FDisplayClusterProjectionDomeprojectionPolicyBase::ReadConfigData(IDisplayClusterViewport * InViewport,FString & OutFile,FString & OutOrigin,uint32 & OutChannel,float & OutGeometryScale)
```

AST · строки 175–235

```
177 Вызывает check(InViewport)
179 Объявляет — const FString InViewportId = InViewport->GetId();
182 Если (DisplayClusterHelpers::map::ExtractValue(GetParameters(), DisplayClusterProjectionStrings::cfg::domeprojection::File, OutFile))
184   Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "Viewport <%ls>: Projection parameter '%ls' - '%ls'", *InViewportId, DisplayClusterProjectionStrings::cfg::domeprojection::File, *OutFile)
186 Иначе
188   Если (!IsEditorOperationMode(InViewport))
190     Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Error, "Viewport <%ls>: Projection parameter '%ls' not found", *InViewportId, DisplayClusterProjectionStrings::cfg::domeprojection::File)
193   Возвращает false
197 Если (DisplayClusterHelpers::map::ExtractValueFromString(GetParameters(), DisplayClusterProjectionStrings::cfg::domeprojection::Channel, OutChannel))
199   Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "Viewport <%ls>: Projection parameter '%ls' - '%d'", *InViewportId, DisplayClusterProjectionStrings::cfg::domeprojection::Channel, OutChannel)
201 Иначе
203   Если (!IsEditorOperationMode(InViewport))
205     Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Error, "Viewport <%ls>: Parameter <%ls> not found in the config file", *InViewportId, DisplayClusterProjectionStrings::cfg::domeprojection::Channel)
208   Возвращает false
212 Если (DisplayClusterHelpers::map::ExtractValue(GetParameters(), DisplayClusterProjectionStrings::cfg::domeprojection::Origin, OutOrigin))
214   Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "Viewport <%ls>: Projection parameter '%ls' - '%ls'", *InViewportId, DisplayClusterProjectionStrings::cfg::domeprojection::Origin, *OutOrigin)
216 Иначе
218   Если (!IsEditorOperationMode(InViewport))
220     Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Log, "Viewport <%ls>: No <%ls> parameter found for projection %ls", *InViewportId, DisplayClusterProjectionStrings::cfg::domeprojection::Origin, *OutOrigin)
225 Если (DisplayClusterHelpers::map::ExtractValueFromString(GetParameters(), DisplayClusterProjectionStrings::cfg::domeprojection::UnitsToMeter, OutGeometryScale))
227   Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "Viewport <%ls>: Projection parameter '%ls' - '%f'", *InViewportId, DisplayClusterProjectionStrings::cfg::domeprojection::UnitsToMeter, OutGeometryScale)
229 Иначе
234 Возвращает true
```

<a id="sym-810296"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::FDisplayClusterProjectionDomeprojectionPolicyBase

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.h, строка 16 · prototype

```
FDisplayClusterProjectionDomeprojectionPolicyBase::FDisplayClusterProjectionDomeprojectionPolicyBase(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810285)

<a id="sym-810297"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.h, строка 20 · prototype

```
const FString & FDisplayClusterProjectionDomeprojectionPolicyBase::GetType() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810286)

Комментарий исходника

```
~Begin IDisplayClusterProjectionPolicy
```

<a id="sym-810298"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.h, строка 22 · prototype

```
bool FDisplayClusterProjectionDomeprojectionPolicyBase::HandleStartScene(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810287)

<a id="sym-810299"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::HandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.h, строка 23 · prototype

```
void FDisplayClusterProjectionDomeprojectionPolicyBase::HandleEndScene(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810288)

<a id="sym-810300"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.h, строка 25 · prototype

```
bool FDisplayClusterProjectionDomeprojectionPolicyBase::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float NCP,const float FCP)
```

[Разбор связанной реализации](symbols-0811.md#sym-810290)

<a id="sym-810301"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.h, строка 26 · prototype

```
bool FDisplayClusterProjectionDomeprojectionPolicyBase::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

[Разбор связанной реализации](symbols-0811.md#sym-810291)

<a id="sym-810302"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::IsWarpBlendSupported

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.h, строка 28 · prototype

```
bool FDisplayClusterProjectionDomeprojectionPolicyBase::IsWarpBlendSupported(const IDisplayClusterViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810292)

<a id="sym-810303"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::IsWarpBlendSupported_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.h, строка 29 · prototype

```
bool FDisplayClusterProjectionDomeprojectionPolicyBase::IsWarpBlendSupported_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810293)

<a id="sym-810304"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.h, строка 31 · prototype

```
void FDisplayClusterProjectionDomeprojectionPolicyBase::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810294)

<a id="sym-810305"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::ShouldUseAdditionalTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.h, строка 34 · function

```
bool FDisplayClusterProjectionDomeprojectionPolicyBase::ShouldUseAdditionalTargetableResource(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–37

```
36 Возвращает true
```

<a id="sym-810306"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::GetGeometryToMeters

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.h, строка 39 · function

```
float FDisplayClusterProjectionDomeprojectionPolicyBase::GetGeometryToMeters(const IDisplayClusterViewport * InViewport,const float InWorldToMeters) const
```

AST · строки 39–42

```
41 Возвращает GeometryScale
```

<a id="sym-810307"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::ApplyClippingPlanesOverrides

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.h, строка 44 · prototype

```
void FDisplayClusterProjectionDomeprojectionPolicyBase::ApplyClippingPlanesOverrides(const IDisplayClusterViewport * InViewport,float & InOutNCP,float & InOutFCP) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810289)

<a id="sym-810308"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::GetProjectionPolicyFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.h, строка 46 · function

```
EDisplayClusterProjectionPolicyFlags FDisplayClusterProjectionDomeprojectionPolicyBase::GetProjectionPolicyFlags(const IDisplayClusterViewport * InViewport,const uint32 InContextNum) const
```

AST · строки 46–51

```
48 Возвращает EDisplayClusterProjectionPolicyFlags::EnableFollowCameraFeature | EDisplayClusterProjectionPolicyFlags::UseEyeTracking | EDisplayClusterProjectionPolicyFlags::UseLocalSpace
```

<a id="sym-810309"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::CreateViewAdapter

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.h, строка 57 · prototype

```
TUniquePtr<FDisplayClusterProjectionDomeprojectionViewAdapterBase> FDisplayClusterProjectionDomeprojectionPolicyBase::CreateViewAdapter(const FDisplayClusterProjectionDomeprojectionViewAdapterBase::FInitParams & InitParams)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810310"></a>

## FDisplayClusterProjectionDomeprojectionPolicyBase::ReadConfigData

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyBase.h, строка 61 · prototype

```
bool FDisplayClusterProjectionDomeprojectionPolicyBase::ReadConfigData(IDisplayClusterViewport * InViewport,FString & OutFile,FString & OutOrigin,uint32 & OutChannel,float & OutGeometryScale)
```

[Разбор связанной реализации](symbols-0811.md#sym-810295)

Комментарий исходника

```
Parse Domeprojection related data from the nDisplay config file
```

<a id="sym-810311"></a>

## FDisplayClusterProjectionDomeprojectionPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyFactory.cpp, строка 19 · function

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterProjectionDomeprojectionPolicyFactory::Create(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 19–46

```
21 Если (!InConfigurationProjectionPolicy)
23   Если (CanShowMsgOnce(ProjectionPolicyId))
25     Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Error, "Domeprojection policy '%ls': null configuration", *ProjectionPolicyId)
27   Возвращает nullptr
30 Объявляет — const ERHIInterfaceType RHIType = RHIGetInterfaceType();
32 Ветка препроцессора — #if PLATFORM_WINDOWS
33   Если (RHIType == ERHIInterfaceType::D3D11)
35     Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "Instantiating projection policy <%ls> id='%ls'", *InConfigurationProjectionPolicy->Type, *ProjectionPolicyId)
36     Возвращает MakeShared<FDisplayClusterProjectionDomeprojectionPolicyDX11, ESPMode::ThreadSafe>(ProjectionPolicyId, InConfigurationProjectionPolicy)
40 Если (CanShowMsgOnce(GDynamicRHI->GetName()))
42   Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Warning, "There is no implementation of '%ls' projection policy for RHI %ls", *InConfigurationProjectionPolicy->Type, GDynamicRHI->GetName())
45 Возвращает nullptr
```

<a id="sym-810312"></a>

## FDisplayClusterProjectionDomeprojectionPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionPolicyFactory.h, строка 19 · prototype

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterProjectionDomeprojectionPolicyFactory::Create(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810311)

Комментарий исходника

```
~ Begin IDisplayClusterProjectionPolicyFactory
```

<a id="sym-810313"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterBase::FDisplayClusterProjectionDomeprojectionViewAdapterBase

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionViewAdapterBase.h, строка 23 · function

```
FDisplayClusterProjectionDomeprojectionViewAdapterBase::FDisplayClusterProjectionDomeprojectionViewAdapterBase(const FInitParams & InitializationParams)
```

AST · строки 23–25

```
24 Инициализирует — : InitParams(InitializationParams)
25 Пустое тело функции.
```

<a id="sym-810314"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterBase::~FDisplayClusterProjectionDomeprojectionViewAdapterBase

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionViewAdapterBase.h, строка 27 · prototype

```
FDisplayClusterProjectionDomeprojectionViewAdapterBase::~FDisplayClusterProjectionDomeprojectionViewAdapterBase()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-810315"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterBase::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionViewAdapterBase.h, строка 30 · prototype

```
bool FDisplayClusterProjectionDomeprojectionViewAdapterBase::Initialize(IDisplayClusterViewport * InViewport,const FString & File)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810316"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterBase::Release

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionViewAdapterBase.h, строка 32 · function

```
void FDisplayClusterProjectionDomeprojectionViewAdapterBase::Release()
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-810317"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterBase::GetNumViews

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionViewAdapterBase.h, строка 36 · function

```
uint32 FDisplayClusterProjectionDomeprojectionViewAdapterBase::GetNumViews() const
```

AST · строки 36–39

```
38 Возвращает InitParams.NumViews
```

<a id="sym-810318"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterBase::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionViewAdapterBase.h, строка 42 · prototype

```
bool FDisplayClusterProjectionDomeprojectionViewAdapterBase::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,const uint32 Channel,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float NCP,const float FCP)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810319"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterBase::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionViewAdapterBase.h, строка 43 · prototype

```
bool FDisplayClusterProjectionDomeprojectionViewAdapterBase::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,const uint32 Channel,FMatrix & OutPrjMatrix)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810320"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterBase::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/DisplayClusterProjectionDomeprojectionViewAdapterBase.h, строка 44 · prototype

```
bool FDisplayClusterProjectionDomeprojectionViewAdapterBase::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy,const uint32 Channel)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810321"></a>

## DisplayClusterProjectionDomeprojectionLibraryDX11::Release

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionLibraryDX11.cpp, строка 32 · function

```
void DisplayClusterProjectionDomeprojectionLibraryDX11::Release()
```

AST · строки 32–58

```
34 Если (DllHandle)
36   Объявляет — FScopeLock lock(&CritSec);
38   Если (DllHandle)
40     Записывает в dpCreateContextFunc значение nullptr
41     Записывает в dpDestroyContextFunc значение nullptr
42     Записывает в dpLoadConfigurationFromFileFunc значение nullptr
43     Записывает в dpSetClippingPlanesFunc значение nullptr
44     Записывает в dpSetActiveChannelFunc значение nullptr
45     Записывает в dpSetCorrectionPassFunc значение nullptr
46     Записывает в dpSetCorrectionPass1Func значение nullptr
47     Записывает в dpSetFlipWarpmeshVerticesYFunc значение nullptr
48     Записывает в dpSetFlipWarpmeshTexcoordsVFunc значение nullptr
49     Записывает в dpPreDrawFunc значение nullptr
50     Записывает в dpPostDrawFunc значение nullptr
51     Записывает в dpGetOrientationFunc значение nullptr
53     Вызывает FPlatformProcess::FreeDllHandle(DllHandle)
54     Записывает в DllHandle значение nullptr
55     Записывает в bInitializeOnce значение false
```

<a id="sym-810322"></a>

## DisplayClusterProjectionDomeprojectionLibraryDX11::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionLibraryDX11.cpp, строка 60 · function

```
bool DisplayClusterProjectionDomeprojectionLibraryDX11::Initialize()
```

AST · строки 60–152

```
62 Если (!DllHandle)
64   Объявляет — FScopeLock lock(&CritSec);
66   Если (!DllHandle && !bInitializeOnce)
68     Записывает в bInitializeOnce значение true
71     Объявляет — const FString DllPath = DisplayClusterHelpers::filesystem::GetFullPathForThirdPartyDLL(DisplayClusterProjectionStrings::ThirdParty::DLL::DomeprojectionDX11);
72     Объявляет — const FString DllDirectory = FPaths::GetPath(DllPath);
74     Вызывает FPlatformProcess::PushDllDirectory(*DllDirectory)
75     Записывает в DllHandle значение FPlatformProcess::GetDllHandle(*DllPath)
76     Вызывает FPlatformProcess::PopDllDirectory(*DllDirectory)
78     Если (DllHandle)
80       Объявляет — const FString StrOk(TEXT("ok"));
81       Объявляет — const FString StrFail(TEXT("NOT FOUND!"));
84       Записывает в dpCreateContextFunc значение (dpCreateContextD3D11)FPlatformProcess::GetDllExport((HMODULE)DllHandle, TEXT("dpCreateContextD3D11"))
85       Вызывает check(dpCreateContextFunc)
86       Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "Domeprojection API: %ls - %ls.", TEXT("dpCreateContextD3D11"), dpCreateContextFunc ? *StrOk : *StrFail)
89       Записывает в dpDestroyContextFunc значение (dpDestroyContextD3D11)FPlatformProcess::GetDllExport((HMODULE)DllHandle, TEXT("dpDestroyContextD3D11"))
90       Вызывает check(dpDestroyContextFunc)
91       Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "Domeprojection API: %ls - %ls.", TEXT("dpDestroyContextD3D11"), dpDestroyContextFunc ? *StrOk : *StrFail)
94       Записывает в dpLoadConfigurationFromFileFunc значение (dpLoadConfigurationFromFileD3D11)FPlatformProcess::GetDllExport((HMODULE)DllHandle, TEXT("dpLoadConfigurationFromFileD3D11"))
95       Вызывает check(dpLoadConfigurationFromFileFunc)
96       Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "Domeprojection API: %ls - %ls.", TEXT("dpLoadConfigurationFromFileD3D11"), dpLoadConfigurationFromFileFunc ? *StrOk : *StrFail)
99       Записывает в dpSetClippingPlanesFunc значение (dpSetClippingPlanesD3D11)FPlatformProcess::GetDllExport((HMODULE)DllHandle, TEXT("dpSetClippingPlanesD3D11"))
100       Вызывает check(dpSetClippingPlanesFunc)
101       Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "Domeprojection API: %ls - %ls.", TEXT("dpSetClippingPlanesD3D11"), dpSetClippingPlanesFunc ? *StrOk : *StrFail)
104       Записывает в dpSetActiveChannelFunc значение (dpSetActiveChannelD3D11)FPlatformProcess::GetDllExport((HMODULE)DllHandle, TEXT("dpSetActiveChannelD3D11"))
105       Вызывает check(dpSetActiveChannelFunc)
106       Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "Domeprojection API: %ls - %ls.", TEXT("dpSetActiveChannelD3D11"), dpSetActiveChannelFunc ? *StrOk : *StrFail)
109       Записывает в dpSetCorrectionPassFunc значение (dpSetCorrectionPassD3D11)FPlatformProcess::GetDllExport((HMODULE)DllHandle, TEXT("dpSetCorrectionPassD3D11"))
110       Вызывает check(dpSetCorrectionPassFunc)
111       Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "Domeprojection API: %ls - %ls.", TEXT("dpSetCorrectionPassD3D11"), dpSetCorrectionPassFunc ? *StrOk : *StrFail)
114       Записывает в dpSetCorrectionPass1Func значение (dpSetCorrectionPassD3D11_1)FPlatformProcess::GetDllExport((HMODULE)DllHandle, TEXT("dpSetCorrectionPassD3D11_1"))
115       Вызывает check(dpSetCorrectionPass1Func)
116       Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "Domeprojection API: %ls - %ls.", TEXT("dpSetCorrectionPassD3D11_1"), dpSetCorrectionPass1Func ? *StrOk : *StrFail)
119       Записывает в dpSetFlipWarpmeshVerticesYFunc значение (dpSetFlipWarpmeshVerticesYD3D11)FPlatformProcess::GetDllExport((HMODULE)DllHandle, TEXT("dpSetFlipWarpmeshVerticesYD3D11"))
120       Вызывает check(dpSetFlipWarpmeshVerticesYFunc)
121       Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "Domeprojection API: %ls - %ls.", TEXT("dpSetFlipWarpmeshVerticesYD3D11"), dpSetFlipWarpmeshVerticesYFunc ? *StrOk : *StrFail)
124       Записывает в dpSetFlipWarpmeshTexcoordsVFunc значение (dpSetFlipWarpmeshTexcoordsVD3D11)FPlatformProcess::GetDllExport((HMODULE)DllHandle, TEXT("dpSetFlipWarpmeshTexcoordsVD3D11"))
125       Вызывает check(dpSetFlipWarpmeshTexcoordsVFunc)
126       Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "Domeprojection API: %ls - %ls.", TEXT("dpSetFlipWarpmeshTexcoordsVD3D11"), dpSetFlipWarpmeshTexcoordsVFunc ? *StrOk : *StrFail)
129       Записывает в dpPreDrawFunc значение (dpPreDrawD3D11_1)FPlatformProcess::GetDllExport((HMODULE)DllHandle, TEXT("dpPreDrawD3D11_1"))
130       Вызывает check(dpPreDrawFunc)
131       Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "Domeprojection API: %ls - %ls.", TEXT("dpPreDrawD3D11_1"), dpPreDrawFunc ? *StrOk : *StrFail)
134       Записывает в dpPostDrawFunc значение (dpPostDrawD3D11)FPlatformProcess::GetDllExport((HMODULE)DllHandle, TEXT("dpPostDrawD3D11"))
135       Вызывает check(dpPostDrawFunc)
136       Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "Domeprojection API: %ls - %ls.", TEXT("dpPostDrawD3D11"), dpPostDrawFunc ? *StrOk : *StrFail)
139       Записывает в dpGetOrientationFunc значение (dpGetOrientation)FPlatformProcess::GetDllExport((HMODULE)DllHandle, TEXT("dpGetOrientation"))
140       Вызывает check(dpGetOrientationFunc)
141       Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "Domeprojection API: %ls - %ls.", TEXT("dpGetOrientation"), dpGetOrientationFunc ? *StrOk : *StrFail)
143     Иначе
145       Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Error, "Couldn't initialize Domeprojection API. No <%ls> library found.", *DllPath)
146       Возвращает false
151 Возвращает DllHandle != nullptr
```

<a id="sym-810323"></a>

## DisplayClusterProjectionDomeprojectionLibraryDX11::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionLibraryDX11.h, строка 16 · prototype

```
bool DisplayClusterProjectionDomeprojectionLibraryDX11::Initialize()
```

[Разбор связанной реализации](symbols-0811.md#sym-810322)

<a id="sym-810324"></a>

## DisplayClusterProjectionDomeprojectionLibraryDX11::Release

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionLibraryDX11.h, строка 17 · prototype

```
void DisplayClusterProjectionDomeprojectionLibraryDX11::Release()
```

[Разбор связанной реализации](symbols-0811.md#sym-810321)

<a id="sym-810325"></a>

## FDisplayClusterProjectionDomeprojectionPolicyDX11::FDisplayClusterProjectionDomeprojectionPolicyDX11

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionPolicyDX11.h, строка 18 · function

```
FDisplayClusterProjectionDomeprojectionPolicyDX11::FDisplayClusterProjectionDomeprojectionPolicyDX11(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 18–20

```
19 Инициализирует — : FDisplayClusterProjectionDomeprojectionPolicyBase(ProjectionPolicyId, InConfigurationProjectionPolicy)
20 Пустое тело функции.
```

<a id="sym-810326"></a>

## FDisplayClusterProjectionDomeprojectionPolicyDX11::CreateViewAdapter

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionPolicyDX11.h, строка 23 · function

```
TUniquePtr<FDisplayClusterProjectionDomeprojectionViewAdapterBase> FDisplayClusterProjectionDomeprojectionPolicyDX11::CreateViewAdapter(const FDisplayClusterProjectionDomeprojectionViewAdapterBase::FInitParams & InitParams)
```

AST · строки 23–27

```
25 Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Verbose, "Instantiating Domeprojection DX11 viewport adapter...")
26 Возвращает MakeUnique<FDisplayClusterProjectionDomeprojectionViewAdapterDX11>(InitParams)
```

<a id="sym-810327"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterDX11::FDisplayClusterProjectionDomeprojectionViewAdapterDX11

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionViewAdapterDX11.cpp, строка 23 · function

```
FDisplayClusterProjectionDomeprojectionViewAdapterDX11::FDisplayClusterProjectionDomeprojectionViewAdapterDX11(const FDisplayClusterProjectionDomeprojectionViewAdapterBase::FInitParams & InitParams)
```

AST · строки 23–29

```
24 Инициализирует — : FDisplayClusterProjectionDomeprojectionViewAdapterBase(InitParams)
26 Вызывает check(InitParams.NumViews > 0)
28 Вызывает Views.AddDefaulted(InitParams.NumViews)
```

<a id="sym-810328"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterDX11::~FDisplayClusterProjectionDomeprojectionViewAdapterDX11

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionViewAdapterDX11.cpp, строка 31 · function

```
FDisplayClusterProjectionDomeprojectionViewAdapterDX11::~FDisplayClusterProjectionDomeprojectionViewAdapterDX11()
```

AST · строки 31–39

```
33 Перебор — for (FViewData& It : Views)
35   Вызывает It.Release(DllAccessCS)
38 Вызывает Views.Empty()
```

<a id="sym-810329"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterDX11::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionViewAdapterDX11.cpp, строка 41 · function

```
bool FDisplayClusterProjectionDomeprojectionViewAdapterDX11::Initialize(IDisplayClusterViewport * InViewport,const FString & InFile)
```

AST · строки 41–54

```
43 Объявляет — bool bResult = true;
45 Перебор — for (FViewData& ViewIt : Views)
47   Если (!ViewIt.Initialize(InViewport, InFile, DllAccessCS))
49     Записывает в bResult значение false
53 Возвращает bResult
```

<a id="sym-810330"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterDX11::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionViewAdapterDX11.cpp, строка 57 · function

```
bool FDisplayClusterProjectionDomeprojectionViewAdapterDX11::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,const uint32 Channel,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float NCP,const float FCP)
```

AST · строки 57–107

```
59 Вызывает check(GDynamicRHI)
60 Если (!GDynamicRHI)
62   Возвращает false
65 Объявляет — ID3D11Device* D3D11Device = GetID3D11DynamicRHI()->RHIGetDevice();
66 Если (!D3D11Device)
68   Возвращает false
71 Если (InContextNum >= (uint32)(Views.Num()))
73   Вызывает Views.AddDefaulted(InContextNum - Views.Num() + 1)
76 Записывает в ZNear значение NCP
77 Записывает в ZFar значение FCP
79 Объявляет — const auto InContext = InViewport->GetContexts()[InContextNum];
80 Объявляет — const auto InViewportSize = InContext.ContextSize;
82 Объявляет — const float WorldScale = WorldToMeters / 1000.0f;
84 Объявляет — dpVec3f Eyepoint(InOutViewLocation.Y / WorldScale, InOutViewLocation.Z / WorldScale, -InOutViewLocation.X / WorldScale);
85 Объявляет — dpVec3f Orientation;
88 Объявляет — FScopeLock lock(&DllAccessCS);
90 Вызывает check(DisplayClusterProjectionDomeprojectionLibraryDX11::dpSetActiveChannelFunc)
91 Вызывает DisplayClusterProjectionDomeprojectionLibraryDX11::dpSetActiveChannelFunc(Views[InContextNum].Context, Channel, D3D11Device, InViewportSize.X, InViewportSize.Y)
93 Вызывает check(DisplayClusterProjectionDomeprojectionLibraryDX11::dpPreDrawFunc)
94 Вызывает DisplayClusterProjectionDomeprojectionLibraryDX11::dpPreDrawFunc(Views[InContextNum].Context, Eyepoint, &Views[InContextNum].Camera)
96 Вызывает check(DisplayClusterProjectionDomeprojectionLibraryDX11::dpGetOrientationFunc)
97 Вызывает DisplayClusterProjectionDomeprojectionLibraryDX11::dpGetOrientationFunc(Views[InContextNum].Camera.dir, Views[InContextNum].Camera.up, &Orientation)
101 Записывает в InOutViewLocation значение FVector(-Views[InContextNum].Camera.position.z * WorldScale, Views[InContextNum].Camera.position.x * WorldScale, Views[InContextNum].Camera.position.y * WorldScale)
104 Записывает в InOutViewRotation значение FRotator(Orientation.y, Orientation.x, -Orientation.z)
106 Возвращает true
```

<a id="sym-810331"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterDX11::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionViewAdapterDX11.cpp, строка 109 · function

```
bool FDisplayClusterProjectionDomeprojectionViewAdapterDX11::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,const uint32 Channel,FMatrix & OutPrjMatrix)
```

AST · строки 109–123

```
111 Вызывает check(Views.Num() > (int32)InContextNum)
114 Объявляет — const float Left = Views[InContextNum].Camera.tanLeft;
115 Объявляет — const float Right = Views[InContextNum].Camera.tanRight;
116 Объявляет — const float Bottom = Views[InContextNum].Camera.tanBottom;
117 Объявляет — const float Top = Views[InContextNum].Camera.tanTop;
119 Вызывает InViewport->CalculateProjectionMatrix(InContextNum, Left, Right, Top, Bottom, ZNear, ZFar, false)
120 Записывает в OutPrjMatrix значение InViewport->GetContexts()[InContextNum].ProjectionMatrix
122 Возвращает true
```

<a id="sym-810332"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterDX11::ImplApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionViewAdapterDX11.cpp, строка 125 · function

```
bool FDisplayClusterProjectionDomeprojectionViewAdapterDX11::ImplApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,uint32 InContextNum,const uint32 Channel,FRHITexture * InputTextures,FRHITexture * OutputTextures)
```

AST · строки 125–178

```
127 Если (!IsRHID3D11())
129   Возвращает false
132 Объявляет — ID3D11DynamicRHI* D3D11RHI = GetID3D11DynamicRHI();
134 Объявляет — ID3D11ShaderResourceView* SrcTextureSRVD3D11 = D3D11RHI->RHIGetShaderResourceView(InputTextures);
135 Объявляет — ID3D11RenderTargetView* DstTextureRTV = D3D11RHI->RHIGetRenderTargetView(OutputTextures);
136 Если (!(SrcTextureSRVD3D11 && DstTextureRTV))
138   Возвращает false
141 Объявляет — const FIntPoint InViewportSize = InputTextures->GetSizeXY();
143 Объявляет — D3D11_VIEWPORT RenderViewportData;
144 Записывает в RenderViewportData.MinDepth значение 0.0f
145 Записывает в RenderViewportData.MaxDepth значение 1.0f
146 Записывает в RenderViewportData.Width значение static_cast<float>(InViewportSize.X)
147 Записывает в RenderViewportData.Height значение static_cast<float>(InViewportSize.Y)
148 Записывает в RenderViewportData.TopLeftX значение 0.0f
149 Записывает в RenderViewportData.TopLeftY значение 0.0f
151 Объявляет — FD3D11Device* D3D11Device = GetID3D11DynamicRHI()->RHIGetDevice();
152 Объявляет — FD3D11DeviceContext* DeviceContext = GetID3D11DynamicRHI()->RHIGetDeviceContext();
153 Если (D3D11Device && DeviceContext)
155   Вызывает DeviceContext->RSSetViewports(1, &RenderViewportData)
156   Вызывает DeviceContext->OMSetRenderTargets(1, &DstTextureRTV, nullptr)
157   Вызывает DeviceContext->Flush()
161   Объявляет — FScopeLock lock(&DllAccessCS);
163   Вызывает check(DisplayClusterProjectionDomeprojectionLibraryDX11::dpPostDrawFunc)
164   Объявляет — dpResult Result = DisplayClusterProjectionDomeprojectionLibraryDX11::dpPostDrawFunc(Views[InContextNum].Context, SrcTextureSRVD3D11, DeviceContext);
166   Если (Result != dpNoError)
168     Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Error, "Domeprojection couldn't perform rendering operation")
169     Возвращает false
172   Возвращает true
176 Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Error, "UE couldn't perform domeprojection rendering on current render device")
177 Возвращает false
```

<a id="sym-810333"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterDX11::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionViewAdapterDX11.cpp, строка 180 · function

```
bool FDisplayClusterProjectionDomeprojectionViewAdapterDX11::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy,const uint32 Channel)
```

AST с фрагментами · строки 180–222

```
182 Вызывает check(IsInRenderingThread())
184 Если (!GEngine)
186   Возвращает false
190 Объявляет — TArray<FRHITexture*> InputTextures, OutputTextures;
192 Если (!InViewportProxy->GetResources_RenderThread(EDisplayClusterViewportResourceType::InputShaderResource, InputTextures))
195   Возвращает false
200 Если (!InViewportProxy->GetResources_RenderThread(EDisplayClusterViewportResourceType::AfterWarpBlendTargetableResource, OutputTextures))
202   Возвращает false
205 Вызывает check(InputTextures.Num() == OutputTextures.Num())
206 Вызывает check(InViewportProxy->GetContexts_RenderThread().Num() == InputTextures.Num())
209 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
211 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay EasyBlend::Render)
211 Операция — ;
212 Цикл — for (int32 ContextNum = 0; ContextNum < InputTextures.Num(); ContextNum++)
214   Если (!ImplApplyWarpBlend_RenderThread(RHICmdList, ContextNum, Channel, InputTextures[ContextNum], OutputTextures[ContextNum]))
216     Возвращает false
221 Возвращает true
```

<a id="sym-810334"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterDX11::FViewData::Release

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionViewAdapterDX11.cpp, строка 224 · function

```
void FDisplayClusterProjectionDomeprojectionViewAdapterDX11::FViewData::Release(FCriticalSection & InDllAccessCS)
```

Границы Ctags · строки 224–232

```
226 Если (Context != nullptr)
228   Объявляет — FScopeLock lock(&InDllAccessCS);
229   Вызывает DisplayClusterProjectionDomeprojectionLibraryDX11::dpDestroyContextFunc(Context)
230   Записывает в Context значение nullptr
```

<a id="sym-810335"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterDX11::FViewData::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionViewAdapterDX11.cpp, строка 234 · function

```
bool FDisplayClusterProjectionDomeprojectionViewAdapterDX11::FViewData::Initialize(IDisplayClusterViewport * InViewport,const FString & InFile,FCriticalSection & InDllAccessCS)
```

Границы Ctags · строки 234–284

```
237 Объявляет — FScopeLock lock(&InDllAccessCS);
239 Если (!DisplayClusterProjectionDomeprojectionLibraryDX11::Initialize())
241   Если (!FDisplayClusterProjectionPolicyBase::IsEditorOperationMode(InViewport))
243     Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Error, "Couldn't link to the Domeprojection DLL")
246   Возвращает false
249 Если (InFile.IsEmpty())
251   Если (!FDisplayClusterProjectionPolicyBase::IsEditorOperationMode(InViewport))
253     Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Error, "File name is empty")
256   Возвращает false
259 Вызывает check(GDynamicRHI)
261 Объявляет — dpResult Result = DisplayClusterProjectionDomeprojectionLibraryDX11::dpCreateContextFunc(&Context, GetID3D11DynamicRHI()->RHIGetDevice(), DP_PLUGIN_ID);
262 Если (Result != dpNoError)
264   Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Error, "Couldn't initialize Domeprojection context")
265   Возвращает false
269 Если (!FPaths::FileExists(InFile))
271   Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Error, "File '%ls' not found", *InFile)
272   Возвращает false
276 Записывает в Result значение DisplayClusterProjectionDomeprojectionLibraryDX11::dpLoadConfigurationFromFileFunc(Context, TCHAR_TO_ANSI(*InFile))
277 Если (Result != dpNoError)
279   Вызывает UE_LOGF(LogDisplayClusterProjectionDomeprojection, Error, "Loading configuration from %ls failed with %d", *InFile, Result)
280   Возвращает false
283 Возвращает true
```

<a id="sym-810336"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterDX11::FDisplayClusterProjectionDomeprojectionViewAdapterDX11

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionViewAdapterDX11.h, строка 19 · prototype

```
FDisplayClusterProjectionDomeprojectionViewAdapterDX11::FDisplayClusterProjectionDomeprojectionViewAdapterDX11(const FDisplayClusterProjectionDomeprojectionViewAdapterBase::FInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0811.md#sym-810327)

<a id="sym-810337"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterDX11::~FDisplayClusterProjectionDomeprojectionViewAdapterDX11

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionViewAdapterDX11.h, строка 20 · prototype

```
FDisplayClusterProjectionDomeprojectionViewAdapterDX11::~FDisplayClusterProjectionDomeprojectionViewAdapterDX11()
```

[Разбор связанной реализации](symbols-0811.md#sym-810328)

<a id="sym-810338"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterDX11::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionViewAdapterDX11.h, строка 23 · prototype

```
bool FDisplayClusterProjectionDomeprojectionViewAdapterDX11::Initialize(IDisplayClusterViewport * InViewport,const FString & File)
```

[Разбор связанной реализации](symbols-0811.md#sym-810329)

<a id="sym-810339"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterDX11::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionViewAdapterDX11.h, строка 29 · prototype

```
bool FDisplayClusterProjectionDomeprojectionViewAdapterDX11::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,const uint32 Channel,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float NCP,const float FCP)
```

[Разбор связанной реализации](symbols-0811.md#sym-810330)

Комментарий исходника

```

IDisplayClusterProjectionPolicy
```

<a id="sym-810340"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterDX11::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionViewAdapterDX11.h, строка 30 · prototype

```
bool FDisplayClusterProjectionDomeprojectionViewAdapterDX11::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,const uint32 Channel,FMatrix & OutPrjMatrix)
```

[Разбор связанной реализации](symbols-0811.md#sym-810331)

<a id="sym-810341"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterDX11::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionViewAdapterDX11.h, строка 31 · prototype

```
bool FDisplayClusterProjectionDomeprojectionViewAdapterDX11::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy,const uint32 Channel)
```

[Разбор связанной реализации](symbols-0811.md#sym-810333)

<a id="sym-810342"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterDX11::ImplApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionViewAdapterDX11.h, строка 34 · prototype

```
bool FDisplayClusterProjectionDomeprojectionViewAdapterDX11::ImplApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,uint32 ContextNum,const uint32 Channel,FRHITexture * InputTextures,FRHITexture * OutputTextures)
```

[Разбор связанной реализации](symbols-0811.md#sym-810332)

<a id="sym-810343"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterDX11::FViewData::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionViewAdapterDX11.h, строка 43 · prototype

```
bool FDisplayClusterProjectionDomeprojectionViewAdapterDX11::FViewData::Initialize(IDisplayClusterViewport * InViewport,const FString & InFile,FCriticalSection & DllAccessCS)
```

[Разбор связанной реализации](symbols-0811.md#sym-810335)

<a id="sym-810344"></a>

## FDisplayClusterProjectionDomeprojectionViewAdapterDX11::FViewData::Release

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Domeprojection/Windows/DX11/DisplayClusterProjectionDomeprojectionViewAdapterDX11.h, строка 44 · prototype

```
void FDisplayClusterProjectionDomeprojectionViewAdapterDX11::FViewData::Release(FCriticalSection & DllAccessCS)
```

[Разбор связанной реализации](symbols-0811.md#sym-810334)

<a id="sym-810345"></a>

## UE::DisplayCluster::Projection::EasyBlend::FindRHIViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 36 · function

```
FRHIViewport * UE::DisplayCluster::Projection::EasyBlend::FindRHIViewport(IDisplayClusterViewport * InViewport)
```

AST · строки 36–54

```
38 Объявляет — UWorld* World = InViewport ? InViewport->GetConfiguration().GetCurrentWorld() : nullptr;
39 Объявляет — UGameViewportClient* ViewportClient = World ? World->GetGameViewport() : nullptr;
40 Если (FSceneViewport* SceneViewport = ViewportClient ? ViewportClient->GetGameViewport() : nullptr)
42   Объявляет — const TSharedPtr<SWindow> SlateWindow = SceneViewport ? SceneViewport->FindWindow() : nullptr;
43   Если (SlateWindow.IsValid())
45     Объявляет — FSlateRenderer* SlateRenderer = FSlateApplication::Get().GetRenderer();
46     Если (void* ViewportResource = SlateRenderer ? SlateRenderer->GetViewportResource(*SlateWindow) : nullptr)
48       Возвращает static_cast<FRHIViewport*>(ViewportResource)
53 Возвращает nullptr
```

<a id="sym-810346"></a>

## IDisplayClusterProjectionEasyBlendPolicyViewData::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 60 · function

```
TSharedPtr<IDisplayClusterProjectionEasyBlendPolicyViewData,ESPMode::ThreadSafe> IDisplayClusterProjectionEasyBlendPolicyViewData::Create(const FDisplayClusterProjectionEasyBlendPolicyConfiguration & InEasyBlendConfiguration)
```

AST · строки 60–89

```
62 Если (!FDisplayClusterProjectionEasyBlendPolicy::IsEasyBlendSupported())
64   Возвращает nullptr
67 Объявляет — const ERHIInterfaceType RHIType = RHIGetInterfaceType();
69 Ветка препроцессора — #if PLATFORM_WINDOWS
70   Если (RHIType == ERHIInterfaceType::D3D11)
72     Объявляет — TSharedPtr<FDisplayClusterProjectionEasyBlendPolicyViewDataDX11, ESPMode::ThreadSafe> ViewData = MakeShared<FDisplayClusterProjectionEasyBlendPolicyViewDataDX11, ESPMode::ThreadSafe>();
73     Если (ViewData->Initialize(InEasyBlendConfiguration))
75       Возвращает ViewData
78   Иначе
78     Если (RHIType == ERHIInterfaceType::D3D12)
80       Объявляет — TSharedPtr<FDisplayClusterProjectionEasyBlendPolicyViewDataDX12, ESPMode::ThreadSafe> ViewData = MakeShared<FDisplayClusterProjectionEasyBlendPolicyViewDataDX12, ESPMode::ThreadSafe>();
81       Если (ViewData->Initialize(InEasyBlendConfiguration))
83         Возвращает ViewData
88 Возвращает nullptr
```

<a id="sym-810347"></a>

## FDisplayClusterProjectionEasyBlendPolicy::IsEasyBlendSupported

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 94 · function

```
bool FDisplayClusterProjectionEasyBlendPolicy::IsEasyBlendSupported()
```

AST · строки 94–125

```
96 Объявляет — const ERHIInterfaceType RHIType = RHIGetInterfaceType();
98 Ветка препроцессора — #if PLATFORM_WINDOWS
99   Если (RHIType == ERHIInterfaceType::D3D11)
102     Если (FDisplayClusterProjectionEasyBlendLibraryDX11::Get()->IsInitialized())
104       Возвращает true
107   Иначе
107     Если (RHIType == ERHIInterfaceType::D3D12)
110       Если (FDisplayClusterProjectionEasyBlendLibraryDX12::Get()->IsInitialized())
112         Возвращает true
117 Объявляет — static bool bIsEasyBlendSupportedLogOnce = false;
118 Если (!bIsEasyBlendSupportedLogOnce)
120   Записывает в bIsEasyBlendSupportedLogOnce значение true
121   Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "An error occurred during EasyBlend initialization : %ls RHI not supported", GDynamicRHI->GetName())
124 Возвращает false
```

<a id="sym-810348"></a>

## FDisplayClusterProjectionEasyBlendPolicy::FDisplayClusterProjectionEasyBlendPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 127 · function

```
FDisplayClusterProjectionEasyBlendPolicy::FDisplayClusterProjectionEasyBlendPolicy(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 127–131

```
128 Инициализирует — : FDisplayClusterProjectionPolicyBase(ProjectionPolicyId, InConfigurationProjectionPolicy)
130 Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Verbose, "Instantiating projection policy <%ls> id='%ls' for RHI %ls", *GetType(), *ProjectionPolicyId, GDynamicRHI->GetName())
```

<a id="sym-810349"></a>

## FDisplayClusterProjectionEasyBlendPolicy::~FDisplayClusterProjectionEasyBlendPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 133 · function

```
FDisplayClusterProjectionEasyBlendPolicy::~FDisplayClusterProjectionEasyBlendPolicy()
```

Передаёт управление ImplRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает ImplRelease()
```

<a id="sym-810350"></a>

## FDisplayClusterProjectionEasyBlendPolicy::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 138 · function

```
bool FDisplayClusterProjectionEasyBlendPolicy::HandleStartScene(IDisplayClusterViewport * InViewport)
```

AST · строки 138–167

```
140 Вызывает check(IsInGameThread())
141 Вызывает check(InViewport)
143 Вызывает PolicyViewData.Reset()
145 Если (!EasyBlendConfiguration.Initialize(GetParameters(), InViewport))
147   Возвращает false
151 Вызывает InitializeOriginComponent(InViewport, EasyBlendConfiguration.OriginCompId)
153 Записывает в PolicyViewData значение IDisplayClusterProjectionEasyBlendPolicyViewData::Create(EasyBlendConfiguration)
154 Если (!PolicyViewData.IsValid())
157   Вызывает EasyBlendConfiguration.RaiseInvalidConfigurationFlag()
159   Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "An error occurred during EasyBlend viewport '%ls' initialization", *InViewport->GetId())
161   Возвращает false
164 Вызывает PolicyViewInfo.AddDefaulted(2)
166 Возвращает true
```

<a id="sym-810351"></a>

## FDisplayClusterProjectionEasyBlendPolicy::HandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 169 · function

```
void FDisplayClusterProjectionEasyBlendPolicy::HandleEndScene(IDisplayClusterViewport * InViewport)
```

AST · строки 169–174

```
171 Вызывает check(IsInGameThread())
173 Вызывает ImplRelease()
```

<a id="sym-810352"></a>

## FDisplayClusterProjectionEasyBlendPolicy::UpdateProxyData

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 176 · function

```
void FDisplayClusterProjectionEasyBlendPolicy::UpdateProxyData(IDisplayClusterViewport * InViewport)
```

AST · строки 176–190

```
178 Объявляет — using namespace UE::DisplayCluster::Projection::EasyBlend;
179 Объявляет — TArray<FDisplayClusterProjectionEasyBlendPolicyViewInfo> NewPolicyViewInfo = PolicyViewInfo;
182 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterProjectionEasyBlendPolicy_UpdateProxyData)( [InProjectionPolicy = SharedThis(this), InPolicyViewData = PolicyViewData, InPolicyViewInfo = std::move(NewPolicyViewInfo), InRHIViewportProxy = FindRHIViewport(InViewport)](FRHICommandListImmediate& RHICmdList) { // Update rendering thread resoures InProjectionPolicy->RHIViewportProxy = InRHIViewportProxy; InProjectionPolicy->PolicyViewDataProxy = InPolicyViewData; InProjectionPolicy->PolicyViewInfoProxy = InPolicyViewInfo; })
```

<a id="sym-810353"></a>

## FDisplayClusterProjectionEasyBlendPolicy::UpdateProxyData::__anon9d5c02dc0102

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 184 · function

```
FDisplayClusterProjectionEasyBlendPolicy::UpdateProxyData::__anon9d5c02dc0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 184–189

```
183 Захват лямбды — [InProjectionPolicy = SharedThis(this), InPolicyViewData = PolicyViewData, InPolicyViewInfo = std::move(NewPolicyViewInfo), InRHIViewportProxy = FindRHIViewport(InViewport)]
186 Записывает в InProjectionPolicy->RHIViewportProxy значение InRHIViewportProxy
187 Записывает в InProjectionPolicy->PolicyViewDataProxy значение InPolicyViewData
188 Записывает в InProjectionPolicy->PolicyViewInfoProxy значение InPolicyViewInfo
```

<a id="sym-810354"></a>

## FDisplayClusterProjectionEasyBlendPolicy::ImplRelease

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 192 · function

```
void FDisplayClusterProjectionEasyBlendPolicy::ImplRelease()
```

AST · строки 192–200

```
194 Вызывает ReleaseOriginComponent()
196 Вызывает PolicyViewData.Reset()
197 Вызывает PolicyViewInfo.Reset()
199 Вызывает ReleasePreviewMeshComponent()
```

<a id="sym-810355"></a>

## FDisplayClusterProjectionEasyBlendPolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 202 · function

```
const FString & FDisplayClusterProjectionEasyBlendPolicy::GetType() const
```

Границы Ctags · строки 202–206

```
204 Объявляет — static const FString Type(DisplayClusterProjectionStrings::projection::EasyBlend);
205 Возвращает Type
```

<a id="sym-810356"></a>

## FDisplayClusterProjectionEasyBlendPolicy::IsWarpBlendSupported

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 208 · function

```
bool FDisplayClusterProjectionEasyBlendPolicy::IsWarpBlendSupported(const IDisplayClusterViewport * InViewport) const
```

Возвращает результат PolicyViewData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает PolicyViewData.IsValid()
```

<a id="sym-810357"></a>

## FDisplayClusterProjectionEasyBlendPolicy::IsWarpBlendSupported_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 213 · function

```
bool FDisplayClusterProjectionEasyBlendPolicy::IsWarpBlendSupported_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy) const
```

Возвращает результат PolicyViewDataProxy.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает PolicyViewDataProxy.IsValid()
```

<a id="sym-810358"></a>

## FDisplayClusterProjectionEasyBlendPolicy::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 218 · function

```
void FDisplayClusterProjectionEasyBlendPolicy::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy)
```

AST · строки 218–247

```
220 Вызывает check(IsInRenderingThread())
221 Вызывает check(InViewportProxy)
223 Если (!PolicyViewDataProxy.IsValid())
225   Завершает вызов без значения
229 Объявляет — TArray<FRHITexture*> InputTextures, OutputTextures;
230 Если (InViewportProxy->GetResources_RenderThread(EDisplayClusterViewportResourceType::InputShaderResource, InputTextures) && InViewportProxy->GetResources_RenderThread(EDisplayClusterViewportResourceType::AdditionalTargetableResource, OutputTextures))
233   Вызывает check(InputTextures.Num() == OutputTextures.Num())
234   Вызывает check(InViewportProxy->GetContexts_RenderThread().Num() == InputTextures.Num())
236   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDisplayClusterProjectionEasyBlendPolicy::ApplyWarpBlend_RenderThread)
239   Цикл — for (int32 ContextNum = 0; ContextNum < PolicyViewInfoProxy.Num(); ContextNum++)
241     Если (InputTextures.IsValidIndex(ContextNum) && OutputTextures.IsValidIndex(ContextNum))
243       Вызывает PolicyViewDataProxy->ApplyWarpBlend_RenderThread(RHICmdList, PolicyViewInfoProxy[ContextNum], InputTextures[ContextNum], OutputTextures[ContextNum], RHIViewportProxy)
```

<a id="sym-810359"></a>

## FDisplayClusterProjectionEasyBlendPolicy::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 249 · function

```
bool FDisplayClusterProjectionEasyBlendPolicy::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float NCP,const float FCP)
```

AST · строки 249–297

```
251 Вызывает check(IsInGameThread())
253 Если (!PolicyViewData.IsValid() || !PolicyViewInfo.IsValidIndex(InContextNum))
255   Возвращает false
258 Объявляет — FDisplayClusterProjectionEasyBlendPolicyViewInfo& InOutViewInfo = PolicyViewInfo[InContextNum];
261 Объявляет — const FVector InViewLocation = InOutViewLocation;
262 Объявляет — const FRotator InViewRotation = InOutViewRotation;
265 Записывает в InOutViewInfo.ViewLocation значение FVector( InViewLocation.Y, -InViewLocation.Z, InViewLocation.X )
270 Записывает в InOutViewInfo.ViewRotation значение FRotator( -InViewRotation.Pitch, InViewRotation.Yaw, InViewRotation.Roll )
276 Если (!PolicyViewData->CalculateWarpBlend(InOutViewInfo))
278   Если (!IsEditorOperationMode(InViewport))
280     Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Warning, "Couldn't compute view info for <%ls> viewport", *InViewport->GetId())
283   Возвращает false
287 Объявляет — const FRotator OutViewRotation = FRotator( -(float)InOutViewInfo.ViewRotation.Pitch, (float)InOutViewInfo.ViewRotation.Yaw, (float)InOutViewInfo.ViewRotation.Roll );
294 Записывает в InOutViewRotation значение OutViewRotation
296 Возвращает true
```

<a id="sym-810360"></a>

## FDisplayClusterProjectionEasyBlendPolicy::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 299 · function

```
bool FDisplayClusterProjectionEasyBlendPolicy::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

AST · строки 299–327

```
301 Вызывает check(IsInGameThread())
303 Если (!PolicyViewData.IsValid() || !PolicyViewInfo.IsValidIndex(InContextNum))
305   Возвращает false
308 Если (!InViewport || !InViewport->GetContexts().IsValidIndex(InContextNum))
310   Возвращает false
313 Объявляет — const FDisplayClusterViewport_Context& InContext = InViewport->GetContexts()[InContextNum];
315 Вызывает InViewport->CalculateProjectionMatrix( InContextNum, PolicyViewInfo[InContextNum].FrustumAngles.X, PolicyViewInfo[InContextNum].FrustumAngles.Y, PolicyViewInfo[InContextNum].FrustumAngles.Z, PolicyViewInfo[InContextNum].FrustumAngles.W, InContext.ProjectionData.ZNear, InContext.ProjectionData.ZFar, true )
324 Записывает в OutPrjMatrix значение InViewport->GetContexts()[InContextNum].ProjectionMatrix
326 Возвращает true
```

<a id="sym-810361"></a>

## FDisplayClusterProjectionEasyBlendPolicy::ReleasePreviewMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 329 · function

```
void FDisplayClusterProjectionEasyBlendPolicy::ReleasePreviewMeshComponent()
```

AST · строки 329–339

```
331 Объявляет — USceneComponent* PreviewMeshComp = PreviewMeshComponentRef.GetOrFindSceneComponent();
332 Если (PreviewMeshComp != nullptr)
334   Вызывает PreviewMeshComp->UnregisterComponent()
335   Вызывает PreviewMeshComp->DestroyComponent()
338 Вызывает PreviewMeshComponentRef.ResetSceneComponent()
```

<a id="sym-810362"></a>

## FDisplayClusterProjectionEasyBlendPolicy::HasPreviewMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 341 · function

```
bool FDisplayClusterProjectionEasyBlendPolicy::HasPreviewMesh(IDisplayClusterViewport * InViewport)
```

AST · строки 341–351

```
343 Если (EasyBlendConfiguration.bIsPreviewMeshEnabled && PolicyViewData.IsValid() && PolicyViewData->HasPreviewMesh())
345   Возвращает true
348 Вызывает ReleasePreviewMeshComponent()
350 Возвращает false
```

<a id="sym-810363"></a>

## FDisplayClusterProjectionEasyBlendPolicy::GetOrCreatePreviewMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.cpp, строка 353 · function

```
UMeshComponent * FDisplayClusterProjectionEasyBlendPolicy::GetOrCreatePreviewMeshComponent(IDisplayClusterViewport * InViewport,bool & bOutIsRootActorComponent)
```

AST · строки 353–410

```
355 Вызывает check(IsInGameThread())
357 Если (!HasPreviewMesh(InViewport))
359   Возвращает nullptr
363 Записывает в bOutIsRootActorComponent значение false
365 Объявляет — USceneComponent* OriginComp = GetPreviewMeshOriginComponent(InViewport);
368 Объявляет — USceneComponent* PreviewMeshComp = PreviewMeshComponentRef.GetOrFindSceneComponent();
369 Если (PreviewMeshComp != nullptr)
371   Объявляет — UProceduralMeshComponent* PreviewMesh = Cast<UProceduralMeshComponent>(PreviewMeshComp);
372   Если (PreviewMesh != nullptr)
375     Вызывает PreviewMesh->AttachToComponent(OriginComp, FAttachmentTransformRules(EAttachmentRule::KeepRelative, false))
376     Возвращает PreviewMesh
381 Объявляет — TSharedPtr<FDisplayClusterProjectionEasyBlendGeometryExportData, ESPMode::ThreadSafe> GeometryExportData = FDisplayClusterProjectionEasyBlendGeometryExportData::Create(PolicyViewData.ToSharedRef(), EasyBlendConfiguration);
382 Если (GeometryExportData.IsValid())
385   Объявляет — const FString CompName = FString::Printf(TEXT("EasyBlend_%s_impl"), *GetId());
388   Объявляет — UProceduralMeshComponent* MeshComp = NewObject<UProceduralMeshComponent>(OriginComp, FName(*CompName), EObjectFlags::RF_DuplicateTransient | RF_Transient | RF_TextExportTransient);
389   Если (MeshComp)
391     Вызывает MeshComp->RegisterComponent()
392     Вызывает MeshComp->AttachToComponent(OriginComp, FAttachmentTransformRules(EAttachmentRule::KeepRelative, false))
393     Вызывает MeshComp->CreateMeshSection(0, GeometryExportData->Vertices, GeometryExportData->Triangles, GeometryExportData->Normal, GeometryExportData->UV, TArray<FColor>(), TArray<FProcMeshTangent>(), false)
395     Ветка препроцессора — #if WITH_EDITOR
396       Вызывает MeshComp->SetIsVisualizationComponent(true)
400     Вызывает MeshComp->SetHiddenInGame(true)
403     Вызывает PreviewMeshComponentRef.SetSceneComponent(MeshComp)
405     Возвращает MeshComp
409 Возвращает nullptr
```

<a id="sym-810364"></a>

## FDisplayClusterProjectionEasyBlendPolicy::FDisplayClusterProjectionEasyBlendPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 20 · prototype

```
FDisplayClusterProjectionEasyBlendPolicy::FDisplayClusterProjectionEasyBlendPolicy(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810348)

<a id="sym-810365"></a>

## FDisplayClusterProjectionEasyBlendPolicy::~FDisplayClusterProjectionEasyBlendPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 21 · prototype

```
FDisplayClusterProjectionEasyBlendPolicy::~FDisplayClusterProjectionEasyBlendPolicy()
```

[Разбор связанной реализации](symbols-0811.md#sym-810349)

<a id="sym-810366"></a>

## FDisplayClusterProjectionEasyBlendPolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 25 · prototype

```
const FString & FDisplayClusterProjectionEasyBlendPolicy::GetType() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810355)

Комментарий исходника

```
~BEGIN IDisplayClusterProjectionPolicy
```

<a id="sym-810367"></a>

## FDisplayClusterProjectionEasyBlendPolicy::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 27 · prototype

```
bool FDisplayClusterProjectionEasyBlendPolicy::HandleStartScene(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810350)

<a id="sym-810368"></a>

## FDisplayClusterProjectionEasyBlendPolicy::HandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 28 · prototype

```
void FDisplayClusterProjectionEasyBlendPolicy::HandleEndScene(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810351)

<a id="sym-810369"></a>

## FDisplayClusterProjectionEasyBlendPolicy::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 30 · prototype

```
bool FDisplayClusterProjectionEasyBlendPolicy::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float NCP,const float FCP)
```

[Разбор связанной реализации](symbols-0811.md#sym-810359)

<a id="sym-810370"></a>

## FDisplayClusterProjectionEasyBlendPolicy::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 31 · prototype

```
bool FDisplayClusterProjectionEasyBlendPolicy::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

[Разбор связанной реализации](symbols-0811.md#sym-810360)

<a id="sym-810371"></a>

## FDisplayClusterProjectionEasyBlendPolicy::IsWarpBlendSupported

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 33 · prototype

```
bool FDisplayClusterProjectionEasyBlendPolicy::IsWarpBlendSupported(const IDisplayClusterViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810356)

<a id="sym-810372"></a>

## FDisplayClusterProjectionEasyBlendPolicy::IsWarpBlendSupported_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 34 · prototype

```
bool FDisplayClusterProjectionEasyBlendPolicy::IsWarpBlendSupported_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810357)

<a id="sym-810373"></a>

## FDisplayClusterProjectionEasyBlendPolicy::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 36 · prototype

```
void FDisplayClusterProjectionEasyBlendPolicy::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810358)

<a id="sym-810374"></a>

## FDisplayClusterProjectionEasyBlendPolicy::GetGeometryToMeters

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 38 · function

```
float FDisplayClusterProjectionEasyBlendPolicy::GetGeometryToMeters(const IDisplayClusterViewport * InViewport,const float InWorldToMeters) const
```

AST · строки 38–42

```
41 Возвращает EasyBlendConfiguration.GeometryScale
```

<a id="sym-810375"></a>

## FDisplayClusterProjectionEasyBlendPolicy::GetProjectionPolicyFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 44 · function

```
EDisplayClusterProjectionPolicyFlags FDisplayClusterProjectionEasyBlendPolicy::GetProjectionPolicyFlags(const IDisplayClusterViewport * InViewport,const uint32 InContextNum) const
```

AST · строки 44–49

```
46 Возвращает EDisplayClusterProjectionPolicyFlags::EnableFollowCameraFeature | EDisplayClusterProjectionPolicyFlags::UseEyeTracking | EDisplayClusterProjectionPolicyFlags::UseLocalSpace
```

<a id="sym-810376"></a>

## FDisplayClusterProjectionEasyBlendPolicy::GetOriginLocationOffsetInGeometryUnits

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 51 · function

```
FVector FDisplayClusterProjectionEasyBlendPolicy::GetOriginLocationOffsetInGeometryUnits(const IDisplayClusterViewport * InViewport) const
```

AST · строки 51–54

```
53 Возвращает EasyBlendConfiguration.OriginOffset
```

<a id="sym-810377"></a>

## FDisplayClusterProjectionEasyBlendPolicy::ShouldUseAdditionalTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 57 · function

```
bool FDisplayClusterProjectionEasyBlendPolicy::ShouldUseAdditionalTargetableResource(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–60

```
59 Возвращает true
```

<a id="sym-810378"></a>

## FDisplayClusterProjectionEasyBlendPolicy::UpdateProxyData

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 62 · prototype

```
void FDisplayClusterProjectionEasyBlendPolicy::UpdateProxyData(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810352)

<a id="sym-810379"></a>

## FDisplayClusterProjectionEasyBlendPolicy::HasPreviewMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 64 · prototype

```
bool FDisplayClusterProjectionEasyBlendPolicy::HasPreviewMesh(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810362)

<a id="sym-810380"></a>

## FDisplayClusterProjectionEasyBlendPolicy::GetOrCreatePreviewMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 65 · prototype

```
class:UMeshComponent * FDisplayClusterProjectionEasyBlendPolicy::GetOrCreatePreviewMeshComponent(IDisplayClusterViewport * InViewport,bool & bOutIsRootActorComponent)
```

[Разбор связанной реализации](symbols-0811.md#sym-810363)

<a id="sym-810381"></a>

## FDisplayClusterProjectionEasyBlendPolicy::IsEasyBlendSupported

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 70 · prototype

```
bool FDisplayClusterProjectionEasyBlendPolicy::IsEasyBlendSupported()
```

[Разбор связанной реализации](symbols-0811.md#sym-810347)

Комментарий исходника

```
Returns true if the current OS and RHI has an EasyBlend implementation.
```

<a id="sym-810382"></a>

## FDisplayClusterProjectionEasyBlendPolicy::ReleasePreviewMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 73 · prototype

```
void FDisplayClusterProjectionEasyBlendPolicy::ReleasePreviewMeshComponent()
```

[Разбор связанной реализации](symbols-0811.md#sym-810361)

<a id="sym-810383"></a>

## FDisplayClusterProjectionEasyBlendPolicy::ImplRelease

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicy.h, строка 74 · prototype

```
void FDisplayClusterProjectionEasyBlendPolicy::ImplRelease()
```

[Разбор связанной реализации](symbols-0811.md#sym-810354)

<a id="sym-810384"></a>

## FDisplayClusterProjectionEasyBlendPolicyConfiguration::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyConfiguration.cpp, строка 16 · function

```
bool FDisplayClusterProjectionEasyBlendPolicyConfiguration::Initialize(const TMap<FString,FString> & InParameters,IDisplayClusterViewport * InViewport)
```

AST · строки 16–123

```
18 Если (bInitializeOnce)
20   Возвращает !bInvalidConfiguration
23 Записывает в bInitializeOnce значение true
25 Вызывает check(InViewport)
27 Записывает в bInvalidConfiguration значение true
29 Объявляет — const FString InViewportId = InViewport->GetId();
30 Объявляет — const bool bEnableExtraLog = !FDisplayClusterProjectionPolicyBase::IsEditorOperationMode(InViewport);
33 Если (DisplayClusterHelpers::map::template ExtractValueFromString(InParameters, DisplayClusterProjectionStrings::cfg::easyblend::Origin, OriginCompId))
35   Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Verbose, "Viewport <%ls>: Projection parameter '%ls' - '%ls'", *InViewportId, DisplayClusterProjectionStrings::cfg::easyblend::Origin, *OriginCompId)
37 Иначе
39   Если (bEnableExtraLog)
41     Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "Viewport <%ls>: Projection parameter '%ls' not found", *InViewportId, DisplayClusterProjectionStrings::cfg::easyblend::Origin)
44   Возвращает false
47 Если (DisplayClusterHelpers::map::template ExtractValueFromString(InParameters, DisplayClusterProjectionStrings::cfg::mpcdi::EnablePreview, bIsPreviewMeshEnabled))
49   Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Verbose, "Viewport <%ls>: Projection parameter '%ls' - '%ls'", *InViewportId, DisplayClusterProjectionStrings::cfg::mpcdi::EnablePreview, *DisplayClusterHelpers::str::BoolToStr(bIsPreviewMeshEnabled))
54 Объявляет — FString InCalibrationFile;
55 Если (DisplayClusterHelpers::map::template ExtractValueFromString(InParameters, DisplayClusterProjectionStrings::cfg::easyblend::File, InCalibrationFile))
57   Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Verbose, "Viewport <%ls>: Projection parameter '%ls' - '%ls'", *InViewportId, DisplayClusterProjectionStrings::cfg::easyblend::File, *InCalibrationFile)
60   Если (InCalibrationFile.IsEmpty())
62     Если (bEnableExtraLog)
64       Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "EasyBlend calibration file is undefined (Empty)")
67     Возвращает false
71   Записывает в CalibrationFile значение DisplayClusterHelpers::filesystem::GetFullPathForConfigResource(InCalibrationFile)
72   Если (!FPaths::FileExists(CalibrationFile))
74     Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "EasyBlend calibration file not found at path '%ls'.", *InCalibrationFile)
76     Возвращает false
79 Иначе
81   Если (bEnableExtraLog)
83     Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "Viewport <%ls>: Projection parameter '%ls' not found", *InViewportId, DisplayClusterProjectionStrings::cfg::easyblend::File)
85   Возвращает false
89 Если (DisplayClusterHelpers::map::template ExtractValueFromString(InParameters, DisplayClusterProjectionStrings::cfg::easyblend::Scale, GeometryScale))
91   Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Verbose, "Viewport <%ls>: Projection parameter '%ls' - %f", *InViewportId, DisplayClusterProjectionStrings::cfg::easyblend::Scale, GeometryScale)
94   Если (GeometryScale <= 0.f)
96     Записывает в GeometryScale значение 1.f
99 Иначе
101   Если (bEnableExtraLog)
103     Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Log, "Viewport <%ls>: Projection parameter '%ls' not found", *InViewportId, DisplayClusterProjectionStrings::cfg::easyblend::Scale)
108 Если (DisplayClusterHelpers::map::template ExtractValueFromString(InParameters, DisplayClusterProjectionStrings::cfg::easyblend::OriginOffset, OriginOffset))
110   Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Verbose, "Viewport <%ls>: Projection parameter '%ls' - %ls", *InViewportId, DisplayClusterProjectionStrings::cfg::easyblend::OriginOffset, *OriginOffset.ToString())
112 Иначе
114   Если (bEnableExtraLog)
116     Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Log, "Viewport <%ls>: Projection parameter '%ls' not found", *InViewportId, DisplayClusterProjectionStrings::cfg::easyblend::OriginOffset)
120 Записывает в bInvalidConfiguration значение false
122 Возвращает true
```

<a id="sym-810385"></a>

## FDisplayClusterProjectionEasyBlendPolicyConfiguration::ToString

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyConfiguration.cpp, строка 126 · function

```
FString FDisplayClusterProjectionEasyBlendPolicyConfiguration::ToString(const bool bOnlyGeometryParameters) const
```

AST · строки 126–134

```
128 Вызывает check(!CalibrationFile.IsEmpty())
130 Возвращает FString::Printf(TEXT("%s='%s', %s=%f"), DisplayClusterProjectionStrings::cfg::easyblend::File, *CalibrationFile, DisplayClusterProjectionStrings::cfg::easyblend::Scale, GeometryScale )
```

<a id="sym-810386"></a>

## FDisplayClusterProjectionEasyBlendPolicyConfiguration::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyConfiguration.h, строка 16 · prototype

```
bool FDisplayClusterProjectionEasyBlendPolicyConfiguration::Initialize(const TMap<FString,FString> & InParameters,IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810384)

Комментарий исходника

```
Initialize exsyblend configuration from parameters.
```

<a id="sym-810387"></a>

## FDisplayClusterProjectionEasyBlendPolicyConfiguration::RaiseInvalidConfigurationFlag

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyConfiguration.h, строка 18 · function

```
void FDisplayClusterProjectionEasyBlendPolicyConfiguration::RaiseInvalidConfigurationFlag()
```

Выполняет присваивание bInvalidConfiguration из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в bInvalidConfiguration значение true
```

<a id="sym-810388"></a>

## FDisplayClusterProjectionEasyBlendPolicyConfiguration::ToString

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyConfiguration.h, строка 26 · prototype

```
FString FDisplayClusterProjectionEasyBlendPolicyConfiguration::ToString(const bool bOnlyGeometryParameters=false) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810385)

Комментарий исходника

```
convert all parameters to string
```

<a id="sym-810389"></a>

## FDisplayClusterProjectionEasyBlendPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyFactory.cpp, строка 15 · function

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterProjectionEasyBlendPolicyFactory::Create(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 15–37

```
17 Если (!InConfigurationProjectionPolicy)
19   Если (CanShowMsgOnce(ProjectionPolicyId))
21     Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "EasyBlend policy '%ls': null configuration", *ProjectionPolicyId)
23   Возвращает nullptr
26 Если (FDisplayClusterProjectionEasyBlendPolicy::IsEasyBlendSupported())
28   Возвращает MakeShared<FDisplayClusterProjectionEasyBlendPolicy, ESPMode::ThreadSafe>(ProjectionPolicyId, InConfigurationProjectionPolicy)
31 Если (CanShowMsgOnce(GDynamicRHI->GetName()))
33   Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Warning, "There is no implementation of '%ls' projection policy for RHI %ls", *InConfigurationProjectionPolicy->Type, GDynamicRHI->GetName())
36 Возвращает nullptr
```

<a id="sym-810390"></a>

## FDisplayClusterProjectionEasyBlendPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyFactory.h, строка 20 · prototype

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterProjectionEasyBlendPolicyFactory::Create(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810389)

Комментарий исходника

```
~ Begin IDisplayClusterProjectionPolicyFactory
```

<a id="sym-810391"></a>

## FDisplayClusterProjectionEasyBlendGeometryExportData::GenerateGeometryNormals

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyGeometryExportData.cpp, строка 28 · function

```
void FDisplayClusterProjectionEasyBlendGeometryExportData::GenerateGeometryNormals()
```

AST · строки 28–56

```
30 Вызывает Normal.Empty()
32 Объявляет — const int32 TotalTriangles = Triangles.Num() / 3;
33 Цикл — for (int32 TriIndex = 0; TriIndex < TotalTriangles; TriIndex++)
35   Объявляет — const int32 InTriangleIndex = TriIndex * 3;
37   Объявляет — const int32 f0 = Triangles[InTriangleIndex];
38   Объявляет — const int32 f1 = Triangles[InTriangleIndex + 1];
39   Объявляет — const int32 f2 = Triangles[InTriangleIndex + 2];
42   Записывает в Triangles[InTriangleIndex] значение f2
43   Записывает в Triangles[InTriangleIndex + 1] значение f1
44   Записывает в Triangles[InTriangleIndex + 2] значение f0
47   Объявляет — const FVector FaceDir1 = Vertices[f1] - Vertices[f0];
48   Объявляет — const FVector FaceDir2 = Vertices[f2] - Vertices[f0];
50   Объявляет — const FVector TriNormal = FVector::CrossProduct(FaceDir1, FaceDir2).GetSafeNormal();
52   Вызывает Normal.Add(TriNormal)
53   Вызывает Normal.Add(TriNormal)
54   Вызывает Normal.Add(TriNormal)
```

<a id="sym-810392"></a>

## FDisplayClusterProjectionEasyBlendGeometryExportData::GetDataCacheTimeOutInFrames

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyGeometryExportData.cpp, строка 58 · function

```
int32 FDisplayClusterProjectionEasyBlendGeometryExportData::GetDataCacheTimeOutInFrames()
```

Возвращает результат FMath::Max с аргументами 0, GDisplayClusterRender_EasyBlendPreviewMeshCacheTimeOutInFrames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает FMath::Max(0, GDisplayClusterRender_EasyBlendPreviewMeshCacheTimeOutInFrames)
```

<a id="sym-810393"></a>

## FDisplayClusterProjectionEasyBlendGeometryExportData::IsDataCacheEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyGeometryExportData.cpp, строка 63 · function

```
bool FDisplayClusterProjectionEasyBlendGeometryExportData::IsDataCacheEnabled()
```

Результат определяет оператор != для левого операнда GDisplayClusterRender_EasyBlendPreviewMeshCacheEnable и правого операнда 0.

AST · строки 63–66

```
65 Возвращает GDisplayClusterRender_EasyBlendPreviewMeshCacheEnable != 0
```

<a id="sym-810394"></a>

## FDisplayClusterWarpBlendEasyBlendPreviewMeshCache::GetOrCreateEasyBlendPreviewMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyGeometryExportData.cpp, строка 72 · function

```
TSharedPtr<FDisplayClusterProjectionEasyBlendGeometryExportData,ESPMode::ThreadSafe> FDisplayClusterWarpBlendEasyBlendPreviewMeshCache::GetOrCreateEasyBlendPreviewMesh(const TSharedRef<IDisplayClusterProjectionEasyBlendPolicyViewData,ESPMode::ThreadSafe> & InViewData,const FDisplayClusterProjectionEasyBlendPolicyConfiguration & InConfigData)
```

AST · строки 72–97

```
74 Объявляет — static FDisplayClusterWarpBlendEasyBlendPreviewMeshCache EasyBlendPreviewMeshCacheSingleton;
77 Объявляет — const FString UniqueName = HashString(InConfigData.ToString(true));
79 Объявляет — TSharedPtr<FDisplayClusterProjectionEasyBlendGeometryExportData, ESPMode::ThreadSafe> GeometryExportDataRef = EasyBlendPreviewMeshCacheSingleton.Find(UniqueName);
80 Если (!GeometryExportDataRef.IsValid())
82   Записывает в GeometryExportDataRef значение MakeShared<FDisplayClusterProjectionEasyBlendGeometryExportData, ESPMode::ThreadSafe>(UniqueName)
84   Если (InViewData->GetPreviewMeshGeometry(InConfigData , *GeometryExportDataRef.Get()))
86     Вызывает EasyBlendPreviewMeshCacheSingleton.Add(GeometryExportDataRef)
88   Иначе
91     Вызывает GeometryExportDataRef.Reset()
96 Возвращает GeometryExportDataRef
```

<a id="sym-810395"></a>

## FDisplayClusterProjectionEasyBlendGeometryExportData::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyGeometryExportData.cpp, строка 100 · function

```
TSharedPtr<FDisplayClusterProjectionEasyBlendGeometryExportData,ESPMode::ThreadSafe> FDisplayClusterProjectionEasyBlendGeometryExportData::Create(const TSharedRef<IDisplayClusterProjectionEasyBlendPolicyViewData,ESPMode::ThreadSafe> & InViewData,const FDisplayClusterProjectionEasyBlendPolicyConfiguration & InConfigData)
```

Возвращает результат FDisplayClusterWarpBlendEasyBlendPreviewMeshCache::GetOrCreateEasyBlendPreviewMesh с аргументами InViewData, InConfigData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает FDisplayClusterWarpBlendEasyBlendPreviewMeshCache::GetOrCreateEasyBlendPreviewMesh(InViewData, InConfigData)
```

<a id="sym-810396"></a>

## FDisplayClusterProjectionEasyBlendGeometryExportData::FDisplayClusterProjectionEasyBlendGeometryExportData

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyGeometryExportData.h, строка 14 · function

```
FDisplayClusterProjectionEasyBlendGeometryExportData::FDisplayClusterProjectionEasyBlendGeometryExportData(const FString & InUniqueName)
```

AST · строки 14–16

```
15 Инициализирует — : UniqueName(InUniqueName)
16 Пустое тело функции.
```

<a id="sym-810397"></a>

## FDisplayClusterProjectionEasyBlendGeometryExportData::GenerateGeometryNormals

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyGeometryExportData.h, строка 19 · prototype

```
void FDisplayClusterProjectionEasyBlendGeometryExportData::GenerateGeometryNormals()
```

[Разбор связанной реализации](symbols-0811.md#sym-810391)

Комментарий исходника

```
Generate normals.
```

<a id="sym-810398"></a>

## FDisplayClusterProjectionEasyBlendGeometryExportData::GetDataCacheTimeOutInFrames

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyGeometryExportData.h, строка 23 · prototype

```
int32 FDisplayClusterProjectionEasyBlendGeometryExportData::GetDataCacheTimeOutInFrames()
```

[Разбор связанной реализации](symbols-0811.md#sym-810392)

Комментарий исходника

```
Return DataCache timeout in frames.
```

<a id="sym-810399"></a>

## FDisplayClusterProjectionEasyBlendGeometryExportData::IsDataCacheEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyGeometryExportData.h, строка 26 · prototype

```
bool FDisplayClusterProjectionEasyBlendGeometryExportData::IsDataCacheEnabled()
```

[Разбор связанной реализации](symbols-0811.md#sym-810393)

Комментарий исходника

```
Return true if DataCache is enabled.
```

<a id="sym-810400"></a>

## FDisplayClusterProjectionEasyBlendGeometryExportData::GetDataCacheName

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyGeometryExportData.h, строка 29 · function

```
const FString & FDisplayClusterProjectionEasyBlendGeometryExportData::GetDataCacheName() const
```

Границы Ctags · строки 29–32

```
31 Возвращает UniqueName
```

<a id="sym-810401"></a>

## FDisplayClusterProjectionEasyBlendGeometryExportData::ReleaseDataCacheItem

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyGeometryExportData.h, строка 35 · function

```
void FDisplayClusterProjectionEasyBlendGeometryExportData::ReleaseDataCacheItem()
```

AST · строки 35–36

```
36 Пустое тело функции.
```

<a id="sym-810402"></a>

## FDisplayClusterProjectionEasyBlendGeometryExportData::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/DisplayClusterProjectionEasyBlendPolicyGeometryExportData.h, строка 39 · prototype

```
TSharedPtr<FDisplayClusterProjectionEasyBlendGeometryExportData,ESPMode::ThreadSafe> FDisplayClusterProjectionEasyBlendGeometryExportData::Create(const TSharedRef<IDisplayClusterProjectionEasyBlendPolicyViewData,ESPMode::ThreadSafe> & InViewData,const FDisplayClusterProjectionEasyBlendPolicyConfiguration & InConfigData)
```

[Разбор связанной реализации](symbols-0811.md#sym-810395)

<a id="sym-810403"></a>

## IDisplayClusterProjectionEasyBlendPolicyViewData::~IDisplayClusterProjectionEasyBlendPolicyViewData

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/IDisplayClusterProjectionEasyBlendPolicyViewData.h, строка 28 · prototype

```
IDisplayClusterProjectionEasyBlendPolicyViewData::~IDisplayClusterProjectionEasyBlendPolicyViewData()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-810404"></a>

## IDisplayClusterProjectionEasyBlendPolicyViewData::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/IDisplayClusterProjectionEasyBlendPolicyViewData.h, строка 33 · prototype

```
TSharedPtr<IDisplayClusterProjectionEasyBlendPolicyViewData,ESPMode::ThreadSafe> IDisplayClusterProjectionEasyBlendPolicyViewData::Create(const FDisplayClusterProjectionEasyBlendPolicyConfiguration & InEasyBlendConfiguration)
```

[Разбор связанной реализации](symbols-0811.md#sym-810346)

Комментарий исходника

```
Creates and initializes the EasyBlend interface for the current RHI and OS.
Returns nullptr if it is not implemented or cannot be initialized.
```

<a id="sym-810405"></a>

## IDisplayClusterProjectionEasyBlendPolicyViewData::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/IDisplayClusterProjectionEasyBlendPolicyViewData.h, строка 37 · function

```
bool IDisplayClusterProjectionEasyBlendPolicyViewData::Initialize(const FDisplayClusterProjectionEasyBlendPolicyConfiguration & InEasyBlendConfiguration)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-810406"></a>

## IDisplayClusterProjectionEasyBlendPolicyViewData::CalculateWarpBlend

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/IDisplayClusterProjectionEasyBlendPolicyViewData.h, строка 39 · function

```
bool IDisplayClusterProjectionEasyBlendPolicyViewData::CalculateWarpBlend(FDisplayClusterProjectionEasyBlendPolicyViewInfo & InOutViewInfo)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-810407"></a>

## IDisplayClusterProjectionEasyBlendPolicyViewData::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/IDisplayClusterProjectionEasyBlendPolicyViewData.h, строка 40 · function

```
bool IDisplayClusterProjectionEasyBlendPolicyViewData::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterProjectionEasyBlendPolicyViewInfo & InViewInfo,FRHITexture * InputTexture,FRHITexture * OutputTexture,FRHIViewport * InRHIViewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-810408"></a>

## IDisplayClusterProjectionEasyBlendPolicyViewData::HasPreviewMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/IDisplayClusterProjectionEasyBlendPolicyViewData.h, строка 45 · function

```
bool IDisplayClusterProjectionEasyBlendPolicyViewData::HasPreviewMesh()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-810409"></a>

## IDisplayClusterProjectionEasyBlendPolicyViewData::GetPreviewMeshGeometry

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/IDisplayClusterProjectionEasyBlendPolicyViewData.h, строка 46 · function

```
bool IDisplayClusterProjectionEasyBlendPolicyViewData::GetPreviewMeshGeometry(const FDisplayClusterProjectionEasyBlendPolicyConfiguration & InEasyBlendConfiguration,FDisplayClusterProjectionEasyBlendGeometryExportData & OutMeshData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-810410"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.cpp, строка 12 · function

```
TSharedRef<FDisplayClusterProjectionEasyBlendLibraryDX11,ESPMode::ThreadSafe> & FDisplayClusterProjectionEasyBlendLibraryDX11::Get()
```

Границы Ctags · строки 12–17

```
14 Объявляет — static TSharedRef<FDisplayClusterProjectionEasyBlendLibraryDX11, ESPMode::ThreadSafe> EasyBlendLibraryDX11 = MakeShared<FDisplayClusterProjectionEasyBlendLibraryDX11, ESPMode::ThreadSafe>();
16 Возвращает EasyBlendLibraryDX11
```

<a id="sym-810411"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::InitializeDLL

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.cpp, строка 29 · function

```
bool FDisplayClusterProjectionEasyBlendLibraryDX11::InitializeDLL()
```

AST · строки 29–50

```
31 Если (EasyBlend_DLL_Handler)
33   Вызывает ImportWarpBlendFunc(Initialize)
34   Вызывает ImportWarpBlendFunc(Uninitialize)
36   Вызывает ImportWarpBlendFunc(InitDeviceObjects)
38   Вызывает ImportWarpBlendFunc(SetEyepoint)
39   Вызывает ImportWarpBlendFunc(SDK_GetHeadingPitchRoll)
41   Вызывает ImportWarpBlendFunc(DXRender)
42   Вызывает ImportWarpBlendFunc(SetInputTexture2D)
43   Вызывает ImportWarpBlendFunc(SetOutputTexture2D)
47 Записывает в bInitialized значение true
49 Возвращает true
```

<a id="sym-810412"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::ReleaseDLL

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.cpp, строка 52 · function

```
void FDisplayClusterProjectionEasyBlendLibraryDX11::ReleaseDLL()
```

AST · строки 52–70

```
54 Записывает в bInitialized значение false
56 Вызывает ReleaseWarpBlendFunc(Initialize)
57 Вызывает ReleaseWarpBlendFunc(Uninitialize)
59 Вызывает ReleaseWarpBlendFunc(SetEyepoint)
60 Вызывает ReleaseWarpBlendFunc(SDK_GetHeadingPitchRoll)
62 Вызывает ReleaseWarpBlendFunc(DXRender)
63 Вызывает ReleaseWarpBlendFunc(SetInputTexture2D)
64 Вызывает ReleaseWarpBlendFunc(SetOutputTexture2D)
66 Если (EasyBlend_DLL_Handler)
68   Вызывает FPlatformProcess::FreeDllHandle(EasyBlend_DLL_Handler)
```

<a id="sym-810413"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::FDisplayClusterProjectionEasyBlendLibraryDX11

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.cpp, строка 72 · function

```
FDisplayClusterProjectionEasyBlendLibraryDX11::FDisplayClusterProjectionEasyBlendLibraryDX11()
```

AST · строки 72–99

```
75 Объявляет — const FString DllPath = DisplayClusterHelpers::filesystem::GetFullPathForThirdPartyDLL(DisplayClusterProjectionStrings::ThirdParty::DLL::EasyBlendDX11);
76 Объявляет — const FString DllDirectory = FPaths::GetPath(DllPath);
78 Вызывает FPlatformProcess::PushDllDirectory(*DllDirectory)
79 Записывает в EasyBlend_DLL_Handler значение FPlatformProcess::GetDllHandle(*DllPath)
80 Вызывает FPlatformProcess::PopDllDirectory(*DllDirectory)
82 Если (EasyBlend_DLL_Handler)
84   Если (InitializeDLL())
86     Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Log, "EasyBlend DX11 API was initialized from file '%ls'.", *DllPath)
88     Завершает вызов без значения
91   Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "EasyBlend DX11 API could not be initialized. Maybe wrong DLL-file '%ls'.", *DllPath)
93 Иначе
95   Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "Could not find EasyBlend DX11 API '%ls' file.", *DllPath)
98 Вызывает ReleaseDLL()
```

<a id="sym-810414"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::~FDisplayClusterProjectionEasyBlendLibraryDX11

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.cpp, строка 101 · function

```
FDisplayClusterProjectionEasyBlendLibraryDX11::~FDisplayClusterProjectionEasyBlendLibraryDX11()
```

AST · строки 101–105

```
103 Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Log, "EasyBlend DX11 API released.")
104 Вызывает ReleaseDLL()
```

<a id="sym-810415"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::FDisplayClusterProjectionEasyBlendLibraryDX11

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.h, строка 19 · prototype

```
FDisplayClusterProjectionEasyBlendLibraryDX11::FDisplayClusterProjectionEasyBlendLibraryDX11()
```

[Разбор связанной реализации](symbols-0811.md#sym-810413)

<a id="sym-810416"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::~FDisplayClusterProjectionEasyBlendLibraryDX11

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.h, строка 20 · prototype

```
FDisplayClusterProjectionEasyBlendLibraryDX11::~FDisplayClusterProjectionEasyBlendLibraryDX11()
```

[Разбор связанной реализации](symbols-0811.md#sym-810414)

<a id="sym-810417"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.h, строка 23 · prototype

```
TSharedRef<FDisplayClusterProjectionEasyBlendLibraryDX11,ESPMode::ThreadSafe> & FDisplayClusterProjectionEasyBlendLibraryDX11::Get()
```

[Разбор связанной реализации](symbols-0811.md#sym-810410)

Комментарий исходника

```
Return EaxyBlend DX11 library api.
```

<a id="sym-810418"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::IsInitialized

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.h, строка 26 · function

```
bool FDisplayClusterProjectionEasyBlendLibraryDX11::IsInitialized() const
```

AST · строки 26–29

```
28 Возвращает bInitialized
```

<a id="sym-810419"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::DeclareEasyBlendFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.h, строка 32 · prototype

```
FDisplayClusterProjectionEasyBlendLibraryDX11::DeclareEasyBlendFunc(Initialize)
```

[Одноимённые определения макроса](macros.md#macro-488)

<a id="sym-810420"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::DeclareEasyBlendFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.h, строка 33 · prototype

```
FDisplayClusterProjectionEasyBlendLibraryDX11::DeclareEasyBlendFunc(Uninitialize)
```

[Одноимённые определения макроса](macros.md#macro-488)

<a id="sym-810421"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::DeclareEasyBlendFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.h, строка 35 · prototype

```
FDisplayClusterProjectionEasyBlendLibraryDX11::DeclareEasyBlendFunc(InitDeviceObjects)
```

[Одноимённые определения макроса](macros.md#macro-488)

<a id="sym-810422"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::DeclareEasyBlendFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.h, строка 37 · prototype

```
FDisplayClusterProjectionEasyBlendLibraryDX11::DeclareEasyBlendFunc(SetEyepoint)
```

[Одноимённые определения макроса](macros.md#macro-488)

<a id="sym-810423"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::DeclareEasyBlendFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.h, строка 38 · prototype

```
FDisplayClusterProjectionEasyBlendLibraryDX11::DeclareEasyBlendFunc(SDK_GetHeadingPitchRoll)
```

[Одноимённые определения макроса](macros.md#macro-488)

<a id="sym-810424"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::DeclareEasyBlendFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.h, строка 40 · prototype

```
FDisplayClusterProjectionEasyBlendLibraryDX11::DeclareEasyBlendFunc(DXRender)
```

[Одноимённые определения макроса](macros.md#macro-488)

<a id="sym-810425"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::DeclareEasyBlendFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.h, строка 41 · prototype

```
FDisplayClusterProjectionEasyBlendLibraryDX11::DeclareEasyBlendFunc(SetInputTexture2D)
```

[Одноимённые определения макроса](macros.md#macro-488)

<a id="sym-810426"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::DeclareEasyBlendFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.h, строка 42 · prototype

```
FDisplayClusterProjectionEasyBlendLibraryDX11::DeclareEasyBlendFunc(SetOutputTexture2D)
```

[Одноимённые определения макроса](macros.md#macro-488)

<a id="sym-810427"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::InitializeDLL

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.h, строка 46 · prototype

```
bool FDisplayClusterProjectionEasyBlendLibraryDX11::InitializeDLL()
```

[Разбор связанной реализации](symbols-0811.md#sym-810411)

Комментарий исходника

```
Imprort all functionf from EasyBlend DLL. Return true on success.
```

<a id="sym-810428"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX11::ReleaseDLL

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendLibraryDX11.h, строка 47 · prototype

```
void FDisplayClusterProjectionEasyBlendLibraryDX11::ReleaseDLL()
```

[Разбор связанной реализации](symbols-0811.md#sym-810412)

<a id="sym-810429"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::~FDisplayClusterProjectionEasyBlendPolicyViewDataDX11

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendPolicyViewDataDX11.cpp, строка 20 · function

```
FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::~FDisplayClusterProjectionEasyBlendPolicyViewDataDX11()
```

Передаёт управление ImplRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает ImplRelease()
```

<a id="sym-810430"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::ImplRelease

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendPolicyViewDataDX11.cpp, строка 25 · function

```
void FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::ImplRelease()
```

AST · строки 25–46

```
27 Если (EasyBlendMeshData.IsValid())
30   Объявляет — FScopeLock DataScopeLock(&EasyBlendMeshDataAccessCS);
31   Объявляет — TSharedRef<FDisplayClusterProjectionEasyBlendLibraryDX11, ESPMode::ThreadSafe>& EasyBlendAPI = FDisplayClusterProjectionEasyBlendLibraryDX11::Get();
33   Если (bIsEasyBlendMeshDataInitialized)
36     Вызывает EasyBlendAPI->EasyBlend1Uninitialize(EasyBlendMeshData.Get())
38     Записывает в bIsEasyBlendMeshDataInitialized значение false
42   Вызывает EasyBlendMeshData.Reset()
45 Записывает в bIsRenderResourcesInitialized значение false
```

<a id="sym-810431"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendPolicyViewDataDX11.cpp, строка 48 · function

```
bool FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::Initialize(const FDisplayClusterProjectionEasyBlendPolicyConfiguration & InEasyBlendConfiguration)
```

AST · строки 48–88

```
50 Если (EasyBlendMeshData.IsValid())
52   Возвращает false
56 Объявляет — FScopeLock DataScopeLock(&EasyBlendMeshDataAccessCS);
59 Записывает в EasyBlendMeshData значение MakeUnique<EasyBlend1SDKDX_Mesh>()
60 Объявляет — TSharedRef<FDisplayClusterProjectionEasyBlendLibraryDX11, ESPMode::ThreadSafe>& EasyBlendAPI = FDisplayClusterProjectionEasyBlendLibraryDX11::Get();
62 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::Initialize)
65 Объявляет — const auto FileName = StringCast<ANSICHAR>(*InEasyBlendConfiguration.CalibrationFile);
66 Объявляет — const EasyBlend1SDKDXError Result = EasyBlendAPI->EasyBlend1Initialize(FileName.Get(), EasyBlendMeshData.Get());
67 Если (!EasyBlend1SDKDX_SUCCEEDED(Result))
69   Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "Couldn't initialize EasyBlend internals from file '%ls'", *InEasyBlendConfiguration.CalibrationFile)
70   Вызывает ImplRelease()
72   Возвращает false
76 Записывает в bIsEasyBlendMeshDataInitialized значение true
79 Если (EasyBlendMeshData->Projection != EasyBlend1SDKDX_PROJECTION_Perspective)
81   Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "EasyBlend mesh data from file '%ls' has projection value %d. Only perspective projection is allowed at this version.", *InEasyBlendConfiguration.CalibrationFile, EasyBlendMeshData->Projection)
82   Вызывает ImplRelease()
84   Возвращает false
87 Возвращает true
```

<a id="sym-810432"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::CalculateWarpBlend

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendPolicyViewDataDX11.cpp, строка 90 · function

```
bool FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::CalculateWarpBlend(FDisplayClusterProjectionEasyBlendPolicyViewInfo & InOutViewInfo)
```

AST · строки 90–116

```
92 Если (!EasyBlendMeshData.IsValid())
94   Возвращает false
98 Объявляет — FScopeLock DataScopeLock(&EasyBlendMeshDataAccessCS);
99 Объявляет — TSharedRef<FDisplayClusterProjectionEasyBlendLibraryDX11, ESPMode::ThreadSafe>& EasyBlendAPI = FDisplayClusterProjectionEasyBlendLibraryDX11::Get();
102 Вызывает EasyBlendAPI->EasyBlend1SetEyepoint(EasyBlendMeshData.Get(), InOutViewInfo.ViewLocation.X, InOutViewInfo.ViewLocation.Y, InOutViewInfo.ViewLocation.Z)
105 Вызывает EasyBlendAPI->EasyBlend1SDK_GetHeadingPitchRoll(InOutViewInfo.ViewRotation.Yaw, InOutViewInfo.ViewRotation.Pitch, InOutViewInfo.ViewRotation.Roll, EasyBlendMeshData.Get())
108 Записывает в InOutViewInfo.FrustumAngles значение FVector4( EasyBlendMeshData->Frustum.LeftAngle, EasyBlendMeshData->Frustum.RightAngle, EasyBlendMeshData->Frustum.TopAngle, EasyBlendMeshData->Frustum.BottomAngle )
115 Возвращает true
```

<a id="sym-810433"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendPolicyViewDataDX11.cpp, строка 118 · function

```
bool FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterProjectionEasyBlendPolicyViewInfo & InViewInfo,FRHITexture * InputTexture,FRHITexture * OutputTexture,FRHIViewport * InRHIViewport)
```

AST · строки 118–216

```
120 Вызывает check(IsInRenderingThread())
122 Если (!EasyBlendMeshData.IsValid() || !InputTexture || !OutputTexture)
124   Возвращает false
128 Вызывает RHICmdList.EnqueueLambda( [ViewData = SharedThis(this), InputTexture = InputTexture, OutputTexture = OutputTexture, InRHIViewport = InRHIViewport, InViewLocation = InViewInfo.ViewLocation](FRHICommandList& ExecutingCmdList) { ID3D11DynamicRHI* D3D11DynamicRHI = GetID3D11DynamicRHI(); if (!D3D11DynamicRHI) { return; } IDXGISwapChain* SwapChain = InRHIViewport ? D3D11DynamicRHI->RHIGetSwapChain(InRHIViewport) : nullptr; ID3D11Device* D3D11Device = D3D11DynamicRHI->RHIGetDevice(); ID3D11DeviceContext* D3D11DeviceContext = D3D11DynamicRHI->RHIGetDeviceContext(); if (!SwapChain || !D3D11Device || !D3D11DeviceContext) { return; } // Block multi-threaded access to EasyBlendMeshData FScopeLock DataScopeLock(&ViewData->EasyBlendMeshDataAccessCS); TSharedRef<FDisplayClusterProjectionEasyBlendLibraryDX11, ESPMode::ThreadSafe>& EasyBlendAPI = FDisplayClusterProjectionEasyBlendLibraryDX11::Get(); // Update view location for proxy EasyBlendAPI->EasyBlend1SetEyepoint(ViewData->EasyBlendMeshData.Get(), InViewLocation.X, InViewLocation.Y, InViewLocation.Z); // Initialize EasyBlend internals if (!ViewData->bIsRenderResourcesInitialized) { EasyBlend1SDKDXError sdkErr = EasyBlendAPI->EasyBlend1InitDeviceObjects(ViewData->EasyBlendMeshData.Get(), D3D11Device, D3D11DeviceContext, SwapChain); if (EasyBlend1SDKDX_FAILED(sdkErr)) { UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "Couldn't initialize EasyBlend DX11 Device/DeviceContext/SwapChain"); ViewData->bIsRenderResourcesInitialized = false; return; } ViewData->bIsRenderResourcesInitialized = true; } TRACE_CPUPROFILER_EVENT_SCOPE(DisplayClusterProjectionEasyBlendPolicyViewDataDX11::ApplyWarpBlend_RenderThread); // Prepare the textures ID3D11RenderTargetView* DstTextureRTV = D3D11DynamicRHI->RHIGetRenderTargetView(OutputTexture); ID3D11Texture2D* DstTextureD3D11 = (ID3D11Texture2D*)D3D11DynamicRHI->RHIGetResource(OutputTexture); ID3D11Texture2D* SrcTextureD3D11 = (ID3D11Texture2D*)D3D11DynamicRHI->RHIGetResource(InputTexture); // Setup In/Out EasyBlend textures const EasyBlend1SDKDXError EasyBlend1SDKDXError1 = EasyBlendAPI->EasyBlend1SetInputTexture2D(ViewData->EasyBlendMeshData.Get(), SrcTextureD3D11); const EasyBlend1SDKDXError EasyBlend1SDKDXError2 = EasyBlendAPI->EasyBlend1SetOutputTexture2D(ViewData->EasyBlendMeshData.Get(), DstTextureD3D11); if (!(EasyBlend1SDKDX_SUCCEEDED(EasyBlend1SDKDXError1) && EasyBlend1SDKDX_SUCCEEDED(EasyBlend1SDKDXError2))) { UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "Coulnd't configure in/out textures for EasyBlend DX11"); return; } D3D11_VIEWPORT RenderViewportData; RenderViewportData.MinDepth = 0.0f; RenderViewportData.MaxDepth = 1.0f; RenderViewportData.Width = static_cast<float>(OutputTexture->GetSizeX()); RenderViewportData.Height = static_cast<float>(OutputTexture->GetSizeY()); RenderViewportData.TopLeftX = 0.0f; RenderViewportData.TopLeftY = 0.0f; D3D11DeviceContext->RSSetViewports(1, &RenderViewportData); D3D11DeviceContext->OMSetRenderTargets(1, &DstTextureRTV, nullptr); // Perform warp&blend by the EasyBlend EasyBlend1SDKDXError EasyBlend1SDKDXError = EasyBlendAPI->EasyBlend1DXRender( ViewData->EasyBlendMeshData.Get(), D3D11Device, D3D11DeviceContext, SwapChain, false); D3D11DeviceContext->Flush(); if (!EasyBlend1SDKDX_SUCCEEDED(EasyBlend1SDKDXError)) { UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "EasyBlend DX11 couldn't perform rendering operation"); return; } })
215 Возвращает true
```

<a id="sym-810434"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::ApplyWarpBlend_RenderThread::__anon6b5cfbb60102

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendPolicyViewDataDX11.cpp, строка 130 · function

```
FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::ApplyWarpBlend_RenderThread::__anon6b5cfbb60102(FRHICommandList& ExecutingCmdList)
```

Лямбда AST · строки 130–212

```
129 Захват лямбды — [ViewData = SharedThis(this), InputTexture = InputTexture, OutputTexture = OutputTexture, InRHIViewport = InRHIViewport, InViewLocation = InViewInfo.ViewLocation]
131 Объявляет — ID3D11DynamicRHI* D3D11DynamicRHI = GetID3D11DynamicRHI();
132 Если (!D3D11DynamicRHI)
134   Завершает вызов без значения
137 Объявляет — IDXGISwapChain* SwapChain = InRHIViewport ? D3D11DynamicRHI->RHIGetSwapChain(InRHIViewport) : nullptr;
138 Объявляет — ID3D11Device* D3D11Device = D3D11DynamicRHI->RHIGetDevice();
139 Объявляет — ID3D11DeviceContext* D3D11DeviceContext = D3D11DynamicRHI->RHIGetDeviceContext();
140 Если (!SwapChain || !D3D11Device || !D3D11DeviceContext)
142   Завершает вызов без значения
146 Объявляет — FScopeLock DataScopeLock(&ViewData->EasyBlendMeshDataAccessCS);
147 Объявляет — TSharedRef<FDisplayClusterProjectionEasyBlendLibraryDX11, ESPMode::ThreadSafe>& EasyBlendAPI = FDisplayClusterProjectionEasyBlendLibraryDX11::Get();
150 Вызывает EasyBlendAPI->EasyBlend1SetEyepoint(ViewData->EasyBlendMeshData.Get(), InViewLocation.X, InViewLocation.Y, InViewLocation.Z)
153 Если (!ViewData->bIsRenderResourcesInitialized)
155   Объявляет — EasyBlend1SDKDXError sdkErr = EasyBlendAPI->EasyBlend1InitDeviceObjects(ViewData->EasyBlendMeshData.Get(), D3D11Device, D3D11DeviceContext, SwapChain);
156   Если (EasyBlend1SDKDX_FAILED(sdkErr))
158     Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "Couldn't initialize EasyBlend DX11 Device/DeviceContext/SwapChain")
159     Записывает в ViewData->bIsRenderResourcesInitialized значение false
161     Завершает вызов без значения
164   Записывает в ViewData->bIsRenderResourcesInitialized значение true
167 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DisplayClusterProjectionEasyBlendPolicyViewDataDX11::ApplyWarpBlend_RenderThread)
170 Объявляет — ID3D11RenderTargetView* DstTextureRTV = D3D11DynamicRHI->RHIGetRenderTargetView(OutputTexture);
172 Объявляет — ID3D11Texture2D* DstTextureD3D11 = (ID3D11Texture2D*)D3D11DynamicRHI->RHIGetResource(OutputTexture);
173 Объявляет — ID3D11Texture2D* SrcTextureD3D11 = (ID3D11Texture2D*)D3D11DynamicRHI->RHIGetResource(InputTexture);
176 Объявляет — const EasyBlend1SDKDXError EasyBlend1SDKDXError1 = EasyBlendAPI->EasyBlend1SetInputTexture2D(ViewData->EasyBlendMeshData.Get(), SrcTextureD3D11);
177 Объявляет — const EasyBlend1SDKDXError EasyBlend1SDKDXError2 = EasyBlendAPI->EasyBlend1SetOutputTexture2D(ViewData->EasyBlendMeshData.Get(), DstTextureD3D11);
178 Если (!(EasyBlend1SDKDX_SUCCEEDED(EasyBlend1SDKDXError1) && EasyBlend1SDKDX_SUCCEEDED(EasyBlend1SDKDXError2)))
180   Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "Coulnd't configure in/out textures for EasyBlend DX11")
182   Завершает вызов без значения
185 Объявляет — D3D11_VIEWPORT RenderViewportData;
186 Записывает в RenderViewportData.MinDepth значение 0.0f
187 Записывает в RenderViewportData.MaxDepth значение 1.0f
188 Записывает в RenderViewportData.Width значение static_cast<float>(OutputTexture->GetSizeX())
189 Записывает в RenderViewportData.Height значение static_cast<float>(OutputTexture->GetSizeY())
190 Записывает в RenderViewportData.TopLeftX значение 0.0f
191 Записывает в RenderViewportData.TopLeftY значение 0.0f
193 Вызывает D3D11DeviceContext->RSSetViewports(1, &RenderViewportData)
194 Вызывает D3D11DeviceContext->OMSetRenderTargets(1, &DstTextureRTV, nullptr)
197 Объявляет — EasyBlend1SDKDXError EasyBlend1SDKDXError = EasyBlendAPI->EasyBlend1DXRender( ViewData->EasyBlendMeshData.Get(), D3D11Device, D3D11DeviceContext, SwapChain, false);
204 Вызывает D3D11DeviceContext->Flush()
206 Если (!EasyBlend1SDKDX_SUCCEEDED(EasyBlend1SDKDXError))
208   Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "EasyBlend DX11 couldn't perform rendering operation")
210   Завершает вызов без значения
```

<a id="sym-810435"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::~FDisplayClusterProjectionEasyBlendPolicyViewDataDX11

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendPolicyViewDataDX11.h, строка 16 · prototype

```
FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::~FDisplayClusterProjectionEasyBlendPolicyViewDataDX11()
```

[Разбор связанной реализации](symbols-0811.md#sym-810429)

<a id="sym-810436"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendPolicyViewDataDX11.h, строка 20 · prototype

```
bool FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::Initialize(const FDisplayClusterProjectionEasyBlendPolicyConfiguration & InEasyBlendConfiguration)
```

[Разбор связанной реализации](symbols-0811.md#sym-810431)

Комментарий исходника

```
BEGIN ~IDisplayClusterProjectionEasyBlendPolicyViewData
```

<a id="sym-810437"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::CalculateWarpBlend

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendPolicyViewDataDX11.h, строка 22 · prototype

```
bool FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::CalculateWarpBlend(FDisplayClusterProjectionEasyBlendPolicyViewInfo & InOutViewInfo)
```

[Разбор связанной реализации](symbols-0811.md#sym-810432)

<a id="sym-810438"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendPolicyViewDataDX11.h, строка 23 · prototype

```
bool FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterProjectionEasyBlendPolicyViewInfo & InViewInfo,FRHITexture * InputTexture,FRHITexture * OutputTexture,FRHIViewport * InRHIViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810433)

<a id="sym-810439"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::ImplRelease

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX11/DisplayClusterProjectionEasyBlendPolicyViewDataDX11.h, строка 27 · prototype

```
void FDisplayClusterProjectionEasyBlendPolicyViewDataDX11::ImplRelease()
```

[Разбор связанной реализации](symbols-0811.md#sym-810430)

<a id="sym-810440"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX12::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendLibraryDX12.cpp, строка 12 · function

```
TSharedRef<FDisplayClusterProjectionEasyBlendLibraryDX12,ESPMode::ThreadSafe> & FDisplayClusterProjectionEasyBlendLibraryDX12::Get()
```

Границы Ctags · строки 12–17

```
14 Объявляет — static TSharedRef<FDisplayClusterProjectionEasyBlendLibraryDX12, ESPMode::ThreadSafe> EasyBlendLibraryDX12 = MakeShared<FDisplayClusterProjectionEasyBlendLibraryDX12, ESPMode::ThreadSafe>();
16 Возвращает EasyBlendLibraryDX12
```

<a id="sym-810441"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX12::InitializeDLL

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendLibraryDX12.cpp, строка 29 · function

```
bool FDisplayClusterProjectionEasyBlendLibraryDX12::InitializeDLL()
```

AST · строки 29–47

```
31 Если (EasyBlend_DLL_Handler)
33   Вызывает ImportWarpBlendFunc(EasyBlendSDK_Initialize)
34   Вызывает ImportWarpBlendFunc(EasyBlendSDK_Uninitialize)
36   Вызывает ImportWarpBlendFunc(EasyBlendSDK_SetEyepoint)
37   Вызывает ImportWarpBlendFunc(EasyBlendSDK_GetHeadingPitchRoll)
39   Вызывает ImportWarpBlendFunc(EasyBlendSDK_InitializeDX12_Device)
40   Вызывает ImportWarpBlendFunc(EasyBlendSDK_TransformInputToOutputDX12_CommandList)
44 Записывает в bInitialized значение true
46 Возвращает true
```

<a id="sym-810442"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX12::ReleaseDLL

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendLibraryDX12.cpp, строка 49 · function

```
void FDisplayClusterProjectionEasyBlendLibraryDX12::ReleaseDLL()
```

AST · строки 49–66

```
51 Записывает в bInitialized значение false
53 Вызывает ReleaseWarpBlendFunc(EasyBlendSDK_Initialize)
54 Вызывает ReleaseWarpBlendFunc(EasyBlendSDK_Uninitialize)
56 Вызывает ReleaseWarpBlendFunc(EasyBlendSDK_SetEyepoint)
57 Вызывает ReleaseWarpBlendFunc(EasyBlendSDK_GetHeadingPitchRoll)
59 Вызывает ReleaseWarpBlendFunc(EasyBlendSDK_InitializeDX12_Device)
60 Вызывает ReleaseWarpBlendFunc(EasyBlendSDK_TransformInputToOutputDX12_CommandList)
62 Если (EasyBlend_DLL_Handler)
64   Вызывает FPlatformProcess::FreeDllHandle(EasyBlend_DLL_Handler)
```

<a id="sym-810443"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX12::FDisplayClusterProjectionEasyBlendLibraryDX12

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendLibraryDX12.cpp, строка 68 · function

```
FDisplayClusterProjectionEasyBlendLibraryDX12::FDisplayClusterProjectionEasyBlendLibraryDX12()
```

AST · строки 68–94

```
70 Объявляет — const FString DllPath = DisplayClusterHelpers::filesystem::GetFullPathForThirdPartyDLL(DisplayClusterProjectionStrings::ThirdParty::DLL::EasyBlendDX12);
71 Объявляет — const FString DllDirectory = FPaths::GetPath(DllPath);
73 Вызывает FPlatformProcess::PushDllDirectory(*DllDirectory)
74 Записывает в EasyBlend_DLL_Handler значение FPlatformProcess::GetDllHandle(*DllPath)
75 Вызывает FPlatformProcess::PopDllDirectory(*DllDirectory)
77 Если (EasyBlend_DLL_Handler)
79   Если (InitializeDLL())
81     Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Log, "EasyBlend DX12 API was initialized from file '%ls'.", *DllPath)
83     Завершает вызов без значения
86   Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "EasyBlend DX12 API could not be initialized. Maybe wrong DLL-file '%ls'.", *DllPath)
88 Иначе
90   Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "Could not find EasyBlend DX12 API '%ls' file.", *DllPath)
93 Вызывает ReleaseDLL()
```

<a id="sym-810444"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX12::~FDisplayClusterProjectionEasyBlendLibraryDX12

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendLibraryDX12.cpp, строка 96 · function

```
FDisplayClusterProjectionEasyBlendLibraryDX12::~FDisplayClusterProjectionEasyBlendLibraryDX12()
```

AST · строки 96–100

```
98 Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Log, "EasyBlend DX12 API released.")
99 Вызывает ReleaseDLL()
```

<a id="sym-810445"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX12::FDisplayClusterProjectionEasyBlendLibraryDX12

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendLibraryDX12.h, строка 19 · prototype

```
FDisplayClusterProjectionEasyBlendLibraryDX12::FDisplayClusterProjectionEasyBlendLibraryDX12()
```

[Разбор связанной реализации](symbols-0811.md#sym-810443)

<a id="sym-810446"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX12::~FDisplayClusterProjectionEasyBlendLibraryDX12

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendLibraryDX12.h, строка 20 · prototype

```
FDisplayClusterProjectionEasyBlendLibraryDX12::~FDisplayClusterProjectionEasyBlendLibraryDX12()
```

[Разбор связанной реализации](symbols-0811.md#sym-810444)

<a id="sym-810447"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX12::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendLibraryDX12.h, строка 23 · prototype

```
TSharedRef<FDisplayClusterProjectionEasyBlendLibraryDX12,ESPMode::ThreadSafe> & FDisplayClusterProjectionEasyBlendLibraryDX12::Get()
```

[Разбор связанной реализации](symbols-0811.md#sym-810440)

Комментарий исходника

```
Return EaxyBlend DX12 library api.
```

<a id="sym-810448"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX12::IsInitialized

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendLibraryDX12.h, строка 26 · function

```
bool FDisplayClusterProjectionEasyBlendLibraryDX12::IsInitialized() const
```

AST · строки 26–29

```
28 Возвращает bInitialized
```

<a id="sym-810449"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX12::DeclareEasyBlendFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendLibraryDX12.h, строка 32 · prototype

```
FDisplayClusterProjectionEasyBlendLibraryDX12::DeclareEasyBlendFunc(EasyBlendSDK_Initialize)
```

[Одноимённые определения макроса](macros.md#macro-488)

<a id="sym-810450"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX12::DeclareEasyBlendFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendLibraryDX12.h, строка 33 · prototype

```
FDisplayClusterProjectionEasyBlendLibraryDX12::DeclareEasyBlendFunc(EasyBlendSDK_Uninitialize)
```

[Одноимённые определения макроса](macros.md#macro-488)

<a id="sym-810451"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX12::DeclareEasyBlendFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendLibraryDX12.h, строка 35 · prototype

```
FDisplayClusterProjectionEasyBlendLibraryDX12::DeclareEasyBlendFunc(EasyBlendSDK_SetEyepoint)
```

[Одноимённые определения макроса](macros.md#macro-488)

<a id="sym-810452"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX12::DeclareEasyBlendFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendLibraryDX12.h, строка 36 · prototype

```
FDisplayClusterProjectionEasyBlendLibraryDX12::DeclareEasyBlendFunc(EasyBlendSDK_GetHeadingPitchRoll)
```

[Одноимённые определения макроса](macros.md#macro-488)

<a id="sym-810453"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX12::DeclareEasyBlendFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendLibraryDX12.h, строка 38 · prototype

```
FDisplayClusterProjectionEasyBlendLibraryDX12::DeclareEasyBlendFunc(EasyBlendSDK_InitializeDX12_Device)
```

[Одноимённые определения макроса](macros.md#macro-488)

<a id="sym-810454"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX12::DeclareEasyBlendFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendLibraryDX12.h, строка 39 · prototype

```
FDisplayClusterProjectionEasyBlendLibraryDX12::DeclareEasyBlendFunc(EasyBlendSDK_TransformInputToOutputDX12_CommandList)
```

[Одноимённые определения макроса](macros.md#macro-488)

<a id="sym-810455"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX12::InitializeDLL

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendLibraryDX12.h, строка 43 · prototype

```
bool FDisplayClusterProjectionEasyBlendLibraryDX12::InitializeDLL()
```

[Разбор связанной реализации](symbols-0811.md#sym-810441)

Комментарий исходника

```
Imprort all functionf from EasyBlend DLL. Return true on success.
```

<a id="sym-810456"></a>

## FDisplayClusterProjectionEasyBlendLibraryDX12::ReleaseDLL

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendLibraryDX12.h, строка 44 · prototype

```
void FDisplayClusterProjectionEasyBlendLibraryDX12::ReleaseDLL()
```

[Разбор связанной реализации](symbols-0811.md#sym-810442)

<a id="sym-810457"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::~FDisplayClusterProjectionEasyBlendPolicyViewDataDX12

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendPolicyViewDataDX12.cpp, строка 20 · function

```
FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::~FDisplayClusterProjectionEasyBlendPolicyViewDataDX12()
```

Передаёт управление ImplRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает ImplRelease()
```

<a id="sym-810458"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::ImplRelease

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendPolicyViewDataDX12.cpp, строка 25 · function

```
void FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::ImplRelease()
```

AST · строки 25–46

```
27 Если (EasyBlendMeshData.IsValid())
30   Объявляет — FScopeLock DataScopeLock(&EasyBlendMeshDataAccessCS);
31   Объявляет — TSharedRef<FDisplayClusterProjectionEasyBlendLibraryDX12, ESPMode::ThreadSafe>& EasyBlendAPI = FDisplayClusterProjectionEasyBlendLibraryDX12::Get();
33   Если (bIsEasyBlendMeshDataInitialized)
36     Вызывает EasyBlendAPI->EasyBlendSDK_Uninitialize(EasyBlendMeshData.Get(), nullptr, nullptr)
38     Записывает в bIsEasyBlendMeshDataInitialized значение false
41   Вызывает EasyBlendMeshData.Reset()
45 Записывает в bIsRenderResourcesInitialized значение false
```

<a id="sym-810459"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendPolicyViewDataDX12.cpp, строка 48 · function

```
bool FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::Initialize(const FDisplayClusterProjectionEasyBlendPolicyConfiguration & InEasyBlendConfiguration)
```

AST · строки 48–89

```
50 Если (EasyBlendMeshData.IsValid())
52   Возвращает false
56 Объявляет — FScopeLock DataScopeLock(&EasyBlendMeshDataAccessCS);
57 Объявляет — TSharedRef<FDisplayClusterProjectionEasyBlendLibraryDX12, ESPMode::ThreadSafe>& EasyBlendAPI = FDisplayClusterProjectionEasyBlendLibraryDX12::Get();
60 Записывает в EasyBlendMeshData значение MakeUnique<EasyBlendSDK_Mesh>()
63 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::Initialize)
66 Объявляет — const auto FileName = StringCast<ANSICHAR>(*InEasyBlendConfiguration.CalibrationFile);
67 Объявляет — const EasyBlendSDKError Result = EasyBlendAPI->EasyBlendSDK_Initialize(FileName.Get(), EasyBlendMeshData.Get(), EasyBlendSDK_SDKMODE_DX12, nullptr, nullptr);
68 Если (EasyBlendSDK_FAILED(Result))
70   Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "Couldn't initialize EasyBlend internals from file '%ls'", *InEasyBlendConfiguration.CalibrationFile)
71   Вызывает ImplRelease()
73   Возвращает false
77 Записывает в bIsEasyBlendMeshDataInitialized значение true
80 Если (EasyBlendMeshData->Projection != EasyBlendSDK_PROJECTION_Perspective)
82   Вызывает UE_LOGF(LogDisplayClusterProjectionEasyBlend, Error, "EasyBlend mesh data from file '%ls' has projection value %d. Only perspective projection is allowed at this version.", *InEasyBlendConfiguration.CalibrationFile, EasyBlendMeshData->Projection)
83   Вызывает ImplRelease()
85   Возвращает false
88 Возвращает true
```

<a id="sym-810460"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::CalculateWarpBlend

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendPolicyViewDataDX12.cpp, строка 91 · function

```
bool FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::CalculateWarpBlend(FDisplayClusterProjectionEasyBlendPolicyViewInfo & InOutViewInfo)
```

AST · строки 91–118

```
93 Если (!EasyBlendMeshData.IsValid())
95   Возвращает false
99 Объявляет — FScopeLock DataScopeLock(&EasyBlendMeshDataAccessCS);
100 Объявляет — TSharedRef<FDisplayClusterProjectionEasyBlendLibraryDX12, ESPMode::ThreadSafe>& EasyBlendAPI = FDisplayClusterProjectionEasyBlendLibraryDX12::Get();
104 Вызывает EasyBlendAPI->EasyBlendSDK_SetEyepoint(EasyBlendMeshData.Get(), InOutViewInfo.ViewLocation.X, InOutViewInfo.ViewLocation.Y, InOutViewInfo.ViewLocation.Z)
107 Вызывает EasyBlendAPI->EasyBlendSDK_GetHeadingPitchRoll(InOutViewInfo.ViewRotation.Yaw, InOutViewInfo.ViewRotation.Pitch, InOutViewInfo.ViewRotation.Roll, EasyBlendMeshData.Get())
110 Записывает в InOutViewInfo.FrustumAngles значение FVector4( EasyBlendMeshData->Frustum.LeftAngle, EasyBlendMeshData->Frustum.RightAngle, EasyBlendMeshData->Frustum.TopAngle, EasyBlendMeshData->Frustum.BottomAngle )
117 Возвращает true
```

<a id="sym-810461"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendPolicyViewDataDX12.cpp, строка 120 · function

```
bool FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterProjectionEasyBlendPolicyViewInfo & InViewInfo,FRHITexture * InputTexture,FRHITexture * OutputTexture,FRHIViewport * InRHIViewport)
```

AST · строки 120–184

```
122 Вызывает check(IsInRenderingThread())
124 Если (!EasyBlendMeshData.IsValid() || !InputTexture || !OutputTexture)
126   Возвращает false
130 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputTexture, ERHIAccess::Unknown, ERHIAccess::RTV))
132 Вызывает RHICmdList.EnqueueLambda( [ViewData = SharedThis(this), InputTexture = InputTexture, OutputTexture = OutputTexture, InViewLocation = InViewInfo.ViewLocation](FRHICommandList& ExecutingCmdList) { // Block multi-threaded access to EasyBlendMeshData FScopeLock DataScopeLock(&ViewData->EasyBlendMeshDataAccessCS); TSharedRef<FDisplayClusterProjectionEasyBlendLibraryDX12, ESPMode::ThreadSafe>& EasyBlendAPI = FDisplayClusterProjectionEasyBlendLibraryDX12::Get(); ID3D12DynamicRHI* D3D12DynamicRHI = GetID3D12DynamicRHI(); if (!D3D12DynamicRHI) { return; } // Ensure EasyBlend uses the same GPU device as the source texture to support multi-GPU configurations const uint32 DevIndex = D3D12DynamicRHI->RHIGetResourceDeviceIndex(InputTexture); ID3D12Device* D3D12Device = D3D12DynamicRHI->RHIGetDevice(DevIndex); if (!D3D12Device) { return; } // Update view location for proxy const EasyBlendSDKError Result1 = EasyBlendAPI->EasyBlendSDK_SetEyepoint(ViewData->EasyBlendMeshData.Get(), InViewLocation.X, InViewLocation.Y, InViewLocation.Z); // Initialize EasyBlend internals if (!ViewData->bIsRenderResourcesInitialized) { const EasyBlendSDKError Result = EasyBlendAPI->EasyBlendSDK_InitializeDX12_Device(ViewData->EasyBlendMeshData.Get(), D3D12Device); if (!EasyBlendSDK_SUCCEEDED(Result)) { ViewData->bIsRenderResourcesInitialized = false; return; } ViewData->bIsRenderResourcesInitialized = true; } ID3D12Resource* SrcTexture = D3D12DynamicRHI->RHIGetResource(InputTexture); ID3D12Resource* DestTexture = D3D12DynamicRHI->RHIGetResource(OutputTexture); const D3D12_CPU_DESCRIPTOR_HANDLE RTVHandle = D3D12DynamicRHI->RHIGetRenderTargetView(OutputTexture); ID3D12GraphicsCommandList* D3D12GraphicsCommandList = D3D12DynamicRHI->RHIGetGraphicsCommandList(ExecutingCmdList, DevIndex); if (SrcTexture && DestTexture && D3D12GraphicsCommandList) { // Render EasyBlend on proxy const EasyBlendSDKError Result2 = EasyBlendAPI->EasyBlendSDK_TransformInputToOutputDX12_CommandList(ViewData->EasyBlendMeshData.Get(), SrcTexture, DestTexture, RTVHandle, D3D12GraphicsCommandList); } })
181 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutputTexture, ERHIAccess::RTV, ERHIAccess::Present))
183 Возвращает true
```

<a id="sym-810462"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::ApplyWarpBlend_RenderThread::__anon9d4b2b380102

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendPolicyViewDataDX12.cpp, строка 134 · function

```
FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::ApplyWarpBlend_RenderThread::__anon9d4b2b380102(FRHICommandList& ExecutingCmdList)
```

Лямбда AST · строки 134–180

```
133 Захват лямбды — [ViewData = SharedThis(this), InputTexture = InputTexture, OutputTexture = OutputTexture, InViewLocation = InViewInfo.ViewLocation]
136 Объявляет — FScopeLock DataScopeLock(&ViewData->EasyBlendMeshDataAccessCS);
137 Объявляет — TSharedRef<FDisplayClusterProjectionEasyBlendLibraryDX12, ESPMode::ThreadSafe>& EasyBlendAPI = FDisplayClusterProjectionEasyBlendLibraryDX12::Get();
139 Объявляет — ID3D12DynamicRHI* D3D12DynamicRHI = GetID3D12DynamicRHI();
140 Если (!D3D12DynamicRHI)
142   Завершает вызов без значения
146 Объявляет — const uint32 DevIndex = D3D12DynamicRHI->RHIGetResourceDeviceIndex(InputTexture);
147 Объявляет — ID3D12Device* D3D12Device = D3D12DynamicRHI->RHIGetDevice(DevIndex);
148 Если (!D3D12Device)
150   Завершает вызов без значения
154 Объявляет — const EasyBlendSDKError Result1 = EasyBlendAPI->EasyBlendSDK_SetEyepoint(ViewData->EasyBlendMeshData.Get(), InViewLocation.X, InViewLocation.Y, InViewLocation.Z);
157 Если (!ViewData->bIsRenderResourcesInitialized)
159   Объявляет — const EasyBlendSDKError Result = EasyBlendAPI->EasyBlendSDK_InitializeDX12_Device(ViewData->EasyBlendMeshData.Get(), D3D12Device);
160   Если (!EasyBlendSDK_SUCCEEDED(Result))
162     Записывает в ViewData->bIsRenderResourcesInitialized значение false
164     Завершает вызов без значения
167   Записывает в ViewData->bIsRenderResourcesInitialized значение true
170 Объявляет — ID3D12Resource* SrcTexture = D3D12DynamicRHI->RHIGetResource(InputTexture);
171 Объявляет — ID3D12Resource* DestTexture = D3D12DynamicRHI->RHIGetResource(OutputTexture);
172 Объявляет — const D3D12_CPU_DESCRIPTOR_HANDLE RTVHandle = D3D12DynamicRHI->RHIGetRenderTargetView(OutputTexture);
173 Объявляет — ID3D12GraphicsCommandList* D3D12GraphicsCommandList = D3D12DynamicRHI->RHIGetGraphicsCommandList(ExecutingCmdList, DevIndex);
175 Если (SrcTexture && DestTexture && D3D12GraphicsCommandList)
178   Объявляет — const EasyBlendSDKError Result2 = EasyBlendAPI->EasyBlendSDK_TransformInputToOutputDX12_CommandList(ViewData->EasyBlendMeshData.Get(), SrcTexture, DestTexture, RTVHandle, D3D12GraphicsCommandList);
```

<a id="sym-810463"></a>

## UE::DisplayClusterProjection::EasyBlend::CustomInitializeImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendPolicyViewDataDX12.cpp, строка 188 · function

```
EasyBlendSDKError UE::DisplayClusterProjection::EasyBlend::CustomInitializeImpl(EasyBlendSDK_Mesh * msm,void * cbData)
```

AST · строки 188–257

```
190 Если (cbData)
192   Объявляет — FDisplayClusterProjectionEasyBlendGeometryExportData& OutMeshData = *((FDisplayClusterProjectionEasyBlendGeometryExportData*)cbData);
194   Если (EasyBlendSDK_ClientMesh* ClientMesh = msm ? msm->ClientMesh : nullptr)
196     Объявляет — const float WorldToMeters = 100.0f;
199     Если (ClientMesh->Vertices3)
201       Объявляет — const float EasyBlendScale = 100.f / OutMeshData.GeometryScale;
203       Вызывает OutMeshData.Vertices.AddZeroed(ClientMesh->NumVertices)
204       Вызывает OutMeshData.UV.AddZeroed(ClientMesh->NumVertices)
205       Цикл — for (int32 VertexIndex = 0; VertexIndex < (int32)ClientMesh->NumVertices; VertexIndex++)
207         Объявляет — const EasyBlendSDK_ClientVertex3& SrcPts = ClientMesh->Vertices3[VertexIndex];
210         Объявляет — const FVector InPts(SrcPts.Z, SrcPts.X, -SrcPts.Y);
211         Объявляет — const FVector2D InUV(SrcPts.x / msm->Xres, SrcPts.y / msm->Yres);
213         Записывает в OutMeshData.Vertices[VertexIndex] значение InPts * EasyBlendScale
214         Записывает в OutMeshData.UV[VertexIndex] значение InUV
219     Если (ClientMesh->Vertices2)
222       Объявляет — const float EasyBlendScale = OutMeshData.GeometryScale;
224       Вызывает OutMeshData.Vertices.AddZeroed(ClientMesh->NumVertices)
225       Вызывает OutMeshData.UV.AddZeroed(ClientMesh->NumVertices)
226       Цикл — for (int32 VertexIndex = 0; VertexIndex < (int32)ClientMesh->NumVertices; VertexIndex++)
228         Объявляет — const EasyBlendSDK_ClientVertex2& SrcPts = ClientMesh->Vertices2[VertexIndex];
231         Объявляет — const FVector InPts(0, (msm->Xres * 0.5f) - SrcPts.x, SrcPts.y);
232         Объявляет — const FVector2D InUV(SrcPts.u, SrcPts.v);
234         Записывает в OutMeshData.Vertices[VertexIndex] значение InPts * EasyBlendScale
235         Записывает в OutMeshData.UV[VertexIndex] значение InUV
239     Если (!OutMeshData.Vertices.IsEmpty())
241       Вызывает OutMeshData.Triangles.Reserve(ClientMesh->NumFaces * 3)
242       Цикл — for (int32 TriangleIndex = 0; TriangleIndex < (int32)ClientMesh->NumFaces; TriangleIndex++)
244         Объявляет — const EasyBlendSDK_ClientFace& SrcFace = ClientMesh->Faces[TriangleIndex];
245         Вызывает OutMeshData.Triangles.Add(SrcFace.v3)
246         Вызывает OutMeshData.Triangles.Add(SrcFace.v2)
247         Вызывает OutMeshData.Triangles.Add(SrcFace.v1)
251       Вызывает OutMeshData.GenerateGeometryNormals()
256 Возвращает EasyBlendSDK_ERR_S_OK
```

<a id="sym-810464"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::GetPreviewMeshGeometry

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendPolicyViewDataDX12.cpp, строка 260 · function

```
bool FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::GetPreviewMeshGeometry(const FDisplayClusterProjectionEasyBlendPolicyConfiguration & InEasyBlendConfiguration,FDisplayClusterProjectionEasyBlendGeometryExportData & OutMeshData)
```

AST · строки 260–284

```
262 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::ExportGeometry)
265 Объявляет — EasyBlendSDK_Mesh InMeshData;
268 Объявляет — const auto FileName = StringCast<ANSICHAR>(*InEasyBlendConfiguration.CalibrationFile);
271 Записывает в OutMeshData.GeometryScale значение InEasyBlendConfiguration.GeometryScale
273 Объявляет — TSharedRef<FDisplayClusterProjectionEasyBlendLibraryDX12, ESPMode::ThreadSafe>& EasyBlendAPI = FDisplayClusterProjectionEasyBlendLibraryDX12::Get();
274 Объявляет — const EasyBlendSDKError Result = EasyBlendAPI->EasyBlendSDK_Initialize(FileName.Get(), &InMeshData, EasyBlendSDK_SDKMODE_ClientData, UE::DisplayClusterProjection::EasyBlend::CustomInitializeImpl, &OutMeshData);
275 Если (!EasyBlendSDK_FAILED(Result))
278   Вызывает EasyBlendAPI->EasyBlendSDK_Uninitialize(&InMeshData, nullptr, nullptr)
280   Возвращает !OutMeshData.Vertices.IsEmpty()
283 Возвращает false
```

<a id="sym-810465"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::~FDisplayClusterProjectionEasyBlendPolicyViewDataDX12

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendPolicyViewDataDX12.h, строка 16 · prototype

```
FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::~FDisplayClusterProjectionEasyBlendPolicyViewDataDX12()
```

[Разбор связанной реализации](symbols-0811.md#sym-810457)

<a id="sym-810466"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendPolicyViewDataDX12.h, строка 20 · prototype

```
bool FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::Initialize(const FDisplayClusterProjectionEasyBlendPolicyConfiguration & InEasyBlendConfiguration)
```

[Разбор связанной реализации](symbols-0811.md#sym-810459)

Комментарий исходника

```
BEGIN ~IDisplayClusterProjectionEasyBlendPolicyViewData
```

<a id="sym-810467"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::CalculateWarpBlend

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendPolicyViewDataDX12.h, строка 21 · prototype

```
bool FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::CalculateWarpBlend(FDisplayClusterProjectionEasyBlendPolicyViewInfo & InOutViewInfo)
```

[Разбор связанной реализации](symbols-0811.md#sym-810460)

<a id="sym-810468"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendPolicyViewDataDX12.h, строка 22 · prototype

```
bool FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterProjectionEasyBlendPolicyViewInfo & InViewInfo,FRHITexture * InputTexture,FRHITexture * OutputTexture,FRHIViewport * InRHIViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810461)

<a id="sym-810469"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::HasPreviewMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendPolicyViewDataDX12.h, строка 24 · function

```
bool FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::HasPreviewMesh()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-810470"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::GetPreviewMeshGeometry

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendPolicyViewDataDX12.h, строка 25 · prototype

```
bool FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::GetPreviewMeshGeometry(const FDisplayClusterProjectionEasyBlendPolicyConfiguration & InEasyBlendConfiguration,FDisplayClusterProjectionEasyBlendGeometryExportData & OutMeshData)
```

[Разбор связанной реализации](symbols-0811.md#sym-810464)

<a id="sym-810471"></a>

## FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::ImplRelease

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/EasyBlend/Windows/DX12/DisplayClusterProjectionEasyBlendPolicyViewDataDX12.h, строка 29 · prototype

```
void FDisplayClusterProjectionEasyBlendPolicyViewDataDX12::ImplRelease()
```

[Разбор связанной реализации](symbols-0811.md#sym-810458)

<a id="sym-810472"></a>

## FDisplayClusterProjectionLinkPolicy::FDisplayClusterProjectionLinkPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Link/DisplayClusterProjectionLinkPolicy.cpp, строка 15 · function

```
FDisplayClusterProjectionLinkPolicy::FDisplayClusterProjectionLinkPolicy(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 15–18

```
16 Инициализирует — : FDisplayClusterProjectionPolicyBase(ProjectionPolicyId, InConfigurationProjectionPolicy)
17 Пустое тело функции.
```

<a id="sym-810473"></a>

## FDisplayClusterProjectionLinkPolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Link/DisplayClusterProjectionLinkPolicy.cpp, строка 24 · function

```
const FString & FDisplayClusterProjectionLinkPolicy::GetType() const
```

Границы Ctags · строки 24–28

```
26 Объявляет — static const FString Type(DisplayClusterProjectionStrings::projection::Link);
27 Возвращает Type
```

<a id="sym-810474"></a>

## FDisplayClusterProjectionLinkPolicy::GetParentViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Link/DisplayClusterProjectionLinkPolicy.cpp, строка 30 · function

```
const FString & FDisplayClusterProjectionLinkPolicy::GetParentViewport(IDisplayClusterViewport * InViewport) const
```

Границы Ctags · строки 30–41

```
32 Вызывает check(InViewport)
34 Объявляет — const FDisplayClusterViewport_RenderSettings& RenderSettings = InViewport->GetRenderSettings();
35 Если (RenderSettings.TileSettings.GetType() == EDisplayClusterViewportTileType::Tile)
37   Возвращает RenderSettings.TileSettings.GetSourceViewportId()
40 Возвращает RenderSettings.GetParentViewportId()
```

<a id="sym-810475"></a>

## FDisplayClusterProjectionLinkPolicy::SetupProjectionViewPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Link/DisplayClusterProjectionLinkPolicy.cpp, строка 43 · function

```
void FDisplayClusterProjectionLinkPolicy::SetupProjectionViewPoint(IDisplayClusterViewport * InViewport,const float InDeltaTime,FMinimalViewInfo & InOutViewInfo,float * OutCustomNearClippingPlane)
```

AST · строки 43–57

```
47 Если (IDisplayClusterViewportManager* ViewportManager = InViewport->GetConfiguration().GetViewportManager())
49   Если (IDisplayClusterViewport* ParentViewport = ViewportManager->FindViewport(GetParentViewport(InViewport)))
51     Если (ParentViewport->GetProjectionPolicy().IsValid())
53       Вызывает ParentViewport->GetProjectionPolicy()->SetupProjectionViewPoint(ParentViewport, InDeltaTime, InOutViewInfo, OutCustomNearClippingPlane)
```

<a id="sym-810476"></a>

## FDisplayClusterProjectionLinkPolicy::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Link/DisplayClusterProjectionLinkPolicy.cpp, строка 59 · function

```
bool FDisplayClusterProjectionLinkPolicy::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float NCP,const float FCP)
```

AST · строки 59–88

```
61 Вызывает check(IsInGameThread())
62 Вызывает check(InViewport)
64 Если (IDisplayClusterViewportManager* ViewportManager = InViewport->GetConfiguration().GetViewportManager())
66   Если (IDisplayClusterViewport* ParentViewport = ViewportManager->FindViewport(GetParentViewport(InViewport)))
68     Объявляет — const TArray<FDisplayClusterViewport_Context>& ParentContexts = ParentViewport->GetContexts();
69     Если (InContextNum < (uint32)ParentContexts.Num())
71       Объявляет — bool bResult = true;
72       Если (ParentContexts[InContextNum].bDisableRender && ParentViewport->GetProjectionPolicy().IsValid())
75         Записывает в bResult значение ParentViewport->CalculateView(InContextNum, InOutViewLocation, InOutViewRotation, WorldToMeters)
78       Объявляет — const FDisplayClusterViewport_Context& ParentContext = ParentContexts[InContextNum];
79       Записывает в InOutViewLocation значение ParentContext.ViewLocation
80       Записывает в InOutViewRotation значение ParentContext.ViewRotation
82       Возвращает bResult
87 Возвращает false
```

<a id="sym-810477"></a>

## FDisplayClusterProjectionLinkPolicy::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Link/DisplayClusterProjectionLinkPolicy.cpp, строка 90 · function

```
bool FDisplayClusterProjectionLinkPolicy::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

AST · строки 90–167

```
92 Вызывает check(IsInGameThread())
93 Вызывает check(InViewport)
95 Если (IDisplayClusterViewportManager* ViewportManager = InViewport->GetConfiguration().GetViewportManager())
97   Если (IDisplayClusterViewport* ParentViewport = ViewportManager->FindViewport(GetParentViewport(InViewport)))
99     Объявляет — const TArray<FDisplayClusterViewport_Context>& ParentContexts = ParentViewport->GetContexts();
100     Если (InContextNum < (uint32)ParentContexts.Num())
102       Объявляет — bool bResult = true;
103       Если (ParentContexts[InContextNum].bDisableRender && ParentViewport->GetProjectionPolicy().IsValid())
106         Записывает в bResult значение ParentViewport->GetProjectionMatrix(InContextNum, OutPrjMatrix)
109       Объявляет — const FDisplayClusterViewport_Context& ParentContext = ParentContexts[InContextNum];
112       Объявляет — FVector4 ProjectionAngles = ParentContext.ProjectionData.ProjectionAngles;
114       Объявляет — const FDisplayClusterViewport_RenderSettings& InRenderSettings = InViewport->GetRenderSettings();
115       Если (InRenderSettings.TileSettings.GetType() == EDisplayClusterViewportTileType::Tile && InViewport->GetContexts().IsValidIndex(InContextNum))
118         Объявляет — const FDisplayClusterViewport_Context& InContext = InViewport->GetContexts()[InContextNum];
120         Объявляет — const FIntRect SrcRect = ParentContext.RenderTargetRect;
121         Объявляет — const FIntRect TileDestRect = InContext.TileDestRect;
125         Объявляет — const FVector4 TileFrustumRegion( double(TileDestRect.Min.X - SrcRect.Min.X) / double(SrcRect.Width()), double(TileDestRect.Max.X - SrcRect.Min.X) / double(SrcRect.Width()), 1-double(TileDestRect.Min.Y - SrcRect.Min.Y) / double(SrcRect.Height()), 1-double(TileDestRect.Max.Y - SrcRect.Min.Y) / double(SrcRect.Height()) );
132         Если (ParentContext.ProjectionData.bUseOverscan)
135           Записывает в ProjectionAngles значение ParentContext.ProjectionData.OverscanProjectionAngles
138         Объявляет — const double FrustumWidth = ProjectionAngles.Y - ProjectionAngles.X;
139         Объявляет — const double FrustumHeight = ProjectionAngles.Z - ProjectionAngles.W;
140         Объявляет — const double FrustumLeft = ProjectionAngles.X;
141         Объявляет — const double FrustumBottom = ProjectionAngles.W;
144         Записывает в ProjectionAngles.X значение FrustumLeft + TileFrustumRegion.X * FrustumWidth
145         Записывает в ProjectionAngles.Y значение FrustumLeft + TileFrustumRegion.Y * FrustumWidth
146         Записывает в ProjectionAngles.Z значение FrustumBottom + TileFrustumRegion.Z * FrustumHeight
147         Записывает в ProjectionAngles.W значение FrustumBottom + TileFrustumRegion.W * FrustumHeight
151       Вызывает InViewport->CalculateProjectionMatrix( InContextNum, ProjectionAngles.X,ProjectionAngles.Y, ProjectionAngles.Z, ProjectionAngles.W, ParentContext.ProjectionData.ZNear, ParentContext.ProjectionData.ZFar, false )
159       Записывает в OutPrjMatrix значение InViewport->GetContexts()[InContextNum].ProjectionMatrix
161       Возвращает bResult
166 Возвращает false
```

<a id="sym-810478"></a>

## FDisplayClusterProjectionLinkPolicy::FDisplayClusterProjectionLinkPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Link/DisplayClusterProjectionLinkPolicy.h, строка 17 · prototype

```
FDisplayClusterProjectionLinkPolicy::FDisplayClusterProjectionLinkPolicy(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810472)

<a id="sym-810479"></a>

## FDisplayClusterProjectionLinkPolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Link/DisplayClusterProjectionLinkPolicy.h, строка 23 · prototype

```
const FString & FDisplayClusterProjectionLinkPolicy::GetType() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810473)

Комментарий исходника

```

IDisplayClusterProjectionPolicy
```

<a id="sym-810480"></a>

## FDisplayClusterProjectionLinkPolicy::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Link/DisplayClusterProjectionLinkPolicy.h, строка 27 · prototype

```
bool FDisplayClusterProjectionLinkPolicy::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float NCP,const float FCP)
```

[Разбор связанной реализации](symbols-0811.md#sym-810476)

Комментарий исходника

```
Return values from linked parent viewport
Important note: before doing this, the parent viewports must be updated.
```

<a id="sym-810481"></a>

## FDisplayClusterProjectionLinkPolicy::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Link/DisplayClusterProjectionLinkPolicy.h, строка 28 · prototype

```
bool FDisplayClusterProjectionLinkPolicy::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

[Разбор связанной реализации](symbols-0811.md#sym-810477)

<a id="sym-810482"></a>

## FDisplayClusterProjectionLinkPolicy::SetupProjectionViewPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Link/DisplayClusterProjectionLinkPolicy.h, строка 29 · prototype

```
void FDisplayClusterProjectionLinkPolicy::SetupProjectionViewPoint(IDisplayClusterViewport * InViewport,const float InDeltaTime,FMinimalViewInfo & InOutViewInfo,float * OutCustomNearClippingPlane=nullptr)
```

[Разбор связанной реализации](symbols-0811.md#sym-810475)

<a id="sym-810483"></a>

## FDisplayClusterProjectionLinkPolicy::ShouldUseSourceTextureWithMips

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Link/DisplayClusterProjectionLinkPolicy.h, строка 31 · function

```
bool FDisplayClusterProjectionLinkPolicy::ShouldUseSourceTextureWithMips(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-810484"></a>

## FDisplayClusterProjectionLinkPolicy::GetParentViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Link/DisplayClusterProjectionLinkPolicy.h, строка 38 · prototype

```
const FString & FDisplayClusterProjectionLinkPolicy::GetParentViewport(IDisplayClusterViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810474)

Комментарий исходника

```
Get parent viewport name.
```

<a id="sym-810485"></a>

## FDisplayClusterProjectionLinkPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Link/DisplayClusterProjectionLinkPolicyFactory.cpp, строка 14 · function

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterProjectionLinkPolicyFactory::Create(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 14–27

```
16 Если (!InConfigurationProjectionPolicy)
18   Если (CanShowMsgOnce(ProjectionPolicyId))
20     Вызывает UE_LOGF(LogDisplayClusterProjectionSimple, Error, "Link policy '%ls': null configuration", *ProjectionPolicyId)
22   Возвращает nullptr
25 Вызывает UE_LOGF(LogDisplayClusterProjectionSimple, Verbose, "Instantiating projection policy <%ls> id='%ls'", *InConfigurationProjectionPolicy->Type, *ProjectionPolicyId)
26 Возвращает MakeShared<FDisplayClusterProjectionLinkPolicy, ESPMode::ThreadSafe>(ProjectionPolicyId, InConfigurationProjectionPolicy)
```

<a id="sym-810486"></a>

## FDisplayClusterProjectionLinkPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Link/DisplayClusterProjectionLinkPolicyFactory.h, строка 19 · prototype

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterProjectionLinkPolicyFactory::Create(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810485)

Комментарий исходника

```
~ Begin IDisplayClusterProjectionPolicyFactory
```

<a id="sym-810487"></a>

## UE::DisplayClusterProjection::MPCDIPolicy::GetWarpAPI

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 37 · function

```
IDisplayClusterWarp & UE::DisplayClusterProjection::MPCDIPolicy::GetWarpAPI()
```

Границы Ctags · строки 37–42

```
39 Объявляет — static IDisplayClusterWarp& DisplayClusterWarpAPISingleton = IDisplayClusterWarp::Get();
41 Возвращает DisplayClusterWarpAPISingleton
```

<a id="sym-810488"></a>

## UE::DisplayClusterProjection::MPCDIPolicy::GetShadersAPI

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 44 · function

```
IDisplayClusterShaders & UE::DisplayClusterProjection::MPCDIPolicy::GetShadersAPI()
```

Границы Ctags · строки 44–49

```
46 Объявляет — IDisplayClusterShaders& ShadersAPISingleton = IDisplayClusterShaders::Get();
48 Возвращает ShadersAPISingleton
```

<a id="sym-810489"></a>

## FDisplayClusterProjectionMPCDIPolicy::FDisplayClusterProjectionMPCDIPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 56 · function

```
FDisplayClusterProjectionMPCDIPolicy::FDisplayClusterProjectionMPCDIPolicy(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 56–59

```
57 Инициализирует — : FDisplayClusterProjectionPolicyBase(ProjectionPolicyId, InConfigurationProjectionPolicy)
58 Пустое тело функции.
```

<a id="sym-810490"></a>

## FDisplayClusterProjectionMPCDIPolicy::~FDisplayClusterProjectionMPCDIPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 61 · function

```
FDisplayClusterProjectionMPCDIPolicy::~FDisplayClusterProjectionMPCDIPolicy()
```

Передаёт управление ImplRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает ImplRelease()
```

<a id="sym-810491"></a>

## FDisplayClusterProjectionMPCDIPolicy::SetWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 66 · function

```
void FDisplayClusterProjectionMPCDIPolicy::SetWarpPolicy(IDisplayClusterWarpPolicy * InWarpPolicy)
```

AST · строки 66–71

```
68 Вызывает check(IsInGameThread())
70 Записывает в WarpPolicyInterface значение InWarpPolicy ? InWarpPolicy->ToSharedPtr() : nullptr
```

<a id="sym-810492"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 73 · function

```
IDisplayClusterWarpPolicy * FDisplayClusterProjectionMPCDIPolicy::GetWarpPolicy() const
```

AST · строки 73–78

```
75 Вызывает check(IsInGameThread())
77 Возвращает WarpPolicyInterface.Get()
```

<a id="sym-810493"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetWarpPolicy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 80 · function

```
IDisplayClusterWarpPolicy * FDisplayClusterProjectionMPCDIPolicy::GetWarpPolicy_RenderThread() const
```

AST · строки 80–85

```
82 Вызывает check(IsInRenderingThread())
84 Возвращает WarpPolicyInterface_Proxy.Get()
```

<a id="sym-810494"></a>

## FDisplayClusterProjectionMPCDIPolicy::ShouldSupportICVFX

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 87 · function

```
bool FDisplayClusterProjectionMPCDIPolicy::ShouldSupportICVFX(const IDisplayClusterViewport * InViewport) const
```

AST · строки 87–105

```
89 Вызывает check(IsInGameThread())
90 Вызывает check(InViewport)
92 Если (!WarpBlendInterface.IsValid() || !WarpBlendInterface->ShouldSupportICVFX())
95   Возвращает false
98 Если (WarpPolicyInterface.IsValid() && !WarpPolicyInterface->ShouldSupportICVFX(InViewport))
101   Возвращает false
104 Возвращает true
```

<a id="sym-810495"></a>

## FDisplayClusterProjectionMPCDIPolicy::UpdateProxyData

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 107 · function

```
void FDisplayClusterProjectionMPCDIPolicy::UpdateProxyData(IDisplayClusterViewport * InViewport)
```

AST · строки 107–123

```
109 Вызывает check(InViewport)
111 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterProjectionMPCDIPolicy_UpdateProxyData)( [ This = SharedThis(this), WarpBlendInterfacePtr = WarpBlendInterface, WarPolicyInterfacePtr = WarpPolicyInterface, Contexts = WarpBlendContexts ](FRHICommandListImmediate& RHICmdList) { This->WarpBlendInterface_Proxy = WarpBlendInterfacePtr; This->WarpPolicyInterface_Proxy = WarPolicyInterfacePtr; This->WarpBlendContexts_Proxy = Contexts; })
```

<a id="sym-810496"></a>

## FDisplayClusterProjectionMPCDIPolicy::UpdateProxyData::__anone748acc80102

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 118 · function

```
FDisplayClusterProjectionMPCDIPolicy::UpdateProxyData::__anone748acc80102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 118–122

```
112 Захват лямбды — [ This = SharedThis(this), WarpBlendInterfacePtr = WarpBlendInterface, WarPolicyInterfacePtr = WarpPolicyInterface, Contexts = WarpBlendContexts ]
119 Записывает в This->WarpBlendInterface_Proxy значение WarpBlendInterfacePtr
120 Записывает в This->WarpPolicyInterface_Proxy значение WarPolicyInterfacePtr
121 Записывает в This->WarpBlendContexts_Proxy значение Contexts
```

<a id="sym-810497"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 128 · function

```
const FString & FDisplayClusterProjectionMPCDIPolicy::GetType() const
```

Границы Ctags · строки 128–132

```
130 Объявляет — static const FString Type(DisplayClusterProjectionStrings::projection::MPCDI);
131 Возвращает Type
```

<a id="sym-810498"></a>

## FDisplayClusterProjectionMPCDIPolicy::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 134 · function

```
bool FDisplayClusterProjectionMPCDIPolicy::HandleStartScene(IDisplayClusterViewport * InViewport)
```

AST · строки 134–170

```
136 Если (bInvalidConfiguration)
138   Возвращает false
141 Вызывает check(IsInGameThread())
146 Вызывает WarpBlendContexts.Empty()
148 Если (WarpBlendInterface.IsValid() == false && !CreateWarpBlendFromConfig(InViewport))
151   Записывает в bInvalidConfiguration значение true
153   Если (!IsEditorOperationMode(InViewport))
155     Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Warning, "Couldn't load MPCDI config for viewport '%ls'", *InViewport->GetId())
158   Возвращает false
162 Вызывает WarpBlendContexts.AddDefaulted(2)
164 Если (WarpBlendInterface.IsValid())
166   Вызывает WarpBlendInterface->HandleStartScene(InViewport)
169 Возвращает true
```

<a id="sym-810499"></a>

## FDisplayClusterProjectionMPCDIPolicy::HandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 172 · function

```
void FDisplayClusterProjectionMPCDIPolicy::HandleEndScene(IDisplayClusterViewport * InViewport)
```

AST · строки 172–182

```
174 Вызывает check(IsInGameThread())
176 Если (WarpBlendInterface.IsValid())
178   Вызывает WarpBlendInterface->HandleEndScene(InViewport)
181 Вызывает ImplRelease()
```

<a id="sym-810500"></a>

## FDisplayClusterProjectionMPCDIPolicy::ImplRelease

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 184 · function

```
void FDisplayClusterProjectionMPCDIPolicy::ImplRelease()
```

AST · строки 184–193

```
186 Вызывает ReleaseOriginComponent()
188 Вызывает WarpBlendInterface.Reset()
189 Вызывает WarpBlendContexts.Empty()
191 Вызывает PreviewMeshComponentRef.ResetSceneComponent()
192 Вызывает PreviewEditableMeshComponentRef.ResetSceneComponent()
```

<a id="sym-810501"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetWarpBlendInterface

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 195 · function

```
bool FDisplayClusterProjectionMPCDIPolicy::GetWarpBlendInterface(TSharedPtr<IDisplayClusterWarpBlend,ESPMode::ThreadSafe> & OutWarpBlendInterface) const
```

AST · строки 195–207

```
197 Вызывает check(IsInGameThread())
199 Если (WarpBlendInterface.IsValid())
201   Записывает в OutWarpBlendInterface значение WarpBlendInterface
203   Возвращает true
206 Возвращает false
```

<a id="sym-810502"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetWarpBlendInterface_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 209 · function

```
bool FDisplayClusterProjectionMPCDIPolicy::GetWarpBlendInterface_RenderThread(TSharedPtr<IDisplayClusterWarpBlend,ESPMode::ThreadSafe> & OutWarpBlendInterfaceProxy) const
```

AST · строки 209–221

```
211 Вызывает check(IsInRenderingThread())
213 Если (WarpBlendInterface.IsValid())
215   Записывает в OutWarpBlendInterfaceProxy значение WarpBlendInterface_Proxy
217   Возвращает true
220 Возвращает false
```

<a id="sym-810503"></a>

## FDisplayClusterProjectionMPCDIPolicy::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 223 · function

```
bool FDisplayClusterProjectionMPCDIPolicy::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & InViewOffset,const float WorldToMeters,const float NCP,const float FCP)
```

AST · строки 223–284

```
225 Вызывает check(IsInGameThread())
227 Если (!InViewport || !InViewport->GetContexts().IsValidIndex(InContextNum))
229   Возвращает false
232 Если (WarpBlendInterface.IsValid() == false || WarpBlendContexts.Num() == 0)
234   Если (!IsEditorOperationMode(InViewport))
236     Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Warning, "Invalid warp data for viewport '%ls'", *InViewport->GetId())
239   Возвращает false
243 Объявляет — const float WorldScale = WorldToMeters / 100.f;
246 Объявляет — TSharedPtr<FDisplayClusterWarpEye, ESPMode::ThreadSafe> WarpEye = MakeShared<FDisplayClusterWarpEye, ESPMode::ThreadSafe>(InViewport->ToSharedPtr(), InContextNum);
248 Объявляет — const FDisplayClusterViewport_Context& InContext = InViewport->GetContexts()[InContextNum];
250 Записывает в WarpEye->World2LocalTransform значение InContext.OriginToWorld
253 Записывает в WarpEye->ViewPoint.Location значение InOutViewLocation - InViewOffset
254 Записывает в WarpEye->ViewPoint.EyeOffset значение InViewOffset
255 Записывает в WarpEye->ViewPoint.Rotation значение InOutViewRotation
257 Записывает в WarpEye->WorldScale значение WorldScale
260 Записывает в WarpEye->WarpPolicy значение WarpPolicyInterface
263 Записывает в WarpBlendContexts[InContextNum].bIsValid значение false
266 Если (!WarpBlendInterface->CalcFrustumContext(WarpEye))
268   Возвращает false
272 Записывает в WarpBlendContexts[InContextNum] значение WarpBlendInterface->GetWarpData(InContextNum).WarpContext
275 Записывает в WarpBlendContexts[InContextNum].Origin2WorldTransform значение WarpEye->World2LocalTransform
278 Записывает в InOutViewRotation значение WarpBlendContexts[InContextNum].Rotation
279 Записывает в InOutViewLocation значение WarpBlendContexts[InContextNum].Location
281 Записывает в WarpBlendContexts[InContextNum].bIsValid значение true
283 Возвращает true
```

<a id="sym-810504"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 286 · function

```
bool FDisplayClusterProjectionMPCDIPolicy::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

AST · строки 286–298

```
288 Вызывает check(IsInGameThread())
290 Если (InContextNum < (uint32)WarpBlendContexts.Num())
292   Записывает в OutPrjMatrix значение WarpBlendContexts[InContextNum].ProjectionMatrix
294   Возвращает true
297 Возвращает false
```

<a id="sym-810505"></a>

## FDisplayClusterProjectionMPCDIPolicy::IsFrustumRotatedToFitContextSize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 300 · function

```
bool FDisplayClusterProjectionMPCDIPolicy::IsFrustumRotatedToFitContextSize(IDisplayClusterViewport * InViewport,const uint32 InContextNum)
```

AST · строки 300–310

```
302 Вызывает check(IsInGameThread())
304 Если (WarpBlendContexts.IsValidIndex(InContextNum))
306   Возвращает WarpBlendContexts[InContextNum].bFrustumRotated
309 Возвращает false
```

<a id="sym-810506"></a>

## FDisplayClusterProjectionMPCDIPolicy::IsFrustumRotatedToFitContextSize_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 312 · function

```
bool FDisplayClusterProjectionMPCDIPolicy::IsFrustumRotatedToFitContextSize_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy,const uint32 InContextNum)
```

AST · строки 312–322

```
314 Вызывает check(IsInRenderingThread())
316 Если (WarpBlendContexts_Proxy.IsValidIndex(InContextNum))
318   Возвращает WarpBlendContexts_Proxy[InContextNum].bFrustumRotated
321 Возвращает false
```

<a id="sym-810507"></a>

## FDisplayClusterProjectionMPCDIPolicy::IsWarpBlendSupported

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 324 · function

```
bool FDisplayClusterProjectionMPCDIPolicy::IsWarpBlendSupported(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 324–327

```
326 Возвращает true
```

<a id="sym-810508"></a>

## FDisplayClusterProjectionMPCDIPolicy::IsWarpBlendSupported_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 329 · function

```
bool FDisplayClusterProjectionMPCDIPolicy::IsWarpBlendSupported_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 329–332

```
331 Возвращает true
```

<a id="sym-810509"></a>

## FDisplayClusterProjectionMPCDIPolicy::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 334 · function

```
void FDisplayClusterProjectionMPCDIPolicy::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy)
```

AST · строки 334–495

```
336 Вызывает check(IsInRenderingThread())
338 Если (InViewportProxy==nullptr || WarpBlendInterface_Proxy.IsValid() == false || WarpBlendContexts_Proxy.Num() == 0)
340   Завершает вызов без значения
343 Объявляет — const IDisplayClusterViewportManagerProxy* ViewportManagerProxyPtr = InViewportProxy->GetConfigurationProxy().GetViewportManagerProxy_RenderThread();
344 Если (!ViewportManagerProxyPtr)
346   Завершает вызов без значения
349 Объявляет — TArray<FRHITexture*> InputTextures, OutputTextures;
350 Объявляет — TArray<FIntRect> InputRects, OutputRects;
353 Если (!InViewportProxy->GetResourcesWithRects_RenderThread(EDisplayClusterViewportResourceType::MipsShaderResource, InputTextures, InputRects))
356   Если (!InViewportProxy->GetResourcesWithRects_RenderThread(EDisplayClusterViewportResourceType::InputShaderResource, InputTextures, InputRects))
359     Завершает вызов без значения
365 Если (!InViewportProxy->GetResourcesWithRects_RenderThread(EDisplayClusterViewportResourceType::AfterWarpBlendTargetableResource, OutputTextures, OutputRects))
367   Завершает вызов без значения
370 Объявляет — const FDisplayClusterViewport_RenderSettingsICVFX& SettingsICVFX = InViewportProxy->GetRenderSettingsICVFX_RenderThread();
372 Объявляет — const bool bRenderICVFX = EnumHasAllFlags(SettingsICVFX.RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Target) && InViewportProxy->GetConfigurationProxy().IsICVFXEnabled_RenderThread();
374 Если (bRenderICVFX)
377   Объявляет — FDisplayClusterShaderParameters_ICVFX ShaderICVFX(SettingsICVFX.ICVFX);
380   Цикл — for (int32 ContextNum = 0; ContextNum < InputTextures.Num(); ContextNum++)
383     Вызывает ShaderICVFX.IterateViewportResourcesByPredicate([ContextNum, ViewportManagerProxyPtr, &ShaderICVFX, WarpContext = WarpBlendContexts_Proxy[ContextNum]](FDisplayClusterShaderParametersICVFX_ViewportResource& ViewportResourceIt) { // reset prev resource reference ViewportResourceIt.Texture = nullptr; if(const IDisplayClusterViewportProxy* SrcViewportProxy = ViewportManagerProxyPtr->FindViewport_RenderThread(ViewportResourceIt.ViewportId)) { if (!SrcViewportProxy->GetRenderSettings_RenderThread().bSkipRendering) { TArray<FRHITexture*> RefTextures; // Use for input first MipsShader texture if enabled in viewport render settings if (SrcViewportProxy->GetResources_RenderThread(EDisplayClusterViewportResourceType::MipsShaderResource, RefTextures) || SrcViewportProxy->GetResources_RenderThread(EDisplayClusterViewportResourceType::InputShaderResource, RefTextures)) { if (ContextNum < RefTextures.Num()) { ViewportResourceIt.Texture = RefTextures[ContextNum]; } } } // Override camera context from referenced viewport: if(FDisplayClusterShaderParameters_ICVFX::FCameraSettings* CameraSettings = ShaderICVFX.FindCameraByName(ViewportResourceIt.ViewportId)) { // Support stereo icvfx const TArray<FDisplayClusterViewport_Context>& SrcViewportContexts = SrcViewportProxy->GetContexts_RenderThread(); if (SrcViewportContexts.IsValidIndex(ContextNum)) { // matched camera reference, update context for current eye const FDisplayClusterViewport_Context& InContext = SrcViewportContexts[ContextNum]; // The context stores data in local space. For the shader they must be converted to world space FDisplayClusterShaderParametersICVFX_CameraViewProjection LocalSpaceViewProjection; LocalSpaceViewProjection.ViewLocation = InContext.ViewLocation; LocalSpaceViewProjection.ViewRotation = InContext.ViewRotation; LocalSpaceViewProjection.PrjMatrix = InContext.ProjectionMatrix; CameraSettings->SetViewProjection(LocalSpaceViewProjection, WarpContext.Origin2WorldTransform); } } } })
426     Вызывает ShaderICVFX.CleanupCamerasForRender()
429     Объявляет — FDisplayClusterColorEncoding InputEncoding = InViewportProxy->GetResourceColorEncoding_RenderThread(EDisplayClusterViewportResourceType::InputShaderResource);
430     Если (InputEncoding == EDisplayClusterColorEncoding::Linear)
432       Записывает в ShaderICVFX.LightCardGamma значение 1.0f
434     Иначе
436       Записывает в ShaderICVFX.LightCardGamma значение 2.2f
440     Объявляет — FDisplayClusterShaderParameters_WarpBlend WarpBlendParameters;
442     Записывает в WarpBlendParameters.Context значение WarpBlendContexts_Proxy[ContextNum]
443     Записывает в WarpBlendParameters.WarpInterface значение WarpBlendInterface_Proxy
445     Вызывает WarpBlendParameters.Src.Set(InputTextures[ContextNum], InputRects[ContextNum])
446     Вызывает WarpBlendParameters.Dest.Set(OutputTextures[ContextNum], OutputRects[ContextNum])
448     Записывает в WarpBlendParameters.bRenderAlphaChannel значение InViewportProxy->GetRenderSettings_RenderThread().bWarpBlendRenderAlphaChannel
452     Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPreProcessIcvfx_RenderThread().Broadcast(RHICmdList, InViewportProxy, WarpBlendParameters, ShaderICVFX)
455     Если (!GetShadersAPI().RenderWarpBlend_ICVFX(RHICmdList, WarpBlendParameters, ShaderICVFX))
457       Если (!IsEditorOperationMode_RenderThread(InViewportProxy))
459         Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Warning, "Couldn't apply icvfx warp&blend")
463       Выходит из ближайшего цикла или switch — break;
468   Завершает вызов без значения
472 Цикл — for (int32 ContextNum = 0; ContextNum < InputTextures.Num(); ContextNum++)
475   Объявляет — FDisplayClusterShaderParameters_WarpBlend WarpBlendParameters;
477   Записывает в WarpBlendParameters.Context значение WarpBlendContexts_Proxy[ContextNum]
478   Записывает в WarpBlendParameters.WarpInterface значение WarpBlendInterface_Proxy
480   Вызывает WarpBlendParameters.Src.Set(InputTextures[ContextNum], InputRects[ContextNum])
481   Вызывает WarpBlendParameters.Dest.Set(OutputTextures[ContextNum], OutputRects[ContextNum])
483   Записывает в WarpBlendParameters.bRenderAlphaChannel значение InViewportProxy->GetRenderSettings_RenderThread().bWarpBlendRenderAlphaChannel
485   Если (!GetShadersAPI().RenderWarpBlend_MPCDI(RHICmdList, WarpBlendParameters))
487     Если (!IsEditorOperationMode_RenderThread(InViewportProxy))
489       Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Warning, "Couldn't apply mpcdi warp&blend")
492     Завершает вызов без значения
```

<a id="sym-810510"></a>

## FDisplayClusterProjectionMPCDIPolicy::ApplyWarpBlend_RenderThread::__anone748acc80202

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 384 · function

```
FDisplayClusterProjectionMPCDIPolicy::ApplyWarpBlend_RenderThread::__anone748acc80202(FDisplayClusterShaderParametersICVFX_ViewportResource& ViewportResourceIt)
```

Лямбда AST · строки 384–423

```
383 Захват лямбды — [ContextNum, ViewportManagerProxyPtr, &ShaderICVFX, WarpContext = WarpBlendContexts_Proxy[ContextNum]]
386 Записывает в ViewportResourceIt.Texture значение nullptr
387 Если (const IDisplayClusterViewportProxy* SrcViewportProxy = ViewportManagerProxyPtr->FindViewport_RenderThread(ViewportResourceIt.ViewportId))
389   Если (!SrcViewportProxy->GetRenderSettings_RenderThread().bSkipRendering)
391     Объявляет — TArray<FRHITexture*> RefTextures;
393     Если (SrcViewportProxy->GetResources_RenderThread(EDisplayClusterViewportResourceType::MipsShaderResource, RefTextures) || SrcViewportProxy->GetResources_RenderThread(EDisplayClusterViewportResourceType::InputShaderResource, RefTextures))
396       Если (ContextNum < RefTextures.Num())
398         Записывает в ViewportResourceIt.Texture значение RefTextures[ContextNum]
404   Если (FDisplayClusterShaderParameters_ICVFX::FCameraSettings* CameraSettings = ShaderICVFX.FindCameraByName(ViewportResourceIt.ViewportId))
407     Объявляет — const TArray<FDisplayClusterViewport_Context>& SrcViewportContexts = SrcViewportProxy->GetContexts_RenderThread();
408     Если (SrcViewportContexts.IsValidIndex(ContextNum))
411       Объявляет — const FDisplayClusterViewport_Context& InContext = SrcViewportContexts[ContextNum];
414       Объявляет — FDisplayClusterShaderParametersICVFX_CameraViewProjection LocalSpaceViewProjection;
415       Записывает в LocalSpaceViewProjection.ViewLocation значение InContext.ViewLocation
416       Записывает в LocalSpaceViewProjection.ViewRotation значение InContext.ViewRotation
417       Записывает в LocalSpaceViewProjection.PrjMatrix значение InContext.ProjectionMatrix
419       Вызывает CameraSettings->SetViewProjection(LocalSpaceViewProjection, WarpContext.Origin2WorldTransform)
```

<a id="sym-810511"></a>

## FDisplayClusterProjectionMPCDIPolicy::HasPreviewMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 497 · function

```
bool FDisplayClusterProjectionMPCDIPolicy::HasPreviewMesh(IDisplayClusterViewport * InViewport)
```

AST · строки 497–507

```
499 Если (bIsPreviewMeshEnabled)
501   Возвращает true
504 Вызывает PreviewMeshComponentRef.ResetSceneComponent()
506 Возвращает false
```

<a id="sym-810512"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetOrCreatePreviewMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 509 · function

```
UMeshComponent * FDisplayClusterProjectionMPCDIPolicy::GetOrCreatePreviewMeshComponent(IDisplayClusterViewport * InViewport,bool & bOutIsRootActorComponent)
```

AST · строки 509–534

```
511 Если (!HasPreviewMesh(InViewport))
513   Возвращает nullptr
517 Если (UMeshComponent* ExistsPreviewMeshComp = Cast<UMeshComponent>(PreviewMeshComponentRef.GetOrFindSceneComponent()))
519   Записывает в bOutIsRootActorComponent значение bIsRootActorHasPreviewMeshComponent
520   Возвращает ExistsPreviewMeshComp
524 Если (UMeshComponent* PreviewMeshComp = WarpBlendInterface.IsValid() ? WarpBlendInterface->GetOrCreatePreviewMeshComponent(InViewport, bOutIsRootActorComponent) : nullptr)
527   Вызывает PreviewMeshComponentRef.SetSceneComponent(PreviewMeshComp)
528   Записывает в bIsRootActorHasPreviewMeshComponent значение bOutIsRootActorComponent
530   Возвращает PreviewMeshComp
533 Возвращает nullptr
```

<a id="sym-810513"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetPreviewEditableMeshOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 536 · function

```
USceneComponent * const FDisplayClusterProjectionMPCDIPolicy::GetPreviewEditableMeshOriginComponent(IDisplayClusterViewport * InViewport) const
```

Возвращает результат GetOriginComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–543

```
542 Возвращает GetOriginComponent()
```

<a id="sym-810514"></a>

## FDisplayClusterProjectionMPCDIPolicy::HasPreviewEditableMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 545 · function

```
bool FDisplayClusterProjectionMPCDIPolicy::HasPreviewEditableMesh(IDisplayClusterViewport * InViewport)
```

AST · строки 545–559

```
547 Если (bIsPreviewMeshEnabled && InViewport)
550   Если (WarpPolicyInterface.IsValid() && WarpPolicyInterface->HasPreviewEditableMesh(InViewport))
552     Возвращает true
556 Вызывает PreviewEditableMeshComponentRef.ResetSceneComponent()
558 Возвращает false
```

<a id="sym-810515"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetOrCreatePreviewEditableMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 561 · function

```
UMeshComponent * FDisplayClusterProjectionMPCDIPolicy::GetOrCreatePreviewEditableMeshComponent(IDisplayClusterViewport * InViewport)
```

AST · строки 561–584

```
563 Если (!HasPreviewEditableMesh(InViewport))
565   Возвращает nullptr
569 Если (UMeshComponent* ExistsPreviewEditableMeshComp = Cast<UMeshComponent>(PreviewEditableMeshComponentRef.GetOrFindSceneComponent()))
571   Возвращает ExistsPreviewEditableMeshComp
575 Если (UMeshComponent* PreviewEditableMeshComp = WarpBlendInterface.IsValid() ? WarpBlendInterface->GetOrCreatePreviewEditableMeshComponent(InViewport) : nullptr)
578   Вызывает PreviewEditableMeshComponentRef.SetSceneComponent(PreviewEditableMeshComp)
580   Возвращает PreviewEditableMeshComp
583 Возвращает nullptr
```

<a id="sym-810516"></a>

## FDisplayClusterProjectionMPCDIPolicy::CreateWarpBlendFromConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.cpp, строка 586 · function

```
bool FDisplayClusterProjectionMPCDIPolicy::CreateWarpBlendFromConfig(IDisplayClusterViewport * InViewport)
```

AST · строки 586–681

```
588 Вызывает check(IsInGameThread())
590 Объявляет — bool bResult = false;
592 Объявляет — FDisplayClusterProjectionMPCDIPolicy_ConfigParser CfgData(InViewport, GetParameters());
593 Если (CfgData.IsValid())
596   Вызывает InitializeOriginComponent(InViewport, CfgData.OriginType)
598   Записывает в bIsPreviewMeshEnabled значение CfgData.bEnablePreview
601   Если (CfgData.PFMFile.IsEmpty())
604     Если (CfgData.MPCDIFileName.IsEmpty())
606       Если (!IsEditorOperationMode(InViewport))
608         Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Warning, "File not found: Empty")
611       Возвращает false
614     Если (!FPaths::FileExists(CfgData.MPCDIFileName))
616       Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Warning, "File not found: %ls", *CfgData.MPCDIFileName)
617       Возвращает false
621     Объявляет — const bool bUseScreenComponentForMPCDIProfile2D = CfgData.ScreenComponent && CfgData.MPCDIAttributes.ProfileType == EDisplayClusterWarpProfileType::warp_2D;
622     Если (!bUseScreenComponentForMPCDIProfile2D)
624       Объявляет — FDisplayClusterWarpInitializer_MPCDIFile CreateParameters;
625       Записывает в CreateParameters.MPCDIFileName значение CfgData.MPCDIFileName
626       Записывает в CreateParameters.BufferId значение CfgData.BufferId
627       Записывает в CreateParameters.RegionId значение CfgData.RegionId
629       Записывает в WarpBlendInterface значение GetWarpAPI().Create(CreateParameters)
631     Иначе
633       Объявляет — FDisplayClusterWarpInitializer_MPCDIFile_Profile2DScreen CreateParameters;
634       Записывает в CreateParameters.MPCDIFileName значение CfgData.MPCDIFileName
635       Записывает в CreateParameters.BufferId значение CfgData.BufferId
636       Записывает в CreateParameters.RegionId значение CfgData.RegionId
639       Записывает в CreateParameters.WarpMeshComponent значение CfgData.ScreenComponent
640       Записывает в CreateParameters.PreviewMeshComponent значение CfgData.PreviewScreenComponent
642       Записывает в WarpBlendInterface значение GetWarpAPI().Create(CreateParameters)
645     Если (!WarpBlendInterface.IsValid())
647       Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Warning, "Couldn't load MPCDI file: %ls", *CfgData.MPCDIFileName)
648       Возвращает false
651     Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Verbose, "MPCDI policy has been initialized [%ls:%ls in %ls]", *CfgData.BufferId, *CfgData.RegionId, *CfgData.MPCDIFileName)
652     Возвращает true
655   Объявляет — FDisplayClusterWarpInitializer_PFMFile CreateParameters;
657   Записывает в CreateParameters.MPCDIAttributes значение CfgData.MPCDIAttributes
658   Записывает в CreateParameters.PFMFileName значение CfgData.PFMFile
660   Записывает в CreateParameters.PFMScale значение CfgData.PFMFileScale
661   Записывает в CreateParameters.bIsUnrealGameSpace значение CfgData.bIsUnrealGameSpace
663   Записывает в CreateParameters.AlphaMapFileName значение CfgData.AlphaFile
664   Записывает в CreateParameters.AlphaMapEmbeddedAlpha значение CfgData.AlphaGamma
666   Записывает в CreateParameters.BetaMapFileName значение CfgData.BetaFile
668   Записывает в WarpBlendInterface значение GetWarpAPI().Create(CreateParameters)
670   Если (!WarpBlendInterface.IsValid())
672     Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Error, "Failed to load PFM from file: %ls", *CfgData.PFMFile)
673     Возвращает false
676   Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Verbose, "MPCDI policy has been initialized from PFM '%ls", *CfgData.PFMFile)
677   Возвращает true
680 Возвращает false
```

<a id="sym-810517"></a>

## FDisplayClusterProjectionMPCDIPolicy::FDisplayClusterProjectionMPCDIPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 21 · prototype

```
FDisplayClusterProjectionMPCDIPolicy::FDisplayClusterProjectionMPCDIPolicy(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810489)

<a id="sym-810518"></a>

## FDisplayClusterProjectionMPCDIPolicy::~FDisplayClusterProjectionMPCDIPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 22 · prototype

```
FDisplayClusterProjectionMPCDIPolicy::~FDisplayClusterProjectionMPCDIPolicy()
```

[Разбор связанной реализации](symbols-0811.md#sym-810490)

<a id="sym-810519"></a>

## FDisplayClusterProjectionMPCDIPolicy::ShouldSupportICVFX

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 26 · prototype

```
bool FDisplayClusterProjectionMPCDIPolicy::ShouldSupportICVFX(const IDisplayClusterViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810494)

Комментарий исходника

```
This policy can support ICVFX rendering
```

<a id="sym-810520"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 30 · prototype

```
const FString & FDisplayClusterProjectionMPCDIPolicy::GetType() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810497)

Комментарий исходника

```
~Begin IDisplayClusterProjectionPolicy
```

<a id="sym-810521"></a>

## FDisplayClusterProjectionMPCDIPolicy::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 32 · prototype

```
bool FDisplayClusterProjectionMPCDIPolicy::HandleStartScene(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810498)

<a id="sym-810522"></a>

## FDisplayClusterProjectionMPCDIPolicy::HandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 33 · prototype

```
void FDisplayClusterProjectionMPCDIPolicy::HandleEndScene(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810499)

<a id="sym-810523"></a>

## FDisplayClusterProjectionMPCDIPolicy::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 35 · prototype

```
bool FDisplayClusterProjectionMPCDIPolicy::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float NCP,const float FCP)
```

[Разбор связанной реализации](symbols-0811.md#sym-810503)

<a id="sym-810524"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 36 · prototype

```
bool FDisplayClusterProjectionMPCDIPolicy::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

[Разбор связанной реализации](symbols-0811.md#sym-810504)

<a id="sym-810525"></a>

## FDisplayClusterProjectionMPCDIPolicy::IsFrustumRotatedToFitContextSize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 38 · prototype

```
bool FDisplayClusterProjectionMPCDIPolicy::IsFrustumRotatedToFitContextSize(IDisplayClusterViewport * InViewport,const uint32 InContextNum)
```

[Разбор связанной реализации](symbols-0811.md#sym-810505)

<a id="sym-810526"></a>

## FDisplayClusterProjectionMPCDIPolicy::IsFrustumRotatedToFitContextSize_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 39 · prototype

```
bool FDisplayClusterProjectionMPCDIPolicy::IsFrustumRotatedToFitContextSize_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy,const uint32 InContextNum)
```

[Разбор связанной реализации](symbols-0811.md#sym-810506)

<a id="sym-810527"></a>

## FDisplayClusterProjectionMPCDIPolicy::IsWarpBlendSupported

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 41 · prototype

```
bool FDisplayClusterProjectionMPCDIPolicy::IsWarpBlendSupported(const IDisplayClusterViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810507)

<a id="sym-810528"></a>

## FDisplayClusterProjectionMPCDIPolicy::IsWarpBlendSupported_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 42 · prototype

```
bool FDisplayClusterProjectionMPCDIPolicy::IsWarpBlendSupported_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810508)

<a id="sym-810529"></a>

## FDisplayClusterProjectionMPCDIPolicy::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 44 · prototype

```
void FDisplayClusterProjectionMPCDIPolicy::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810509)

<a id="sym-810530"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetWarpBlendInterface

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 46 · prototype

```
bool FDisplayClusterProjectionMPCDIPolicy::GetWarpBlendInterface(TSharedPtr<class IDisplayClusterWarpBlend,ESPMode::ThreadSafe> & OutWarpBlendInterface) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810501)

<a id="sym-810531"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetWarpBlendInterface_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 47 · prototype

```
bool FDisplayClusterProjectionMPCDIPolicy::GetWarpBlendInterface_RenderThread(TSharedPtr<class IDisplayClusterWarpBlend,ESPMode::ThreadSafe> & OutWarpBlendInterfaceProxy) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810502)

<a id="sym-810532"></a>

## FDisplayClusterProjectionMPCDIPolicy::ShouldUseSourceTextureWithMips

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 49 · function

```
bool FDisplayClusterProjectionMPCDIPolicy::ShouldUseSourceTextureWithMips(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–53

```
52 Возвращает true
```

<a id="sym-810533"></a>

## FDisplayClusterProjectionMPCDIPolicy::ShouldUseAdditionalTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 55 · function

```
bool FDisplayClusterProjectionMPCDIPolicy::ShouldUseAdditionalTargetableResource(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–59

```
58 Возвращает true
```

<a id="sym-810534"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetProjectionPolicyFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 61 · function

```
EDisplayClusterProjectionPolicyFlags FDisplayClusterProjectionMPCDIPolicy::GetProjectionPolicyFlags(const IDisplayClusterViewport * InViewport,const uint32 InContextNum) const
```

AST · строки 61–66

```
63 Возвращает EDisplayClusterProjectionPolicyFlags::EnableFollowCameraFeature | EDisplayClusterProjectionPolicyFlags::UseEyeTracking | EDisplayClusterProjectionPolicyFlags::UseLocalSpace
```

<a id="sym-810535"></a>

## FDisplayClusterProjectionMPCDIPolicy::UpdateProxyData

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 68 · prototype

```
void FDisplayClusterProjectionMPCDIPolicy::UpdateProxyData(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810495)

<a id="sym-810536"></a>

## FDisplayClusterProjectionMPCDIPolicy::SetWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 70 · prototype

```
void FDisplayClusterProjectionMPCDIPolicy::SetWarpPolicy(IDisplayClusterWarpPolicy * InWarpPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810491)

<a id="sym-810537"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 71 · prototype

```
IDisplayClusterWarpPolicy * FDisplayClusterProjectionMPCDIPolicy::GetWarpPolicy() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810492)

<a id="sym-810538"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetWarpPolicy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 72 · prototype

```
IDisplayClusterWarpPolicy * FDisplayClusterProjectionMPCDIPolicy::GetWarpPolicy_RenderThread() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810493)

<a id="sym-810539"></a>

## FDisplayClusterProjectionMPCDIPolicy::HasPreviewMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 74 · prototype

```
bool FDisplayClusterProjectionMPCDIPolicy::HasPreviewMesh(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810511)

<a id="sym-810540"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetOrCreatePreviewMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 75 · prototype

```
UMeshComponent * FDisplayClusterProjectionMPCDIPolicy::GetOrCreatePreviewMeshComponent(IDisplayClusterViewport * InViewport,bool & bOutIsRootActorComponent)
```

[Разбор связанной реализации](symbols-0811.md#sym-810512)

<a id="sym-810541"></a>

## FDisplayClusterProjectionMPCDIPolicy::HasPreviewEditableMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 77 · prototype

```
bool FDisplayClusterProjectionMPCDIPolicy::HasPreviewEditableMesh(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810514)

<a id="sym-810542"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetOrCreatePreviewEditableMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 78 · prototype

```
UMeshComponent * FDisplayClusterProjectionMPCDIPolicy::GetOrCreatePreviewEditableMeshComponent(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810515)

<a id="sym-810543"></a>

## FDisplayClusterProjectionMPCDIPolicy::GetPreviewEditableMeshOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 79 · prototype

```
USceneComponent * const FDisplayClusterProjectionMPCDIPolicy::GetPreviewEditableMeshOriginComponent(IDisplayClusterViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810513)

<a id="sym-810544"></a>

## FDisplayClusterProjectionMPCDIPolicy::CreateWarpBlendFromConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 84 · prototype

```
bool FDisplayClusterProjectionMPCDIPolicy::CreateWarpBlendFromConfig(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810516)

<a id="sym-810545"></a>

## FDisplayClusterProjectionMPCDIPolicy::ImplRelease

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy.h, строка 85 · prototype

```
void FDisplayClusterProjectionMPCDIPolicy::ImplRelease()
```

[Разбор связанной реализации](symbols-0811.md#sym-810500)

<a id="sym-810546"></a>

## FDisplayClusterProjectionMPCDIPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicyFactory.cpp, строка 16 · function

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterProjectionMPCDIPolicyFactory::Create(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 16–40

```
18 Если (!InConfigurationProjectionPolicy)
20   Если (CanShowMsgOnce(ProjectionPolicyId))
22     Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Error, "MPCDI policy '%ls': null configuration", *ProjectionPolicyId)
24   Возвращает nullptr
27 Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Verbose, "Instantiating projection policy <%ls>...id='%ls'", *InConfigurationProjectionPolicy->Type, *ProjectionPolicyId)
29 Если (InConfigurationProjectionPolicy->Type.Equals(DisplayClusterProjectionStrings::projection::MPCDI, ESearchCase::IgnoreCase))
31   Возвращает MakeShared<FDisplayClusterProjectionMPCDIPolicy, ESPMode::ThreadSafe>(ProjectionPolicyId, InConfigurationProjectionPolicy)
34 Если (InConfigurationProjectionPolicy->Type.Equals(DisplayClusterProjectionStrings::projection::Mesh, ESearchCase::IgnoreCase))
36   Возвращает MakeShared<FDisplayClusterProjectionMeshPolicy, ESPMode::ThreadSafe>(ProjectionPolicyId, InConfigurationProjectionPolicy)
39 Возвращает MakeShared<FDisplayClusterProjectionMPCDIPolicy, ESPMode::ThreadSafe>(ProjectionPolicyId, InConfigurationProjectionPolicy)
```

<a id="sym-810547"></a>

## FDisplayClusterProjectionMPCDIPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicyFactory.h, строка 19 · prototype

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterProjectionMPCDIPolicyFactory::Create(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810546)

Комментарий исходника

```
~ Begin IDisplayClusterProjectionPolicyFactory
```

<a id="sym-810548"></a>

## FDisplayClusterProjectionMPCDIPolicy_ConfigParser::FDisplayClusterProjectionMPCDIPolicy_ConfigParser

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy_Config.cpp, строка 22 · function

```
FDisplayClusterProjectionMPCDIPolicy_ConfigParser::FDisplayClusterProjectionMPCDIPolicy_ConfigParser(IDisplayClusterViewport * InViewport,const TMap<FString,FString> & InConfigParameters)
```

AST · строки 22–27

```
23 Инициализирует — : ConfigParameters(InConfigParameters) , Viewport(InViewport ? InViewport->ToSharedPtr() : nullptr)
26 Записывает в bValid значение Viewport.IsValid() && ReadConfig()
```

<a id="sym-810549"></a>

## FDisplayClusterProjectionMPCDIPolicy_ConfigParser::ReadConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy_Config.cpp, строка 29 · function

```
bool FDisplayClusterProjectionMPCDIPolicy_ConfigParser::ReadConfig()
```

AST · строки 29–64

```
31 Объявляет — FString MPCDITypeKey;
32 Если (DisplayClusterHelpers::map::template ExtractValue(ConfigParameters, DisplayClusterProjectionStrings::cfg::mpcdi::MPCDITypeKey, MPCDITypeKey))
34   Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Verbose, "Found Argument '%ls'='%ls'", DisplayClusterProjectionStrings::cfg::mpcdi::MPCDITypeKey, *MPCDITypeKey)
37 Если (MPCDITypeKey.IsEmpty())
39   Если (!FDisplayClusterProjectionPolicyBase::IsEditorOperationMode(Viewport.Get()))
41     Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Error, "Undefined mpcdi type key '%ls'='%ls'", DisplayClusterProjectionStrings::cfg::mpcdi::MPCDITypeKey, *MPCDITypeKey)
44   Возвращает false
47 Если (!ImplGetBaseConfig())
49   Возвращает false
52 Если (MPCDITypeKey.Compare(DisplayClusterProjectionStrings::cfg::mpcdi::TypeMPCDI) == 0)
54   Возвращает ImplGetMPCDIConfig()
56 Иначе
56   Если (MPCDITypeKey.Compare(DisplayClusterProjectionStrings::cfg::mpcdi::TypePFM) == 0)
58     Возвращает ImplGetPFMConfig()
61 Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Error, "Unknown mpcdi type key '%ls'='%ls'", DisplayClusterProjectionStrings::cfg::mpcdi::MPCDITypeKey, *MPCDITypeKey)
63 Возвращает false
```

<a id="sym-810550"></a>

## FDisplayClusterProjectionMPCDIPolicy_ConfigParser::ImplGetMPCDIConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy_Config.cpp, строка 66 · function

```
bool FDisplayClusterProjectionMPCDIPolicy_ConfigParser::ImplGetMPCDIConfig()
```

AST · строки 66–114

```
69 Объявляет — FString LocalMPCDIFileName;
70 Если (DisplayClusterHelpers::map::template ExtractValue(ConfigParameters, DisplayClusterProjectionStrings::cfg::mpcdi::File, LocalMPCDIFileName))
72   Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Verbose, "Found mpcdi file name for %ls:%ls - %ls", *BufferId, *RegionId, *LocalMPCDIFileName)
73   Записывает в MPCDIFileName значение DisplayClusterHelpers::filesystem::GetFullPathForConfigResource(LocalMPCDIFileName)
76 Если (MPCDIFileName.IsEmpty())
78   Возвращает false
82 Если (!DisplayClusterHelpers::map::template ExtractValue(ConfigParameters, DisplayClusterProjectionStrings::cfg::mpcdi::Buffer, BufferId))
84   Если (!FDisplayClusterProjectionPolicyBase::IsEditorOperationMode(Viewport.Get()))
86     Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Error, "Argument '%ls' not found in the config file", DisplayClusterProjectionStrings::cfg::mpcdi::Buffer)
89   Возвращает false
92 Если (BufferId.IsEmpty())
94   Возвращает false
98 Если (!DisplayClusterHelpers::map::template ExtractValue(ConfigParameters, DisplayClusterProjectionStrings::cfg::mpcdi::Region, RegionId))
100   Если (!FDisplayClusterProjectionPolicyBase::IsEditorOperationMode(Viewport.Get()))
102     Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Error, "Argument '%ls' not found in the config file", DisplayClusterProjectionStrings::cfg::mpcdi::Region)
105   Возвращает false
108 Если (RegionId.IsEmpty())
110   Возвращает false
113 Возвращает true
```

<a id="sym-810551"></a>

## FDisplayClusterProjectionMPCDIPolicy_ConfigParser::ImplGetPFMConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy_Config.cpp, строка 116 · function

```
bool FDisplayClusterProjectionMPCDIPolicy_ConfigParser::ImplGetPFMConfig()
```

AST · строки 116–167

```
119 Объявляет — FString LocalPFMFile;
120 Если (DisplayClusterHelpers::map::template ExtractValue(ConfigParameters, DisplayClusterProjectionStrings::cfg::mpcdi::FilePFM, LocalPFMFile))
122   Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Verbose, "Found Argument '%ls'='%ls'", DisplayClusterProjectionStrings::cfg::mpcdi::FilePFM, *LocalPFMFile)
123   Записывает в PFMFile значение DisplayClusterHelpers::filesystem::GetFullPathForConfigResource(LocalPFMFile)
126 Если (PFMFile.IsEmpty())
128   Возвращает false
132 Записывает в PFMFileScale значение 1
133 Если (DisplayClusterHelpers::map::template ExtractValueFromString(ConfigParameters, DisplayClusterProjectionStrings::cfg::mpcdi::WorldScale, PFMFileScale))
135   Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Verbose, "Found WorldScale value - %.f", PFMFileScale)
138 Записывает в bIsUnrealGameSpace значение false
139 Если (DisplayClusterHelpers::map::template ExtractValueFromString(ConfigParameters, DisplayClusterProjectionStrings::cfg::mpcdi::UseUnrealAxis, bIsUnrealGameSpace))
141   Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Verbose, "Found bIsUnrealGameSpace value - %ls", bIsUnrealGameSpace ? TEXT("true") : TEXT("false"))
145 Объявляет — FString LocalAlphaFile;
146 Если (DisplayClusterHelpers::map::template ExtractValueFromString(ConfigParameters, DisplayClusterProjectionStrings::cfg::mpcdi::FileAlpha, LocalAlphaFile))
148   Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Verbose, "Found external AlphaMap file - %ls", *LocalAlphaFile)
149   Записывает в AlphaFile значение DisplayClusterHelpers::filesystem::GetFullPathForConfigResource(LocalAlphaFile)
152 Записывает в AlphaGamma значение 1
153 Если (DisplayClusterHelpers::map::template ExtractValueFromString(ConfigParameters, DisplayClusterProjectionStrings::cfg::mpcdi::AlphaGamma, AlphaGamma))
155   Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Verbose, "Found AlphaGamma value - %.f", AlphaGamma)
159 Объявляет — FString LocalBetaFile;
160 Если (DisplayClusterHelpers::map::template ExtractValueFromString(ConfigParameters, DisplayClusterProjectionStrings::cfg::mpcdi::FileBeta, LocalBetaFile))
162   Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Verbose, "Found external BetaMap file - %ls", *LocalBetaFile)
163   Записывает в BetaFile значение DisplayClusterHelpers::filesystem::GetFullPathForConfigResource(LocalBetaFile)
166 Возвращает true
```

<a id="sym-810552"></a>

## FDisplayClusterProjectionMPCDIPolicy_ConfigParser::ImplGetBaseConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy_Config.cpp, строка 169 · function

```
bool FDisplayClusterProjectionMPCDIPolicy_ConfigParser::ImplGetBaseConfig()
```

AST · строки 169–262

```
172 Если (DisplayClusterHelpers::map::template ExtractValue(ConfigParameters, DisplayClusterProjectionStrings::cfg::mpcdi::Origin, OriginType))
174   Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Verbose, "Found origin node - %ls", *OriginType)
176 Иначе
178   Если (!FDisplayClusterProjectionPolicyBase::IsEditorOperationMode(Viewport.Get()))
180     Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Log, "No origin node found. VR root will be used as default.")
184 Записывает в bEnablePreview значение false
185 Если (DisplayClusterHelpers::map::template ExtractValueFromString(ConfigParameters, DisplayClusterProjectionStrings::cfg::mpcdi::EnablePreview, bEnablePreview))
187   Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Verbose, "Found EnablePreview value - %ls", bEnablePreview ? TEXT("true") : TEXT("false"))
191 Объявляет — FString ScreenComponentName;
192 Если (DisplayClusterHelpers::map::template ExtractValue(ConfigParameters, DisplayClusterProjectionStrings::cfg::mpcdi::Component, ScreenComponentName))
194   Если (!ScreenComponentName.IsEmpty())
196     Если (ADisplayClusterRootActor* SceneRootActor = Viewport->GetConfiguration().GetRootActor(EDisplayClusterRootActorType::Scene))
198       Если (UDisplayClusterScreenComponent* ScreenComp = SceneRootActor->GetComponentByName<UDisplayClusterScreenComponent>(ScreenComponentName))
200         Записывает в ScreenComponent значение ScreenComp
204     Если (ADisplayClusterRootActor* PreviewRootActor = Viewport->GetConfiguration().GetRootActor(EDisplayClusterRootActorType::Preview))
206       Если (UDisplayClusterScreenComponent* PreviewScreenComp = PreviewRootActor->GetComponentByName<UDisplayClusterScreenComponent>(ScreenComponentName))
208         Записывает в PreviewScreenComponent значение PreviewScreenComp
215 Объявляет — FString MPCDITypeStr;
216 Если (!DisplayClusterHelpers::map::template ExtractValue(ConfigParameters, DisplayClusterProjectionStrings::cfg::mpcdi::MPCDIType, MPCDITypeStr))
218   Записывает в MPCDIAttributes.ProfileType значение EDisplayClusterWarpProfileType::warp_A3D
220 Иначе
222   Записывает в MPCDIAttributes.ProfileType значение UE::DisplayClusterProjectionHelpers::MPCDI::ProfileTypeFromString(MPCDITypeStr)
224   Если (MPCDIAttributes.ProfileType == EDisplayClusterWarpProfileType::Invalid)
226     Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Error, "Argument '%ls' has unknown value '%ls'", DisplayClusterProjectionStrings::cfg::mpcdi::MPCDIType, *MPCDITypeStr)
227     Возвращает false
231 Выбор ветви — switch (MPCDIAttributes.ProfileType)
233   Ветка EDisplayClusterWarpProfileType::warp_2D
236     Объявляет — FIntPoint BufferRes;
237     Если (DisplayClusterHelpers::map::template ExtractValueFromString(ConfigParameters, DisplayClusterProjectionStrings::cfg::mpcdi::Attributes::Buffer::Resolution, BufferRes))
239       Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Verbose, "Found buffer resolution %ls", *DisplayClusterTypesConverter::ToString(BufferRes))
240       Записывает в MPCDIAttributes.Buffer.Resolution значение BufferRes
243     Объявляет — FVector2D RegionPos(0,0), RegionSize(1,1);
244     Если (DisplayClusterHelpers::map::template ExtractValueFromString(ConfigParameters, DisplayClusterProjectionStrings::cfg::mpcdi::Attributes::Region::Pos, RegionPos) && DisplayClusterHelpers::map::template ExtractValueFromString(ConfigParameters, DisplayClusterProjectionStrings::cfg::mpcdi::Attributes::Region::Size, RegionSize))
247       Вызывает UE_LOGF(LogDisplayClusterProjectionMPCDI, Verbose, "Found region pos (%ls) and size (%ls)", *DisplayClusterTypesConverter::ToString(RegionPos), *DisplayClusterTypesConverter::ToString(RegionSize))
249       Записывает в MPCDIAttributes.Region.Pos значение RegionPos
250       Записывает в MPCDIAttributes.Region.Size значение RegionSize
253     Выходит из ближайшего цикла или switch — break;
255   Ветка default
258     Выходит из ближайшего цикла или switch — break;
261 Возвращает true
```

<a id="sym-810553"></a>

## FDisplayClusterProjectionMPCDIPolicy_ConfigParser::FDisplayClusterProjectionMPCDIPolicy_ConfigParser

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy_Config.h, строка 65 · prototype

```
FDisplayClusterProjectionMPCDIPolicy_ConfigParser::FDisplayClusterProjectionMPCDIPolicy_ConfigParser(IDisplayClusterViewport * InViewport,const TMap<FString,FString> & InConfigParameters)
```

[Разбор связанной реализации](symbols-0811.md#sym-810548)

Комментарий исходника

```
Read MPCDI policy configuration from projection policy parameters

@param InViewport         - the projection policy owner viewport
@param InConfigParameters - the projection policy parameters
```

<a id="sym-810554"></a>

## FDisplayClusterProjectionMPCDIPolicy_ConfigParser::IsValid

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy_Config.h, строка 68 · function

```
bool FDisplayClusterProjectionMPCDIPolicy_ConfigParser::IsValid() const
```

AST · строки 68–71

```
70 Возвращает bValid
```

<a id="sym-810555"></a>

## FDisplayClusterProjectionMPCDIPolicy_ConfigParser::ReadConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy_Config.h, строка 75 · prototype

```
bool FDisplayClusterProjectionMPCDIPolicy_ConfigParser::ReadConfig()
```

[Разбор связанной реализации](symbols-0811.md#sym-810549)

Комментарий исходника

```
Implementation of reading the configuration from the parameters.
```

<a id="sym-810556"></a>

## FDisplayClusterProjectionMPCDIPolicy_ConfigParser::ImplGetBaseConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy_Config.h, строка 78 · prototype

```
bool FDisplayClusterProjectionMPCDIPolicy_ConfigParser::ImplGetBaseConfig()
```

[Разбор связанной реализации](symbols-0811.md#sym-810552)

Комментарий исходника

```
Implementation of reading basic parameters.
```

<a id="sym-810557"></a>

## FDisplayClusterProjectionMPCDIPolicy_ConfigParser::ImplGetMPCDIConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy_Config.h, строка 81 · prototype

```
bool FDisplayClusterProjectionMPCDIPolicy_ConfigParser::ImplGetMPCDIConfig()
```

[Разбор связанной реализации](symbols-0811.md#sym-810550)

Комментарий исходника

```
Implementation of parameter reading for the case when we initialize from an MPCDI file.
```

<a id="sym-810558"></a>

## FDisplayClusterProjectionMPCDIPolicy_ConfigParser::ImplGetPFMConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/MPCDI/DisplayClusterProjectionMPCDIPolicy_Config.h, строка 84 · prototype

```
bool FDisplayClusterProjectionMPCDIPolicy_ConfigParser::ImplGetPFMConfig()
```

[Разбор связанной реализации](symbols-0811.md#sym-810551)

Комментарий исходника

```
Implementation of parameter reading for the case when we initialize from an PFM file.
```

<a id="sym-810559"></a>

## FDisplayClusterProjectionManualPolicy::FDisplayClusterProjectionManualPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicy.cpp, строка 18 · function

```
FDisplayClusterProjectionManualPolicy::FDisplayClusterProjectionManualPolicy(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 18–23

```
19 Инициализирует — : FDisplayClusterProjectionPolicyBase(ProjectionPolicyId, InConfigurationProjectionPolicy)
21 Записывает в ProjectionMatrix[0] значение FMatrix(FPlane(1.0f, 0.0f, 0.0f, 0.0f), FPlane(0.0f, 1.0f, 0.0f, 0.0f), FPlane(0.0f, 0.0f, 0.0f, 1.0f), FPlane(0.0f, 0.0f, 1.0f, 0.0f))
22 Записывает в ProjectionMatrix[1] значение ProjectionMatrix[0]
```

<a id="sym-810560"></a>

## FDisplayClusterProjectionManualPolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicy.cpp, строка 29 · function

```
const FString & FDisplayClusterProjectionManualPolicy::GetType() const
```

Границы Ctags · строки 29–33

```
31 Объявляет — static const FString Type(DisplayClusterProjectionStrings::projection::Manual);
32 Возвращает Type
```

<a id="sym-810561"></a>

## FDisplayClusterProjectionManualPolicy::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicy.cpp, строка 35 · function

```
bool FDisplayClusterProjectionManualPolicy::HandleStartScene(IDisplayClusterViewport * InViewport)
```

AST · строки 35–127

```
37 Вызывает check(IsInGameThread())
38 Вызывает UE_LOGF(LogDisplayClusterProjectionManual, Verbose, "Initializing internals for the viewport '%ls'", *InViewport->GetId())
40 Объявляет — FString DataTypeInString;
41 Если (DisplayClusterHelpers::map::template ExtractValueFromString(GetParameters(), FString(DisplayClusterProjectionStrings::cfg::manual::Type), DataTypeInString))
43   Записывает в DataType значение DataTypeFromString(InViewport, DataTypeInString)
45 Иначе
47   Если (!IsEditorOperationMode(InViewport))
49     Вызывает UE_LOGF(LogDisplayClusterProjectionManual, Log, "Undefined manual type '%ls'", *DataTypeInString)
52   Возвращает false
56 Если (!DisplayClusterHelpers::map::template ExtractValueFromString(GetParameters(), FString(DisplayClusterProjectionStrings::cfg::manual::Rotation), ViewRotation))
58   Если (!IsEditorOperationMode(InViewport))
60     Вызывает UE_LOGF(LogDisplayClusterProjectionManual, Log, "No rotation specified for projection policy of viewport '%ls'", *InViewport->GetId())
64 Объявляет — FString RenderType;
65 Вызывает DisplayClusterHelpers::map::template ExtractValueFromString(GetParameters(), FString(DisplayClusterProjectionStrings::cfg::manual::Rendering), RenderType)
68 Если (DataType == EManualDataType::Matrix)
70   Если (RenderType == DisplayClusterProjectionStrings::cfg::manual::RenderingType::Mono)
72     Вызывает DisplayClusterHelpers::map::template ExtractValueFromString(GetParameters(), FString(DisplayClusterProjectionStrings::cfg::manual::Matrix), ProjectionMatrix[0])
74   Иначе
76     Вызывает DisplayClusterHelpers::map::template ExtractValueFromString(GetParameters(), FString(DisplayClusterProjectionStrings::cfg::manual::MatrixLeft), ProjectionMatrix[0])
77     Вызывает DisplayClusterHelpers::map::template ExtractValueFromString(GetParameters(), FString(DisplayClusterProjectionStrings::cfg::manual::MatrixRight), ProjectionMatrix[1])
80 Иначе
80   Если (DataType == EManualDataType::FrustumAngles)
82     Объявляет — FString AnglesLeft;
83     Объявляет — FString AnglesRight;
85     Если (RenderType == DisplayClusterProjectionStrings::cfg::manual::RenderingType::Mono)
87       Вызывает DisplayClusterHelpers::map::template ExtractValue(GetParameters(), FString(DisplayClusterProjectionStrings::cfg::manual::Frustum), AnglesLeft)
89       Если (!ExtractAngles(AnglesLeft, FrustumAngles[0]))
91         Если (!IsEditorOperationMode(InViewport))
93           Вызывает UE_LOGF(LogDisplayClusterProjectionManual, Log, "Couldn't extract frustum angles from value '%ls'", *AnglesLeft)
96         Возвращает false
99     Иначе
101       Вызывает DisplayClusterHelpers::map::template ExtractValue(GetParameters(), FString(DisplayClusterProjectionStrings::cfg::manual::FrustumLeft), AnglesLeft)
102       Вызывает DisplayClusterHelpers::map::template ExtractValue(GetParameters(), FString(DisplayClusterProjectionStrings::cfg::manual::FrustumRight), AnglesRight)
104       Если (!ExtractAngles(AnglesLeft, FrustumAngles[0]))
106         Если (!IsEditorOperationMode(InViewport))
108           Вызывает UE_LOGF(LogDisplayClusterProjectionManual, Log, "Couldn't extract frustum angles from value '%ls'", *AnglesLeft)
111         Возвращает false
114       Если (!ExtractAngles(AnglesRight, FrustumAngles[1]))
116         Если (!IsEditorOperationMode(InViewport))
118           Вызывает UE_LOGF(LogDisplayClusterProjectionManual, Log, "Couldn't extract frustum angles from value '%ls'", *AnglesRight)
121         Возвращает false
126 Возвращает true
```

<a id="sym-810562"></a>

## FDisplayClusterProjectionManualPolicy::SetupProjectionViewPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicy.cpp, строка 129 · function

```
void FDisplayClusterProjectionManualPolicy::SetupProjectionViewPoint(IDisplayClusterViewport * InViewport,const float InDeltaTime,FMinimalViewInfo & InOutViewInfo,float * OutCustomNearClippingPlane)
```

AST · строки 129–133

```
132 Обновляет InOutViewInfo.Rotation операцией += с ViewRotation
```

<a id="sym-810563"></a>

## FDisplayClusterProjectionManualPolicy::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicy.cpp, строка 135 · function

```
bool FDisplayClusterProjectionManualPolicy::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & InViewOffset,const float InWorldToMeters,const float InNCP,const float InFCP)
```

AST · строки 135–147

```
137 Вызывает check(IsInGameThread())
138 Вызывает check(InContextNum < 2)
143 Записывает в NCP значение InNCP
144 Записывает в FCP значение InFCP
146 Возвращает true
```

<a id="sym-810564"></a>

## FDisplayClusterProjectionManualPolicy::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicy.cpp, строка 149 · function

```
bool FDisplayClusterProjectionManualPolicy::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

AST · строки 149–175

```
151 Вызывает check(IsInGameThread())
152 Вызывает check(InContextNum < 2)
154 Объявляет — bool bResult = false;
156 Выбор ветви — switch (DataType)
158   Ветка EManualDataType::Matrix
159     Записывает в OutPrjMatrix значение ProjectionMatrix[InContextNum]
160     Записывает в bResult значение true
161     Выходит из ближайшего цикла или switch — break;
163   Ветка EManualDataType::FrustumAngles
164     Вызывает InViewport->CalculateProjectionMatrix(InContextNum, FrustumAngles[InContextNum].Left, FrustumAngles[InContextNum].Right, FrustumAngles[InContextNum].Top, FrustumAngles[InContextNum].Bottom, NCP, FCP, true)
165     Записывает в OutPrjMatrix значение InViewport->GetContexts()[InContextNum].ProjectionMatrix
167     Записывает в bResult значение true
168     Выходит из ближайшего цикла или switch — break;
170   Ветка default
171     Выходит из ближайшего цикла или switch — break;
174 Возвращает bResult
```

<a id="sym-810565"></a>

## FDisplayClusterProjectionManualPolicy::ExtractAngles

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicy.cpp, строка 177 · function

```
bool FDisplayClusterProjectionManualPolicy::ExtractAngles(const FString & InAngles,FFrustumAngles & OutAngles)
```

AST · строки 177–209

```
179 Объявляет — float Left;
180 Если (!DisplayClusterHelpers::str::ExtractValue(InAngles, FString(DisplayClusterProjectionStrings::cfg::manual::AngleL), Left))
182   Возвращает false
185 Объявляет — float Right;
186 Если (!DisplayClusterHelpers::str::ExtractValue(InAngles, FString(DisplayClusterProjectionStrings::cfg::manual::AngleR), Right))
188   Возвращает false
191 Объявляет — float Top;
192 Если (!DisplayClusterHelpers::str::ExtractValue(InAngles, FString(DisplayClusterProjectionStrings::cfg::manual::AngleT), Top))
194   Возвращает false
197 Объявляет — float Bottom;
198 Если (!DisplayClusterHelpers::str::ExtractValue(InAngles, FString(DisplayClusterProjectionStrings::cfg::manual::AngleB), Bottom))
200   Возвращает false
203 Записывает в OutAngles.Left значение Left
204 Записывает в OutAngles.Right значение Right
205 Записывает в OutAngles.Top значение Top
206 Записывает в OutAngles.Bottom значение Bottom
208 Возвращает true
```

<a id="sym-810566"></a>

## FDisplayClusterProjectionManualPolicy::DataTypeFromString

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicy.cpp, строка 211 · function

```
FDisplayClusterProjectionManualPolicy::EManualDataType FDisplayClusterProjectionManualPolicy::DataTypeFromString(IDisplayClusterViewport * InViewport,const FString & DataTypeInString) const
```

AST · строки 211–230

```
213 Если (DataTypeInString == DisplayClusterProjectionStrings::cfg::manual::FrustumType::Matrix)
215   Возвращает EManualDataType::Matrix
217 Иначе
217   Если (DataTypeInString == DisplayClusterProjectionStrings::cfg::manual::FrustumType::Angles)
219     Возвращает EManualDataType::FrustumAngles
221   Иначе
223     Если (!IsEditorOperationMode(InViewport))
225       Вызывает UE_LOGF(LogDisplayClusterProjectionManual, Log, "Undefined manual type '%ls'. Matrix by default", *DataTypeInString)
229 Возвращает EManualDataType::Matrix
```

<a id="sym-810567"></a>

## FDisplayClusterProjectionManualPolicy::FDisplayClusterProjectionManualPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicy.h, строка 15 · prototype

```
FDisplayClusterProjectionManualPolicy::FDisplayClusterProjectionManualPolicy(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810559)

<a id="sym-810568"></a>

## FDisplayClusterProjectionManualPolicy::GetDataType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicy.h, строка 24 · function

```
EManualDataType FDisplayClusterProjectionManualPolicy::GetDataType() const
```

AST · строки 24–27

```
26 Возвращает DataType
```

<a id="sym-810569"></a>

## FDisplayClusterProjectionManualPolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicy.h, строка 33 · prototype

```
const FString & FDisplayClusterProjectionManualPolicy::GetType() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810560)

Комментарий исходника

```

IDisplayClusterProjectionPolicy
```

<a id="sym-810570"></a>

## FDisplayClusterProjectionManualPolicy::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicy.h, строка 34 · prototype

```
bool FDisplayClusterProjectionManualPolicy::HandleStartScene(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810561)

<a id="sym-810571"></a>

## FDisplayClusterProjectionManualPolicy::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicy.h, строка 35 · prototype

```
bool FDisplayClusterProjectionManualPolicy::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & InViewOffset,const float InWorldToMeters,const float InNCP,const float InFCP)
```

[Разбор связанной реализации](symbols-0811.md#sym-810563)

<a id="sym-810572"></a>

## FDisplayClusterProjectionManualPolicy::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicy.h, строка 36 · prototype

```
bool FDisplayClusterProjectionManualPolicy::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

[Разбор связанной реализации](symbols-0811.md#sym-810564)

<a id="sym-810573"></a>

## FDisplayClusterProjectionManualPolicy::SetupProjectionViewPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicy.h, строка 37 · prototype

```
void FDisplayClusterProjectionManualPolicy::SetupProjectionViewPoint(IDisplayClusterViewport * InViewport,const float InDeltaTime,FMinimalViewInfo & InOutViewInfo,float * OutCustomNearClippingPlane=nullptr)
```

[Разбор связанной реализации](symbols-0811.md#sym-810562)

<a id="sym-810574"></a>

## FDisplayClusterProjectionManualPolicy::ExtractAngles

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicy.h, строка 48 · prototype

```
bool FDisplayClusterProjectionManualPolicy::ExtractAngles(const FString & InAngles,FFrustumAngles & OutAngles)
```

[Разбор связанной реализации](symbols-0811.md#sym-810565)

<a id="sym-810575"></a>

## FDisplayClusterProjectionManualPolicy::DataTypeFromString

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicy.h, строка 51 · prototype

```
EManualDataType FDisplayClusterProjectionManualPolicy::DataTypeFromString(IDisplayClusterViewport * InViewport,const FString & DataTypeInString) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810566)

<a id="sym-810576"></a>

## FDisplayClusterProjectionManualPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicyFactory.cpp, строка 14 · function

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterProjectionManualPolicyFactory::Create(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 14–27

```
16 Если (!InConfigurationProjectionPolicy)
18   Если (CanShowMsgOnce(ProjectionPolicyId))
20     Вызывает UE_LOGF(LogDisplayClusterProjectionManual, Error, "Manual policy '%ls': null configuration", *ProjectionPolicyId)
22   Возвращает nullptr
25 Вызывает UE_LOGF(LogDisplayClusterProjectionManual, Verbose, "Instantiating projection policy <%ls> id='%ls'", *InConfigurationProjectionPolicy->Type, *ProjectionPolicyId)
26 Возвращает MakeShared<FDisplayClusterProjectionManualPolicy, ESPMode::ThreadSafe>(ProjectionPolicyId, InConfigurationProjectionPolicy)
```

<a id="sym-810577"></a>

## FDisplayClusterProjectionManualPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Manual/DisplayClusterProjectionManualPolicyFactory.h, строка 19 · prototype

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterProjectionManualPolicyFactory::Create(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810576)

Комментарий исходника

```

IDisplayClusterProjectionPolicyFactory
```

<a id="sym-810578"></a>

## FDisplayClusterProjectionMeshPolicy::FDisplayClusterProjectionMeshPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Mesh/DisplayClusterProjectionMeshPolicy.cpp, строка 46 · function

```
FDisplayClusterProjectionMeshPolicy::FDisplayClusterProjectionMeshPolicy(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 46–49

```
47 Инициализирует — : FDisplayClusterProjectionMPCDIPolicy(ProjectionPolicyId, InConfigurationProjectionPolicy)
48 Пустое тело функции.
```

<a id="sym-810579"></a>

## FDisplayClusterProjectionMeshPolicy::CreateWarpMeshInterface

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Mesh/DisplayClusterProjectionMeshPolicy.cpp, строка 51 · function

```
bool FDisplayClusterProjectionMeshPolicy::CreateWarpMeshInterface(IDisplayClusterViewport * InViewport)
```

AST · строки 51–117

```
53 Вызывает check(IsInGameThread())
55 Если (!WarpBlendInterface.IsValid())
58   Объявляет — FDisplayClusterProjectionMeshPolicyConfiguration WarpCfg;
59   Если (!GetWarpMeshConfiguration(InViewport, WarpCfg))
61     Возвращает false
65   Записывает в bIsPreviewMeshEnabled значение true
68   Вызывает InitializeOriginComponent(InViewport, TEXT(""))
70   Объявляет — static IDisplayClusterWarp& DisplayClusterWarpAPI = IDisplayClusterWarp::Get();
72   Если (WarpCfg.StaticMeshComponent != nullptr)
74     Объявляет — FDisplayClusterWarpInitializer_StaticMesh CreateParameters;
76     Записывает в CreateParameters.OriginComponent значение GetOriginComponent()
78     Записывает в CreateParameters.PreviewMeshComponent значение WarpCfg.PreviewStaticMeshComponent
80     Записывает в CreateParameters.WarpMeshComponent значение WarpCfg.StaticMeshComponent
81     Записывает в CreateParameters.StaticMeshComponentLODIndex значение WarpCfg.StaticMeshComponentLODIndex
83     Записывает в CreateParameters.BaseUVIndex значение WarpCfg.BaseUVIndex
84     Записывает в CreateParameters.ChromakeyUVIndex значение WarpCfg.ChromakeyUVIndex
86     Записывает в WarpBlendInterface значение DisplayClusterWarpAPI.Create(CreateParameters)
88   Иначе
90     Объявляет — FDisplayClusterWarpInitializer_ProceduralMesh CreateParameters;
92     Записывает в CreateParameters.OriginComponent значение GetOriginComponent()
94     Записывает в CreateParameters.PreviewMeshComponent значение WarpCfg.PreviewProceduralMeshComponent
96     Записывает в CreateParameters.WarpMeshComponent значение WarpCfg.ProceduralMeshComponent
97     Записывает в CreateParameters.ProceduralMeshComponentSectionIndex значение WarpCfg.ProceduralMeshComponentSectionIndex
99     Записывает в CreateParameters.BaseUVIndex значение WarpCfg.BaseUVIndex
100     Записывает в CreateParameters.ChromakeyUVIndex значение WarpCfg.ChromakeyUVIndex
102     Записывает в WarpBlendInterface значение DisplayClusterWarpAPI.Create(CreateParameters)
105   Если (!WarpBlendInterface.IsValid())
107     Если (!IsEditorOperationMode(InViewport))
109       Вызывает UE_LOGF(LogDisplayClusterProjectionMesh, Warning, "Couldn't create mesh warpblend interface")
112     Возвращает false
116 Возвращает true
```

<a id="sym-810580"></a>

## FDisplayClusterProjectionMeshPolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Mesh/DisplayClusterProjectionMeshPolicy.cpp, строка 119 · function

```
const FString & FDisplayClusterProjectionMeshPolicy::GetType() const
```

Границы Ctags · строки 119–123

```
121 Объявляет — static const FString Type(DisplayClusterProjectionStrings::projection::Mesh);
122 Возвращает Type
```

<a id="sym-810581"></a>

## FDisplayClusterProjectionMeshPolicy::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Mesh/DisplayClusterProjectionMeshPolicy.cpp, строка 125 · function

```
bool FDisplayClusterProjectionMeshPolicy::HandleStartScene(IDisplayClusterViewport * InViewport)
```

AST · строки 125–153

```
127 Вызывает check(IsInGameThread())
132 Вызывает WarpBlendContexts.Empty()
134 Если (!CreateWarpMeshInterface(InViewport))
136   Если (!IsEditorOperationMode(InViewport))
138     Вызывает UE_LOGF(LogDisplayClusterProjectionMesh, Error, "Couldn't create warp interface for viewport '%ls'", *InViewport->GetId())
141   Возвращает false
145 Вызывает WarpBlendContexts.AddDefaulted(2)
147 Если (WarpBlendInterface.IsValid())
149   Вызывает WarpBlendInterface->HandleStartScene(InViewport)
152 Возвращает true
```

<a id="sym-810582"></a>

## FDisplayClusterProjectionMeshPolicy::GetWarpMeshConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Mesh/DisplayClusterProjectionMeshPolicy.cpp, строка 155 · function

```
bool FDisplayClusterProjectionMeshPolicy::GetWarpMeshConfiguration(IDisplayClusterViewport * InViewport,FDisplayClusterProjectionMeshPolicyConfiguration & OutWarpCfg)
```

AST · строки 155–272

```
157 Вызывает check(InViewport)
160 Объявляет — ADisplayClusterRootActor* PreviewRootActor = InViewport->GetConfiguration().GetRootActor(EDisplayClusterRootActorType::Preview);
161 Объявляет — ADisplayClusterRootActor* SceneRootActor = InViewport->GetConfiguration().GetRootActor(EDisplayClusterRootActorType::Scene);
162 Если (!SceneRootActor)
164   Вызывает UE_LOGF(LogDisplayClusterProjectionMesh, Error, "Couldn't get a VR root object")
165   Возвращает false
168 Объявляет — FString ComponentId;
170 Если (!DisplayClusterHelpers::map::template ExtractValue(GetParameters(), DisplayClusterProjectionStrings::cfg::mesh::Component, ComponentId))
173   Ветка препроцессора — #if WITH_EDITOR
174     Если (ComponentId.IsEmpty())
176       Возвращает false
180   Если (!IsEditorOperationMode(InViewport))
182     Вызывает UE_LOGF(LogDisplayClusterProjectionMesh, Error, "No component ID '%ls' specified for projection policy '%ls'", *ComponentId, *GetId())
185   Возвращает false
188 Объявляет — int32 CfgBaseUVIndex = INDEX_NONE;
189 Если (DisplayClusterHelpers::map::template ExtractValueFromString(GetParameters(), DisplayClusterProjectionStrings::cfg::mesh::BaseUVIndex, CfgBaseUVIndex))
191   Если (CfgBaseUVIndex >= 0)
193     Вызывает UE_LOGF(LogDisplayClusterProjectionMesh, Verbose, "Found BaseUVIndex value - '%d'", CfgBaseUVIndex)
195   Иначе
195     Если (CfgBaseUVIndex != INDEX_NONE)
197       Вызывает UE_LOGF(LogDisplayClusterProjectionMesh, Error, "Invalid BaseUVIndex value - '%d'", CfgBaseUVIndex)
198       Записывает в CfgBaseUVIndex значение INDEX_NONE
201 Записывает в OutWarpCfg.BaseUVIndex значение CfgBaseUVIndex
203 Объявляет — int32 CfgChromakeyUVIndex = INDEX_NONE;
204 Если (DisplayClusterHelpers::map::template ExtractValueFromString(GetParameters(), DisplayClusterProjectionStrings::cfg::mesh::ChromakeyUVIndex, CfgChromakeyUVIndex))
206   Если (CfgChromakeyUVIndex >= 0)
208     Вызывает UE_LOGF(LogDisplayClusterProjectionMesh, Verbose, "Found ChromakeyUVIndex value - '%d'", CfgChromakeyUVIndex)
210   Иначе
210     Если (CfgChromakeyUVIndex != INDEX_NONE)
212       Вызывает UE_LOGF(LogDisplayClusterProjectionMesh, Error, "Invalid ChromakeyUVIndex value - '%d'", CfgChromakeyUVIndex)
213       Записывает в CfgChromakeyUVIndex значение INDEX_NONE
216 Записывает в OutWarpCfg.ChromakeyUVIndex значение CfgChromakeyUVIndex
219 Записывает в OutWarpCfg.StaticMeshComponent значение SceneRootActor->GetComponentByName<UStaticMeshComponent>(ComponentId)
220 Записывает в OutWarpCfg.PreviewStaticMeshComponent значение PreviewRootActor ? PreviewRootActor->GetComponentByName<UStaticMeshComponent>(ComponentId) : nullptr
222 Если (OutWarpCfg.StaticMeshComponent != nullptr)
224   Объявляет — int CfgLODIndex = 0;
225   Если (DisplayClusterHelpers::map::template ExtractValueFromString(GetParameters(), DisplayClusterProjectionStrings::cfg::mesh::LODIndex, CfgLODIndex))
227     Если (CfgLODIndex >= 0)
229       Вызывает UE_LOGF(LogDisplayClusterProjectionMesh, Verbose, "Found StaticMeshComponent LODIndex value - '%d'", CfgLODIndex)
231       Записывает в OutWarpCfg.StaticMeshComponentLODIndex значение CfgLODIndex
233     Иначе
235       Вызывает UE_LOGF(LogDisplayClusterProjectionMesh, Error, "Invalid StaticMeshComponent LODIndex value - '%d'", CfgLODIndex)
239 Иначе
242   Записывает в OutWarpCfg.ProceduralMeshComponent значение SceneRootActor->GetComponentByName<UProceduralMeshComponent>(ComponentId)
243   Записывает в OutWarpCfg.PreviewProceduralMeshComponent значение PreviewRootActor ? PreviewRootActor->GetComponentByName<UProceduralMeshComponent>(ComponentId) : nullptr
245   Если (OutWarpCfg.ProceduralMeshComponent == nullptr)
247     Если (!IsEditorOperationMode(InViewport))
249       Вызывает UE_LOGF(LogDisplayClusterProjectionMesh, Warning, "Couldn't find mesh component '%ls' in RootActor", *ComponentId)
252     Возвращает false
255   Объявляет — int32 CfgSectionIndex = 0;
256   Если (DisplayClusterHelpers::map::template ExtractValueFromString(GetParameters(), DisplayClusterProjectionStrings::cfg::mesh::SectionIndex, CfgSectionIndex))
258     Если (CfgSectionIndex >= 0)
260       Вызывает UE_LOGF(LogDisplayClusterProjectionMesh, Verbose, "Found ProceduralMeshComponent SectionIndex value - '%d'", CfgSectionIndex)
262       Записывает в OutWarpCfg.ProceduralMeshComponentSectionIndex значение CfgSectionIndex
264     Иначе
266       Вызывает UE_LOGF(LogDisplayClusterProjectionMesh, Error, "Invalid ProceduralMeshComponent SectionIndex value - '%d'", CfgSectionIndex)
271 Возвращает true
```

<a id="sym-810583"></a>

## FDisplayClusterProjectionMeshPolicy::FDisplayClusterProjectionMeshPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Mesh/DisplayClusterProjectionMeshPolicy.h, строка 19 · prototype

```
FDisplayClusterProjectionMeshPolicy::FDisplayClusterProjectionMeshPolicy(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810578)

<a id="sym-810584"></a>

## FDisplayClusterProjectionMeshPolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Mesh/DisplayClusterProjectionMeshPolicy.h, строка 25 · prototype

```
const FString & FDisplayClusterProjectionMeshPolicy::GetType() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810580)

Комментарий исходника

```

IDisplayClusterProjectionPolicy
```

<a id="sym-810585"></a>

## FDisplayClusterProjectionMeshPolicy::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Mesh/DisplayClusterProjectionMeshPolicy.h, строка 26 · prototype

```
bool FDisplayClusterProjectionMeshPolicy::HandleStartScene(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810581)

<a id="sym-810586"></a>

## FDisplayClusterProjectionMeshPolicy::CreateWarpMeshInterface

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Mesh/DisplayClusterProjectionMeshPolicy.h, строка 30 · prototype

```
bool FDisplayClusterProjectionMeshPolicy::CreateWarpMeshInterface(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810579)

Комментарий исходника

```
Parse the config data for a mesh id and try to retrieve it from the root actor.
```

<a id="sym-810587"></a>

## FDisplayClusterProjectionMeshPolicy::GetWarpMeshConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Mesh/DisplayClusterProjectionMeshPolicy.h, строка 40 · prototype

```
bool FDisplayClusterProjectionMeshPolicy::GetWarpMeshConfiguration(IDisplayClusterViewport * InViewport,struct FDisplayClusterProjectionMeshPolicyConfiguration & OutWarpCfg)
```

[Разбор связанной реализации](symbols-0811.md#sym-810582)

Комментарий исходника

```
Read mesh policy configuration from the projection policy parameters

@param InViewport - projection policy owner viewport
@param OutWarpCfg - (out) warpblend configuration

@return - true when successful.
```

<a id="sym-810588"></a>

## FDisplayClusterProjectionReferencePolicy::FDisplayClusterProjectionReferencePolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.cpp, строка 19 · function

```
FDisplayClusterProjectionReferencePolicy::FDisplayClusterProjectionReferencePolicy(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 19–31

```
22 Инициализирует — : FDisplayClusterProjectionPolicyBase(ProjectionPolicyId, InConfigurationProjectionPolicy)
24 Если (DisplayClusterHelpers::map::template ExtractValue(GetParameters(), DisplayClusterProjectionStrings::cfg::reference::ViewportId, ReferencedViewportId))
28   Вызывает UE_LOGF(LogDisplayClusterProjectionReference, Verbose, "Found Argument '%ls'='%ls'", DisplayClusterProjectionStrings::cfg::reference::ViewportId, *ReferencedViewportId)
```

<a id="sym-810589"></a>

## FDisplayClusterProjectionReferencePolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.cpp, строка 33 · function

```
const FString & FDisplayClusterProjectionReferencePolicy::GetType() const
```

Границы Ctags · строки 33–38

```
35 Объявляет — static const FString Type(DisplayClusterProjectionStrings::projection::Reference);
37 Возвращает Type
```

<a id="sym-810590"></a>

## FDisplayClusterProjectionReferencePolicy::UpdateProxyData

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.cpp, строка 40 · function

```
void FDisplayClusterProjectionReferencePolicy::UpdateProxyData(IDisplayClusterViewport * InViewport)
```

AST · строки 40–62

```
42 Объявляет — FString ReferencedViewportIdProxy;
43 Объявляет — bool bSupportICVFX = false;
44 Если (IDisplayClusterViewport* SourceViewport = GetSourceViewport(InViewport))
46   Записывает в bSupportICVFX значение SourceViewport->GetProjectionPolicy().IsValid() && SourceViewport->GetProjectionPolicy()->ShouldSupportICVFX(SourceViewport)
47   Записывает в ReferencedViewportIdProxy значение ReferencedViewportId
51 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterProjectionReferencePolicy_UpdateProxyData)( [ This = SharedThis(this), InReferencedViewportId = ReferencedViewportIdProxy, bSupportICVFX = bSupportICVFX ](FRHICommandListImmediate& RHICmdList) { // Update rendering thread resoures This->ReferencedViewportId_RenderThread = InReferencedViewportId; This->bSupportICVFXProxy = bSupportICVFX; })
```

<a id="sym-810591"></a>

## FDisplayClusterProjectionReferencePolicy::UpdateProxyData::__anon91ec0e0c0102

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.cpp, строка 57 · function

```
FDisplayClusterProjectionReferencePolicy::UpdateProxyData::__anon91ec0e0c0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 57–61

```
52 Захват лямбды — [ This = SharedThis(this), InReferencedViewportId = ReferencedViewportIdProxy, bSupportICVFX = bSupportICVFX ]
59 Записывает в This->ReferencedViewportId_RenderThread значение InReferencedViewportId
60 Записывает в This->bSupportICVFXProxy значение bSupportICVFX
```

<a id="sym-810592"></a>

## FDisplayClusterProjectionReferencePolicy::ShouldSupportICVFX

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.cpp, строка 64 · function

```
bool FDisplayClusterProjectionReferencePolicy::ShouldSupportICVFX(const IDisplayClusterViewport * InViewport) const
```

AST · строки 64–74

```
66 Если (IDisplayClusterViewport* SourceViewport = GetSourceViewport(InViewport))
69   Возвращает SourceViewport->GetProjectionPolicy().IsValid() && SourceViewport->GetProjectionPolicy()->ShouldSupportICVFX(SourceViewport)
73 Возвращает false
```

<a id="sym-810593"></a>

## FDisplayClusterProjectionReferencePolicy::ShouldUseSourceTextureWithMips

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.cpp, строка 76 · function

```
bool FDisplayClusterProjectionReferencePolicy::ShouldUseSourceTextureWithMips(const IDisplayClusterViewport * InViewport) const
```

AST · строки 76–88

```
78 Если (IDisplayClusterViewport* SourceViewport = GetSourceViewport(InViewport))
81   Если (SourceViewport->GetProjectionPolicy().IsValid() && SourceViewport->GetProjectionPolicy()->ShouldSupportICVFX(SourceViewport))
83     Возвращает SourceViewport->GetProjectionPolicy()->ShouldUseSourceTextureWithMips(SourceViewport)
87 Возвращает false
```

<a id="sym-810594"></a>

## FDisplayClusterProjectionReferencePolicy::ShouldUseAdditionalTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.cpp, строка 90 · function

```
bool FDisplayClusterProjectionReferencePolicy::ShouldUseAdditionalTargetableResource(const IDisplayClusterViewport * InViewport) const
```

AST · строки 90–102

```
92 Если (IDisplayClusterViewport* SourceViewport = GetSourceViewport(InViewport))
95   Если (SourceViewport->GetProjectionPolicy().IsValid() && SourceViewport->GetProjectionPolicy()->ShouldSupportICVFX(SourceViewport))
97     Возвращает SourceViewport->GetProjectionPolicy()->ShouldUseAdditionalTargetableResource(SourceViewport)
101 Возвращает false
```

<a id="sym-810595"></a>

## FDisplayClusterProjectionReferencePolicy::GetProjectionPolicyFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.cpp, строка 104 · function

```
EDisplayClusterProjectionPolicyFlags FDisplayClusterProjectionReferencePolicy::GetProjectionPolicyFlags(const IDisplayClusterViewport * InViewport,const uint32 InContextNum) const
```

AST · строки 104–116

```
106 Если (IDisplayClusterViewport* SourceViewport = GetSourceViewport(InViewport))
109   Если (SourceViewport->GetProjectionPolicy().IsValid() && SourceViewport->GetProjectionPolicy()->ShouldSupportICVFX(SourceViewport))
111     Возвращает SourceViewport->GetProjectionPolicy()->GetProjectionPolicyFlags(SourceViewport, InContextNum)
115 Возвращает EDisplayClusterProjectionPolicyFlags::None
```

<a id="sym-810596"></a>

## FDisplayClusterProjectionReferencePolicy::IsWarpBlendSupported

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.cpp, строка 118 · function

```
bool FDisplayClusterProjectionReferencePolicy::IsWarpBlendSupported(const IDisplayClusterViewport * InViewport) const
```

AST · строки 118–130

```
120 Если (IDisplayClusterViewport* SourceViewport = GetSourceViewport(InViewport))
123   Если (SourceViewport->GetProjectionPolicy().IsValid() && SourceViewport->GetProjectionPolicy()->ShouldSupportICVFX(SourceViewport))
125     Возвращает SourceViewport->GetProjectionPolicy()->IsWarpBlendSupported(SourceViewport)
129 Возвращает false
```

<a id="sym-810597"></a>

## FDisplayClusterProjectionReferencePolicy::IsWarpBlendSupported_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.cpp, строка 132 · function

```
bool FDisplayClusterProjectionReferencePolicy::IsWarpBlendSupported_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy) const
```

AST · строки 132–146

```
135 Если (!bSupportICVFXProxy)
137   Возвращает false
140 Если (IDisplayClusterViewportProxy* SourceViewportProxy = GetSourceViewport_RenderThread(InViewportProxy))
142   Возвращает SourceViewportProxy->GetProjectionPolicy_RenderThread().IsValid() && SourceViewportProxy->GetProjectionPolicy_RenderThread()->IsWarpBlendSupported_RenderThread(SourceViewportProxy)
145 Возвращает false
```

<a id="sym-810598"></a>

## FDisplayClusterProjectionReferencePolicy::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.cpp, строка 148 · function

```
void FDisplayClusterProjectionReferencePolicy::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy)
```

AST · строки 148–164

```
151 Если (!bSupportICVFXProxy)
153   Завершает вызов без значения
156 Если (IDisplayClusterViewportProxy* SourceViewportProxy = GetSourceViewport_RenderThread(InViewportProxy))
158   Если (SourceViewportProxy->GetProjectionPolicy_RenderThread().IsValid())
161     Вызывает SourceViewportProxy->GetProjectionPolicy_RenderThread()->ApplyWarpBlend_RenderThread(RHICmdList, InViewportProxy)
```

<a id="sym-810599"></a>

## FDisplayClusterProjectionReferencePolicy::PostUpdateBaseConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.cpp, строка 166 · function

```
void FDisplayClusterProjectionReferencePolicy::PostUpdateBaseConfiguration(IDisplayClusterViewport * InViewport) const
```

AST · строки 166–197

```
169 Объявляет — FDisplayClusterViewport_RenderSettings InOutRenderSettings = InViewport->GetRenderSettings();
172 Если (IDisplayClusterViewport* SourceViewport = GetSourceViewport(InViewport))
174   Если (InViewport->UseSameOCIO(SourceViewport))
178     Вызывает InOutRenderSettings.SetViewportOverride(ReferencedViewportId, EDisplayClusterViewportOverrideMode::InternalViewportResources)
180   Иначе
183     Вызывает InOutRenderSettings.SetViewportOverride(ReferencedViewportId, EDisplayClusterViewportOverrideMode::InternalRTT)
187   Вызывает InViewport->SetRenderSettings(InOutRenderSettings)
189 Иначе
192   Записывает в InOutRenderSettings.bEnable значение false
196 Вызывает InViewport->SetRenderSettings(InOutRenderSettings)
```

<a id="sym-810600"></a>

## FDisplayClusterProjectionReferencePolicy::GetSourceViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.cpp, строка 199 · function

```
IDisplayClusterViewport * FDisplayClusterProjectionReferencePolicy::GetSourceViewport(const IDisplayClusterViewport * InViewport) const
```

AST · строки 199–264

```
201 Вызывает check(IsInGameThread())
202 Вызывает check(InViewport)
204 Объявляет — IDisplayClusterViewportManager* ViewportManager = InViewport ? InViewport->GetConfiguration().GetViewportManager() : nullptr;
207 Если (ReferencedViewportId.IsEmpty() || !ViewportManager)
209   Возвращает nullptr
213 Объявляет — IDisplayClusterViewport* SourceViewport = ViewportManager->FindViewport(ReferencedViewportId);
214 Если (!SourceViewport)
217   Если (!EnumHasAnyFlags(LogMsgState, EDisplayClusterProjectionReferencePolicyLogMsgState::InvalidName))
219     Вызывает EnumAddFlags(LogMsgState, EDisplayClusterProjectionReferencePolicyLogMsgState::InvalidName)
221     Вызывает UE_LOGF(LogDisplayClusterProjectionReference, Warning, "The source viewport '%ls' that referenced by the viewport '%ls' not exist.", *ReferencedViewportId, *InViewport->GetId())
226   Возвращает nullptr
230 Если (SourceViewport->GetClusterNodeId() != InViewport->GetClusterNodeId())
232   Если (!EnumHasAnyFlags(LogMsgState, EDisplayClusterProjectionReferencePolicyLogMsgState::LocalNode))
234     Вызывает EnumAddFlags(LogMsgState, EDisplayClusterProjectionReferencePolicyLogMsgState::LocalNode)
236     Вызывает UE_LOGF(LogDisplayClusterProjectionReference, Warning, "The source viewport '%ls' that referenced by the viewport '%ls' must be on the same node.", *ReferencedViewportId, *InViewport->GetId())
241   Возвращает nullptr
245 Если (SourceViewport->GetRenderSettings().IsViewportOverridden() || (SourceViewport->GetProjectionPolicy().IsValid() && SourceViewport->GetProjectionPolicy()->GetType() == GetType()))
248   Если (!EnumHasAnyFlags(LogMsgState, EDisplayClusterProjectionReferencePolicyLogMsgState::Recursion))
250     Вызывает EnumAddFlags(LogMsgState, EDisplayClusterProjectionReferencePolicyLogMsgState::Recursion)
252     Вызывает UE_LOGF(LogDisplayClusterProjectionReference, Warning, "The source viewport '%ls' that referenced by the viewport '%ls' can't be referenced.", *ReferencedViewportId, *InViewport->GetId())
257   Возвращает nullptr
261 Записывает в LogMsgState значение EDisplayClusterProjectionReferencePolicyLogMsgState::None
263 Возвращает SourceViewport
```

<a id="sym-810601"></a>

## FDisplayClusterProjectionReferencePolicy::GetSourceViewport_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.cpp, строка 266 · function

```
IDisplayClusterViewportProxy * FDisplayClusterProjectionReferencePolicy::GetSourceViewport_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy) const
```

AST · строки 266–332

```
268 Вызывает check(IsInRenderingThread())
269 Вызывает check(InViewportProxy)
271 Объявляет — IDisplayClusterViewportManagerProxy* ViewportManagerProxy = InViewportProxy ? InViewportProxy->GetConfigurationProxy().GetViewportManagerProxy_RenderThread() : nullptr;
274 Если (ReferencedViewportId_RenderThread.IsEmpty() || !ViewportManagerProxy)
276   Возвращает nullptr
280 Объявляет — IDisplayClusterViewportProxy* SourceViewportProxy = ViewportManagerProxy->FindViewport_RenderThread(ReferencedViewportId_RenderThread);
281 Если (!SourceViewportProxy)
284   Если (!EnumHasAnyFlags(LogMsgState_RenderThread, EDisplayClusterProjectionReferencePolicyLogMsgState::InvalidName))
286     Вызывает EnumAddFlags(LogMsgState_RenderThread, EDisplayClusterProjectionReferencePolicyLogMsgState::InvalidName)
288     Вызывает UE_LOGF(LogDisplayClusterProjectionReference, Warning, "The source viewport proxy '%ls' that referenced by the viewport '%ls' not exist.", *ReferencedViewportId, *InViewportProxy->GetId())
293   Возвращает nullptr
297 Если (SourceViewportProxy->GetClusterNodeId() != InViewportProxy->GetClusterNodeId())
299   Если (!EnumHasAnyFlags(LogMsgState_RenderThread, EDisplayClusterProjectionReferencePolicyLogMsgState::LocalNode))
301     Вызывает EnumAddFlags(LogMsgState_RenderThread, EDisplayClusterProjectionReferencePolicyLogMsgState::LocalNode)
303     Вызывает UE_LOGF(LogDisplayClusterProjectionReference, Warning, "The source viewport proxy '%ls' that referenced by the viewport '%ls' must be on the same node.", *ReferencedViewportId, *InViewportProxy->GetId())
308   Возвращает nullptr
312 Если (SourceViewportProxy->GetRenderSettings_RenderThread().IsViewportOverridden()|| ( SourceViewportProxy->GetProjectionPolicy_RenderThread().IsValid() && SourceViewportProxy->GetProjectionPolicy_RenderThread()->GetType() == GetType()))
316   Если (!EnumHasAnyFlags(LogMsgState_RenderThread, EDisplayClusterProjectionReferencePolicyLogMsgState::Recursion))
318     Вызывает EnumAddFlags(LogMsgState_RenderThread, EDisplayClusterProjectionReferencePolicyLogMsgState::Recursion)
320     Вызывает UE_LOGF(LogDisplayClusterProjectionReference, Warning, "The source viewport proxy '%ls' that referenced by the viewport '%ls' can't be referenced.", *ReferencedViewportId, *InViewportProxy->GetId())
325   Возвращает nullptr
329 Записывает в LogMsgState_RenderThread значение EDisplayClusterProjectionReferencePolicyLogMsgState::None
331 Возвращает SourceViewportProxy
```

<a id="sym-810602"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.h, строка 23 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterProjectionReferencePolicyLogMsgState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-810603"></a>

## FDisplayClusterProjectionReferencePolicy::FDisplayClusterProjectionReferencePolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.h, строка 33 · prototype

```
FDisplayClusterProjectionReferencePolicy::FDisplayClusterProjectionReferencePolicy(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810588)

<a id="sym-810604"></a>

## FDisplayClusterProjectionReferencePolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.h, строка 39 · prototype

```
const FString & FDisplayClusterProjectionReferencePolicy::GetType() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810589)

Комментарий исходника

```
~Begin IDisplayClusterProjectionPolicy
```

<a id="sym-810605"></a>

## FDisplayClusterProjectionReferencePolicy::ShouldSupportICVFX

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.h, строка 41 · prototype

```
bool FDisplayClusterProjectionReferencePolicy::ShouldSupportICVFX(const IDisplayClusterViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810592)

<a id="sym-810606"></a>

## FDisplayClusterProjectionReferencePolicy::PostUpdateBaseConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.h, строка 42 · prototype

```
void FDisplayClusterProjectionReferencePolicy::PostUpdateBaseConfiguration(IDisplayClusterViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810599)

<a id="sym-810607"></a>

## FDisplayClusterProjectionReferencePolicy::IsWarpBlendSupported

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.h, строка 44 · prototype

```
bool FDisplayClusterProjectionReferencePolicy::IsWarpBlendSupported(const IDisplayClusterViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810596)

<a id="sym-810608"></a>

## FDisplayClusterProjectionReferencePolicy::IsWarpBlendSupported_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.h, строка 45 · prototype

```
bool FDisplayClusterProjectionReferencePolicy::IsWarpBlendSupported_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810597)

<a id="sym-810609"></a>

## FDisplayClusterProjectionReferencePolicy::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.h, строка 47 · prototype

```
void FDisplayClusterProjectionReferencePolicy::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810598)

<a id="sym-810610"></a>

## FDisplayClusterProjectionReferencePolicy::ShouldUseSourceTextureWithMips

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.h, строка 49 · prototype

```
bool FDisplayClusterProjectionReferencePolicy::ShouldUseSourceTextureWithMips(const IDisplayClusterViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810593)

<a id="sym-810611"></a>

## FDisplayClusterProjectionReferencePolicy::ShouldUseAdditionalTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.h, строка 50 · prototype

```
bool FDisplayClusterProjectionReferencePolicy::ShouldUseAdditionalTargetableResource(const IDisplayClusterViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810594)

<a id="sym-810612"></a>

## FDisplayClusterProjectionReferencePolicy::GetProjectionPolicyFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.h, строка 52 · prototype

```
EDisplayClusterProjectionPolicyFlags FDisplayClusterProjectionReferencePolicy::GetProjectionPolicyFlags(const IDisplayClusterViewport * InViewport,const uint32 InContextNum) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810595)

<a id="sym-810613"></a>

## FDisplayClusterProjectionReferencePolicy::UpdateProxyData

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.h, строка 54 · prototype

```
void FDisplayClusterProjectionReferencePolicy::UpdateProxyData(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810590)

<a id="sym-810614"></a>

## FDisplayClusterProjectionReferencePolicy::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.h, строка 56 · function

```
bool FDisplayClusterProjectionReferencePolicy::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float NCP,const float FCP)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–68

```
67 Возвращает false
```

<a id="sym-810615"></a>

## FDisplayClusterProjectionReferencePolicy::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.h, строка 70 · function

```
bool FDisplayClusterProjectionReferencePolicy::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–77

```
76 Возвращает false
```

<a id="sym-810616"></a>

## FDisplayClusterProjectionReferencePolicy::GetSourceViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.h, строка 82 · prototype

```
IDisplayClusterViewport * FDisplayClusterProjectionReferencePolicy::GetSourceViewport(const IDisplayClusterViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810600)

Комментарий исходника

```
Return viewport referenced by this policy.
```

<a id="sym-810617"></a>

## FDisplayClusterProjectionReferencePolicy::GetSourceViewport_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicy.h, строка 85 · prototype

```
IDisplayClusterViewportProxy * FDisplayClusterProjectionReferencePolicy::GetSourceViewport_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810601)

Комментарий исходника

```
Return viewport proxy referenced by this policy.
```

<a id="sym-810618"></a>

## FDisplayClusterProjectionReferencePolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicyFactory.cpp, строка 8 · function

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterProjectionReferencePolicyFactory::Create(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 8–25

```
12 Если (!InConfigurationProjectionPolicy)
14   Если (CanShowMsgOnce(ProjectionPolicyId))
16     Вызывает UE_LOGF(LogDisplayClusterProjectionReference, Error, "Reference policy '%ls': null configuration", *ProjectionPolicyId)
18   Возвращает nullptr
21 Вызывает UE_LOGF(LogDisplayClusterProjectionReference, Verbose, "Instantiating projection policy <%ls> id='%ls'", *InConfigurationProjectionPolicy->Type, *ProjectionPolicyId)
24 Возвращает MakeShared<FDisplayClusterProjectionReferencePolicy, ESPMode::ThreadSafe>(ProjectionPolicyId, InConfigurationProjectionPolicy)
```

<a id="sym-810619"></a>

## FDisplayClusterProjectionReferencePolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/Reference/DisplayClusterProjectionReferencePolicyFactory.h, строка 17 · prototype

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterProjectionReferencePolicyFactory::Create(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810618)

Комментарий исходника

```
~Begin IDisplayClusterProjectionPolicyFactory
```

<a id="sym-810620"></a>

## FDisplayClusterProjectionVIOSOGeometryExportData::GenerateVIOSOGeometryNormals

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOGeometryExportData.cpp, строка 29 · function

```
void FDisplayClusterProjectionVIOSOGeometryExportData::GenerateVIOSOGeometryNormals()
```

AST · строки 29–57

```
31 Вызывает Normal.Empty()
33 Объявляет — const int32 TotalTriangles = Triangles.Num() / 3;
34 Цикл — for (int32 TriIndex = 0; TriIndex < TotalTriangles; TriIndex++)
36   Объявляет — const int32 InTriangleIndex = TriIndex * 3;
38   Объявляет — const int32 f0 = Triangles[InTriangleIndex];
39   Объявляет — const int32 f1 = Triangles[InTriangleIndex + 1];
40   Объявляет — const int32 f2 = Triangles[InTriangleIndex + 2];
43   Записывает в Triangles[InTriangleIndex] значение f2
44   Записывает в Triangles[InTriangleIndex + 1] значение f1
45   Записывает в Triangles[InTriangleIndex + 2] значение f0
48   Объявляет — const FVector FaceDir1 = Vertices[f1] - Vertices[f0];
49   Объявляет — const FVector FaceDir2 = Vertices[f2] - Vertices[f0];
51   Объявляет — const FVector TriNormal = FVector::CrossProduct(FaceDir1, FaceDir2).GetSafeNormal();
53   Вызывает Normal.Add(TriNormal)
54   Вызывает Normal.Add(TriNormal)
55   Вызывает Normal.Add(TriNormal)
```

<a id="sym-810621"></a>

## FDisplayClusterProjectionVIOSOGeometryExportData::GetDataCacheTimeOutInFrames

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOGeometryExportData.cpp, строка 59 · function

```
int32 FDisplayClusterProjectionVIOSOGeometryExportData::GetDataCacheTimeOutInFrames()
```

Возвращает результат FMath::Max с аргументами 0, GDisplayClusterRender_VIOSOPreviewMeshCacheTimeOutInFrames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает FMath::Max(0, GDisplayClusterRender_VIOSOPreviewMeshCacheTimeOutInFrames)
```

<a id="sym-810622"></a>

## FDisplayClusterProjectionVIOSOGeometryExportData::IsDataCacheEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOGeometryExportData.cpp, строка 64 · function

```
bool FDisplayClusterProjectionVIOSOGeometryExportData::IsDataCacheEnabled()
```

Результат определяет оператор != для левого операнда GDisplayClusterRender_VIOSOPreviewMeshCacheEnable и правого операнда 0.

AST · строки 64–67

```
66 Возвращает GDisplayClusterRender_VIOSOPreviewMeshCacheEnable != 0
```

<a id="sym-810623"></a>

## FDisplayClusterWarpBlendVIOSOPreviewMeshCache::GetOrCreateVIOSOPreviewMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOGeometryExportData.cpp, строка 77 · function

```
TSharedPtr<FDisplayClusterProjectionVIOSOGeometryExportData,ESPMode::ThreadSafe> FDisplayClusterWarpBlendVIOSOPreviewMeshCache::GetOrCreateVIOSOPreviewMesh(const TSharedRef<FDisplayClusterProjectionVIOSOLibrary,ESPMode::ThreadSafe> & InVIOSOLibrary,const FViosoPolicyConfiguration & InConfigData)
```

AST · строки 77–103

```
79 Объявляет — static FDisplayClusterWarpBlendVIOSOPreviewMeshCache VIOSOPreviewMeshCacheSingleton;
82 Объявляет — const FString UniqueName = HashString(InConfigData.ToString(true));
84 Объявляет — TSharedPtr<FDisplayClusterProjectionVIOSOGeometryExportData, ESPMode::ThreadSafe> GeometryExportDataRef = VIOSOPreviewMeshCacheSingleton.Find(UniqueName);
85 Если (!GeometryExportDataRef.IsValid())
87   Записывает в GeometryExportDataRef значение MakeShared<FDisplayClusterProjectionVIOSOGeometryExportData, ESPMode::ThreadSafe>(UniqueName)
89   Объявляет — FDisplayClusterProjectionVIOSOWarper VIOSOWarper(InVIOSOLibrary, InConfigData, TEXT(""));
90   Если (VIOSOWarper.ExportGeometry(*GeometryExportDataRef.Get()))
92     Вызывает VIOSOPreviewMeshCacheSingleton.Add(GeometryExportDataRef)
94   Иначе
97     Вызывает GeometryExportDataRef.Reset()
102 Возвращает GeometryExportDataRef
```

<a id="sym-810624"></a>

## FDisplayClusterProjectionVIOSOGeometryExportData::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOGeometryExportData.cpp, строка 107 · function

```
TSharedPtr<FDisplayClusterProjectionVIOSOGeometryExportData,ESPMode::ThreadSafe> FDisplayClusterProjectionVIOSOGeometryExportData::Create(const TSharedRef<FDisplayClusterProjectionVIOSOLibrary,ESPMode::ThreadSafe> & InVIOSOLibrary,const FViosoPolicyConfiguration & InConfigData)
```

AST · строки 107–114

```
109 Ветка препроцессора — #if WITH_VIOSO_LIBRARY
110   Возвращает FDisplayClusterWarpBlendVIOSOPreviewMeshCache::GetOrCreateVIOSOPreviewMesh(InVIOSOLibrary, InConfigData)
111   Ветка препроцессора — #else
112     Возвращает nullptr
```

<a id="sym-810625"></a>

## FDisplayClusterProjectionVIOSOGeometryExportData::FDisplayClusterProjectionVIOSOGeometryExportData

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOGeometryExportData.h, строка 13 · function

```
FDisplayClusterProjectionVIOSOGeometryExportData::FDisplayClusterProjectionVIOSOGeometryExportData(const FString & InUniqueName)
```

AST · строки 13–15

```
14 Инициализирует — : UniqueName(InUniqueName)
15 Пустое тело функции.
```

<a id="sym-810626"></a>

## FDisplayClusterProjectionVIOSOGeometryExportData::GenerateVIOSOGeometryNormals

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOGeometryExportData.h, строка 18 · prototype

```
void FDisplayClusterProjectionVIOSOGeometryExportData::GenerateVIOSOGeometryNormals()
```

[Разбор связанной реализации](symbols-0811.md#sym-810620)

Комментарий исходника

```
Generate normals.
```

<a id="sym-810627"></a>

## FDisplayClusterProjectionVIOSOGeometryExportData::GetDataCacheTimeOutInFrames

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOGeometryExportData.h, строка 23 · prototype

```
int32 FDisplayClusterProjectionVIOSOGeometryExportData::GetDataCacheTimeOutInFrames()
```

[Разбор связанной реализации](symbols-0811.md#sym-810621)

Комментарий исходника

```
Return DataCache timeout in frames.
```

<a id="sym-810628"></a>

## FDisplayClusterProjectionVIOSOGeometryExportData::IsDataCacheEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOGeometryExportData.h, строка 26 · prototype

```
bool FDisplayClusterProjectionVIOSOGeometryExportData::IsDataCacheEnabled()
```

[Разбор связанной реализации](symbols-0811.md#sym-810622)

Комментарий исходника

```
Return true if DataCache is enabled.
```

<a id="sym-810629"></a>

## FDisplayClusterProjectionVIOSOGeometryExportData::GetDataCacheName

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOGeometryExportData.h, строка 29 · function

```
const FString & FDisplayClusterProjectionVIOSOGeometryExportData::GetDataCacheName() const
```

Границы Ctags · строки 29–32

```
31 Возвращает UniqueName
```

<a id="sym-810630"></a>

## FDisplayClusterProjectionVIOSOGeometryExportData::ReleaseDataCacheItem

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOGeometryExportData.h, строка 35 · function

```
void FDisplayClusterProjectionVIOSOGeometryExportData::ReleaseDataCacheItem()
```

AST · строки 35–36

```
36 Пустое тело функции.
```

<a id="sym-810631"></a>

## FDisplayClusterProjectionVIOSOGeometryExportData::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOGeometryExportData.h, строка 39 · prototype

```
TSharedPtr<FDisplayClusterProjectionVIOSOGeometryExportData,ESPMode::ThreadSafe> FDisplayClusterProjectionVIOSOGeometryExportData::Create(const TSharedRef<FDisplayClusterProjectionVIOSOLibrary,ESPMode::ThreadSafe> & InVIOSOLibrary,const FViosoPolicyConfiguration & InConfigData)
```

[Разбор связанной реализации](symbols-0811.md#sym-810624)

<a id="sym-810632"></a>

## FDisplayClusterProjectionVIOSOLibrary::FDisplayClusterProjectionVIOSOLibrary

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.cpp, строка 12 · function

```
FDisplayClusterProjectionVIOSOLibrary::FDisplayClusterProjectionVIOSOLibrary()
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_VIOSO_LIBRARY
```

AST · строки 12–13

```
13 Пустое тело функции.
```

<a id="sym-810633"></a>

## FDisplayClusterProjectionVIOSOLibrary::~FDisplayClusterProjectionVIOSOLibrary

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.cpp, строка 15 · function

```
FDisplayClusterProjectionVIOSOLibrary::~FDisplayClusterProjectionVIOSOLibrary()
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_VIOSO_LIBRARY
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-810634"></a>

## FDisplayClusterProjectionVIOSOLibrary::InitializeDLL

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.cpp, строка 28 · function

```
bool FDisplayClusterProjectionVIOSOLibrary::InitializeDLL()
```

AST · строки 28–49

```
30 Если (VIOSO_DLL_Handler)
32   Вызывает ImportVIOSOFunc(VWB_getVersion)
34   Вызывает ImportVIOSOFunc(VWB_CreateA)
35   Вызывает ImportVIOSOFunc(VWB_Destroy)
36   Вызывает ImportVIOSOFunc(VWB_Init)
37   Вызывает ImportVIOSOFunc(VWB_getViewClip)
38   Вызывает ImportVIOSOFunc(VWB_getPosDirClip)
39   Вызывает ImportVIOSOFunc(VWB_render)
41   Вызывает ImportVIOSOFunc(VWB_getWarpBlendMesh)
42   Вызывает ImportVIOSOFunc(VWB_destroyWarpBlendMesh)
46 Записывает в bInitialized значение true
48 Возвращает true
```

<a id="sym-810635"></a>

## FDisplayClusterProjectionVIOSOLibrary::ReleaseDLL

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.cpp, строка 51 · function

```
void FDisplayClusterProjectionVIOSOLibrary::ReleaseDLL()
```

AST · строки 51–59

```
53 Записывает в bInitialized значение false
55 Если (VIOSO_DLL_Handler)
57   Вызывает FPlatformProcess::FreeDllHandle(VIOSO_DLL_Handler)
```

<a id="sym-810636"></a>

## FDisplayClusterProjectionVIOSOLibrary::FDisplayClusterProjectionVIOSOLibrary

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.cpp, строка 61 · function

```
FDisplayClusterProjectionVIOSOLibrary::FDisplayClusterProjectionVIOSOLibrary()
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_VIOSO_LIBRARY → #else
```

AST · строки 61–91

```
63 Объявляет — const FString DllPath = DisplayClusterHelpers::filesystem::GetFullPathForThirdPartyDLL(DisplayClusterProjectionStrings::ThirdParty::DLL::VIOSO);
64 Объявляет — const FString DllDirectory = FPaths::GetPath(DllPath);
66 Вызывает FPlatformProcess::PushDllDirectory(*DllDirectory)
67 Записывает в VIOSO_DLL_Handler значение FPlatformProcess::GetDllHandle(*DllPath)
68 Вызывает FPlatformProcess::PopDllDirectory(*DllDirectory)
70 Если (VIOSO_DLL_Handler)
72   Если (InitializeDLL())
74     Объявляет — int32 VersionMajor, VersionMinor, VersionMaintenance, VersionBuild;
75     Если (VWB_getVersion && VWB_getVersion(&VersionMajor, &VersionMinor, &VersionMaintenance, &VersionBuild) == VWB_ERROR_NONE)
77       Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Log, "VIOSO API(%d,%d,%d,%d) was initialized from file '%ls'.", VersionMajor, VersionMinor, VersionMaintenance, VersionBuild , *DllPath)
79       Завершает вызов без значения
83   Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "VIOSO API could not be initialized. Maybe wrong DLL-file '%ls'.", *DllPath)
85 Иначе
87   Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "Could not find VIOSO API '%ls' file.", *DllPath)
90 Вызывает ReleaseDLL()
```

<a id="sym-810637"></a>

## FDisplayClusterProjectionVIOSOLibrary::~FDisplayClusterProjectionVIOSOLibrary

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.cpp, строка 93 · function

```
FDisplayClusterProjectionVIOSOLibrary::~FDisplayClusterProjectionVIOSOLibrary()
```

Внешние ветви препроцессора по исходному тексту

```
#if !WITH_VIOSO_LIBRARY → #else
```

AST · строки 93–97

```
95 Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Log, "VIOSO API released.")
96 Вызывает ReleaseDLL()
```

<a id="sym-810638"></a>

## FDisplayClusterProjectionVIOSOLibrary::FDisplayClusterProjectionVIOSOLibrary

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.h, строка 18 · prototype

```
FDisplayClusterProjectionVIOSOLibrary::FDisplayClusterProjectionVIOSOLibrary()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0811.md#sym-810632) · [вариант 2](symbols-0811.md#sym-810636)

<a id="sym-810639"></a>

## FDisplayClusterProjectionVIOSOLibrary::~FDisplayClusterProjectionVIOSOLibrary

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.h, строка 19 · prototype

```
FDisplayClusterProjectionVIOSOLibrary::~FDisplayClusterProjectionVIOSOLibrary()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0811.md#sym-810633) · [вариант 2](symbols-0811.md#sym-810637)

<a id="sym-810640"></a>

## FDisplayClusterProjectionVIOSOLibrary::IsInitialized

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.h, строка 22 · function

```
bool FDisplayClusterProjectionVIOSOLibrary::IsInitialized() const
```

AST · строки 22–25

```
24 Возвращает bInitialized
```

<a id="sym-810641"></a>

## FDisplayClusterProjectionVIOSOLibrary::DeclareVIOSOFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.h, строка 30 · prototype

```
FDisplayClusterProjectionVIOSOLibrary::DeclareVIOSOFunc(VWB_getVersion)
```

[Одноимённые определения макроса](macros.md#macro-489)

<a id="sym-810642"></a>

## FDisplayClusterProjectionVIOSOLibrary::DeclareVIOSOFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.h, строка 32 · prototype

```
FDisplayClusterProjectionVIOSOLibrary::DeclareVIOSOFunc(VWB_CreateA)
```

[Одноимённые определения макроса](macros.md#macro-489)

<a id="sym-810643"></a>

## FDisplayClusterProjectionVIOSOLibrary::DeclareVIOSOFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.h, строка 33 · prototype

```
FDisplayClusterProjectionVIOSOLibrary::DeclareVIOSOFunc(VWB_Destroy)
```

[Одноимённые определения макроса](macros.md#macro-489)

<a id="sym-810644"></a>

## FDisplayClusterProjectionVIOSOLibrary::DeclareVIOSOFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.h, строка 34 · prototype

```
FDisplayClusterProjectionVIOSOLibrary::DeclareVIOSOFunc(VWB_Init)
```

[Одноимённые определения макроса](macros.md#macro-489)

<a id="sym-810645"></a>

## FDisplayClusterProjectionVIOSOLibrary::DeclareVIOSOFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.h, строка 35 · prototype

```
FDisplayClusterProjectionVIOSOLibrary::DeclareVIOSOFunc(VWB_getViewClip)
```

[Одноимённые определения макроса](macros.md#macro-489)

<a id="sym-810646"></a>

## FDisplayClusterProjectionVIOSOLibrary::DeclareVIOSOFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.h, строка 36 · prototype

```
FDisplayClusterProjectionVIOSOLibrary::DeclareVIOSOFunc(VWB_getPosDirClip)
```

[Одноимённые определения макроса](macros.md#macro-489)

<a id="sym-810647"></a>

## FDisplayClusterProjectionVIOSOLibrary::DeclareVIOSOFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.h, строка 37 · prototype

```
FDisplayClusterProjectionVIOSOLibrary::DeclareVIOSOFunc(VWB_render)
```

[Одноимённые определения макроса](macros.md#macro-489)

<a id="sym-810648"></a>

## FDisplayClusterProjectionVIOSOLibrary::DeclareVIOSOFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.h, строка 39 · prototype

```
FDisplayClusterProjectionVIOSOLibrary::DeclareVIOSOFunc(VWB_getWarpBlendMesh)
```

[Одноимённые определения макроса](macros.md#macro-489)

<a id="sym-810649"></a>

## FDisplayClusterProjectionVIOSOLibrary::DeclareVIOSOFunc

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.h, строка 40 · prototype

```
FDisplayClusterProjectionVIOSOLibrary::DeclareVIOSOFunc(VWB_destroyWarpBlendMesh)
```

[Одноимённые определения макроса](macros.md#macro-489)

<a id="sym-810650"></a>

## FDisplayClusterProjectionVIOSOLibrary::InitializeDLL

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.h, строка 47 · prototype

```
bool FDisplayClusterProjectionVIOSOLibrary::InitializeDLL()
```

[Разбор связанной реализации](symbols-0811.md#sym-810634)

Комментарий исходника

```
Imprort all functionf from VIOSO DLL. Return true on success.
```

<a id="sym-810651"></a>

## FDisplayClusterProjectionVIOSOLibrary::ReleaseDLL

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOLibrary.h, строка 48 · prototype

```
void FDisplayClusterProjectionVIOSOLibrary::ReleaseDLL()
```

[Разбор связанной реализации](symbols-0811.md#sym-810635)

<a id="sym-810652"></a>

## FDisplayClusterProjectionVIOSOPolicyFactory::FDisplayClusterProjectionVIOSOPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOPolicyFactory.cpp, строка 19 · function

```
FDisplayClusterProjectionVIOSOPolicyFactory::FDisplayClusterProjectionVIOSOPolicyFactory()
```

AST · строки 19–22

```
21 Записывает в VIOSOLibrary значение MakeShared<FDisplayClusterProjectionVIOSOLibrary, ESPMode::ThreadSafe>()
```

<a id="sym-810653"></a>

## FDisplayClusterProjectionVIOSOPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOPolicyFactory.cpp, строка 24 · function

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterProjectionVIOSOPolicyFactory::Create(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

AST · строки 24–55

```
26 Если (!InConfigurationProjectionPolicy)
28   Если (CanShowMsgOnce(ProjectionPolicyId))
30     Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "VIOSO policy '%ls': null configuration", *ProjectionPolicyId)
32   Возвращает nullptr
35 Если (!VIOSOLibrary.IsValid() || !VIOSOLibrary->IsInitialized())
37   Если (CanShowMsgOnce(TEXT("VIOSOLibrary")))
39     Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "VIOSO API not initialized: cannot instantiate projection policy <%ls> id='%ls'", *InConfigurationProjectionPolicy->Type, *ProjectionPolicyId)
41   Возвращает nullptr
44 Ветка препроцессора — #if PLATFORM_WINDOWS
45   Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Verbose, "Instantiating projection policy <%ls> id='%ls'", *InConfigurationProjectionPolicy->Type, *ProjectionPolicyId)
47   Возвращает MakeShared<FDisplayClusterProjectionVIOSOPolicy, ESPMode::ThreadSafe>(ProjectionPolicyId, InConfigurationProjectionPolicy, VIOSOLibrary.ToSharedRef())
48   Ветка препроцессора — #else
49     Если (CanShowMsgOnce(TEXT("VIOSOWindowsOnly")))
51       Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "VIOSO does not support the current platform: cannot instantiate projection policy <%ls> id='%ls'", *InConfigurationProjectionPolicy->Type, *ProjectionPolicyId)
53     Возвращает nullptr
```

<a id="sym-810654"></a>

## FDisplayClusterProjectionVIOSOPolicyFactory::FDisplayClusterProjectionVIOSOPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOPolicyFactory.h, строка 19 · prototype

```
FDisplayClusterProjectionVIOSOPolicyFactory::FDisplayClusterProjectionVIOSOPolicyFactory()
```

[Разбор связанной реализации](symbols-0811.md#sym-810652)

<a id="sym-810655"></a>

## FDisplayClusterProjectionVIOSOPolicyFactory::~FDisplayClusterProjectionVIOSOPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOPolicyFactory.h, строка 20 · prototype

```
FDisplayClusterProjectionVIOSOPolicyFactory::~FDisplayClusterProjectionVIOSOPolicyFactory()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-810656"></a>

## FDisplayClusterProjectionVIOSOPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/DisplayClusterProjectionVIOSOPolicyFactory.h, строка 24 · prototype

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> FDisplayClusterProjectionVIOSOPolicyFactory::Create(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810653)

Комментарий исходника

```
~ Begin IDisplayClusterProjectionPolicyFactory
```

<a id="sym-810657"></a>

## FViosoPolicyConfiguration::ToString

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/ViosoPolicyConfiguration.cpp, строка 16 · function

```
FString FViosoPolicyConfiguration::ToString(const bool bOnlyGeometryParameters) const
```

AST · строки 16–61

```
18 Если (bOnlyGeometryParameters)
20   Если (!INIFile.IsEmpty())
23     Возвращает FString::Printf(TEXT("%s='%s', %s='%s'"), DisplayClusterProjectionStrings::cfg::VIOSO::INIFile, *INIFile, DisplayClusterProjectionStrings::cfg::VIOSO::ChannelName, *ChannelName )
28   Иначе
31     Возвращает FString::Printf(TEXT("%s='%s', %s=%d,  %s='%f'"), DisplayClusterProjectionStrings::cfg::VIOSO::File, *CalibrationFile, DisplayClusterProjectionStrings::cfg::VIOSO::CalibIndex, CalibrationIndex, DisplayClusterProjectionStrings::cfg::VIOSO::UnitsInMeter, UnitsInMeter )
38 Иначе
40   Если (!INIFile.IsEmpty())
43     Возвращает FString::Printf(TEXT("%s='%s',  %s='%s', %s='%s'"), DisplayClusterProjectionStrings::cfg::VIOSO::Origin, *OriginCompId, DisplayClusterProjectionStrings::cfg::VIOSO::INIFile, *INIFile, DisplayClusterProjectionStrings::cfg::VIOSO::ChannelName, *ChannelName )
49   Иначе
52     Возвращает FString::Printf(TEXT("%s='%s',  %s='%s', %s=%d,  %s='%f', %s=%f"), DisplayClusterProjectionStrings::cfg::VIOSO::Origin, *OriginCompId, DisplayClusterProjectionStrings::cfg::VIOSO::File, *CalibrationFile, DisplayClusterProjectionStrings::cfg::VIOSO::CalibIndex, CalibrationIndex, DisplayClusterProjectionStrings::cfg::VIOSO::UnitsInMeter, UnitsInMeter, DisplayClusterProjectionStrings::cfg::VIOSO::Gamma, Gamma )
```

<a id="sym-810658"></a>

## FViosoPolicyConfiguration::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/ViosoPolicyConfiguration.cpp, строка 63 · function

```
bool FViosoPolicyConfiguration::Initialize(const TMap<FString,FString> & InParameters,IDisplayClusterViewport * InViewport)
```

AST · строки 63–216

```
65 Вызывает check(InViewport)
67 Объявляет — const FString InViewportId = InViewport->GetId();
69 Если (DisplayClusterHelpers::map::template ExtractValueFromString(InParameters, DisplayClusterProjectionStrings::cfg::VIOSO::Origin, OriginCompId))
71   Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Verbose, "Viewport <%ls>: Projection parameter '%ls' - '%ls'", *InViewportId, DisplayClusterProjectionStrings::cfg::VIOSO::Origin, *OriginCompId)
73 Иначе
75   Если (!FDisplayClusterProjectionPolicyBase::IsEditorOperationMode(InViewport))
77     Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "Viewport <%ls>: Projection parameter '%ls' not found", *InViewportId, DisplayClusterProjectionStrings::cfg::VIOSO::Origin)
80   Возвращает false
83 Если (DisplayClusterHelpers::map::template ExtractValueFromString(InParameters, DisplayClusterProjectionStrings::cfg::VIOSO::EnablePreview, bIsPreviewMeshEnabled))
85   Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Verbose, "Viewport <%ls>: Projection parameter '%ls' - '%ls'", *InViewportId, DisplayClusterProjectionStrings::cfg::VIOSO::EnablePreview, *DisplayClusterHelpers::str::BoolToStr(bIsPreviewMeshEnabled))
88 Объявляет — FString CfgINIFile;
89 Если (DisplayClusterHelpers::map::template ExtractValueFromString(InParameters, DisplayClusterProjectionStrings::cfg::VIOSO::INIFile, CfgINIFile) && !CfgINIFile.IsEmpty())
91   Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Verbose, "Viewport <%ls>: Projection parameter '%ls' - '%ls'", *InViewportId, DisplayClusterProjectionStrings::cfg::VIOSO::INIFile, *CfgINIFile)
94   Записывает в INIFile значение DisplayClusterHelpers::filesystem::GetFullPathForConfigResource(CfgINIFile)
96   Если (INIFile.IsEmpty())
98     Если (!FDisplayClusterProjectionPolicyBase::IsEditorOperationMode(InViewport))
100       Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "Vioso INI file empty string")
103     Возвращает false
107   Если (!FPaths::FileExists(INIFile))
109     Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "Vioso INI file '%ls' not found", *INIFile)
110     Возвращает false
113   Если (DisplayClusterHelpers::map::template ExtractValueFromString(InParameters, DisplayClusterProjectionStrings::cfg::VIOSO::ChannelName, ChannelName))
115     Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Verbose, "Viewport <%ls>: Projection parameter '%ls' - '%ls'", *InViewportId, DisplayClusterProjectionStrings::cfg::VIOSO::ChannelName, *ChannelName)
117   Иначе
119     Если (!FDisplayClusterProjectionPolicyBase::IsEditorOperationMode(InViewport))
121       Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "Viewport <%ls>: Projection parameter '%ls' not found", *InViewportId, DisplayClusterProjectionStrings::cfg::VIOSO::ChannelName)
124     Возвращает false
128   Возвращает true
132 Объявляет — FString CfgCalibrationFile;
133 Если (DisplayClusterHelpers::map::template ExtractValueFromString(InParameters, DisplayClusterProjectionStrings::cfg::VIOSO::File, CfgCalibrationFile) && !CfgCalibrationFile.IsEmpty())
135   Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Verbose, "Viewport <%ls>: Projection parameter '%ls' - '%ls'", *InViewportId, DisplayClusterProjectionStrings::cfg::VIOSO::File, *CfgCalibrationFile)
138   Записывает в CalibrationFile значение DisplayClusterHelpers::filesystem::GetFullPathForConfigResource(CfgCalibrationFile)
140   Если (CalibrationFile.IsEmpty())
142     Если (!FDisplayClusterProjectionPolicyBase::IsEditorOperationMode(InViewport))
144       Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "Calibration file empty string")
147     Возвращает false
151   Если (!FPaths::FileExists(CalibrationFile))
153     Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "Calibration file '%ls' not found", *CalibrationFile)
154     Возвращает false
157   Если (DisplayClusterHelpers::map::template ExtractValueFromString(InParameters, DisplayClusterProjectionStrings::cfg::VIOSO::CalibIndex, CalibrationIndex))
159     Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Verbose, "Viewport <%ls>: Projection parameter '%ls' - '%d'", *InViewportId, DisplayClusterProjectionStrings::cfg::VIOSO::CalibIndex, CalibrationIndex)
161   Иначе
162     Если (CalibrationIndex < 0)
165       Объявляет — int32 AdapterIndex = 0;
166       Если (DisplayClusterHelpers::map::template ExtractValueFromString(InParameters, DisplayClusterProjectionStrings::cfg::VIOSO::CalibAdapter, AdapterIndex))
168         Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Verbose, "Viewport <%ls>: Projection parameter '%ls' - '%d'", *InViewportId, DisplayClusterProjectionStrings::cfg::VIOSO::CalibAdapter, AdapterIndex)
169         Записывает в CalibrationIndex значение -1 * AdapterIndex
171       Иначе
173         Записывает в CalibrationIndex значение 0
174         Если (!FDisplayClusterProjectionPolicyBase::IsEditorOperationMode(InViewport))
176           Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "Viewport <%ls>: Projection parameter '%ls' or '%ls'  not found, Use default value - '%d'", *InViewportId, DisplayClusterProjectionStrings::cfg::VIOSO::CalibIndex, DisplayClusterProjectionStrings::cfg::VIOSO::CalibAdapter, CalibrationIndex)
181   Если (DisplayClusterHelpers::map::template ExtractValueFromString(InParameters, DisplayClusterProjectionStrings::cfg::VIOSO::UnitsInMeter, UnitsInMeter))
183     Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Verbose, "Viewport <%ls>: Projection parameter '%ls' - '%f'", *InViewportId, DisplayClusterProjectionStrings::cfg::VIOSO::UnitsInMeter, UnitsInMeter)
185   Иначе
187     Записывает в UnitsInMeter значение 1000.f
188     Если (!FDisplayClusterProjectionPolicyBase::IsEditorOperationMode(InViewport))
190       Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "Viewport <%ls>: Projection parameter '%ls' not found, Use default value - '%f'", *InViewportId, DisplayClusterProjectionStrings::cfg::VIOSO::UnitsInMeter, UnitsInMeter)
195   Если (DisplayClusterHelpers::map::template ExtractValueFromString(InParameters, DisplayClusterProjectionStrings::cfg::VIOSO::Gamma, Gamma))
197     Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Verbose, "Viewport <%ls>: Projection parameter '%ls' - '%f'", *InViewportId, DisplayClusterProjectionStrings::cfg::VIOSO::Gamma, Gamma)
199   Иначе
201     Если (!FDisplayClusterProjectionPolicyBase::IsEditorOperationMode(InViewport))
203       Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "Viewport <%ls>: Projection parameter '%ls' not found. Assigned default value - '%f'", *InViewportId, DisplayClusterProjectionStrings::cfg::VIOSO::Gamma, Gamma)
207   Возвращает true
210 Если (!FDisplayClusterProjectionPolicyBase::IsEditorOperationMode(InViewport))
212   Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "Viewport <%ls>: Projection parameter '%ls' not found", *InViewportId, DisplayClusterProjectionStrings::cfg::VIOSO::File)
215 Возвращает false
```

<a id="sym-810659"></a>

## FViosoPolicyConfiguration::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/ViosoPolicyConfiguration.h, строка 36 · prototype

```
bool FViosoPolicyConfiguration::Initialize(const TMap<FString,FString> & InParameters,IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810658)

<a id="sym-810660"></a>

## FViosoPolicyConfiguration::ToString

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/ViosoPolicyConfiguration.h, строка 41 · prototype

```
FString FViosoPolicyConfiguration::ToString(const bool bOnlyGeometryParameters=false) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810657)

Комментарий исходника

```
convert all parameters to string
```

<a id="sym-810661"></a>

## FDisplayClusterProjectionVIOSOPolicy::FDisplayClusterProjectionVIOSOPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.cpp, строка 26 · function

```
FDisplayClusterProjectionVIOSOPolicy::FDisplayClusterProjectionVIOSOPolicy(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy,const TSharedRef<FDisplayClusterProjectionVIOSOLibrary,ESPMode::ThreadSafe> & InVIOSOLibrary)
```

AST · строки 26–29

```
27 Инициализирует — : FDisplayClusterProjectionPolicyBase(ProjectionPolicyId, InConfigurationProjectionPolicy) , VIOSOLibrary(InVIOSOLibrary)
29 Пустое тело функции.
```

<a id="sym-810662"></a>

## FDisplayClusterProjectionVIOSOPolicy::~FDisplayClusterProjectionVIOSOPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.cpp, строка 31 · function

```
FDisplayClusterProjectionVIOSOPolicy::~FDisplayClusterProjectionVIOSOPolicy()
```

Передаёт управление ImplRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает ImplRelease()
```

<a id="sym-810663"></a>

## FDisplayClusterProjectionVIOSOPolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.cpp, строка 37 · function

```
const FString & FDisplayClusterProjectionVIOSOPolicy::GetType() const
```

Границы Ctags · строки 37–41

```
39 Объявляет — static const FString Type(DisplayClusterProjectionStrings::projection::VIOSO);
40 Возвращает Type
```

<a id="sym-810664"></a>

## FDisplayClusterProjectionVIOSOPolicy::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.cpp, строка 43 · function

```
bool FDisplayClusterProjectionVIOSOPolicy::HandleStartScene(IDisplayClusterViewport * InViewport)
```

AST · строки 43–77

```
45 Если (!InViewport)
47   Возвращает false
50 Вызывает check(IsInGameThread())
53 Если (!ViosoConfigData.Initialize(GetParameters(), InViewport))
55   Если (!IsEditorOperationMode(InViewport))
57     Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "Couldn't read VIOSO configuration from the config file for viewport -'%ls'", *InViewport->GetId())
60   Возвращает false
64 Вызывает InitializeOriginComponent(InViewport, ViosoConfigData.OriginCompId)
66 Объявляет — const int32 NumViews = InViewport->GetConfiguration().GetViewPerViewportAmount();
68 Вызывает PolicyViewData.Reset()
69 Цикл — for (int32 ViewIndex = 0; ViewIndex < NumViews; ++ViewIndex)
71   Вызывает PolicyViewData.Add(MakeShared<FDisplayClusterProjectionVIOSOPolicyViewData>(VIOSOLibrary, ViosoConfigData, InViewport, ViewIndex))
74 Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Verbose, "VIOSO policy has been initialized: %ls", *ViosoConfigData.ToString())
76 Возвращает true
```

<a id="sym-810665"></a>

## FDisplayClusterProjectionVIOSOPolicy::HandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.cpp, строка 79 · function

```
void FDisplayClusterProjectionVIOSOPolicy::HandleEndScene(IDisplayClusterViewport * InViewport)
```

AST · строки 79–84

```
81 Вызывает check(IsInGameThread())
83 Вызывает ImplRelease()
```

<a id="sym-810666"></a>

## FDisplayClusterProjectionVIOSOPolicy::UpdateProxyData

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.cpp, строка 86 · function

```
void FDisplayClusterProjectionVIOSOPolicy::UpdateProxyData(IDisplayClusterViewport * InViewport)
```

AST · строки 86–101

```
89 Объявляет — TArray<TSharedRef<FDisplayClusterProjectionVIOSOPolicyViewData, ESPMode::ThreadSafe>> ViewDataSnapshot;
90 Перебор — for (const TSharedRef<FDisplayClusterProjectionVIOSOPolicyViewData, ESPMode::ThreadSafe>& ViewDataIt : PolicyViewData)
92   Вызывает ViewDataSnapshot.Add(MakeShared<FDisplayClusterProjectionVIOSOPolicyViewData, ESPMode::ThreadSafe>(ViewDataIt.Get()))
96 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterProjectionVIOSO_UpdateProxyData)( [InProjectionPolicy = SharedThis(this), ViewDataSnapshot](FRHICommandListImmediate& RHICmdList) { InProjectionPolicy->PolicyViewDataProxy = ViewDataSnapshot; })
```

<a id="sym-810667"></a>

## FDisplayClusterProjectionVIOSOPolicy::UpdateProxyData::__anon78a5ce880102

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.cpp, строка 98 · function

```
FDisplayClusterProjectionVIOSOPolicy::UpdateProxyData::__anon78a5ce880102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [InProjectionPolicy = SharedThis(this), ViewDataSnapshot]
99 Записывает в InProjectionPolicy->PolicyViewDataProxy значение ViewDataSnapshot
```

<a id="sym-810668"></a>

## FDisplayClusterProjectionVIOSOPolicy::ImplRelease

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.cpp, строка 103 · function

```
void FDisplayClusterProjectionVIOSOPolicy::ImplRelease()
```

AST · строки 103–109

```
105 Вызывает ReleaseOriginComponent()
107 Вызывает PreviewMeshComponentRef.ResetSceneComponent()
108 Вызывает PolicyViewData.Reset()
```

<a id="sym-810669"></a>

## FDisplayClusterProjectionVIOSOPolicy::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.cpp, строка 111 · function

```
bool FDisplayClusterProjectionVIOSOPolicy::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float InNCP,const float InFCP)
```

AST · строки 111–136

```
113 Если (!PolicyViewData.IsValidIndex(InContextNum) || !InViewport)
115   Возвращает false
117 Объявляет — TSharedRef<FDisplayClusterProjectionVIOSOPolicyViewData, ESPMode::ThreadSafe>& CurrentView = PolicyViewData[InContextNum];
120 Если (!CurrentView->UpdateVIOSO(InViewport, InContextNum, InOutViewLocation, InOutViewRotation, WorldToMeters, InNCP, InFCP))
122   Если (!FDisplayClusterProjectionPolicyBase::IsEditorOperationMode(InViewport))
125     Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "Couldn't Calculate View for VIOSO viewport '%ls'", *InViewport->GetId())
128   Возвращает false
132 Записывает в InOutViewRotation значение CurrentView->ViewRotation
133 Записывает в InOutViewLocation значение CurrentView->ViewLocation
135 Возвращает true
```

<a id="sym-810670"></a>

## FDisplayClusterProjectionVIOSOPolicy::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.cpp, строка 138 · function

```
bool FDisplayClusterProjectionVIOSOPolicy::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

AST · строки 138–151

```
140 Вызывает check(IsInGameThread())
142 Если (!PolicyViewData.IsValidIndex(InContextNum))
144   Возвращает false
146 Объявляет — TSharedRef<FDisplayClusterProjectionVIOSOPolicyViewData, ESPMode::ThreadSafe>& CurrentView = PolicyViewData[InContextNum];
148 Записывает в OutPrjMatrix значение CurrentView->ProjectionMatrix
150 Возвращает true
```

<a id="sym-810671"></a>

## FDisplayClusterProjectionVIOSOPolicy::IsWarpBlendSupported

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.cpp, строка 153 · function

```
bool FDisplayClusterProjectionVIOSOPolicy::IsWarpBlendSupported(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 153–156

```
155 Возвращает true
```

<a id="sym-810672"></a>

## FDisplayClusterProjectionVIOSOPolicy::IsWarpBlendSupported_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.cpp, строка 158 · function

```
bool FDisplayClusterProjectionVIOSOPolicy::IsWarpBlendSupported_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 158–161

```
160 Возвращает true
```

<a id="sym-810673"></a>

## FDisplayClusterProjectionVIOSOPolicy::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.cpp, строка 163 · function

```
void FDisplayClusterProjectionVIOSOPolicy::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy)
```

AST · строки 163–172

```
165 Вызывает check(IsInRenderingThread())
167 Если (!ImplApplyWarpBlend_RenderThread(RHICmdList, InViewportProxy))
170   Вызывает InViewportProxy->ResolveResources_RenderThread(RHICmdList, EDisplayClusterViewportResourceType::InputShaderResource, EDisplayClusterViewportResourceType::OutputTargetableResource)
```

<a id="sym-810674"></a>

## FDisplayClusterProjectionVIOSOPolicy::ImplApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.cpp, строка 174 · function

```
bool FDisplayClusterProjectionVIOSOPolicy::ImplApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy)
```

AST с фрагментами · строки 174–225

```
176 Вызывает check(IsInRenderingThread())
179 Объявляет — TArray<FRHITexture*> InputTextures, OutputTextures;
186 Если (!InViewportProxy->GetResources_RenderThread(EDisplayClusterViewportResourceType::InputShaderResource, InputTextures))
189   Возвращает false
195 Если (!InViewportProxy->GetResources_RenderThread(EDisplayClusterViewportResourceType::AfterWarpBlendTargetableResource, OutputTextures))
197   Возвращает false
201 Объявляет — const int32 ContextAmmount = InputTextures.Num();
202 Если (!OutputTextures.IsValidIndex(ContextAmmount-1) || !InViewportProxy->GetContexts_RenderThread().IsValidIndex(ContextAmmount-1) || !PolicyViewDataProxy.IsValidIndex(ContextAmmount-1))
206   Возвращает false
210 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
212 Вложенное определение — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay VIOSO::Render);
224 Возвращает true
```

<a id="sym-810675"></a>

## FDisplayClusterProjectionVIOSOPolicy::HasPreviewMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.cpp, строка 227 · function

```
bool FDisplayClusterProjectionVIOSOPolicy::HasPreviewMesh(IDisplayClusterViewport * InViewport)
```

AST · строки 227–237

```
229 Если (!ViosoConfigData.bIsPreviewMeshEnabled || PolicyViewData.IsEmpty() || !PolicyViewData[0]->IsWarperInterfaceValid())
231   Вызывает PreviewMeshComponentRef.ResetSceneActor()
233   Возвращает false
236 Возвращает true
```

<a id="sym-810676"></a>

## FDisplayClusterProjectionVIOSOPolicy::GetOrCreatePreviewMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.cpp, строка 239 · function

```
UMeshComponent * FDisplayClusterProjectionVIOSOPolicy::GetOrCreatePreviewMeshComponent(IDisplayClusterViewport * InViewport,bool & bOutIsRootActorComponent)
```

AST · строки 239–285

```
241 Если (!HasPreviewMesh(InViewport))
243   Возвращает nullptr
247 Записывает в bOutIsRootActorComponent значение false
250 Если (UMeshComponent* ExistsPreviewMeshComp = Cast<UMeshComponent>(PreviewMeshComponentRef.GetOrFindSceneComponent()))
252   Возвращает ExistsPreviewMeshComp
255 Объявляет — USceneComponent* OriginComp = GetPreviewMeshOriginComponent(InViewport);
256 Объявляет — TSharedPtr<FDisplayClusterProjectionVIOSOGeometryExportData, ESPMode::ThreadSafe> GeometryExportData = FDisplayClusterProjectionVIOSOGeometryExportData::Create(VIOSOLibrary, ViosoConfigData);
257 Если (OriginComp && GeometryExportData.IsValid())
260   Объявляет — const FString CompName = FString::Printf(TEXT("VIOSO_%s_impl"), *GetId());
263   Объявляет — UProceduralMeshComponent* MeshComp = NewObject<UProceduralMeshComponent>(OriginComp, FName(*CompName), EObjectFlags::RF_DuplicateTransient | RF_Transient | RF_TextExportTransient);
264   Если (MeshComp)
266     Вызывает MeshComp->RegisterComponent()
267     Вызывает MeshComp->AttachToComponent(OriginComp, FAttachmentTransformRules(EAttachmentRule::KeepRelative, false))
268     Вызывает MeshComp->CreateMeshSection(0, GeometryExportData->Vertices, GeometryExportData->Triangles, GeometryExportData->Normal, GeometryExportData->UV, TArray<FColor>(), TArray<FProcMeshTangent>(), false)
270     Ветка препроцессора — #if WITH_EDITOR
271       Вызывает MeshComp->SetIsVisualizationComponent(true)
275     Вызывает MeshComp->SetHiddenInGame(true)
278     Вызывает PreviewMeshComponentRef.SetSceneComponent(MeshComp)
280     Возвращает MeshComp
284 Возвращает nullptr
```

<a id="sym-810677"></a>

## FDisplayClusterProjectionVIOSOPolicy::FDisplayClusterProjectionVIOSOPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 17 · prototype

```
FDisplayClusterProjectionVIOSOPolicy::FDisplayClusterProjectionVIOSOPolicy(const FString & ProjectionPolicyId,const FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy,const TSharedRef<FDisplayClusterProjectionVIOSOLibrary,ESPMode::ThreadSafe> & InVIOSOLibrary)
```

[Разбор связанной реализации](symbols-0811.md#sym-810661)

<a id="sym-810678"></a>

## FDisplayClusterProjectionVIOSOPolicy::~FDisplayClusterProjectionVIOSOPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 18 · prototype

```
FDisplayClusterProjectionVIOSOPolicy::~FDisplayClusterProjectionVIOSOPolicy()
```

[Разбор связанной реализации](symbols-0811.md#sym-810662)

<a id="sym-810679"></a>

## FDisplayClusterProjectionVIOSOPolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 22 · prototype

```
const FString & FDisplayClusterProjectionVIOSOPolicy::GetType() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810663)

Комментарий исходника

```
~~BEGIN IDisplayClusterProjectionPolicy
```

<a id="sym-810680"></a>

## FDisplayClusterProjectionVIOSOPolicy::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 24 · prototype

```
bool FDisplayClusterProjectionVIOSOPolicy::HandleStartScene(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810664)

<a id="sym-810681"></a>

## FDisplayClusterProjectionVIOSOPolicy::HandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 25 · prototype

```
void FDisplayClusterProjectionVIOSOPolicy::HandleEndScene(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810665)

<a id="sym-810682"></a>

## FDisplayClusterProjectionVIOSOPolicy::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 27 · prototype

```
bool FDisplayClusterProjectionVIOSOPolicy::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float NCP,const float FCP)
```

[Разбор связанной реализации](symbols-0811.md#sym-810669)

<a id="sym-810683"></a>

## FDisplayClusterProjectionVIOSOPolicy::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 28 · prototype

```
bool FDisplayClusterProjectionVIOSOPolicy::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

[Разбор связанной реализации](symbols-0811.md#sym-810670)

<a id="sym-810684"></a>

## FDisplayClusterProjectionVIOSOPolicy::IsWarpBlendSupported

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 30 · prototype

```
bool FDisplayClusterProjectionVIOSOPolicy::IsWarpBlendSupported(const IDisplayClusterViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810671)

<a id="sym-810685"></a>

## FDisplayClusterProjectionVIOSOPolicy::IsWarpBlendSupported_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 31 · prototype

```
bool FDisplayClusterProjectionVIOSOPolicy::IsWarpBlendSupported_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810672)

<a id="sym-810686"></a>

## FDisplayClusterProjectionVIOSOPolicy::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 33 · prototype

```
void FDisplayClusterProjectionVIOSOPolicy::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810673)

<a id="sym-810687"></a>

## FDisplayClusterProjectionVIOSOPolicy::ShouldUseAdditionalTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 36 · function

```
bool FDisplayClusterProjectionVIOSOPolicy::ShouldUseAdditionalTargetableResource(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–39

```
38 Возвращает true
```

<a id="sym-810688"></a>

## FDisplayClusterProjectionVIOSOPolicy::ShouldUseSourceTextureWithMips

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 41 · function

```
bool FDisplayClusterProjectionVIOSOPolicy::ShouldUseSourceTextureWithMips(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–44

```
43 Возвращает true
```

<a id="sym-810689"></a>

## FDisplayClusterProjectionVIOSOPolicy::HasPreviewMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 46 · prototype

```
bool FDisplayClusterProjectionVIOSOPolicy::HasPreviewMesh(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810675)

<a id="sym-810690"></a>

## FDisplayClusterProjectionVIOSOPolicy::GetOrCreatePreviewMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 47 · prototype

```
class:UMeshComponent * FDisplayClusterProjectionVIOSOPolicy::GetOrCreatePreviewMeshComponent(IDisplayClusterViewport * InViewport,bool & bOutIsRootActorComponent)
```

[Разбор связанной реализации](symbols-0811.md#sym-810676)

<a id="sym-810691"></a>

## FDisplayClusterProjectionVIOSOPolicy::GetGeometryToMeters

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 49 · function

```
float FDisplayClusterProjectionVIOSOPolicy::GetGeometryToMeters(const IDisplayClusterViewport * InViewport,const float InWorldToMeters) const
```

AST · строки 49–52

```
51 Возвращает ViosoConfigData.UnitsInMeter
```

<a id="sym-810692"></a>

## FDisplayClusterProjectionVIOSOPolicy::GetProjectionPolicyFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 54 · function

```
EDisplayClusterProjectionPolicyFlags FDisplayClusterProjectionVIOSOPolicy::GetProjectionPolicyFlags(const IDisplayClusterViewport * InViewport,const uint32 InContextNum) const
```

AST · строки 54–59

```
56 Возвращает EDisplayClusterProjectionPolicyFlags::EnableFollowCameraFeature | EDisplayClusterProjectionPolicyFlags::UseEyeTracking | EDisplayClusterProjectionPolicyFlags::UseLocalSpace
```

<a id="sym-810693"></a>

## FDisplayClusterProjectionVIOSOPolicy::UpdateProxyData

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 61 · prototype

```
void FDisplayClusterProjectionVIOSOPolicy::UpdateProxyData(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0811.md#sym-810666)

<a id="sym-810694"></a>

## FDisplayClusterProjectionVIOSOPolicy::ImplApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 66 · prototype

```
bool FDisplayClusterProjectionVIOSOPolicy::ImplApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy)
```

[Разбор связанной реализации](symbols-0811.md#sym-810674)

<a id="sym-810695"></a>

## FDisplayClusterProjectionVIOSOPolicy::ImplRelease

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicy.h, строка 67 · prototype

```
void FDisplayClusterProjectionVIOSOPolicy::ImplRelease()
```

[Разбор связанной реализации](symbols-0811.md#sym-810668)

<a id="sym-810696"></a>

## FD3D11ContextHelper::FD3D11ContextHelper

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicyViewData.cpp, строка 47 · function

```
FD3D11ContextHelper::FD3D11ContextHelper()
```

AST · строки 47–63

```
49 Вызывает FMemory::Memzero(RenderTargetViews, sizeof(RenderTargetViews))
50 Вызывает FMemory::Memzero(Viewports, sizeof(Viewports))
51 Записывает в DepthStencilView значение NULL
54 Объявляет — ID3D11DynamicRHI* D3D11RHI = GDynamicRHI ? GetDynamicRHI<ID3D11DynamicRHI>() : nullptr;
55 Записывает в DeviceContext значение D3D11RHI ? D3D11RHI->RHIGetDeviceContext() : nullptr
57 Если (DeviceContext)
59   Записывает в ViewportsNum значение MaxSimultaneousRenderTargets
60   Вызывает DeviceContext->OMGetRenderTargets(MaxSimultaneousRenderTargets, &RenderTargetViews[0], &DepthStencilView)
61   Вызывает DeviceContext->RSGetViewports(&ViewportsNum, &Viewports[0])
```

<a id="sym-810697"></a>

## FD3D11ContextHelper::~FD3D11ContextHelper

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicyViewData.cpp, строка 66 · function

```
FD3D11ContextHelper::~FD3D11ContextHelper()
```

AST · строки 66–92

```
68 Если (DeviceContext)
71   Вызывает DeviceContext->Flush()
74   Вызывает DeviceContext->OMSetRenderTargets(MaxSimultaneousRenderTargets, &RenderTargetViews[0], DepthStencilView)
75   Вызывает DeviceContext->RSSetViewports(ViewportsNum, &Viewports[0])
80 Цикл — for (int32 TargetIndex = 0; TargetIndex < MaxSimultaneousRenderTargets; ++TargetIndex)
82   Если (RenderTargetViews[TargetIndex] != nullptr)
84     Вызывает RenderTargetViews[TargetIndex]->Release()
88 Если (DepthStencilView)
90   Вызывает DepthStencilView->Release()
```

<a id="sym-810698"></a>

## FD3D11ContextHelper::AssignD3D11RenderTarget

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicyViewData.cpp, строка 94 · function

```
bool FD3D11ContextHelper::AssignD3D11RenderTarget(FRHITexture * RenderTargetTexture)
```

AST · строки 94–122

```
96 Если (DeviceContext)
99   Объявляет — ID3D11RenderTargetView* DestTextureRTV = GetID3D11DynamicRHI()->RHIGetRenderTargetView(RenderTargetTexture, 0, -1);
100   Вызывает DeviceContext->OMSetRenderTargets(1, &DestTextureRTV, nullptr)
103   Объявляет — D3D11_VIEWPORT RenderViewportData;
104   Записывает в RenderViewportData.MinDepth значение 0.0f
105   Записывает в RenderViewportData.MaxDepth значение 1.0f
106   Записывает в RenderViewportData.TopLeftX значение 0.0f
107   Записывает в RenderViewportData.TopLeftY значение 0.0f
108   Записывает в RenderViewportData.Width значение RenderTargetTexture->GetSizeX()
109   Записывает в RenderViewportData.Height значение RenderTargetTexture->GetSizeY()
110   Вызывает DeviceContext->RSSetViewports(1, &RenderViewportData)
113   Объявляет — static FVector4f ClearColor(0, 0, 0, 1);
114   Вызывает DeviceContext->ClearRenderTargetView(DestTextureRTV, &ClearColor[0])
116   Вызывает DeviceContext->Flush()
118   Возвращает true
121 Возвращает false
```

<a id="sym-810699"></a>

## FDisplayClusterProjectionVIOSOPolicyViewData::FDisplayClusterProjectionVIOSOPolicyViewData

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicyViewData.cpp, строка 136 · function

```
FDisplayClusterProjectionVIOSOPolicyViewData::FDisplayClusterProjectionVIOSOPolicyViewData(const TSharedRef<FDisplayClusterProjectionVIOSOLibrary,ESPMode::ThreadSafe> & InVIOSOLibrary,const FViosoPolicyConfiguration & InConfigData,IDisplayClusterViewport * InViewport,const int32 InContextNum)
```

AST · строки 136–156

```
138 Инициализирует — : WarperInterface(FDisplayClusterProjectionVIOSOWarper::Create(InVIOSOLibrary, InConfigData, FString::Printf(TEXT("%s:%d") , InViewport? *InViewport->GetId() : TEXT("none"), InContextNum)))
141 Объявляет — const ERHIInterfaceType RHIType = RHIGetInterfaceType();
144 Если (RHIType == ERHIInterfaceType::D3D11)
146   Записывает в RenderDevice значение ERenderDevice::D3D11
148 Иначе
148   Если (RHIType == ERHIInterfaceType::D3D12)
150     Записывает в RenderDevice значение ERenderDevice::D3D12
152   Иначе
154     Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "VIOSO warp projection not supported by '%ls' rhi", GDynamicRHI->GetName())
```

<a id="sym-810700"></a>

## FDisplayClusterProjectionVIOSOPolicyViewData::IsWarperInterfaceValid

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicyViewData.cpp, строка 158 · function

```
bool FDisplayClusterProjectionVIOSOPolicyViewData::IsWarperInterfaceValid()
```

AST · строки 158–165

```
160 Ветка препроцессора — #if WITH_VIOSO_LIBRARY
161   Возвращает WarperInterface->IsInitialized()
162   Ветка препроцессора — #else
163     Возвращает false
```

<a id="sym-810701"></a>

## FDisplayClusterProjectionVIOSOPolicyViewData::UpdateVIOSO

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicyViewData.cpp, строка 167 · function

```
bool FDisplayClusterProjectionVIOSOPolicyViewData::UpdateVIOSO(IDisplayClusterViewport * InViewport,const uint32 InContextNum,const FVector & LocalLocation,const FRotator & LocalRotator,const float WorldToMeters,const float NCP,const float FCP)
```

AST · строки 167–187

```
169 Ветка препроцессора — #if WITH_VIOSO_LIBRARY
171   Вызывает ClippingPlanes.Set(NCP, FCP)
174   Если (IsViewDataValid())
176     Записывает в ViewLocation значение LocalLocation
177     Записывает в ViewRotation значение LocalRotator
180     Вызывает WarperInterface->UpdateClippingPlanes(ClippingPlanes)
182     Возвращает WarperInterface->CalculateViewProjection(InViewport, InContextNum, ViewLocation, ViewRotation, ProjectionMatrix, WorldToMeters, NCP, FCP)
186 Возвращает false
```

<a id="sym-810702"></a>

## FDisplayClusterProjectionVIOSOPolicyViewData::RenderVIOSO_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicyViewData.cpp, строка 189 · function

```
bool FDisplayClusterProjectionVIOSOPolicyViewData::RenderVIOSO_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * ShaderResourceTexture,FRHITexture * RenderTargetTexture)
```

AST с фрагментами · строки 189–251

```
191 Вызывает check(IsInRenderingThread())
193 Ветка препроцессора — #if WITH_VIOSO_LIBRARY
196   Вызывает InitializeVIOSO_RenderThread(RHICmdList, RenderTargetTexture)
199   Если (IsViewDataValid())
201     Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay Vioso::Render)
201     Операция — ;
203     Выбор ветви — switch (RenderDevice)
205       Ветка препроцессора — #ifdef VIOSO_USE_GRAPHICS_API_D3D11
206         Ветка ERenderDevice::D3D11
208           Объявляет — FD3D11ContextHelper D3D11ContextHelper;
209           Объявляет — ID3D11Texture2D* SourceTexture = static_cast<ID3D11Texture2D*>(ShaderResourceTexture->GetTexture2D()->GetNativeResource());
210           Если (D3D11ContextHelper.AssignD3D11RenderTarget(RenderTargetTexture) && WarperInterface->Render(SourceTexture, VWB_STATEMASK_ALL))
212             Возвращает true
214           Выходит из ближайшего цикла или switch — break;
218       Ветка препроцессора — #ifdef VIOSO_USE_GRAPHICS_API_D3D12
219         Ветка ERenderDevice::D3D12
223           Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTexture, ERHIAccess::Unknown, ERHIAccess::RTV))
224           Вызывает RHICmdList.EnqueueLambda([ViosoViewData = SharedThis(this), RenderTargetTexture = RenderTargetTexture, ShaderResourceTexture= ShaderResourceTexture](FRHICommandList& ExecutingCmdList) { ID3D12DynamicRHI* D3D12RHI = GetID3D12DynamicRHI(); const D3D12_CPU_DESCRIPTOR_HANDLE RTVHandle = D3D12RHI->RHIGetRenderTargetView(RenderTargetTexture); VWB_D3D12_RENDERINPUT RenderInput = {}; RenderInput.textureResource = D3D12RHI->RHIGetResource(ShaderResourceTexture); RenderInput.renderTarget = D3D12RHI->RHIGetResource(RenderTargetTexture); RenderInput.rtvHandlePtr = RTVHandle.ptr; ViosoViewData->WarperInterface->Render(&RenderInput, VWB_STATEMASK_ALL); })
237           Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTexture, ERHIAccess::RTV, ERHIAccess::Present))
239           Возвращает true
243       Ветка default
244         Выходит из ближайшего цикла или switch — break;
250 Возвращает false
```

<a id="sym-810703"></a>

## FDisplayClusterProjectionVIOSOPolicyViewData::RenderVIOSO_RenderThread::__anon1dafb7fd0102

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicyViewData.cpp, строка 225 · function

```
FDisplayClusterProjectionVIOSOPolicyViewData::RenderVIOSO_RenderThread::__anon1dafb7fd0102(FRHICommandList& ExecutingCmdList)
```

Лямбда AST · строки 225–235

```
224 Захват лямбды — [ViosoViewData = SharedThis(this), RenderTargetTexture = RenderTargetTexture, ShaderResourceTexture= ShaderResourceTexture]
226 Объявляет — ID3D12DynamicRHI* D3D12RHI = GetID3D12DynamicRHI();
227 Объявляет — const D3D12_CPU_DESCRIPTOR_HANDLE RTVHandle = D3D12RHI->RHIGetRenderTargetView(RenderTargetTexture);
229 Объявляет — VWB_D3D12_RENDERINPUT RenderInput = {};
230 Записывает в RenderInput.textureResource значение D3D12RHI->RHIGetResource(ShaderResourceTexture)
231 Записывает в RenderInput.renderTarget значение D3D12RHI->RHIGetResource(RenderTargetTexture)
232 Записывает в RenderInput.rtvHandlePtr значение RTVHandle.ptr
234 Вызывает ViosoViewData->WarperInterface->Render(&RenderInput, VWB_STATEMASK_ALL)
```

<a id="sym-810704"></a>

## FDisplayClusterProjectionVIOSOPolicyViewData::InitializeVIOSO_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicyViewData.cpp, строка 253 · function

```
bool FDisplayClusterProjectionVIOSOPolicyViewData::InitializeVIOSO_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * RenderTargetTexture)
```

AST с фрагментами · строки 253–321

```
255 Ветка препроцессора — #if WITH_VIOSO_LIBRARY
257   Если ((WarperInterface->IsInitialized() && bInitialized) && RenderTargetTexture == UsedRenderTargetTexture)
259     Возвращает true
262   Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay Vioso::Initialize)
262   Операция — ;
265   Записывает в UsedRenderTargetTexture значение RenderTargetTexture
267   Записывает в bInitialized значение false
268   Вызывает WarperInterface->Release()
270   Выбор ветви — switch (RenderDevice)
273     Ветка препроцессора — #ifdef VIOSO_USE_GRAPHICS_API_D3D11
274       Ветка ERenderDevice::D3D11
276         Если (ID3D11DynamicRHI* D3D11DynamicRHI = GetID3D11DynamicRHI())
278           Если (ID3D11Device* D3D11Device = D3D11DynamicRHI->RHIGetDevice())
280             Объявляет — FD3D11ContextHelper D3D11ContextHelper;
281             Если (D3D11ContextHelper.AssignD3D11RenderTarget(RenderTargetTexture) && WarperInterface->Initialize(D3D11Device, ClippingPlanes))
283               Записывает в bInitialized значение true
285               Возвращает true
289         Выходит из ближайшего цикла или switch — break;
293     Ветка препроцессора — #if VIOSO_USE_GRAPHICS_API_D3D12
294       Ветка ERenderDevice::D3D12
296         Если (ID3D12DynamicRHI* D3D12DynamicRHI = GetID3D12DynamicRHI())
298           Если (ID3D12CommandQueue* D3D12CommandQueue = D3D12DynamicRHI->RHIGetCommandQueue())
300             Если (WarperInterface->Initialize(D3D12CommandQueue, ClippingPlanes))
302               Записывает в bInitialized значение true
304               Возвращает true
308         Выходит из ближайшего цикла или switch — break;
312     Ветка default
313       Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "Unsupported render device for VIOSO")
314       Выходит из ближайшего цикла или switch — break;
317   Вызывает UE_LOGF(LogDisplayClusterProjectionVIOSO, Error, "Couldn't initialize VIOSO internals")
320 Возвращает false
```

<a id="sym-810705"></a>

## FDisplayClusterProjectionVIOSOPolicyViewData::FDisplayClusterProjectionVIOSOPolicyViewData

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicyViewData.h, строка 29 · prototype

```
FDisplayClusterProjectionVIOSOPolicyViewData::FDisplayClusterProjectionVIOSOPolicyViewData(const TSharedRef<FDisplayClusterProjectionVIOSOLibrary,ESPMode::ThreadSafe> & InVIOSOLibrary,const FViosoPolicyConfiguration & InConfigData,IDisplayClusterViewport * InViewport,const int32 InContextNum)
```

[Разбор связанной реализации](symbols-0811.md#sym-810699)

<a id="sym-810706"></a>

## FDisplayClusterProjectionVIOSOPolicyViewData::~FDisplayClusterProjectionVIOSOPolicyViewData

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicyViewData.h, строка 30 · prototype

```
FDisplayClusterProjectionVIOSOPolicyViewData::~FDisplayClusterProjectionVIOSOPolicyViewData()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-810707"></a>

## FDisplayClusterProjectionVIOSOPolicyViewData::FDisplayClusterProjectionVIOSOPolicyViewData

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicyViewData.h, строка 32 · function

```
FDisplayClusterProjectionVIOSOPolicyViewData::FDisplayClusterProjectionVIOSOPolicyViewData(const FDisplayClusterProjectionVIOSOPolicyViewData & In)
```

AST · строки 32–43

```
33 Инициализирует — : ViewLocation(In.ViewLocation) , ViewRotation(In.ViewRotation) , ProjectionMatrix(In.ProjectionMatrix) #if WITH_VIOSO_LIBRARY , WarperInterface(In.WarperInterface) #endif , RenderDevice(In.RenderDevice) , bInitialized(In.bInitialized) , UsedRenderTargetTexture(In.UsedRenderTargetTexture) , ClippingPlanes(In.ClippingPlanes)
43 Пустое тело функции.
```

<a id="sym-810708"></a>

## FDisplayClusterProjectionVIOSOPolicyViewData::IsWarperInterfaceValid

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicyViewData.h, строка 46 · prototype

```
bool FDisplayClusterProjectionVIOSOPolicyViewData::IsWarperInterfaceValid()
```

[Разбор связанной реализации](symbols-0811.md#sym-810700)

<a id="sym-810709"></a>

## FDisplayClusterProjectionVIOSOPolicyViewData::IsViewDataValid

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicyViewData.h, строка 48 · function

```
bool FDisplayClusterProjectionVIOSOPolicyViewData::IsViewDataValid()
```

AST · строки 48–51

```
50 Возвращает bInitialized && IsWarperInterfaceValid()
```

<a id="sym-810710"></a>

## FDisplayClusterProjectionVIOSOPolicyViewData::UpdateVIOSO

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicyViewData.h, строка 53 · prototype

```
bool FDisplayClusterProjectionVIOSOPolicyViewData::UpdateVIOSO(IDisplayClusterViewport * InViewport,const uint32 InContextNum,const FVector & LocalLocation,const FRotator & LocalRotator,const float WorldToMeters,const float NCP,const float FCP)
```

[Разбор связанной реализации](symbols-0811.md#sym-810701)

<a id="sym-810711"></a>

## FDisplayClusterProjectionVIOSOPolicyViewData::RenderVIOSO_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicyViewData.h, строка 54 · prototype

```
bool FDisplayClusterProjectionVIOSOPolicyViewData::RenderVIOSO_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * ShaderResourceTexture,FRHITexture * RenderTargetTexture)
```

[Разбор связанной реализации](symbols-0811.md#sym-810702)

<a id="sym-810712"></a>

## FDisplayClusterProjectionVIOSOPolicyViewData::InitializeVIOSO_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOPolicyViewData.h, строка 57 · prototype

```
bool FDisplayClusterProjectionVIOSOPolicyViewData::InitializeVIOSO_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * RenderTargetTexture)
```

[Разбор связанной реализации](symbols-0811.md#sym-810704)

<a id="sym-810713"></a>

## UE::DisplayClusterProjection::VIOSOWarper::ViosoToUETransform

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.cpp, строка 121 · prototype

```
FTransform UE::DisplayClusterProjection::VIOSOWarper::ViosoToUETransform(FromViosoConventionMatrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-810714"></a>

## UE::DisplayClusterProjection::VIOSOWarper::ToVioso

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.cpp, строка 123 · function

```
FVector3f UE::DisplayClusterProjection::VIOSOWarper::ToVioso(const FVector & InPos,const float WorldToMeters)
```

AST · строки 123–129

```
125 Объявляет — float ScaleIn = (1.f / WorldToMeters);
126 Объявляет — const FVector Pos = ViosoToUETransform.InverseTransformPosition(InPos) * ScaleIn;
128 Возвращает FVector3f(Pos.X, Pos.Y, Pos.Z)
```

<a id="sym-810715"></a>

## UE::DisplayClusterProjection::VIOSOWarper::FromVioso

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.cpp, строка 131 · function

```
FVector UE::DisplayClusterProjection::VIOSOWarper::FromVioso(const FVector3f & InPos,const float WorldToMeters)
```

AST · строки 131–137

```
133 Объявляет — float ScaleOut = WorldToMeters;
134 Объявляет — FVector UELocation = ViosoToUETransform.TransformPosition(FVector(InPos)) * ScaleOut;
136 Возвращает UELocation
```

<a id="sym-810716"></a>

## UE::DisplayClusterProjection::VIOSOWarper::GetViosoAxis

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.cpp, строка 139 · function

```
EAxis::Type UE::DisplayClusterProjection::VIOSOWarper::GetViosoAxis(const int32 InValue)
```

AST · строки 139–153

```
141 Выбор ветви — switch (InValue)
143   Ветка 1
144     Возвращает EAxis::Y
145   Ветка 2
146     Возвращает EAxis::Z
148   Ветка default
149     Выходит из ближайшего цикла или switch — break;
152 Возвращает EAxis::X
```

<a id="sym-810717"></a>

## FDisplayClusterProjectionVIOSOWarper::CalculateViewProjection

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.cpp, строка 160 · function

```
bool FDisplayClusterProjectionVIOSOWarper::CalculateViewProjection(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,FMatrix & OutProjMatrix,const float WorldToMeters,const float NCP,const float FCP)
```

AST · строки 160–190

```
163 Объявляет — FVector3f InOutEye = VIOSOWarper::ToVioso(InOutViewLocation, WorldToMeters);
164 Объявляет — FVector3f InOutRot = FVector3f::ZeroVector;
166 Объявляет — FVector3f OutPos = FVector3f::ZeroVector;
167 Объявляет — FVector3f OutDir = FVector3f::ZeroVector;
168 Объявляет — FRotator CamDir = FRotator::ZeroRotator;
170 Объявляет — const bool bSymmetric = GDisplayClusterProjectionVIOSOPolicySymmetricFrustum != 0;
171 Объявляет — const FIntPoint ViewportSize = InViewport->GetContexts()[InContextNum].ContextSize;
172 Объявляет — const float ViewportAspectRatio = GDisplayClusterProjectionVIOSOPolicyFrustumFitToViewport ? float(ViewportSize.X) / float(ViewportSize.Y) : 0;
175 Объявляет — FScopeLock lock(&VIOSOLibrary->DllAccessCS);
177 Если (VWB_ERROR_NONE == VIOSOLibrary->VWB_getPosDirClip(pWarper, &InOutEye.X, &InOutRot.X, &OutPos.X, &OutDir.X, &VWB_ViewClip[0], bSymmetric, ViewportAspectRatio))
180   Записывает в CamDir.Pitch значение pWarper->dir[0]
181   Записывает в CamDir.Yaw значение pWarper->dir[1]
182   Записывает в CamDir.Roll значение - pWarper->dir[2]
184   Записывает в InOutViewRotation значение CamDir
185   Записывает в OutProjMatrix значение GetProjMatrix(InViewport, InContextNum)
187   Возвращает true
189 Возвращает false
```

<a id="sym-810718"></a>

## FDisplayClusterProjectionVIOSOWarper::GetProjMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.cpp, строка 192 · function

```
FMatrix FDisplayClusterProjectionVIOSOWarper::GetProjMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum) const
```

AST · строки 192–205

```
194 Объявляет — FViewClip PrjClip = ViewClip;
196 Записывает в PrjClip.Left значение -ViewClip.Left
197 Записывает в PrjClip.Right значение PrjClip.Left + (ViewClip.Left + ViewClip.Right)
198 Записывает в PrjClip.Bottom значение -ViewClip.Bottom
199 Записывает в PrjClip.Top значение PrjClip.Bottom + (ViewClip.Top + ViewClip.Bottom)
202 Вызывает InViewport->CalculateProjectionMatrix(InContextNum, PrjClip.Left, PrjClip.Right, PrjClip.Top, PrjClip.Bottom, PrjClip.NCP, PrjClip.NCP, false)
204 Возвращает InViewport->GetContexts()[InContextNum].ProjectionMatrix
```

<a id="sym-810719"></a>

## FDisplayClusterProjectionVIOSOWarper::ExportGeometry

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.cpp, строка 207 · function

```
bool FDisplayClusterProjectionVIOSOWarper::ExportGeometry(FDisplayClusterProjectionVIOSOGeometryExportData & OutMeshData)
```

AST · строки 207–251

```
209 Объявляет — bool bResult = false;
211 Если (Initialize(VWB_DUMMYDEVICE, FVector2D(GNearClippingPlane, GNearClippingPlane)))
214   Объявляет — FScopeLock lock(&VIOSOLibrary->DllAccessCS);
216   Объявляет — VWB_WarpBlendMesh PreviewMesh;
217   Если (VWB_ERROR_NONE == VIOSOLibrary->VWB_getWarpBlendMesh(pWarper, VIOSOConfigData.PreviewMeshWidth, VIOSOConfigData.PreviewMeshHeight, PreviewMesh))
219     Объявляет — const float WorldToMeters = 100.0f;
221     Вызывает OutMeshData.Vertices.AddZeroed(PreviewMesh.nVtx)
222     Вызывает OutMeshData.UV.AddZeroed(PreviewMesh.nVtx)
223     Цикл — for (int32 VertexIndex = 0; VertexIndex < (int32)PreviewMesh.nVtx; VertexIndex++)
225       Объявляет — VWB_WarpBlendVertex& SrcVertex = PreviewMesh.vtx[VertexIndex];
227       Объявляет — const FVector Pts = VIOSOWarper::FromVioso(FVector3f(SrcVertex.pos[0], SrcVertex.pos[1], SrcVertex.pos[2]), WorldToMeters);
229       Записывает в OutMeshData.Vertices[VertexIndex] значение Pts
230       Записывает в OutMeshData.UV[VertexIndex] значение FVector2D(SrcVertex.uv[0], SrcVertex.uv[1])
233     Вызывает OutMeshData.Triangles.AddZeroed(PreviewMesh.nIdx)
234     Цикл — for (int32 TriangleIndex = 0; TriangleIndex < (int32)PreviewMesh.nIdx; TriangleIndex++)
236       Записывает в OutMeshData.Triangles[TriangleIndex] значение PreviewMesh.idx[TriangleIndex]
240     Вызывает OutMeshData.GenerateVIOSOGeometryNormals()
242     Вызывает VIOSOLibrary->VWB_destroyWarpBlendMesh(pWarper, PreviewMesh)
244     Записывает в bResult значение true
247   Вызывает Release()
250 Возвращает bResult
```

<a id="sym-810720"></a>

## FDisplayClusterProjectionVIOSOWarper::Render

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.cpp, строка 253 · function

```
bool FDisplayClusterProjectionVIOSOWarper::Render(VWB_param RenderParam,VWB_uint StateMask)
```

AST · строки 253–267

```
255 Если (IsInitialized())
258   Объявляет — FScopeLock lock(&VIOSOLibrary->DllAccessCS);
260   Если (VWB_ERROR_NONE == VIOSOLibrary->VWB_render(pWarper, RenderParam, StateMask))
262     Возвращает true
266 Возвращает false
```

<a id="sym-810721"></a>

## FDisplayClusterProjectionVIOSOWarper::UpdateClippingPlanes

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.cpp, строка 269 · function

```
void FDisplayClusterProjectionVIOSOWarper::UpdateClippingPlanes(const FVector2D & InClippingPlanes)
```

AST · строки 269–281

```
271 Если (pWarper)
274   Объявляет — const FVector2D& NewClippingPlanes = GDisplayClusterProjectionVIOSOPolicyEnableCustomClippingPlane ? DefaultClippingPlanes : InClippingPlanes;
278   Записывает в pWarper->nearDist значение NewClippingPlanes.X
279   Записывает в pWarper->farDist значение NewClippingPlanes.Y
```

<a id="sym-810722"></a>

## FDisplayClusterProjectionVIOSOWarper::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.cpp, строка 283 · function

```
bool FDisplayClusterProjectionVIOSOWarper::Initialize(void * pDxDevice,const FVector2D & InClippingPlanes)
```

AST с фрагментами · строки 283–392

```
285 Если (bInitialized)
288   Возвращает true
291 Если (pDxDevice)
293   Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(nDisplay FDisplayClusterProjectionVIOSOWarper::Initialize)
293   Операция — ;
295   Если (VIOSOConfigData.INIFile.IsEmpty())
298     Объявляет — FScopeLock lock(&VIOSOLibrary->DllAccessCS);
301     Если (VWB_ERROR_NONE != VIOSOLibrary->VWB_CreateA(pDxDevice, nullptr, nullptr, &pWarper, 0, nullptr))
304       Возвращает false
308     Вызывает FPlatformString::Strncpy(pWarper->calibFile, TCHAR_TO_ANSI(*VIOSOConfigData.CalibrationFile), UE_ARRAY_COUNT(VWB_Warper::calibFile))
312     Записывает в pWarper->bTurnWithView значение 0
318     Записывает в pWarper->autoViewC значение 1
323     Записывает в pWarper->bAutoView значение 1
330     Записывает в pWarper->bBicubic значение true
334     Записывает в pWarper->calibIndex значение VIOSOConfigData.CalibrationIndex
336     Вызывает DefaultClippingPlanes.Set(1, 20000)
340     Записывает в pWarper->gamma значение VIOSOConfigData.Gamma
345     Объявляет — const float Scale = VIOSOConfigData.UnitsInMeter;
346     Объявляет — const FMatrix BaseMatrix( FPlane(Scale, 0.f, 0.f, 0.f), FPlane(0.f, Scale, 0.f, 0.f), FPlane(0.f, 0.f, -Scale, 0.f), FPlane(0.f, 0.f, 0.f, 1.f));
352     Объявляет — const FMatrix TransMatrix = BaseMatrix.GetTransposed();
354     Цикл — for (uint32 MatrixElementIndex = 0; MatrixElementIndex < 16; MatrixElementIndex++)
356       Записывает в pWarper->trans[MatrixElementIndex] значение (&TransMatrix.M[0][0])[MatrixElementIndex]
359   Иначе
362     Объявляет — FScopeLock lock(&VIOSOLibrary->DllAccessCS);
365     Если (VWB_ERROR_NONE != VIOSOLibrary->VWB_CreateA(pDxDevice, TCHAR_TO_ANSI(*VIOSOConfigData.INIFile), TCHAR_TO_ANSI(*VIOSOConfigData.ChannelName), &pWarper, 0, nullptr))
368       Возвращает false
372     Вызывает DefaultClippingPlanes.Set(pWarper->nearDist, pWarper->farDist)
376   Вызывает UpdateClippingPlanes(InClippingPlanes)
379   Объявляет — FScopeLock lock(&VIOSOLibrary->DllAccessCS);
382   Если (VWB_ERROR_NONE == VIOSOLibrary->VWB_Init(pWarper))
384     Записывает в bInitialized значение true
386     Возвращает true
391 Возвращает false
```

<a id="sym-810723"></a>

## FDisplayClusterProjectionVIOSOWarper::Release

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.cpp, строка 394 · function

```
void FDisplayClusterProjectionVIOSOWarper::Release()
```

AST · строки 394–407

```
396 Записывает в bInitialized значение false
398 Если (pWarper)
401   Объявляет — FScopeLock lock(&VIOSOLibrary->DllAccessCS);
403   Вызывает VIOSOLibrary->VWB_Destroy(pWarper)
406 Записывает в pWarper значение nullptr
```

<a id="sym-810724"></a>

## FDisplayClusterProjectionVIOSOWarper::GetDataCacheTimeOutInFrames

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.cpp, строка 409 · function

```
int32 FDisplayClusterProjectionVIOSOWarper::GetDataCacheTimeOutInFrames()
```

Возвращает результат FMath::Max с аргументами 0, GDisplayClusterRender_VIOSOWarperCacheTimeOutInFrames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает FMath::Max(0, GDisplayClusterRender_VIOSOWarperCacheTimeOutInFrames)
```

<a id="sym-810725"></a>

## FDisplayClusterProjectionVIOSOWarper::IsDataCacheEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.cpp, строка 414 · function

```
bool FDisplayClusterProjectionVIOSOWarper::IsDataCacheEnabled()
```

Результат определяет оператор != для левого операнда GDisplayClusterRender_VIOSOWarperCacheEnable и правого операнда 0.

AST · строки 414–417

```
416 Возвращает GDisplayClusterRender_VIOSOWarperCacheEnable != 0
```

<a id="sym-810726"></a>

## FDisplayClusterWarpBlendVIOSOWarperCache::GetOrCreateVIOSOWarper

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.cpp, строка 426 · function

```
TSharedRef<FDisplayClusterProjectionVIOSOWarper,ESPMode::ThreadSafe> FDisplayClusterWarpBlendVIOSOWarperCache::GetOrCreateVIOSOWarper(const TSharedRef<FDisplayClusterProjectionVIOSOLibrary,ESPMode::ThreadSafe> & InVIOSOLibrary,const FViosoPolicyConfiguration & InConfigData,const FString & InUniqueName)
```

AST · строки 426–443

```
428 Объявляет — static FDisplayClusterWarpBlendVIOSOWarperCache VIOSOWarperCacheSingleton;
431 Объявляет — const FString UniqueName = FString::Printf(TEXT("%s:%s"), *HashString(InConfigData.ToString()), *InUniqueName);
433 Объявляет — TSharedPtr<FDisplayClusterProjectionVIOSOWarper, ESPMode::ThreadSafe> ExistWarperRef = VIOSOWarperCacheSingleton.Find(UniqueName);
434 Если (ExistWarperRef.IsValid())
436   Возвращает ExistWarperRef.ToSharedRef()
439 Объявляет — TSharedPtr<FDisplayClusterProjectionVIOSOWarper, ESPMode::ThreadSafe> NewWarperRef = MakeShared<FDisplayClusterProjectionVIOSOWarper, ESPMode::ThreadSafe>(InVIOSOLibrary, InConfigData, UniqueName);
440 Вызывает VIOSOWarperCacheSingleton.Add(NewWarperRef)
442 Возвращает NewWarperRef.ToSharedRef()
```

<a id="sym-810727"></a>

## FDisplayClusterProjectionVIOSOWarper::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.cpp, строка 446 · function

```
TSharedRef<FDisplayClusterProjectionVIOSOWarper,ESPMode::ThreadSafe> FDisplayClusterProjectionVIOSOWarper::Create(const TSharedRef<FDisplayClusterProjectionVIOSOLibrary,ESPMode::ThreadSafe> & InVIOSOLibrary,const FViosoPolicyConfiguration & InConfigData,const FString & InUniqueName)
```

Возвращает результат FDisplayClusterWarpBlendVIOSOWarperCache::GetOrCreateVIOSOWarper с аргументами InVIOSOLibrary, InConfigData, InUniqueName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–449

```
448 Возвращает FDisplayClusterWarpBlendVIOSOWarperCache::GetOrCreateVIOSOWarper(InVIOSOLibrary, InConfigData, InUniqueName)
```

<a id="sym-810728"></a>

## FDisplayClusterProjectionVIOSOWarper::FDisplayClusterProjectionVIOSOWarper

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.h, строка 21 · function

```
FDisplayClusterProjectionVIOSOWarper::FDisplayClusterProjectionVIOSOWarper(const TSharedRef<FDisplayClusterProjectionVIOSOLibrary,ESPMode::ThreadSafe> & InVIOSOLibrary,const FViosoPolicyConfiguration & InVIOSOConfigData,const FString & InUniqueName)
```

AST · строки 21–25

```
22 Инициализирует — : VIOSOLibrary(InVIOSOLibrary) , VIOSOConfigData(InVIOSOConfigData) , UniqueName(InUniqueName)
25 Пустое тело функции.
```

<a id="sym-810729"></a>

## FDisplayClusterProjectionVIOSOWarper::~FDisplayClusterProjectionVIOSOWarper

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.h, строка 27 · function

```
FDisplayClusterProjectionVIOSOWarper::~FDisplayClusterProjectionVIOSOWarper()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Release()
```

<a id="sym-810730"></a>

## FDisplayClusterProjectionVIOSOWarper::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.h, строка 41 · prototype

```
TSharedRef<FDisplayClusterProjectionVIOSOWarper,ESPMode::ThreadSafe> FDisplayClusterProjectionVIOSOWarper::Create(const TSharedRef<FDisplayClusterProjectionVIOSOLibrary,ESPMode::ThreadSafe> & InVIOSOLibrary,const FViosoPolicyConfiguration & InConfigData,const FString & InUniqueName)
```

[Разбор связанной реализации](symbols-0811.md#sym-810727)

Комментарий исходника

```
Constructor for VIOSO warper instances.
(The cache is implemented inside)

@param InVIOSOLibrary
@param InConfigData
@param InUniqueName is a unique viewname for the viewport (for ex.: "vp_1:0", "vp_1:1", "vp_2:0",...)

@return an instance of the Warper class (the same object if InConfigData are equal).
```

<a id="sym-810731"></a>

## FDisplayClusterProjectionVIOSOWarper::IsInitialized

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.h, строка 44 · function

```
bool FDisplayClusterProjectionVIOSOWarper::IsInitialized() const
```

AST · строки 44–47

```
46 Возвращает pWarper != nullptr && bInitialized
```

<a id="sym-810732"></a>

## FDisplayClusterProjectionVIOSOWarper::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.h, строка 49 · prototype

```
bool FDisplayClusterProjectionVIOSOWarper::Initialize(void * pDxDevice,const FVector2D & InClippingPLanes)
```

[Разбор связанной реализации](symbols-0811.md#sym-810722)

<a id="sym-810733"></a>

## FDisplayClusterProjectionVIOSOWarper::Release

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.h, строка 50 · prototype

```
void FDisplayClusterProjectionVIOSOWarper::Release()
```

[Разбор связанной реализации](symbols-0811.md#sym-810723)

<a id="sym-810734"></a>

## FDisplayClusterProjectionVIOSOWarper::UpdateClippingPlanes

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.h, строка 52 · prototype

```
void FDisplayClusterProjectionVIOSOWarper::UpdateClippingPlanes(const FVector2D & InClippingPlanes)
```

[Разбор связанной реализации](symbols-0811.md#sym-810721)

<a id="sym-810735"></a>

## FDisplayClusterProjectionVIOSOWarper::CalculateViewProjection

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.h, строка 54 · prototype

```
bool FDisplayClusterProjectionVIOSOWarper::CalculateViewProjection(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,FMatrix & OutProjMatrix,const float WorldToMeters,const float NCP,const float FCP)
```

[Разбор связанной реализации](symbols-0811.md#sym-810717)

<a id="sym-810736"></a>

## FDisplayClusterProjectionVIOSOWarper::Render

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.h, строка 56 · prototype

```
bool FDisplayClusterProjectionVIOSOWarper::Render(VWB_param RenderParam,VWB_uint StateMask)
```

[Разбор связанной реализации](symbols-0811.md#sym-810720)

<a id="sym-810737"></a>

## FDisplayClusterProjectionVIOSOWarper::GetDataCacheTimeOutInFrames

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.h, строка 60 · prototype

```
int32 FDisplayClusterProjectionVIOSOWarper::GetDataCacheTimeOutInFrames()
```

[Разбор связанной реализации](symbols-0811.md#sym-810724)

Комментарий исходника

```
Return DataCache timeout in frames.
```

<a id="sym-810738"></a>

## FDisplayClusterProjectionVIOSOWarper::IsDataCacheEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.h, строка 63 · prototype

```
bool FDisplayClusterProjectionVIOSOWarper::IsDataCacheEnabled()
```

[Разбор связанной реализации](symbols-0811.md#sym-810725)

Комментарий исходника

```
Return true if DataCache is enabled.
```

<a id="sym-810739"></a>

## FDisplayClusterProjectionVIOSOWarper::GetDataCacheName

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.h, строка 66 · function

```
const FString & FDisplayClusterProjectionVIOSOWarper::GetDataCacheName() const
```

Границы Ctags · строки 66–69

```
68 Возвращает UniqueName
```

<a id="sym-810740"></a>

## FDisplayClusterProjectionVIOSOWarper::ReleaseDataCacheItem

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.h, строка 72 · function

```
void FDisplayClusterProjectionVIOSOWarper::ReleaseDataCacheItem()
```

AST · строки 72–73

```
73 Пустое тело функции.
```

<a id="sym-810741"></a>

## FDisplayClusterProjectionVIOSOWarper::ExportGeometry

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.h, строка 82 · prototype

```
bool FDisplayClusterProjectionVIOSOWarper::ExportGeometry(FDisplayClusterProjectionVIOSOGeometryExportData & OutMeshData)
```

[Разбор связанной реализации](symbols-0811.md#sym-810719)

Комментарий исходника

```
Export warp mesh geometry from VIOSO file
```

<a id="sym-810742"></a>

## FDisplayClusterProjectionVIOSOWarper::GetProjMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Private/Policy/VIOSO/Windows/DisplayClusterProjectionVIOSOWarper.h, строка 86 · prototype

```
FMatrix FDisplayClusterProjectionVIOSOWarper::GetProjMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810718)

<a id="sym-810743"></a>

## UDisplayClusterProjectionBlueprintLib::GetAPI

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Public/Blueprints/DisplayClusterProjectionBlueprintLib.h, строка 25 · prototype

```
void UDisplayClusterProjectionBlueprintLib::GetAPI(TScriptInterface<IDisplayClusterProjectionBlueprintAPI> & OutAPI)
```

[Разбор связанной реализации](symbols-0811.md#sym-810199)

Комментарий исходника

```
[DEPRECATED] Returns Display Cluster Projection API interface.
```

<a id="sym-810744"></a>

## UDisplayClusterProjectionBlueprintLib::CameraPolicySetCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Public/Blueprints/DisplayClusterProjectionBlueprintLib.h, строка 31 · prototype

```
void UDisplayClusterProjectionBlueprintLib::CameraPolicySetCamera(const FString & ViewportId,UCameraComponent * NewCamera,float FOVMultiplier=1.f)
```

[Разбор связанной реализации](symbols-0811.md#sym-810200)

Комментарий исходника

```
Sets camera up for 'camera' projection policy.
```

<a id="sym-810745"></a>

## IDisplayClusterProjectionBlueprintAPI::CameraPolicySetCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Public/Blueprints/IDisplayClusterProjectionBlueprintAPI.h, строка 34 · prototype

```
void IDisplayClusterProjectionBlueprintAPI::CameraPolicySetCamera(const FString & ViewportId,UCameraComponent * NewCamera,float FOVMultiplier=1.f)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810746"></a>

## IDisplayClusterProjection::~IDisplayClusterProjection

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Public/IDisplayClusterProjection.h, строка 20 · prototype

```
IDisplayClusterProjection::~IDisplayClusterProjection()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-810747"></a>

## IDisplayClusterProjection::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Public/IDisplayClusterProjection.h, строка 29 · function

```
IDisplayClusterProjection & IDisplayClusterProjection::Get()
```

Границы Ctags · строки 29–32

```
31 Возвращает FModuleManager::LoadModuleChecked<IDisplayClusterProjection>(IDisplayClusterProjection::ModuleName)
```

<a id="sym-810748"></a>

## IDisplayClusterProjection::IsAvailable

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Public/IDisplayClusterProjection.h, строка 39 · function

```
bool IDisplayClusterProjection::IsAvailable()
```

AST · строки 39–42

```
41 Возвращает FModuleManager::Get().IsModuleLoaded(IDisplayClusterProjection::ModuleName)
```

<a id="sym-810749"></a>

## IDisplayClusterProjection::GetSupportedProjectionTypes

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Public/IDisplayClusterProjection.h, строка 49 · prototype

```
void IDisplayClusterProjection::GetSupportedProjectionTypes(TArray<FString> & OutProjectionTypes)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810750"></a>

## IDisplayClusterProjection::GetProjectionFactory

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Public/IDisplayClusterProjection.h, строка 58 · prototype

```
TSharedPtr<IDisplayClusterProjectionPolicyFactory> IDisplayClusterProjection::GetProjectionFactory(const FString & InProjectionType)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810751"></a>

## IDisplayClusterProjection::CameraPolicySetCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Public/IDisplayClusterProjection.h, строка 64 · prototype

```
bool IDisplayClusterProjection::CameraPolicySetCamera(const TSharedPtr<class IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InPolicy,class UCameraComponent * const NewCamera,const struct FDisplayClusterProjectionCameraPolicySettings & CameraSettings)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810752"></a>

## IDisplayClusterProjection::CameraPolicyGetCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Public/IDisplayClusterProjection.h, строка 69 · prototype

```
class:UCameraComponent * IDisplayClusterProjection::CameraPolicyGetCameraComponent(const TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & InPolicy)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-810753"></a>

## UE::DisplayClusterProjectionHelpers::MPCDI::ProfileTypeFromString

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Public/Misc/DisplayClusterProjectionHelpers.h, строка 14 · function

```
EDisplayClusterWarpProfileType UE::DisplayClusterProjectionHelpers::MPCDI::ProfileTypeFromString(const FString & InProfileTypeName)
```

AST · строки 14–34

```
16 Если (!InProfileTypeName.Compare(DisplayClusterProjectionStrings::cfg::mpcdi::Profiles::mpcdi_2d, ESearchCase::IgnoreCase))
18   Возвращает EDisplayClusterWarpProfileType::warp_2D
20 Иначе
20   Если (!InProfileTypeName.Compare(DisplayClusterProjectionStrings::cfg::mpcdi::Profiles::mpcdi_3d, ESearchCase::IgnoreCase))
22     Возвращает EDisplayClusterWarpProfileType::warp_3D
24   Иначе
24     Если (!InProfileTypeName.Compare(DisplayClusterProjectionStrings::cfg::mpcdi::Profiles::mpcdi_a3d, ESearchCase::IgnoreCase))
26       Возвращает EDisplayClusterWarpProfileType::warp_A3D
28     Иначе
28       Если (!InProfileTypeName.Compare(DisplayClusterProjectionStrings::cfg::mpcdi::Profiles::mpcdi_sl, ESearchCase::IgnoreCase))
30         Возвращает EDisplayClusterWarpProfileType::warp_SL
33 Возвращает EDisplayClusterWarpProfileType::Invalid
```

<a id="sym-810754"></a>

## UE::DisplayClusterProjectionHelpers::MPCDI::ProfileTypeToString

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/Public/Misc/DisplayClusterProjectionHelpers.h, строка 37 · function

```
FString UE::DisplayClusterProjectionHelpers::MPCDI::ProfileTypeToString(const EDisplayClusterWarpProfileType InProfileType)
```

AST · строки 37–56

```
39 Выбор ветви — switch (InProfileType)
41   Ветка EDisplayClusterWarpProfileType::warp_2D
42     Возвращает DisplayClusterProjectionStrings::cfg::mpcdi::Profiles::mpcdi_2d
43   Ветка EDisplayClusterWarpProfileType::warp_3D
44     Возвращает DisplayClusterProjectionStrings::cfg::mpcdi::Profiles::mpcdi_3d
45   Ветка EDisplayClusterWarpProfileType::warp_A3D
46     Возвращает DisplayClusterProjectionStrings::cfg::mpcdi::Profiles::mpcdi_a3d
47   Ветка EDisplayClusterWarpProfileType::warp_SL
48     Возвращает DisplayClusterProjectionStrings::cfg::mpcdi::Profiles::mpcdi_sl
50   Ветка default
51     Выходит из ближайшего цикла или switch — break;
55 Возвращает FString()
```

<a id="sym-810755"></a>

## FDisplayClusterRemoteControlInterceptor::FDisplayClusterRemoteControlInterceptor

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.cpp, строка 32 · function

```
FDisplayClusterRemoteControlInterceptor::FDisplayClusterRemoteControlInterceptor()
```

AST · строки 32–46

```
33 Инициализирует — : bInterceptOnPrimaryOnly(CVarInterceptOnPrimaryOnly.GetValueOnGameThread() == 1) , bForceApply(false)
36 Записывает в bForceApply значение FParse::Param(FCommandLine::Get(), TEXT("ClusterForceApplyResponse"))
39 Вызывает EventsListener.BindRaw(this, &FDisplayClusterRemoteControlInterceptor::OnClusterEventBinaryHandler)
41 Вызывает IDisplayCluster::Get().GetClusterMgr()->AddClusterEventBinaryListener(EventsListener)
43 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FDisplayClusterRemoteControlInterceptor::SendReplicationQueue)
45 Вызывает UE_LOGF(LogDisplayClusterRemoteControlInterceptor, Log, "DisplayClusterRemoteControlInterceptor has been registered")
```

<a id="sym-810756"></a>

## FDisplayClusterRemoteControlInterceptor::~FDisplayClusterRemoteControlInterceptor

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.cpp, строка 48 · function

```
FDisplayClusterRemoteControlInterceptor::~FDisplayClusterRemoteControlInterceptor()
```

AST · строки 48–58

```
51 Вызывает IDisplayCluster::Get().GetClusterMgr()->RemoveClusterEventBinaryListener(EventsListener)
53 Вызывает EventsListener.Unbind()
55 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
57 Вызывает UE_LOGF(LogDisplayClusterRemoteControlInterceptor, Log, "DisplayClusterRemoteControlInterceptor has been unregistered")
```

<a id="sym-810757"></a>

## FDisplayClusterRemoteControlInterceptor::SetObjectProperties

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.cpp, строка 60 · function

```
ERCIResponse FDisplayClusterRemoteControlInterceptor::SetObjectProperties(FRCIPropertiesMetadata & InProperties)
```

AST · строки 60–76

```
63 Объявляет — TArray<uint8> Buffer;
64 Объявляет — FMemoryWriter MemoryWriter(Buffer);
65 Операция — MemoryWriter << InProperties
68 Вызывает QueueInterceptEvent(FRCIPropertiesMetadata::Name, InProperties.GetUniquePath(), MoveTemp(Buffer))
70 Если (bForceApply)
72   Возвращает ERCIResponse::Apply
75 Возвращает ERCIResponse::Intercept
```

<a id="sym-810758"></a>

## FDisplayClusterRemoteControlInterceptor::ResetObjectProperties

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.cpp, строка 78 · function

```
ERCIResponse FDisplayClusterRemoteControlInterceptor::ResetObjectProperties(FRCIObjectMetadata & InObject)
```

AST · строки 78–94

```
81 Объявляет — TArray<uint8> Buffer;
82 Объявляет — FMemoryWriter MemoryWriter(Buffer);
83 Операция — MemoryWriter << InObject
86 Вызывает QueueInterceptEvent(FRCIObjectMetadata::Name, InObject.GetUniquePath(), MoveTemp(Buffer))
88 Если (bForceApply)
90   Возвращает ERCIResponse::Apply
93 Возвращает ERCIResponse::Intercept
```

<a id="sym-810759"></a>

## FDisplayClusterRemoteControlInterceptor::InvokeCall

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.cpp, строка 96 · function

```
ERCIResponse FDisplayClusterRemoteControlInterceptor::InvokeCall(FRCIFunctionMetadata & InFunction)
```

AST · строки 96–112

```
99 Объявляет — TArray<uint8> Buffer;
100 Объявляет — FMemoryWriter MemoryWriter(Buffer);
101 Операция — MemoryWriter << InFunction
104 Вызывает QueueInterceptEvent(FRCIFunctionMetadata::Name, InFunction.GetUniquePath(), MoveTemp(Buffer))
106 Если (bForceApply)
108   Возвращает ERCIResponse::Apply
111 Возвращает ERCIResponse::Intercept
```

<a id="sym-810760"></a>

## FDisplayClusterRemoteControlInterceptor::SetPresetController

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.cpp, строка 114 · function

```
ERCIResponse FDisplayClusterRemoteControlInterceptor::SetPresetController(FRCIControllerMetadata & InController)
```

AST · строки 114–130

```
117 Объявляет — TArray<uint8> Buffer;
118 Объявляет — FMemoryWriter MemoryWriter(Buffer);
119 Операция — MemoryWriter << InController
122 Вызывает QueueInterceptEvent(FRCIControllerMetadata::Name, InController.GetUniquePath(), MoveTemp(Buffer))
124 Если (bForceApply)
126   Возвращает ERCIResponse::Apply
129 Возвращает ERCIResponse::Intercept
```

<a id="sym-810761"></a>

## FDisplayClusterRemoteControlInterceptor::OnClusterEventBinaryHandler

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.cpp, строка 132 · function

```
void FDisplayClusterRemoteControlInterceptor::OnClusterEventBinaryHandler(const FDisplayClusterClusterEventBinary & Event)
```

AST · строки 132–170

```
135 Если (Event.bIsSystemEvent && Event.EventId == EventId_InterceptorQueue)
138   Объявляет — TMap<FName, TMap<FString, TArray<uint8>>> ReceivedInterceptQueueMap;
139   Объявляет — FMemoryReader MemoryReader(Event.EventData);
140   Операция — MemoryReader << ReceivedInterceptQueueMap
142   Перебор — for (const TPair<FName, TMap<FString, TArray<uint8>>>& InterceptorTypeMapPair : ReceivedInterceptQueueMap)
144     Объявляет — const FName MetadataName = InterceptorTypeMapPair.Key;
145     Объявляет — const TMap<FString, TArray<uint8>>& EventPayloadMap = InterceptorTypeMapPair.Value;
147     Перебор — for (const TPair<FString, TArray<uint8>>& EventPayloadPair : EventPayloadMap)
149       Объявляет — const TArray<uint8>& EventPayload = EventPayloadPair.Value;
151       Если (MetadataName == FRCIPropertiesMetadata::Name)
153         Вызывает OnReplication_SetObjectProperties(EventPayload)
155       Иначе
155         Если (MetadataName == FRCIObjectMetadata::Name)
157           Вызывает OnReplication_ResetObjectProperties(EventPayload)
159         Иначе
159           Если (MetadataName == FRCIFunctionMetadata::Name)
161             Вызывает OnReplication_InvokeCall(EventPayload)
163           Иначе
163             Если (MetadataName == FRCIControllerMetadata::Name)
165               Вызывает OnReplication_SetPresetController(EventPayload)
```

<a id="sym-810762"></a>

## FDisplayClusterRemoteControlInterceptor::QueueInterceptEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.cpp, строка 172 · function

```
void FDisplayClusterRemoteControlInterceptor::QueueInterceptEvent(const FName & InterceptEventType,const FName & InUniquePath,TArray<uint8> && InBuffer)
```

AST · строки 172–178

```
174 Вызывает check(IsInGameThread())
176 Объявляет — TMap<FName, TArray<uint8>>& InterceptorTypeMap = InterceptQueueMap.FindOrAdd(InterceptEventType);
177 Вызывает InterceptorTypeMap.Add(InUniquePath, MoveTemp(InBuffer))
```

<a id="sym-810763"></a>

## FDisplayClusterRemoteControlInterceptor::OnReplication_SetObjectProperties

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.cpp, строка 180 · function

```
void FDisplayClusterRemoteControlInterceptor::OnReplication_SetObjectProperties(const TArray<uint8> & Buffer)
```

AST · строки 180–203

```
182 Вызывает UE_LOGF(LogDisplayClusterRemoteControlInterceptor, VeryVerbose, "Processing replication event SetObjectProperties: %d bytes", Buffer.Num())
185 Объявляет — FMemoryReader MemoryReader(Buffer);
186 Объявляет — FRCIPropertiesMetadata PropsMetadata;
187 Операция — MemoryReader << PropsMetadata
190 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
191 Объявляет — const FName ProcessorFeatureName = IRemoteControlInterceptionFeatureProcessor::GetName();
192 Объявляет — const int32 ProcessorsAmount = ModularFeatures.GetModularFeatureImplementationCount(IRemoteControlInterceptionFeatureProcessor::GetName());
195 Цикл — for (int32 ProcessorIdx = 0; ProcessorIdx < ProcessorsAmount; ++ProcessorIdx)
197   Объявляет — IRemoteControlInterceptionFeatureProcessor* const Processor = static_cast<IRemoteControlInterceptionFeatureProcessor*>(ModularFeatures.GetModularFeatureImplementation(ProcessorFeatureName, ProcessorIdx));
198   Если (Processor)
200     Вызывает Processor->SetObjectProperties(PropsMetadata)
```

<a id="sym-810764"></a>

## FDisplayClusterRemoteControlInterceptor::OnReplication_ResetObjectProperties

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.cpp, строка 205 · function

```
void FDisplayClusterRemoteControlInterceptor::OnReplication_ResetObjectProperties(const TArray<uint8> & Buffer)
```

AST · строки 205–228

```
207 Вызывает UE_LOGF(LogDisplayClusterRemoteControlInterceptor, VeryVerbose, "Processing replication event ResetObjectProperties: %d bytes", Buffer.Num())
210 Объявляет — FMemoryReader MemoryReader(Buffer);
211 Объявляет — FRCIObjectMetadata ObjectMetadata;
212 Операция — MemoryReader << ObjectMetadata
215 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
216 Объявляет — const FName ProcessorFeatureName = IRemoteControlInterceptionFeatureProcessor::GetName();
217 Объявляет — const int32 ProcessorsAmount = ModularFeatures.GetModularFeatureImplementationCount(IRemoteControlInterceptionFeatureProcessor::GetName());
220 Цикл — for (int32 ProcessorIdx = 0; ProcessorIdx < ProcessorsAmount; ++ProcessorIdx)
222   Объявляет — IRemoteControlInterceptionFeatureProcessor* const Processor = static_cast<IRemoteControlInterceptionFeatureProcessor*>(ModularFeatures.GetModularFeatureImplementation(ProcessorFeatureName, ProcessorIdx));
223   Если (Processor)
225     Вызывает Processor->ResetObjectProperties(ObjectMetadata)
```

<a id="sym-810765"></a>

## FDisplayClusterRemoteControlInterceptor::OnReplication_InvokeCall

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.cpp, строка 230 · function

```
void FDisplayClusterRemoteControlInterceptor::OnReplication_InvokeCall(const TArray<uint8> & Buffer)
```

AST · строки 230–253

```
232 Вызывает UE_LOGF(LogDisplayClusterRemoteControlInterceptor, VeryVerbose, "Processing replication event InvokeCall: %d bytes", Buffer.Num())
235 Объявляет — FMemoryReader MemoryReader(Buffer);
236 Объявляет — FRCIFunctionMetadata FunctionMetadata;
237 Операция — MemoryReader << FunctionMetadata
240 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
241 Объявляет — const FName ProcessorFeatureName = IRemoteControlInterceptionFeatureProcessor::GetName();
242 Объявляет — const int32 ProcessorsAmount = ModularFeatures.GetModularFeatureImplementationCount(IRemoteControlInterceptionFeatureProcessor::GetName());
245 Цикл — for (int32 ProcessorIdx = 0; ProcessorIdx < ProcessorsAmount; ++ProcessorIdx)
247   Объявляет — IRemoteControlInterceptionFeatureProcessor* const Processor = static_cast<IRemoteControlInterceptionFeatureProcessor*>(ModularFeatures.GetModularFeatureImplementation(ProcessorFeatureName, ProcessorIdx));
248   Если (Processor)
250     Вызывает Processor->InvokeCall(FunctionMetadata)
```

<a id="sym-810766"></a>

## FDisplayClusterRemoteControlInterceptor::OnReplication_SetPresetController

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.cpp, строка 255 · function

```
void FDisplayClusterRemoteControlInterceptor::OnReplication_SetPresetController(const TArray<uint8> & Buffer)
```

AST · строки 255–278

```
257 Вызывает UE_LOGF(LogDisplayClusterRemoteControlInterceptor, VeryVerbose, "Processing replication event SetPresetController: %d bytes", Buffer.Num())
260 Объявляет — FMemoryReader MemoryReader(Buffer);
261 Объявляет — FRCIControllerMetadata ControllerMetadata;
262 Операция — MemoryReader << ControllerMetadata
265 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
266 Объявляет — const FName ProcessorFeatureName = IRemoteControlInterceptionFeatureProcessor::GetName();
267 Объявляет — const int32 ProcessorsAmount = ModularFeatures.GetModularFeatureImplementationCount(IRemoteControlInterceptionFeatureProcessor::GetName());
270 Цикл — for (int32 ProcessorIdx = 0; ProcessorIdx < ProcessorsAmount; ++ProcessorIdx)
272   Объявляет — IRemoteControlInterceptionFeatureProcessor* const Processor = static_cast<IRemoteControlInterceptionFeatureProcessor*>(ModularFeatures.GetModularFeatureImplementation(ProcessorFeatureName, ProcessorIdx));
273   Если (Processor)
275     Вызывает Processor->SetPresetController(ControllerMetadata)
```

<a id="sym-810767"></a>

## FDisplayClusterRemoteControlInterceptor::SendReplicationQueue

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.cpp, строка 280 · function

```
void FDisplayClusterRemoteControlInterceptor::SendReplicationQueue()
```

AST · строки 280–305

```
282 Если (!InterceptQueueMap.Num())
284   Завершает вызов без значения
288 Объявляет — TArray<uint8> Buffer;
289 Объявляет — FMemoryWriter MemoryWriter(Buffer);
290 Операция — MemoryWriter << InterceptQueueMap
293 Объявляет — FDisplayClusterClusterEventBinary Event;
296 Записывает в Event.EventId значение EventId_InterceptorQueue
297 Записывает в Event.bIsSystemEvent значение true
298 Записывает в Event.bShouldDiscardOnRepeat значение false
299 Записывает в Event.EventData значение MoveTemp(Buffer)
302 Вызывает IDisplayCluster::Get().GetClusterMgr()->EmitClusterEventBinary(Event, bInterceptOnPrimaryOnly)
304 Вызывает InterceptQueueMap.Empty()
```

<a id="sym-810768"></a>

## FDisplayClusterRemoteControlInterceptor::FDisplayClusterRemoteControlInterceptor

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.h, строка 18 · prototype

```
FDisplayClusterRemoteControlInterceptor::FDisplayClusterRemoteControlInterceptor()
```

[Разбор связанной реализации](symbols-0811.md#sym-810755)

<a id="sym-810769"></a>

## FDisplayClusterRemoteControlInterceptor::~FDisplayClusterRemoteControlInterceptor

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.h, строка 19 · prototype

```
FDisplayClusterRemoteControlInterceptor::~FDisplayClusterRemoteControlInterceptor()
```

[Разбор связанной реализации](symbols-0811.md#sym-810756)

<a id="sym-810770"></a>

## FDisplayClusterRemoteControlInterceptor::SetObjectProperties

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.h, строка 23 · prototype

```
ERCIResponse FDisplayClusterRemoteControlInterceptor::SetObjectProperties(FRCIPropertiesMetadata & InProperties)
```

[Разбор связанной реализации](symbols-0811.md#sym-810757)

Комментарий исходника

```
IRemoteControlInterceptionCommands interface
```

<a id="sym-810771"></a>

## FDisplayClusterRemoteControlInterceptor::ResetObjectProperties

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.h, строка 24 · prototype

```
ERCIResponse FDisplayClusterRemoteControlInterceptor::ResetObjectProperties(FRCIObjectMetadata & InObject)
```

[Разбор связанной реализации](symbols-0811.md#sym-810758)

<a id="sym-810772"></a>

## FDisplayClusterRemoteControlInterceptor::InvokeCall

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.h, строка 25 · prototype

```
ERCIResponse FDisplayClusterRemoteControlInterceptor::InvokeCall(FRCIFunctionMetadata & InFunction)
```

[Разбор связанной реализации](symbols-0811.md#sym-810759)

<a id="sym-810773"></a>

## FDisplayClusterRemoteControlInterceptor::SetPresetController

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.h, строка 26 · prototype

```
ERCIResponse FDisplayClusterRemoteControlInterceptor::SetPresetController(FRCIControllerMetadata & InController)
```

[Разбор связанной реализации](symbols-0811.md#sym-810760)

<a id="sym-810774"></a>

## FDisplayClusterRemoteControlInterceptor::OnClusterEventBinaryHandler

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.h, строка 31 · prototype

```
void FDisplayClusterRemoteControlInterceptor::OnClusterEventBinaryHandler(const FDisplayClusterClusterEventBinary & Event)
```

[Разбор связанной реализации](symbols-0811.md#sym-810761)

Комментарий исходника

```
Cluster events handler/dispatcher
```

<a id="sym-810775"></a>

## FDisplayClusterRemoteControlInterceptor::QueueInterceptEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.h, строка 34 · prototype

```
void FDisplayClusterRemoteControlInterceptor::QueueInterceptEvent(const FName & InterceptEventType,const FName & InUniquePath,TArray<uint8> && InBuffer)
```

[Разбор связанной реализации](symbols-0811.md#sym-810762)

Комментарий исходника

```
Queue unique intercept event for sending on next engine tick
```

<a id="sym-810776"></a>

## FDisplayClusterRemoteControlInterceptor::OnReplication_SetObjectProperties

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.h, строка 38 · prototype

```
void FDisplayClusterRemoteControlInterceptor::OnReplication_SetObjectProperties(const TArray<uint8> & Buffer)
```

[Разбор связанной реализации](symbols-0811.md#sym-810763)

Комментарий исходника

```
Process SetObjectProperties command replication data
```

<a id="sym-810777"></a>

## FDisplayClusterRemoteControlInterceptor::OnReplication_ResetObjectProperties

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.h, строка 40 · prototype

```
void FDisplayClusterRemoteControlInterceptor::OnReplication_ResetObjectProperties(const TArray<uint8> & Buffer)
```

[Разбор связанной реализации](symbols-0811.md#sym-810764)

Комментарий исходника

```
Process ResetObjectProperties command replication data
```

<a id="sym-810778"></a>

## FDisplayClusterRemoteControlInterceptor::OnReplication_InvokeCall

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.h, строка 42 · prototype

```
void FDisplayClusterRemoteControlInterceptor::OnReplication_InvokeCall(const TArray<uint8> & Buffer)
```

[Разбор связанной реализации](symbols-0811.md#sym-810765)

Комментарий исходника

```
Process InvokeCall command replication data
```

<a id="sym-810779"></a>

## FDisplayClusterRemoteControlInterceptor::OnReplication_SetPresetController

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.h, строка 44 · prototype

```
void FDisplayClusterRemoteControlInterceptor::OnReplication_SetPresetController(const TArray<uint8> & Buffer)
```

[Разбор связанной реализации](symbols-0811.md#sym-810766)

Комментарий исходника

```
Process SetPresetController command replication data
```

<a id="sym-810780"></a>

## FDisplayClusterRemoteControlInterceptor::SendReplicationQueue

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptor.h, строка 46 · prototype

```
void FDisplayClusterRemoteControlInterceptor::SendReplicationQueue()
```

[Разбор связанной реализации](symbols-0811.md#sym-810767)

Комментарий исходника

```
Send the queue of replication events at the end of the tick
```

<a id="sym-810781"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptorLog.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterRemoteControlInterceptor)
```

[Одноимённые определения макроса](macros.md#macro-422)

Комментарий исходника

```
Module-wide log categories
```

<a id="sym-810782"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptorLog.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterRemoteControlInterceptor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Module-wide log categories
```

<a id="sym-810783"></a>

## FDisplayClusterRemoteControlInterceptorModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptorModule.cpp, строка 13 · function

```
void FDisplayClusterRemoteControlInterceptorModule::StartupModule()
```

AST · строки 13–28

```
16 Записывает в Interceptor значение MakeUnique<FDisplayClusterRemoteControlInterceptor>()
19 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddLambda([this]() { // Add Interceptor only in Cluster mode if (IDisplayCluster::Get().GetOperationMode() == EDisplayClusterOperationMode::Cluster) { // Register the interceptor feature IModularFeatures::Get().RegisterModularFeature(IRemoteControlInterceptionFeatureInterceptor::GetName(), Interceptor.Get()); } })
```

<a id="sym-810784"></a>

## FDisplayClusterRemoteControlInterceptorModule::StartupModule::__anon88e46a740102

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptorModule.cpp, строка 20 · function

```
FDisplayClusterRemoteControlInterceptorModule::StartupModule::__anon88e46a740102()
```

Лямбда AST · строки 20–27

```
19 Захват лямбды — [this]
22 Если (IDisplayCluster::Get().GetOperationMode() == EDisplayClusterOperationMode::Cluster)
25   Вызывает IModularFeatures::Get().RegisterModularFeature(IRemoteControlInterceptionFeatureInterceptor::GetName(), Interceptor.Get())
```

<a id="sym-810785"></a>

## FDisplayClusterRemoteControlInterceptorModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptorModule.cpp, строка 30 · function

```
void FDisplayClusterRemoteControlInterceptorModule::ShutdownModule()
```

AST · строки 30–41

```
33 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.RemoveAll(this)
36 Если (IDisplayCluster::Get().GetOperationMode() == EDisplayClusterOperationMode::Cluster)
39   Вызывает IModularFeatures::Get().UnregisterModularFeature(IRemoteControlInterceptionFeatureInterceptor::GetName(), Interceptor.Get())
```

<a id="sym-810786"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptorModule.cpp, строка 43 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterRemoteControlInterceptorModule,DisplayClusterRemoteControlInterceptor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-810787"></a>

## FDisplayClusterRemoteControlInterceptorModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptorModule.h, строка 21 · prototype

```
void FDisplayClusterRemoteControlInterceptorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0811.md#sym-810783)

Комментарий исходника

```

IModuleInterface
```

<a id="sym-810788"></a>

## FDisplayClusterRemoteControlInterceptorModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/Private/DisplayClusterRemoteControlInterceptorModule.h, строка 22 · prototype

```
void FDisplayClusterRemoteControlInterceptorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0811.md#sym-810785)

<a id="sym-810789"></a>

## UDisplayClusterNetConnection::UDisplayClusterNetConnection

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetConnection.cpp, строка 32 · function

```
UDisplayClusterNetConnection::UDisplayClusterNetConnection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 32–45

```
32 Инициализирует — : Super(ObjectInitializer), ClientId(0), ClusterId(0), ClusterNodesNum(0), NodePort(0), bNodeIsPrimary(false), bIsClusterConnection(false), bSynchronousMode(false)
44 Вызывает SetUnlimitedBunchSizeAllowed(true)
```

<a id="sym-810790"></a>

## UDisplayClusterNetConnection::SetClientLoginState

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetConnection.cpp, строка 47 · function

```
void UDisplayClusterNetConnection::SetClientLoginState(const EClientLoginState::Type NewState)
```

AST · строки 47–108

```
49 Вызывает Super::SetClientLoginState(NewState)
51 Объявляет — const FURL ClientURL(NULL, *RequestURL, TRAVEL_Absolute);
53 Объявляет — const TCHAR* NodeOption = TEXT("node=");
54 Если (!ClientURL.HasOption(NodeOption))
56   Завершает вызов без значения
59 Записывает в NodeName значение ClientURL.GetOption(NodeOption, nullptr)
61 Объявляет — UDisplayClusterNetDriver* DisplayClusterNetDriver = Cast<UDisplayClusterNetDriver>(Driver.Get());
63 Если (DisplayClusterNetDriver == nullptr)
65   Завершает вызов без значения
68 Если (ClientLoginState == EClientLoginState::Type::ReceivedJoin)
70   Объявляет — const TCHAR* ClusterIdString = nullptr;
71   Объявляет — const TCHAR* PrimaryNodeId = nullptr;
72   Объявляет — const TCHAR* PrimaryNodePortString = nullptr;
73   Объявляет — const TCHAR* ClusterNodesNumString = nullptr;
75   Если (!FDisplayClusterNetDriverHelper::GetRequiredArguments(ClientURL, ClusterIdString, PrimaryNodeId, PrimaryNodePortString, ClusterNodesNumString))
77     Вызывает UE_LOGF(LogDisplayClusterNetDriver, Verbose, "Cluster connection Join has failed: URI arguments are invalid")
78     Завершает вызов без значения
81   Записывает в ClientId значение TextKeyUtil::HashString(Challenge)
82   Записывает в ClusterId значение TextKeyUtil::HashString(ClusterIdString)
84   Записывает в NodeAddress значение GetRemoteAddr()->ToString(false)
85   Записывает в NodePort значение FCString::Atoi(PrimaryNodePortString)
87   Записывает в ClusterNodesNum значение FCString::Atoi(ClusterNodesNumString)
89   Записывает в bIsClusterConnection значение true
91   Если (PrimaryNodeId == NodeName)
93     Записывает в bNodeIsPrimary значение true
95     Вызывает UE_LOGF(LogDisplayClusterNetDriver, Verbose, "Cluster connection joined: Client [%u]; Primary node [%ls]; RemoteAddr: %ls:%i", ClientId, *NodeName, *NodeAddress, NodePort)
97   Иначе
99     Вызывает UE_LOGF(LogDisplayClusterNetDriver, Verbose, "Cluster connection joined: Client [%u]; Node [%ls]; RemoteAddr: %ls", ClientId, *NodeName, *NodeAddress)
102   Вызывает DisplayClusterNetDriver->AddNodeConnection(this)
104 Иначе
104   Если (ClientLoginState == EClientLoginState::Type::CleanedUp)
106     Вызывает DisplayClusterNetDriver->RemoveNodeConnection(this)
```

<a id="sym-810791"></a>

## UDisplayClusterNetConnection::ReceivedPacket

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetConnection.cpp, строка 110 · function

```
void UDisplayClusterNetConnection::ReceivedPacket(FBitReader & Reader,bool bIsReinjectedPacket,bool bDispatchPacket)
```

AST · строки 110–134

```
112 Объявляет — UDisplayClusterNetDriver* DisplayClusterNetDriver = Cast<UDisplayClusterNetDriver>(Driver.Get());
114 Если (DisplayClusterNetDriver == nullptr)
116   Завершает вызов без значения
119 Если (bSynchronousMode && !DisplayClusterNetDriver->IsServer())
122   Вызывает Super::ReceivedPacket(Reader, bIsReinjectedPacket, false)
123   Вызывает InPackets.Add(InPacketId, Reader)
125   Вызывает UE_LOGF(LogDisplayClusterNetDriver, VeryVerbose, "Packet %i received and accumulated", InPacketId)
127 Иначе
130   Вызывает Super::ReceivedPacket(Reader, bIsReinjectedPacket, bDispatchPacket)
132   Вызывает UE_LOGF(LogDisplayClusterNetDriver, VeryVerbose, "Packet %i received and processed", InPacketId)
```

<a id="sym-810792"></a>

## UDisplayClusterNetConnection::ProcessPacket

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetConnection.cpp, строка 136 · function

```
void UDisplayClusterNetConnection::ProcessPacket(int32 PacketId)
```

AST · строки 136–171

```
138 Объявляет — UDisplayClusterNetDriver* DisplayClusterNetDriver = Cast<UDisplayClusterNetDriver>(Driver.Get());
140 Если (DisplayClusterNetDriver == nullptr)
142   Вызывает UE_LOGF(LogDisplayClusterNetDriver, Error, "ProcessPacket: Can't cast NetDriver to DisplayClusterNetDriver")
143   Завершает вызов без значения
146 Если (!InPackets.Contains(PacketId))
148   Вызывает UE_LOGF(LogDisplayClusterNetDriver, VeryVerbose, "Packet %i skipped!", PacketId)
150   Завершает вызов без значения
153 Вызывает PacketIDs.Reset()
154 Вызывает InPackets.GetKeys(PacketIDs)
156 Перебор — for (int32 CurrentPacketId : PacketIDs)
158   Если (CurrentPacketId > PacketId)
160     Выходит из ближайшего цикла или switch — break;
163   Вызывает UE_LOGF(LogDisplayClusterNetDriver, VeryVerbose, "Packet %i processed", CurrentPacketId)
165   Объявляет — bool bSkipAck = false;
166   Объявляет — bool bHasBunchErrors = false;
167   Вызывает DispatchPacket(InPackets[CurrentPacketId], CurrentPacketId, bSkipAck, bHasBunchErrors)
169   Вызывает InPackets.Remove(CurrentPacketId)
```

<a id="sym-810793"></a>

## UDisplayClusterNetDriver::UDisplayClusterNetDriver

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetDriver.cpp, строка 43 · function

```
UDisplayClusterNetDriver::UDisplayClusterNetDriver(const FObjectInitializer & ObjectInitializer)
```

AST · строки 43–77

```
43 Инициализирует — : Super(ObjectInitializer), bClusterHasConnected(false), bLastBunchWasAcked(true), bConnectionViewersAreReady(false), ListenClusterId(0), ListenClusterNodesNum(0)
51 Записывает в bSkipServerReplicateActors значение true
52 Записывает в bTickingThrottleEnabled значение false
55 Объявляет — const int NumReservedElements = 32;
56 Вызывает ReadyOutPackets.Reserve(NumReservedElements)
57 Вызывает PacketsParams.Reserve(NumReservedElements)
60 Если (!HasAnyFlags(RF_ArchetypeObject) && IDisplayCluster::IsAvailable() && (IDisplayCluster::Get().GetOperationMode() == EDisplayClusterOperationMode::Cluster))
62   Объявляет — IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr();
64   Если (ClusterManager)
66     Записывает в EventBinaryListener значение FOnClusterEventBinaryListener::CreateUObject(this, &UDisplayClusterNetDriver::HandleEvent)
67     Вызывает ClusterManager->AddClusterEventBinaryListener(EventBinaryListener)
72 Ветка препроцессора — #if WITH_SERVER_CODE
73   Вызывает OnPreConsiderListUpdateOverride.BindUObject(this, &UDisplayClusterNetDriver::PreListUpdate)
74   Вызывает OnPostConsiderListUpdateOverride.BindUObject(this, &UDisplayClusterNetDriver::PostListUpdate)
75   Вызывает OnProcessConsiderListOverride.BindUObject(this, &UDisplayClusterNetDriver::ListUpdate)
```

<a id="sym-810794"></a>

## UDisplayClusterNetDriver::~UDisplayClusterNetDriver

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetDriver.cpp, строка 79 · function

```
UDisplayClusterNetDriver::~UDisplayClusterNetDriver()
```

AST · строки 79–91

```
82 Если (!HasAnyFlags(RF_ArchetypeObject) && IDisplayCluster::IsAvailable() && (IDisplayCluster::Get().GetOperationMode() == EDisplayClusterOperationMode::Cluster))
84   Объявляет — IDisplayClusterClusterManager* ClusterManager = IDisplayCluster::Get().GetClusterMgr();
86   Если (ClusterManager)
88     Вызывает ClusterManager->RemoveClusterEventBinaryListener(EventBinaryListener)
```

<a id="sym-810795"></a>

## UDisplayClusterNetDriver::InitListen

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetDriver.cpp, строка 93 · function

```
bool UDisplayClusterNetDriver::InitListen(FNetworkNotify * InNotify,FURL & ListenURL,bool bReuseAddressAndPort,FString & Error)
```

AST · строки 93–127

```
95 Записывает в ClusterNetworkDriverHelper значение MakeUnique<FDisplayClusterNetDriverHelper>()
97 Если (World->GetNetMode() == NM_ListenServer)
99   Объявляет — const TCHAR* ClusterIdString = nullptr;
100   Объявляет — const TCHAR* NodeId = nullptr;
101   Объявляет — const TCHAR* NodePortString = nullptr;
102   Объявляет — const TCHAR* ClusterNodesNumString = nullptr;
104   Если (!FDisplayClusterNetDriverHelper::GetRequiredArguments(ListenURL, ClusterIdString, NodeId, NodePortString, ClusterNodesNumString))
106     Вызывает UE_LOGF(LogDisplayClusterNetDriver, Warning, "InitListen:: Can't get required URL arguments")
108     Возвращает Super::InitListen(InNotify, ListenURL, bReuseAddressAndPort, Error)
111   Объявляет — const UDisplayClusterConfigurationData* ConfigData = IDisplayCluster::Get().GetConfigMgr()->GetConfig();
113   Объявляет — const uint32 ClusterId = TextKeyUtil::HashString(ClusterIdString);
114   Объявляет — const uint16 NodePort = FCString::Atoi(NodePortString);
115   Объявляет — const FString NodeAddress = ConfigData->GetPrimaryNodeAddress();
117   Если (ClusterNetworkDriverHelper->RegisterClusterEventsBinaryClient(ClusterId, NodeAddress, NodePort))
119     Записывает в ListenClusterId значение ClusterId
120     Записывает в ListenClusterNodesNum значение FCString::Atoi(ClusterNodesNumString)
122     Вызывает UE_LOGF(LogDisplayClusterNetDriver, Verbose, "Registered primary node for cluster [%u] node [%ls:%u]", ClusterId, *NodeAddress, NodePort)
126 Возвращает Super::InitListen(InNotify, ListenURL, bReuseAddressAndPort, Error)
```

<a id="sym-810796"></a>

## UDisplayClusterNetDriver::TickDispatch

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetDriver.cpp, строка 129 · function

```
void UDisplayClusterNetDriver::TickDispatch(float DeltaTime)
```

AST · строки 129–174

```
131 Вызывает Super::TickDispatch(DeltaTime)
134 Если (!IsServer())
136   Завершает вызов без значения
140 Если (!bClusterHasConnected)
142   Вызывает UE_LOGF(LogDisplayClusterNetDriver, VeryVerbose, "Primary Node connections = [%u]", PrimaryNodeConnections.Num())
144   Если (World->GetNetMode() == NM_ListenServer && (ListenClusterNodesNum == NodeConnections.Num() + 1))
146     Записывает в bClusterHasConnected значение NotifyClusterAsReadyForSync(ListenClusterId)
149   Перебор — for (UDisplayClusterNetConnection* PrimaryNodeConnectionIt : PrimaryNodeConnections)
151     Объявляет — TArray<UDisplayClusterNetConnection*>* ClusterNodeConnectionsFound = ClusterConnections.Find(PrimaryNodeConnectionIt->ClusterId);
153     Если (ClusterNodeConnectionsFound == nullptr)
155       Переходит к следующей итерации — continue;
158     Объявляет — TArray<UDisplayClusterNetConnection*>& ClusterNodeConnections = *ClusterNodeConnectionsFound;
160     Если (PrimaryNodeConnectionIt->ClusterNodesNum != ClusterNodeConnections.Num())
162       Вызывает UE_LOGF(LogDisplayClusterNetDriver, VeryVerbose, "PrimaryNodeConnectionIt->ClusterNodesNum = [%u], ClusterNodeConnections.Num() = [%u]", PrimaryNodeConnectionIt->ClusterNodesNum, ClusterNodeConnections.Num())
163       Переходит к следующей итерации — continue;
166     Если (ClusterNetworkDriverHelper->RegisterClusterEventsBinaryClient(PrimaryNodeConnectionIt->ClusterId, PrimaryNodeConnectionIt->NodeAddress, PrimaryNodeConnectionIt->NodePort))
168       Вызывает UE_LOGF(LogDisplayClusterNetDriver, VeryVerbose, "Registered primary node for cluster [%u] node [%ls]", PrimaryNodeConnectionIt->ClusterId, *PrimaryNodeConnectionIt->NodeName)
171     Записывает в bClusterHasConnected значение NotifyClusterAsReadyForSync(PrimaryNodeConnectionIt->ClusterId)
```

<a id="sym-810797"></a>

## UDisplayClusterNetDriver::AddNodeConnection

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetDriver.cpp, строка 176 · function

```
void UDisplayClusterNetDriver::AddNodeConnection(UDisplayClusterNetConnection * NetConnection)
```

AST · строки 176–187

```
178 Вызывает NodeConnections.Add(NetConnection)
180 Если (NetConnection->bNodeIsPrimary)
182   Вызывает PrimaryNodeConnections.Add(NetConnection)
185 Объявляет — TArray<UDisplayClusterNetConnection*>& Connections = ClusterConnections.FindOrAdd(NetConnection->ClusterId);
186 Вызывает Connections.Add(NetConnection)
```

<a id="sym-810798"></a>

## UDisplayClusterNetDriver::RemoveNodeConnection

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetDriver.cpp, строка 189 · function

```
void UDisplayClusterNetDriver::RemoveNodeConnection(UDisplayClusterNetConnection * NetConnection)
```

AST · строки 189–220

```
191 Если (NetConnection->bNodeIsPrimary)
193   Если (ClusterNetworkDriverHelper->RemoveClusterEventsBinaryClient(NetConnection->ClusterId))
195     Вызывает UE_LOGF(LogDisplayClusterNetDriver, VeryVerbose, "Removed primary node for cluster [%u] node [%ls]", NetConnection->ClusterId, *NetConnection->NodeName)
198   Вызывает PrimaryNodeConnections.Remove(NetConnection)
202 Объявляет — TArray<UDisplayClusterNetConnection*>* Connections = ClusterConnections.Find(NetConnection->ClusterId);
204 Если (Connections != nullptr)
206   Перебор — for (UDisplayClusterNetConnection* NodeConnectionIt : *Connections)
208     Вызывает SyncConnections.Remove(NodeConnectionIt)
209     Вызывает NodeConnections.Remove(NodeConnectionIt)
211   Вызывает Connections->Remove(NetConnection)
215 Если (SyncConnections.IsEmpty())
217   Вызывает OutPacketsQueues.Reset()
218   Записывает в bClusterHasConnected значение false
```

<a id="sym-810799"></a>

## UDisplayClusterNetDriver::HandleEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetDriver.cpp, строка 222 · function

```
void UDisplayClusterNetDriver::HandleEvent(FDisplayClusterClusterEventBinary const & InEvent)
```

AST · строки 222–296

```
224 Если ((InEvent.EventId != NodeSyncEvent) && (InEvent.EventId != PacketSyncEvent))
226   Завершает вызов без значения
229 Если (ServerConnection == nullptr)
231   Завершает вызов без значения
235 Объявляет — UDisplayClusterNetConnection* ClusterServerConnection = Cast<UDisplayClusterNetConnection>(ServerConnection.Get());
237 Если (ClusterServerConnection == nullptr)
239   Вызывает UE_LOGF(LogDisplayClusterNetDriver, Error, "HandleEvent: Can't cast NetConnection to DriverClusterNetConnection")
240   Завершает вызов без значения
243 Если (InEvent.EventId == NodeSyncEvent)
245   Вызывает UE_LOGF(LogDisplayClusterNetDriver, VeryVerbose, "[StartSynchronousMode] command received")
248   Записывает в ClusterServerConnection->bSynchronousMode значение true
249   Записывает в ClusterServerConnection->ClientId значение TextKeyUtil::HashString(ClusterServerConnection->Challenge)
251   Объявляет — UDisplayClusterGameEngine* ClusterGameEngine = Cast<UDisplayClusterGameEngine>(GEngine);
253   Если (ClusterGameEngine != nullptr)
255     Вызывает ClusterGameEngine->ResetForcedIdleMode()
257   Иначе
259     Вызывает UE_LOGF(LogDisplayClusterNetDriver, Error, "Can't reset internal idle mode, GEngine is not UDisplayClusterGameEngine instance")
262   Вызывает UE_LOGF(LogDisplayClusterNetDriver, VeryVerbose, "Client node self-introducing: %u", ClusterServerConnection->ClientId)
265 Если (InEvent.EventId == PacketSyncEvent)
268   Объявляет — const uint8* RawData = InEvent.EventData.GetData();
273   Объявляет — int ReadOffset = 0;
274   Цикл с условием — while (ReadOffset < InEvent.EventData.Num())
276     Объявляет — uint32 CommandClientId = 0;
277     Объявляет — int32 CommandPacketId = 0;
279     Вызывает FMemory::Memcpy(&CommandClientId, RawData + ReadOffset, sizeof(CommandClientId))
281     Если (CommandClientId == ClusterServerConnection->ClientId)
284       Вызывает FMemory::Memcpy(&CommandPacketId, RawData + ReadOffset + sizeof(CommandClientId), sizeof(CommandPacketId))
286       Вызывает UE_LOGF(LogDisplayClusterNetDriver, Verbose, "[ProcessPacket %i] command received", CommandPacketId)
288       Вызывает ClusterServerConnection->ProcessPacket(CommandPacketId)
290       Выходит из ближайшего цикла или switch — break;
293     Обновляет ReadOffset операцией += с sizeof(CommandClientId) + sizeof(CommandPacketId)
```

<a id="sym-810800"></a>

## UDisplayClusterNetDriver::TickFlush

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetDriver.cpp, строка 298 · function

```
void UDisplayClusterNetDriver::TickFlush(float DeltaSeconds)
```

AST · строки 298–464

```
300 Если (IsServer())
302   Объявляет — int32 ClusterNumNodes = -1;
304   Перебор — for (UDisplayClusterNetConnection* SyncConnectionIt : SyncConnections)
306     Записывает в ClusterNumNodes значение SyncConnectionIt->ClusterNodesNum
309   Если (World->GetNetMode() == NM_ListenServer)
311     Записывает в bSkipServerReplicateActors значение (SyncConnections.Num() != ClusterNumNodes - 1)
313   Иначе
315     Записывает в bSkipServerReplicateActors значение (SyncConnections.Num() != ClusterNumNodes)
318   Вызывает UE_LOGF(LogDisplayClusterNetDriver, VeryVerbose, "bSkipServerReplicateActors %u; ClusterNumNodes: %d, SyncConnections.Num(): %d", bSkipServerReplicateActors, ClusterNumNodes, SyncConnections.Num())
322 Вызывает Super::TickFlush(DeltaSeconds)
325 Если (!IsServer() || SyncConnections.IsEmpty())
328   Завершает вызов без значения
331 Если (World->GetNetMode() == NM_ListenServer)
333   Объявляет — IDisplayClusterConfigManager* ConfigMgr = IDisplayCluster::Get().GetConfigMgr();
335   Если (ConfigMgr != nullptr)
337     Объявляет — const UDisplayClusterConfigurationData* ConfigData = ConfigMgr->GetConfig();
339     Если (ConfigData == nullptr)
341       Завершает вызов без значения
344     Если (SyncConnections.Num() < static_cast<int32>(ConfigData->GetNumberOfClusterNodes() - 1))
346       Завершает вызов без значения
352 Объявляет — bool bCanFormSlice = true;
354 Перебор — for (UDisplayClusterNetConnection* SyncConnectionIt : SyncConnections)
356   Объявляет — const int32 ConnectionUniqueId = SyncConnectionIt->GetUniqueID();
357   Объявляет — const int32 LastOutPacketId = SyncConnectionIt->LastOut.PacketId;
359   Объявляет — TDeque<int32>& ChannelPacketQueue = OutPacketsQueues.FindOrAdd(ConnectionUniqueId);
361   Если (!ChannelPacketQueue.IsEmpty())
363     Если (ChannelPacketQueue.Last() == LastOutPacketId)
365       Записывает в bCanFormSlice значение false
366       Выходит из ближайшего цикла или switch — break;
371 Записывает в bLastBunchWasAcked значение true
373 Перебор — for (UDisplayClusterNetConnection* SyncConnectionIt : SyncConnections)
375   Объявляет — const int32 LastOutPacketId = SyncConnectionIt->LastOut.PacketId;
378   Обновляет bLastBunchWasAcked операцией &= с (LastOutPacketId - SyncConnectionIt->OutAckPacketId <= 1)
381 Объявляет — int32 NumPacketsInQueue = 0;
383 Если (bCanFormSlice)
386   Перебор — for (UDisplayClusterNetConnection* SyncConnectionIt : SyncConnections)
388     Объявляет — const int32 ConnectionUniqueId = SyncConnectionIt->GetUniqueID();
389     Объявляет — const int32 LastOutPacketId = SyncConnectionIt->LastOut.PacketId;
392     Объявляет — TDeque<int32>& ChannelPacketQueue = OutPacketsQueues.FindOrAdd(ConnectionUniqueId);
393     Вызывает ChannelPacketQueue.PushLast(LastOutPacketId)
396     Записывает в NumPacketsInQueue значение ChannelPacketQueue.Num()
398     Вызывает UE_LOGF(LogDisplayClusterNetDriver, VeryVerbose, "Client %u; Packet %i sent, %i acked", ConnectionUniqueId, LastOutPacketId, SyncConnectionIt->OutAckPacketId)
404 Объявляет — int32 PacketIdx = INDEX_NONE;
406 Объявляет — bool bPacketsReadyForSync = false;
408 Цикл — for (PacketIdx = NumPacketsInQueue - 1; PacketIdx >= 0; PacketIdx--)
410   Если (bPacketsReadyForSync)
412     Выходит из ближайшего цикла или switch — break;
415   Вызывает ReadyOutPackets.Reset()
417   Перебор — for (UDisplayClusterNetConnection* SyncConnectionIt : SyncConnections)
419     Объявляет — int32 CurrentConnectionId = SyncConnectionIt->GetUniqueID();
420     Объявляет — int32 CurrentPacketId = OutPacketsQueues[CurrentConnectionId][PacketIdx];
422     Если ((CurrentPacketId > 0) && (CurrentPacketId <= SyncConnectionIt->OutAckPacketId))
424       Вызывает ReadyOutPackets.Add(CurrentConnectionId, CurrentPacketId)
428   Записывает в bPacketsReadyForSync значение (ReadyOutPackets.Num() == SyncConnections.Num())
432 Если (bPacketsReadyForSync)
434   Вызывает PacketsParams.Reset()
436   Перебор — for (UDisplayClusterNetConnection* SyncConnection : SyncConnections)
438     Объявляет — int32 UniqueID = SyncConnection->GetUniqueID();
439     Объявляет — int32 ReadyForProcessingPacket = ReadyOutPackets[UniqueID];
442     Вызывает PacketsParams.Add(SyncConnection->ClientId, ReadyForProcessingPacket)
445     Объявляет — TDeque<int32>& ConnectionPacketQueue = OutPacketsQueues[UniqueID];
446     Если (!ConnectionPacketQueue.IsEmpty())
448       Цикл — for (int32 ConnectionPacketIndex = 0; ConnectionPacketIndex <= PacketIdx; ConnectionPacketIndex++)
450         Вызывает ConnectionPacketQueue.PopFirst()
454     Вызывает UE_LOGF(LogDisplayClusterNetDriver, VeryVerbose, "Client %u; [ProcessPacket %i] command sent", SyncConnection->ClientId, ReadyForProcessingPacket)
458   Объявляет — FDisplayClusterClusterEventBinary NetworkDriverSyncEvent;
459   Вызывает GenerateClusterCommandsEvent(NetworkDriverSyncEvent, PacketSyncEvent, PacketsParams)
462   Вызывает ClusterNetworkDriverHelper->SendCommandToAllClusters(NetworkDriverSyncEvent)
```

<a id="sym-810801"></a>

## UDisplayClusterNetDriver::PreListUpdate

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetDriver.cpp, строка 467 · function

```
void UDisplayClusterNetDriver::PreListUpdate(ConsiderListUpdateParams const & UpdateParams,int & OutUpdated,const TArray<FNetworkObjectInfo * > & ConsiderList)
```

AST · строки 467–550

```
469 Записывает в bConnectionViewersAreReady значение false
471 Если (!bLastBunchWasAcked || NodeConnections.IsEmpty())
473   Завершает вызов без значения
476 Объявляет — const float DeltaSeconds = UpdateParams.DeltaSeconds;
477 Объявляет — const bool bCPUSaturated = UpdateParams.bCPUSaturated;
478 Объявляет — UNetConnection* Connection = UpdateParams.Connection;
480 Записывает в ClusterReplicationState значение FDisplayClusterReplicationState()
481 Вызывает PivotNodeConnectionViewers.Reset()
483 Объявляет — UDisplayClusterNetConnection* PivotNodeConnection = nullptr;
486 Перебор — for (UDisplayClusterNetConnection* PrimaryNodeConnection : PrimaryNodeConnections)
488   Если (PrimaryNodeConnection->ViewTarget == nullptr)
490     Переходит к следующей итерации — continue;
493   Записывает в PivotNodeConnection значение PrimaryNodeConnection
494   Выходит из ближайшего цикла или switch — break;
498 Если (World->GetNetMode() == NM_ListenServer)
500   Если (UDisplayClusterNetConnection** ClusterConnection = NodeConnections.FindArbitraryElement())
502     Записывает в PivotNodeConnection значение *ClusterConnection
506 Если (PivotNodeConnection == nullptr)
508   Завершает вызов без значения
511 Объявляет — AWorldSettings* WorldSettings = World->GetWorldSettings();
512 Объявляет — TArray<FNetViewer>& ConnectionViewers = WorldSettings->ReplicationViewers;
514 Вызывает ConnectionViewers.Reset()
516 Операция — new(ConnectionViewers)FNetViewer(PivotNodeConnection, DeltaSeconds)
517 Цикл — for (int32 ViewerIndex = 0; ViewerIndex < PivotNodeConnection->Children.Num(); ViewerIndex++)
519   Если (PivotNodeConnection->Children[ViewerIndex]->ViewTarget != NULL)
521     Операция — new(ConnectionViewers)FNetViewer(PivotNodeConnection->Children[ViewerIndex], DeltaSeconds)
525 Записывает в PivotNodeConnectionViewers значение ConnectionViewers
527 Записывает в ClusterReplicationState.FinalSortedCount значение ServerReplicateActors_PrioritizeActors(PivotNodeConnection, PivotNodeConnectionViewers, ConsiderList, bCPUSaturated, ClusterReplicationState.PriorityList, ClusterReplicationState.PriorityActors)
530 Записывает в bConnectionViewersAreReady значение true
532 Перебор — for (UDisplayClusterNetConnection* ClusterConnection : SyncConnections)
534   Если (ClusterConnection->ViewTarget == nullptr)
536     Записывает в bConnectionViewersAreReady значение false
537     Выходит из ближайшего цикла или switch — break;
540   Перебор — for (TObjectPtr<UChannel> Channel : ClusterConnection->Channels)
542     Если (!IsValid(Channel))
544       Переходит к следующей итерации — continue;
547     Обновляет bConnectionViewersAreReady операцией &= с !(Channel->bPausedUntilReliableACK && (Channel->NumOutRec > 0))
```

<a id="sym-810802"></a>

## UDisplayClusterNetDriver::PostListUpdate

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetDriver.cpp, строка 552 · function

```
void UDisplayClusterNetDriver::PostListUpdate(ConsiderListUpdateParams const & UpdateParams,int & OutUpdated,const TArray<FNetworkObjectInfo * > & ConsiderList)
```

AST · строки 552–604

```
555 Если (!bConnectionViewersAreReady)
557   Завершает вызов без значения
560 Перебор — for (UDisplayClusterNetConnection* DisplayClusterConnection : NodeConnections)
562   Если (!DisplayClusterConnection->bIsClusterConnection || DisplayClusterConnection->ViewTarget == nullptr)
564     Переходит к следующей итерации — continue;
567   Цикл — for (int j = 0; j < ClusterReplicationState.FinalSortedCount; j++)
569     Если (ClusterReplicationState.PriorityList[j].ActorInfo == nullptr)
571       Переходит к следующей итерации — continue;
574     Записывает в ClusterReplicationState.PriorityList[j].Channel значение DisplayClusterConnection->FindActorChannelRef(ClusterReplicationState.PriorityList[j].ActorInfo->WeakActor)
577   Объявляет — const int32* FoundLastProcessedActors = ClusterReplicationState.LastProcessedActors.Find(DisplayClusterConnection->GetUniqueID());
579   Если (FoundLastProcessedActors == nullptr)
581     Переходит к следующей итерации — continue;
584   Объявляет — const int32 LastProcessedActors = *FoundLastProcessedActors;
586   Если (LastProcessedActors < ClusterReplicationState.MaxLastProcessedActor && ClusterReplicationState.MaxLastProcessedActor > 0)
589     Объявляет — const int32 ActorStartIndex = FMath::Clamp<int32>(LastProcessedActors, 0, ClusterReplicationState.FinalSortedCount - 1);
590     Объявляет — const int32 ActorsToProcess = FMath::Min(ClusterReplicationState.MaxLastProcessedActor - ActorStartIndex, ClusterReplicationState.FinalSortedCount - ActorStartIndex);
592     Объявляет — constexpr bool bForceUpdate = true;
593     Записывает в OutUpdated значение 0
595     Объявляет — TInterval<int32> ActorsIndexRange(ActorStartIndex, ActorsToProcess);
596     Вызывает ServerReplicateActors_ProcessPrioritizedActorsRange(DisplayClusterConnection, PivotNodeConnectionViewers, ClusterReplicationState.PriorityActors, ActorsIndexRange, OutUpdated, bForceUpdate)
600   Объявляет — const int32 StartMarkedActor = ClusterReplicationState.MaxLastProcessedActor > 0 ? ClusterReplicationState.MaxLastProcessedActor + 1 : 0;
602   Вызывает ServerReplicateActors_MarkRelevantActors(DisplayClusterConnection, PivotNodeConnectionViewers, StartMarkedActor, ClusterReplicationState.FinalSortedCount, ClusterReplicationState.PriorityActors)
```

<a id="sym-810803"></a>

## UDisplayClusterNetDriver::ListUpdate

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetDriver.cpp, строка 606 · function

```
void UDisplayClusterNetDriver::ListUpdate(ConsiderListUpdateParams const & UpdateParams,int & OutUpdated,const TArray<FNetworkObjectInfo * > & ConsiderList)
```

AST · строки 606–660

```
608 Объявляет — UDisplayClusterNetConnection* DisplayClusterConnection = Cast<UDisplayClusterNetConnection>(UpdateParams.Connection);
609 Вызывает check(DisplayClusterConnection)
611 Объявляет — const float DeltaSeconds = UpdateParams.DeltaSeconds;
612 Объявляет — const bool bCPUSaturated = UpdateParams.bCPUSaturated;
613 Объявляет — UNetConnection* Connection = UpdateParams.Connection;
616 Если (!DisplayClusterConnection->bIsClusterConnection)
618   Объявляет — AWorldSettings* WorldSettings = World->GetWorldSettings();
619   Объявляет — TArray<FNetViewer>& ConnectionViewers = WorldSettings->ReplicationViewers;
621   Объявляет — FActorPriority* PriorityList = nullptr;
622   Объявляет — FActorPriority** PriorityActors = nullptr;
625   Объявляет — const int32 FinalSortedCount = ServerReplicateActors_PrioritizeActors(Connection, ConnectionViewers, ConsiderList, bCPUSaturated, PriorityList, PriorityActors);
628   Объявляет — TInterval<int32> ActorsIndexRange(0, FinalSortedCount);
629   Объявляет — const int32 LastProcessedActor = ServerReplicateActors_ProcessPrioritizedActorsRange(Connection, ConnectionViewers, PriorityActors, ActorsIndexRange, OutUpdated);
631   Вызывает ServerReplicateActors_MarkRelevantActors(Connection, ConnectionViewers, LastProcessedActor, FinalSortedCount, PriorityActors)
634 Если (DisplayClusterConnection->bIsClusterConnection && bConnectionViewersAreReady)
637   Цикл — for (int j = 0; j < ClusterReplicationState.FinalSortedCount; j++)
639     Если (ClusterReplicationState.PriorityList[j].ActorInfo == nullptr)
641       Переходит к следующей итерации — continue;
644     Записывает в ClusterReplicationState.PriorityList[j].Channel значение Connection->FindActorChannelRef(ClusterReplicationState.PriorityList[j].ActorInfo->WeakActor)
649   Объявляет — TInterval<int32> ActorsIndexRange(0, ClusterReplicationState.FinalSortedCount);
651   Записывает в OutUpdated значение 0
652   Объявляет — int32 LastProcessedActor = ServerReplicateActors_ProcessPrioritizedActorsRange(Connection, PivotNodeConnectionViewers, ClusterReplicationState.PriorityActors, ActorsIndexRange, OutUpdated);
657   Вызывает ClusterReplicationState.LastProcessedActors.Add(Connection->GetUniqueID(), OutUpdated)
658   Записывает в ClusterReplicationState.MaxLastProcessedActor значение FMath::Max<int32>(ClusterReplicationState.MaxLastProcessedActor, OutUpdated)
```

<a id="sym-810804"></a>

## UDisplayClusterNetDriver::NotifyClusterAsReadyForSync

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetDriver.cpp, строка 664 · function

```
bool UDisplayClusterNetDriver::NotifyClusterAsReadyForSync(int32 ClusterId)
```

AST · строки 664–689

```
667 Объявляет — FDisplayClusterClusterEventBinary NetworkDriverSyncEvent;
668 Вызывает GenerateClusterCommandsEvent(NetworkDriverSyncEvent, NodeSyncEvent)
671 Объявляет — const bool bEventWasSent = ClusterNetworkDriverHelper->SendCommandToCluster(ClusterId, NetworkDriverSyncEvent);
674 Если (bEventWasSent)
677   Перебор — for (UDisplayClusterNetConnection* ClusterNodeConnectionIt : NodeConnections)
679     Записывает в ClusterNodeConnectionIt->bSynchronousMode значение true
680     Вызывает SyncConnections.Add(ClusterNodeConnectionIt)
683   Вызывает UE_LOGF(LogDisplayClusterNetDriver, VeryVerbose, "Setting synchronous mode in cluster [%u]", ClusterId)
685   Возвращает true
688 Возвращает false
```

<a id="sym-810805"></a>

## UDisplayClusterNetDriver::GenerateClusterCommandsEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetDriver.cpp, строка 691 · function

```
void UDisplayClusterNetDriver::GenerateClusterCommandsEvent(FDisplayClusterClusterEventBinary & NetworkDriverSyncEvent,int32 EventId)
```

AST · строки 691–696

```
694 Записывает в NetworkDriverSyncEvent.EventId значение EventId
695 Записывает в NetworkDriverSyncEvent.bIsSystemEvent значение false
```

<a id="sym-810806"></a>

## UDisplayClusterNetDriver::GenerateClusterCommandsEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetDriver.cpp, строка 698 · function

```
void UDisplayClusterNetDriver::GenerateClusterCommandsEvent(FDisplayClusterClusterEventBinary & NetworkDriverSyncEvent,int32 EventId,const TMap<uint32,int32> & Parameters)
```

AST · строки 698–721

```
701 Вызывает GenerateClusterCommandsEvent(NetworkDriverSyncEvent, EventId)
703 Объявляет — const int KeySize = sizeof(uint32);
704 Объявляет — const int ValueSize = sizeof(int32);
705 Объявляет — const int RecordSize = KeySize + ValueSize;
707 Вызывает ClusterEventData.SetNumUninitialized(Parameters.Num() * RecordSize, EAllowShrinking::Yes)
709 Объявляет — uint8* RawData = ClusterEventData.GetData();
711 Объявляет — int32 WriteOffset = 0;
712 Перебор — for (const TPair<uint32, int32>& Pair : Parameters)
714   Вызывает FMemory::Memcpy(RawData + WriteOffset, (uint8*)(&Pair.Key), KeySize)
715   Вызывает FMemory::Memcpy(RawData + WriteOffset + KeySize, (uint8*)(&Pair.Value), ValueSize)
717   Обновляет WriteOffset операцией += с RecordSize
720 Записывает в NetworkDriverSyncEvent.EventData значение ClusterEventData
```

<a id="sym-810807"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetDriverLog.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterNetDriver)
```

[Одноимённые определения макроса](macros.md#macro-422)

Комментарий исходника

```
Module-wide log categories
```

<a id="sym-810808"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Private/DisplayClusterNetDriverLog.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterNetDriver,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Module-wide log categories
```

<a id="sym-810809"></a>

## UDisplayClusterNetConnection::ReceivedPacket

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Public/DisplayClusterNetConnection.h, строка 24 · prototype

```
void UDisplayClusterNetConnection::ReceivedPacket(FBitReader & Reader,bool bIsReinjectedPacket=false,bool bDispatchPacket=true)
```

[Разбор связанной реализации](symbols-0811.md#sym-810791)

Комментарий исходника

```
~ Begin UIpConnection Interface
```

<a id="sym-810810"></a>

## UDisplayClusterNetConnection::SetClientLoginState

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Public/DisplayClusterNetConnection.h, строка 25 · prototype

```
void UDisplayClusterNetConnection::SetClientLoginState(const EClientLoginState::Type NewState)
```

[Разбор связанной реализации](symbols-0811.md#sym-810790)

<a id="sym-810811"></a>

## UDisplayClusterNetConnection::ProcessPacket

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Public/DisplayClusterNetConnection.h, строка 59 · prototype

```
void UDisplayClusterNetConnection::ProcessPacket(int32 PacketId)
```

[Разбор связанной реализации](symbols-0811.md#sym-810792)

Комментарий исходника

```
Process accumulated packets in the packet queue until PacketId
 @param PacketId identified of packet
```

<a id="sym-810812"></a>

## UDisplayClusterNetDriver::~UDisplayClusterNetDriver

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Public/DisplayClusterNetDriver.h, строка 54 · prototype

```
UDisplayClusterNetDriver::~UDisplayClusterNetDriver()
```

[Разбор связанной реализации](symbols-0811.md#sym-810794)

<a id="sym-810813"></a>

## UDisplayClusterNetDriver::InitListen

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Public/DisplayClusterNetDriver.h, строка 57 · prototype

```
bool UDisplayClusterNetDriver::InitListen(FNetworkNotify * InNotify,FURL & ListenURL,bool bReuseAddressAndPort,FString & Error)
```

[Разбор связанной реализации](symbols-0811.md#sym-810795)

Комментарий исходника

```
~ Begin UIpNetDriver Interface
```

<a id="sym-810814"></a>

## UDisplayClusterNetDriver::TickDispatch

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Public/DisplayClusterNetDriver.h, строка 58 · prototype

```
void UDisplayClusterNetDriver::TickDispatch(float DeltaTime)
```

[Разбор связанной реализации](symbols-0811.md#sym-810796)

<a id="sym-810815"></a>

## UDisplayClusterNetDriver::TickFlush

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Public/DisplayClusterNetDriver.h, строка 59 · prototype

```
void UDisplayClusterNetDriver::TickFlush(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0811.md#sym-810800)

<a id="sym-810816"></a>

## UDisplayClusterNetDriver::HandleEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Public/DisplayClusterNetDriver.h, строка 66 · prototype

```
void UDisplayClusterNetDriver::HandleEvent(FDisplayClusterClusterEventBinary const & InEvent)
```

[Разбор связанной реализации](symbols-0811.md#sym-810799)

Комментарий исходника

```
Performs Cluster Event handling: sync mode start and packet processing on client side

@param Binary event to handle
```

<a id="sym-810817"></a>

## UDisplayClusterNetDriver::AddNodeConnection

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Public/DisplayClusterNetDriver.h, строка 72 · prototype

```
void UDisplayClusterNetDriver::AddNodeConnection(UDisplayClusterNetConnection * NetConnection)
```

[Разбор связанной реализации](symbols-0811.md#sym-810797)

Комментарий исходника

```
Adds connection to nDisplay connection TSet 

@param NetConnection connection to add
```

<a id="sym-810818"></a>

## UDisplayClusterNetDriver::RemoveNodeConnection

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Public/DisplayClusterNetDriver.h, строка 78 · prototype

```
void UDisplayClusterNetDriver::RemoveNodeConnection(UDisplayClusterNetConnection * NetConnection)
```

[Разбор связанной реализации](symbols-0811.md#sym-810798)

Комментарий исходника

```
Removes connection from nDisplay connection TSet and from synchronized connections 

@param NetConnection connection to remove
```

<a id="sym-810819"></a>

## UDisplayClusterNetDriver::PreListUpdate

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Public/DisplayClusterNetDriver.h, строка 140 · prototype

```
void UDisplayClusterNetDriver::PreListUpdate(ConsiderListUpdateParams const & UpdateParams,int & OutUpdated,const TArray<FNetworkObjectInfo * > & ConsiderList)
```

[Разбор связанной реализации](symbols-0811.md#sym-810801)

<a id="sym-810820"></a>

## UDisplayClusterNetDriver::PostListUpdate

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Public/DisplayClusterNetDriver.h, строка 141 · prototype

```
void UDisplayClusterNetDriver::PostListUpdate(ConsiderListUpdateParams const & UpdateParams,int & OutUpdated,const TArray<FNetworkObjectInfo * > & ConsiderList)
```

[Разбор связанной реализации](symbols-0811.md#sym-810802)

<a id="sym-810821"></a>

## UDisplayClusterNetDriver::ListUpdate

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Public/DisplayClusterNetDriver.h, строка 142 · prototype

```
void UDisplayClusterNetDriver::ListUpdate(ConsiderListUpdateParams const & UpdateParams,int & OutUpdated,const TArray<FNetworkObjectInfo * > & ConsiderList)
```

[Разбор связанной реализации](symbols-0811.md#sym-810803)

<a id="sym-810822"></a>

## UDisplayClusterNetDriver::NotifyClusterAsReadyForSync

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Public/DisplayClusterNetDriver.h, строка 146 · prototype

```
bool UDisplayClusterNetDriver::NotifyClusterAsReadyForSync(int32 ClusterId)
```

[Разбор связанной реализации](symbols-0811.md#sym-810804)

Комментарий исходника

```
Helper functions used by server side to notify cluster via cluster event that it is are ready for sync
```

<a id="sym-810823"></a>

## UDisplayClusterNetDriver::GenerateClusterCommandsEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Public/DisplayClusterNetDriver.h, строка 149 · prototype

```
void UDisplayClusterNetDriver::GenerateClusterCommandsEvent(FDisplayClusterClusterEventBinary & NetworkDriverSyncEvent,int32 EventId)
```

[Разбор связанной реализации](symbols-0811.md#sym-810805)

Комментарий исходника

```
Helper functions for parameters serialization into binary event data
```

<a id="sym-810824"></a>

## UDisplayClusterNetDriver::GenerateClusterCommandsEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/Public/DisplayClusterNetDriver.h, строка 150 · prototype

```
void UDisplayClusterNetDriver::GenerateClusterCommandsEvent(FDisplayClusterClusterEventBinary & NetworkDriverSyncEvent,int32 EventId,const TMap<uint32,int32> & Parameters)
```

[Разбор связанной реализации](symbols-0811.md#sym-810806)

<a id="sym-810825"></a>

## FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::FSphericalCoordinates

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 36 · function

```
FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::FSphericalCoordinates(const FVector & CartesianPosition)
```

Границы Ctags · строки 36–50

```
38 Записывает в Radius значение CartesianPosition.Size()
40 Если (Radius > UE_SMALL_NUMBER)
42   Записывает в Inclination значение FMath::Acos(CartesianPosition.Z / Radius)
44 Иначе
46   Записывает в Inclination значение 0
49 Записывает в Azimuth значение FMath::Atan2(CartesianPosition.Y, CartesianPosition.X)
```

<a id="sym-810826"></a>

## FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::FSphericalCoordinates

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 52 · function

```
FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::FSphericalCoordinates()
```

Границы Ctags · строки 52–58

```
56 Пустое тело функции.
```

<a id="sym-810827"></a>

## FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::AsCartesian

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 60 · function

```
FVector FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::AsCartesian() const
```

Границы Ctags · строки 60–73

```
62 Объявляет — const double SinAzimuth = FMath::Sin(Azimuth);
63 Объявляет — const double CosAzimuth = FMath::Cos(Azimuth);
65 Объявляет — const double SinInclination = FMath::Sin(Inclination);
66 Объявляет — const double CosInclination = FMath::Cos(Inclination);
68 Возвращает FVector( Radius * CosAzimuth * SinInclination, Radius * SinAzimuth * SinInclination, Radius * CosInclination )
```

<a id="sym-810828"></a>

## FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::operator +

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 76 · function

```
FDisplayClusterLightCardEditorHelper::FSphericalCoordinates FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::operator +(FSphericalCoordinates const & Other) const
```

Границы Ctags · строки 76–85

```
78 Объявляет — FSphericalCoordinates Result;
80 Записывает в Result.Radius значение Radius + Other.Radius
81 Записывает в Result.Inclination значение Inclination + Other.Inclination
82 Записывает в Result.Azimuth значение Azimuth + Other.Azimuth
84 Возвращает Result
```

<a id="sym-810829"></a>

## FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::operator -

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 88 · function

```
FDisplayClusterLightCardEditorHelper::FSphericalCoordinates FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::operator -(FSphericalCoordinates const & Other) const
```

Границы Ctags · строки 88–97

```
90 Объявляет — FSphericalCoordinates Result;
92 Записывает в Result.Radius значение Radius - Other.Radius
93 Записывает в Result.Inclination значение Inclination - Other.Inclination
94 Записывает в Result.Azimuth значение Azimuth - Other.Azimuth
96 Возвращает Result
```

<a id="sym-810830"></a>

## FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::Conform

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 99 · function

```
void FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::Conform()
```

Границы Ctags · строки 99–145

```
101 Если (Radius < 0)
103   Записывает в Radius значение -Radius
104   Обновляет Inclination операцией += с PI
107 Если (Inclination < 0 || Inclination > PI)
110   Записывает в Inclination значение FMath::Fmod(Inclination, 2 * PI)
113   Если (Inclination < 0)
115     Обновляет Inclination операцией += с 2 * PI
119   Если (Inclination > PI)
121     Записывает в Inclination значение 2 * PI - Inclination
122     Обновляет Azimuth операцией += с PI
126 Если (Azimuth < -PI || Azimuth > PI)
129   Записывает в Azimuth значение FMath::Fmod(Azimuth, 2 * PI)
132   Если (Azimuth > PI)
134     Обновляет Azimuth операцией -= с 2 * PI
136   Иначе
136     Если (Azimuth < -PI)
138       Обновляет Azimuth операцией += с 2 * PI
142 Вызывает checkSlow(Radius >= 0)
143 Вызывает checkSlow(Inclination >= 0 && Inclination <= PI)
144 Вызывает checkSlow(Azimuth >= -PI && Azimuth <= PI)
```

<a id="sym-810831"></a>

## FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::GetConformed

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 148 · function

```
FDisplayClusterLightCardEditorHelper::FSphericalCoordinates FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::GetConformed() const
```

Границы Ctags · строки 148–153

```
150 Объявляет — FSphericalCoordinates Result = *this;
151 Вызывает Result.Conform()
152 Возвращает Result
```

<a id="sym-810832"></a>

## FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::IsPointingAtPole

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 155 · function

```
bool FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::IsPointingAtPole(double Margin) const
```

Границы Ctags · строки 155–161

```
157 Объявляет — FSphericalCoordinates CoordsConformed = GetConformed();
159 Возвращает FMath::IsNearlyZero(CoordsConformed.Inclination, Margin) || FMath::IsNearlyEqual(CoordsConformed.Inclination, PI, Margin)
```

<a id="sym-810833"></a>

## FDisplayClusterLightCardEditorHelper::FDisplayClusterLightCardEditorHelper

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 167 · function

```
FDisplayClusterLightCardEditorHelper::FDisplayClusterLightCardEditorHelper()
```

AST · строки 167–171

```
168 Инициализирует — : FDisplayClusterLightCardEditorHelper(IDisplayClusterScenePreview::Get().CreateRenderer())
170 Записывает в bCreatedRenderer значение true
```

<a id="sym-810834"></a>

## FDisplayClusterLightCardEditorHelper::FDisplayClusterLightCardEditorHelper

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 173 · function

```
FDisplayClusterLightCardEditorHelper::FDisplayClusterLightCardEditorHelper(int32 RendererId)
```

AST · строки 173–176

```
174 Инициализирует — : RendererId(RendererId), bCreatedRenderer(false)
175 Пустое тело функции.
```

<a id="sym-810835"></a>

## FDisplayClusterLightCardEditorHelper::~FDisplayClusterLightCardEditorHelper

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 178 · function

```
FDisplayClusterLightCardEditorHelper::~FDisplayClusterLightCardEditorHelper()
```

AST · строки 178–198

```
180 Если (bCreatedRenderer)
182   Вызывает IDisplayClusterScenePreview::Get().DestroyRenderer(RendererId)
185 Вызывает FWorldDelegates::OnWorldCleanup.RemoveAll(this)
187 Ветка препроцессора — #if WITH_EDITORONLY_DATA
188   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
190   Если (ADisplayClusterRootActor* RootActor = CachedRootActor.Get())
192     Если (UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(RootActor->GetClass()))
194       Вызывает Blueprint->OnCompiled().RemoveAll(this)
```

<a id="sym-810836"></a>

## FDisplayClusterLightCardEditorHelper::SetEditorViewportClient

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 201 · function

```
void FDisplayClusterLightCardEditorHelper::SetEditorViewportClient(TWeakPtr<FEditorViewportClient> InViewportClient)
```

Выполняет присваивание ViewportClient из InViewportClient. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–204

```
203 Записывает в ViewportClient значение InViewportClient
```

<a id="sym-810837"></a>

## FDisplayClusterLightCardEditorHelper::SetProjectionMode

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 207 · function

```
void FDisplayClusterLightCardEditorHelper::SetProjectionMode(EDisplayClusterMeshProjectionType Value)
```

Выполняет присваивание ProjectionMode из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 207–210

```
209 Записывает в ProjectionMode значение Value
```

<a id="sym-810838"></a>

## FDisplayClusterLightCardEditorHelper::GetProjectionMode

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 212 · function

```
EDisplayClusterMeshProjectionType FDisplayClusterLightCardEditorHelper::GetProjectionMode() const
```

AST · строки 212–215

```
214 Возвращает ProjectionMode
```

<a id="sym-810839"></a>

## FDisplayClusterLightCardEditorHelper::SetIsOrthographic

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 217 · function

```
void FDisplayClusterLightCardEditorHelper::SetIsOrthographic(bool bValue)
```

Выполняет присваивание bIsOrthographic из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–220

```
219 Записывает в bIsOrthographic значение bValue
```

<a id="sym-810840"></a>

## FDisplayClusterLightCardEditorHelper::GetIsOrthographic

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 222 · function

```
bool FDisplayClusterLightCardEditorHelper::GetIsOrthographic() const
```

AST · строки 222–225

```
224 Возвращает bIsOrthographic
```

<a id="sym-810841"></a>

## FDisplayClusterLightCardEditorHelper::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 227 · function

```
void FDisplayClusterLightCardEditorHelper::SetRootActor(ADisplayClusterRootActor & NewRootActor)
```

AST · строки 227–252

```
229 Если (!ensureMsgf(bCreatedRenderer, TEXT("SetRootActor can't be called on an FDisplayClusterLightCardEditorHelper that was created with an existing preview renderer")))
231   Завершает вызов без значения
235 Объявляет — FDisplayClusterRootActorPropertyOverrides PropertyOverrides;
237 Записывает в PropertyOverrides.bPreviewICVFXFrustums значение false
238 Записывает в PropertyOverrides.bEnablePreviewTechvis значение false
239 Записывает в PropertyOverrides.bPreviewEnableOverlayMaterial значение false
240 Записывает в PropertyOverrides.bFreezePreviewRender значение false
242 Записывает в PropertyOverrides.bPreviewEnablePostProcess значение true
243 Записывает в PropertyOverrides.bPreviewEnable значение true
246 Записывает в PropertyOverrides.bPreviewEnableHoldoutComposite значение false
248 Записывает в PropertyOverrides.PreviewSetttingsSource значение EDisplayClusterConfigurationRootActorPreviewSettingsSource::RootActor
251 Вызывает IDisplayClusterScenePreview::Get().SetRendererRootActor(RendererId, &NewRootActor, PropertyOverrides)
```

<a id="sym-810842"></a>

## FDisplayClusterLightCardEditorHelper::SetLevelInstanceRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 254 · function

```
void FDisplayClusterLightCardEditorHelper::SetLevelInstanceRootActor(ADisplayClusterRootActor & NewRootActor)
```

AST · строки 254–257

```
256 Записывает в LevelInstanceRootActor значение &NewRootActor
```

<a id="sym-810843"></a>

## FDisplayClusterLightCardEditorHelper::GetNormalMapTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 259 · function

```
const UTexture2D * FDisplayClusterLightCardEditorHelper::GetNormalMapTexture(bool bShowNorthMap)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 259–264

```
263 Возвращает nullptr
```

<a id="sym-810844"></a>

## FDisplayClusterLightCardEditorHelper::MoveActorsToPixel

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 266 · function

```
void FDisplayClusterLightCardEditorHelper::MoveActorsToPixel(const TArray<FDisplayClusterWeakStageActorPtr> & Actors,const FIntPoint & PixelPos,const FSceneView & SceneView)
```

AST · строки 266–356

```
269 Вызывает UpdateProjectionOriginComponent()
271 Объявляет — FVector Origin;
272 Объявляет — FVector Direction;
273 Вызывает CalculateOriginAndDirectionFromPixelPosition(PixelPos, SceneView, FVector::ZeroVector, Origin, Direction)
275 Если (ProjectionMode == EDisplayClusterMeshProjectionType::UV)
278   Объявляет — FVector2D AverageUVCoords = FVector2D::ZeroVector;
279   Объявляет — int32 NumLightCards = 0;
281   Перебор — for (const FDisplayClusterWeakStageActorPtr& Actor : Actors)
283     Если (Actor.IsValid() && Actor->IsUVActor())
285       Обновляет AverageUVCoords операцией += с Actor->GetUVCoordinates()
286       Операция — ++NumLightCards
290   Обновляет AverageUVCoords операцией /= с NumLightCards
293   Объявляет — const float UVProjectionPlaneSize = ADisplayClusterLightCardActor::UVPlaneDefaultSize;
294   Объявляет — const float UVProjectionPlaneDistance = ADisplayClusterLightCardActor::UVPlaneDefaultDistance;
296   Объявляет — const FPlane UVProjectionPlane(FVector::ForwardVector * UVProjectionPlaneDistance, -FVector::ForwardVector);
297   Объявляет — const FVector PlaneIntersection = FMath::RayPlaneIntersection(FVector::ZeroVector, Direction, UVProjectionPlane);
298   Объявляет — const FVector2D DesiredUVCoords = FVector2D(PlaneIntersection.Y / UVProjectionPlaneSize + 0.5f, 0.5f - PlaneIntersection.Z / UVProjectionPlaneSize);
300   Объявляет — const FVector2D DeltaUVCoords = DesiredUVCoords - AverageUVCoords;
302   Перебор — for (const FDisplayClusterWeakStageActorPtr& Actor : Actors)
304     Если (Actor.IsValid() && Actor->IsUVActor())
306       Вызывает Actor->SetUVCoordinates(Actor->GetUVCoordinates() + DeltaUVCoords)
310 Иначе
313   Объявляет — FSphericalCoordinates AverageCoords = FSphericalCoordinates();
314   Объявляет — int32 NumActors = 0;
316   Перебор — for (const FDisplayClusterWeakStageActorPtr& Actor : Actors)
318     Если (Actor.IsValid())
320       Вызывает VerifyAndFixActorOrigin(Actor)
322       Объявляет — const FSphericalCoordinates ActorCoords = GetActorCoordinates(Actor);
324       Записывает в AverageCoords значение AverageCoords + ActorCoords
325       Операция — ++NumActors
329   Если (NumActors == 0)
331     Записывает в NumActors значение 1
334   Обновляет AverageCoords.Radius операцией /= с NumActors
335   Обновляет AverageCoords.Azimuth операцией /= с NumActors
336   Обновляет AverageCoords.Inclination операцией /= с NumActors
337   Вызывает AverageCoords.Conform()
340   Объявляет — const FVector LocalDirection = CachedRootActor->GetActorRotation().RotateVector(Direction);
341   Объявляет — const FSphericalCoordinates DesiredCoords(LocalDirection * 100.0f);
342   Объявляет — const FSphericalCoordinates DeltaCoords = DesiredCoords - AverageCoords;
345   Перебор — for (const FDisplayClusterWeakStageActorPtr& LightCard : Actors)
347     Если (LightCard.IsValid() && !LightCard->IsUVActor())
349       Объявляет — const FSphericalCoordinates LightCardCoords = GetActorCoordinates(LightCard);
350       Объявляет — const FSphericalCoordinates NewCoords = LightCardCoords + DeltaCoords;
352       Вызывает MoveActorsTo({ LightCard }, NewCoords)
```

<a id="sym-810845"></a>

## FDisplayClusterLightCardEditorHelper::MoveActorsTo

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 358 · function

```
void FDisplayClusterLightCardEditorHelper::MoveActorsTo(const TArray<FDisplayClusterWeakStageActorPtr> & Actors,const FSphericalCoordinates & SphericalCoords)
```

AST · строки 358–381

```
361 Объявляет — ADisplayClusterRootActor* RootActor = UpdateRootActor();
362 Если (!RootActor)
364   Завершает вызов без значения
367 Если (!UpdateNormalMaps())
369   Завершает вызов без значения
372 Перебор — for (const FDisplayClusterWeakStageActorPtr& Actor : Actors)
374   Если (!Actor.IsValid())
376     Переходит к следующей итерации — continue;
379   Вызывает InternalMoveActorTo(Actor, SphericalCoords, true)
```

<a id="sym-810846"></a>

## FDisplayClusterLightCardEditorHelper::DragActors

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 383 · function

```
void FDisplayClusterLightCardEditorHelper::DragActors(const TArray<FDisplayClusterWeakStageActorPtr> & Actors,const FIntPoint & PixelPos,const FSceneView & SceneView,ECoordinateSystem CoordinateSystem,const FVector & DragWidgetOffset,EAxisList::Type DragAxis,FDisplayClusterWeakStageActorPtr PrimaryActor)
```

AST · строки 383–394

```
388 Если (Actors.IsEmpty() || !UpdateNormalMaps() || !UpdateRootActor())
390   Завершает вызов без значения
393 Вызывает InternalDragActors(Actors, PixelPos, SceneView, CoordinateSystem, DragWidgetOffset, DragAxis, PrimaryActor)
```

<a id="sym-810847"></a>

## FDisplayClusterLightCardEditorHelper::DragUVActors

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 396 · function

```
void FDisplayClusterLightCardEditorHelper::DragUVActors(const TArray<FDisplayClusterWeakStageActorPtr> & Actors,const FIntPoint & PixelPos,const FSceneView & SceneView,const FVector & DragWidgetOffset,EAxisList::Type DragAxis,FDisplayClusterWeakStageActorPtr PrimaryActor)
```

AST · строки 396–432

```
400 Если (Actors.IsEmpty() || !UpdateNormalMaps() || !UpdateRootActor())
402   Завершает вызов без значения
405 Если (!PrimaryActor.IsValid())
407   Записывает в PrimaryActor значение Actors.Last()
410 Если (!PrimaryActor.IsValid() || !PrimaryActor->IsUVActor())
412   Завершает вызов без значения
415 Объявляет — const FVector2D DeltaUV = GetUVActorTranslationDelta(PixelPos, SceneView, PrimaryActor, DragAxis, DragWidgetOffset);
416 Перебор — for (const FDisplayClusterWeakStageActorPtr& Actor : Actors)
418   Если (!Actor.IsValid() || !Actor->IsUVActor())
420     Переходит к следующей итерации — continue;
423   Вызывает Actor->SetUVCoordinates(Actor->GetUVCoordinates() + DeltaUV)
425   Ветка препроцессора — #if WITH_EDITOR
426     Если (!Actor->IsProxy())
428       Вызывает PostEditChangePropertiesForMovedActor(Actor)
```

<a id="sym-810848"></a>

## FDisplayClusterLightCardEditorHelper::VerifyAndFixActorOrigin

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 434 · function

```
void FDisplayClusterLightCardEditorHelper::VerifyAndFixActorOrigin(const FDisplayClusterWeakStageActorPtr & Actor)
```

AST · строки 434–484

```
439 Объявляет — const ADisplayClusterRootActor* RootActor = UpdateRootActor();
440 Объявляет — const ADisplayClusterRootActor* OwningRootActor = (Actor->IsProxy() || !LevelInstanceRootActor.IsValid()) ? RootActor : LevelInstanceRootActor.Get();
442 Объявляет — const USceneComponent* OriginComponent = nullptr;
443 Если (OwningRootActor)
445   Записывает в OriginComponent значение Actor->IsProxy() && ProjectionOriginComponent.IsValid() ? ProjectionOriginComponent.Get() : OwningRootActor->GetCommonViewPoint()
448 Если (!OriginComponent)
450   Завершает вызов без значения
454 Объявляет — const FVector& NewActorLocation = OriginComponent ? OriginComponent->GetComponentLocation() : FVector::ZeroVector;
455 Объявляет — const FRotator& NewActorRotation = OwningRootActor ? OwningRootActor->GetActorRotation() : FRotator::ZeroRotator;
457 Объявляет — const FTransform OldOrigin = Actor->GetOrigin();
458 Вызывает Actor->SetOrigin({ NewActorRotation, NewActorLocation, FVector::One() })
460 Объявляет — const FTransform NewOrigin = Actor->GetOrigin();
461 Объявляет — bool bActorMoved = !OldOrigin.Equals(NewOrigin, 0.f);
463 Если (Actor.AsActorChecked()->IsA<ADisplayClusterLightCardActor>())
465   Объявляет — const FDisplayClusterPositionalParams OldPositionalParams = Actor->GetPositionalParams();
468   Объявляет — const FVector LightCardEndEffectorLocation = Actor->GetStageActorTransform(true).GetLocation();
469   Объявляет — const FVector ActorRelativeLocation = NewActorRotation.UnrotateVector(LightCardEndEffectorLocation);
471   Объявляет — const FSphericalCoordinates SphericalCoords(ActorRelativeLocation);
472   Вызывает SetActorCoordinates(Actor, SphericalCoords)
474   Объявляет — const FDisplayClusterPositionalParams NewPositionalParams = Actor->GetPositionalParams();
475   Записывает в bActorMoved значение bActorMoved || NewPositionalParams != OldPositionalParams
478 Ветка препроцессора — #if WITH_EDITOR
479   Если (bActorMoved)
481     Вызывает PostEditChangePropertiesForMovedActor(Actor)
```

<a id="sym-810849"></a>

## FDisplayClusterLightCardEditorHelper::CalculateNormalAndPositionInDirection

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 486 · function

```
bool FDisplayClusterLightCardEditorHelper::CalculateNormalAndPositionInDirection(const FVector & InOrigin,const FVector & InDirection,FVector & OutWorldPosition,FVector & OutRelativeNormal,double InDesiredDistanceFromFlush)
```

AST · строки 486–523

```
493 Если (!UpdateNormalMaps())
495   Возвращает false
498 Если (ProjectionMode == EDisplayClusterMeshProjectionType::UV)
503   Объявляет — const float UVProjectionPlaneDistance = ADisplayClusterLightCardActor::UVPlaneDefaultDistance;
505   Объявляет — const FPlane UVProjectionPlane(InOrigin + FVector::ForwardVector * UVProjectionPlaneDistance, -FVector::ForwardVector);
506   Объявляет — const FVector PlaneIntersection = FMath::RayPlaneIntersection(InOrigin, InDirection, UVProjectionPlane);
508   Записывает в OutRelativeNormal значение UVProjectionPlane.GetNormal()
509   Записывает в OutWorldPosition значение PlaneIntersection
511 Иначе
513   Объявляет — float Distance;
515   Вызывает CachedRootActor->GetStageGeometryComponent()->GetStageDistanceAndNormal(InDirection, Distance, OutRelativeNormal)
516   Записывает в Distance значение CalculateFinalLightCardDistance(Distance, InDesiredDistanceFromFlush)
519   Записывает в OutWorldPosition значение InOrigin + Distance * InDirection
522 Возвращает true
```

<a id="sym-810850"></a>

## FDisplayClusterLightCardEditorHelper::CalculateOriginAndDirectionFromPixelPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 525 · function

```
bool FDisplayClusterLightCardEditorHelper::CalculateOriginAndDirectionFromPixelPosition(const FIntPoint & PixelPos,const FSceneView & SceneView,const FVector & OriginOffset,FVector & OutOrigin,FVector & OutDirection)
```

AST · строки 525–547

```
528 Вызывает PixelToWorld(SceneView, PixelPos, OutOrigin, OutDirection)
530 Если (bIsOrthographic)
532   Если (!UpdateNormalMaps())
534     Возвращает false
540   Объявляет — const FVector NewOrigin = SceneView.ViewLocation;
542   Записывает в OutDirection значение TraceScreenRay(OutOrigin + OriginOffset, OutDirection, NewOrigin)
543   Записывает в OutOrigin значение NewOrigin
546 Возвращает true
```

<a id="sym-810851"></a>

## FDisplayClusterLightCardEditorHelper::PixelToWorld

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 549 · function

```
void FDisplayClusterLightCardEditorHelper::PixelToWorld(const FSceneView & View,const FIntPoint & PixelPos,FVector & OutOrigin,FVector & OutDirection) const
```

AST · строки 549–594

```
551 Объявляет — const FMatrix& InvProjMatrix = View.ViewMatrices.GetClipToView();
552 Объявляет — FMatrix InvViewMatrix = View.ViewMatrices.GetViewToWorld();
555 Если (USceneComponent* OriginComponent = ProjectionOriginComponent.Get())
557   Если (const AActor* Actor = OriginComponent->GetOwner())
559     Если (!bIsOrthographic)
561       Объявляет — FTransform Transform;
563       Вызывает Transform.SetRotation(Actor->GetActorRotation().Quaternion())
564       Вызывает Transform.SetTranslation(OriginComponent->GetComponentLocation())
566       Обновляет InvViewMatrix операцией *= с Transform.ToInverseMatrixWithScale()
571 Объявляет — FVector4 ScreenPos = View.PixelToScreen(PixelPos.X, PixelPos.Y, 0);
572 Записывает в ScreenPos.Z значение 1
574 Объявляет — FVector4 ViewPos = FVector(InvProjMatrix.TransformFVector4(ScreenPos));
575 Обновляет ViewPos операцией /= с ViewPos.W
577 Если (bIsOrthographic)
579   Записывает в ViewPos.Z значение 0
582 Объявляет — const FVector UnprojectedViewPos = FDisplayClusterMeshProjectionRenderer::UnprojectViewPosition(ViewPos, ProjectionMode);
584 Если (bIsOrthographic)
586   Записывает в OutOrigin значение InvViewMatrix.TransformFVector4(UnprojectedViewPos)
587   Записывает в OutDirection значение InvViewMatrix.TransformVector(FVector(0, 0, 1)).GetSafeNormal()
589 Иначе
591   Записывает в OutOrigin значение View.ViewMatrices.GetViewOrigin()
592   Записывает в OutDirection значение InvViewMatrix.TransformVector(UnprojectedViewPos).GetSafeNormal()
```

<a id="sym-810852"></a>

## FDisplayClusterLightCardEditorHelper::WorldToPixel

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 596 · function

```
bool FDisplayClusterLightCardEditorHelper::WorldToPixel(const FSceneView & View,const FVector & WorldPos,FVector2D & OutPixelPos) const
```

Возвращает результат WorldToPixel с аргументами View, WorldPos, OutPixelPos, ProjectionMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 596–599

```
598 Возвращает WorldToPixel(View, WorldPos, OutPixelPos, ProjectionMode)
```

<a id="sym-810853"></a>

## FDisplayClusterLightCardEditorHelper::WorldToPixel

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 601 · function

```
bool FDisplayClusterLightCardEditorHelper::WorldToPixel(const FSceneView & View,const FVector & WorldPos,FVector2D & OutPixelPos,EDisplayClusterMeshProjectionType OverrideProjectionMode) const
```

AST · строки 601–611

```
603 Объявляет — const FMatrix& ViewMatrix = View.ViewMatrices.GetWorldToView();
604 Объявляет — const FMatrix& ProjMatrix = View.ViewMatrices.GetViewToClip();
606 Объявляет — const FVector ViewPos = ViewMatrix.TransformPosition(WorldPos);
607 Объявляет — const FVector ProjectedViewPos = FDisplayClusterMeshProjectionRenderer::ProjectViewPosition(ViewPos, OverrideProjectionMode);
608 Объявляет — const FVector4 ScreenPos = ProjMatrix.TransformFVector4(FVector4(ProjectedViewPos, 1));
610 Возвращает View.ScreenToPixel(ScreenPos, OutPixelPos)
```

<a id="sym-810854"></a>

## FDisplayClusterLightCardEditorHelper::GetSceneViewInitOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 613 · function

```
void FDisplayClusterLightCardEditorHelper::GetSceneViewInitOptions(FSceneViewInitOptions & OutViewInitOptions,float InFOV,const FIntPoint & InViewportSize,const FVector & InLocation,const FRotator & InRotation,const EAspectRatioAxisConstraint InAspectRatioAxisConstraint,float InNearClipPlane,const FMatrix * InRotationMatrix,float InDPIScale)
```

AST · строки 613–716

```
624 Записывает в OutViewInitOptions.ViewLocation значение InLocation
625 Записывает в OutViewInitOptions.ViewRotation значение InRotation
626 Записывает в OutViewInitOptions.ViewOrigin значение OutViewInitOptions.ViewLocation
628 Объявляет — FIntPoint ViewportSize = InViewportSize;
629 Записывает в ViewportSize.X значение FMath::Max(ViewportSize.X, 1)
630 Записывает в ViewportSize.Y значение FMath::Max(ViewportSize.Y, 1)
631 Объявляет — FIntPoint ViewportOffset(0, 0);
633 Вызывает OutViewInitOptions.SetViewRectangle(FIntRect(ViewportOffset, ViewportOffset + ViewportSize))
635 Если (const ADisplayClusterRootActor* RootActor = UpdateRootActor())
637   Объявляет — const AWorldSettings* WorldSettings = nullptr;
638   Если (RootActor->GetWorld() != nullptr)
640     Записывает в WorldSettings значение RootActor->GetWorld()->GetWorldSettings()
643   Если (WorldSettings != nullptr)
645     Записывает в OutViewInitOptions.WorldToMetersScale значение WorldSettings->WorldToMeters
650 Объявляет — const FMatrix Rotate90( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1) );
656 Записывает в OutViewInitOptions.ViewRotationMatrix значение (InRotationMatrix ? *InRotationMatrix : FInverseRotationMatrix(OutViewInitOptions.ViewRotation)) * Rotate90
659 Объявляет — const float RadianFOV = FMath::DegreesToRadians(InFOV);
660 Объявляет — const float HalfFOV = FMath::Max(0.001f, RadianFOV * 0.5f);
663 Объявляет — float XAxisMultiplier;
664 Объявляет — float YAxisMultiplier;
666 Если (((ViewportSize.X > ViewportSize.Y) && (InAspectRatioAxisConstraint == AspectRatio_MajorAxisFOV)) || (InAspectRatioAxisConstraint == AspectRatio_MaintainXFOV))
669   Записывает в XAxisMultiplier значение 1.0f
670   Записывает в YAxisMultiplier значение ViewportSize.X / (float)ViewportSize.Y
672 Иначе
675   Записывает в XAxisMultiplier значение ViewportSize.Y / (float)ViewportSize.X
676   Записывает в YAxisMultiplier значение 1.0f
679 Если (bIsOrthographic)
681   Объявляет — const float ZScale = 0.5f / UE_OLD_HALF_WORLD_MAX;
682   Объявляет — const float ZOffset = UE_OLD_HALF_WORLD_MAX;
684   Объявляет — const float FOVScale = FMath::Tan(HalfFOV) / InDPIScale;
686   Объявляет — const float OrthoWidth = 0.5f * FOVScale * ViewportSize.X;
687   Объявляет — const float OrthoHeight = 0.5f * FOVScale * ViewportSize.Y;
689   Записывает в OutViewInitOptions.ProjectionMatrix значение FReversedZOrthoMatrix( OrthoWidth, OrthoHeight, ZScale, ZOffset )
696 Иначе
698   Записывает в OutViewInitOptions.ProjectionMatrix значение FReversedZPerspectiveMatrix( HalfFOV, HalfFOV, XAxisMultiplier, YAxisMultiplier, InNearClipPlane, InNearClipPlane )
708 Если (!OutViewInitOptions.IsValidViewRectangle())
711   Вызывает OutViewInitOptions.SetViewRectangle(FIntRect(0, 0, 1, 1))
714 Записывает в OutViewInitOptions.BackgroundColor значение FLinearColor::Black
715 Записывает в OutViewInitOptions.FOV значение InFOV
```

<a id="sym-810855"></a>

## FDisplayClusterLightCardEditorHelper::ConfigureRenderProjectionSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 718 · function

```
void FDisplayClusterLightCardEditorHelper::ConfigureRenderProjectionSettings(FDisplayClusterMeshProjectionRenderSettings & OutRenderSettings,const FVector ViewLocation) const
```

AST · строки 718–731

```
720 Записывает в OutRenderSettings.ProjectionType значение ProjectionMode
721 Если (ProjectionMode == EDisplayClusterMeshProjectionType::UV)
723   Записывает в OutRenderSettings.ProjectionTypeSettings.UVProjectionIndex значение 1
724   Записывает в OutRenderSettings.ProjectionTypeSettings.UVProjectionPlaneSize значение ADisplayClusterLightCardActor::UVPlaneDefaultSize
725   Записывает в OutRenderSettings.ProjectionTypeSettings.UVProjectionPlaneDistance значение ADisplayClusterLightCardActor::UVPlaneDefaultDistance
728   Объявляет — const FMatrix WorldToViewTransform = FMatrix(FVector::ZAxisVector, FVector::XAxisVector, FVector::YAxisVector, FVector::ZeroVector);
729   Записывает в OutRenderSettings.ProjectionTypeSettings.UVProjectionPlaneOffset значение -WorldToViewTransform.TransformVector(ViewLocation)
```

<a id="sym-810856"></a>

## FDisplayClusterLightCardEditorHelper::GetActorCoordinates

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 733 · function

```
FDisplayClusterLightCardEditorHelper::FSphericalCoordinates FDisplayClusterLightCardEditorHelper::GetActorCoordinates(const FDisplayClusterWeakStageActorPtr & Actor)
```

AST · строки 733–748

```
735 Объявляет — const FVector ActorLocation = Actor->GetStageActorTransform(true).GetTranslation();
736 Объявляет — FSphericalCoordinates ActorSphericalCoords(ActorLocation);
742 Если (ActorSphericalCoords.IsPointingAtPole())
744   Записывает в ActorSphericalCoords.Azimuth значение FMath::DegreesToRadians(Actor->GetLongitude() + 180.f)
747 Возвращает ActorSphericalCoords
```

<a id="sym-810857"></a>

## FDisplayClusterLightCardEditorHelper::CreateDefaultShouldRenderPrimitiveFilter

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 750 · function

```
FDisplayClusterMeshProjectionPrimitiveFilter::FPrimitiveFilter FDisplayClusterLightCardEditorHelper::CreateDefaultShouldRenderPrimitiveFilter() const
```

AST · строки 750–765

```
752 Объявляет — const bool bIsUVProjection = ProjectionMode == EDisplayClusterMeshProjectionType::UV;
755 Возвращает FDisplayClusterMeshProjectionPrimitiveFilter::FPrimitiveFilter::CreateLambda([bIsUVProjection](const UPrimitiveComponent* PrimitiveComponent) { if (IDisplayClusterStageActor* StageActor = Cast<IDisplayClusterStageActor>(PrimitiveComponent->GetOwner())) { // Only render the UV actors when in UV projection mode, and only render non-UV actors in any other projection mode return bIsUVProjection ? StageActor->IsUVActor() : !StageActor->IsUVActor(); } return true; })
```

<a id="sym-810858"></a>

## FDisplayClusterLightCardEditorHelper::CreateDefaultShouldRenderPrimitiveFilter::__anona07f57df0102

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 756 · function

```
FDisplayClusterLightCardEditorHelper::CreateDefaultShouldRenderPrimitiveFilter::__anona07f57df0102(const UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 756–764

```
755 Захват лямбды — [bIsUVProjection]
757 Если (IDisplayClusterStageActor* StageActor = Cast<IDisplayClusterStageActor>(PrimitiveComponent->GetOwner()))
760   Возвращает bIsUVProjection ? StageActor->IsUVActor() : !StageActor->IsUVActor()
763 Возвращает true
```

<a id="sym-810859"></a>

## FDisplayClusterLightCardEditorHelper::CreateDefaultShouldApplyProjectionToPrimitiveFilter

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 767 · function

```
FDisplayClusterMeshProjectionPrimitiveFilter::FPrimitiveFilter FDisplayClusterLightCardEditorHelper::CreateDefaultShouldApplyProjectionToPrimitiveFilter() const
```

AST · строки 767–785

```
769 Объявляет — const bool bIsUVProjection = ProjectionMode == EDisplayClusterMeshProjectionType::UV;
772 Возвращает FDisplayClusterMeshProjectionPrimitiveFilter::FPrimitiveFilter::CreateLambda([bIsUVProjection](const UPrimitiveComponent* PrimitiveComponent) { if (IDisplayClusterStageActor* StageActor = Cast<IDisplayClusterStageActor>(PrimitiveComponent->GetOwner())) { // When in UV projection mode, don't render the UV actors using the UV projection, render them linearly if (bIsUVProjection && StageActor->IsUVActor()) { return false; } } return true; })
```

<a id="sym-810860"></a>

## FDisplayClusterLightCardEditorHelper::CreateDefaultShouldApplyProjectionToPrimitiveFilter::__anona07f57df0202

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 773 · function

```
FDisplayClusterLightCardEditorHelper::CreateDefaultShouldApplyProjectionToPrimitiveFilter::__anona07f57df0202(const UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 773–784

```
772 Захват лямбды — [bIsUVProjection]
774 Если (IDisplayClusterStageActor* StageActor = Cast<IDisplayClusterStageActor>(PrimitiveComponent->GetOwner()))
777   Если (bIsUVProjection && StageActor->IsUVActor())
779     Возвращает false
783 Возвращает true
```

<a id="sym-810861"></a>

## FDisplayClusterLightCardEditorHelper::SpawnStageActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 787 · function

```
AActor * FDisplayClusterLightCardEditorHelper::SpawnStageActor(const FSpawnActorArgs & InSpawnArgs)
```

AST с фрагментами · строки 787–898

```
789 Объявляет — ADisplayClusterRootActor* RootActor = InSpawnArgs.RootActor;
790 Объявляет — const TSubclassOf<AActor> ActorClass = InSpawnArgs.ActorClass;
791 Объявляет — const UDisplayClusterStageActorTemplate* Template = InSpawnArgs.Template;
793 Вызывает check(RootActor)
794 Вызывает check(ActorClass || Template)
796 Объявляет — FName ActorName = InSpawnArgs.ActorName;
797 Объявляет — const EDisplayClusterMeshProjectionType ProjectionMode = InSpawnArgs.ProjectionMode;
798 Объявляет — ULevel* Level = InSpawnArgs.Level ? InSpawnArgs.Level : RootActor->GetWorld()->GetCurrentLevel();
799 Объявляет — const bool bIsPreview = InSpawnArgs.bIsPreview;
801 Объявляет — AActor* NewActor = nullptr;
803 Если (Template)
805   Объявляет — const AActor* TemplateActor = Template->GetTemplateActor();
806   Вызывает check(TemplateActor)
809   Вызывает check(TemplateActor->GetClass()->IsChildOf(ADisplayClusterLightCardActor::StaticClass()))
811   Объявляет — FName UniqueName = *Template->GetName().Replace(TEXT("Template"), TEXT(""));
812   Если (StaticFindObjectFast(TemplateActor->GetClass(), Level, UniqueName))
814     Записывает в UniqueName значение MakeUniqueObjectName(Level, TemplateActor->GetClass(), UniqueName)
820   Объявляет — ADisplayClusterLightCardActor* NewLightCard = CastChecked<ADisplayClusterLightCardActor>(StaticDuplicateObject(TemplateActor, Level, UniqueName));
821   Записывает в ActorName значение UniqueName
823   Ветка препроцессора — #if WITH_EDITOR
824     Вызывает Level->AddLoadedActor(NewLightCard)
827   Записывает в NewActor значение NewLightCard
829 Иначе
831   Объявляет — const FVector SpawnLocation = RootActor->GetDefaultCamera()->GetComponentLocation();
832   Объявляет — FRotator SpawnRotation = RootActor->GetDefaultCamera()->GetComponentRotation();
833   Обновляет SpawnRotation.Yaw операцией -= с 180.f
835   Объявляет — FActorSpawnParameters SpawnParameters;
836   Записывает в SpawnParameters.bNoFail значение true
837   Записывает в SpawnParameters.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AdjustIfPossibleButAlwaysSpawn
838   Записывает в SpawnParameters.Name значение ActorName
839   Записывает в SpawnParameters.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
840   Записывает в SpawnParameters.OverrideLevel значение Level
842   Записывает в NewActor значение CastChecked<AActor>( RootActor->GetWorld()->SpawnActor(ActorClass, &SpawnLocation, &SpawnRotation, MoveTemp(SpawnParameters)))
847 Вызывает check(NewActor)
849 Ветка препроцессора — #if WITH_EDITOR
850   Если (!bIsPreview)
852     Вызывает FActorLabelUtilities::SetActorLabelUnique(NewActor, ActorName.ToString())
856 Если (ADisplayClusterLightCardActor* NewLightCard = Cast<ADisplayClusterLightCardActor>(NewActor))
858   Если (ProjectionMode == EDisplayClusterMeshProjectionType::UV)
861     Если (!NewLightCard->bIsUVLightCard)
863       Записывает в NewLightCard->bIsUVLightCard значение true
864       Обновляет NewLightCard->Scale операцией /= с 4
867       Если (!Template)
869         Записывает в NewLightCard->Feathering значение 0.05f
874   Объявляет — FDisplayClusterLabelConfiguration LabelConfiguration = InSpawnArgs.AddLightCardArgs.LabelConfiguration;
875   Записывает в LabelConfiguration.RootActor значение RootActor
877   Вызывает NewLightCard->ShowLightCardLabel(LabelConfiguration)
879   Если (ADisplayClusterChromakeyCardActor* ChromakeyCardActor = Cast<ADisplayClusterChromakeyCardActor>(NewActor))
881     Вызывает ChromakeyCardActor->AddToRootActor(RootActor)
883   Иначе
883     Если (!bIsPreview)
885       Вызывает AddLightCardsToRootActor({ NewLightCard }, RootActor, InSpawnArgs.AddLightCardArgs)
889 Ветка препроцессора — #if WITH_EDITOR
891   Если (Template && GIsEditor)
893     Вызывает GEditor->BroadcastLevelActorAdded(NewActor)
897 Возвращает NewActor
```

<a id="sym-810862"></a>

## FDisplayClusterLightCardEditorHelper::AddLightCardsToRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 900 · function

```
void FDisplayClusterLightCardEditorHelper::AddLightCardsToRootActor(const TArray<ADisplayClusterLightCardActor * > & LightCards,ADisplayClusterRootActor * RootActor,const FAddLightCardArgs & AddLightCardArgs)
```

AST · строки 900–942

```
904 Если (LightCards.Num() == 0)
906   Завершает вызов без значения
909 Вызывает check(RootActor)
911 Объявляет — UDisplayClusterConfigurationData* ConfigData = RootActor->GetConfigData();
912 Вызывает ConfigData->Modify()
913 Объявляет — FDisplayClusterConfigurationICVFX_VisibilityList& RootActorLightCards = ConfigData->StageSettings.Lightcard.ShowOnlyList;
915 Перебор — for (ADisplayClusterLightCardActor* LightCard : LightCards)
917   Вызывает check(LightCard)
919   Если (!RootActorLightCards.Actors.ContainsByPredicate([&](const TSoftObjectPtr<AActor>& Actor) { // Don't add if a loaded actor is already present. return Actor.Get() == LightCard; }))
925     Объявляет — const TSoftObjectPtr<AActor> LightCardSoftObject(LightCard);
929     Вызывает RootActorLightCards.Actors.RemoveAll([&](const TSoftObjectPtr<AActor>& Actor) { return Actor == LightCardSoftObject; })
934     Вызывает LightCard->AddToRootActor(RootActor)
937   Ветка препроцессора — #if WITH_EDITOR
939     Вызывает LightCard->PostEditChange()
```

<a id="sym-810863"></a>

## FDisplayClusterLightCardEditorHelper::AddLightCardsToRootActor::__anona07f57df0302

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 920 · function

```
FDisplayClusterLightCardEditorHelper::AddLightCardsToRootActor::__anona07f57df0302(const TSoftObjectPtr<AActor>& Actor)
```

Лямбда AST · строки 920–923

```
919 Захват лямбды — [&]
922 Возвращает Actor.Get() == LightCard
```

<a id="sym-810864"></a>

## FDisplayClusterLightCardEditorHelper::AddLightCardsToRootActor::__anona07f57df0402

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 930 · function

```
FDisplayClusterLightCardEditorHelper::AddLightCardsToRootActor::__anona07f57df0402(const TSoftObjectPtr<AActor>& Actor)
```

Лямбда AST · строки 930–932

```
929 Захват лямбды — [&]
931 Возвращает Actor == LightCardSoftObject
```

<a id="sym-810865"></a>

## FDisplayClusterLightCardEditorHelper::UpdateRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 944 · function

```
ADisplayClusterRootActor * FDisplayClusterLightCardEditorHelper::UpdateRootActor()
```

AST · строки 944–987

```
946 Объявляет — ADisplayClusterRootActor* NewRootActor = IDisplayClusterScenePreview::Get().GetRendererRootActor(RendererId);
947 Если (NewRootActor == CachedRootActor)
949   Возвращает NewRootActor
952 Ветка препроцессора — #if WITH_EDITOR
954   Если (ADisplayClusterRootActor* RootActor = CachedRootActor.Get())
956     Если (UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(RootActor->GetClass()))
958       Вызывает Blueprint->OnCompiled().RemoveAll(this)
962   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
965 Записывает в CachedRootActor значение NewRootActor
966 Вызывает InvalidateNormalMap()
968 Если (NewRootActor)
970   Записывает в RootActorBoundingRadius значение NewRootActor->GetStageGeometryComponent()->GetStageBoundingRadius()
972   Ветка препроцессора — #if WITH_EDITOR
973     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FDisplayClusterLightCardEditorHelper::OnActorPropertyChanged)
975     Если (UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(NewRootActor->GetClass()))
977       Вызывает Blueprint->OnCompiled().AddRaw(this, &FDisplayClusterLightCardEditorHelper::OnRootActorBlueprintCompiled)
981 Иначе
983   Записывает в RootActorBoundingRadius значение 0.f
986 Возвращает NewRootActor
```

<a id="sym-810866"></a>

## FDisplayClusterLightCardEditorHelper::UpdateProjectionOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 989 · function

```
USceneComponent * FDisplayClusterLightCardEditorHelper::UpdateProjectionOriginComponent()
```

AST · строки 989–1001

```
991 Если (ADisplayClusterRootActor* RootActor = UpdateRootActor())
993   Записывает в ProjectionOriginComponent значение RootActor->GetCommonViewPoint()
995 Иначе
997   Записывает в ProjectionOriginComponent значение nullptr
1000 Возвращает ProjectionOriginComponent.Get()
```

<a id="sym-810867"></a>

## FDisplayClusterLightCardEditorHelper::GetProjectionOrigin

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 1003 · function

```
FVector FDisplayClusterLightCardEditorHelper::GetProjectionOrigin() const
```

AST · строки 1003–1016

```
1005 Если (ProjectionOriginComponent.IsValid())
1007   Возвращает ProjectionOriginComponent->GetComponentTransform().GetLocation()
1010 Если (CachedRootActor.IsValid())
1012   Возвращает CachedRootActor->GetTransform().GetLocation()
1015 Возвращает FVector::Zero()
```

<a id="sym-810868"></a>

## FDisplayClusterLightCardEditorHelper::GetActorRotationDelta

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 1018 · function

```
FRotator FDisplayClusterLightCardEditorHelper::GetActorRotationDelta(const FIntPoint & PixelPos,const FSceneView & View,const FDisplayClusterWeakStageActorPtr & Actor,ECoordinateSystem CoordinateSystem,EAxisList::Type DragAxis,const FVector & DragWidgetOffset)
```

AST · строки 1018–1039

```
1021 Объявляет — const FSphericalCoordinates DeltaCoords = GetActorTranslationDelta(PixelPos, View, Actor, CoordinateSystem, DragAxis, DragWidgetOffset);
1022 Объявляет — const FSphericalCoordinates LightCardCoords = GetActorCoordinates(Actor);
1023 Объявляет — const FSphericalCoordinates NewCoords = LightCardCoords + DeltaCoords;
1025 Объявляет — const FVector LightCardPos = LightCardCoords.AsCartesian();
1026 Объявляет — const FVector NewPos = NewCoords.AsCartesian();
1028 Объявляет — const FVector PosCrossProduct = FVector::CrossProduct(LightCardPos, NewPos);
1030 Если (FMath::IsNearlyZero(PosCrossProduct.Length()))
1032   Возвращает FQuat(FVector::ForwardVector, 0).Rotator()
1035 Объявляет — const FVector AxisOfRotation = PosCrossProduct.GetSafeNormal();
1036 Объявляет — const double Angle = FMath::Acos(FVector::DotProduct(LightCardPos.GetSafeNormal(), NewPos.GetSafeNormal()));
1038 Возвращает FQuat(AxisOfRotation, Angle).Rotator()
```

<a id="sym-810869"></a>

## FDisplayClusterLightCardEditorHelper::GetActorTranslationDelta

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 1041 · function

```
FDisplayClusterLightCardEditorHelper::FSphericalCoordinates FDisplayClusterLightCardEditorHelper::GetActorTranslationDelta(const FIntPoint & PixelPos,const FSceneView & View,const FDisplayClusterWeakStageActorPtr & Actor,ECoordinateSystem CoordinateSystem,EAxisList::Type DragAxis,const FVector & DragWidgetOffset)
```

AST · строки 1041–1135

```
1049 Объявляет — FVector Origin;
1050 Объявляет — FVector Direction;
1051 Вызывает CalculateOriginAndDirectionFromPixelPosition(PixelPos, View, -DragWidgetOffset, Origin, Direction)
1053 Если (!bIsOrthographic)
1055   Записывает в Direction значение (Direction - DragWidgetOffset).GetSafeNormal()
1058 Вызывает checkSlow(CachedRootActor.IsValid())
1060 Объявляет — const FVector LocalDirection = CachedRootActor->GetActorRotation().RotateVector(Direction);
1061 Объявляет — const FVector LightCardLocation = Actor->GetStageActorTransform().GetTranslation() - Origin;
1062 Объявляет — const FSphericalCoordinates ActorCoords = GetActorCoordinates(Actor);
1063 Объявляет — FSphericalCoordinates DeltaCoords;
1067 Если (CoordinateSystem == ECoordinateSystem::Cartesian && DragAxis != EAxisList::Type::XYZ)
1071   Объявляет — const FVector RequestedLocation = LocalDirection * LightCardLocation.Size();
1074   Объявляет — FVector Axis = FVector::ZeroVector;
1075   Если (DragAxis == EAxisList::Type::X)
1077     Записывает в Axis значение FVector::XAxisVector
1079   Иначе
1079     Если (DragAxis == EAxisList::Type::Y)
1081       Записывает в Axis значение FVector::YAxisVector
1083     Иначе
1083       Если (DragAxis == EAxisList::Type::Z)
1085         Записывает в Axis значение FVector::ZAxisVector
1088   Объявляет — const FVector LocalAxis = CachedRootActor->GetActorRotation().RotateVector(Axis);
1092   Объявляет — const FVector DeltaLocation = ((RequestedLocation - LightCardLocation) | LocalAxis) * LocalAxis;
1094   Объявляет — const FVector ConstrainedLocation = LightCardLocation + DeltaLocation;
1096   Объявляет — const FSphericalCoordinates ConstrainedCoords(ConstrainedLocation);
1097   Записывает в DeltaCoords значение ConstrainedCoords - ActorCoords
1099 Иначе
1101   Объявляет — FVector FlushPosition;
1102   Объявляет — FVector FlushNormal;
1104   Вызывает CachedRootActor->GetFlushPositionAndNormal(Actor->GetStageActorTransform().GetTranslation(), FlushPosition, FlushNormal)
1105   Объявляет — const float Distance = (FlushPosition - CachedRootActor->GetCommonViewPoint()->GetComponentLocation()).Size();
1106   Объявляет — const FSphericalCoordinates RequestedCoords(LocalDirection * Distance);
1108   Записывает в DeltaCoords значение RequestedCoords - ActorCoords
1110   Если (CoordinateSystem == ECoordinateSystem::Spherical)
1112     Если (DragAxis == EAxisList::Type::X)
1114       Записывает в DeltaCoords.Inclination значение 0
1116     Иначе
1116       Если (DragAxis == EAxisList::Type::Y)
1120         Объявляет — const double FixedInclination = FMath::Abs(FMath::Atan2( FMath::Cos(DeltaCoords.Azimuth) * FMath::Sin(RequestedCoords.Inclination), FMath::Cos(RequestedCoords.Inclination)) );
1126         Объявляет — const double FixedAzimuth = FMath::RoundToInt(DeltaCoords.Azimuth / PI) * PI;
1128         Записывает в DeltaCoords.Azimuth значение FixedAzimuth
1129         Записывает в DeltaCoords.Inclination значение FixedInclination - ActorCoords.Inclination
1134 Возвращает DeltaCoords
```

<a id="sym-810870"></a>

## FDisplayClusterLightCardEditorHelper::GetUVActorTranslationDelta

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 1137 · function

```
FVector2D FDisplayClusterLightCardEditorHelper::GetUVActorTranslationDelta(const FIntPoint & PixelPos,const FSceneView & View,const FDisplayClusterWeakStageActorPtr & Actor,EAxisList::Type DragAxis,const FVector & DragWidgetOffset)
```

AST · строки 1137–1172

```
1144 Объявляет — FVector Origin;
1145 Объявляет — FVector Direction;
1146 Вызывает PixelToWorld(View, PixelPos, Origin, Direction)
1148 Объявляет — const float UVProjectionPlaneSize = ADisplayClusterLightCardActor::UVPlaneDefaultSize;
1149 Объявляет — const float UVProjectionPlaneDistance = ADisplayClusterLightCardActor::UVPlaneDefaultDistance;
1151 Объявляет — const FVector ViewOrigin = View.ViewMatrices.GetViewOrigin();
1152 Объявляет — const FPlane UVProjectionPlane(ViewOrigin + FVector::ForwardVector * UVProjectionPlaneDistance, -FVector::ForwardVector);
1153 Объявляет — const FVector PlaneIntersection = FMath::RayPlaneIntersection(Origin, Direction, UVProjectionPlane);
1155 Объявляет — const FVector DesiredLocation = PlaneIntersection - DragWidgetOffset;
1156 Объявляет — const FVector2D DesiredUVLocation = FVector2D(DesiredLocation.Y / UVProjectionPlaneSize + 0.5f, 0.5f - DesiredLocation.Z / UVProjectionPlaneSize);
1158 Объявляет — const FVector2D UVDelta = DesiredUVLocation - Actor->GetUVCoordinates();
1160 Объявляет — FVector2D UVAxis = FVector2D::ZeroVector;
1161 Если (DragAxis & EAxisList::Type::X)
1163   Обновляет UVAxis операцией += с FVector2D(1.0, 0.0)
1166 Если (DragAxis & EAxisList::Type::Y)
1168   Обновляет UVAxis операцией += с FVector2D(0.0, 1.0)
1171 Возвращает UVDelta * UVAxis
```

<a id="sym-810871"></a>

## FDisplayClusterLightCardEditorHelper::InternalMoveActorTo

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 1174 · function

```
void FDisplayClusterLightCardEditorHelper::InternalMoveActorTo(const FDisplayClusterWeakStageActorPtr & Actor,const FSphericalCoordinates & Position,bool bIsFinalChange) const
```

AST · строки 1174–1207

```
1177 Если (bNormalMapInvalid || !CachedRootActor.IsValid())
1179   Вызывает ensure(false)
1180   Завершает вызов без значения
1185 Объявляет — const FQuat RootRotation = CachedRootActor->GetTransform().GetRotation().Inverse();
1186 Объявляет — const FVector InverseRotatedPosition = RootRotation.RotateVector(Position.AsCartesian());
1188 Вызывает SetActorCoordinates(Actor, FSphericalCoordinates(InverseRotatedPosition))
1189 Вызывает Actor->UpdateStageActorTransform()
1191 Если (Actor->IsAlwaysFlushToWall())
1193   Объявляет — ADisplayClusterRootActor* RootActor = (Actor->IsProxy() || !LevelInstanceRootActor.IsValid()) ? CachedRootActor.Get() : LevelInstanceRootActor.Get();
1194   Вызывает RootActor->MakeStageActorFlushToWall(Actor.AsActor())
1197 Ветка препроцессора — #if WITH_EDITOR
1198   Если (!Actor->IsProxy())
1200     Если (bIsFinalChange)
1202       Вызывает Actor->UpdateEditorGizmos()
1203       Вызывает PostEditChangePropertiesForMovedActor(Actor)
```

<a id="sym-810872"></a>

## FDisplayClusterLightCardEditorHelper::InternalDragActors

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 1209 · function

```
void FDisplayClusterLightCardEditorHelper::InternalDragActors(const TArray<FDisplayClusterWeakStageActorPtr> & Actors,const FIntPoint & PixelPos,const FSceneView & View,ECoordinateSystem CoordinateSystem,const FVector & DragWidgetOffset,EAxisList::Type DragAxis,FDisplayClusterWeakStageActorPtr PrimaryActor)
```

AST · строки 1209–1319

```
1212 Если (Actors.IsEmpty() || !ensure(!bNormalMapInvalid) || !UpdateRootActor())
1214   Завершает вызов без значения
1217 Если (!PrimaryActor.IsValid())
1219   Записывает в PrimaryActor значение Actors.Last()
1222 Если (PrimaryActor.IsValid() && !PrimaryActor->IsUVActor())
1224   Объявляет — const bool bUseDeltaRotation = (DragAxis == EAxisList::Type::XYZ) || (DragAxis == EAxisList::Type::Y) || (CoordinateSystem == ECoordinateSystem::Cartesian);
1226   Объявляет — const FRotator DeltaRotation = bUseDeltaRotation ? GetActorRotationDelta(PixelPos, View, PrimaryActor, CoordinateSystem, DragAxis, DragWidgetOffset) : FRotator::ZeroRotator;
1231   Объявляет — const FSphericalCoordinates DeltaCoords = bUseDeltaRotation ? FSphericalCoordinates() : GetActorTranslationDelta(PixelPos, View, PrimaryActor, CoordinateSystem, DragAxis, DragWidgetOffset);
1236   Перебор — for (const FDisplayClusterWeakStageActorPtr& Actor : Actors)
1238     Если (!Actor.IsValid() || Actor->IsUVActor())
1240       Переходит к следующей итерации — continue;
1243     Вызывает VerifyAndFixActorOrigin(Actor)
1246     Объявляет — const FSphericalCoordinates CurrentCoords = GetActorCoordinates(Actor);
1250     Если (bUseDeltaRotation)
1253       Объявляет — const FDisplayClusterPositionalParams OriginalPositionalParams = Actor->GetPositionalParams();
1255       Объявляет — const FVector CurrentPos = CurrentCoords.AsCartesian();
1256       Объявляет — const FVector NewPos = DeltaRotation.RotateVector(CurrentPos);
1259       Объявляет — const FSphericalCoordinates NewCoords(NewPos);
1261       Объявляет — const FTransform Transform_A = Actor->GetStageActorTransform(true);
1264       Вызывает InternalMoveActorTo(Actor, NewCoords, false)
1265       Вызывает Actor->UpdateStageActorTransform()
1267       Объявляет — const FTransform Transform_B = Actor->GetStageActorTransform(true);
1270       Объявляет — FVector WorldDelta = Transform_B.GetLocation() - Transform_A.GetLocation();
1273       Объявляет — const FVector Y_A = Transform_A.Rotator().RotateVector(FVector::YAxisVector);
1274       Объявляет — const FVector Y_B = Transform_B.Rotator().RotateVector(FVector::YAxisVector);
1277       Объявляет — const FVector CardNormal_A = Transform_A.Rotator().RotateVector(FVector::XAxisVector);
1278       Объявляет — const FVector CardNormal_B = Transform_B.Rotator().RotateVector(FVector::XAxisVector);
1281       Объявляет — const FVector UnitWorldDeltaPlane_A = FVector::VectorPlaneProject(WorldDelta, CardNormal_A).GetSafeNormal();
1282       Объявляет — const FVector UnitWorldDeltaPlane_B = FVector::VectorPlaneProject(WorldDelta, CardNormal_B).GetSafeNormal();
1284       Если (!FMath::IsNearlyZero(UnitWorldDeltaPlane_A.Length()) && !FMath::IsNearlyZero(UnitWorldDeltaPlane_B.Length()))
1287         Объявляет — const double SpinDotProduct_A = FVector::DotProduct(Y_A, UnitWorldDeltaPlane_A);
1288         Объявляет — const FVector SpinCrossProduct_A = FVector::CrossProduct(Y_A, UnitWorldDeltaPlane_A);
1289         Объявляет — const int32 SpinSign_A = FVector::DotProduct(CardNormal_A, SpinCrossProduct_A) > 0 ? -1 : 1;
1290         Объявляет — const double RelativeSpinAngle_A = FMath::Acos(SpinDotProduct_A) * SpinSign_A;
1293         Объявляет — const double SpinDotProduct_B = FVector::DotProduct(Y_B, UnitWorldDeltaPlane_B);
1294         Объявляет — const FVector SpinCrossProduct_B = FVector::CrossProduct(Y_B, UnitWorldDeltaPlane_B);
1295         Объявляет — const int32 SpinSign_B = FVector::DotProduct(CardNormal_B, SpinCrossProduct_B) > 0 ? -1 : 1;
1296         Объявляет — const double RelativeSpinAngle_B = FMath::Acos(SpinDotProduct_B) * SpinSign_B;
1298         Объявляет — const double DeltaSpin = RelativeSpinAngle_B - RelativeSpinAngle_A;
1301         Вызывает Actor->SetSpin(Actor->GetSpin() + FMath::RadiansToDegrees(DeltaSpin))
1303       Иначе
1306         Вызывает Actor->SetPositionalParams(OriginalPositionalParams)
1309       Ветка препроцессора — #if WITH_EDITOR
1310         Вызывает PostEditChangePropertiesForMovedActor(Actor)
1313     Иначе
1315       Вызывает InternalMoveActorTo(Actor, CurrentCoords + DeltaCoords, true)
```

<a id="sym-810873"></a>

## FDisplayClusterLightCardEditorHelper::SetActorCoordinates

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 1321 · function

```
void FDisplayClusterLightCardEditorHelper::SetActorCoordinates(const FDisplayClusterWeakStageActorPtr & Actor,const FSphericalCoordinates & SphericalCoords) const
```

AST · строки 1321–1332

```
1323 Вызывает Actor->SetDistanceFromCenter(SphericalCoords.Radius)
1324 Вызывает Actor->SetLatitude(90.f - FMath::RadiansToDegrees(SphericalCoords.Inclination))
1328 Если (!SphericalCoords.IsPointingAtPole())
1330   Вызывает Actor->SetLongitude(FRotator::ClampAxis(FMath::RadiansToDegrees(SphericalCoords.Azimuth) - 180.f))
```

<a id="sym-810874"></a>

## FDisplayClusterLightCardEditorHelper::TraceStage

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 1334 · function

```
bool FDisplayClusterLightCardEditorHelper::TraceStage(const FVector & RayStart,const FVector & RayEnd,FVector & OutHitLocation)
```

AST · строки 1334–1351

```
1336 Объявляет — ADisplayClusterRootActor* RootActor = UpdateRootActor();
1337 Если (RootActor)
1339   Объявляет — FCollisionQueryParams TraceParams(SCENE_QUERY_STAT(DisplayClusterStageTrace), true);
1341   Объявляет — FHitResult HitResult;
1342   Если (RootActor->ActorLineTraceSingle(HitResult, RayStart, RayEnd, ECollisionChannel::ECC_PhysicsBody, TraceParams))
1344     Записывает в OutHitLocation значение HitResult.Location
1345     Возвращает true
1349 Записывает в OutHitLocation значение FVector::ZeroVector
1350 Возвращает false
```

<a id="sym-810875"></a>

## FDisplayClusterLightCardEditorHelper::TraceScreenRay

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 1353 · function

```
FVector FDisplayClusterLightCardEditorHelper::TraceScreenRay(const FVector & OrthogonalOrigin,const FVector & OrthogonalDirection,const FVector & ViewOrigin)
```

AST · строки 1353–1410

```
1355 Объявляет — const FVector RayStart = OrthogonalOrigin;
1356 Объявляет — const FVector RayEnd = OrthogonalOrigin + OrthogonalDirection * WORLD_MAX;
1358 Объявляет — FVector Direction = FVector::ZeroVector;
1360 Если (ProjectionMode == EDisplayClusterMeshProjectionType::UV)
1364   Объявляет — const float UVProjectionPlaneDistance = ADisplayClusterLightCardActor::UVPlaneDefaultDistance;
1366   Объявляет — const FPlane UVProjectionPlane(ViewOrigin + FVector::ForwardVector * UVProjectionPlaneDistance, -FVector::ForwardVector);
1367   Объявляет — const FVector PlaneIntersection = FMath::RayPlaneIntersection(OrthogonalOrigin, OrthogonalDirection, UVProjectionPlane);
1369   Записывает в Direction значение (PlaneIntersection - ViewOrigin).GetSafeNormal()
1371 Иначе
1374   Объявляет — FVector HitLocation = FVector::ZeroVector;
1375   Если (TraceStage(RayStart, RayEnd, HitLocation))
1377     Записывает в Direction значение (HitLocation - ViewOrigin).GetSafeNormal()
1379   Иначе
1383     Объявляет — FCollisionQueryParams TraceParams(SCENE_QUERY_STAT(DisplayClusterStageTrace), true);
1385     Объявляет — FHitResult HitResult;
1386     Если (ensure(!bNormalMapInvalid) && NormalMapMeshComponent->LineTraceComponent(HitResult, RayStart, RayEnd, TraceParams))
1388       Записывает в HitLocation значение HitResult.Location
1389       Записывает в Direction значение (HitLocation - ViewOrigin).GetSafeNormal()
1391     Иначе
1394       Объявляет — const FVector ClosestPoint = OrthogonalOrigin + ((ViewOrigin - OrthogonalOrigin) | OrthogonalDirection) * OrthogonalDirection;
1396       Записывает в Direction значение (ClosestPoint - ViewOrigin).GetSafeNormal()
1400   Объявляет — ADisplayClusterRootActor* RootActor = UpdateRootActor();
1401   Если (RootActor)
1404     Объявляет — const FQuat RootRotation = RootActor->GetTransform().GetRotation().Inverse();
1405     Записывает в Direction значение RootRotation.RotateVector(Direction)
1409 Возвращает Direction
```

<a id="sym-810876"></a>

## FDisplayClusterLightCardEditorHelper::CalculateFinalLightCardDistance

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 1412 · function

```
double FDisplayClusterLightCardEditorHelper::CalculateFinalLightCardDistance(double FlushDistance,double DesiredOffsetFromFlush) const
```

AST · строки 1412–1417

```
1414 Объявляет — double Distance = FMath::Min(FlushDistance, RootActorBoundingRadius) + DesiredOffsetFromFlush;
1416 Возвращает FMath::Max(Distance, 0)
```

<a id="sym-810877"></a>

## FDisplayClusterLightCardEditorHelper::InvalidateNormalMap

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 1419 · function

```
void FDisplayClusterLightCardEditorHelper::InvalidateNormalMap()
```

Выполняет присваивание bNormalMapInvalid из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1419–1422

```
1421 Записывает в bNormalMapInvalid значение true
```

<a id="sym-810878"></a>

## FDisplayClusterLightCardEditorHelper::UpdateNormalMaps

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 1424 · function

```
bool FDisplayClusterLightCardEditorHelper::UpdateNormalMaps()
```

AST · строки 1424–1446

```
1426 Если (!bNormalMapInvalid && NormalMapMeshComponent.IsValid())
1428   Возвращает true
1431 Объявляет — ADisplayClusterRootActor* RootActor = UpdateRootActor();
1432 Если (!RootActor)
1434   Возвращает false
1438 Вызывает UpdateProjectionOriginComponent()
1440 Вызывает RootActor->GetStageGeometryComponent()->Invalidate(true)
1442 Записывает в bNormalMapInvalid значение false
1443 Вызывает UpdateNormalMapMesh()
1445 Возвращает !bNormalMapInvalid
```

<a id="sym-810879"></a>

## FDisplayClusterLightCardEditorHelper::UpdateNormalMapMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 1448 · function

```
void FDisplayClusterLightCardEditorHelper::UpdateNormalMapMesh()
```

AST · строки 1448–1498

```
1450 Если (!NormalMeshScene.IsValid() || !IsValid(NormalMeshScene->GetWorld()))
1452   Вызывает FWorldDelegates::OnWorldCleanup.RemoveAll(this)
1453   Вызывает FWorldDelegates::OnWorldCleanup.AddRaw(this, &FDisplayClusterLightCardEditorHelper::OnWorldCleanup)
1454   Записывает в NormalMeshScene значение MakeShared<FPreviewScene>(FPreviewScene::ConstructionValues())
1456 Иначе
1456   Если (NormalMapMeshComponent.IsValid())
1458     Вызывает NormalMeshScene->RemoveComponent(NormalMapMeshComponent.Get())
1461 Вызывает UpdateProjectionOriginComponent()
1463 Объявляет — const FName UniqueName = MakeUniqueObjectName(GetTransientPackage(), UProceduralMeshComponent::StaticClass(), TEXT("NormalMapMesh"));
1464 Записывает в NormalMapMeshComponent значение NewObject<UProceduralMeshComponent>(GetTransientPackage(), UniqueName)
1465 Вызывает NormalMapMeshComponent->SetCollisionEnabled(ECollisionEnabled::QueryOnly)
1466 Вызывает NormalMeshScene->AddComponent(NormalMapMeshComponent.Get(), FTransform(GetProjectionOrigin()))
1468 Объявляет — UStaticMesh* IcoSphereMesh = LoadObject<UStaticMesh>(nullptr, TEXT("/nDisplay/Meshes/SM_IcoSphere.SM_IcoSphere"), nullptr, LOAD_None, nullptr);
1470 Если (ensure(IcoSphereMesh))
1472   Записывает в IcoSphereMesh->bAllowCPUAccess значение true
1474   Объявляет — int32 NumSections = IcoSphereMesh->GetNumSections(0);
1475   Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; SectionIndex++)
1477     Объявляет — TArray<FVector> Vertices;
1478     Объявляет — TArray<int32> Triangles;
1479     Объявляет — TArray<FVector> Normals;
1480     Объявляет — TArray<FVector2D> UVs;
1481     Объявляет — TArray<FProcMeshTangent> Tangents;
1483     Вызывает UKismetProceduralMeshLibrary::GetSectionFromStaticMesh(IcoSphereMesh, 0, SectionIndex, Vertices, Triangles, Normals, UVs, Tangents)
1485     Объявляет — TArray<FVector2D> EmptyUVs;
1486     Объявляет — TArray<FLinearColor> EmptyColors;
1487     Вызывает NormalMapMeshComponent.Get()->CreateMeshSection_LinearColor(SectionIndex, Vertices, Triangles, Normals, UVs, EmptyUVs, EmptyUVs, EmptyUVs, EmptyColors, Tangents, true)
1489     Цикл — for (int32 Index = 0; Index < IcoSphereMesh->GetStaticMaterials().Num(); ++Index)
1491       Объявляет — UMaterialInterface* MaterialInterface = IcoSphereMesh->GetStaticMaterials()[Index].MaterialInterface;
1492       Вызывает NormalMapMeshComponent.Get()->SetMaterial(Index, MaterialInterface)
1496   Вызывает CachedRootActor->GetStageGeometryComponent()->MorphProceduralMesh(NormalMapMeshComponent.Get())
```

<a id="sym-810880"></a>

## FDisplayClusterLightCardEditorHelper::OnWorldCleanup

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 1500 · function

```
void FDisplayClusterLightCardEditorHelper::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 1500–1513

```
1502 Если (!NormalMeshScene.IsValid() || !CachedRootActor.IsValid() || World != CachedRootActor->GetWorld())
1504   Завершает вызов без значения
1507 Если (NormalMapMeshComponent.IsValid())
1509   Вызывает NormalMeshScene->RemoveComponent(NormalMapMeshComponent.Get())
1512 Вызывает NormalMeshScene.Reset()
```

<a id="sym-810881"></a>

## FDisplayClusterLightCardEditorHelper::OnActorPropertyChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 1516 · function

```
void FDisplayClusterLightCardEditorHelper::OnActorPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1516–1528

```
1518 Если (!CachedRootActor.IsValid())
1520   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
1521   Завершает вызов без значения
1524 Если (ObjectBeingModified == CachedRootActor.Get())
1526   Вызывает InvalidateNormalMap()
```

<a id="sym-810882"></a>

## FDisplayClusterLightCardEditorHelper::OnRootActorBlueprintCompiled

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 1530 · function

```
void FDisplayClusterLightCardEditorHelper::OnRootActorBlueprintCompiled(UBlueprint * Blueprint)
```

Передаёт управление InvalidateNormalMap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1530–1533

```
1532 Вызывает InvalidateNormalMap()
```

<a id="sym-810883"></a>

## FDisplayClusterLightCardEditorHelper::PostEditChangePropertiesForMovedActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 1537 · function

```
void FDisplayClusterLightCardEditorHelper::PostEditChangePropertiesForMovedActor(const FDisplayClusterWeakStageActorPtr & Actor) const
```

AST · строки 1537–1570

```
1539 Если (Actor->IsProxy())
1541   Завершает вызов без значения
1544 Вызывает Actor.AsActorChecked()->Modify()
1546 Объявляет — auto ModifyLightCardProperty = [&](const IDisplayClusterStageActor::FPropertyPair& PropertyPair) -> void { // Broadcast the event directly instead of PostEditChangeProperty on the object itself, which would attempt to create unnecessary snapshots for each call FPropertyChangedEvent PropertyChangedEvent(PropertyPair.Value, EPropertyChangeType::Interactive); FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(Actor.AsActorChecked(), PropertyChangedEvent); };
1553 Объявляет — IDisplayClusterStageActor::FPositionalPropertyArray PropertyPairs;
1554 Вызывает Actor->GetPositionalProperties(PropertyPairs)
1556 Объявляет — TArray<const FProperty*> ChangedProperties;
1557 Вызывает ChangedProperties.Reserve(PropertyPairs.Num())
1559 Перебор — for (const IDisplayClusterStageActor::FPropertyPair& PropertyPair : PropertyPairs)
1561   Вызывает ModifyLightCardProperty(PropertyPair)
1563   Вызывает ChangedProperties.Add(PropertyPair.Value)
1566 Вызывает SnapshotTransactionBuffer(Actor.AsActorChecked(), MakeArrayView(ChangedProperties.GetData(), ChangedProperties.Num()))
1569 Вызывает Actor.AsActorChecked()->PostEditMove(false)
```

<a id="sym-810884"></a>

## FDisplayClusterLightCardEditorHelper::PostEditChangePropertiesForMovedActor::__anona07f57df0502

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterLightCardEditorHelper.cpp, строка 1547 · function

```
void FDisplayClusterLightCardEditorHelper::PostEditChangePropertiesForMovedActor::__anona07f57df0502(const IDisplayClusterStageActor::FPropertyPair& PropertyPair)
```

Лямбда AST · строки 1547–1551

```
1546 Захват лямбды — [&]
1549 Объявляет — FPropertyChangedEvent PropertyChangedEvent(PropertyPair.Value, EPropertyChangeType::Interactive);
1550 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(Actor.AsActorChecked(), PropertyChangedEvent)
```

<a id="sym-810885"></a>

## FDisplayClusterScenePreviewModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 30 · function

```
void FDisplayClusterScenePreviewModule::StartupModule()
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-810886"></a>

## FDisplayClusterScenePreviewModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 33 · function

```
void FDisplayClusterScenePreviewModule::ShutdownModule()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Release()
```

<a id="sym-810887"></a>

## FDisplayClusterScenePreviewModule::Release

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 38 · function

```
void FDisplayClusterScenePreviewModule::Release()
```

AST · строки 38–55

```
40 Если (RenderTickerHandle.IsValid())
42   Вызывает FTSTicker::RemoveTicker(RenderTickerHandle)
43   Вызывает RenderTickerHandle.Reset()
46 Объявляет — TArray<int32> RendererIds;
47 Вызывает RendererConfigs.GenerateKeyArray(RendererIds)
48 Перебор — for (const int32 RendererId : RendererIds)
50   Вызывает DestroyRenderer(RendererId)
54 Вызывает ProxyManagerPtr.Reset()
```

<a id="sym-810888"></a>

## FDisplayClusterScenePreviewModule::OnEditorClosed

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 58 · function

```
void FDisplayClusterScenePreviewModule::OnEditorClosed()
```

AST · строки 58–67

```
61 Вызывает Release()
63 Если (EditorClosedEventHandle.IsValid() && GEditor)
65   Вызывает GEditor->OnEditorClose().Remove(EditorClosedEventHandle)
```

<a id="sym-810889"></a>

## FDisplayClusterScenePreviewModule::GetProxyManager

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 70 · function

```
FDisplayClusterScenePreviewProxyManager & FDisplayClusterScenePreviewModule::GetProxyManager()
```

Границы Ctags · строки 70–87

```
72 Ветка препроцессора — #if WITH_EDITOR
73   Если (!EditorClosedEventHandle.IsValid() && GEditor)
75     Записывает в EditorClosedEventHandle значение GEditor->OnEditorClose().AddRaw(this, &FDisplayClusterScenePreviewModule::OnEditorClosed)
79 Если (!ProxyManagerPtr.IsValid())
81   Записывает в ProxyManagerPtr значение MakeUnique<FDisplayClusterScenePreviewProxyManager>()
84 Вызывает check(ProxyManagerPtr.IsValid())
86 Возвращает *ProxyManagerPtr
```

<a id="sym-810890"></a>

## FDisplayClusterScenePreviewModule::CreateRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 90 · function

```
int32 FDisplayClusterScenePreviewModule::CreateRenderer()
```

AST · строки 90–97

```
92 Объявляет — FRendererConfig& Config = RendererConfigs.Add(NextRendererId);
94 Записывает в Config.Renderer значение MakeShared<FDisplayClusterMeshProjectionRenderer>()
96 Возвращает NextRendererId++
```

<a id="sym-810891"></a>

## FDisplayClusterScenePreviewModule::DestroyRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 99 · function

```
bool FDisplayClusterScenePreviewModule::DestroyRenderer(int32 RendererId)
```

AST · строки 99–117

```
101 Если (FRendererConfig* Config = RendererConfigs.Find(RendererId))
104   Вызывает GetProxyManager().SetSceneRootActorForRenderer(RendererId, nullptr, EDisplayClusterScenePreviewFlags::None)
106   Вызывает RegisterRootActorEvents(RendererId, *Config, false /* bShouldRegister */)
109   Вызывает RendererConfigs.Remove(RendererId)
111   Вызывает RegisterOrUnregisterGlobalActorEvents()
113   Возвращает true
116 Возвращает false
```

<a id="sym-810892"></a>

## FDisplayClusterScenePreviewModule::SetRendererRootActorPath

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 119 · function

```
bool FDisplayClusterScenePreviewModule::SetRendererRootActorPath(int32 RendererId,const FString & ActorPath,const FDisplayClusterRootActorPropertyOverrides & InPropertyOverrides,const EDisplayClusterScenePreviewFlags PreviewFlags)
```

AST · строки 119–147

```
121 Если (FRendererConfig* RendererConfig = RendererConfigs.Find(RendererId))
124   Записывает в RendererConfig->RootActorPropertyOverrides значение InPropertyOverrides
125   Вызывает EnumAddFlags(RendererConfig->Flags, EDisplayClusterRendererConfigFlags::RootActorPropertyOverridesModified)
128   Если (RendererConfig->PreviewFlags != PreviewFlags)
130     Записывает в RendererConfig->PreviewFlags значение PreviewFlags
131     Вызывает EnumAddFlags(RendererConfig->Flags, EDisplayClusterRendererConfigFlags::PreviewFlagsModified)
135   Если (RendererConfig->RootActorPath != ActorPath)
137     Записывает в RendererConfig->RootActorPath значение ActorPath
138     Вызывает EnumAddFlags(RendererConfig->Flags, EDisplayClusterRendererConfigFlags::RootActorPathModified)
141   Вызывает InternalUpdateRendererConfig(RendererId, *RendererConfig)
143   Возвращает true
146 Возвращает false
```

<a id="sym-810893"></a>

## FDisplayClusterScenePreviewModule::SetRendererRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 149 · function

```
bool FDisplayClusterScenePreviewModule::SetRendererRootActor(int32 RendererId,ADisplayClusterRootActor * Actor,const FDisplayClusterRootActorPropertyOverrides & InPropertyOverrides,const EDisplayClusterScenePreviewFlags PreviewFlags)
```

AST · строки 149–174

```
151 Если (FRendererConfig* RendererConfig = RendererConfigs.Find(RendererId))
154   Записывает в RendererConfig->RootActorPropertyOverrides значение InPropertyOverrides
155   Вызывает EnumAddFlags(RendererConfig->Flags, EDisplayClusterRendererConfigFlags::RootActorPropertyOverridesModified)
158   Если (RendererConfig->PreviewFlags != PreviewFlags)
160     Записывает в RendererConfig->PreviewFlags значение PreviewFlags
161     Вызывает EnumAddFlags(RendererConfig->Flags, EDisplayClusterRendererConfigFlags::PreviewFlagsModified)
165   Вызывает RendererConfig->RootActorPath.Empty()
167   Вызывает InternalSetRendererRootActor(RendererId, *RendererConfig, Actor)
168   Вызывает InternalUpdateRendererConfig(RendererId, *RendererConfig)
170   Возвращает true
173 Возвращает false
```

<a id="sym-810894"></a>

## FDisplayClusterScenePreviewModule::GetRendererRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 176 · function

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewModule::GetRendererRootActor(int32 RendererId)
```

AST · строки 176–184

```
178 Если (FRendererConfig* Config = RendererConfigs.Find(RendererId))
180   Возвращает InternalGetRendererRootActor(RendererId, *Config)
183 Возвращает nullptr
```

<a id="sym-810895"></a>

## FDisplayClusterScenePreviewModule::GetRendererRootActorOrProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 186 · function

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewModule::GetRendererRootActorOrProxy(int32 RendererId)
```

AST · строки 186–194

```
188 Если (FRendererConfig* Config = RendererConfigs.Find(RendererId))
190   Возвращает InternalGetRendererRootActorOrProxy(RendererId, *Config)
193 Возвращает nullptr
```

<a id="sym-810896"></a>

## FDisplayClusterScenePreviewModule::Render

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 196 · function

```
bool FDisplayClusterScenePreviewModule::Render(int32 RendererId,FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FCanvas & Canvas)
```

AST · строки 196–204

```
198 Если (FRendererConfig* Config = RendererConfigs.Find(RendererId))
200   Возвращает InternalRenderImmediate(RendererId, *Config, RenderSettings, Canvas)
203 Возвращает false
```

<a id="sym-810897"></a>

## FDisplayClusterScenePreviewModule::RenderQueued

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 206 · function

```
bool FDisplayClusterScenePreviewModule::RenderQueued(int32 RendererId,FDisplayClusterMeshProjectionRenderSettings & RenderSettings,const FIntPoint & Size,FRenderResultDelegate ResultDelegate)
```

Возвращает результат InternalRenderQueued с аргументами RendererId, RenderSettings, nullptr, Size, ResultDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает InternalRenderQueued(RendererId, RenderSettings, nullptr, Size, ResultDelegate)
```

<a id="sym-810898"></a>

## FDisplayClusterScenePreviewModule::RenderQueued

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 211 · function

```
bool FDisplayClusterScenePreviewModule::RenderQueued(int32 RendererId,FDisplayClusterMeshProjectionRenderSettings & RenderSettings,const TWeakPtr<FCanvas> Canvas,FRenderResultDelegate ResultDelegate)
```

AST · строки 211–225

```
213 Если (!Canvas.IsValid())
215   Возвращает false
218 Объявляет — FRenderTarget* RenderTarget = Canvas.Pin()->GetRenderTarget();
219 Если (!RenderTarget)
221   Возвращает false
224 Возвращает InternalRenderQueued(RendererId, RenderSettings, Canvas, RenderTarget->GetSizeXY(), ResultDelegate)
```

<a id="sym-810899"></a>

## FDisplayClusterScenePreviewModule::InternalRenderQueued

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 227 · function

```
bool FDisplayClusterScenePreviewModule::InternalRenderQueued(int32 RendererId,FDisplayClusterMeshProjectionRenderSettings & RenderSettings,TWeakPtr<FCanvas> Canvas,const FIntPoint & Size,FRenderResultDelegate ResultDelegate)
```

AST · строки 227–246

```
230 Если (FRendererConfig* Config = RendererConfigs.Find(RendererId))
232   Вызывает RenderQueue.Enqueue(FPreviewRenderJob(RendererId, RenderSettings, Size, Canvas, ResultDelegate))
234   Если (!RenderTickerHandle.IsValid())
236     Записывает в RenderTickerHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateRaw(this, &FDisplayClusterScenePreviewModule::OnTick), CVarDisplayClusterScenePreviewRenderTickDelay.GetValueOnGameThread() )
242   Возвращает true
245 Возвращает false
```

<a id="sym-810900"></a>

## FDisplayClusterScenePreviewModule::IsRealTimePreviewEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 248 · function

```
bool FDisplayClusterScenePreviewModule::IsRealTimePreviewEnabled() const
```

AST · строки 248–251

```
250 Возвращает bIsRealTimePreviewEnabled
```

<a id="sym-810901"></a>

## FDisplayClusterScenePreviewModule::InternalSetRendererRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 253 · function

```
void FDisplayClusterScenePreviewModule::InternalSetRendererRootActor(int32 RendererId,FRendererConfig & RendererConfig,ADisplayClusterRootActor * Actor)
```

AST · строки 253–263

```
255 Объявляет — const bool bRootChanged = !RendererConfig.IsRootActorEquals(Actor);
256 Если (bRootChanged)
259   Вызывает RegisterRootActorEvents(RendererId, RendererConfig, false /* bShouldRegister */)
261   Вызывает RendererConfig.SetRootActor(Actor)
```

<a id="sym-810902"></a>

## FDisplayClusterScenePreviewModule::InternalGetRendererRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 265 · function

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewModule::InternalGetRendererRootActor(int32 RendererId,FRendererConfig & RendererConfig)
```

AST · строки 265–282

```
267 Объявляет — ADisplayClusterRootActor* SceneRootActor = RendererConfig.GetRootActor();
269 Объявляет — const bool bRequiredRootActor = !IsValid(SceneRootActor) || !RendererConfig.IsDefinedRootActor() || EnumHasAnyFlags(RendererConfig.Flags, EDisplayClusterRendererConfigFlags::RootActorPathModified);
272 Если (bRequiredRootActor && !RendererConfig.RootActorPath.IsEmpty())
275   Объявляет — ADisplayClusterRootActor* RootActor = FindObject<ADisplayClusterRootActor>(nullptr, *RendererConfig.RootActorPath);
276   Вызывает InternalSetRendererRootActor(RendererId, RendererConfig, RootActor)
278   Записывает в SceneRootActor значение RendererConfig.GetRootActor()
281 Возвращает IsValid(SceneRootActor) ? SceneRootActor : nullptr
```

<a id="sym-810903"></a>

## FDisplayClusterScenePreviewModule::InternalGetRendererRootActorOrProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 284 · function

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewModule::InternalGetRendererRootActorOrProxy(int32 RendererId,FRendererConfig & RendererConfig)
```

AST · строки 284–293

```
287 Объявляет — ADisplayClusterRootActor* RootActor = InternalGetRendererRootActor(RendererId, RendererConfig);
290 Объявляет — const bool bUseRootActorProxy = EnumHasAnyFlags(RendererConfig.PreviewFlags, EDisplayClusterScenePreviewFlags::UseRootActorProxy);
292 Возвращает bUseRootActorProxy ? GetProxyManager().GetProxyRootActor(RendererId) : RootActor
```

<a id="sym-810904"></a>

## FDisplayClusterScenePreviewModule::InternalUpdateRendererConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 295 · function

```
void FDisplayClusterScenePreviewModule::InternalUpdateRendererConfig(int32 RendererId,FRendererConfig & RendererConfig)
```

AST · строки 295–365

```
299 Объявляет — ADisplayClusterRootActor* SceneRootActor = InternalGetRendererRootActor(RendererId, RendererConfig);
302 Если (EnumHasAnyFlags(RendererConfig.PreviewFlags, EDisplayClusterScenePreviewFlags::UseRootActorProxy))
304   Объявляет — ADisplayClusterRootActor* PrevSceneRootActor = GetProxyManager().GetSceneRootActor(RendererId);
305   Если (PrevSceneRootActor != SceneRootActor)
308     Вызывает EnumAddFlags(RendererConfig.Flags, EDisplayClusterRendererConfigFlags::UpdateRootActorRef)
312 Объявляет — const bool bAutoUpdateStageActors = EnumHasAnyFlags(RendererConfig.PreviewFlags, EDisplayClusterScenePreviewFlags::AutoUpdateStageActors);
313 Если (bAutoUpdateStageActors)
316   Если (!SceneRootActor || RendererConfig.Flags != EDisplayClusterRendererConfigFlags::None)
318     Вызывает RendererConfig.ClearRendererScene()
323 Если (RendererConfig.Flags == EDisplayClusterRendererConfigFlags::None)
325   Завершает вызов без значения
329 Если (EnumHasAnyFlags(RendererConfig.Flags, EDisplayClusterRendererConfigFlags::UpdateRootActorRef | EDisplayClusterRendererConfigFlags::PreviewFlagsModified | EDisplayClusterRendererConfigFlags::RootActorBeingModified))
334   Если (EnumHasAnyFlags(RendererConfig.PreviewFlags, EDisplayClusterScenePreviewFlags::UseRootActorProxy))
337     Вызывает GetProxyManager().SetSceneRootActorForRenderer(RendererId, SceneRootActor, RendererConfig.PreviewFlags)
339     Вызывает EnumAddFlags(RendererConfig.Flags, EDisplayClusterRendererConfigFlags::UpdateRootActorProxyRef)
341   Иначе
344     Вызывает GetProxyManager().SetSceneRootActorForRenderer(RendererId, nullptr, RendererConfig.PreviewFlags)
348   Вызывает RegisterRootActorEvents(RendererId, RendererConfig, true /* bShouldRegister */)
349   Вызывает RegisterOrUnregisterGlobalActorEvents()
353 Если (EnumHasAnyFlags(RendererConfig.Flags, EDisplayClusterRendererConfigFlags::RootActorPropertyOverridesModified | EDisplayClusterRendererConfigFlags::UpdateRootActorRef | EDisplayClusterRendererConfigFlags::UpdateRootActorProxyRef))
355   Если (ADisplayClusterRootActor* RendererRootActorOrProxy = InternalGetRendererRootActorOrProxy(RendererId, RendererConfig))
357     Вызывает RendererRootActorOrProxy->OverrideRootActorProperties(RendererConfig.RootActorPropertyOverrides)
361 Вызывает AutoPopulateScene(RendererId, RendererConfig)
364 Записывает в RendererConfig.Flags значение EDisplayClusterRendererConfigFlags::None
```

<a id="sym-810905"></a>

## FDisplayClusterScenePreviewModule::AutoPopulateScene

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 367 · function

```
void FDisplayClusterScenePreviewModule::AutoPopulateScene(int32 RendererId,FRendererConfig & RendererConfig)
```

AST · строки 367–425

```
370 Объявляет — ADisplayClusterRootActor* RootActor = InternalGetRendererRootActor(RendererId, RendererConfig);
371 Объявляет — ADisplayClusterRootActor* RootActorProxy = InternalGetRendererRootActorOrProxy(RendererId, RendererConfig);
372 Если (RootActor && RootActorProxy)
374   Объявляет — TArray<FString> ProjectionMeshNames;
376   Если (UDisplayClusterConfigurationData* Config = RootActor->GetConfigData())
378     Вызывает Config->GetReferencedMeshNames(ProjectionMeshNames)
381   Вызывает RendererConfig.AddActorToRenderer(RootActorProxy, [&ProjectionMeshNames](const UPrimitiveComponent* PrimitiveComponent) { // Filter out any primitive component that isn't a projection mesh (a static mesh that has a Mesh projection configured for it) or a screen component const bool bIsProjectionMesh = PrimitiveComponent->IsA<UStaticMeshComponent>() && ProjectionMeshNames.Contains(PrimitiveComponent->GetName()); const bool bIsScreen = PrimitiveComponent->IsA<UDisplayClusterScreenComponent>(); return bIsProjectionMesh || bIsScreen; })
389   Объявляет — const bool bAutoUpdateStageActors = EnumHasAnyFlags(RendererConfig.PreviewFlags, EDisplayClusterScenePreviewFlags::AutoUpdateStageActors);
390   Если (bAutoUpdateStageActors)
393     Объявляет — TSet<ADisplayClusterLightCardActor*> LightCards;
394     Вызывает UDisplayClusterBlueprintLib::FindLightCardsForRootActor(RootActor, LightCards)
396     Объявляет — TSet<ADisplayClusterChromakeyCardActor*> ChromaKeyCards;
397     Вызывает UDisplayClusterBlueprintLib::FindChromakeyCardsForRootActor(RootActor, ChromaKeyCards)
398     Вызывает LightCards.Append(reinterpret_cast<TSet<ADisplayClusterLightCardActor*>&>(ChromaKeyCards))
400     Объявляет — TSet<AActor*> Actors;
401     Вызывает Actors.Reserve(LightCards.Num())
402     Перебор — for (ADisplayClusterLightCardActor* LightCard : LightCards)
404       Вызывает Actors.Add(LightCard)
408     Если (UWorld* World = RootActor->GetWorld())
410       Перебор — for (const TWeakObjectPtr<AActor> WeakActor : TActorRange<AActor>(World))
412         Если (WeakActor.IsValid() && WeakActor->Implements<UDisplayClusterStageActor>() && !WeakActor->IsA<ADisplayClusterLightCardActor>())
414           Вызывает Actors.Add(WeakActor.Get())
419     Перебор — for (AActor* Actor : Actors)
421       Вызывает RendererConfig.AddActorToRenderer(Actor, true)
```

<a id="sym-810906"></a>

## FDisplayClusterScenePreviewModule::AutoPopulateScene::__anon39f3401c0102

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 382 · function

```
FDisplayClusterScenePreviewModule::AutoPopulateScene::__anon39f3401c0102(const UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 382–387

```
381 Захват лямбды — [&ProjectionMeshNames]
384 Объявляет — const bool bIsProjectionMesh = PrimitiveComponent->IsA<UStaticMeshComponent>() && ProjectionMeshNames.Contains(PrimitiveComponent->GetName());
385 Объявляет — const bool bIsScreen = PrimitiveComponent->IsA<UDisplayClusterScreenComponent>();
386 Возвращает bIsProjectionMesh || bIsScreen
```

<a id="sym-810907"></a>

## FDisplayClusterScenePreviewModule::InternalRenderImmediate

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 427 · function

```
bool FDisplayClusterScenePreviewModule::InternalRenderImmediate(int32 RendererId,FRendererConfig & RendererConfig,FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FCanvas & Canvas)
```

AST · строки 427–472

```
429 Если (!RendererConfig.Renderer.IsValid())
431   Возвращает false
435 Вызывает UpdateIsRealTimePreviewEnabled()
437 Вызывает InternalUpdateRendererConfig(RendererId, RendererConfig)
440 Объявляет — ADisplayClusterRootActor* ProxyRootActor = InternalGetRendererRootActorOrProxy(RendererId, RendererConfig);
441 Объявляет — ADisplayClusterRootActor* SceneRootActor = InternalGetRendererRootActor(RendererId, RendererConfig);
442 Объявляет — UWorld* PreviewWorld = ProxyRootActor ? ProxyRootActor->GetWorld() : nullptr;
443 Объявляет — UWorld* SceneWorld = SceneRootActor ? SceneRootActor->GetWorld() : nullptr;
444 Если (!PreviewWorld || !SceneWorld)
446   Возвращает false
450 Вызывает PreviewWorld->SendAllEndOfFrameUpdates()
458 Если (PreviewWorld != SceneWorld)
464   Вызывает RendererConfig.Renderer->RenderScenes(&Canvas, { PreviewWorld->Scene, SceneWorld->Scene }, RenderSettings)
466 Иначе
468   Вызывает RendererConfig.Renderer->Render(&Canvas, PreviewWorld->Scene, RenderSettings)
471 Возвращает true
```

<a id="sym-810908"></a>

## FDisplayClusterScenePreviewModule::RegisterOrUnregisterGlobalActorEvents

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 474 · function

```
void FDisplayClusterScenePreviewModule::RegisterOrUnregisterGlobalActorEvents()
```

AST · строки 474–514

```
477 Объявляет — bool bShouldBeRegistered = false;
478 Перебор — for (const TPair<int32, FRendererConfig>& ConfigPair : RendererConfigs)
480   Объявляет — const bool bAutoUpdateStageActors = EnumHasAnyFlags(ConfigPair.Value.PreviewFlags, EDisplayClusterScenePreviewFlags::AutoUpdateStageActors);
481   Если (bAutoUpdateStageActors)
483     Записывает в bShouldBeRegistered значение true
484     Выходит из ближайшего цикла или switch — break;
488 Ветка препроцессора — #if WITH_EDITOR
489   Если (bShouldBeRegistered && !bIsRegisteredForActorEvents)
492     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FDisplayClusterScenePreviewModule::OnActorPropertyChanged)
493     Вызывает FCoreUObjectDelegates::OnObjectTransacted.AddRaw(this, &FDisplayClusterScenePreviewModule::OnObjectTransacted)
495     Если (GEngine != nullptr)
497       Вызывает GEngine->OnLevelActorDeleted().AddRaw(this, &FDisplayClusterScenePreviewModule::OnLevelActorDeleted)
498       Вызывает GEngine->OnLevelActorAdded().AddRaw(this, &FDisplayClusterScenePreviewModule::OnLevelActorAdded)
501   Иначе
501     Если (!bShouldBeRegistered && bIsRegisteredForActorEvents)
504       Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
505       Вызывает FCoreUObjectDelegates::OnObjectTransacted.RemoveAll(this)
507       Если (GEngine != nullptr)
509         Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
510         Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
```

<a id="sym-810909"></a>

## FDisplayClusterScenePreviewModule::RegisterRootActorEvents

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 516 · function

```
void FDisplayClusterScenePreviewModule::RegisterRootActorEvents(int32 RendererId,FRendererConfig & RendererConfig,bool bShouldRegister)
```

AST · строки 516–542

```
518 Ветка препроцессора — #if WITH_EDITOR
519   Объявляет — ADisplayClusterRootActor* Actor = RendererConfig.GetRootActor();
520   Если (!Actor)
522     Завершает вызов без значения
525   Объявляет — const uint8* GenericThis = reinterpret_cast<uint8*>(this);
528   Если (UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(Actor->GetClass()))
532     Записывает в RendererConfig.RootActorBlueprintClass значение Blueprint
534     Вызывает Blueprint->OnCompiled().RemoveAll(this)
536     Если (bShouldRegister)
538       Вызывает Blueprint->OnCompiled().AddRaw(this, &FDisplayClusterScenePreviewModule::OnBlueprintCompiled)
```

<a id="sym-810910"></a>

## FDisplayClusterScenePreviewModule::UpdateIsRealTimePreviewEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 544 · function

```
bool FDisplayClusterScenePreviewModule::UpdateIsRealTimePreviewEnabled()
```

AST · строки 544–567

```
546 Ветка препроцессора — #if WITH_EDITOR
547   Записывает в bIsRealTimePreviewEnabled значение false
549   Если (GIsEditor && !IsValid(GEditor))
551     Возвращает false
554   Перебор — for (const FLevelEditorViewportClient* LevelViewport : GEditor->GetLevelViewportClients())
556     Если (LevelViewport && LevelViewport->IsRealtime())
558       Записывает в bIsRealTimePreviewEnabled значение true
559       Выходит из ближайшего цикла или switch — break;
563   Возвращает bIsRealTimePreviewEnabled
564   Ветка препроцессора — #else
565     Возвращает false
```

<a id="sym-810911"></a>

## FDisplayClusterScenePreviewModule::OnTick

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 569 · function

```
bool FDisplayClusterScenePreviewModule::OnTick(float DeltaTime)
```

AST · строки 569–653

```
571 Вызывает GetProxyManager().TickPreviewWorld(DeltaTime)
574 Цикл с условием — while (!RenderQueue.IsEmpty())
576   Объявляет — FPreviewRenderJob Job;
577   Если (!RenderQueue.Dequeue(Job))
579     Выходит из ближайшего цикла или switch — break;
582   Вызывает ensure(Job.ResultDelegate.IsBound())
584   Если (FRendererConfig* Config = RendererConfigs.Find(Job.RendererId))
586     Если (Job.bWasCanvasProvided)
589       Если (!Job.Canvas.IsValid())
591         Вызывает Job.ResultDelegate.Execute(nullptr)
592         Переходит к следующей итерации — continue;
595       Объявляет — TSharedPtr<FCanvas, ESPMode::ThreadSafe> Canvas = Job.Canvas.Pin();
596       Объявляет — FRenderTarget* RenderTarget = Canvas->GetRenderTarget();
597       Если (!RenderTarget)
599         Вызывает Job.ResultDelegate.Execute(nullptr)
600         Переходит к следующей итерации — continue;
603       Вызывает InternalRenderImmediate(Job.RendererId, *Config, Job.Settings, *Canvas)
604       Вызывает Job.ResultDelegate.Execute(RenderTarget)
605       Выходит из ближайшего цикла или switch — break;
608     Объявляет — ADisplayClusterRootActor* RootActor = InternalGetRendererRootActorOrProxy(Job.RendererId, *Config);
609     Если (UWorld* World = RootActor ? RootActor->GetWorld() : nullptr)
612       Объявляет — UTextureRenderTarget2D* RenderTarget = Config->RenderTarget.Get();
614       Если (!RenderTarget)
617         Записывает в RenderTarget значение NewObject<UTextureRenderTarget2D>()
618         Вызывает RenderTarget->InitCustomFormat(Job.Size.X, Job.Size.Y, PF_B8G8R8A8, true)
620         Записывает в Config->RenderTarget значение TStrongObjectPtr<UTextureRenderTarget2D>(RenderTarget)
622       Иначе
622         Если (RenderTarget->SizeX != Job.Size.X || RenderTarget->SizeY != Job.Size.Y)
625           Вызывает RenderTarget->ResizeTarget(Job.Size.X, Job.Size.Y)
628           Вызывает FlushRenderingCommands()
631       Объявляет — FTextureRenderTargetResource* RenderTargetResource = RenderTarget->GameThread_GetRenderTargetResource();
632       Объявляет — FCanvas Canvas(RenderTargetResource, nullptr, FGameTime::GetTimeSinceAppStart(), World->Scene->GetFeatureLevel());
634       Вызывает InternalRenderImmediate(Job.RendererId, *Config, Job.Settings, Canvas)
635       Вызывает Job.ResultDelegate.Execute(RenderTargetResource)
636       Выходит из ближайшего цикла или switch — break;
643   Вызывает Job.ResultDelegate.Execute(nullptr)
646 Если (RenderQueue.IsEmpty())
648   Вызывает RenderTickerHandle.Reset()
649   Возвращает false
652 Возвращает true
```

<a id="sym-810912"></a>

## FDisplayClusterScenePreviewModule::OnActorPropertyChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 655 · function

```
void FDisplayClusterScenePreviewModule::OnActorPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 655–677

```
657 Перебор — for (TPair<int32, FRendererConfig>& RendererConfigIt : RendererConfigs)
659   Объявляет — const bool bAutoUpdateStageActors = EnumHasAnyFlags(RendererConfigIt.Value.PreviewFlags, EDisplayClusterScenePreviewFlags::AutoUpdateStageActors);
660   Если (bAutoUpdateStageActors)
662     Объявляет — ADisplayClusterRootActor* RootActorPtr = RendererConfigIt.Value.GetRootActor();
664     Если (RootActorPtr == ObjectBeingModified)
666       Вызывает EnumAddFlags(RendererConfigIt.Value.Flags, EDisplayClusterRendererConfigFlags::RootActorBeingModified)
668     Иначе
668       Если (UActorComponent* Component = Cast<UActorComponent>(ObjectBeingModified))
670         Если (Component->GetOwner() == RootActorPtr)
672           Вызывает EnumAddFlags(RendererConfigIt.Value.Flags, EDisplayClusterRendererConfigFlags::LevelActorBeingModified)
```

<a id="sym-810913"></a>

## FDisplayClusterScenePreviewModule::OnLevelActorDeleted

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 679 · function

```
void FDisplayClusterScenePreviewModule::OnLevelActorDeleted(AActor * Actor)
```

AST · строки 679–688

```
681 Перебор — for (TPair<int32, FRendererConfig>& RendererConfigIt : RendererConfigs)
683   Если (RendererConfigIt.Value.AutoPopulateActors.Contains(Actor))
685     Вызывает EnumAddFlags(RendererConfigIt.Value.Flags, EDisplayClusterRendererConfigFlags::LevelActorDeleted)
```

<a id="sym-810914"></a>

## FDisplayClusterScenePreviewModule::OnLevelActorAdded

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 690 · function

```
void FDisplayClusterScenePreviewModule::OnLevelActorAdded(AActor * Actor)
```

AST · строки 690–702

```
692 Если (!Actor || !Actor->Implements<UDisplayClusterStageActor>())
694   Завершает вызов без значения
698 Перебор — for (TPair<int32, FRendererConfig>& RendererConfigIt : RendererConfigs)
700   Вызывает EnumAddFlags(RendererConfigIt.Value.Flags, EDisplayClusterRendererConfigFlags::LevelActorAdded)
```

<a id="sym-810915"></a>

## FDisplayClusterScenePreviewModule::OnBlueprintCompiled

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 704 · function

```
void FDisplayClusterScenePreviewModule::OnBlueprintCompiled(UBlueprint * Blueprint)
```

AST · строки 704–715

```
706 Ветка препроцессора — #if WITH_EDITOR
707   Перебор — for (TPair<int32, FRendererConfig>& RendererConfigIt : RendererConfigs)
709     Если (RendererConfigIt.Value.IsBlueprintMatchesRendererRootActor(Blueprint))
711       Вызывает EnumAddFlags(RendererConfigIt.Value.Flags, EDisplayClusterRendererConfigFlags::BlueprintCompiled)
```

<a id="sym-810916"></a>

## FDisplayClusterScenePreviewModule::OnObjectTransacted

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 717 · function

```
void FDisplayClusterScenePreviewModule::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & TransactionObjectEvent)
```

AST · строки 717–726

```
719 Если (TransactionObjectEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
721   Перебор — for (TPair<int32, FRendererConfig>& RendererConfigIt : RendererConfigs)
723     Вызывает EnumAddFlags(RendererConfigIt.Value.Flags, EDisplayClusterRendererConfigFlags::ObjectTransacted)
```

<a id="sym-810917"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 728 · function

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::SetRootActor(ADisplayClusterRootActor * InRootActorPtr)
```

Границы Ctags · строки 728–742

```
730 Если (!IsRootActorEquals(InRootActorPtr))
733   Вызывает EnumAddFlags(Flags, EDisplayClusterRendererConfigFlags::UpdateRootActorRef)
736   Вызывает RootActorRef.SetSceneActor(InRootActorPtr)
738   Возвращает true
741 Возвращает false
```

<a id="sym-810918"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::IsRootActorEquals

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 744 · function

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::IsRootActorEquals(ADisplayClusterRootActor * InRootActorPtr) const
```

Границы Ctags · строки 744–749

```
746 Объявляет — const TWeakObjectPtr<AActor> CurrentRootActor = RootActorRef.GetSceneActorWeakPtr().Get();
748 Возвращает CurrentRootActor == InRootActorPtr
```

<a id="sym-810919"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 751 · function

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewModule::FRendererConfig::GetRootActor()
```

Границы Ctags · строки 751–777

```
753 Объявляет — const bool bDefinedSceneActor = RootActorRef.IsDefinedSceneActor();
754 Объявляет — const TWeakObjectPtr<AActor> RootActorWeakPtr = RootActorRef.GetSceneActorWeakPtr();
755 Если (ADisplayClusterRootActor* RootActorPtr = Cast<ADisplayClusterRootActor>(RootActorRef.GetOrFindSceneActor()))
757   Объявляет — const TWeakObjectPtr<AActor> NewRootActorWeakPtr = RootActorRef.GetSceneActorWeakPtr();
758   Если (NewRootActorWeakPtr != RootActorWeakPtr)
761     Вызывает EnumAddFlags(Flags, EDisplayClusterRendererConfigFlags::UpdateRootActorRef)
764   Если (IsValid(RootActorPtr))
766     Возвращает RootActorPtr
770 Если (bDefinedSceneActor)
773   Вызывает EnumAddFlags(Flags, EDisplayClusterRendererConfigFlags::LostRootActorRef)
776 Возвращает nullptr
```

<a id="sym-810920"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::ClearRendererScene

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 779 · function

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::ClearRendererScene()
```

Границы Ctags · строки 779–790

```
781 Если (Renderer.IsValid())
783   Вызывает Renderer->ClearScene()
786 Вызывает AddedActors.Empty()
787 Вызывает AutoPopulateActors.Empty()
789 Возвращает true
```

<a id="sym-810921"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::AddActorToRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 792 · function

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::AddActorToRenderer(AActor * Actor,bool bAutoPopulate)
```

Границы Ctags · строки 792–811

```
794 Если (!Renderer.IsValid())
796   Возвращает false
799 Если (!AddedActors.Contains(Actor))
801   Вызывает Renderer->AddActor(Actor)
802   Вызывает AddedActors.Add(Actor)
804   Если (bAutoPopulate)
806     Вызывает AutoPopulateActors.Add(Actor)
810 Возвращает true
```

<a id="sym-810922"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::AddActorToRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 813 · function

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::AddActorToRenderer(AActor * Actor,const TFunctionRef<bool (const UPrimitiveComponent *)> & PrimitiveFilter,bool bAutoPopulate)
```

Границы Ctags · строки 813–832

```
815 Если (!Renderer.IsValid())
817   Возвращает false
820 Если (!AddedActors.Contains(Actor))
822   Вызывает Renderer->AddActor(Actor, PrimitiveFilter)
823   Вызывает AddedActors.Add(Actor)
825   Если (bAutoPopulate)
827     Вызывает AutoPopulateActors.Add(Actor)
831 Возвращает true
```

<a id="sym-810923"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::RemoveActorFromRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 834 · function

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::RemoveActorFromRenderer(AActor * Actor)
```

Границы Ctags · строки 834–850

```
836 Если (!Renderer.IsValid())
838   Возвращает false
841 Если (!AddedActors.Contains(Actor))
843   Возвращает false
846 Вызывает Renderer->RemoveActor(Actor)
847 Вызывает AddedActors.Remove(Actor)
849 Возвращает true
```

<a id="sym-810924"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::GetActorsInRendererScene

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 852 · function

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::GetActorsInRendererScene(bool bIncludeRoot,TArray<AActor * > & OutActors)
```

Границы Ctags · строки 852–873

```
854 Если (bIncludeRoot)
856   Если (ADisplayClusterRootActor* RootActorPtr = GetRootActor())
858     Вызывает OutActors.Add(RootActorPtr)
862 Перебор — for (const TWeakObjectPtr<AActor>& Actor : AddedActors)
864   Если (!Actor.IsValid())
866     Переходит к следующей итерации — continue;
869   Вызывает OutActors.Add(Actor.Get())
872 Возвращает true
```

<a id="sym-810925"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::SetRendererActorSelectedDelegate

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 875 · function

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::SetRendererActorSelectedDelegate(FDisplayClusterMeshProjectionRenderer::FSelection ActorSelectedDelegate)
```

Границы Ctags · строки 875–885

```
877 Если (Renderer.IsValid())
879   Записывает в Renderer->ActorSelectedDelegate значение ActorSelectedDelegate
881   Возвращает true
884 Возвращает false
```

<a id="sym-810926"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::SetRendererRenderSimpleElementsDelegate

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 887 · function

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::SetRendererRenderSimpleElementsDelegate(FDisplayClusterMeshProjectionRenderer::FSimpleElementPass RenderSimpleElementsDelegate)
```

Границы Ctags · строки 887–897

```
889 Если (Renderer.IsValid())
891   Записывает в Renderer->RenderSimpleElementsDelegate значение RenderSimpleElementsDelegate
893   Возвращает true
896 Возвращает false
```

<a id="sym-810927"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::IsBlueprintMatchesRendererRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 899 · function

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::IsBlueprintMatchesRendererRootActor(UBlueprint * Blueprint) const
```

Границы Ctags · строки 899–910

```
901 Ветка препроцессора — #if WITH_EDITOR
902   Объявляет — UBlueprint* RootActorBlueprint = RootActorBlueprintClass.Get();
903   Если (Blueprint == RootActorBlueprint)
905     Возвращает true
909 Возвращает false
```

<a id="sym-810928"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.cpp, строка 912 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterScenePreviewModule,DisplayClusterScenePreview)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-810929"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 61 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterRendererConfigFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-810930"></a>

## FDisplayClusterScenePreviewModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 71 · prototype

```
void FDisplayClusterScenePreviewModule::StartupModule()
```

[Разбор связанной реализации](symbols-0811.md#sym-810885)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-810931"></a>

## FDisplayClusterScenePreviewModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 72 · prototype

```
void FDisplayClusterScenePreviewModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0811.md#sym-810886)

<a id="sym-810932"></a>

## FDisplayClusterScenePreviewModule::CreateRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 75 · prototype

```
int32 FDisplayClusterScenePreviewModule::CreateRenderer()
```

[Разбор связанной реализации](symbols-0811.md#sym-810890)

Комментарий исходника

```
~ Begin IDisplayClusterScenePreview Interface
```

<a id="sym-810933"></a>

## FDisplayClusterScenePreviewModule::DestroyRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 76 · prototype

```
bool FDisplayClusterScenePreviewModule::DestroyRenderer(int32 RendererId)
```

[Разбор связанной реализации](symbols-0811.md#sym-810891)

<a id="sym-810934"></a>

## FDisplayClusterScenePreviewModule::SetRendererRootActorPath

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 77 · prototype

```
bool FDisplayClusterScenePreviewModule::SetRendererRootActorPath(int32 RendererId,const FString & ActorPath,const FDisplayClusterRootActorPropertyOverrides & InPropertyOverrides,const EDisplayClusterScenePreviewFlags PreviewFlags=EDisplayClusterScenePreviewFlags::None)
```

[Разбор связанной реализации](symbols-0811.md#sym-810892)

<a id="sym-810935"></a>

## FDisplayClusterScenePreviewModule::SetRendererRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 78 · prototype

```
bool FDisplayClusterScenePreviewModule::SetRendererRootActor(int32 RendererId,ADisplayClusterRootActor * Actor,const FDisplayClusterRootActorPropertyOverrides & InPropertyOverrides,const EDisplayClusterScenePreviewFlags PreviewFlags=EDisplayClusterScenePreviewFlags::None)
```

[Разбор связанной реализации](symbols-0811.md#sym-810893)

<a id="sym-810936"></a>

## FDisplayClusterScenePreviewModule::GetRendererRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 79 · prototype

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewModule::GetRendererRootActor(int32 RendererId)
```

[Разбор связанной реализации](symbols-0811.md#sym-810894)

<a id="sym-810937"></a>

## FDisplayClusterScenePreviewModule::GetRendererRootActorOrProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 80 · prototype

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewModule::GetRendererRootActorOrProxy(int32 RendererId)
```

[Разбор связанной реализации](symbols-0811.md#sym-810895)

<a id="sym-810938"></a>

## FDisplayClusterScenePreviewModule::GetActorsInRendererScene

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 82 · function

```
bool FDisplayClusterScenePreviewModule::GetActorsInRendererScene(int32 RendererId,bool bIncludeRoot,TArray<AActor * > & OutActors)
```

AST · строки 82–86

```
84 Объявляет — FRendererConfig* Config = RendererConfigs.Find(RendererId);
85 Возвращает Config ? Config->GetActorsInRendererScene(bIncludeRoot, OutActors) : false
```

<a id="sym-810939"></a>

## FDisplayClusterScenePreviewModule::AddActorToRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 88 · function

```
bool FDisplayClusterScenePreviewModule::AddActorToRenderer(int32 RendererId,AActor * Actor)
```

AST · строки 88–92

```
90 Объявляет — FRendererConfig* Config = RendererConfigs.Find(RendererId);
91 Возвращает Config ? Config->AddActorToRenderer(Actor) : false
```

<a id="sym-810940"></a>

## FDisplayClusterScenePreviewModule::AddActorToRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 94 · function

```
bool FDisplayClusterScenePreviewModule::AddActorToRenderer(int32 RendererId,AActor * Actor,const TFunctionRef<bool (const UPrimitiveComponent *)> & PrimitiveFilter)
```

AST · строки 94–98

```
96 Объявляет — FRendererConfig* Config = RendererConfigs.Find(RendererId);
97 Возвращает Config ? Config->AddActorToRenderer(Actor, PrimitiveFilter) : false
```

<a id="sym-810941"></a>

## FDisplayClusterScenePreviewModule::RemoveActorFromRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 100 · function

```
bool FDisplayClusterScenePreviewModule::RemoveActorFromRenderer(int32 RendererId,AActor * Actor)
```

AST · строки 100–104

```
102 Объявляет — FRendererConfig* Config = RendererConfigs.Find(RendererId);
103 Возвращает Config ? Config->RemoveActorFromRenderer(Actor) : false
```

<a id="sym-810942"></a>

## FDisplayClusterScenePreviewModule::ClearRendererScene

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 106 · function

```
bool FDisplayClusterScenePreviewModule::ClearRendererScene(int32 RendererId)
```

AST · строки 106–110

```
108 Объявляет — FRendererConfig* Config = RendererConfigs.Find(RendererId);
109 Возвращает Config ? Config->ClearRendererScene() : false
```

<a id="sym-810943"></a>

## FDisplayClusterScenePreviewModule::SetRendererActorSelectedDelegate

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 112 · function

```
bool FDisplayClusterScenePreviewModule::SetRendererActorSelectedDelegate(int32 RendererId,FDisplayClusterMeshProjectionRenderer::FSelection ActorSelectedDelegate)
```

AST · строки 112–116

```
114 Объявляет — FRendererConfig* Config = RendererConfigs.Find(RendererId);
115 Возвращает Config ? Config->SetRendererActorSelectedDelegate(ActorSelectedDelegate) : false
```

<a id="sym-810944"></a>

## FDisplayClusterScenePreviewModule::SetRendererRenderSimpleElementsDelegate

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 118 · function

```
bool FDisplayClusterScenePreviewModule::SetRendererRenderSimpleElementsDelegate(int32 RendererId,FDisplayClusterMeshProjectionRenderer::FSimpleElementPass RenderSimpleElementsDelegate)
```

AST · строки 118–122

```
120 Объявляет — FRendererConfig* Config = RendererConfigs.Find(RendererId);
121 Возвращает Config ? Config->SetRendererRenderSimpleElementsDelegate(RenderSimpleElementsDelegate) : false
```

<a id="sym-810945"></a>

## FDisplayClusterScenePreviewModule::Render

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 124 · prototype

```
bool FDisplayClusterScenePreviewModule::Render(int32 RendererId,FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0811.md#sym-810896)

<a id="sym-810946"></a>

## FDisplayClusterScenePreviewModule::RenderQueued

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 125 · prototype

```
bool FDisplayClusterScenePreviewModule::RenderQueued(int32 RendererId,FDisplayClusterMeshProjectionRenderSettings & RenderSettings,const FIntPoint & Size,FRenderResultDelegate ResultDelegate)
```

[Разбор связанной реализации](symbols-0811.md#sym-810897)

<a id="sym-810947"></a>

## FDisplayClusterScenePreviewModule::RenderQueued

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 126 · prototype

```
bool FDisplayClusterScenePreviewModule::RenderQueued(int32 RendererId,FDisplayClusterMeshProjectionRenderSettings & RenderSettings,const TWeakPtr<FCanvas> Canvas,FRenderResultDelegate ResultDelegate)
```

[Разбор связанной реализации](symbols-0811.md#sym-810898)

<a id="sym-810948"></a>

## FDisplayClusterScenePreviewModule::IsRealTimePreviewEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 127 · prototype

```
bool FDisplayClusterScenePreviewModule::IsRealTimePreviewEnabled() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810900)

<a id="sym-810949"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::GetActorsInRendererScene

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 135 · prototype

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::GetActorsInRendererScene(bool bIncludeRoot,TArray<AActor * > & OutActors)
```

[Разбор связанной реализации](symbols-0811.md#sym-810924)

Комментарий исходника

```
Get the actors that were used in this render scene.
```

<a id="sym-810950"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::AddActorToRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 138 · prototype

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::AddActorToRenderer(AActor * Actor,bool bAutoPopulate=false)
```

[Разбор связанной реализации](symbols-0811.md#sym-810921)

Комментарий исходника

```
Add actor to renderer.
```

<a id="sym-810951"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::AddActorToRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 141 · prototype

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::AddActorToRenderer(AActor * Actor,const TFunctionRef<bool (const UPrimitiveComponent *)> & PrimitiveFilter,bool bAutoPopulate=false)
```

[Разбор связанной реализации](symbols-0811.md#sym-810922)

Комментарий исходника

```
Add actor to renderer with primitive filter.
```

<a id="sym-810952"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::RemoveActorFromRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 144 · prototype

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::RemoveActorFromRenderer(AActor * Actor)
```

[Разбор связанной реализации](symbols-0811.md#sym-810923)

Комментарий исходника

```
remove actor from renderer.
```

<a id="sym-810953"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::ClearRendererScene

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 147 · prototype

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::ClearRendererScene()
```

[Разбор связанной реализации](symbols-0811.md#sym-810920)

Комментарий исходника

```
Clear renderer scene.
```

<a id="sym-810954"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::SetRendererActorSelectedDelegate

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 149 · prototype

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::SetRendererActorSelectedDelegate(FDisplayClusterMeshProjectionRenderer::FSelection ActorSelectedDelegate)
```

[Разбор связанной реализации](symbols-0811.md#sym-810925)

<a id="sym-810955"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::SetRendererRenderSimpleElementsDelegate

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 150 · prototype

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::SetRendererRenderSimpleElementsDelegate(FDisplayClusterMeshProjectionRenderer::FSimpleElementPass RenderSimpleElementsDelegate)
```

[Разбор связанной реализации](symbols-0811.md#sym-810926)

<a id="sym-810956"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::IsBlueprintMatchesRendererRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 153 · prototype

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::IsBlueprintMatchesRendererRootActor(UBlueprint * Blueprint) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810927)

Комментарий исходника

```
Returns true if the Blueprint class matches the RootActor class used in the renderer configuration.
```

<a id="sym-810957"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 156 · prototype

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewModule::FRendererConfig::GetRootActor()
```

[Разбор связанной реализации](symbols-0811.md#sym-810919)

Комментарий исходника

```
Get root of the display cluster that this renderer is previewing.
```

<a id="sym-810958"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 159 · prototype

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::SetRootActor(ADisplayClusterRootActor * InRootActorPtr)
```

[Разбор связанной реализации](symbols-0811.md#sym-810917)

Комментарий исходника

```
Set new root actor ptr.
```

<a id="sym-810959"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::IsRootActorEquals

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 162 · prototype

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::IsRootActorEquals(ADisplayClusterRootActor * InRootActorPtr) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810918)

Комментарий исходника

```
Compare current root actor ptr and input.
```

<a id="sym-810960"></a>

## FDisplayClusterScenePreviewModule::FRendererConfig::IsDefinedRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 165 · function

```
bool FDisplayClusterScenePreviewModule::FRendererConfig::IsDefinedRootActor() const
```

Возвращает результат RootActorRef.IsDefinedSceneActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает RootActorRef.IsDefinedSceneActor()
```

<a id="sym-810961"></a>

## FDisplayClusterScenePreviewModule::FPreviewRenderJob::FPreviewRenderJob

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 205 · function

```
FDisplayClusterScenePreviewModule::FPreviewRenderJob::FPreviewRenderJob()
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-810962"></a>

## FDisplayClusterScenePreviewModule::FPreviewRenderJob::FPreviewRenderJob

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 207 · function

```
FDisplayClusterScenePreviewModule::FPreviewRenderJob::FPreviewRenderJob(int32 RendererId,const FDisplayClusterMeshProjectionRenderSettings & Settings,const FIntPoint & Size,TWeakPtr<FCanvas> Canvas,FRenderResultDelegate ResultDelegate)
```

AST · строки 207–211

```
209 Инициализирует — : RendererId(RendererId), Settings(Settings), Size(Size), Canvas(Canvas), bWasCanvasProvided(Canvas.IsValid()), ResultDelegate(ResultDelegate)
210 Пустое тело функции.
```

<a id="sym-810963"></a>

## FDisplayClusterScenePreviewModule::InternalUpdateRendererConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 233 · prototype

```
void FDisplayClusterScenePreviewModule::InternalUpdateRendererConfig(int32 RendererId,FRendererConfig & RendererConfig)
```

[Разбор связанной реализации](symbols-0811.md#sym-810904)

Комментарий исходника

```
Handle all changes in the renderer config.
```

<a id="sym-810964"></a>

## FDisplayClusterScenePreviewModule::InternalGetRendererRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 236 · prototype

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewModule::InternalGetRendererRootActor(int32 RendererId,FRendererConfig & RendererConfig)
```

[Разбор связанной реализации](symbols-0811.md#sym-810902)

Комментарий исходника

```
Get the root actor for a config. If the root actor pointer is invalid but we have a path to the actor, try to reacquire a pointer using the path first.
```

<a id="sym-810965"></a>

## FDisplayClusterScenePreviewModule::InternalGetRendererRootActorOrProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 239 · prototype

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewModule::InternalGetRendererRootActorOrProxy(int32 RendererId,FRendererConfig & RendererConfig)
```

[Разбор связанной реализации](symbols-0811.md#sym-810903)

Комментарий исходника

```
Get the root actor or proxy.
```

<a id="sym-810966"></a>

## FDisplayClusterScenePreviewModule::InternalSetRendererRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 242 · prototype

```
void FDisplayClusterScenePreviewModule::InternalSetRendererRootActor(int32 RendererId,FRendererConfig & RendererConfig,ADisplayClusterRootActor * Actor)
```

[Разбор связанной реализации](symbols-0811.md#sym-810901)

Комментарий исходника

```
Set the root actor for a config, update its scene, and register events accordingly.
```

<a id="sym-810967"></a>

## FDisplayClusterScenePreviewModule::InternalRenderQueued

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 245 · prototype

```
bool FDisplayClusterScenePreviewModule::InternalRenderQueued(int32 RendererId,FDisplayClusterMeshProjectionRenderSettings & RenderSettings,TWeakPtr<FCanvas> Canvas,const FIntPoint & Size,FRenderResultDelegate ResultDelegate)
```

[Разбор связанной реализации](symbols-0811.md#sym-810899)

Комментарий исходника

```
Queue a preview to be rendered.
```

<a id="sym-810968"></a>

## FDisplayClusterScenePreviewModule::InternalRenderImmediate

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 249 · prototype

```
bool FDisplayClusterScenePreviewModule::InternalRenderImmediate(int32 RendererId,FRendererConfig & RendererConfig,FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0811.md#sym-810907)

Комментарий исходника

```
Immediately render with the given renderer config and settings to the given canvas.
```

<a id="sym-810969"></a>

## FDisplayClusterScenePreviewModule::RegisterOrUnregisterGlobalActorEvents

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 252 · prototype

```
void FDisplayClusterScenePreviewModule::RegisterOrUnregisterGlobalActorEvents()
```

[Разбор связанной реализации](symbols-0811.md#sym-810908)

Комментарий исходника

```
Check if any of the tracked root actors are set to auto-update their lightcards and register/unregister event listeners accordingly.
```

<a id="sym-810970"></a>

## FDisplayClusterScenePreviewModule::RegisterRootActorEvents

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 255 · prototype

```
void FDisplayClusterScenePreviewModule::RegisterRootActorEvents(int32 RendererId,FRendererConfig & RendererConfig,bool bShouldRegister)
```

[Разбор связанной реализации](symbols-0811.md#sym-810909)

Комментарий исходника

```
Register/unregister to events affecting a cluster root actor.
```

<a id="sym-810971"></a>

## FDisplayClusterScenePreviewModule::AutoPopulateScene

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 258 · prototype

```
void FDisplayClusterScenePreviewModule::AutoPopulateScene(int32 RendererId,FRendererConfig & RendererConfig)
```

[Разбор связанной реализации](symbols-0811.md#sym-810905)

Комментарий исходника

```
Clear and re-populate a renderer's scene with the root actor and lightcards if applicable.
```

<a id="sym-810972"></a>

## FDisplayClusterScenePreviewModule::UpdateIsRealTimePreviewEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 261 · prototype

```
bool FDisplayClusterScenePreviewModule::UpdateIsRealTimePreviewEnabled()
```

[Разбор связанной реализации](symbols-0811.md#sym-810910)

Комментарий исходника

```
Check whether nDisplay preview textures are being updated in real time.
```

<a id="sym-810973"></a>

## FDisplayClusterScenePreviewModule::OnTick

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 264 · prototype

```
bool FDisplayClusterScenePreviewModule::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0811.md#sym-810911)

Комментарий исходника

```
Called on tick to process the queued renders.
```

<a id="sym-810974"></a>

## FDisplayClusterScenePreviewModule::OnActorPropertyChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 267 · prototype

```
void FDisplayClusterScenePreviewModule::OnActorPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0811.md#sym-810912)

Комментарий исходника

```
Called when a property on a root DisplayCluster actor has changed.
```

<a id="sym-810975"></a>

## FDisplayClusterScenePreviewModule::OnLevelActorDeleted

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 270 · prototype

```
void FDisplayClusterScenePreviewModule::OnLevelActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-0811.md#sym-810913)

Комментарий исходника

```
Called when the user deletes an actor from the level.
```

<a id="sym-810976"></a>

## FDisplayClusterScenePreviewModule::OnLevelActorAdded

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 273 · prototype

```
void FDisplayClusterScenePreviewModule::OnLevelActorAdded(AActor * Actor)
```

[Разбор связанной реализации](symbols-0811.md#sym-810914)

Комментарий исходника

```
Called when the user adds an actor to the level.
```

<a id="sym-810977"></a>

## FDisplayClusterScenePreviewModule::OnBlueprintCompiled

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 276 · prototype

```
void FDisplayClusterScenePreviewModule::OnBlueprintCompiled(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0811.md#sym-810915)

Комментарий исходника

```
Called when a blueprint for an actor we care about is compiled.
```

<a id="sym-810978"></a>

## FDisplayClusterScenePreviewModule::OnObjectTransacted

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 279 · prototype

```
void FDisplayClusterScenePreviewModule::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & TransactionObjectEvent)
```

[Разбор связанной реализации](symbols-0811.md#sym-810916)

Комментарий исходника

```
Called when any object is transacted.
```

<a id="sym-810979"></a>

## FDisplayClusterScenePreviewModule::Release

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 282 · prototype

```
void FDisplayClusterScenePreviewModule::Release()
```

[Разбор связанной реализации](symbols-0811.md#sym-810887)

Комментарий исходника

```
release all internals data.
```

<a id="sym-810980"></a>

## FDisplayClusterScenePreviewModule::GetProxyManager

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 285 · prototype

```
FDisplayClusterScenePreviewProxyManager & FDisplayClusterScenePreviewModule::GetProxyManager()
```

[Разбор связанной реализации](symbols-0811.md#sym-810889)

Комментарий исходника

```
Return ProxyManager object.
```

<a id="sym-810981"></a>

## FDisplayClusterScenePreviewModule::OnEditorClosed

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewModule.h, строка 291 · prototype

```
void FDisplayClusterScenePreviewModule::OnEditorClosed()
```

[Разбор связанной реализации](symbols-0811.md#sym-810888)

<a id="sym-810982"></a>

## FDisplayClusterScenePreviewProxyManager::~FDisplayClusterScenePreviewProxyManager

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.cpp, строка 7 · function

```
FDisplayClusterScenePreviewProxyManager::~FDisplayClusterScenePreviewProxyManager()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает Release()
```

<a id="sym-810983"></a>

## FDisplayClusterScenePreviewProxyManager::Release

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.cpp, строка 12 · function

```
void FDisplayClusterScenePreviewProxyManager::Release()
```

AST · строки 12–18

```
14 Вызывает TickableGameObject.Reset()
15 Вызывает RendererProxies.Empty()
17 Вызывает DestroyPreviewWorld()
```

<a id="sym-810984"></a>

## FDisplayClusterScenePreviewProxyManager::CreatePreviewWorld

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.cpp, строка 20 · function

```
void FDisplayClusterScenePreviewProxyManager::CreatePreviewWorld()
```

AST · строки 20–47

```
22 Если (IsValid(PreviewWorld))
25   Завершает вызов без значения
28 Ветка препроцессора — #if WITH_EDITOR
29   Если (IsValid(GEngine))
31     Записывает в PreviewWorld значение NewObject<UWorld>(GetTransientPackage(), TEXT("DisplayClusterScenePreview"), RF_NoFlags)
32     Записывает в PreviewWorld->WorldType значение EWorldType::EditorPreview
34     Объявляет — FWorldContext& WorldContext = GEngine->CreateNewWorldContext(PreviewWorld->WorldType);
35     Вызывает WorldContext.SetCurrentWorld(PreviewWorld)
37     Вызывает PreviewWorld->InitializeNewWorld(UWorld::InitializationValues() .AllowAudioPlayback(false) .CreatePhysicsScene(false) .RequiresHitProxies(true) // Only Need hit proxies in an editor scene .CreateNavigation(false) .CreateAISystem(false) .ShouldSimulatePhysics(false) .SetTransactional(false))
```

<a id="sym-810985"></a>

## FDisplayClusterScenePreviewProxyManager::DestroyPreviewWorld

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.cpp, строка 49 · function

```
void FDisplayClusterScenePreviewProxyManager::DestroyPreviewWorld()
```

AST · строки 49–62

```
51 Объявляет — UWorld* LocalPreviewWorld = IsValid(PreviewWorld) ? PreviewWorld.Get() : nullptr;
52 Записывает в PreviewWorld значение nullptr
54 Если (IsValid(LocalPreviewWorld) && IsValid(GEngine))
56   Вызывает LocalPreviewWorld->CleanupWorld()
57   Вызывает GEngine->DestroyWorldContext(LocalPreviewWorld)
60   Вызывает LocalPreviewWorld->ReleasePhysicsScene()
```

<a id="sym-810986"></a>

## FDisplayClusterScenePreviewProxyManager::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.cpp, строка 64 · function

```
void FDisplayClusterScenePreviewProxyManager::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами PreviewWorld. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает Collector.AddReferencedObject(PreviewWorld)
```

<a id="sym-810987"></a>

## FDisplayClusterScenePreviewProxyManager::GetReferencerName

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.cpp, строка 69 · function

```
FString FDisplayClusterScenePreviewProxyManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDisplayClusterScenePreviewProxyManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает TEXT("FDisplayClusterScenePreviewProxyManager")
```

<a id="sym-810988"></a>

## FDisplayClusterScenePreviewProxyManager::TickPreviewWorld

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.cpp, строка 74 · function

```
void FDisplayClusterScenePreviewProxyManager::TickPreviewWorld(float DeltaTime)
```

AST · строки 74–82

```
76 Ветка препроцессора — #if WITH_EDITOR
77   Если (PreviewWorld)
79     Вызывает PreviewWorld->Tick(ELevelTick::LEVELTICK_All, DeltaTime)
```

<a id="sym-810989"></a>

## FDisplayClusterScenePreviewProxyManager::OnTick

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.cpp, строка 84 · function

```
void FDisplayClusterScenePreviewProxyManager::OnTick(float DeltaTime)
```

AST · строки 84–93

```
86 Ветка препроцессора — #if WITH_EDITOR
88   Перебор — for(const TPair<int32, FRendererProxy>& RendererProxyIt : RendererProxies)
90     Вызывает RendererProxyIt.Value.TickProxyRootActor()
```

<a id="sym-810990"></a>

## FDisplayClusterScenePreviewProxyManager::CreateRootActorProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.cpp, строка 95 · function

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewProxyManager::CreateRootActorProxy(int32 RendererId,ADisplayClusterRootActor * SceneRootActor)
```

AST · строки 95–156

```
97 Если (!SceneRootActor)
99   Возвращает nullptr
102 Вызывает check(IsValid(SceneRootActor))
104 Объявляет — ADisplayClusterRootActor* RootActorProxy = nullptr;
106 Ветка препроцессора — #if WITH_EDITOR
108   Вызывает CreatePreviewWorld()
109   Если (!PreviewWorld)
111     Возвращает nullptr
115   Объявляет — FObjectDuplicationParameters DupeActorParameters(SceneRootActor, PreviewWorld->GetCurrentLevel());
116   Записывает в DupeActorParameters.FlagMask значение RF_AllFlags & ~(RF_ArchetypeObject | RF_Transactional)
117   Записывает в DupeActorParameters.PortFlags значение PPF_DuplicateVerbatim
118   Объявляет — static int32 UniqueIndex = 0;
119   Записывает в DupeActorParameters.DestName значение FName(FString::Printf(TEXT("Preview-%s-%d-%d"), *SceneRootActor->GetName(), RendererId, UniqueIndex++))
121   Записывает в RootActorProxy значение CastChecked<ADisplayClusterRootActor>(StaticDuplicateObjectEx(DupeActorParameters))
124   Если (IDisplayClusterViewportManager* ViewportManager = RootActorProxy ? RootActorProxy->GetOrCreateViewportManager() : nullptr)
127     Вызывает ViewportManager->GetConfiguration().SetRootActor(EDisplayClusterRootActorType::Scene | EDisplayClusterRootActorType::Configuration, SceneRootActor)
130   Вызывает RootActorProxy->SetFlags(RF_Transient)
132   Вызывает PreviewWorld->GetCurrentLevel()->AddLoadedActor(RootActorProxy)
136   Вызывает RootActorProxy->GetStageGeometryComponent()->Invalidate(true)
139   Вызывает RootActorProxy->SetActorLocation(FVector::ZeroVector)
140   Вызывает RootActorProxy->SetActorRotation(FRotator::ZeroRotator)
142   Если (UDisplayClusterConfigurationData* ProxyConfig = RootActorProxy->GetConfigData())
145     Записывает в ProxyConfig->StageSettings.Lightcard.bEnable значение false
149   Вызывает RootActorProxy->ForEachComponent<UPrimitiveComponent>(false, [](UPrimitiveComponent* InPrimitiveComponent) { InPrimitiveComponent->SetTranslucentSortPriority(-10); })
155 Возвращает RootActorProxy
```

<a id="sym-810991"></a>

## FDisplayClusterScenePreviewProxyManager::CreateRootActorProxy::__anon5950fd530102

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.cpp, строка 150 · function

```
FDisplayClusterScenePreviewProxyManager::CreateRootActorProxy::__anon5950fd530102(UPrimitiveComponent* InPrimitiveComponent)
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — []
151 Вызывает InPrimitiveComponent->SetTranslucentSortPriority(-10)
```

<a id="sym-810992"></a>

## FDisplayClusterScenePreviewProxyManager::DestroyRootActorProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.cpp, строка 158 · function

```
void FDisplayClusterScenePreviewProxyManager::DestroyRootActorProxy(ADisplayClusterRootActor * ProxyRootActor)
```

AST · строки 158–166

```
160 Ветка препроцессора — #if WITH_EDITOR
161   Если (PreviewWorld && ProxyRootActor)
163     Вызывает PreviewWorld->GetCurrentLevel()->RemoveLoadedActors({ ProxyRootActor })
```

<a id="sym-810993"></a>

## FDisplayClusterScenePreviewProxyManager::SetSceneRootActorForRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.cpp, строка 168 · function

```
void FDisplayClusterScenePreviewProxyManager::SetSceneRootActorForRenderer(int32 RendererId,ADisplayClusterRootActor * SceneRootActor,EDisplayClusterScenePreviewFlags PreviewFlags)
```

AST · строки 168–219

```
170 Если (RendererProxies.Contains(RendererId))
172   Объявляет — FRendererProxy& RendererProxy = RendererProxies[RendererId];
174   Если (RendererProxy.GetProxyRootActor())
177     Если (RendererProxy.SceneRootActorWeakPtr == SceneRootActor)
180       Записывает в RendererProxy.PreviewFlags значение PreviewFlags
182       Завершает вызов без значения
187   Вызывает DestroyRootActorProxy(RendererProxy.GetProxyRootActor())
189   Вызывает RendererProxies.Remove(RendererId)
192 Если (IsValid(SceneRootActor))
194   Если (ADisplayClusterRootActor* ProxyRootActor = CreateRootActorProxy(RendererId, SceneRootActor))
197     Объявляет — FRendererProxy RendererProxy;
198     Записывает в RendererProxy.SceneRootActorWeakPtr значение SceneRootActor
199     Записывает в RendererProxy.ProxyRootActorWeakPtr значение ProxyRootActor
200     Записывает в RendererProxy.PreviewFlags значение PreviewFlags
203     Вызывает RendererProxy.TickProxyRootActor()
205     Вызывает RendererProxies.Emplace(RendererId, RendererProxy)
210 Если (RendererProxies.IsEmpty())
212   Вызывает TickableGameObject.Reset()
214 Иначе
214   Если (!TickableGameObject.IsValid())
216     Записывает в TickableGameObject значение MakeUnique<FDisplayClusterTickableGameObject >()
217     Вызывает TickableGameObject->OnTick().AddRaw(this, &FDisplayClusterScenePreviewProxyManager::OnTick)
```

<a id="sym-810994"></a>

## FDisplayClusterScenePreviewProxyManager::GetProxyRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.cpp, строка 221 · function

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewProxyManager::GetProxyRootActor(int32 RendererId) const
```

AST · строки 221–229

```
223 Если (RendererProxies.Contains(RendererId))
225   Возвращает RendererProxies[RendererId].GetProxyRootActor()
228 Возвращает nullptr
```

<a id="sym-810995"></a>

## FDisplayClusterScenePreviewProxyManager::GetSceneRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.cpp, строка 231 · function

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewProxyManager::GetSceneRootActor(int32 RendererId) const
```

AST · строки 231–242

```
233 Если (RendererProxies.Contains(RendererId))
235   Если (ADisplayClusterRootActor* SceneRootActor = RendererProxies[RendererId].GetSceneRootActor())
237     Возвращает IsValid(SceneRootActor) ? SceneRootActor : nullptr
241 Возвращает nullptr
```

<a id="sym-810996"></a>

## FDisplayClusterScenePreviewProxyManager::FRendererProxy::TickProxyRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.cpp, строка 244 · function

```
void FDisplayClusterScenePreviewProxyManager::FRendererProxy::TickProxyRootActor() const
```

Границы Ctags · строки 244–274

```
246 Если (ADisplayClusterRootActor* ProxyRootActor = GetProxyRootActor())
248   Если (EnumHasAnyFlags(PreviewFlags, EDisplayClusterScenePreviewFlags::ProxyFollowSceneRootActor))
250     Если (ADisplayClusterRootActor* SceneRootActor = GetSceneRootActor())
252       Если (ProxyRootActor != SceneRootActor)
255         Если (EnumHasAnyFlags(PreviewFlags, EDisplayClusterScenePreviewFlags::ProxyFollowSceneRootActor))
257           Объявляет — const FTransform NewTransform = SceneRootActor->GetActorTransform();
258           Объявляет — const FTransform OldTransform = ProxyRootActor->GetActorTransform();
259           Если (!NewTransform.Equals(OldTransform, UE_KINDA_SMALL_NUMBER))
261             Вызывает ProxyRootActor->SetActorTransform(NewTransform)
269   Если (EnumHasAnyFlags(PreviewFlags, EDisplayClusterScenePreviewFlags::ProxyTickPreviewRenderer))
271     Вызывает ProxyRootActor->TickPreviewRenderer()
```

<a id="sym-810997"></a>

## FDisplayClusterScenePreviewProxyManager::FRendererProxy::GetProxyRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.cpp, строка 276 · function

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewProxyManager::FRendererProxy::GetProxyRootActor() const
```

Границы Ctags · строки 276–287

```
278 Если (ADisplayClusterRootActor* RootActor = ProxyRootActorWeakPtr.Get())
280   Если (IsValid(RootActor))
282     Возвращает RootActor
286 Возвращает nullptr
```

<a id="sym-810998"></a>

## FDisplayClusterScenePreviewProxyManager::FRendererProxy::GetSceneRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.cpp, строка 289 · function

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewProxyManager::FRendererProxy::GetSceneRootActor() const
```

Границы Ctags · строки 289–300

```
291 Если (ADisplayClusterRootActor* RootActor = SceneRootActorWeakPtr.Get())
293   Если (IsValid(RootActor))
295     Возвращает RootActor
299 Возвращает nullptr
```

<a id="sym-810999"></a>

## FDisplayClusterScenePreviewProxyManager::~FDisplayClusterScenePreviewProxyManager

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.h, строка 18 · prototype

```
FDisplayClusterScenePreviewProxyManager::~FDisplayClusterScenePreviewProxyManager()
```

[Разбор связанной реализации](symbols-0811.md#sym-810982)

<a id="sym-811000"></a>

## FDisplayClusterScenePreviewProxyManager::SetSceneRootActorForRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.h, строка 26 · prototype

```
void FDisplayClusterScenePreviewProxyManager::SetSceneRootActorForRenderer(int32 RendererId,ADisplayClusterRootActor * RootActor,EDisplayClusterScenePreviewFlags PreviewFlags)
```

[Разбор связанной реализации](symbols-0811.md#sym-810993)

Комментарий исходника

```
Assign SceneRootActor to the renderer with the specified ID to create a root proxy actor for it.
@param RendererId - ID of renderer that uses this DCRA
@param RootActor  - the new scene root actor that used by this renderer

Note: If RootActor is null, it means that the renderer is no longer using the proxy.
```

